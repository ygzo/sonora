//! First normalized SAP setup-table parameters from explicit logical inputs.

use super::{SapSetupFeedbackState, SapSetupSeedMaterial};

/// Derive the first setup table family's `(index_xor, word_xor)` parameters.
///
/// Supply terminal payload feedback, the four session words returned by
/// `derive_sap_setup_session_words`, the imported seed material, and the matching
/// prepared payload's prefix. Every input must belong to the same setup exchange.
/// At most four prepared bytes are read; insufficient prefix input returns None.
///
/// The calculation includes seed initialization, the sixteen-byte seed mixer,
/// the subsequent seed-prefix extension, and first-family operand normalization.
/// It requires no original binary, runtime address, or captured account data.
/// Uses the shared eight-family calculation; see
/// `derive_sap_setup_table_parameters` for all families. Complete response
/// validation remains separate.
pub fn derive_sap_first_setup_table_parameters(
    feedback: &SapSetupFeedbackState,
    session_words: &[u32; 4],
    material: &SapSetupSeedMaterial,
    prepared_prefix: &[u8],
) -> Option<(u8, u32)> {
    super::sap_first_table_parameters_generated::derive_first_parameter_words(
        feedback.expose(),
        session_words,
        material.expose(),
        prepared_prefix,
    )
}

#[cfg(test)]
mod tests {
    use super::super::sap_first_table_parameters_generated::derive_first_parameter_words;

    #[test]
    fn first_table_parameters_match_all_fresh_original_paths() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_first_table_parameters_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 64);
        let mut pairs = [[false; 4]; 4];
        for case in cases {
            let feedback = std::array::from_fn(|i| {
                u32::try_from(case["feedback"][i].as_u64().unwrap()).unwrap()
            });
            let words = std::array::from_fn(|i| {
                u32::try_from(case["session_words"][i].as_u64().unwrap()).unwrap()
            });
            let seed =
                std::array::from_fn(|i| u8::try_from(case["seed"][i].as_u64().unwrap()).unwrap());
            let prefix: Vec<u8> = case["prepared_prefix"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            let expected = (
                u8::try_from(case["parameters"][0].as_u64().unwrap()).unwrap(),
                u32::try_from(case["parameters"][1].as_u64().unwrap()).unwrap(),
            );
            let initial_count = case["initial_prefix_count"].as_u64().unwrap() as usize;
            let seed_count = case["seed_prefix_count"].as_u64().unwrap() as usize;
            assert_eq!(
                derive_first_parameter_words(&feedback, &words, &seed, &prefix),
                Some(expected)
            );
            assert_eq!(
                derive_first_parameter_words(&feedback, &words, &seed, &prefix[..initial_count]),
                Some(expected)
            );
            for n in 0..initial_count {
                assert_eq!(
                    derive_first_parameter_words(&feedback, &words, &seed, &prefix[..n]),
                    None
                );
            }
            pairs[initial_count - 1][seed_count - 1] = true;
        }
        assert!(pairs.into_iter().flatten().all(|value| value));
    }
}
