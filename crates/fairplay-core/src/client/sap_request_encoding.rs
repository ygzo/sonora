//! First-request OAEP message and public operation with an explicit modulus.
use super::{SapFirstRequestMaterial, SapFirstRequestSourcePolicy, SapSessionRandomGenerator};

/// Own the initial five spans and the separate sixth fill used as the OAEP seed.
/// This contains logical material, not an Android handle or captured snapshot.
/// Public exponentiation uses an explicit caller modulus. Full request assembly
/// and fresh provisioning remain separate.
#[derive(Clone)]
pub struct SapFirstRequestEncodedMaterial {
    initial: SapFirstRequestMaterial,
    mask_seed: [u8; 20],
}
impl std::fmt::Debug for SapFirstRequestEncodedMaterial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapFirstRequestEncodedMaterial([redacted])")
    }
}
impl SapFirstRequestEncodedMaterial {
    /// Build the complete first client request with a pinned-chain-checked
    /// recipient. All cryptographic values come from this material owner.
    /// This creates request bytes; it does not send them or provision an account.
    pub fn build_request(&self, certificate: &super::SapSetupCertificate) -> Option<Vec<u8>> {
        let encrypted = self.encrypted_component(certificate.modulus())?;
        build_sap_first_request_envelope(
            certificate.serial(),
            &encrypted,
            &self.initial.sources().request_iv(),
            &self.body(),
            &self.initial.trailer(),
        )
    }

    /// Encrypt this exchange's representative with an explicit public modulus.
    /// This validates arithmetic bounds only, not a certificate or server identity.
    pub fn encrypted_component(&self, modulus: &[u8; 256]) -> Option<[u8; 256]> {
        encrypt_sap_request_component_message(&self.encoded_component_message(), modulus)
    }

    pub fn initial_material(&self) -> &SapFirstRequestMaterial {
        &self.initial
    }
    pub fn body(&self) -> [u8; 48] {
        self.initial.body()
    }
    /// Return the 256-byte encoded message before modular arithmetic.
    pub fn encoded_component_message(&self) -> [u8; 256] {
        encode_data_block(&self.initial.component_data_block(), &self.mask_seed)
    }
}

fn encode_data_block(data_block: &[u8; 235], seed: &[u8; 20]) -> [u8; 256] {
    use sha1::{Digest, Sha1};
    let data_mask = super::derive_sap_request_component_data_mask(seed);
    let masked: [u8; 235] = std::array::from_fn(|i| data_block[i] ^ data_mask[i]);
    let mut hash = Sha1::new();
    hash.update(masked);
    hash.update([0u8; 4]);
    let seed_mask = hash.finalize();
    let mut encoded = [0u8; 256];
    for i in 0..20 {
        encoded[1 + i] = seed[i] ^ seed_mask[i];
    }
    encoded[21..].copy_from_slice(&masked);
    encoded
}

/// Encode the 36-byte third-span/fifth-span message with SHA-1 OAEP, MGF1-SHA-1,
/// an empty label and an explicit separate twenty-byte seed. Returns the complete
/// 256-byte representative; this is not the encrypted wire component.
pub fn encode_sap_request_component_message(
    third: &[u8; 16],
    fifth: &[u8; 20],
    seed: &[u8; 20],
) -> [u8; 256] {
    encode_data_block(
        &super::build_sap_request_component_data_block(third, fifth),
        seed,
    )
}

