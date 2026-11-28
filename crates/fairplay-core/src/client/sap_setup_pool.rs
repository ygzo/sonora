//! Logical retained-pool extraction after setup payload processing.

use super::{
    SapSessionSourceReference, SapSetupFeedbackState, SapSetupSeedMaterial, SapWordTables,
};
use std::fmt;

/// The logical 576-byte fifth setup field. Debug hides its contents.
/// Structural extraction does not establish server-response authenticity.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSetupRetainedPool([u8; 576]);

impl SapSetupRetainedPool {
    /// Explicitly borrow the logical retained bytes for signing-table construction.
    pub fn expose(&self) -> &[u8; 576] {
        &self.0
    }

    /// Build the two native signing word tables from this logical pool.
    pub fn signing_tables(&self) -> SapWordTables {
        super::build_sap_word_tables_from_pool(&self.0)
    }
}

impl fmt::Debug for SapSetupRetainedPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSetupRetainedPool([redacted])")
    }
}

/// Extract the fifth length-prefixed field from logical setup output.
///
/// Each header is a big-endian u32 body length. The four preceding fields must
/// be nonempty and in bounds; the fifth must contain exactly 576 bytes. Its
/// position is computed from those lengths, not a fixed captured offset.
///
/// Supply logical bytes after `decode_sap_setup_payload_output`, rather than the
/// block processor's intermediate byte basis. This validates only the traversed
/// field bounds and pool length; remaining records and authentication are separate.
pub fn extract_sap_setup_retained_pool(logical_payload: &[u8]) -> Option<SapSetupRetainedPool> {
    let mut cursor = 0usize;
    for _ in 0..4 {
        if next_field(logical_payload, &mut cursor)?.is_empty() {
            return None;
        }
    }
    Some(SapSetupRetainedPool(
        next_field(logical_payload, &mut cursor)?.try_into().ok()?,
    ))
}

fn next_field<'a>(payload: &'a [u8], cursor: &mut usize) -> Option<&'a [u8]> {
    let header_end = cursor.checked_add(4)?;
    let length = u32::from_be_bytes(payload.get(*cursor..header_end)?.try_into().ok()?);
    let body_end = header_end.checked_add(usize::try_from(length).ok()?)?;
    let body = payload.get(header_end..body_end)?;
    *cursor = body_end;
    Some(body)
}

/// Extract a logical pool only when the sixth field matches the second source.
///
/// Traverses six BE32-length-prefixed fields. The first four must be nonempty,
/// the fifth exactly 576 bytes and the sixth exactly 16. Positions follow field
/// lengths, without captured offsets. Supply output from the logical payload
/// transform, not its intermediate encoding or comparison-storage basis.
///
/// A missing, malformed or mismatched sixth field returns None before a pool is
/// returned. This is the recovered reference gate only; it does not validate
/// remaining fields, authenticate the envelope, register a session or establish
/// fresh provisioning. Use the separate structural extractor when intentionally
/// inspecting records without a session reference.
pub fn extract_sap_setup_retained_pool_with_reference(
    logical_payload: &[u8],
    reference: &SapSessionSourceReference,
) -> Option<SapSetupRetainedPool> {
    let mut cursor = 0usize;
    for _ in 0..4 {
        if next_field(logical_payload, &mut cursor)?.is_empty() {
            return None;
        }
    }
    let pool: &[u8; 576] = next_field(logical_payload, &mut cursor)?.try_into().ok()?;
    let candidate: &[u8; 16] = next_field(logical_payload, &mut cursor)?.try_into().ok()?;
    if !reference.matches_logical_setup_value(candidate) {
        return None;
    }
    Some(SapSetupRetainedPool(*pool))
}

/// Derive a logical retained pool from one complete prepared setup payload.
///
/// Inputs share the contracts of `transform_sap_setup_prepared_payload_to_logical`.
/// The supplied prepared bytes are preserved. This connects native block-state
/// processing, output-basis decoding and structural pool extraction, with no
/// original executable, runtime addresses or account snapshot. It does not
/// validate the full envelope, register a session or complete provisioning.
pub fn derive_sap_setup_retained_pool(
    feedback: &SapSetupFeedbackState,
    source: &[u8; 16],
    seed: &SapSetupSeedMaterial,
    prepared_payload: &[u8],
) -> Option<SapSetupRetainedPool> {
    let mut logical = prepared_payload.to_vec();
    super::transform_sap_setup_prepared_payload_to_logical(feedback, source, seed, &mut logical)?;
    extract_sap_setup_retained_pool(&logical)
}

