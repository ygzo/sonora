//! Derive all setup lookup tables from logical state belonging to one exchange.

use super::{SapSetupFeedbackState, SapSetupSeedMaterial, SapSetupTables};

/// Derive `(index_xors, word_xors)` for all eight setup table families.
///
/// Inputs are terminal payload feedback, the four words returned by
/// `derive_sap_setup_session_words`, imported seed material, and the matching
/// prepared payload's prefix. They must belong to the same setup exchange.
/// At most four prefix bytes are read; a shorter prefix returns `None`.
///
/// Includes both prefix passes, seed mixing, inter-family calculations and
/// operand normalization. Requires no original executable, runtime address or
/// account snapshot. Treat the returned exchange-specific parameters as private.
/// This calculation does not validate the server response or provision an account.
pub fn derive_sap_setup_table_parameters(
    feedback: &SapSetupFeedbackState,
    session_words: &[u32; 4],
    material: &SapSetupSeedMaterial,
    prepared_prefix: &[u8],
) -> Option<([u8; 8], [u32; 8])> {
    super::sap_table_parameters_generated::derive_all_parameter_words(
        feedback.expose(),
        session_words,
        material.expose(),
        prepared_prefix,
    )
}

/// Construct all 2,048 setup table words from one exchange's logical state.
///
/// Uses the same inputs and prefix-length requirements as
/// `derive_sap_setup_table_parameters`. The setup block transform and complete
/// server-response validation remain separate stages.
pub fn derive_sap_setup_tables(
    feedback: &SapSetupFeedbackState,
    session_words: &[u32; 4],
    material: &SapSetupSeedMaterial,
    prepared_prefix: &[u8],
) -> Option<SapSetupTables> {
    let (indices, words) =
        derive_sap_setup_table_parameters(feedback, session_words, material, prepared_prefix)?;
    Some(super::build_sap_setup_tables(&indices, &words))
}

#[cfg(test)]
mod tests {
    use super::super::sap_table_parameters_generated::derive_all_parameter_words;

    #[test]
    fn all_table_parameters_match_fresh_original_constructor_paths() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_all_table_parameters_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 16);
        let mut pairs = [[false; 4]; 4];
        for case in cases {
            let feedback = std::array::from_fn(|i| {
                u32::try_from(case["feedback"][i].as_u64().unwrap()).unwrap()
            });
            let session = std::array::from_fn(|i| {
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
            let indices = std::array::from_fn(|i| {
                u8::try_from(case["index_xors"][i].as_u64().unwrap()).unwrap()
            });
            let words = std::array::from_fn(|i| {
                u32::try_from(case["word_xors"][i].as_u64().unwrap()).unwrap()
            });
            let expected = Some((indices, words));
            let initial = case["initial_prefix_count"].as_u64().unwrap() as usize;
            let seed_count = case["seed_prefix_count"].as_u64().unwrap() as usize;
            assert_eq!(
                derive_all_parameter_words(&feedback, &session, &seed, &prefix),
                expected
            );
            assert_eq!(
                derive_all_parameter_words(&feedback, &session, &seed, &prefix[..initial]),
                expected
            );
            for n in 0..initial {
                assert_eq!(
                    derive_all_parameter_words(&feedback, &session, &seed, &prefix[..n]),
                    None
                );
            }
            pairs[initial - 1][seed_count - 1] = true;
        }
        assert!(pairs.into_iter().flatten().all(|v| v));
    }
}
