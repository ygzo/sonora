//! CBCS sample auxiliary data and explicit licensed-key decryption.
//! Each protected subsample restarts the IV and block pattern. Within that
//! subsample, CBC chains across encrypted blocks without including clear runs.
use super::{InitializationVector, ProtectionError as Error, TrackEncryption};
use crate::protocol::native_video::{decrypt_pattern_in_place, NativeVideoPattern};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subsample {
    pub clear_bytes: u16,
    pub protected_bytes: u32,
}

/// Validated metadata for exactly one sample, bound to the declared track KID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleEncryption {
    key_id: [u8; 16],
    iv: [u8; 16],
    size: usize,
    subsamples: Vec<Subsample>,
}
impl SampleEncryption {
    pub fn subsamples(&self) -> &[Subsample] {
        &self.subsamples
    }
}

impl TrackEncryption {
    /// Parse one `senc`/`saiz` entry after the enclosing boxes are validated.
    /// `has_subsamples` must come from the container, never from a byte guess.
    pub fn parse_sample_auxiliary(
        &self,
        payload: &[u8],
        has_subsamples: bool,
        sample_size: usize,
    ) -> Result<SampleEncryption, Error> {
        let (iv, mut position) = match self.iv {
            InitializationVector::Constant(iv) => (iv, 0),
            InitializationVector::PerSample {
                bytes: width @ (8 | 16),
            } => {
                let raw = payload.get(..usize::from(width)).ok_or(Error::Truncated)?;
                let mut iv = [0; 16];
                iv[..raw.len()].copy_from_slice(raw);
                (iv, raw.len())
            }
            _ => return Err(Error::InvalidIv),
        };
        let mut subsamples = Vec::new();
        if has_subsamples {
            let count = usize::from(u16::from_be_bytes(
                payload
                    .get(position..position + 2)
                    .ok_or(Error::Truncated)?
                    .try_into()
                    .unwrap(),
            ));
            position += 2;
            let records = payload
                .get(position..position + count * 6)
                .ok_or(Error::Truncated)?;
            subsamples.reserve(count);
            let mut total = 0usize;
            for entry in records.chunks_exact(6) {
                let clear_bytes = u16::from_be_bytes(entry[..2].try_into().unwrap());
                let protected_bytes = u32::from_be_bytes(entry[2..].try_into().unwrap());
                total = total
                    .checked_add(usize::from(clear_bytes))
                    .and_then(|n| n.checked_add(protected_bytes as usize))
                    .ok_or(Error::SampleBounds)?;
                if total > sample_size {
                    return Err(Error::SampleBounds);
                }
                subsamples.push(Subsample {
                    clear_bytes,
                    protected_bytes,
                });
            }
            if count > 0 && total != sample_size {
                return Err(Error::SampleBounds);
            }
            position += records.len();
        }
        if position != payload.len() {
            return Err(Error::TrailingData);
        }
        Ok(SampleEncryption {
            key_id: self.key_id,
            iv,
            size: sample_size,
            subsamples,
        })
    }
}

/// Parse an inline version-zero `senc` full-box payload, matching every entry
/// to its demuxed sample size. Parameter overrides require separate handling.
pub fn parse_senc_payload(
    payload: &[u8],
    track: &TrackEncryption,
    sample_sizes: &[usize],
) -> Result<Vec<SampleEncryption>, Error> {
    let head = payload.get(..8).ok_or(Error::Truncated)?;
    if head[0] != 0 {
        return Err(Error::UnsupportedVersion);
    }
    if head[1..3] != [0; 2] || !matches!(head[3], 0 | 2) {
        return Err(Error::InvalidFields);
    }
    let count = u32::from_be_bytes(head[4..8].try_into().unwrap()) as usize;
    if count != sample_sizes.len() {
        return Err(Error::SampleBounds);
    }
    if count > 1_000_000 {
        return Err(Error::TooManySamples);
    }
    let has_subsamples = head[3] == 2;
    let iv_bytes = match track.iv {
        InitializationVector::Constant(_) => 0,
        InitializationVector::PerSample {
            bytes: n @ (8 | 16),
        } => usize::from(n),
        _ => return Err(Error::InvalidIv),
    };
    let mut position = 8usize;
    let mut entries = Vec::new();
    for &size in sample_sizes {
        let start = position;
        position = position.checked_add(iv_bytes).ok_or(Error::SampleBounds)?;
        if has_subsamples {
            let count = usize::from(u16::from_be_bytes(
                payload
                    .get(position..position + 2)
                    .ok_or(Error::Truncated)?
                    .try_into()
                    .unwrap(),
            ));
            position += 2 + count * 6;
        }
        let entry = payload.get(start..position).ok_or(Error::Truncated)?;
        entries.push(track.parse_sample_auxiliary(entry, has_subsamples, size)?);
    }
    if position != payload.len() {
        return Err(Error::TrailingData);
    }
    Ok(entries)
}

