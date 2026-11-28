//! Request-side lookup-table construction from immutable code and normalized operands.
use std::fmt;

#[path = "sap_request_tables_data.rs"]
mod data;
const CANONICAL: &[u32; 256] = &data::WORDS[0];

/// First 256-word request-side lookup table. Debug hides its words.
/// Complete table-family construction is exposed separately; block processing remains separate.
#[derive(Clone, PartialEq, Eq)]
pub struct SapRequestFirstTable([u32; 256]);
impl SapRequestFirstTable {
    /// Explicitly borrow words in destination-index order.
    pub fn expose(&self) -> &[u32; 256] {
        &self.0
    }
}
impl fmt::Debug for SapRequestFirstTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapRequestFirstTable([redacted])")
    }
}

/// Build request table zero from normalized index and word XOR parameters.
///
/// The canonical words come from an immutable image table and its code-derived
/// word transform. Parameters are logical values, not registers or addresses.
/// Their fresh producers and complete block processing remain separate work. This does not derive a key or generate a request.
pub fn build_sap_request_first_table(index_xor: u8, word_xor: u32) -> SapRequestFirstTable {
    SapRequestFirstTable(std::array::from_fn(|i| {
        CANONICAL[i ^ usize::from(index_xor)] ^ word_xor
    }))
}

/// All eight request-side block lookup tables, in construction order.
/// Debug hides the words. This is not a complete block transform or session.
#[derive(Clone, PartialEq, Eq)]
pub struct SapRequestTables([[u32; 256]; 8]);
impl SapRequestTables {
    pub fn expose(&self) -> &[[u32; 256]; 8] {
        &self.0
    }
}
impl fmt::Debug for SapRequestTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapRequestTables([redacted])")
    }
}

/// Build all request-side tables from normalized logical constructor operands.
///
/// Tables 0..6 use `canonical[index XOR index_xors[t]] XOR word_xors[t]`.
/// Table 7 uses the separate code-derived arithmetic transform with masks A/B/C:
/// `(((T XOR A) + 1 + (T XOR B)) XOR C) + (T XOR B)`, then XOR 0x49686C77.
/// All additions wrap at 32 bits; T is its immutable source word at the selected
/// index. The three masks are logical operands, not key or IV labels.
///
/// Fresh parameter production, block processing and complete request generation
/// remain separate stages. This does not accept runtime addresses or captured
/// tables and requires no original executable at runtime.
pub fn build_sap_request_tables(
    index_xors: &[u8; 8],
    word_xors: &[u32; 7],
    last_word_masks: &[u32; 3],
) -> SapRequestTables {
    let mut output = [[0u32; 256]; 8];
    for table in 0..7 {
        for index in 0..256 {
            output[table][index] =
                data::WORDS[table][index ^ usize::from(index_xors[table])] ^ word_xors[table];
        }
    }
    let [a, b, c] = *last_word_masks;
    for index in 0..256 {
        let word = data::WORDS[7][index ^ usize::from(index_xors[7])];
        let other = word ^ b;
        output[7][index] =
            ((word ^ a).wrapping_add(1).wrapping_add(other) ^ c).wrapping_add(other) ^ 0x49686c77;
    }
    SapRequestTables(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_request_table_matches_all_fresh_original_constructor_words() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_first_table_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 4);
        for case in cases.as_array().unwrap() {
            let table = build_sap_request_first_table(
                case["index_xor"].as_u64().unwrap() as u8,
                case["word_xor"].as_u64().unwrap() as u32,
            );
            let expected: Vec<u32> = case["output"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(table.expose().as_slice(), expected);
        }
    }
    #[test]
    fn request_table_debug_redacts_words() {
        assert_eq!(
            format!("{:?}", build_sap_request_first_table(0, 0)),
            "SapRequestFirstTable([redacted])"
        );
    }
    #[test]
    fn complete_request_family_matches_every_fresh_original_constructor_word() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_table_family_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 4);
        for case in cases.as_array().unwrap() {
            let ix: [u8; 8] = case["index_xors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let wx: [u32; 7] = case["word_xors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let last: [u32; 3] = case["last_word_masks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let tables = build_sap_request_tables(&ix, &wx, &last);
            for (table, expected) in tables
                .expose()
                .iter()
                .zip(case["output"].as_array().unwrap())
            {
                let expected: Vec<u32> = expected
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u32)
                    .collect();
                assert_eq!(table.as_slice(), expected);
            }
            assert_eq!(
                build_sap_request_first_table(ix[0], wx[0]).expose(),
                &tables.expose()[0]
            );
        }
    }
    #[test]
    fn complete_request_family_debug_redacts_words() {
        assert_eq!(
            format!("{:?}", build_sap_request_tables(&[0; 8], &[0; 7], &[0; 3])),
            "SapRequestTables([redacted])"
        );
    }
}
