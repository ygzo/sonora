//! Container-declared CBCS protection parameters. These do not grant a license
//! or establish that a retained audio context can decrypt a video track.

#[path = "cbcs_sample.rs"]
mod sample;
pub use sample::{parse_senc_payload, CbcsContext, SampleEncryption, Subsample};

/// The source of the CBC initialization vector for a protected track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitializationVector {
    PerSample { bytes: u8 },
    Constant([u8; 16]),
}

/// Validated fields from a version-one MP4 `tenc` full-box payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackEncryption {
    pub encrypted_blocks: u8,
    pub clear_blocks: u8,
    pub key_id: [u8; 16],
    pub iv: InitializationVector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectionError {
    Truncated,
    UnsupportedVersion,
    InvalidFields,
    InvalidIv,
    TrailingData,
    SampleBounds,
    KeyMismatch,
    TooManySamples,
}

impl std::fmt::Display for ProtectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid CBCS track protection: {self:?}")
    }
}
impl std::error::Error for ProtectionError {}

impl TrackEncryption {
    /// Parse bytes after the `tenc` box header, including version and flags.
    /// The caller must separately validate `schm=cbcs` and associate the track
    /// with its sample auxiliary information and the correct licensed key.
    pub fn parse_v1(payload: &[u8]) -> Result<Self, ProtectionError> {
        if payload.len() < 24 {
            return Err(ProtectionError::Truncated);
        }
        if payload[0] != 1 {
            return Err(ProtectionError::UnsupportedVersion);
        }
        if payload[1..5] != [0; 4] || payload[6] != 1 {
            return Err(ProtectionError::InvalidFields);
        }
        let encrypted_blocks = payload[5] >> 4;
        let clear_blocks = payload[5] & 15;
        if encrypted_blocks == 0 && clear_blocks != 0 {
            return Err(ProtectionError::InvalidFields);
        }
        let iv = match payload[7] {
            0 => {
                let size = *payload.get(24).ok_or(ProtectionError::Truncated)?;
                if size != 16 {
                    return Err(ProtectionError::InvalidIv);
                }
                let bytes = payload.get(25..41).ok_or(ProtectionError::Truncated)?;
                if payload.len() != 41 {
                    return Err(ProtectionError::TrailingData);
                }
                InitializationVector::Constant(bytes.try_into().unwrap())
            }
            bytes @ (8 | 16) => {
                if payload.len() != 24 {
                    return Err(ProtectionError::TrailingData);
                }
                InitializationVector::PerSample { bytes }
            }
            _ => return Err(ProtectionError::InvalidIv),
        };
        Ok(Self {
            encrypted_blocks,
            clear_blocks,
            key_id: payload[8..24].try_into().unwrap(),
            iv,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn constant_iv_payload() -> Vec<u8> {
        let mut p = vec![1, 0, 0, 0, 0, 0x19, 1, 0];
        p.extend([0x42; 16]);
        p.push(16);
        p.extend(0..16);
        p
    }

    #[test]
    fn video_pattern_and_constant_iv_are_separate_from_key_id() {
        let p = TrackEncryption::parse_v1(&constant_iv_payload()).unwrap();
        assert_eq!((p.encrypted_blocks, p.clear_blocks), (1, 9));
        assert_eq!(p.key_id, [0x42; 16]);
        assert_eq!(
            p.iv,
            InitializationVector::Constant(std::array::from_fn(|i| i as u8))
        );
    }

    #[test]
    fn rejects_every_truncated_constant_iv_and_trailing_data() {
        let mut p = constant_iv_payload();
        for end in 0..p.len() {
            assert!(
                TrackEncryption::parse_v1(&p[..end]).is_err(),
                "length {end}"
            );
        }
        p.push(0);
        assert_eq!(
            TrackEncryption::parse_v1(&p),
            Err(ProtectionError::TrailingData)
        );
    }

    #[test]
    fn per_sample_iv_requires_exact_payload_and_supported_width() {
        for bytes in [8, 16] {
            let mut p = constant_iv_payload();
            p.truncate(24);
            p[7] = bytes;
            assert_eq!(
                TrackEncryption::parse_v1(&p).unwrap().iv,
                InitializationVector::PerSample { bytes }
            );
            p.push(0);
            assert!(TrackEncryption::parse_v1(&p).is_err());
        }
        for (offset, value) in [(0, 0), (1, 1), (4, 1), (5, 9), (6, 0), (7, 7), (24, 8)] {
            let mut p = constant_iv_payload();
            p[offset] = value;
            assert!(TrackEncryption::parse_v1(&p).is_err());
        }
    }
}
