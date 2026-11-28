//! Portable preparation of SAP setup payload bytes before block processing.
//! Message framing and the following block transform are separate stages.

use std::fmt;

const PAYLOAD_MASK: [u8; 16] = [
    0xcf, 0x98, 0x3b, 0x55, 0xb7, 0xbe, 0x6f, 0x56, 0x36, 0x09, 0x52, 0xd4, 0x5a, 0x9c, 0x35, 0xa5,
];
const INITIAL_FEEDBACK: [u32; 4] = [0xf58c8759, 0x45c2fbd1, 0x3f11c5e6, 0x487e0cec];

/// Remove the fixed payload encoding and apply the setup byte-feedback pass.
///
/// Supply exactly one validated payload span, excluding message framing. This
/// resets the feedback state on every call; separately calling it on chunks
/// does not process a single continuous payload. The resulting bytes still
/// require the setup block transform. This neither authenticates the envelope
/// nor creates a retained pool or a complete provisioning session.
pub fn prepare_sap_setup_payload(payload: &mut [u8]) {
    let _ = prepare_sap_setup_payload_with_state(payload);
}

/// The terminal byte-feedback state carried into setup parameter processing.
/// Debug redacts its words; this is not a validated session or a cipher key.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSetupFeedbackState([u32; 4]);

impl SapSetupFeedbackState {
    /// Borrow the four logical words in the recovered recurrence order.
    pub fn expose(&self) -> &[u32; 4] {
        &self.0
    }
}

impl fmt::Debug for SapSetupFeedbackState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSetupFeedbackState([redacted])")
    }
}

/// Prepare one complete payload and retain the terminal feedback state.
///
/// This shares the framing and reset semantics of `prepare_sap_setup_payload`.
/// The terminal words are needed by subsequent setup parameter processing;
/// deriving all normalized table parameters remains a separate operation.
pub fn prepare_sap_setup_payload_with_state(payload: &mut [u8]) -> SapSetupFeedbackState {
    let mut state = INITIAL_FEEDBACK;
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte = feedback_step(&mut state, *byte ^ PAYLOAD_MASK[index & 15]);
    }
    SapSetupFeedbackState(state)
}

/// Logical sixteen-byte material imported before setup parameter mixing.
/// Its role is not established as a key. Debug redacts all bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSetupSeedMaterial([u8; 16]);

impl SapSetupSeedMaterial {
    /// Explicitly borrow the logical bytes in source order.
    pub fn expose(&self) -> &[u8; 16] {
        &self.0
    }
}

impl fmt::Debug for SapSetupSeedMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSetupSeedMaterial([redacted])")
    }
}

/// Remove the fixed encoding from the forwarded setup record's seed span.
///
/// The caller supplies exactly the sixteen encoded source bytes. This does not
/// obtain the retained record, validate its lifetime, derive the table parameters
/// or create a session. The mask comes from immutable code/data, not a snapshot.
pub fn decode_sap_setup_seed_material(encoded: &[u8; 16]) -> SapSetupSeedMaterial {
    const MASK: [u8; 16] = [
        0xa7, 0x80, 0xe6, 0x6f, 0xad, 0x2b, 0x4d, 0x5c, 0x8c, 0x37, 0x4a, 0xf4, 0xfc, 0x8e, 0xe8,
        0x9f,
    ];
    SapSetupSeedMaterial(std::array::from_fn(|i| encoded[i] ^ MASK[i]))
}

