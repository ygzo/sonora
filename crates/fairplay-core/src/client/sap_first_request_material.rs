//! Coherent portable policy for the first five generated request spans.
use super::{SapFirstRequestSources, SapSessionRandomGenerator, SapSessionSourceEncoding};

/// Select source encodings and the raw-record suffix from one fresh policy word.
/// The word models an aligned constructor location arithmetically, without
/// dereferencing it. No original address or captured default is needed. Which
/// policy choices a fresh service accepts remains unverified.
#[derive(Clone)]
pub struct SapFirstRequestSourcePolicy {
    initial: SapSessionSourceEncoding,
    fifth_masks: [u8; 20],
    suffix_variant: u8,
    mask_seed_storage_low: u32,
}
impl std::fmt::Debug for SapFirstRequestSourcePolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapFirstRequestSourcePolicy([redacted])")
    }
}
impl SapFirstRequestSourcePolicy {
    pub(super) fn mask_seed_storage_low(&self) -> u32 {
        self.mask_seed_storage_low
    }

    /// Reject words lacking the observed sixteen-byte constructor alignment.
    pub fn from_virtual_constructor(constructor_word: u32, encoding_word: u32) -> Option<Self> {
        if constructor_word & 15 != 0 {
            return None;
        }
        Some(Self {
            initial: SapSessionSourceEncoding::from_virtual_storage(
                constructor_word.wrapping_sub(0x4610),
                encoding_word,
            ),
            fifth_masks: super::sap_session_source::source_masks(
                constructor_word.wrapping_sub(0x4600),
                encoding_word,
            ),
            suffix_variant: ((constructor_word >> 4) & 15) as u8,
            mask_seed_storage_low: constructor_word.wrapping_sub(0x4a60),
        })
    }
}

/// Own all five initial spans and their matching suffix variant.
/// This supports the body and unmasked 235-byte data block. Mask generation,
/// public-key processing, full request assembly and provisioning remain separate.
#[derive(Clone)]
pub struct SapFirstRequestMaterial {
    sources: SapFirstRequestSources,
    fifth: [u8; 20],
    suffix_variant: u8,
}
impl std::fmt::Debug for SapFirstRequestMaterial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapFirstRequestMaterial([redacted])")
    }
}
impl SapFirstRequestMaterial {
    /// Authenticate the encrypted body with this exchange's fifth generated span.
    pub fn trailer(&self) -> [u8; 20] {
        compute_sap_first_request_trailer(&self.body(), &self.fifth)
    }

    pub fn sources(&self) -> &SapFirstRequestSources {
        &self.sources
    }
    pub fn body(&self) -> [u8; 48] {
        self.sources
            .build_body(self.suffix_variant)
            .expect("policy variant is in range")
    }
    /// Construct the logical data block before the still-unresolved masking stage.
    pub fn component_data_block(&self) -> [u8; 235] {
        build_sap_request_component_data_block(&self.sources.request_encryption_key(), &self.fifth)
    }
}

/// Build SHA1(empty) || zero padding || 01 || third span || fifth span.
/// This is the verified unmasked data-block layout, not the 256-byte wire component.
pub fn build_sap_request_component_data_block(third: &[u8; 16], fifth: &[u8; 20]) -> [u8; 235] {
    use sha1::{Digest, Sha1};
    let mut block = [0u8; 235];
    block[..20].copy_from_slice(&Sha1::digest([]));
    block[198] = 1;
    block[199..215].copy_from_slice(third);
    block[215..].copy_from_slice(fifth);
    block
}

/// Expand an explicit twenty-byte seed to the recovered 235-byte data-block mask.
/// This is SHA-1 MGF1 with a big-endian counter beginning at zero. The separate
/// seed producer and subsequent seed masking/public-key operation remain unresolved.
pub fn derive_sap_request_component_data_mask(seed: &[u8; 20]) -> [u8; 235] {
    use sha1::{Digest, Sha1};
    let mut mask = [0u8; 235];
    for (counter, chunk) in mask.chunks_mut(20).enumerate() {
        let mut hash = Sha1::new();
        hash.update(seed);
        hash.update((counter as u32).to_be_bytes());
        let digest = hash.finalize();
        chunk.copy_from_slice(&digest[..chunk.len()]);
    }
    mask
}

/// Compute the recovered first-request trailer: HMAC-SHA1 over the encrypted
/// 48-byte body, keyed by the fifth generated twenty-byte span. This authenticates
/// that body only; it does not authenticate the server, header or certificate.
pub fn compute_sap_first_request_trailer(body: &[u8; 48], fifth: &[u8; 20]) -> [u8; 20] {
    super::message_authentication::hmac_sha1(body, fifth)
}

