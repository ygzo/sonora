//! AES-CBC sample decryption for fragmented audio streams.

use aes::Aes128;
use aes::cipher::{Array, BlockCipherDecrypt as _, KeyInit as _};

/// The key and initial vector of a sample group. Each sample starts with the same vector.
pub struct Key {
    cipher: Aes128,
    iv: [u8; 16],
}

impl Key {
    pub fn new(key: [u8; 16], iv: [u8; 16]) -> Self {
        Self {
            cipher: Aes128::new(&key.into()),
            iv,
        }
    }
}

/// A sample's byte range and index into its track's keys.
pub struct Sample {
    pub start: usize,
    pub len: usize,
    pub key: usize,
}

/// Decrypts each sample in place, leaving a partial final AES block unchanged.
/// Returns false for an invalid range or missing key.
pub fn decrypt_samples(data: &mut [u8], samples: &[Sample], keys: &[Key]) -> bool {
    for sample in samples {
        let Some(end) = sample.start.checked_add(sample.len) else {
            return false;
        };
        let Some(bytes) = data.get_mut(sample.start..end) else {
            return false;
        };
        let Some(key) = keys.get(sample.key) else {
            return false;
        };
        let mut previous = key.iv;
        let (groups, remainder) = bytes.as_chunks_mut::<128>();
        for group in groups {
            let mut blocks = [Array::default(); 8];
            for (block, input) in blocks.iter_mut().zip(group.as_chunks::<16>().0) {
                block.copy_from_slice(input);
            }
            key.cipher.decrypt_blocks(&mut blocks);
            for (output, plaintext) in group.as_chunks_mut::<16>().0.iter_mut().zip(blocks) {
                let encrypted = *output;
                for ((out, plain), iv) in output.iter_mut().zip(plaintext).zip(previous) {
                    *out = plain ^ iv;
                }
                previous = encrypted;
            }
        }
        for block in remainder.as_chunks_mut::<16>().0 {
            let encrypted = *block;
            key.cipher.decrypt_block(block.into());
            for (byte, iv) in block.iter_mut().zip(previous) {
                *byte ^= iv;
            }
            previous = encrypted;
        }
    }
    true
}
