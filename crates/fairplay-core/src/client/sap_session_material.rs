//! Portable initialization material for SAP setup processing.

use super::SapSetupSeedMaterial;
use std::fmt;

/// Session words and packed setup initialization material from the same exchange.
/// Debug redacts both values. The material layout is for the native setup consumer.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSetupSessionMaterial {
    words: [u32; 4],
    material: [u8; 680],
}

impl SapSetupSessionMaterial {
    /// Borrow the four upstream session words used in setup table derivation.
    pub fn words(&self) -> &[u32; 4] {
        &self.words
    }

    /// Explicitly borrow the private initialization material for setup processing.
    pub fn expose(&self) -> &[u8; 680] {
        &self.material
    }
}

impl fmt::Debug for SapSetupSessionMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSetupSessionMaterial([redacted])")
    }
}

pub(super) fn decode_session_words(packed: &[u8; 696]) -> [u32; 4] {
    std::array::from_fn(|i| u32::from_le_bytes(packed[4 * i..4 * i + 4].try_into().unwrap()))
}

/// Derive setup initialization material from one exchange's logical imports.
///
/// The source must use the first setup-import byte basis; raw generator output
/// is not interchangeable with it. Supply the matching imported server seed.
/// This preserves session-stage material needed beyond the four session words,
/// with no original executable, runtime address or captured account snapshot.
/// The setup block transform and complete response validation remain separate.
pub fn derive_sap_setup_session_material(
    source: &[u8; 16],
    seed: &SapSetupSeedMaterial,
) -> SapSetupSessionMaterial {
    let packed = super::sap_session_material_generated::derive_session_bytes(source, seed.expose());
    SapSetupSessionMaterial {
        words: decode_session_words(&packed),
        material: std::array::from_fn(|i| packed[16 + i]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_words_and_material_match_all_fresh_original_instruction_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_session_material_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 32);
        for case in cases {
            let source =
                std::array::from_fn(|i| u8::try_from(case["source"][i].as_u64().unwrap()).unwrap());
            let seed =
                std::array::from_fn(|i| u8::try_from(case["seed"][i].as_u64().unwrap()).unwrap());
            let packed =
                super::super::sap_session_material_generated::derive_session_bytes(&source, &seed);
            let expected_words =
                std::array::from_fn(|i| u32::try_from(case["words"][i].as_u64().unwrap()).unwrap());
            assert_eq!(decode_session_words(&packed), expected_words);
            let expected_material: Vec<u8> = case["material"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(&packed[16..], expected_material.as_slice());
        }
    }

    #[test]
    fn session_material_debug_redacts_words_and_bytes() {
        let state = SapSetupSessionMaterial {
            words: [0x1234_5678; 4],
            material: [0x5a; 680],
        };
        assert_eq!(format!("{state:?}"), "SapSetupSessionMaterial([redacted])");
        assert_eq!(state.words(), &[0x1234_5678; 4]);
        assert_eq!(state.expose().len(), 680);
    }
}
