//! Session words from the shared native setup initialization calculation.

/// Derive four upstream setup words from the first setup-import byte basis.
/// Raw generator output uses a different basis. These words do not depend on the
/// server seed; use `derive_sap_setup_session_material` to also retain the
/// seed-dependent material needed by later setup processing.
pub fn derive_sap_setup_session_words(source: &[u8; 16]) -> [u32; 4] {
    // The word prefix is independent of the unused seed argument.
    let packed = super::sap_session_material_generated::derive_session_bytes(source, &[0; 16]);
    super::sap_session_material::decode_session_words(&packed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_setup_words_match_all_fresh_original_instruction_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_session_scalar_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 51);
        for case in cases {
            let source: [u8; 16] =
                std::array::from_fn(|i| u8::try_from(case["source"][i].as_u64().unwrap()).unwrap());
            let expected: [u32; 4] =
                std::array::from_fn(|i| u32::try_from(case["words"][i].as_u64().unwrap()).unwrap());
            assert_eq!(derive_sap_setup_session_words(&source), expected);
        }
    }
}
