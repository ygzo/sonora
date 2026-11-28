//! Four-span source ownership for the first SAP client request body.
use super::{SapRequestBodySources, SapSessionRandomGenerator, SapSessionSourceEncoding};

/// Own the four initial generated spans needed by recovered request-body processing.
/// The first span also supplies setup import; the second supplies the existing
/// setup comparison reference. This owns logical bytes, without an Android handle,
/// original address or captured snapshot. It does not provision an account.
#[derive(Clone)]
pub struct SapFirstRequestSources {
    first: [u8; 16],
    second: [u8; 16],
    body_sources: SapRequestBodySources,
}

impl std::fmt::Debug for SapFirstRequestSources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapFirstRequestSources([redacted])")
    }
}

impl SapFirstRequestSources {
    /// Own four stored-generation spans from one exchange. This pure constructor
    /// does not enforce source generation's encoded-zero rejection.
    pub fn from_generated_spans(
        first: &[u8; 16],
        second: &[u8; 16],
        third: &[u8; 16],
        fourth: &[u8; 16],
    ) -> Self {
        Self {
            first: *first,
            second: *second,
            body_sources: SapRequestBodySources::from_generated_spans(third, fourth),
        }
    }

    pub(super) fn request_iv(&self) -> [u8; 16] {
        *self.body_sources.expose().1
    }

    pub(super) fn request_encryption_key(&self) -> [u8; 16] {
        self.body_sources
            .expose()
            .0
            .map(|v| v.wrapping_mul(167).wrapping_add(18))
    }

    /// Convert the first generated span for native setup material/payload processing.
    pub fn setup_import_source(&self) -> [u8; 16] {
        super::import_sap_setup_session_source(&self.first)
    }

    /// Retain the second generated span for the recovered setup comparison gate.
    pub fn setup_reference(&self) -> super::SapSessionSourceReference {
        super::SapSessionSourceReference::from_generated_source(&self.second)
    }

    /// Construct the raw record with an explicit, supported suffix variant.
    /// The variant policy and protocol role have the limits documented by
    /// `build_sap_first_request_raw_record`.
    pub fn build_raw_record(&self, suffix_variant: u8) -> Option<[u8; 48]> {
        super::build_sap_first_request_raw_record(&self.first, &self.second, suffix_variant)
    }

    /// Produce the complete 48-byte wire body from these four generated spans.
    /// This includes raw-record assembly, affine decoding and AES-128-CBC. It does not
    /// produce the surrounding request, trailer or authenticate a session.
    pub fn build_body(&self, suffix_variant: u8) -> Option<[u8; 48]> {
        self.body_sources
            .build_body(&self.build_raw_record(suffix_variant)?)
    }
}

/// Generate the four initial spans from the generator's current position.
///
/// Call before the initial session/setup fills. Caller-supplied fresh entropy,
/// clocks, seed mutations and encoding remain explicit policy. This selects no
/// captured default, performs no automatic reseed and proves no service acceptance.
///
/// Commits the generator only if all four spans complete. `None` leaves it
/// unchanged when fresh inputs are needed. This atomicity is a native API contract.
pub fn generate_sap_first_request_sources(
    generator: &mut SapSessionRandomGenerator,
    encoding: &SapSessionSourceEncoding,
) -> Option<SapFirstRequestSources> {
    let mut candidate = generator.clone();
    let first = super::generate_sap_setup_session_source(&mut candidate, encoding)?;
    let second = super::generate_sap_setup_session_source(&mut candidate, encoding)?;
    let body_sources = super::generate_sap_request_body_sources(&mut candidate, encoding)?;
    let result = SapFirstRequestSources {
        first,
        second,
        body_sources,
    };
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
    fn fresh_initialization_generates_complete_body_matching_original_stages() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_generator_wire_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        for case in cases.as_array().unwrap() {
            let input = &case["generation_inputs"];
            let mut generator = SapSessionRandomGenerator::from_fresh_inputs(
                &words(&input["entropy"]),
                input["seconds_low"].as_u64().unwrap() as u32,
                input["microseconds_low"].as_u64().unwrap() as u32,
                &words(&input["seed_word_xors"]),
            );
            let encoding = SapSessionSourceEncoding::from_virtual_storage(
                input["virtual_storage_low"].as_u64().unwrap() as u32,
                input["encoding_word"].as_u64().unwrap() as u32,
            );
            let sources = generate_sap_first_request_sources(&mut generator, &encoding).unwrap();
            assert_eq!(sources.first, bytes(&case["first_generated"]));
            assert_eq!(sources.second, bytes(&case["second_generated"]));
            let variant = case["variant"].as_u64().unwrap() as u8;
            assert_eq!(
                sources.build_raw_record(variant),
                Some(bytes(&case["raw_record"]))
            );
            assert_eq!(sources.build_body(variant), Some(bytes(&case["wire_body"])));
            assert_eq!(
                generator.remaining_words_before_reseed(),
                5121 - words::<4>(&input["words_per_fill"]).iter().sum::<u32>() as usize
            );
            assert_eq!(
                format!("{:?}", sources),
                "SapFirstRequestSources([redacted])"
            );
        }
    }

    #[test]
    fn four_owned_spans_feed_all_variant_original_wire_body_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_raw_record_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let sources = SapFirstRequestSources::from_generated_spans(
                &bytes(&case["first_generated"]),
                &bytes(&case["second_generated"]),
                &bytes(&case["third_generated"]),
                &bytes(&case["fourth_generated"]),
            );
            assert_eq!(
                sources.build_body(case["variant"].as_u64().unwrap() as u8),
                Some(bytes(&case["wire_body"]))
            );
        }
    }

    #[test]
    fn four_span_generation_rolls_back_at_reseed_boundary() {
        let mut generator =
            SapSessionRandomGenerator::from_fresh_inputs(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]);
        while generator.remaining_words_before_reseed() > 14 {
            generator.next_word().unwrap();
        }
        let mut before = generator.clone();
        let encoding = SapSessionSourceEncoding::from_virtual_storage(0xffff_fff8, 0x1234_5678);
        assert!(generate_sap_first_request_sources(&mut generator, &encoding).is_none());
        assert_eq!(generator.remaining_words_before_reseed(), 14);
        for _ in 0..14 {
            assert_eq!(generator.next_word(), before.next_word());
        }
        assert!(generator.needs_fresh_inputs());
    }
}
