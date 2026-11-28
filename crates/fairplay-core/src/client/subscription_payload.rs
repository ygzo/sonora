//! Logical payload operations for the observed subscription-sync profile.
//!
//! These helpers do not generate the fresh plaintext, discover the derivation
//! key, establish entitlement, or send a metadata request.
use super::{Error, MAX_RESPONSE_BYTES};
use aes::cipher::{BlockCipherEncrypt, KeyInit};

/// Derive the payload key from the logical SHA-1 digest's first sixteen bytes.
///
/// The derivation key must belong to the matching protocol profile. Its source
/// remains separate from this operation; no captured account state is embedded.
pub fn derive_native_subscription_payload_key(
    derivation_key: &[u8; 16],
    logical_digest: &[u8; 20],
) -> [u8; 16] {
    let cipher = aes::Aes128::new_from_slice(derivation_key).expect("AES-128 key");
    let mut key = [0; 16];
    key.copy_from_slice(&logical_digest[..16]);
    cipher.encrypt_block((&mut key).into());
    key
}

/// Encrypt all 42 serialized payload blocks, without padding or storage codecs.
///
/// The IV is an immutable protocol constant, independently traced to CoreFP
/// build cc75fb416f3f..., image offset 0xDF0. The header and final HMAC are
/// separate. See native-subscription-payload-verification.json for provenance.
pub fn encrypt_native_subscription_payload(
    plaintext: &[u8; 672],
    payload_key: &[u8; 16],
) -> [u8; 672] {
    let mut output = *plaintext;
    encrypt_blocks(&mut output, payload_key);
    output
}

/// Encrypt an account-dependent payload length using the same native CBC profile.
/// The serializer must already have supplied complete blocks and filler bytes.
pub fn encrypt_native_subscription_blocks(
    plaintext: &[u8],
    payload_key: &[u8; 16],
) -> Result<Vec<u8>, Error> {
    if plaintext.is_empty() || plaintext.len() % 16 != 0 {
        return Err(Error::InvalidInput("native subscription payload length"));
    }
    if plaintext.len() > MAX_RESPONSE_BYTES - 36 {
        return Err(Error::ResponseTooLarge);
    }
    let mut output = plaintext.to_vec();
    encrypt_blocks(&mut output, payload_key);
    Ok(output)
}

fn encrypt_blocks(output: &mut [u8], payload_key: &[u8; 16]) {
    const IV: [u8; 16] = [
        0x26, 0xec, 0x5a, 0xf1, 0x2f, 0x71, 0xab, 0x6a, 0xd2, 0x94, 0x3e, 0xae, 0x68, 0x4d, 0xd8,
        0xc3,
    ];
    let cipher = aes::Aes128::new_from_slice(payload_key).expect("AES-128 key");
    let mut chain = IV;
    for block in output.chunks_exact_mut(16) {
        for (byte, previous) in block.iter_mut().zip(chain) {
            *byte ^= previous;
        }
        cipher.encrypt_block((block).try_into().expect("complete AES block"));
        chain.copy_from_slice(block);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn derivation_uses_the_digest_prefix_in_standard_byte_order() {
        // FIPS-197 AES-128 example; the final four bytes are outside the input block.
        let key = std::array::from_fn(|i| i as u8);
        let mut digest = [0x5a; 20];
        for (i, byte) in digest[..16].iter_mut().enumerate() {
            *byte = i as u8 * 0x11;
        }
        let expected = [
            0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
            0xc5, 0x5a,
        ];
        assert_eq!(
            derive_native_subscription_payload_key(&key, &digest),
            expected
        );
        digest[16..].fill(0xa5);
        assert_eq!(
            derive_native_subscription_payload_key(&key, &digest),
            expected
        );
    }

    #[test]
    fn all_42_blocks_match_the_capture_backed_native_oracle() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("testdata/native_subscription_payload.json"))
                .unwrap();
        let key: [u8; 16] = fixture["synthetic_payload_key"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u8)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let plaintext = std::array::from_fn(|i| (i as u8).wrapping_mul(29).wrapping_add(7));
        let ciphertext = encrypt_native_subscription_payload(&plaintext, &key);
        let digest = Sha256::digest(ciphertext);
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, fixture["ciphertext_sha256"].as_str().unwrap());
        let mac_key = std::array::from_fn(|i| (i as u8).wrapping_mul(13).wrapping_add(7));
        for case in fixture["variable_payloads"].as_array().unwrap() {
            let length = case["plaintext_bytes"].as_u64().unwrap() as usize;
            let ciphertext =
                encrypt_native_subscription_blocks(&plaintext[..length], &key).unwrap();
            let hash: String = Sha256::digest(&ciphertext)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(hash, case["ciphertext_sha256"].as_str().unwrap());
            let mut body: Vec<u8> = (0..16).map(|i| i * 3 + 1).collect();
            body.extend_from_slice(&ciphertext);
            let message =
                super::super::finalize_native_subscription_message(&body, &mac_key).unwrap();
            assert_eq!(
                message.len(),
                case["message_bytes"].as_u64().unwrap() as usize
            );
            let hash: String = Sha256::digest(message)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(hash, case["message_sha256"].as_str().unwrap());
        }
    }

    #[test]
    fn variable_payload_and_message_reject_incomplete_blocks() {
        for length in [0, 1, 15, 17, 591, 593] {
            assert!(encrypt_native_subscription_blocks(&vec![0; length], &[0; 16]).is_err());
        }
        for length in [0, 16, 17, 607] {
            assert!(
                super::super::finalize_native_subscription_message(&vec![0; length], &[0; 20])
                    .is_err()
            );
        }
    }
}
