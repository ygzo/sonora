//! Legacy native AAC sample decryption with explicitly supplied content keys.
//! SINF validation and account-bound key acquisition belong to the caller.

/// AES-128-CBC for the observed native `drms` / `itun` AAC samples.
///
/// The IV resets for each complete demuxed sample; a final partial block stays
/// clear. Construction does not authenticate SINF or import a subscription keybag.
pub struct NativeAacContext {
    cipher: aes::Aes128,
    iv: [u8; 16],
}

impl NativeAacContext {
    /// Decode the observed native profile's logical 88-word SINF result.
    ///
    /// The caller must authenticate/select the SINF and provide its matching
    /// sample IV. This validates the recovered AES schedule, not the license.
    pub fn from_context_words(words: &[u32; 88], iv: &[u8; 16]) -> Result<Self, super::Error> {
        let key = Self::validated_content_key(words)?;
        Ok(Self::from_content_key(&key, iv))
    }

    pub(crate) fn validated_content_key(words: &[u32; 88]) -> Result<[u8; 16], super::Error> {
        super::native_aac_content_stage::run(words)
    }

    /// Build from an already acquired content key and logical sample IV.
    pub fn from_content_key(key: &[u8; 16], iv: &[u8; 16]) -> Self {
        use aes::cipher::KeyInit;
        Self {
            cipher: aes::Aes128::new_from_slice(key).expect("AES-128 key"),
            iv: *iv,
        }
    }

    /// Decrypt one sample while retaining the expanded key for later samples.
    pub fn decrypt_sample_in_place(&self, sample: &mut [u8]) {
        super::crypto::decrypt_sample_in_place(&self.cipher, &self.iv, sample);
    }

    pub fn decrypt_sample(&self, sample: &[u8]) -> Vec<u8> {
        let mut output = sample.to_vec();
        self.decrypt_sample_in_place(&mut output);
        output
    }
}

impl std::fmt::Debug for NativeAacContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NativeAacContext([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex<const N: usize>(s: &str) -> [u8; N] {
        assert_eq!(s.len(), N * 2);
        std::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
    }
    #[test]
    fn nist_cbc_vector_resets_per_sample_and_preserves_tail() {
        let context = NativeAacContext::from_content_key(
            &hex("2b7e151628aed2a6abf7158809cf4f3c"),
            &hex("000102030405060708090a0b0c0d0e0f"),
        );
        let encrypted = hex::<64>(concat!(
            "7649abac8119b246cee98e9b12e9197d",
            "5086cb9b507219ee95db113a917678b2",
            "73bed6b8e3c1743b7116e69e22229516",
            "3ff1caa1681fac09120eca307586e1a7"
        ));
        let clear = hex::<64>(concat!(
            "6bc1bee22e409f96e93d7e117393172a",
            "ae2d8a571e03ac9c9eb76fac45af8e51",
            "30c81c46a35ce411e5fbc1191a0a52ef",
            "f69f2445df4f9b17ad2b417be66c3710"
        ));
        for _ in 0..2 {
            let mut sample = encrypted.to_vec();
            sample.extend_from_slice(&[9, 8, 7]);
            context.decrypt_sample_in_place(&mut sample);
            assert_eq!(&sample[..64], &clear);
            assert_eq!(&sample[64..], &[9, 8, 7]);
        }
        for n in 0..16 {
            let sample = &encrypted[..n];
            assert_eq!(context.decrypt_sample(sample), sample);
        }
        assert_eq!(format!("{context:?}"), "NativeAacContext([redacted])");
    }
    #[test]
    fn bulk_blocks_and_remainder_match_independent_cipher_vector() {
        // Independently generated with Python cryptography/OpenSSL using the
        // public test key/IV above and plaintext bytes 0..159.
        let context = NativeAacContext::from_content_key(
            &hex("2b7e151628aed2a6abf7158809cf4f3c"),
            &std::array::from_fn(|i| i as u8),
        );
        let mut sample = hex::<160>("7df76b0c1ab899b33e42f047b91b546f1caa8018c80b15b8e7aea82794adcb00bbc1e295910b9de4f1358dcb4213bdd8eefa3154215f4709af46573fc8cb07b9860dc1dd67ddfd952b41e3aa0cc47a9648738534d37e5e29ae2135af7532e41c1428b847ec6248fa03568d55163aa89885e757fd9c61999178f96a3c78f26befff9a03691d10ad992b32f674d03094a69b14874126563f8ff0a303378a36cbdd").to_vec();
        sample.extend_from_slice(&[3, 2, 1]);
        context.decrypt_sample_in_place(&mut sample);
        assert_eq!(
            &sample[..160],
            &(0..160).map(|i| i as u8).collect::<Vec<_>>()
        );
        assert_eq!(&sample[160..], &[3, 2, 1]);
    }
}