/// An AES key supplied by a licensing layer, explicitly matched to the track.
/// No CKC parsing, KID inference, fallback keys, or licensing is done here.
pub struct CbcsContext {
    cipher: aes::Aes128,
    pattern: NativeVideoPattern,
    key_id: [u8; 16],
}
impl CbcsContext {
    pub fn from_content_key(
        licensed_key_id: &[u8; 16],
        key: &[u8; 16],
        track: &TrackEncryption,
    ) -> Result<Self, Error> {
        use aes::cipher::KeyInit;
        if *licensed_key_id != track.key_id {
            return Err(Error::KeyMismatch);
        }
        if track.encrypted_blocks > 15
            || track.clear_blocks > 15
            || (track.encrypted_blocks == 0 && track.clear_blocks != 0)
        {
            return Err(Error::InvalidFields);
        }
        let pattern = NativeVideoPattern::new(
            0,
            u32::from(track.encrypted_blocks.max(1)) * 16,
            u32::from(track.clear_blocks) * 16,
        )
        .map_err(|_| Error::InvalidFields)?;
        Ok(Self {
            cipher: aes::Aes128::new_from_slice(key).expect("AES-128 key"),
            pattern,
            key_id: *licensed_key_id,
        })
    }

    /// Validate the complete span before making any changes. Clear subsamples,
    /// pattern skips, and trailing partial AES blocks remain byte-identical.
    pub fn decrypt_sample_in_place(
        &self,
        sample: &mut [u8],
        encryption: &SampleEncryption,
    ) -> Result<(), Error> {
        if self.key_id != encryption.key_id {
            return Err(Error::KeyMismatch);
        }
        if sample.len() != encryption.size {
            return Err(Error::SampleBounds);
        }
        if encryption.subsamples.is_empty() {
            decrypt_pattern_in_place(&self.cipher, &encryption.iv, self.pattern, sample);
        } else {
            let mut position = 0;
            for entry in &encryption.subsamples {
                position += usize::from(entry.clear_bytes);
                let end = position + entry.protected_bytes as usize;
                decrypt_pattern_in_place(
                    &self.cipher,
                    &encryption.iv,
                    self.pattern,
                    &mut sample[position..end],
                );
                position = end;
            }
        }
        Ok(())
    }
}
impl std::fmt::Debug for CbcsContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CbcsContext").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }
    fn track(pattern: (u8, u8)) -> TrackEncryption {
        TrackEncryption {
            encrypted_blocks: pattern.0,
            clear_blocks: pattern.1,
            key_id: [0x42; 16],
            iv: InitializationVector::Constant(std::array::from_fn(|i| i as u8)),
        }
    }
    fn key() -> [u8; 16] {
        hex("2b7e151628aed2a6abf7158809cf4f3c").try_into().unwrap()
    }
    fn cipher() -> Vec<u8> {
        hex("7649abac8119b246cee98e9b12e9197d5086cb9b507219ee95db113a917678b2")
    }
    fn plain() -> Vec<u8> {
        hex("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51")
    }
    fn auxiliary(entries: &[(u16, u32)]) -> Vec<u8> {
        let mut out = (entries.len() as u16).to_be_bytes().to_vec();
        for (clear, protected) in entries {
            out.extend(clear.to_be_bytes());
            out.extend(protected.to_be_bytes());
        }
        out
    }
    #[test]
    fn partial_crypt_group_decrypts_its_complete_blocks_and_keeps_the_tail() {
        let t = track((2, 1));
        let context = CbcsContext::from_content_key(&t.key_id, &key(), &t).unwrap();
        let mut sample = cipher();
        sample.extend([0xaa; 16]);
        sample.extend(hex("73bed6b8e3c1743b7116e69e22229516"));
        sample.extend([0xcc; 7]);
        let encryption = t
            .parse_sample_auxiliary(&auxiliary(&[(0, 71)]), true, sample.len())
            .unwrap();
        context
            .decrypt_sample_in_place(&mut sample, &encryption)
            .unwrap();
        let mut expected = plain();
        expected.extend([0xaa; 16]);
        expected.extend(hex("30c81c46a35ce411e5fbc1191a0a52ef"));
        expected.extend([0xcc; 7]);
        assert_eq!(sample, expected);
    }
    #[test]
    fn nist_blocks_chain_across_skips_but_iv_and_pattern_restart_per_subsample() {
        let t = track((1, 9));
        let context = CbcsContext::from_content_key(&t.key_id, &key(), &t).unwrap();
        let mut sample = Vec::new();
        let mut expected = Vec::new();
        for (clear, tail) in [(3, 3), (5, 15)] {
            sample.extend(vec![0x55; clear]);
            expected.extend(vec![0x55; clear]);
            sample.extend(&cipher()[..16]);
            expected.extend(&plain()[..16]);
            sample.extend([0xaa; 144]);
            expected.extend([0xaa; 144]);
            sample.extend(&cipher()[16..]);
            expected.extend(&plain()[16..]);
            sample.extend(vec![0xcc; tail]);
            expected.extend(vec![0xcc; tail]);
        }
        let encryption = t
            .parse_sample_auxiliary(&auxiliary(&[(3, 179), (5, 191)]), true, sample.len())
            .unwrap();
        context
            .decrypt_sample_in_place(&mut sample, &encryption)
            .unwrap();
        assert_eq!(sample, expected);
    }
    #[test]
    fn full_sample_cbc_leaves_partial_block_clear_and_resets_every_invocation() {
        let t = track((0, 0));
        let context = CbcsContext::from_content_key(&t.key_id, &key(), &t).unwrap();
        for tail in 0..16 {
            let mut sample = cipher();
            sample.extend(vec![0x99; tail]);
            let encryption = t.parse_sample_auxiliary(&[], false, sample.len()).unwrap();
            context
                .decrypt_sample_in_place(&mut sample, &encryption)
                .unwrap();
            let mut expected = plain();
            expected.extend(vec![0x99; tail]);
            assert_eq!(sample, expected);
        }
    }
    #[test]
    fn wrong_key_binding_or_sample_length_fails_before_mutating_bytes() {
        let t = track((1, 9));
        assert!(matches!(
            CbcsContext::from_content_key(&[0; 16], &key(), &t),
            Err(Error::KeyMismatch)
        ));
        let context = CbcsContext::from_content_key(&t.key_id, &key(), &t).unwrap();
        let mut sample = cipher();
        let original = sample.clone();
        let wrong_size = t.parse_sample_auxiliary(&[], false, 31).unwrap();
        assert_eq!(
            context.decrypt_sample_in_place(&mut sample, &wrong_size),
            Err(Error::SampleBounds)
        );
        assert_eq!(sample, original);
        let mut other = t.clone();
        other.key_id = [0x43; 16];
        let wrong_key = other.parse_sample_auxiliary(&[], false, 32).unwrap();
        assert_eq!(
            context.decrypt_sample_in_place(&mut sample, &wrong_key),
            Err(Error::KeyMismatch)
        );
        assert_eq!(sample, original);
    }
    #[test]
    fn auxiliary_entries_validate_iv_width_exact_subsample_coverage_and_framing() {
        let mut t = track((1, 9));
        let aux = auxiliary(&[(5, 32), (7, 1)]);
        assert_eq!(
            t.parse_sample_auxiliary(&aux, true, 45)
                .unwrap()
                .subsamples()
                .len(),
            2
        );
        for end in 0..aux.len() {
            assert!(t.parse_sample_auxiliary(&aux[..end], true, 45).is_err());
        }
        assert!(t.parse_sample_auxiliary(&aux, true, 44).is_err());
        assert!(t.parse_sample_auxiliary(&aux, true, 46).is_err());
        let mut extra = aux.clone();
        extra.push(0);
        assert!(t.parse_sample_auxiliary(&extra, true, 45).is_err());
        for width in [8, 16] {
            t.iv = InitializationVector::PerSample { bytes: width };
            let mut payload = vec![0x15; usize::from(width)];
            payload.extend(&aux);
            let decoded = t.parse_sample_auxiliary(&payload, true, 45).unwrap();
            assert_eq!(
                &decoded.iv[..usize::from(width)],
                vec![0x15; usize::from(width)]
            );
            if width == 8 {
                assert_eq!(&decoded.iv[8..], &[0; 8]);
            }
            assert!(t
                .parse_sample_auxiliary(&payload[..usize::from(width) - 1], false, 45)
                .is_err());
        }
    }
    #[test]
    fn senc_matches_the_demuxed_sample_count_and_rejects_overrides_and_trailing_bytes() {
        let t = track((1, 9));
        let mut senc = vec![0, 0, 0, 2, 0, 0, 0, 2];
        senc.extend(auxiliary(&[(5, 32)]));
        senc.extend(auxiliary(&[(7, 16)]));
        let samples = parse_senc_payload(&senc, &t, &[37, 23]).unwrap();
        assert_eq!(samples.len(), 2);
        for end in 0..senc.len() {
            assert!(parse_senc_payload(&senc[..end], &t, &[37, 23]).is_err());
        }
        assert!(parse_senc_payload(&senc, &t, &[37]).is_err());
        for (index, byte) in [(0, 1), (1, 1), (3, 1), (3, 3)] {
            let mut invalid = senc.clone();
            invalid[index] = byte;
            assert!(parse_senc_payload(&invalid, &t, &[37, 23]).is_err());
        }
        senc.push(0);
        assert!(parse_senc_payload(&senc, &t, &[37, 23]).is_err());
        let empty = parse_senc_payload(&[0, 0, 0, 0, 0, 0, 0, 1], &t, &[32]).unwrap();
        assert!(empty[0].subsamples.is_empty());
    }
}
