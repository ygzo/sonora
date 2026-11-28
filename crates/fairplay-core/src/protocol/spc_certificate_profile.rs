//! Certificate-fed initial material and digest-key production.
//!
//! The configuration contains compiled algorithm logic and constants. It must
//! not contain account/exchange snapshots or be treated as a trusted certificate.
use super::spc::{
    compress_certificate_material, derive_digest_key, derive_inverse_key,
    derive_middle_encrypt_key, DigestKeyParameters, InverseKeyProfile, MaterialCompressionProfile,
    MiddleEncryptKeyProfile,
};
use super::Error;

/// Parsed caller-owned configuration for the certificate-fed key chain.
///
/// No complete three-key chain configuration is bundled. The arithmetic/control and logical
/// decoder contracts of the supplied profiles remain the caller's responsibility.
/// This produces neither retained exchange state nor a complete SPC request.
pub struct CertificateKeyProfile<'a> {
    compression: MaterialCompressionProfile<'a>,
    initial_state: [u32; 4],
    output_xor: [u8; 16],
    first_key: [u8; 16],
    middle_key: [u8; 16],
    final_key: [u8; 16],
}

fn key(bytes: &[u8], inverse: bool) -> Result<[u8; 16], Error> {
    let decoders = std::array::from_fn(|i| {
        bytes[16 + 8 * i..24 + 8 * i]
            .try_into()
            .expect("fixed decoder")
    });
    if inverse {
        derive_inverse_key(&InverseKeyProfile {
            round_inputs: bytes[..16].try_into().expect("fixed input"),
            decoder_columns: &decoders,
            table_rows: bytes[48..64].try_into().expect("fixed rows"),
            key_positions: bytes[64..80].try_into().expect("fixed positions"),
        })
    } else {
        derive_middle_encrypt_key(&MiddleEncryptKeyProfile {
            round_inputs: bytes[..16].try_into().expect("fixed input"),
            decoder_columns: &decoders,
            table_rows: bytes[48..64].try_into().expect("fixed rows"),
            key_positions: bytes[64..80].try_into().expect("fixed positions"),
        })
    }
}

impl<'a> CertificateKeyProfile<'a> {
    /// Parse `TMCERT1\0`, LE32 kernel length, kernel, four LE32 initializer
    /// words, output-XOR16, and three logical80-byte key profiles (D/E/D).
    /// Validate all typed arithmetic, decoders and routing before use. The
    /// output XOR combines the separately recovered storage/logical masks.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.get(..8) != Some(b"TMCERT1\0".as_slice()) {
            return Err(Error::InvalidKeyProfile("certificate profile header"));
        }
        let length = u32::from_le_bytes(
            bytes
                .get(8..12)
                .ok_or(Error::Truncated("certificate kernel length"))?
                .try_into()
                .expect("fixed length"),
        ) as usize;
        let end = 12usize.checked_add(length).ok_or(Error::LengthOverflow)?;
        let expected = end.checked_add(272).ok_or(Error::LengthOverflow)?;
        if bytes.len() != expected {
            return Err(Error::InvalidLength("certificate key profile"));
        }
        let tail = &bytes[end..];
        Ok(Self {
            compression: MaterialCompressionProfile::parse(&bytes[12..end])?,
            initial_state: std::array::from_fn(|i| {
                u32::from_le_bytes(tail[4 * i..4 * i + 4].try_into().expect("fixed word"))
            }),
            output_xor: tail[16..32].try_into().expect("fixed output mask"),
            first_key: key(&tail[32..112], true)?,
            middle_key: key(&tail[112..192], false)?,
            final_key: key(&tail[192..272], true)?,
        })
    }

    /// Produce the logical16-byte input of the first inverse AES stage from
    /// the public certificate modulus and its32-byte material extension suffix.
    /// The returned material is not the final SPC payload or content key.
    pub fn derive_material(&self, modulus: &[u8; 256], suffix: &[u8; 32]) -> [u8; 16] {
        let state =
            compress_certificate_material(&self.compression, &self.initial_state, modulus, suffix);
        std::array::from_fn(|i| state[i / 4].to_be_bytes()[i % 4] ^ self.output_xor[i])
    }

    /// Produce the key used by the observed SPC key-input digest transform.
    /// Certificate extraction/trust, R2 production and the later key reduction
    /// are separate operations. No session memory or captured material is read.
    pub fn derive_digest_key(&self, modulus: &[u8; 256], suffix: &[u8; 32]) -> [u8; 16] {
        derive_digest_key(
            &self.derive_material(modulus, suffix),
            &DigestKeyParameters {
                first_decrypt_key: &self.first_key,
                encrypt_key: &self.middle_key,
                final_decrypt_key: &self.final_key,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_material_and_key_match_independent_synthetic_oracles() {
        let mut bytes = include_bytes!("fixtures/certificate_key_synthetic.bin").as_slice();
        let mut cases = 0;
        while !bytes.is_empty() {
            let length = u32::from_be_bytes(bytes[..4].try_into().unwrap()) as usize;
            let profile = CertificateKeyProfile::parse(&bytes[4..4 + length]).unwrap();
            bytes = &bytes[4 + length..];
            let modulus = bytes[..256].try_into().unwrap();
            let suffix = bytes[256..288].try_into().unwrap();
            assert_eq!(
                profile.derive_material(modulus, suffix).as_slice(),
                &bytes[288..304]
            );
            assert_eq!(
                profile.derive_digest_key(modulus, suffix).as_slice(),
                &bytes[304..320]
            );
            bytes = &bytes[320..];
            cases += 1;
        }
        assert_eq!(cases, 8);
    }

    #[test]
    fn reject_truncated_trailing_kernel_and_invalid_key_profiles() {
        let all = include_bytes!("fixtures/certificate_key_synthetic.bin");
        let length = u32::from_be_bytes(all[..4].try_into().unwrap()) as usize;
        let valid = &all[4..4 + length];
        for end in [0, 7, 8, 11, 12, valid.len() - 1] {
            assert!(CertificateKeyProfile::parse(&valid[..end]).is_err());
        }
        let mut bad = valid.to_vec();
        bad.push(0);
        assert!(CertificateKeyProfile::parse(&bad).is_err());
        let mut bad = valid.to_vec();
        bad[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(CertificateKeyProfile::parse(&bad).is_err());
        let mut bad = valid.to_vec();
        bad[12] ^= 1;
        assert!(CertificateKeyProfile::parse(&bad).is_err());
        let kernel_len = u32::from_le_bytes(valid[8..12].try_into().unwrap()) as usize;
        for stage in 0..3 {
            let start = 12 + kernel_len + 32 + 80 * stage;
            let mut bad = valid.to_vec();
            bad[start + 16..start + 48].fill(0);
            assert!(CertificateKeyProfile::parse(&bad).is_err());
            let mut bad = valid.to_vec();
            bad[start + 64..start + 80].fill(0);
            assert!(CertificateKeyProfile::parse(&bad).is_err());
        }
    }
}
