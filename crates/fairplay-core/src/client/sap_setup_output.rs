//! Logical byte representation after setup block processing.

use super::{SapSetupFeedbackState, SapSetupSeedMaterial};

// Derived from all 4,096 immutable encoding-table identities, not account data.
const OUTPUT_MASK: [u8; 16] = [
    0x0c, 0xcf, 0x73, 0xdd, 0x25, 0x64, 0xd2, 0xe4, 0x2b, 0x2e, 0xac, 0x98, 0x9e, 0x83, 0x1b, 0xff,
];

/// Convert a complete block-processed setup payload into logical output bytes.
///
/// Call after `transform_sap_setup_prepared_payload`. The mask is indexed from
/// the start of that payload; calling this independently on misaligned slices
/// uses the wrong position. The operation does not validate framing, select a
/// retained-pool field, or authenticate the server response.
pub fn decode_sap_setup_payload_output(payload: &mut [u8]) {
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte ^= OUTPUT_MASK[index & 15];
    }
}

/// Transform one complete prepared payload and return its logical byte basis.
///
/// Shares the source, seed, feedback and length requirements of
/// `transform_sap_setup_prepared_payload`. Failure leaves the supplied bytes
/// unchanged. Success does not establish envelope validity, register a session
/// or complete provisioning. Retained fields must still be parsed and validated.
pub fn transform_sap_setup_prepared_payload_to_logical(
    feedback: &SapSetupFeedbackState,
    source: &[u8; 16],
    seed: &SapSetupSeedMaterial,
    payload: &mut [u8],
) -> Option<()> {
    super::transform_sap_setup_prepared_payload(feedback, source, seed, payload)?;
    decode_sap_setup_payload_output(payload);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_bytes_match_fresh_original_encoding_and_copy_slices() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_pool_output_mask_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 32);
        for case in cases {
            let position = case["position"].as_u64().unwrap() as usize;
            let input = u8::try_from(case["input"].as_u64().unwrap()).unwrap();
            let expected = u8::try_from(case["output"].as_u64().unwrap()).unwrap();
            let mut bytes = vec![0; 16];
            bytes[position] = input;
            decode_sap_setup_payload_output(&mut bytes);
            assert_eq!(bytes[position], expected);
        }
    }

    #[test]
    fn output_mask_keeps_absolute_position_across_blocks_and_partial_tail() {
        let mut whole = vec![0x5a; 47];
        let mut split = whole.clone();
        decode_sap_setup_payload_output(&mut whole);
        decode_sap_setup_payload_output(&mut split[..16]);
        decode_sap_setup_payload_output(&mut split[16..32]);
        decode_sap_setup_payload_output(&mut split[32..]);
        assert_eq!(whole, split);
        decode_sap_setup_payload_output(&mut whole);
        assert_eq!(whole, vec![0x5a; 47]);
    }
}