/// Generate all five spans atomically from the current generator position.
/// Call before any setup fills. Explicit caller inputs determine policy and
/// reseeding. Failure leaves the supplied generator unchanged.
pub fn generate_sap_first_request_material(
    generator: &mut SapSessionRandomGenerator,
    policy: &SapFirstRequestSourcePolicy,
) -> Option<SapFirstRequestMaterial> {
    let mut candidate = generator.clone();
    let sources = super::generate_sap_first_request_sources(&mut candidate, &policy.initial)?;
    let fifth =
        super::sap_session_source::collect_source(|| candidate.next_word(), &policy.fifth_masks)?;
    *generator = candidate;
    Some(SapFirstRequestMaterial {
        sources,
        fifth,
        suffix_variant: policy.suffix_variant,
    })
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
    fn five_span_generation_matches_fresh_original_acceptance_and_wire_body() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_five_source_fresh_vectors.json"
        ))
        .unwrap();
        let wire: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_coherent_generator_wire_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for (case, wire) in cases
            .as_array()
            .unwrap()
            .iter()
            .zip(wire.as_array().unwrap())
        {
            assert_eq!(case["first_generated"], wire["first_generated"]);
            assert_eq!(case["second_generated"], wire["second_generated"]);
            assert_eq!(case["auxiliary_generated"], wire["third_generated"]);
            assert_eq!(case["material_generated"], wire["fourth_generated"]);
            let mut generator = SapSessionRandomGenerator::from_fresh_inputs(
                &words(&case["entropy"]),
                case["seconds_low"].as_u64().unwrap() as u32,
                case["microseconds_low"].as_u64().unwrap() as u32,
                &words(&case["seed_word_xors"]),
            );
            let policy = SapFirstRequestSourcePolicy::from_virtual_constructor(
                case["constructor_word"].as_u64().unwrap() as u32,
                case["encoding_word"].as_u64().unwrap() as u32,
            )
            .unwrap();
            let result = generate_sap_first_request_material(&mut generator, &policy).unwrap();
            assert_eq!(result.fifth, bytes(&case["fifth_generated"]));
            assert_eq!(result.body(), bytes(&wire["wire_body"]));
            assert_eq!(
                result.component_data_block(),
                build_sap_request_component_data_block(
                    &bytes(&case["auxiliary_generated"]),
                    &bytes(&case["fifth_generated"])
                )
            );
            assert_eq!(
                generator.remaining_words_before_reseed(),
                5121 - words::<5>(&case["words_per_fill"]).iter().sum::<u32>() as usize
            );
            assert_eq!(
                format!("{:?}", result),
                "SapFirstRequestMaterial([redacted])"
            );
            assert_eq!(
                format!("{:?}", policy),
                "SapFirstRequestSourcePolicy([redacted])"
            );
        }
    }
    #[test]
    fn data_block_matches_fresh_original_copy_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_component256_data_block_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            assert_eq!(
                build_sap_request_component_data_block(
                    &bytes(&case["third_generated"]),
                    &bytes(&case["fifth_generated"])
                ),
                bytes(&case["data_block"])
            );
        }
    }
    #[test]
    fn data_mask_matches_original_expansion_for_fresh_seeds() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_component256_mgf1_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            assert_eq!(
                derive_sap_request_component_data_mask(&bytes(&case["seed"])),
                bytes(&case["mask"])
            );
        }
    }

    #[test]
    fn trailer_matches_original_with_fresh_body_and_fifth_span() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_trailer_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            assert_eq!(
                compute_sap_first_request_trailer(&bytes(&case["body"]), &bytes(&case["key"])),
                bytes(&case["trailer"])
            );
        }
    }

    #[test]
    fn policy_rejects_misalignment_and_generation_rolls_back_all_five_spans() {
        assert!(SapFirstRequestSourcePolicy::from_virtual_constructor(1, 2).is_none());
        let policy = SapFirstRequestSourcePolicy::from_virtual_constructor(0, 2).unwrap();
        let mut generator =
            SapSessionRandomGenerator::from_fresh_inputs(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]);
        while generator.remaining_words_before_reseed() > 20 {
            generator.next_word().unwrap();
        }
        let mut before = generator.clone();
        assert!(generate_sap_first_request_material(&mut generator, &policy).is_none());
        assert_eq!(generator.remaining_words_before_reseed(), 20);
        for _ in 0..20 {
            assert_eq!(generator.next_word(), before.next_word());
        }
    }
}
