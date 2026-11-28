//! Raw first-request record from owned generated spans and a logical suffix variant.

// Derived from the original suffix data slice. For every variant s and every
// 16-aligned symbolic frame with low byte s << 4, all eleven byte expressions
// equal this row. All 176 counterexample queries are unsatisfiable. No captured
// frame, captured selector or account data supplies these constants.
const SUFFIX_VARIANTS: [[u8; 11]; 16] = [
    [48, 78, 130, 88, 132, 138, 182, 20, 72, 70, 122],
    [128, 222, 18, 168, 212, 26, 70, 100, 152, 214, 10],
    [80, 110, 34, 248, 164, 170, 86, 180, 104, 102, 26],
    [160, 254, 178, 72, 244, 58, 230, 4, 184, 246, 170],
    [240, 142, 66, 152, 68, 202, 118, 84, 8, 134, 58],
    [64, 30, 210, 232, 148, 90, 6, 164, 88, 22, 202],
    [16, 174, 226, 56, 100, 234, 22, 244, 40, 166, 218],
    [96, 62, 114, 136, 180, 122, 166, 68, 120, 54, 106],
    [176, 206, 2, 216, 4, 10, 54, 148, 200, 198, 250],
    [0, 94, 146, 40, 84, 154, 198, 228, 24, 86, 138],
    [208, 238, 162, 120, 36, 42, 214, 52, 232, 230, 154],
    [32, 126, 50, 200, 116, 186, 102, 132, 56, 118, 42],
    [112, 14, 194, 24, 196, 74, 246, 212, 136, 6, 186],
    [192, 158, 82, 104, 20, 218, 134, 36, 216, 150, 74],
    [144, 46, 98, 184, 228, 106, 150, 116, 168, 38, 90],
    [224, 190, 242, 8, 52, 250, 38, 196, 248, 182, 234],
];

/// Build the complete 48-byte source record consumed by body processing.
///
/// The first two spans are the stored-generation outputs of the initial session
/// fills, before retained/import conversions. Both must belong to the same
/// exchange as the later auxiliary/material sources used for body processing.
///
/// `suffix_variant` is a logical value from 0 through 15. The original recovered
/// data path selects it with bits 4..7 of a 16-aligned constructor frame. Native
/// callers choose a variant explicitly; no original address, captured default
/// or original binary is required. This function establishes no default policy
/// or service acceptance for that choice. The suffix's protocol role is unresolved.
///
/// Returns `None` for unsupported variants. This pure conversion accepts all
/// generated-byte values; it does not enforce generation's nonzero-storage policy.
/// This is the source record, before feedback, three-block processing and final
/// wire encoding. It does not assemble or authenticate the surrounding request.
pub fn build_sap_first_request_raw_record(
    first_generated: &[u8; 16],
    second_generated: &[u8; 16],
    suffix_variant: u8,
) -> Option<[u8; 48]> {
    let suffix = SUFFIX_VARIANTS.get(usize::from(suffix_variant))?;
    let mut record = [0u8; 48];
    let prefix = [2u8, 0, 0, 0, 66].map(|v| v.wrapping_mul(23).wrapping_add(98));
    record[..5].copy_from_slice(&prefix);
    record[5..21].copy_from_slice(&first_generated.map(|v| v.wrapping_mul(23).wrapping_add(98)));
    record[21..37].copy_from_slice(&second_generated.map(|v| v.wrapping_mul(23).wrapping_add(98)));
    record[37..].copy_from_slice(suffix);
    Some(record)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_record_matches_original_fields_and_all_proved_suffix_variants() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_raw_record_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 16);
        for case in cases.as_array().unwrap() {
            let first = std::array::from_fn(|i| case["first_generated"][i].as_u64().unwrap() as u8);
            let second =
                std::array::from_fn(|i| case["second_generated"][i].as_u64().unwrap() as u8);
            let expected = std::array::from_fn(|i| case["raw_record"][i].as_u64().unwrap() as u8);
            assert_eq!(
                build_sap_first_request_raw_record(
                    &first,
                    &second,
                    case["variant"].as_u64().unwrap() as u8
                ),
                Some(expected)
            );
        }
        assert_eq!(
            build_sap_first_request_raw_record(&[0; 16], &[0; 16], 16),
            None
        );
        assert_eq!(
            build_sap_first_request_raw_record(&[0; 16], &[0; 16], 255),
            None
        );
    }
}