/// Transform one prepared setup payload, then apply the reference gate and pool extraction.
///
/// Preserves the input bytes. The transform source is the first generated span
/// after `import_sap_setup_session_source`; `reference` is the distinct second
/// span. The same envelope/remaining-field limitations as the checked extractor
/// apply. A pool is returned only if the transform and reference gate succeed.
pub fn derive_sap_setup_retained_pool_with_reference(
    feedback: &SapSetupFeedbackState,
    source: &[u8; 16],
    seed: &SapSetupSeedMaterial,
    prepared_payload: &[u8],
    reference: &SapSessionSourceReference,
) -> Option<SapSetupRetainedPool> {
    let mut logical = prepared_payload.to_vec();
    super::transform_sap_setup_prepared_payload_to_logical(feedback, source, seed, &mut logical)?;
    extract_sap_setup_retained_pool_with_reference(&logical, reference)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_matches_original_record_cursor_for_fresh_variable_offsets() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_pool_field_cursor_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 7);
        for case in cases {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let logical = bytes("logical_payload");
            let expected = bytes("pool");
            let pool = extract_sap_setup_retained_pool(&logical).unwrap();
            assert_eq!(pool.expose().as_slice(), expected);
            let start = case["source_start"].as_u64().unwrap() as usize;
            assert!(extract_sap_setup_retained_pool(&logical[..start + 575]).is_none());
            assert!(extract_sap_setup_retained_pool(&logical[..start + 576]).is_some());
        }
    }

    #[test]
    fn malformed_lengths_and_wrong_pool_size_are_rejected() {
        assert!(extract_sap_setup_retained_pool(&[]).is_none());
        assert!(extract_sap_setup_retained_pool(&[0, 0, 0]).is_none());
        assert!(extract_sap_setup_retained_pool(&[0; 4]).is_none());
        assert!(extract_sap_setup_retained_pool(&[255; 4]).is_none());
        let mut prefix = Vec::new();
        for _ in 0..4 {
            prefix.extend_from_slice(&1u32.to_be_bytes());
            prefix.push(0x5a);
        }
        for length in [1u32, 575, 577, u32::MAX] {
            let mut candidate = prefix.clone();
            candidate.extend_from_slice(&length.to_be_bytes());
            candidate.extend_from_slice(&[0; 577]);
            assert!(extract_sap_setup_retained_pool(&candidate).is_none());
        }
    }

    #[test]
    fn pool_debug_redacts_all_bytes() {
        assert_eq!(
            format!("{:?}", SapSetupRetainedPool([0x5a; 576])),
            "SapSetupRetainedPool([redacted])"
        );
    }

    #[test]
    fn checked_pool_extraction_matches_original_reference_gate_at_variable_offsets() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_reference_record_gate_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 21);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect()
            };
            let logical = bytes("logical_payload");
            let source: [u8; 16] = bytes("generated_reference").try_into().unwrap();
            let reference = SapSessionSourceReference::from_generated_source(&source);
            let result = extract_sap_setup_retained_pool_with_reference(&logical, &reference);
            assert_eq!(result.is_some(), case["accepted"].as_bool().unwrap());
            if let Some(pool) = result {
                assert_eq!(pool.expose().as_slice(), bytes("pool"));
                let start = case["sixth_field_start"].as_u64().unwrap() as usize;
                assert!(extract_sap_setup_retained_pool_with_reference(
                    &logical[..start + 15],
                    &reference
                )
                .is_none());
                assert!(extract_sap_setup_retained_pool_with_reference(
                    &logical[..start + 16],
                    &reference
                )
                .is_some());
                for length in [0u32, 15, 17, u32::MAX] {
                    let mut malformed = logical.clone();
                    malformed[start - 4..start].copy_from_slice(&length.to_be_bytes());
                    assert!(
                        extract_sap_setup_retained_pool_with_reference(&malformed, &reference)
                            .is_none()
                    );
                }
            }
        }
    }

    #[test]
    fn logical_reference_and_comparison_storage_basis_agree_at_every_byte() {
        for byte in 0..=255u8 {
            let reference = SapSessionSourceReference::from_generated_source(&[byte; 16]);
            assert!(reference.matches_logical_setup_value(&[byte; 16]));
            assert!(reference.matches_setup_value(&[byte.wrapping_add(24); 16]));
            for i in 0..16 {
                let mut changed = [byte; 16];
                changed[i] ^= 1;
                assert!(!reference.matches_logical_setup_value(&changed));
                assert!(!reference.matches_setup_value(&changed.map(|v| v.wrapping_add(24))));
            }
        }
    }
}
