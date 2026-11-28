//! Generation of the two additional spans consumed by first-request body processing.
use super::{SapSessionRandomGenerator, SapSessionSourceEncoding};

/// Owned request-body auxiliary/material spans in their consumer byte bases.
///
/// These follow the third and fourth generator fills in the recovered initial
/// request path. The first two fills serve setup/session storage and must already
/// have been consumed by the caller. This object does not own the raw 48-byte
/// body input, generate a full request, provision an account or authenticate it.
#[derive(Clone)]
pub struct SapRequestBodySources {
    auxiliary: [u8; 16],
    material: [u8; 16],
}

impl std::fmt::Debug for SapRequestBodySources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapRequestBodySources([redacted])")
    }
}

impl SapRequestBodySources {
    /// Convert stored-generation spans three and four to the request-consumer bases.
    /// This pure conversion accepts all bytes; generation's encoded-zero rejection
    /// is enforced by the source generator, rather than by this copy operation.
    pub fn from_generated_spans(third: &[u8; 16], fourth: &[u8; 16]) -> Self {
        Self {
            auxiliary: third.map(|v| v.wrapping_mul(23).wrapping_add(98)),
            material: *fourth,
        }
    }

    /// Explicitly borrow the auxiliary and material spans for the same exchange.
    pub fn expose(&self) -> (&[u8; 16], &[u8; 16]) {
        (&self.auxiliary, &self.material)
    }

    /// Build the 48-byte wire body with the matching, separately produced raw body.
    /// This does not construct or authenticate the surrounding request.
    pub fn build_body(&self, body_source: &[u8; 48]) -> Option<[u8; 48]> {
        super::sap_request_pipeline::build_sap_first_request_body_from_sources(
            body_source,
            &self.auxiliary,
            &self.material,
        )
    }
}

/// Generate the next two spans and convert them to first-request body sources.
///
/// The caller positions the generator after the first two session/setup fills.
/// The observed path reuses the same generation-storage encoding for these two
/// fills. Encoding, fresh entropy/time and seed mutations remain explicit caller
/// policy; this function selects no default and establishes no service acceptance.
///
/// Returns `None` without advancing the generator if either complete span needs
/// fresh inputs. The caller manages reseeding. Atomicity across both spans is a
/// native API contract, not a claim about the original wrapper's failure behavior.
pub fn generate_sap_request_body_sources(
    generator: &mut SapSessionRandomGenerator,
    encoding: &SapSessionSourceEncoding,
) -> Option<SapRequestBodySources> {
    let mut candidate = generator.clone();
    let third = super::generate_sap_setup_session_source(&mut candidate, encoding)?;
    let fourth = super::generate_sap_setup_session_source(&mut candidate, encoding)?;
    let result = SapRequestBodySources::from_generated_spans(&third, &fourth);
    *generator = candidate;
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bytes<const N: usize>(value: &serde_json::Value) -> [u8; N] {
        assert_eq!(value.as_array().unwrap().len(), N);
        std::array::from_fn(|i| u8::try_from(value[i].as_u64().unwrap()).unwrap())
    }
    fn words<const N: usize>(value: &serde_json::Value) -> [u32; N] {
        assert_eq!(value.as_array().unwrap().len(), N);
        std::array::from_fn(|i| u32::try_from(value[i].as_u64().unwrap()).unwrap())
    }

    #[test]
    fn fresh_generation_sequence_matches_original_acceptance_and_request_copies() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_generated_source_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            let mut generator = SapSessionRandomGenerator::from_fresh_inputs(
                &words(&case["entropy"]),
                case["seconds_low"].as_u64().unwrap() as u32,
                case["microseconds_low"].as_u64().unwrap() as u32,
                &words(&case["seed_word_xors"]),
            );
            let encoding = SapSessionSourceEncoding::from_virtual_storage(
                case["virtual_storage_low"].as_u64().unwrap() as u32,
                case["encoding_word"].as_u64().unwrap() as u32,
            );
            assert_eq!(
                super::super::generate_sap_setup_session_source(&mut generator, &encoding),
                Some(bytes(&case["first_generated"]))
            );
            assert_eq!(
                super::super::generate_sap_setup_session_source(&mut generator, &encoding),
                Some(bytes(&case["second_generated"]))
            );
            let before = generator.remaining_words_before_reseed();
            let result = generate_sap_request_body_sources(&mut generator, &encoding).unwrap();
            let (auxiliary, material) = result.expose();
            assert_eq!(*auxiliary, bytes(&case["auxiliary_source"]));
            assert_eq!(*material, bytes(&case["material_source"]));
            let counts = words::<4>(&case["words_per_fill"]);
            assert_eq!(
                before - generator.remaining_words_before_reseed(),
                (counts[2] + counts[3]) as usize
            );
            assert_eq!(
                generator.remaining_words_before_reseed(),
                5121 - counts.iter().sum::<u32>() as usize
            );
            assert_eq!(format!("{:?}", result), "SapRequestBodySources([redacted])");
        }
    }

    #[test]
    fn generated_source_bases_feed_complete_wire_body() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_source_to_wire_body_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let auxiliary = bytes::<16>(&case["auxiliary_source"]);
            let generated_third = auxiliary.map(|v| v.wrapping_mul(167).wrapping_add(18));
            let result = SapRequestBodySources::from_generated_spans(
                &generated_third,
                &bytes(&case["material_source"]),
            );
            assert_eq!(
                result.build_body(&bytes(&case["raw_body"])),
                Some(bytes(&case["wire_body"]))
            );
        }
    }

    #[test]
    fn two_span_generation_does_not_commit_only_first_span_at_reseed_boundary() {
        let mut generator =
            SapSessionRandomGenerator::from_fresh_inputs(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]);
        while generator.remaining_words_before_reseed() > 6 {
            generator.next_word().unwrap();
        }
        let mut before = generator.clone();
        let encoding = SapSessionSourceEncoding::from_virtual_storage(0xffff_fff8, 0x1234_5678);
        assert!(generate_sap_request_body_sources(&mut generator, &encoding).is_none());
        assert_eq!(generator.remaining_words_before_reseed(), 6);
        for _ in 0..6 {
            assert_eq!(generator.next_word(), before.next_word());
        }
        assert!(generator.needs_fresh_inputs());
    }
}
