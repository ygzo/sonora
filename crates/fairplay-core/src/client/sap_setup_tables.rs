//! Portable construction of the eight setup block lookup tables.

use std::fmt;

#[path = "sap_setup_tables_data.rs"]
mod data;

/// Eight lookup tables in recovered construction order; Debug hides the words.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSetupTables([[u32; 256]; 8]);

impl SapSetupTables {
    /// Explicitly borrow all eight tables in construction order.
    pub fn expose(&self) -> &[[u32; 256]; 8] {
        &self.0
    }
}

impl fmt::Debug for SapSetupTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSetupTables([redacted])")
    }
}

/// Build the eight setup tables from normalized index and word XOR parameters.
///
/// Each output word is the canonical word at `index XOR index_xors[table]`,
/// XORed with `word_xors[table]`. Canonical tables depend only on immutable
/// code/data and contain no account state. Tables 2, 4, 6 and 7 feed the repeated
/// mixing lookups; tables 0, 1, 3 and 5 feed the final word lookups.
///
/// Use `derive_sap_setup_tables` to also derive fresh parameter values from
/// logical exchange state. The complete setup block transform remains separate.
/// This function accepts normalized logical parameters, not
/// original registers, encoded stack cells or addresses. It does not create a
/// session, provision an account or authenticate an endpoint.
pub fn build_sap_setup_tables(index_xors: &[u8; 8], word_xors: &[u32; 8]) -> SapSetupTables {
    let mut output = [[0; 256]; 8];
    for table in 0..8 {
        for index in 0..256 {
            output[table][index] =
                data::WORDS[table][index ^ usize::from(index_xors[table])] ^ word_xors[table];
        }
    }
    SapSetupTables(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha1::{Digest, Sha1};

    #[test]
    fn normalized_fresh_parameters_match_original_constructor_slices() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_table_family_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 4);
        for case in cases {
            let indices: [u8; 8] = case["index_xors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| u8::try_from(value.as_u64().unwrap()).unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let words: [u32; 8] = case["word_xors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| u32::try_from(value.as_u64().unwrap()).unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let result = build_sap_setup_tables(&indices, &words);
            for (table, expected) in result
                .expose()
                .iter()
                .zip(case["output_sha1"].as_array().unwrap())
            {
                let mut digest = Sha1::new();
                for word in table {
                    digest.update(word.to_le_bytes());
                }
                let actual = format!("{:x}", digest.finalize());
                assert_eq!(actual, expected.as_str().unwrap());
            }
        }
    }

    #[test]
    fn setup_table_debug_redacts_every_word() {
        let tables = build_sap_setup_tables(&[0; 8], &[0; 8]);
        assert_eq!(format!("{tables:?}"), "SapSetupTables([redacted])");
    }
}
