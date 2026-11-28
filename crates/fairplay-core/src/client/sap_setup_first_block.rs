//! Native first-block consumer for prepared SAP setup payloads.

use super::{SapSetupFeedbackState, SapSetupSeedMaterial};

/// Transform the first sixteen prepared bytes of one setup exchange.
///
/// Supply the terminal feedback state from preparing the complete payload,
/// the session source in its first setup-import byte basis, the matching
/// imported seed, and that prepared payload's first block. Raw generator output
/// uses a different source basis. Every input must belong to the same exchange.
///
/// This includes session initialization, seed mixing, table parameter derivation
/// and first-block consumption. Immutable table lookups are checked; an access
/// outside the recovered domain returns `None`. Requires no original executable,
/// runtime address or captured account snapshot.
///
/// Subsequent blocks carry additional state: independently calling this function
/// on each chunk does not transform a continuous payload. Use
/// `transform_sap_setup_prepared_payload` for that operation. Response
/// authentication and retained-pool construction remain separate stages.
pub fn transform_sap_setup_first_block(
    feedback: &SapSetupFeedbackState,
    session_source: &[u8; 16],
    seed: &SapSetupSeedMaterial,
    prepared_block: &[u8; 16],
) -> Option<[u8; 16]> {
    super::sap_setup_first_block_generated::transform_first_block(
        feedback.expose(),
        session_source,
        seed.expose(),
        prepared_block,
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn first_setup_block_matches_all_fresh_original_instruction_paths() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_block_fresh_original_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 16);
        let mut pairs = [[false; 4]; 4];
        for case in cases {
            let feedback = std::array::from_fn(|i| {
                u32::try_from(case["feedback"][i].as_u64().unwrap()).unwrap()
            });
            let source =
                std::array::from_fn(|i| u8::try_from(case["source"][i].as_u64().unwrap()).unwrap());
            let seed =
                std::array::from_fn(|i| u8::try_from(case["seed"][i].as_u64().unwrap()).unwrap());
            let prepared = std::array::from_fn(|i| {
                u8::try_from(case["prepared"][i].as_u64().unwrap()).unwrap()
            });
            let expected =
                std::array::from_fn(|i| u8::try_from(case["output"][i].as_u64().unwrap()).unwrap());
            assert_eq!(
                super::super::sap_setup_first_block_generated::transform_first_block(
                    &feedback, &source, &seed, &prepared
                ),
                Some(expected)
            );
            let initial = case["initial_prefix_count"].as_u64().unwrap() as usize;
            let seed_count = case["seed_prefix_count"].as_u64().unwrap() as usize;
            pairs[initial - 1][seed_count - 1] = true;
        }
        assert!(pairs.into_iter().flatten().all(|v| v));
    }
}
