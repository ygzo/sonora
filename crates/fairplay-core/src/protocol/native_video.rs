//! Native `drmi` video sample decryption with an explicitly acquired key.
//!
//! The `itun` / `skcr` byte pattern differs from HLS `cbcs` subsamples. License
//! authentication, key acquisition and container parsing belong to the caller.

use super::Error;

/// Byte counts from the twelve-byte payload of a native `skcr` box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeVideoPattern {
    initial_clear: usize,
    encrypted_run: usize,
    clear_run: usize,
}

impl NativeVideoPattern {
    pub fn new(
        initial_clear_bytes: u32,
        encrypted_run_bytes: u32,
        clear_run_bytes: u32,
    ) -> Result<Self, Error> {
        let pattern = Self {
            initial_clear: initial_clear_bytes as usize,
            encrypted_run: encrypted_run_bytes as usize,
            clear_run: clear_run_bytes as usize,
        };
        if pattern.encrypted_run == 0
            || pattern.encrypted_run % 16 != 0
            || pattern
                .encrypted_run
                .checked_add(pattern.clear_run)
                .is_none()
        {
            return Err(Error::InvalidLength("native video byte pattern"));
        }
        Ok(pattern)
    }

    pub fn from_skcr_payload(payload: &[u8]) -> Result<Self, Error> {
        let payload: &[u8; 12] = payload
            .try_into()
            .map_err(|_| Error::InvalidLength("native video skcr payload"))?;
        Self::new(
            u32::from_be_bytes(payload[..4].try_into().unwrap()),
            u32::from_be_bytes(payload[4..8].try_into().unwrap()),
            u32::from_be_bytes(payload[8..].try_into().unwrap()),
        )
    }

    fn block_offsets(self, length: usize) -> impl Iterator<Item = usize> {
        (self.initial_clear..length)
            .step_by(self.encrypted_run + self.clear_run)
            .flat_map(move |start| {
                let blocks = self.encrypted_run.min(length - start) / 16;
                (0..blocks).map(move |block| start + block * 16)
            })
    }
}

/// AES-128-CBC over the encrypted runs of each complete demuxed sample.
///
/// CBC chains across the encrypted runs, skips clear bytes, and resets to the
/// licensed IV for each sample. A final partial AES block stays clear.
pub struct NativeVideoContext {
    cipher: aes::Aes128,
    iv: [u8; 16],
    pattern: NativeVideoPattern,
}

impl NativeVideoContext {
    /// Validate and decode this video's logical 88-word SINF result.
    /// License/account authentication and the matching IV remain caller owned.
    pub fn from_context_words(
        words: &[u32; 88],
        iv: &[u8; 16],
        pattern: NativeVideoPattern,
    ) -> Result<Self, Error> {
        let key = Self::validated_content_key(words)?;
        Ok(Self::from_content_key(&key, iv, pattern))
    }

    pub(crate) fn validated_content_key(words: &[u32; 88]) -> Result<[u8; 16], Error> {
        super::native_aac_content_stage::run_video(words)
    }

    pub fn from_content_key(key: &[u8; 16], iv: &[u8; 16], pattern: NativeVideoPattern) -> Self {
        use aes::cipher::KeyInit;
        Self {
            cipher: aes::Aes128::new_from_slice(key).expect("AES-128 key"),
            iv: *iv,
            pattern,
        }
    }

    /// Decrypt in place without allocating or copying the clear portions.
    pub fn decrypt_sample_in_place(&self, sample: &mut [u8]) {
        decrypt_pattern_in_place(&self.cipher, &self.iv, self.pattern, sample);
    }
}

/// Shared CBC primitive. The caller owns subsample boundaries and IV resets.
pub(super) fn decrypt_pattern_in_place(
    cipher: &aes::Aes128,
    iv: &[u8; 16],
    pattern: NativeVideoPattern,
    sample: &mut [u8],
) {
    use aes::cipher::{Array, BlockCipherDecrypt};
    let mut offsets = pattern.block_offsets(sample.len());
    let mut previous = *iv;
    loop {
        let mut positions = [0; 8];
        let mut blocks = [Array::default(); 8];
        let mut count = 0;
        for (position, block) in positions.iter_mut().zip(&mut blocks) {
            let Some(offset) = offsets.next() else { break };
            *position = offset;
            block.copy_from_slice(&sample[offset..offset + 16]);
            count += 1;
        }
        if count == 0 {
            break;
        }
        cipher.decrypt_blocks(&mut blocks[..count]);
        for (&offset, plaintext) in positions[..count].iter().zip(&blocks[..count]) {
            let output = &mut sample[offset..offset + 16];
            let encrypted: [u8; 16] = (&*output).try_into().expect("complete block");
            for ((byte, plain), iv) in output.iter_mut().zip(plaintext).zip(previous) {
                *byte = *plain ^ iv;
            }
            previous = encrypted;
        }
    }
}