/// Assemble the recovered first client request from explicitly supplied fields.
/// Layout: 01, serial length, serial, RSA component, IV, BE32(48), body, trailer.
/// Serial lengths outside 1..=20 are rejected. This is a framing helper: callers
/// must supply values from the same exchange and independently verify the
/// certificate. Prefer the material owner's build_request method for that path.
pub fn build_sap_first_request_envelope(
    serial: &[u8],
    encrypted_component: &[u8; 256],
    iv: &[u8; 16],
    body: &[u8; 48],
    trailer: &[u8; 20],
) -> Option<Vec<u8>> {
    if serial.is_empty() || serial.len() > 20 {
        return None;
    }
    let mut packet = Vec::with_capacity(346 + serial.len());
    packet.extend_from_slice(&[1, serial.len() as u8]);
    packet.extend_from_slice(serial);
    packet.extend_from_slice(encrypted_component);
    packet.extend_from_slice(iv);
    packet.extend_from_slice(&48u32.to_be_bytes());
    packet.extend_from_slice(body);
    packet.extend_from_slice(trailer);
    Some(packet)
}

/// Apply the observed public exponent 65537 to a 256-byte encoded message.
///
/// The modulus is explicit caller input; no original binary, runtime address or
/// captured public-key default is required. Reject a modulus lacking the observed
/// 2048-bit width or oddness, and reject representatives at or above the modulus.
/// This is arithmetic validation, not certificate validation or service acceptance.
pub fn encrypt_sap_request_component_message(
    encoded_message: &[u8; 256],
    modulus: &[u8; 256],
) -> Option<[u8; 256]> {
    use num_bigint::BigUint;
    if modulus[0] & 0x80 == 0 || modulus[255] & 1 == 0 {
        return None;
    }
    let modulus = BigUint::from_bytes_be(modulus);
    let message = BigUint::from_bytes_be(encoded_message);
    if message >= modulus {
        return None;
    }
    let value = message
        .modpow(&BigUint::from(65537u32), &modulus)
        .to_bytes_be();
    let mut output = [0u8; 256];
    output[256 - value.len()..].copy_from_slice(&value);
    Some(output)
}

