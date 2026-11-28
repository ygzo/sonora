//! Portable sixteen-byte recurrence used before SAP setup table construction.

use super::SapSetupSeedMaterial;
use std::fmt;

/// Four logical mixer words. Debug redacts derived setup material.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSetupMixState([u32; 4]);

impl SapSetupMixState {
    /// Borrow words in the recovered recurrence order.
    pub fn expose(&self) -> &[u32; 4] {
        &self.0
    }
}

impl fmt::Debug for SapSetupMixState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSetupMixState([redacted])")
    }
}

/// Mix the sixteen logical seed bytes into a caller-supplied normalized state.
///
/// This is the byte recurrence recovered before table construction. The caller
/// can derive the initial state with `initialize_sap_setup_seed_mixer`, using
/// the terminal payload feedback and the corresponding prepared prefix. No key or
/// digest label is assigned to this operation.
///
/// The second returned word includes the `0x5AFFFA59` addition used between
/// iterations. This is the recurrence representation, including that addition
/// after byte sixteen. The original final-iteration branch consumes the
/// unadjusted intermediate instead; subtract the addition if reproducing that
/// particular register boundary. This API does not obtain the retained record,
/// derive every table parameter, create a session or authenticate an endpoint.
pub fn mix_sap_setup_seed_material(
    initial_state: &[u32; 4],
    material: &SapSetupSeedMaterial,
) -> SapSetupMixState {
    let mut state = *initial_state;
    for &byte in material.expose() {
        mix_byte(&mut state, byte);
    }
    SapSetupMixState(state)
}

/// Derive the seed mixer's initial state from terminal feedback and a payload prefix.
///
/// Consumes `4 - (feedback[0] & 3)` bytes, always one through four, from the
/// beginning of the already prepared payload. Returns that count with the state.
/// Insufficient input returns None. This does not advance or mutate the payload,
/// and the caller must supply the terminal feedback from the same invocation.
/// The remaining seed mixing and normalized table parameter extraction are
/// separate stages; this does not authenticate the response envelope.
pub fn initialize_sap_setup_seed_mixer(
    feedback: &super::SapSetupFeedbackState,
    prepared_payload: &[u8],
) -> Option<(SapSetupMixState, usize)> {
    initialize_words(feedback.expose(), prepared_payload)
}

/// Extend the mixed seed with a prefix of the same imported seed material.
///
/// This is the next recovered stage after `mix_sap_setup_seed_material`. It
/// restarts at seed byte zero and consumes `4 - ((state[2] ^ 0x0FD13775) & 3)`
/// bytes, always one through four. The first two normalized words are preserved;
/// the third is an encoded counter and the fourth receives the byte recurrence.
/// This does not yet produce every setup table parameter or a complete session.
pub fn extend_sap_setup_seed_mixer(
    initial: &SapSetupMixState,
    material: &SapSetupSeedMaterial,
) -> (SapSetupMixState, usize) {
    let count = 4 - ((initial.0[2] ^ 0x0fd1_3775) & 3) as usize;
    let mut state = initial.0;
    for &byte in &material.expose()[..count] {
        extend_seed_byte(&mut state, byte);
    }
    (SapSetupMixState(state), count)
}

fn extend_seed_byte(state: &mut [u32; 4], byte: u8) {
    state[2] = ((state[2] ^ 0x0fd1_3775).wrapping_add(1)) ^ 0x0fd1_3775;
    let b = u32::from(byte);
    let t = b.wrapping_sub((2 * b) & 0x8c).wrapping_add(0x444c_ac46) ^ state[3] ^ 0x4639_7f33;
    state[3] = t
        .wrapping_sub((t.wrapping_mul(2).wrapping_add(0x07f4_c7bc)) & 0x04eb_a6ea)
        .wrapping_add(0x6e70_3753);
}