impl std::fmt::Debug for NativeVideoContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeVideoContext")
            .field("pattern", &self.pattern)
            .field("key_and_iv", &"[redacted]")
            .finish()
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

    #[test]
    fn nist_cbc_chains_across_clear_runs_and_resets_per_sample() {
        let key = hex("2b7e151628aed2a6abf7158809cf4f3c");
        let iv = std::array::from_fn(|i| i as u8);
        let context = NativeVideoContext::from_content_key(
            key.as_slice().try_into().unwrap(),
            &iv,
            NativeVideoPattern::new(16, 32, 480).unwrap(),
        );
        let encrypted = hex(concat!(
            "7649abac8119b246cee98e9b12e9197d",
            "5086cb9b507219ee95db113a917678b2",
            "73bed6b8e3c1743b7116e69e22229516",
            "3ff1caa1681fac09120eca307586e1a7"
        ));
        let clear = hex(concat!(
            "6bc1bee22e409f96e93d7e117393172a",
            "ae2d8a571e03ac9c9eb76fac45af8e51",
            "30c81c46a35ce411e5fbc1191a0a52ef",
            "f69f2445df4f9b17ad2b417be66c3710"
        ));
        let mut sample = vec![0xa5; 561];
        let mut expected = sample.clone();
        for (i, offset) in [16, 32, 528, 544].into_iter().enumerate() {
            sample[offset..offset + 16].copy_from_slice(&encrypted[i * 16..i * 16 + 16]);
            expected[offset..offset + 16].copy_from_slice(&clear[i * 16..i * 16 + 16]);
        }
        for _ in 0..2 {
            let mut output = sample.clone();
            context.decrypt_sample_in_place(&mut output);
            assert_eq!(output, expected);
        }
        for length in [
            0, 1, 15, 16, 17, 31, 32, 33, 47, 48, 49, 527, 528, 543, 544, 559, 560,
        ] {
            let mut output = sample[..length].to_vec();
            let mut expected = output.clone();
            for (i, offset) in [16, 32, 528, 544].into_iter().enumerate() {
                if offset + 16 <= length {
                    expected[offset..offset + 16].copy_from_slice(&clear[i * 16..i * 16 + 16]);
                }
            }
            context.decrypt_sample_in_place(&mut output);
            assert_eq!(output, expected, "length {length}");
        }
        assert!(format!("{context:?}").contains("[redacted]"));
    }

    #[test]
    fn rejects_invalid_skcr_shapes_and_block_sizes() {
        let payload: Vec<u8> = [16u32, 32, 480]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect();
        assert_eq!(
            NativeVideoPattern::from_skcr_payload(&payload).unwrap(),
            NativeVideoPattern::new(16, 32, 480).unwrap()
        );
        for size in [0, 4, 8, 11, 13, 16] {
            assert!(NativeVideoPattern::from_skcr_payload(&vec![0; size]).is_err());
        }
        for encrypted in [0, 1, 15, 17, 31, u32::MAX] {
            assert!(NativeVideoPattern::new(16, encrypted, 480).is_err());
        }
    }

    #[test]
    fn invalid_context_words_do_not_become_a_content_key() {
        assert!(NativeVideoContext::from_context_words(
            &[0; 88],
            &[0; 16],
            NativeVideoPattern::new(16, 32, 480).unwrap(),
        )
        .is_err());
    }

    #[test]
    fn batches_scattered_blocks_and_handles_the_remaining_batch() {
        // Independent AES-CBC vector for plaintext bytes 0..159, also used by
        // the AAC tests. Scatter its ten blocks with a clear byte between them.
        let key = hex("2b7e151628aed2a6abf7158809cf4f3c");
        let context = NativeVideoContext::from_content_key(
            key.as_slice().try_into().unwrap(),
            &std::array::from_fn(|i| i as u8),
            NativeVideoPattern::new(1, 16, 1).unwrap(),
        );
        let encrypted = hex("7df76b0c1ab899b33e42f047b91b546f1caa8018c80b15b8e7aea82794adcb00bbc1e295910b9de4f1358dcb4213bdd8eefa3154215f4709af46573fc8cb07b9860dc1dd67ddfd952b41e3aa0cc47a9648738534d37e5e29ae2135af7532e41c1428b847ec6248fa03568d55163aa89885e757fd9c61999178f96a3c78f26befff9a03691d10ad992b32f674d03094a69b14874126563f8ff0a303378a36cbdd");
        let mut sample = vec![0xa5; 171];
        let mut expected = sample.clone();
        for (block, ciphertext) in encrypted.chunks_exact(16).enumerate() {
            let offset = 1 + block * 17;
            sample[offset..offset + 16].copy_from_slice(ciphertext);
            for i in 0..16 {
                expected[offset + i] = (block * 16 + i) as u8;
            }
        }
        context.decrypt_sample_in_place(&mut sample);
        assert_eq!(sample, expected);
    }
}