/// Generate the six initial request spans from one fresh stream, atomically.
///
/// The separate encoding word applies only to the sixth fill. The supplied policy
/// determines its storage word from the same virtual constructor as the first
/// five fills. No original address is dereferenced and no captured policy is
/// selected. The caller manages fresh initialization and reseeding. Returns None
/// without advancing the generator when any fill reaches its reseed boundary.
pub fn generate_sap_first_request_encoded_material(
    generator: &mut SapSessionRandomGenerator,
    policy: &SapFirstRequestSourcePolicy,
    mask_seed_encoding_word: u32,
) -> Option<SapFirstRequestEncodedMaterial> {
    let mut candidate = generator.clone();
    let initial = super::generate_sap_first_request_material(&mut candidate, policy)?;
    let masks = super::sap_session_source::mask_seed_masks(
        policy.mask_seed_storage_low(),
        mask_seed_encoding_word,
    );
    let mask_seed = super::sap_session_source::collect_source(|| candidate.next_word(), &masks)?;
    *generator = candidate;
    Some(SapFirstRequestEncodedMaterial { initial, mask_seed })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bytes<const N: usize>(v: &serde_json::Value) -> [u8; N] {
        assert_eq!(v.as_array().unwrap().len(), N);
        std::array::from_fn(|i| u8::try_from(v[i].as_u64().unwrap()).unwrap())
    }
    fn words<const N: usize>(v: &serde_json::Value) -> [u32; N] {
        assert_eq!(v.as_array().unwrap().len(), N);
        std::array::from_fn(|i| u32::try_from(v[i].as_u64().unwrap()).unwrap())
    }
    #[test]
    fn complete_encoded_message_matches_fresh_original_modular_inputs() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_component256_encoded_message_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            assert_eq!(
                encode_sap_request_component_message(
                    &bytes(&case["third_generated"]),
                    &bytes(&case["fifth_generated"]),
                    &bytes(&case["mask_seed"])
                ),
                bytes(&case["encoded_message"])
            );
        }
    }
    #[test]
    fn initialized_six_fill_stream_matches_original_seed_and_independent_encoding() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_six_source_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        let mut rejections = 0;
        for case in cases.as_array().unwrap() {
            let input = &case["initial_five_inputs"];
            let mut generator = SapSessionRandomGenerator::from_fresh_inputs(
                &words(&input["entropy"]),
                input["seconds_low"].as_u64().unwrap() as u32,
                input["microseconds_low"].as_u64().unwrap() as u32,
                &words(&input["seed_word_xors"]),
            );
            let policy = SapFirstRequestSourcePolicy::from_virtual_constructor(
                input["constructor_word"].as_u64().unwrap() as u32,
                input["encoding_word"].as_u64().unwrap() as u32,
            )
            .unwrap();
            let result = generate_sap_first_request_encoded_material(
                &mut generator,
                &policy,
                case["mask_seed_encoding_word"].as_u64().unwrap() as u32,
            )
            .unwrap();
            assert_eq!(result.mask_seed, bytes(&case["mask_seed"]));
            assert_eq!(
                result.encoded_component_message(),
                bytes(&case["encoded_message"])
            );
            assert_eq!(
                generator.remaining_words_before_reseed(),
                5121 - case["total_words"].as_u64().unwrap() as usize
            );
            assert_eq!(
                format!("{:?}", result),
                "SapFirstRequestEncodedMaterial([redacted])"
            );
            rejections += case["rejected_candidates"].as_u64().unwrap();
        }
        assert!(rejections > 0);
    }
    #[test]
    fn public_operation_matches_independent_fresh_moduli_and_messages() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_public_operation_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            assert_eq!(
                encrypt_sap_request_component_message(
                    &bytes(&case["message"]),
                    &bytes(&case["modulus"])
                ),
                Some(bytes(&case["ciphertext"]))
            );
        }
        let mut modulus = [0u8; 256];
        modulus[0] = 0x80;
        modulus[255] = 1;
        assert!(encrypt_sap_request_component_message(&modulus, &modulus).is_none());
        let mut larger = modulus;
        larger[255] = 2;
        assert!(encrypt_sap_request_component_message(&larger, &modulus).is_none());
        let zero = [0u8; 256];
        assert_eq!(
            encrypt_sap_request_component_message(&zero, &modulus),
            Some(zero)
        );
        modulus[255] = 0;
        assert!(encrypt_sap_request_component_message(&zero, &modulus).is_none());
        modulus[255] = 1;
        modulus[0] = 0x7f;
        assert!(encrypt_sap_request_component_message(&zero, &modulus).is_none());
    }

    #[test]
    fn request_framing_matches_independent_fresh_compositions_and_bounds() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_first_request_envelope_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            let serial: Vec<u8> = case["serial"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            let packet = build_sap_first_request_envelope(
                &serial,
                &bytes(&case["encrypted_component"]),
                &bytes(&case["iv"]),
                &bytes(&case["body"]),
                &bytes(&case["trailer"]),
            )
            .unwrap();
            let expected: Vec<u8> = case["packet"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(packet, expected);
            assert_eq!(packet.len(), 346 + serial.len());
        }
        for serial in [vec![], vec![1; 21]] {
            assert!(build_sap_first_request_envelope(
                &serial, &[0; 256], &[0; 16], &[0; 48], &[0; 20]
            )
            .is_none());
        }
    }

    #[test]
    fn all_six_fills_roll_back_when_sixth_needs_reseed() {
        let mut generator =
            SapSessionRandomGenerator::from_fresh_inputs(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]);
        while generator.remaining_words_before_reseed() > 25 {
            generator.next_word().unwrap();
        }
        let mut before = generator.clone();
        let policy = SapFirstRequestSourcePolicy::from_virtual_constructor(0, 2).unwrap();
        assert!(generate_sap_first_request_encoded_material(&mut generator, &policy, 3).is_none());
        assert_eq!(generator.remaining_words_before_reseed(), 25);
        for _ in 0..25 {
            assert_eq!(generator.next_word(), before.next_word());
        }
    }
}