fn inject_byte(state: &mut [u32; 4], byte: u8) {
    state[0] = ((state[0] ^ 0x462b7538).wrapping_add(1)) ^ 0x462b7538;
    let b = u32::from(byte);
    let t = b.wrapping_sub((2 * b) & 0x118).wrapping_add(0x7f6f3e8c) ^ state[3] ^ 0x7d1aedf9;
    state[3] = t
        .wrapping_sub((t.wrapping_mul(2).wrapping_add(0x027655ae)) & 0x04eba6ea)
        .wrapping_add(0x6bb0fe4c);
}

fn initialize_words(initial: &[u32; 4], prepared: &[u8]) -> Option<(SapSetupMixState, usize)> {
    let count = 4 - (initial[0] & 3) as usize;
    let prefix = prepared.get(..count)?;
    let mut state = *initial;
    for &byte in prefix {
        inject_byte(&mut state, byte);
    }
    Some((SapSetupMixState(state), count))
}

// Lifted arithmetic only: no original pointers, stack frame or dispatch code.
fn mix_byte(state: &mut [u32; 4], input_byte: u8) {
    let [state_0, state_1, state_2, state_3] = *state;
    let v0: u32 = input_byte as u32;
    let v1: u32 = v0 ^ 0x7fb4ffb9u32;
    let v2: u32 = (0x0u32).wrapping_add(v1);
    let v3: u32 = v0 & 0xffffffb9u32;
    let v4: u32 = (v3).wrapping_mul(0x2u32);
    let v5: u32 = (v2).wrapping_add(v4);
    let v6: u32 = (v5).wrapping_mul(0x97f777bbu32);
    let v7: u32 = (v5).wrapping_mul(0x2feeef76u32);
    let v8: u32 = (v7).wrapping_add(0x4e9ca7b4u32);
    let v9: u32 = v8 & 0x9c64635au32;
    let v10: u32 = (v6).wrapping_sub(v9);
    let v11: u32 = (v10).wrapping_add(0xf5808587u32);
    let v12: u32 = v11 ^ state_0;
    let v13: u32 = v12 ^ 0xf7e6bb6au32;
    let v14: u32 = v12 ^ 0x8194495u32;
    let v15: u64 = v14 as u64;
    let v16: u64 = 0xff00ff01u32 as u64;
    let v17: u64 = (v15).wrapping_mul(v16);
    let v18: u64 = v17 >> 40;
    let v19: u32 = (v18 >> 0) as u32;
    let v20: u32 = v19 << 8;
    let v21: u32 = (v20).wrapping_add(v19);
    let v22: u32 = (v14).wrapping_sub(v21);
    let v23: u32 = v22 ^ 0x4fbfd4beu32;
    let v24: u32 = (v13).wrapping_add(v23);
    let v25: u32 = (0x0u32).wrapping_add(v24);
    let v26: u32 = v22 & 0xbeu32;
    let v27: u32 = (v26).wrapping_mul(0x2u32);
    let v28: u32 = (v25).wrapping_add(v27);
    let v29: u32 = (v28).wrapping_add(0xb0402b43u32);
    let v30: u32 = v29 ^ 0xbae5fe3bu32;
    let v31: u32 = state_3 ^ 0x275d375u32;
    let v32: u32 = (v30).wrapping_add(v31);
    let v33: u32 = (0x0u32).wrapping_add(v32);
    let v34: u32 = v29 & 0x3ae5fe3bu32;
    let v35: u32 = (v34).wrapping_mul(0x2u32);
    let v36: u32 = (v33).wrapping_add(v35);
    let v37: u32 = (v36).wrapping_add(0x451a01c5u32);
    let v38: u32 = v37 ^ 0x335af07fu32;
    let v39: u32 = (v38).wrapping_add(state_1);
    let v40: u32 = (0x0u32).wrapping_add(v39);
    let v41: u32 = v37 & 0x335af07fu32;
    let v42: u32 = (v41).wrapping_mul(0x2u32);
    let v43: u32 = (v40).wrapping_add(v42);
    let v44: u32 = (0x0u32).wrapping_add(v43);
    let v45: u32 = (v43).wrapping_mul(0x1u32);
    let v46: u32 = (v44).wrapping_add(v45);
    let v47: u32 = (v46).wrapping_add(0xf7d09a52u32);
    let v48: u32 = v47 & 0xcbee1fb2u32;
    let v49: u32 = (v43).wrapping_sub(v48);
    let v50: u32 = (v49).wrapping_add(0xe1df5d02u32);
    let v51: u32 = state_2 ^ v50;
    let v52: u32 = v51 >> 31;
    let v53: u32 = v52 << 1;
    let v54: u32 = v53 | v52;
    let v55: u32 = v54 ^ 0xecef3e49u32;
    let v56: u32 = v51 ^ 0x5c2b7f7bu32;
    let v57: u32 = v56 << 2;
    let v58: u32 = v57 & 0x7fcebf7cu32;
    let v59: u32 = v58 ^ 0x3a481328u32;
    let v60: u32 = (0x0u32).wrapping_add(v56);
    let v61: u32 = (v56).wrapping_mul(0x1u32);
    let v62: u32 = (v60).wrapping_add(v61);
    let v63: u32 = v62 ^ 0x62dbd62bu32;
    let v64: u32 = (v59).wrapping_add(v63);
    let v65: u32 = (v55).wrapping_add(v64);
    let v66: u32 = (0x0u32).wrapping_add(state_1);
    let v67: u32 = v51 ^ 0x8d4ac44eu32;
    let v68: u32 = (v67).wrapping_mul(0x1u32);
    let v69: u32 = (v66).wrapping_add(v68);
    let v70: u32 = (v69).wrapping_add(0xaf433da9u32);
    let v71: u32 = v70 ^ 0xffeff3ceu32;
    let v72: u32 = (0x0u32).wrapping_add(v71);
    let v73: u32 = v70 & 0xffeff3ceu32;
    let v74: u32 = (v73).wrapping_mul(0x2u32);
    let v75: u32 = (v72).wrapping_add(v74);
    let v76: u32 = (v65).wrapping_sub(v75);
    let v77: u32 = (0x0u32).wrapping_add(v76);
    let v78: u32 = (v31).wrapping_add(v67);
    let v79: u32 = (v78).wrapping_add(0x1u32);
    let v80: u32 = (0x0u32).wrapping_add(v67);
    let v81: u32 = (v31).wrapping_mul(0x1u32);
    let v82: u32 = (v80).wrapping_add(v81);
    let v83: u32 = (v82).wrapping_add(v82);
    let v84: u32 = (v83).wrapping_add(0x2u32);
    let v85: u32 = v84 & 0x443969c0u32;
    let v86: u32 = (v79).wrapping_sub(v85);
    let v87: u32 = (v86).wrapping_add(0x221cb4e0u32);
    let v88: u32 = v87 ^ 0x221cb4e0u32;
    let v89: u32 = (v88).wrapping_mul(0x1u32);
    let v90: u32 = (v77).wrapping_add(v89);
    let v91: u32 = (v90).wrapping_add(0xd31955c6u32);
    let v92: u32 = (v76).wrapping_add(v88);
    let v93: u32 = (0x0u32).wrapping_add(v92);
    let v94: u32 = (v92).wrapping_mul(0x1u32);
    let v95: u32 = (v93).wrapping_add(v94);
    let v96: u32 = (v95).wrapping_add(0xa632ab8cu32);
    let v97: u32 = v96 & 0x88dff274u32;
    let v98: u32 = (v91).wrapping_sub(v97);
    let v99: u32 = (v98).wrapping_add(0x446ff93au32);
    let v100: u32 = v99 ^ v50;
    let v101: u32 = v100 ^ 0x390bf5feu32;
    let v102: u32 = (0x0u32).wrapping_add(v101);
    let v103: u32 = (v101).wrapping_mul(0x1u32);
    let v104: u32 = (v102).wrapping_add(v103);
    let v105: u32 = (v104).wrapping_add(0x97fb897eu32);
    let v106: u32 = v105 & 0x8c56ea70u32;
    let v107: u32 = (v106).wrapping_neg();
    let v108: u32 = (v107).wrapping_mul(0x1u32);
    let v109: u32 = (v102).wrapping_add(v108);
    let v110: u32 = (v109).wrapping_add(0x922939f7u32);
    let v111: u32 = v110 ^ 0x462b7538u32;
    let v112: u32 = (v75).wrapping_add(0x100c32u32);
    let v113: u32 = v111 & v112;
    let v114: u32 = (0x0u32).wrapping_add(v113);
    let v115: u32 = (v113).wrapping_mul(0x1u32);
    let v116: u32 = (v114).wrapping_add(v115);
    let v117: u32 = v116 & 0x5147f9b2u32;
    let v118: u32 = (v113).wrapping_sub(v117);
    let v119: u32 = (0x0u32).wrapping_add(v118);
    let v120: u32 = (v118).wrapping_mul(0x1u32);
    let v121: u32 = (v119).wrapping_add(v120);
    let v122: u32 = (0x0u32).wrapping_add(v121);
    let v123: u32 = (v121).wrapping_mul(0x1u32);
    let v124: u32 = (v122).wrapping_add(v123);
    let v125: u32 = (v124).wrapping_add(0xa28ff364u32);
    let v126: u32 = v125 & 0xd4f7df74u32;
    let v127: u32 = v126 ^ 0x8087d364u32;
    let v128: u32 = (0x0u32).wrapping_add(v127);
    let v129: u32 = (v75).wrapping_add(0x32u32);
    let v130: u32 = v129 << 22;
    let v131: u32 = v112 >> 10;
    let v132: u32 = v130 | v131;
    let v133: u32 = v110 ^ 0x462b7400u32;
    let v134: u32 = v133 >> 10;
    let v135: u32 = v110 ^ 0x138u32;
    let v136: u32 = v135 << 22;
    let v137: u32 = v134 | v136;
    let v138: u32 = v132 ^ v137;
    let v139: u32 = v138 ^ 0x1d82420fu32;
    let v140: u32 = (v139).rotate_left(10);
    let v141: u32 = v140 ^ 0x9083c76u32;
    let v142: u32 = (v118).wrapping_add(v118);
    let v143: u32 = (v142).wrapping_add(0xd147f9b2u32);
    let v144: u32 = v143 ^ 0xbb3c1609u32;
    let v145: u32 = (v141).wrapping_add(v144);
    let v146: u32 = (v145).wrapping_mul(0x1u32);
    let v147: u32 = (v128).wrapping_add(v146);
    let v148: u32 = (v147).wrapping_add(0x95841045u32);
    let v149: u32 = v148 ^ 0xf5bcc7ffu32;
    let v150: u32 = (0x0u32).wrapping_add(v149);
    let v151: u32 = v148 & 0xf5bcc7ffu32;
    let v152: u32 = (v151).wrapping_mul(0x2u32);
    let v153: u32 = (v150).wrapping_add(v152);
    let v154: u32 = (v153).wrapping_add(0x5afffa59u32);
    let v155: u32 = v50 ^ 0x7d640cc4u32;
    let v156: u32 = (v155).wrapping_add(v111);
    let v157: u32 = (0x0u32).wrapping_add(v156);
    let v158: u32 = (v156).wrapping_mul(0x1u32);
    let v159: u32 = (v157).wrapping_add(v158);
    let v160: u32 = v159 & 0x1fa26eeau32;
    let v161: u32 = (v156).wrapping_sub(v160);
    let v162: u32 = (v161).wrapping_add(0xfd13775u32);
    let v163: u32 = v87 ^ v110;
    let v164: u32 = v163 ^ 0x664212adu32;
    *state = [v110, v154, v162, v164];
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::decode_sap_setup_seed_material;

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
    fn post_seed_prefix_step_matches_all_byte_and_fresh_word_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_post_seed_prefix_step_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 512);
        for case in cases {
            let a = case["state"][0].as_u64().unwrap() as u32;
            let b = case["state"][1].as_u64().unwrap() as u32;
            let mut state = [0x12345678, 0x9abcdef0, a, b];
            extend_seed_byte(&mut state, case["byte"].as_u64().unwrap() as u8);
            assert_eq!(&state[..2], &[0x12345678, 0x9abcdef0]);
            assert_eq!(state[2], case["next_state"][0].as_u64().unwrap() as u32);
            assert_eq!(state[3], case["next_state"][1].as_u64().unwrap() as u32);
        }
    }

    #[test]
    fn post_seed_prefix_loop_matches_all_counts_and_counter_wrap() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_post_seed_prefix_loop_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 36);
        let mask = *decode_sap_setup_seed_material(&[0; 16]).expose();
        let mut counts = [false; 4];
        for case in cases {
            let initial = SapSetupMixState([
                0x12345678,
                0x9abcdef0,
                case["state"][0].as_u64().unwrap() as u32,
                case["state"][1].as_u64().unwrap() as u32,
            ]);
            let logical: [u8; 16] = std::array::from_fn(|i| {
                if i < 4 {
                    case["seed_prefix"][i].as_u64().unwrap() as u8
                } else {
                    0
                }
            });
            let encoded = std::array::from_fn(|i| logical[i] ^ mask[i]);
            let material = decode_sap_setup_seed_material(&encoded);
            let (actual, consumed) = extend_sap_setup_seed_mixer(&initial, &material);
            assert_eq!(&actual.expose()[..2], &initial.expose()[..2]);
            assert_eq!(
                actual.expose()[2],
                case["next_state"][0].as_u64().unwrap() as u32
            );
            assert_eq!(
                actual.expose()[3],
                case["next_state"][1].as_u64().unwrap() as u32
            );
            assert_eq!(consumed, case["consumed"].as_u64().unwrap() as usize);
            counts[consumed - 1] = true;
        }
        assert!(counts.into_iter().all(|value| value));
    }

    #[test]
    fn seed_mixer_steps_match_original_arithmetic_for_fresh_states_and_bytes() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_seed_mixer_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 512);
        for case in cases {
            let mut state = words(&case["state"]);
            mix_byte(
                &mut state,
                u8::try_from(case["input"].as_u64().unwrap()).unwrap(),
            );
            assert_eq!(state, words(&case["next_state"]));
        }
    }

    #[test]
    fn complete_seed_mixer_matches_fresh_original_loop_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_seed_mixer_full_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 8);
        let mask = *decode_sap_setup_seed_material(&[0; 16]).expose();
        for case in cases {
            let logical: [u8; 16] = case["input"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let encoded = std::array::from_fn(|i| logical[i] ^ mask[i]);
            let material = decode_sap_setup_seed_material(&encoded);
            let result = mix_sap_setup_seed_material(&words(&case["initial_state"]), &material);
            assert_eq!(result.expose(), &words(&case["final_state"]));
            assert_eq!(format!("{result:?}"), "SapSetupMixState([redacted])");
        }
    }
    #[test]
    fn initializer_injection_matches_all_byte_and_fresh_state_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_mixer_initialization_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 512);
        for case in cases {
            let mut state = words(&case["state"]);
            inject_byte(
                &mut state,
                u8::try_from(case["input"].as_u64().unwrap()).unwrap(),
            );
            assert_eq!(state, words(&case["next_state"]));
        }
    }

    #[test]
    fn initializer_follows_fresh_original_dispatch_paths_and_checks_prefix_length() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_setup_mixer_initialization_path_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 32);
        let mut counts = [false; 4];
        for case in cases {
            let state = words(&case["state"]);
            let data: Vec<u8> = case["input"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            let (actual, count) = initialize_words(&state, &data).unwrap();
            assert_eq!(actual.expose(), &words(&case["next_state"]));
            assert_eq!(count, case["bytes_consumed"].as_u64().unwrap() as usize);
            assert!(initialize_words(&state, &data[..count - 1]).is_none());
            assert_eq!(initialize_words(&state, &data[..count]).unwrap().0, actual);
            counts[count - 1] = true;
        }
        assert!(counts.into_iter().all(|seen| seen));
    }
}