// Straight-line arithmetic lifted from the original feedback step. Registers,
// pointers and dispatcher state are removed. Wrapping widths and the 64-bit
// reciprocal multiply are preserved; instruction-oracle cases cover the four
// complete next-state words as well as the output byte.
fn feedback_step(state: &mut [u32; 4], input_byte: u8) -> u8 {
    let [state_0, state_1, state_2, state_3] = *state;
    let v0: u32 = input_byte as u32;
    let v1: u32 = state_0 ^ v0;
    let v2: u64 = v1 as u64;
    let v3: u8 = (v2 >> 0) as u8;
    let v4: u8 = v3 ^ 0x38u8;
    let v5: u32 = state_0 ^ 0x462b7538u32;
    let v6: u32 = (0x0u32).wrapping_add(v5);
    let v7: u32 = v0 ^ 0xcbfd7dcfu32;
    let v8: u32 = (0x0u32).wrapping_add(v7);
    let v9: u32 = v0 & 0xffffffcfu32;
    let v10: u32 = (v9).wrapping_mul(0x2u32);
    let v11: u32 = (v8).wrapping_add(v10);
    let v12: u32 = (v11).wrapping_mul(0x12f511dfu32);
    let v13: u32 = (v12).wrapping_mul(0x1u32);
    let v14: u32 = (v6).wrapping_add(v13);
    let v15: u32 = (v14).wrapping_add(0x46b8797au32);
    let v16: u32 = (0x0u32).wrapping_add(v15);
    let v17: u32 = (v15).wrapping_mul(0x1u32);
    let v18: u32 = (v16).wrapping_add(v17);
    let v19: u32 = v18 & 0x865d7366u32;
    let v20: u32 = (v15).wrapping_sub(v19);
    let v21: u32 = (v20).wrapping_add(0x432eb9b3u32);
    let v22: u32 = v21 ^ 0x432eb9b3u32;
    let v23: u64 = v22 as u64;
    let v24: u64 = 0xff00ff01u32 as u64;
    let v25: u64 = (v23).wrapping_mul(v24);
    let v26: u64 = v25 >> 40;
    let v27: u32 = (v26 >> 0) as u32;
    let v28: u32 = v27 << 8;
    let v29: u32 = (v28).wrapping_add(v27);
    let v30: u32 = (v22).wrapping_sub(v29);
    let v31: u32 = v30 & 0x56u32;
    let v32: u32 = (v31).wrapping_add(v31);
    let v33: u32 = (v30).wrapping_sub(v32);
    let v34: u32 = (v33).wrapping_add(0x1a5ae656u32);
    let v35: u32 = v34 ^ v21;
    let v36: u32 = v35 ^ 0x59745fe5u32;
    let v37: u32 = state_3 ^ 0x275d375u32;
    let v38: u32 = (v36).wrapping_add(v37);
    let v39: u32 = v38 ^ 0x1ff3b6f8u32;
    let v40: u32 = (v39).wrapping_sub(state_1);
    let v41: u32 = (0x0u32).wrapping_add(v40);
    let v42: u32 = v38 & 0x1ff3b6f8u32;
    let v43: u32 = (v42).wrapping_mul(0x2u32);
    let v44: u32 = (v41).wrapping_add(v43);
    let v45: u32 = (v44).wrapping_add(0x30c90b60u32);
    let v46: u32 = (0x0u32).wrapping_add(v44);
    let v47: u32 = (v44).wrapping_mul(0x1u32);
    let v48: u32 = (v46).wrapping_add(v47);
    let v49: u32 = (v48).wrapping_add(0x619216c0u32);
    let v50: u32 = v49 & 0xbca0faecu32;
    let v51: u32 = (v45).wrapping_sub(v50);
    let v52: u32 = (v51).wrapping_add(0x5e507d76u32);
    let v53: u32 = v52 ^ state_2;
    let v54: u32 = v53 ^ 0x51814a03u32;
    let v55: u32 = (0x0u32).wrapping_add(v54);
    let v56: u32 = (v54).wrapping_mul(0x1u32);
    let v57: u32 = (v55).wrapping_add(v56);
    let v58: u32 = (v57).wrapping_add(0xebec360au32);
    let v59: u32 = v58 & 0xb13d4d34u32;
    let v60: u32 = (v59).wrapping_neg();
    let v61: u32 = (v60).wrapping_mul(0x1u32);
    let v62: u32 = (v55).wrapping_add(v61);
    let v63: u32 = (v62).wrapping_add(0xce94c19fu32);
    let v64: u32 = state_3 ^ v63;
    let v65: u32 = v64 ^ 0x5aeb75efu32;
    let v66: u32 = v63 ^ 0x589ea69au32;
    let v67: u32 = v66 & v37;
    let v68: u32 = (0x0u32).wrapping_add(v67);
    let v69: u32 = (v67).wrapping_mul(0x1u32);
    let v70: u32 = (v68).wrapping_add(v69);
    let v71: u32 = v70 & 0x52fd0330u32;
    let v72: u32 = (v67).wrapping_sub(v71);
    let v73: u32 = (0x0u32).wrapping_add(v72);
    let v74: u32 = (v72).wrapping_mul(0x1u32);
    let v75: u32 = (v73).wrapping_add(v74);
    let v76: u32 = (v75).wrapping_add(0xd2fd0330u32);
    let v77: u32 = v76 ^ 0x2503fe4eu32;
    let v78: u32 = (v65).wrapping_add(v77);
    let v79: u32 = (v72).wrapping_add(v72);
    let v80: u32 = (v79).wrapping_add(v79);
    let v81: u32 = (v80).wrapping_add(0xa5fa0660u32);
    let v82: u32 = v81 & 0xeffdfafcu32;
    let v83: u32 = v82 ^ 0xa5f80260u32;
    let v84: u32 = (v78).wrapping_add(v83);
    let v85: u32 = (v84).wrapping_add(0x8010282u32);
    let v86: u32 = (v84).wrapping_add(v84);
    let v87: u32 = (v86).wrapping_add(0x10020504u32);
    let v88: u32 = v87 & 0x88bd4c9au32;
    let v89: u32 = (v85).wrapping_sub(v88);
    let v90: u32 = (v89).wrapping_add(0x445ea64du32);
    let v91: u32 = v90 ^ 0x445ea64du32;
    let v92: u32 = (0x0u32).wrapping_add(state_1);
    let v93: u32 = state_2 ^ v63;
    let v94: u32 = v93 ^ 0xa8b06e10u32;
    let v95: u32 = (v94).wrapping_mul(0x1u32);
    let v96: u32 = (v92).wrapping_add(v95);
    let v97: u32 = (v96).wrapping_add(0xaf433da9u32);
    let v98: u32 = v97 ^ 0x76fcdcf6u32;
    let v99: u32 = (0x0u32).wrapping_add(v98);
    let v100: u32 = v97 & 0xf6fcdcf6u32;
    let v101: u32 = (v100).wrapping_mul(0x2u32);
    let v102: u32 = (v99).wrapping_add(v101);
    let v103: u32 = (v91).wrapping_add(v102);
    let v104: u32 = (v103).wrapping_add(0x8903230au32);
    let v105: u32 = (0x0u32).wrapping_add(v104);
    let v106: u32 = (v104).wrapping_mul(0x1u32);
    let v107: u32 = (v105).wrapping_add(v106);
    let v108: u32 = v107 & 0xe3dfb374u32;
    let v109: u32 = (v104).wrapping_sub(v108);
    let v110: u32 = (v109).wrapping_add(0x71efd9bau32);
    let v111: u32 = v110 ^ 0x41908dabu32;
    let v112: u32 = v110 ^ 0xf844076cu32;
    let v113: u32 = (0x0u32).wrapping_add(v112);
    let v114: u32 = (0xaf433da8u32).wrapping_add(state_1);
    let v115: u32 = v114 ^ v63;
    let v116: u32 = v115 ^ 0x589ea69au32;
    let v117: u32 = (0x0u32).wrapping_add(v116);
    let v118: u32 = (v116).wrapping_mul(0x1u32);
    let v119: u32 = (v117).wrapping_add(v118);
    let v120: u32 = v119 & 0x22981c54u32;
    let v121: u32 = (v120).wrapping_neg();
    let v122: u32 = (v121).wrapping_mul(0x1u32);
    let v123: u32 = (v117).wrapping_add(v122);
    let v124: u32 = (v123).wrapping_add(0x114c0e2au32);
    let v125: u32 = v124 ^ 0x114c0e2au32;
    let v126: u32 = (v125).wrapping_mul(0x1u32);
    let v127: u32 = (v113).wrapping_add(v126);
    let v128: u32 = (v127).wrapping_add(0x1u32);
    let v129: u32 = v128 ^ 0x5abfd779u32;
    let v130: u32 = (0x0u32).wrapping_add(v129);
    let v131: u32 = v128 & 0xdabfd779u32;
    let v132: u32 = (v131).wrapping_mul(0x2u32);
    let v133: u32 = (v130).wrapping_add(v132);
    let v134: u32 = (v133).wrapping_add(0xf5fceadfu32);
    let v135: u32 = v93 ^ 0x574f91efu32;
    let v136: u32 = (v135).wrapping_add(v112);
    let v137: u32 = (v136).wrapping_add(0x1u32);
    let v138: u32 = (0x0u32).wrapping_add(v137);
    let v139: u32 = (v137).wrapping_mul(0x1u32);
    let v140: u32 = (v138).wrapping_add(v139);
    let v141: u32 = v140 & 0x1fa26eeau32;
    let v142: u32 = (v137).wrapping_sub(v141);
    let v143: u32 = (v142).wrapping_add(0xfd13775u32);
    let v144: u32 = v90 ^ v111;
    *state = [v111, v134, v143, v144];
    v4
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(value: &serde_json::Value) -> Vec<u8> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
            .collect()
    }

    fn words(value: &serde_json::Value) -> [u32; 4] {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|v| u32::try_from(v.as_u64().unwrap()).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    #[test]
    fn feedback_matches_original_steps_for_every_byte_and_fresh_states() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_feedback_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 512);
        for case in cases {
            let mut state = words(&case["state"]);
            let byte = u8::try_from(case["input"].as_u64().unwrap()).unwrap();
            let output = feedback_step(&mut state, byte);
            assert_eq!(output, case["output"].as_u64().unwrap() as u8);
            assert_eq!(state, words(&case["next_state"]));
        }
    }

    #[test]
    fn full_payload_preparation_matches_fresh_original_loop_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_payload_encoding_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 2);
        for case in cases {
            let input = bytes(&case["input"]);
            let expected = bytes(&case["output"]);
            assert_eq!(input.len(), 1248);
            let mut actual = input.clone();
            let final_state = prepare_sap_setup_payload_with_state(&mut actual);
            assert_eq!(actual, expected);
            assert_eq!(final_state.expose(), &words(&case["final_state"]));
            // The step recurrence has no dependence on a future input byte.
            for length in [0, 1, 15, 16, 17, 255, 1247] {
                let mut prefix = input[..length].to_vec();
                prepare_sap_setup_payload(&mut prefix);
                assert_eq!(prefix, expected[..length]);
            }
        }
    }
    #[test]
    fn terminal_feedback_state_redacts_debug_and_empty_input_retains_initial_state() {
        let result = prepare_sap_setup_payload_with_state(&mut []);
        assert_eq!(result.expose(), &INITIAL_FEEDBACK);
        assert_eq!(format!("{result:?}"), "SapSetupFeedbackState([redacted])");
    }
    #[test]
    fn retained_seed_import_matches_fresh_original_copy_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_seed_import_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 16);
        for case in cases {
            let encoded: [u8; 16] = bytes(&case["input"]).try_into().unwrap();
            let result = decode_sap_setup_seed_material(&encoded);
            assert_eq!(result.expose().as_slice(), bytes(&case["output"]));
            assert_eq!(format!("{result:?}"), "SapSetupSeedMaterial([redacted])");
        }
    }
}
