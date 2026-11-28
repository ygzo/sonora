//! Fixed algorithm inputs for the observed stored-retained route.
//!
//! Reconstructed with guarded ELF-only queries at synthetic addresses. The
//! constants contain algorithm data; account-specific ciphertext remains input.

/// Decrypt all seventeen stored-retained AES-128 CBC blocks, without padding removal.
/// Requires both `client` and `protocol`. This does not validate an account or
/// generate an authenticated request. No original binary/address/profile is read.
#[must_use]
pub fn decrypt_adi_stored_retained(ciphertext: &[u8; 272]) -> [u8; 272] {
    super::decrypt_adi_retained_blocks(ciphertext, &ALGORITHM_KEY, &ALGORITHM_IV)
}

pub(super) fn stored_retained_scratch(ciphertext: &[u8; 272]) -> [u8; 272] {
    super::encode_adi_retained_scratch_from_word_bases(
        &decrypt_adi_stored_retained(ciphertext),
        &WORD_BYTE_BASES,
    )
}

/// Produce the 44 numeric prefix words consumed by the later retained route.
/// The remaining consumer state and complete anisette generation are separate.
#[must_use]
pub fn prepare_adi_stored_retained_consumer_prefix(ciphertext: &[u8; 272]) -> [u32; 44] {
    let plain = decrypt_adi_stored_retained(ciphertext);
    let scratch = super::encode_adi_retained_scratch_from_word_bases(&plain, &WORD_BYTE_BASES);
    super::prepare_adi_retained_consumer_prefix(&scratch)
}

const ALGORITHM_KEY: [u8; 16] = [
    180, 53, 1, 177, 210, 38, 235, 149, 98, 24, 151, 176, 46, 189, 105, 204,
];

const ALGORITHM_IV: [u8; 16] = [
    163, 4, 178, 38, 98, 17, 92, 224, 200, 65, 44, 68, 66, 48, 108, 70,
];

const WORD_BYTE_BASES: [[u8; 8]; 4] = [
    [231, 5, 163, 92, 178, 146, 173, 130],
    [73, 83, 134, 215, 223, 33, 160, 64],
    [121, 87, 236, 63, 73, 239, 240, 188],
    [159, 126, 245, 195, 204, 29, 80, 50],
];

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    #[test]
    fn zero_cipher_matches_independent_plaintext_and_consumer_fingerprints() {
        let plain = decrypt_adi_stored_retained(&[0; 272]);
        assert_eq!(
            Sha256::digest(plain).as_slice(),
            &[
                255, 23, 80, 71, 18, 116, 174, 94, 64, 177, 69, 13, 42, 159, 100, 253, 204, 179,
                165, 17, 189, 207, 208, 200, 243, 115, 58, 52, 219, 102, 204, 208
            ]
        );
        let words = prepare_adi_stored_retained_consumer_prefix(&[0; 272]);
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        assert_eq!(
            Sha256::digest(bytes).as_slice(),
            &[
                7, 179, 158, 36, 80, 44, 236, 219, 125, 43, 129, 71, 8, 119, 235, 240, 151, 152,
                230, 204, 120, 171, 194, 49, 56, 123, 4, 6, 60, 217, 179, 23
            ]
        );
    }
}
