//! Request-parameter producer mixer, using owned bytes and logical word state.

/// Mix the producer's four words through its first, sixteen-byte, and last loops.
///
/// State order is the recurrence order [word0, control_word, word2, word3].
/// `first_bytes` supplies the first loop (one or two bytes); `material` supplies
/// the sixteen-byte loop and its first one to three bytes supply the last loop.
/// This implements the mixer at the established loop boundary. Producing these
/// inputs, final table parameters, block processing and complete requests remain
/// separate stages. No key/IV role is implied by these inputs.
pub fn mix_sap_request_parameter_state(
    mut state: [u32; 4],
    first_bytes: &[u8; 2],
    material: &[u8; 16],
) -> [u32; 4] {
    let first_count = 2 - (state[1] & 1);
    for &byte in &first_bytes[..first_count as usize] {
        state[3] = first_step(state[3], byte);
        state[1] = state[1].wrapping_add(1);
    }
    for (i, &byte) in material.iter().enumerate() {
        state = middle_step(state, byte);
        if i != 15 {
            state[0] ^= 0x1f3db905;
        }
    }
    let remainder = state[1].wrapping_sub(0x50e6cd07) % 3;
    let last_count = 1 + (3 - remainder) % 3;
    for (i, &byte) in material[..last_count as usize].iter().enumerate() {
        state[3] = last_step(state[3], byte);
        if i + 1 != last_count as usize {
            state[1] = state[1].wrapping_add(1);
        }
    }
    state
}

#[inline(never)]
fn first_step(input_word: u32, input_byte: u8) -> u32 {
    let v0: u32 = ((0x0u32 as u32) << 8) | ((input_byte as u32) << 0);
    let v1: u32 = (0x2u32).wrapping_mul(v0);
    let v2: u8 = ((v1 >> 8) as u8) & 0x1u8;
    let v3: u8 = ((v1 >> 4) as u8) & 0x7u8;
    let v4: u8 = ((v1 >> 2) as u8) & 0x1u8;
    let v5: u32 = ((0x0u32 as u32) << 9)
        | ((v2 as u32) << 8)
        | ((0x0u8 as u32) << 7)
        | ((v3 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v4 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v6: u32 = (0xffffffffu32).wrapping_mul(v5);
    let v7: u32 = ((0x79a6a0bau32).wrapping_add(v0)).wrapping_add(v6);
    let v8: u32 = 0x306b1c5cu32 ^ input_word ^ v7;
    let v9: u32 = (0x2u32).wrapping_mul(v8);
    let v10: u32 = (0x72dd94u32).wrapping_add(v9);
    let v11: u8 = ((v10 >> 31) as u8) & 0x1u8;
    let v12: u8 = ((v10 >> 28) as u8) & 0x1u8;
    let v13: u8 = ((v10 >> 23) as u8) & 0x7u8;
    let v14: u8 = ((v10 >> 19) as u8) & 0x3u8;
    let v15: u8 = ((v10 >> 16) as u8) & 0x3u8;
    let v16: u8 = ((v10 >> 11) as u8) & 0xfu8;
    let v17: u8 = ((v10 >> 6) as u8) & 0x7u8;
    let v18: u8 = ((v10 >> 2) as u8) & 0x3u8;
    let v19: u32 = ((v11 as u32) << 31)
        | ((0x0u8 as u32) << 29)
        | ((v12 as u32) << 28)
        | ((0x0u8 as u32) << 26)
        | ((v13 as u32) << 23)
        | ((0x0u8 as u32) << 21)
        | ((v14 as u32) << 19)
        | ((0x0u8 as u32) << 18)
        | ((v15 as u32) << 16)
        | ((0x0u8 as u32) << 15)
        | ((v16 as u32) << 11)
        | ((0x0u8 as u32) << 9)
        | ((v17 as u32) << 6)
        | ((0x0u8 as u32) << 4)
        | ((v18 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v20: u32 = (0xffffffffu32).wrapping_mul(v19);
    let v21: u32 = ((0x4a072bb0u32).wrapping_add(v20)).wrapping_add(v8);
    v21
}

#[inline(never)]
fn middle_step(state: [u32; 4], input_byte: u8) -> [u32; 4] {
    let [state_0, state_1, state_2, state_3] = state;
    let v0: u8 = ((state_3 >> 31) as u8) & 0x1u8;
    let v1: u8 = ((state_3 >> 30) as u8) & 0x1u8;
    let v2: u8 = (!v1) & 0x1u8;
    let v3: u8 = ((state_3 >> 28) as u8) & 0x3u8;
    let v4: u8 = ((state_3 >> 27) as u8) & 0x1u8;
    let v5: u8 = (!v4) & 0x1u8;
    let v6: u8 = ((state_3 >> 25) as u8) & 0x3u8;
    let v7: u8 = ((state_3 >> 22) as u8) & 0x7u8;
    let v8: u8 = (!v7) & 0x7u8;
    let v9: u8 = ((state_3 >> 20) as u8) & 0x3u8;
    let v10: u8 = ((state_3 >> 18) as u8) & 0x3u8;
    let v11: u8 = (!v10) & 0x3u8;
    let v12: u8 = ((state_3 >> 17) as u8) & 0x1u8;
    let v13: u8 = ((state_3 >> 15) as u8) & 0x3u8;
    let v14: u8 = (!v13) & 0x3u8;
    let v15: u8 = ((state_3 >> 14) as u8) & 0x1u8;
    let v16: u8 = ((state_3 >> 10) as u8) & 0xfu8;
    let v17: u8 = (!v16) & 0xfu8;
    let v18: u8 = ((state_3 >> 8) as u8) & 0x3u8;
    let v19: u8 = ((state_3 >> 5) as u8) & 0x7u8;
    let v20: u8 = (!v19) & 0x7u8;
    let v21: u8 = ((state_3 >> 3) as u8) & 0x3u8;
    let v22: u8 = ((state_3 >> 1) as u8) & 0x3u8;
    let v23: u8 = (!v22) & 0x3u8;
    let v24: u8 = ((state_3 >> 0) as u8) & 0x1u8;
    let v25: u32 = ((v0 as u32) << 31)
        | ((v2 as u32) << 30)
        | ((v3 as u32) << 28)
        | ((v5 as u32) << 27)
        | ((v6 as u32) << 25)
        | ((v8 as u32) << 22)
        | ((v9 as u32) << 20)
        | ((v11 as u32) << 18)
        | ((v12 as u32) << 17)
        | ((v14 as u32) << 15)
        | ((v15 as u32) << 14)
        | ((v17 as u32) << 10)
        | ((v18 as u32) << 8)
        | ((v20 as u32) << 5)
        | ((v21 as u32) << 3)
        | ((v23 as u32) << 1)
        | ((v24 as u32) << 0);
    let v26: u32 = (0x2u32).wrapping_mul(v25);
    let v27: u8 = ((input_byte >> 1) as u8) & 0x7fu8;
    let v28: u32 = ((0x0u32 as u32) << 8) | ((v27 as u32) << 1) | ((0x0u8 as u32) << 0);
    let v29: u32 = (0x37210c06u32).wrapping_mul(v28);
    let v30: u8 = (!v27) & 0x7fu8;
    let v31: u8 = ((input_byte >> 0) as u8) & 0x1u8;
    let v32: u32 = ((0xfbdffdu32 as u32) << 8) | ((v30 as u32) << 1) | ((v31 as u32) << 0);
    let v33: u32 = (0x9b908603u32).wrapping_mul(v32);
    let v34: u32 = (0x6e42180cu32).wrapping_mul(v28);
    let v35: u8 = ((state_0 >> 30) as u8) & 0x3u8;
    let v36: u8 = (!v35) & 0x3u8;
    let v37: u8 = ((state_0 >> 29) as u8) & 0x1u8;
    let v38: u8 = ((state_0 >> 27) as u8) & 0x3u8;
    let v39: u8 = (!v38) & 0x3u8;
    let v40: u8 = ((state_0 >> 24) as u8) & 0x7u8;
    let v41: u8 = (state_0 >> 16) as u8;
    let v42: u8 = !v41;
    let v43: u8 = ((state_0 >> 15) as u8) & 0x1u8;
    let v44: u8 = ((state_0 >> 13) as u8) & 0x3u8;
    let v45: u8 = (!v44) & 0x3u8;
    let v46: u8 = ((state_0 >> 12) as u8) & 0x1u8;
    let v47: u8 = ((state_0 >> 11) as u8) & 0x1u8;
    let v48: u8 = (!v47) & 0x1u8;
    let v49: u8 = ((state_0 >> 9) as u8) & 0x3u8;
    let v50: u8 = ((state_0 >> 7) as u8) & 0x3u8;
    let v51: u8 = (!v50) & 0x3u8;
    let v52: u8 = ((state_0 >> 3) as u8) & 0xfu8;
    let v53: u8 = ((state_0 >> 2) as u8) & 0x1u8;
    let v54: u8 = (!v53) & 0x1u8;
    let v55: u8 = ((state_0 >> 0) as u8) & 0x3u8;
    let v56: u32 = ((v36 as u32) << 30)
        | ((v37 as u32) << 29)
        | ((v39 as u32) << 27)
        | ((v40 as u32) << 24)
        | ((v42 as u32) << 16)
        | ((v43 as u32) << 15)
        | ((v45 as u32) << 13)
        | ((v46 as u32) << 12)
        | ((v48 as u32) << 11)
        | ((v49 as u32) << 9)
        | ((v51 as u32) << 7)
        | ((v52 as u32) << 3)
        | ((v54 as u32) << 2)
        | ((v55 as u32) << 0);
    let v57: u32 = (0x2u32).wrapping_mul(v56);
    let v58: u32 = (0x37210c06u32).wrapping_mul(v32);
    let v59: u32 = (((0x86f23c98u32).wrapping_add(v34)).wrapping_add(v57)).wrapping_add(v58);
    let v60: u8 = ((v59 >> 29) as u8) & 0x7u8;
    let v61: u8 = ((v59 >> 27) as u8) & 0x1u8;
    let v62: u8 = ((v59 >> 24) as u8) & 0x3u8;
    let v63: u8 = ((v59 >> 22) as u8) & 0x1u8;
    let v64: u8 = ((v59 >> 18) as u8) & 0x7u8;
    let v65: u8 = ((v59 >> 16) as u8) & 0x1u8;
    let v66: u8 = ((v59 >> 9) as u8) & 0x7u8;
    let v67: u8 = ((v59 >> 6) as u8) & 0x3u8;
    let v68: u8 = ((v59 >> 4) as u8) & 0x1u8;
    let v69: u8 = ((v59 >> 1) as u8) & 0x3u8;
    let v70: u32 = ((v60 as u32) << 29)
        | ((0x0u8 as u32) << 28)
        | ((v61 as u32) << 27)
        | ((0x0u8 as u32) << 26)
        | ((v62 as u32) << 24)
        | ((0x0u8 as u32) << 23)
        | ((v63 as u32) << 22)
        | ((0x0u8 as u32) << 21)
        | ((v64 as u32) << 18)
        | ((0x0u8 as u32) << 17)
        | ((v65 as u32) << 16)
        | ((0x0u8 as u32) << 12)
        | ((v66 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v67 as u32) << 6)
        | ((0x0u8 as u32) << 5)
        | ((v68 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v69 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v71: u32 = (0xffffffffu32).wrapping_mul(v70);
    let v72: u32 = ((((0x3927a5b7u32).wrapping_add(v29)).wrapping_add(v33)).wrapping_add(v71))
        .wrapping_add(v56);
    let v73: u8 = ((v72 >> 31) as u8) & 0x1u8;
    let v74: u8 = ((v72 >> 28) as u8) & 0x7u8;
    let v75: u8 = (!v74) & 0x7u8;
    let v76: u8 = ((v72 >> 27) as u8) & 0x1u8;
    let v77: u8 = ((v72 >> 26) as u8) & 0x1u8;
    let v78: u8 = (!v77) & 0x1u8;
    let v79: u8 = ((v72 >> 25) as u8) & 0x1u8;
    let v80: u8 = ((v72 >> 23) as u8) & 0x3u8;
    let v81: u8 = (!v80) & 0x3u8;
    let v82: u8 = ((v72 >> 22) as u8) & 0x1u8;
    let v83: u8 = ((v72 >> 21) as u8) & 0x1u8;
    let v84: u8 = (!v83) & 0x1u8;
    let v85: u8 = ((v72 >> 20) as u8) & 0x1u8;
    let v86: u8 = ((v72 >> 17) as u8) & 0x7u8;
    let v87: u8 = (!v86) & 0x7u8;
    let v88: u8 = ((v72 >> 16) as u8) & 0x1u8;
    let v89: u8 = ((v72 >> 15) as u8) & 0x1u8;
    let v90: u8 = (!v89) & 0x1u8;
    let v91: u8 = ((v72 >> 11) as u8) & 0xfu8;
    let v92: u8 = ((v72 >> 8) as u8) & 0x7u8;
    let v93: u8 = (!v92) & 0x7u8;
    let v94: u8 = ((v72 >> 7) as u8) & 0x1u8;
    let v95: u8 = ((v72 >> 5) as u8) & 0x3u8;
    let v96: u8 = (!v95) & 0x3u8;
    let v97: u8 = ((v72 >> 4) as u8) & 0x1u8;
    let v98: u8 = ((v72 >> 3) as u8) & 0x1u8;
    let v99: u8 = (!v98) & 0x1u8;
    let v100: u8 = ((v72 >> 2) as u8) & 0x1u8;
    let v101: u8 = ((input_byte >> 1) as u8) & 0x1u8;
    let v102: u8 = (((v101 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x3u8;
    let v103: u8 = ((0x2u8).wrapping_mul(v102)) & 0x3u8;
    let v104: u8 = (!v101) & 0x1u8;
    let v105: u8 = (((v104 as u8) << 1) | ((v31 as u8) << 0)) & 0x3u8;
    let v106: u8 = ((0x3u8).wrapping_mul(v105)) & 0x3u8;
    let v107: u8 = ((v59 >> 1) as u8) & 0x1u8;
    let v108: u8 = (((v107 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x3u8;
    let v109: u8 = ((0x3u8).wrapping_mul(v108)) & 0x3u8;
    let v110: u8 = (((((0x3u8).wrapping_add(v55)).wrapping_add(v103)).wrapping_add(v106))
        .wrapping_add(v109))
        & 0x3u8;
    let v111: u8 = (!v110) & 0x3u8;
    let v112: u64 = ((0x0u32 as u64) << 32)
        | ((v73 as u64) << 31)
        | ((v75 as u64) << 28)
        | ((v76 as u64) << 27)
        | ((v78 as u64) << 26)
        | ((v79 as u64) << 25)
        | ((v81 as u64) << 23)
        | ((v82 as u64) << 22)
        | ((v84 as u64) << 21)
        | ((v85 as u64) << 20)
        | ((v87 as u64) << 17)
        | ((v88 as u64) << 16)
        | ((v90 as u64) << 15)
        | ((v91 as u64) << 11)
        | ((v93 as u64) << 8)
        | ((v94 as u64) << 7)
        | ((v96 as u64) << 5)
        | ((v97 as u64) << 4)
        | ((v99 as u64) << 3)
        | ((v100 as u64) << 2)
        | ((v111 as u64) << 0);
    let v113: u64 = (0xff00ff01u64).wrapping_mul(v112);
    let v114: u32 = ((v113 >> 40) as u32) & 0xffffffu32;
    let v115: u32 = ((0x0u8 as u32) << 24) | ((v114 as u32) << 0);
    let v116: u32 = (0xffffffffu32).wrapping_mul(v115);
    let v117: u32 = ((v114 as u32) << 8) | ((0x0u8 as u32) << 0);
    let v118: u32 = (0xffffffffu32).wrapping_mul(v117);
    let v119: u32 = ((v73 as u32) << 31)
        | ((v75 as u32) << 28)
        | ((v76 as u32) << 27)
        | ((v78 as u32) << 26)
        | ((v79 as u32) << 25)
        | ((v81 as u32) << 23)
        | ((v82 as u32) << 22)
        | ((v84 as u32) << 21)
        | ((v85 as u32) << 20)
        | ((v87 as u32) << 17)
        | ((v88 as u32) << 16)
        | ((v90 as u32) << 15)
        | ((v91 as u32) << 11)
        | ((v93 as u32) << 8)
        | ((v94 as u32) << 7)
        | ((v96 as u32) << 5)
        | ((v97 as u32) << 4)
        | ((v99 as u32) << 3)
        | ((v100 as u32) << 2)
        | ((v111 as u32) << 0);
    let v120: u32 = ((v116).wrapping_add(v118)).wrapping_add(v119);
    let v121: u8 = ((v120 >> 5) as u8) & 0x3u8;
    let v122: u8 = ((v113 >> 40) as u8) & 0x3u8;
    let v123: u8 = ((0x3u8).wrapping_mul(v122)) & 0x3u8;
    let v124: u8 = ((v111).wrapping_add(v123)) & 0x3u8;
    let v125: u32 = ((0x0u32 as u32) << 7)
        | ((v121 as u32) << 5)
        | ((0x0u8 as u32) << 2)
        | ((v124 as u32) << 0);
    let v126: u32 = (0xfffffffeu32).wrapping_mul(v125);
    let v127: u32 = ((((0x45189463u32).wrapping_add(v116)).wrapping_add(v118)).wrapping_add(v126))
        .wrapping_add(v119);
    let v128: u32 = 0x30b61308u32 ^ v72 ^ v127;
    let v129: u8 = ((state_2 >> 30) as u8) & 0x3u8;
    let v130: u8 = (!v129) & 0x3u8;
    let v131: u8 = ((state_2 >> 29) as u8) & 0x1u8;
    let v132: u8 = ((state_2 >> 24) as u8) & 0x1fu8;
    let v133: u8 = (!v132) & 0x1fu8;
    let v134: u8 = (state_2 >> 16) as u8;
    let v135: u8 = ((state_2 >> 15) as u8) & 0x1u8;
    let v136: u8 = (!v135) & 0x1u8;
    let v137: u8 = ((state_2 >> 14) as u8) & 0x1u8;
    let v138: u8 = ((state_2 >> 13) as u8) & 0x1u8;
    let v139: u8 = (!v138) & 0x1u8;
    let v140: u8 = ((state_2 >> 12) as u8) & 0x1u8;
    let v141: u8 = ((state_2 >> 10) as u8) & 0x3u8;
    let v142: u8 = (!v141) & 0x3u8;
    let v143: u8 = ((state_2 >> 7) as u8) & 0x7u8;
    let v144: u8 = ((state_2 >> 6) as u8) & 0x1u8;
    let v145: u8 = (!v144) & 0x1u8;
    let v146: u8 = ((state_2 >> 5) as u8) & 0x1u8;
    let v147: u8 = ((state_2 >> 1) as u8) & 0xfu8;
    let v148: u8 = (!v147) & 0xfu8;
    let v149: u8 = ((state_2 >> 0) as u8) & 0x1u8;
    let v150: u32 = ((v130 as u32) << 30)
        | ((v131 as u32) << 29)
        | ((v133 as u32) << 24)
        | ((v134 as u32) << 16)
        | ((v136 as u32) << 15)
        | ((v137 as u32) << 14)
        | ((v139 as u32) << 13)
        | ((v140 as u32) << 12)
        | ((v142 as u32) << 10)
        | ((v143 as u32) << 7)
        | ((v145 as u32) << 6)
        | ((v146 as u32) << 5)
        | ((v148 as u32) << 1)
        | ((v149 as u32) << 0);
    let v151: u32 = ((0x1u32).wrapping_add(v128)).wrapping_add(v150);
    let v152: u32 = ((v151 >> 23) as u32) & 0x1ffu32;
    let v153: u8 = ((v151 >> 16) as u8) & 0x3fu8;
    let v154: u8 = ((v151 >> 9) as u8) & 0x3fu8;
    let v155: u8 = ((v151 >> 2) as u8) & 0x3fu8;
    let v156: u8 = ((state_0 >> 0) as u8) & 0x1u8;
    let v157: u8 = (((0x1u8).wrapping_add(v31)).wrapping_add(v156)) & 0x1u8;
    let v158: u8 = (!v157) & 0x1u8;
    let v159: u8 = ((v113 >> 40) as u8) & 0x1u8;
    let v160: u8 = (((0x1u8).wrapping_add(v158)).wrapping_add(v159)) & 0x1u8;
    let v161: u8 = (v157 ^ v160) & 0x1u8;
    let v162: u8 = (((0x1u8).wrapping_add(v149)).wrapping_add(v161)) & 0x1u8;
    let v163: u32 = ((v152 as u32) << 23)
        | ((0x0u8 as u32) << 22)
        | ((v153 as u32) << 16)
        | ((0x0u8 as u32) << 15)
        | ((v154 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v155 as u32) << 2)
        | ((0x0u8 as u32) << 1)
        | ((v162 as u32) << 0);
    let v164: u32 = (0x2u32).wrapping_mul(v163);
    let v165: u32 = (0x2u32).wrapping_mul(state_1);
    let v166: u32 = (0x4u32).wrapping_mul(v163);
    let v167: u8 = ((v151 >> 31) as u8) & 0x1u8;
    let v168: u8 = (v151 >> 23) as u8;
    let v169: u8 = !v168;
    let v170: u8 = ((v151 >> 22) as u8) & 0x1u8;
    let v171: u8 = (!v153) & 0x3fu8;
    let v172: u8 = ((v151 >> 15) as u8) & 0x1u8;
    let v173: u8 = (!v154) & 0x3fu8;
    let v174: u8 = ((v151 >> 8) as u8) & 0x1u8;
    let v175: u8 = (!v155) & 0x3fu8;
    let v176: u8 = ((v151 >> 1) as u8) & 0x1u8;
    let v177: u8 = (!v162) & 0x1u8;
    let v178: u32 = ((v167 as u32) << 31)
        | ((v169 as u32) << 23)
        | ((v170 as u32) << 22)
        | ((v171 as u32) << 16)
        | ((v172 as u32) << 15)
        | ((v173 as u32) << 9)
        | ((v174 as u32) << 8)
        | ((v175 as u32) << 2)
        | ((v176 as u32) << 1)
        | ((v177 as u32) << 0);
    let v179: u32 = (0x2u32).wrapping_mul(v178);
    let v180: u32 = (((0xeb367f6u32).wrapping_add(v165)).wrapping_add(v166)).wrapping_add(v179);
    let v181: u8 = ((v180 >> 27) as u8) & 0x1u8;
    let v182: u8 = ((v180 >> 25) as u8) & 0x1u8;
    let v183: u8 = ((v180 >> 19) as u8) & 0x7u8;
    let v184: u8 = ((v180 >> 16) as u8) & 0x1u8;
    let v185: u8 = ((v180 >> 12) as u8) & 0x3u8;
    let v186: u8 = ((v180 >> 9) as u8) & 0x1u8;
    let v187: u8 = ((v180 >> 6) as u8) & 0x1u8;
    let v188: u8 = ((v180 >> 3) as u8) & 0x1u8;
    let v189: u32 = ((0x0u8 as u32) << 28)
        | ((v181 as u32) << 27)
        | ((0x0u8 as u32) << 26)
        | ((v182 as u32) << 25)
        | ((0x0u8 as u32) << 22)
        | ((v183 as u32) << 19)
        | ((0x0u8 as u32) << 17)
        | ((v184 as u32) << 16)
        | ((0x0u8 as u32) << 14)
        | ((v185 as u32) << 12)
        | ((0x0u8 as u32) << 10)
        | ((v186 as u32) << 9)
        | ((0x0u8 as u32) << 7)
        | ((v187 as u32) << 6)
        | ((0x0u8 as u32) << 4)
        | ((v188 as u32) << 3)
        | ((0x0u8 as u32) << 0);
    let v190: u32 = (0xffffffffu32).wrapping_mul(v189);
    let v191: u32 = ((((0x34764d1fu32).wrapping_add(state_1)).wrapping_add(v164))
        .wrapping_add(v190))
    .wrapping_add(v178);
    let v192: u32 = 0x4cd125c2u32 ^ state_3 ^ v191;
    let v193: u32 = (0x2u32).wrapping_mul(v192);
    let v194: u32 = (0x63afe5au32).wrapping_add(v193);
    let v195: u8 = ((v194 >> 28) as u8) & 0x1u8;
    let v196: u8 = ((v194 >> 26) as u8) & 0x1u8;
    let v197: u8 = ((v194 >> 21) as u8) & 0x1u8;
    let v198: u8 = ((v194 >> 19) as u8) & 0x1u8;
    let v199: u8 = ((v194 >> 17) as u8) & 0x1u8;
    let v200: u8 = ((v194 >> 12) as u8) & 0x1u8;
    let v201: u8 = ((v194 >> 10) as u8) & 0x1u8;
    let v202: u8 = ((v194 >> 7) as u8) & 0x3u8;
    let v203: u8 = ((v194 >> 5) as u8) & 0x1u8;
    let v204: u8 = ((v194 >> 1) as u8) & 0x3u8;
    let v205: u32 = ((0x0u8 as u32) << 29)
        | ((v195 as u32) << 28)
        | ((0x0u8 as u32) << 27)
        | ((v196 as u32) << 26)
        | ((0x0u8 as u32) << 22)
        | ((v197 as u32) << 21)
        | ((0x0u8 as u32) << 20)
        | ((v198 as u32) << 19)
        | ((0x0u8 as u32) << 18)
        | ((v199 as u32) << 17)
        | ((0x0u8 as u32) << 13)
        | ((v200 as u32) << 12)
        | ((0x0u8 as u32) << 11)
        | ((v201 as u32) << 10)
        | ((0x0u8 as u32) << 9)
        | ((v202 as u32) << 7)
        | ((0x0u8 as u32) << 6)
        | ((v203 as u32) << 5)
        | ((0x0u8 as u32) << 3)
        | ((v204 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v206: u32 = (0xffffffffu32).wrapping_mul(v205);
    let v207: u32 = ((0xed328a00u32).wrapping_add(v206)).wrapping_add(v192);
    let v208: u8 = ((v207 >> 28) as u8) & 0xfu8;
    let v209: u8 = ((v207 >> 27) as u8) & 0x1u8;
    let v210: u8 = (!v209) & 0x1u8;
    let v211: u8 = ((v207 >> 26) as u8) & 0x1u8;
    let v212: u8 = ((v207 >> 25) as u8) & 0x1u8;
    let v213: u8 = (!v212) & 0x1u8;
    let v214: u8 = ((v207 >> 21) as u8) & 0xfu8;
    let v215: u8 = ((v207 >> 20) as u8) & 0x1u8;
    let v216: u8 = (!v215) & 0x1u8;
    let v217: u8 = ((v207 >> 19) as u8) & 0x1u8;
    let v218: u8 = ((v207 >> 18) as u8) & 0x1u8;
    let v219: u8 = (!v218) & 0x1u8;
    let v220: u8 = ((v207 >> 17) as u8) & 0x1u8;
    let v221: u8 = ((v207 >> 16) as u8) & 0x1u8;
    let v222: u8 = (!v221) & 0x1u8;
    let v223: u8 = ((v207 >> 12) as u8) & 0xfu8;
    let v224: u8 = ((v207 >> 11) as u8) & 0x1u8;
    let v225: u8 = (!v224) & 0x1u8;
    let v226: u8 = ((v207 >> 10) as u8) & 0x1u8;
    let v227: u8 = ((v207 >> 9) as u8) & 0x1u8;
    let v228: u8 = (!v227) & 0x1u8;
    let v229: u8 = ((v207 >> 8) as u8) & 0x1u8;
    let v230: u8 = ((v207 >> 6) as u8) & 0x3u8;
    let v231: u8 = (!v230) & 0x3u8;
    let v232: u8 = ((v207 >> 5) as u8) & 0x1u8;
    let v233: u8 = ((v207 >> 4) as u8) & 0x1u8;
    let v234: u8 = (!v233) & 0x1u8;
    let v235: u8 = ((v207 >> 2) as u8) & 0x3u8;
    let v236: u8 = ((v194 >> 1) as u8) & 0x1u8;
    let v237: u8 = (((v236 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x3u8;
    let v238: u8 = ((0x3u8).wrapping_mul(v237)) & 0x3u8;
    let v239: u8 = ((state_3 >> 0) as u8) & 0x3u8;
    let v240: u8 = ((state_1 >> 0) as u8) & 0x3u8;
    let v241: u8 = (((0x0u8 as u8) << 1) | ((v162 as u8) << 0)) & 0x3u8;
    let v242: u8 = ((0x2u8).wrapping_mul(v241)) & 0x3u8;
    let v243: u8 = (((v176 as u8) << 1) | ((v177 as u8) << 0)) & 0x3u8;
    let v244: u8 = ((((0x3u8).wrapping_add(v240)).wrapping_add(v242)).wrapping_add(v243)) & 0x3u8;
    let v245: u8 = (0x2u8 ^ v239 ^ v244) & 0x3u8;
    let v246: u8 = ((v238).wrapping_add(v245)) & 0x3u8;
    let v247: u8 = (!v246) & 0x3u8;
    let v248: u32 = ((v208 as u32) << 28)
        | ((v210 as u32) << 27)
        | ((v211 as u32) << 26)
        | ((v213 as u32) << 25)
        | ((v214 as u32) << 21)
        | ((v216 as u32) << 20)
        | ((v217 as u32) << 19)
        | ((v219 as u32) << 18)
        | ((v220 as u32) << 17)
        | ((v222 as u32) << 16)
        | ((v223 as u32) << 12)
        | ((v225 as u32) << 11)
        | ((v226 as u32) << 10)
        | ((v228 as u32) << 9)
        | ((v229 as u32) << 8)
        | ((v231 as u32) << 6)
        | ((v232 as u32) << 5)
        | ((v234 as u32) << 4)
        | ((v235 as u32) << 2)
        | ((v247 as u32) << 0);
    let v249: u32 = (0x2u32).wrapping_mul(v248);
    let v250: u32 = (v26).wrapping_add(v249);
    let v251: u8 = ((v250 >> 31) as u8) & 0x1u8;
    let v252: u8 = ((v250 >> 29) as u8) & 0x1u8;
    let v253: u8 = ((v250 >> 22) as u8) & 0xfu8;
    let v254: u8 = ((v250 >> 20) as u8) & 0x1u8;
    let v255: u8 = ((v250 >> 16) as u8) & 0x7u8;
    let v256: u8 = ((v250 >> 14) as u8) & 0x1u8;
    let v257: u8 = ((v250 >> 11) as u8) & 0x3u8;
    let v258: u8 = ((v250 >> 9) as u8) & 0x1u8;
    let v259: u8 = ((v250 >> 7) as u8) & 0x1u8;
    let v260: u8 = ((v250 >> 4) as u8) & 0x1u8;
    let v261: u8 = ((v250 >> 2) as u8) & 0x1u8;
    let v262: u32 = ((v251 as u32) << 31)
        | ((0x0u8 as u32) << 30)
        | ((v252 as u32) << 29)
        | ((0x0u8 as u32) << 26)
        | ((v253 as u32) << 22)
        | ((0x0u8 as u32) << 21)
        | ((v254 as u32) << 20)
        | ((0x0u8 as u32) << 19)
        | ((v255 as u32) << 16)
        | ((0x0u8 as u32) << 15)
        | ((v256 as u32) << 14)
        | ((0x0u8 as u32) << 13)
        | ((v257 as u32) << 11)
        | ((0x0u8 as u32) << 10)
        | ((v258 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v259 as u32) << 7)
        | ((0x0u8 as u32) << 5)
        | ((v260 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v261 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v263: u32 = (0xffffffffu32).wrapping_mul(v262);
    let v264: u32 = (((0x51ebad4au32).wrapping_add(v263)).wrapping_add(v25)).wrapping_add(v248);
    let v265: u32 = 0x2aea5972u32 ^ state_2 ^ v207;
    let v266: u8 = ((v207 >> 28) as u8) & 0x7u8;
    let v267: u8 = ((v207 >> 31) as u8) & 0x1u8;
    let v268: u32 = ((v266 as u32) << 29)
        | ((v210 as u32) << 28)
        | ((v211 as u32) << 27)
        | ((v213 as u32) << 26)
        | ((v214 as u32) << 22)
        | ((v216 as u32) << 21)
        | ((v217 as u32) << 20)
        | ((v219 as u32) << 19)
        | ((v220 as u32) << 18)
        | ((v222 as u32) << 17)
        | ((v223 as u32) << 13)
        | ((v225 as u32) << 12)
        | ((v226 as u32) << 11)
        | ((v228 as u32) << 10)
        | ((v229 as u32) << 9)
        | ((v231 as u32) << 7)
        | ((v232 as u32) << 6)
        | ((v234 as u32) << 5)
        | ((v235 as u32) << 3)
        | ((v247 as u32) << 1)
        | ((v267 as u32) << 0);
    let v269: u32 = (v265).wrapping_add(v268);
    let v270: u8 = ((v269 >> 30) as u8) & 0x3u8;
    let v271: u8 = ((v269 >> 24) as u8) & 0xfu8;
    let v272: u8 = ((v269 >> 18) as u8) & 0x1fu8;
    let v273: u8 = ((v269 >> 14) as u8) & 0x7u8;
    let v274: u8 = ((v269 >> 10) as u8) & 0x3u8;
    let v275: u8 = ((v269 >> 3) as u8) & 0x3fu8;
    let v276: u8 = ((v269 >> 1) as u8) & 0x1u8;
    let v277: u32 = ((v270 as u32) << 30)
        | ((0x0u8 as u32) << 28)
        | ((v271 as u32) << 24)
        | ((0x0u8 as u32) << 23)
        | ((v272 as u32) << 18)
        | ((0x0u8 as u32) << 17)
        | ((v273 as u32) << 14)
        | ((0x0u8 as u32) << 12)
        | ((v274 as u32) << 10)
        | ((0x0u8 as u32) << 9)
        | ((v275 as u32) << 3)
        | ((0x0u8 as u32) << 2)
        | ((v276 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v278: u32 = (0x2u32).wrapping_mul(v277);
    let v279: u32 = (0x4u32).wrapping_mul(v277);
    let v280: u8 = ((v269 >> 31) as u8) & 0x1u8;
    let v281: u8 = ((v269 >> 30) as u8) & 0x1u8;
    let v282: u8 = (!v281) & 0x1u8;
    let v283: u8 = ((v269 >> 28) as u8) & 0x3u8;
    let v284: u8 = (!v271) & 0xfu8;
    let v285: u8 = ((v269 >> 23) as u8) & 0x1u8;
    let v286: u8 = (!v272) & 0x1fu8;
    let v287: u8 = ((v269 >> 17) as u8) & 0x1u8;
    let v288: u8 = (!v273) & 0x7u8;
    let v289: u8 = ((v269 >> 12) as u8) & 0x3u8;
    let v290: u8 = (!v274) & 0x3u8;
    let v291: u8 = ((v269 >> 9) as u8) & 0x1u8;
    let v292: u8 = (!v275) & 0x3fu8;
    let v293: u8 = ((v269 >> 2) as u8) & 0x1u8;
    let v294: u8 = (!v276) & 0x1u8;
    let v295: u8 = ((state_1 >> 0) as u8) & 0x1u8;
    let v296: u8 = (((0x1u8).wrapping_add(v295)).wrapping_add(v177)) & 0x1u8;
    let v297: u8 = (v149 ^ v24 ^ v296) & 0x1u8;
    let v298: u8 = ((v267).wrapping_add(v297)) & 0x1u8;
    let v299: u32 = ((v280 as u32) << 31)
        | ((v282 as u32) << 30)
        | ((v283 as u32) << 28)
        | ((v284 as u32) << 24)
        | ((v285 as u32) << 23)
        | ((v286 as u32) << 18)
        | ((v287 as u32) << 17)
        | ((v288 as u32) << 14)
        | ((v289 as u32) << 12)
        | ((v290 as u32) << 10)
        | ((v291 as u32) << 9)
        | ((v292 as u32) << 3)
        | ((v293 as u32) << 2)
        | ((v294 as u32) << 1)
        | ((v298 as u32) << 0);
    let v300: u32 = (0x2u32).wrapping_mul(v299);
    let v301: u32 = (0xaf1932f8u32).wrapping_add(state_1);
    let v302: u32 = 0xa150ad3u32 ^ v301 ^ v207;
    let v303: u32 = (0x2u32).wrapping_mul(v302);
    let v304: u8 = ((v303 >> 30) as u8) & 0x3u8;
    let v305: u8 = ((v303 >> 24) as u8) & 0x1fu8;
    let v306: u8 = ((v303 >> 20) as u8) & 0x3u8;
    let v307: u8 = ((v303 >> 18) as u8) & 0x1u8;
    let v308: u8 = ((v303 >> 13) as u8) & 0x7u8;
    let v309: u8 = ((v303 >> 8) as u8) & 0x7u8;
    let v310: u8 = ((v303 >> 4) as u8) & 0x1u8;
    let v311: u8 = ((v303 >> 2) as u8) & 0x1u8;
    let v312: u32 = ((v304 as u32) << 30)
        | ((0x0u8 as u32) << 29)
        | ((v305 as u32) << 24)
        | ((0x0u8 as u32) << 22)
        | ((v306 as u32) << 20)
        | ((0x0u8 as u32) << 19)
        | ((v307 as u32) << 18)
        | ((0x0u8 as u32) << 16)
        | ((v308 as u32) << 13)
        | ((0x0u8 as u32) << 11)
        | ((v309 as u32) << 8)
        | ((0x0u8 as u32) << 5)
        | ((v310 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v311 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v313: u32 = (0xffffffffu32).wrapping_mul(v312);
    let v314: u32 = ((0x6f9a738au32).wrapping_add(v313)).wrapping_add(v302);
    let v315: u8 = ((v314 >> 31) as u8) & 0x1u8;
    let v316: u8 = (!v315) & 0x1u8;
    let v317: u8 = ((v314 >> 29) as u8) & 0x3u8;
    let v318: u8 = ((v314 >> 28) as u8) & 0x1u8;
    let v319: u8 = (!v318) & 0x1u8;
    let v320: u8 = ((v314 >> 23) as u8) & 0x1fu8;
    let v321: u8 = ((v314 >> 21) as u8) & 0x3u8;
    let v322: u8 = (!v321) & 0x3u8;
    let v323: u8 = ((v314 >> 19) as u8) & 0x3u8;
    let v324: u8 = ((v314 >> 18) as u8) & 0x1u8;
    let v325: u8 = (!v324) & 0x1u8;
    let v326: u8 = ((v314 >> 17) as u8) & 0x1u8;
    let v327: u8 = ((v314 >> 15) as u8) & 0x3u8;
    let v328: u8 = (!v327) & 0x3u8;
    let v329: u8 = ((v314 >> 12) as u8) & 0x7u8;
    let v330: u8 = ((v314 >> 10) as u8) & 0x3u8;
    let v331: u8 = (!v330) & 0x3u8;
    let v332: u8 = ((v314 >> 7) as u8) & 0x7u8;
    let v333: u8 = ((v314 >> 4) as u8) & 0x7u8;
    let v334: u8 = (!v333) & 0x7u8;
    let v335: u8 = ((v314 >> 3) as u8) & 0x1u8;
    let v336: u8 = ((v314 >> 2) as u8) & 0x1u8;
    let v337: u8 = (!v336) & 0x1u8;
    let v338: u8 = ((v314 >> 1) as u8) & 0x1u8;
    let v339: u8 = (0x1u8 ^ v295 ^ v24 ^ v296) & 0x1u8;
    let v340: u8 = (!v339) & 0x1u8;
    let v341: u32 = ((v316 as u32) << 31)
        | ((v317 as u32) << 29)
        | ((v319 as u32) << 28)
        | ((v320 as u32) << 23)
        | ((v322 as u32) << 21)
        | ((v323 as u32) << 19)
        | ((v325 as u32) << 18)
        | ((v326 as u32) << 17)
        | ((v328 as u32) << 15)
        | ((v329 as u32) << 12)
        | ((v331 as u32) << 10)
        | ((v332 as u32) << 7)
        | ((v334 as u32) << 4)
        | ((v335 as u32) << 3)
        | ((v337 as u32) << 2)
        | ((v338 as u32) << 1)
        | ((v340 as u32) << 0);
    let v342: u32 = (0x2u32).wrapping_mul(v341);
    let v343: u32 = (((0x6104640eu32).wrapping_add(v279)).wrapping_add(v300)).wrapping_add(v342);
    let v344: u8 = ((v343 >> 29) as u8) & 0x7u8;
    let v345: u8 = ((v343 >> 27) as u8) & 0x1u8;
    let v346: u8 = ((v343 >> 23) as u8) & 0x7u8;
    let v347: u8 = ((v343 >> 14) as u8) & 0x3fu8;
    let v348: u8 = ((v343 >> 12) as u8) & 0x1u8;
    let v349: u8 = ((v343 >> 9) as u8) & 0x1u8;
    let v350: u8 = ((v343 >> 5) as u8) & 0x3u8;
    let v351: u8 = ((v343 >> 3) as u8) & 0x1u8;
    let v352: u32 = ((v344 as u32) << 29)
        | ((0x0u8 as u32) << 28)
        | ((v345 as u32) << 27)
        | ((0x0u8 as u32) << 26)
        | ((v346 as u32) << 23)
        | ((0x0u8 as u32) << 20)
        | ((v347 as u32) << 14)
        | ((0x0u8 as u32) << 13)
        | ((v348 as u32) << 12)
        | ((0x0u8 as u32) << 10)
        | ((v349 as u32) << 9)
        | ((0x0u8 as u32) << 7)
        | ((v350 as u32) << 5)
        | ((0x0u8 as u32) << 4)
        | ((v351 as u32) << 3)
        | ((0x0u8 as u32) << 0);
    let v353: u32 = (0xffffffffu32).wrapping_mul(v352);
    let v354: u32 = ((((0x264a1b3bu32).wrapping_add(v278)).wrapping_add(v353)).wrapping_add(v299))
        .wrapping_add(v341);
    let v355: u32 = v264 ^ v354;
    let v356: u32 = 0xc7c2d081u32 ^ v264 ^ v354;
    let v357: u8 = (!v317) & 0x3u8;
    let v358: u8 = (!v320) & 0x1fu8;
    let v359: u8 = (!v323) & 0x3u8;
    let v360: u8 = (!v326) & 0x1u8;
    let v361: u8 = (!v329) & 0x7u8;
    let v362: u8 = (!v332) & 0x7u8;
    let v363: u8 = (!v335) & 0x1u8;
    let v364: u8 = (!v338) & 0x1u8;
    let v365: u32 = ((v315 as u32) << 31)
        | ((v357 as u32) << 29)
        | ((v318 as u32) << 28)
        | ((v358 as u32) << 23)
        | ((v321 as u32) << 21)
        | ((v359 as u32) << 19)
        | ((v324 as u32) << 18)
        | ((v360 as u32) << 17)
        | ((v327 as u32) << 15)
        | ((v361 as u32) << 12)
        | ((v330 as u32) << 10)
        | ((v362 as u32) << 7)
        | ((v333 as u32) << 4)
        | ((v363 as u32) << 3)
        | ((v336 as u32) << 2)
        | ((v364 as u32) << 1)
        | ((v339 as u32) << 0);
    let v366: u32 = ((0x1u32).wrapping_add(v356)).wrapping_add(v365);
    let v367: u8 = ((v366 >> 30) as u8) & 0x3u8;
    let v368: u8 = ((v366 >> 28) as u8) & 0x1u8;
    let v369: u32 = ((v366 >> 13) as u32) & 0x1fffu32;
    let v370: u8 = ((v366 >> 8) as u8) & 0xfu8;
    let v371: u8 = ((v366 >> 3) as u8) & 0x1u8;
    let v372: u8 = (v24 ^ v296) & 0x1u8;
    let v373: u8 = (!v372) & 0x1u8;
    let v374: u8 = ((v24).wrapping_add(v373)) & 0x1u8;
    let v375: u8 = ((((0x1u8).wrapping_add(v340)).wrapping_add(v267)).wrapping_add(v297)) & 0x1u8;
    let v376: u8 = (0x1u8 ^ v374 ^ v375) & 0x1u8;
    let v377: u8 = (((0x1u8).wrapping_add(v376)).wrapping_add(v339)) & 0x1u8;
    let v378: u32 = ((v367 as u32) << 30)
        | ((0x0u8 as u32) << 29)
        | ((v368 as u32) << 28)
        | ((0x0u8 as u32) << 26)
        | ((v369 as u32) << 13)
        | ((0x0u8 as u32) << 12)
        | ((v370 as u32) << 8)
        | ((0x0u8 as u32) << 4)
        | ((v371 as u32) << 3)
        | ((0x0u8 as u32) << 1)
        | ((v377 as u32) << 0);
    let v379: u32 = (0x2u32).wrapping_mul(v378);
    let v380: u8 = (!v367) & 0x3u8;
    let v381: u8 = ((v366 >> 29) as u8) & 0x1u8;
    let v382: u8 = (!v368) & 0x1u8;
    let v383: u8 = ((v366 >> 26) as u8) & 0x3u8;
    let v384: u32 = (!v369) & 0x1fffu32;
    let v385: u8 = ((v366 >> 12) as u8) & 0x1u8;
    let v386: u8 = (!v370) & 0xfu8;
    let v387: u8 = ((v366 >> 4) as u8) & 0xfu8;
    let v388: u8 = (!v371) & 0x1u8;
    let v389: u8 = ((v366 >> 1) as u8) & 0x3u8;
    let v390: u8 = (!v377) & 0x1u8;
    let v391: u32 = ((v380 as u32) << 30)
        | ((v381 as u32) << 29)
        | ((v382 as u32) << 28)
        | ((v383 as u32) << 26)
        | ((v384 as u32) << 13)
        | ((v385 as u32) << 12)
        | ((v386 as u32) << 8)
        | ((v387 as u32) << 4)
        | ((v388 as u32) << 3)
        | ((v389 as u32) << 1)
        | ((v390 as u32) << 0);
    let v392: u32 = ((0x7ce6ddffu32).wrapping_add(v379)).wrapping_add(v391);
    let v393: u32 = (0x2u32).wrapping_mul(v265);
    let v394: u32 = (0x2u32).wrapping_mul(v356);
    let v395: u32 = ((0x2u32).wrapping_add(v393)).wrapping_add(v394);
    let v396: u8 = ((v395 >> 30) as u8) & 0x1u8;
    let v397: u8 = (v395 >> 17) as u8;
    let v398: u8 = ((v395 >> 15) as u8) & 0x1u8;
    let v399: u8 = ((v395 >> 13) as u8) & 0x1u8;
    let v400: u8 = ((v395 >> 8) as u8) & 0x7u8;
    let v401: u8 = ((v395 >> 6) as u8) & 0x1u8;
    let v402: u8 = ((v395 >> 1) as u8) & 0x1u8;
    let v403: u32 = ((0x0u8 as u32) << 31)
        | ((v396 as u32) << 30)
        | ((0x0u8 as u32) << 25)
        | ((v397 as u32) << 17)
        | ((0x0u8 as u32) << 16)
        | ((v398 as u32) << 15)
        | ((0x0u8 as u32) << 14)
        | ((v399 as u32) << 13)
        | ((0x0u8 as u32) << 11)
        | ((v400 as u32) << 8)
        | ((0x0u8 as u32) << 7)
        | ((v401 as u32) << 6)
        | ((0x0u8 as u32) << 2)
        | ((v402 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v404: u32 = (0xffffffffu32).wrapping_mul(v403);
    let v405: u32 = (((0x20ff53a2u32).wrapping_add(v404)).wrapping_add(v265)).wrapping_add(v356);
    let v406: u8 = ((v354 >> 30) as u8) & 0x3u8;
    let v407: u8 = ((v354 >> 29) as u8) & 0x1u8;
    let v408: u8 = (!v407) & 0x1u8;
    let v409: u8 = (v354 >> 21) as u8;
    let v410: u8 = ((v354 >> 19) as u8) & 0x3u8;
    let v411: u8 = (!v410) & 0x3u8;
    let v412: u8 = ((v354 >> 18) as u8) & 0x1u8;
    let v413: u8 = ((v354 >> 16) as u8) & 0x3u8;
    let v414: u8 = (!v413) & 0x3u8;
    let v415: u8 = ((v354 >> 14) as u8) & 0x3u8;
    let v416: u8 = ((v354 >> 9) as u8) & 0x1fu8;
    let v417: u8 = (!v416) & 0x1fu8;
    let v418: u8 = ((v354 >> 8) as u8) & 0x1u8;
    let v419: u8 = ((v354 >> 6) as u8) & 0x3u8;
    let v420: u8 = (!v419) & 0x3u8;
    let v421: u8 = ((v354 >> 5) as u8) & 0x1u8;
    let v422: u8 = ((v354 >> 4) as u8) & 0x1u8;
    let v423: u8 = (!v422) & 0x1u8;
    let v424: u8 = ((v354 >> 2) as u8) & 0x3u8;
    let v425: u8 = ((v354 >> 1) as u8) & 0x1u8;
    let v426: u8 = (!v425) & 0x1u8;
    let v427: u32 = ((v406 as u32) << 30)
        | ((v408 as u32) << 29)
        | ((v409 as u32) << 21)
        | ((v411 as u32) << 19)
        | ((v412 as u32) << 18)
        | ((v414 as u32) << 16)
        | ((v415 as u32) << 14)
        | ((v417 as u32) << 9)
        | ((v418 as u32) << 8)
        | ((v420 as u32) << 6)
        | ((v421 as u32) << 5)
        | ((v423 as u32) << 4)
        | ((v424 as u32) << 2)
        | ((v426 as u32) << 1)
        | ((v375 as u32) << 0);
    [v355, v392, v405, v427]
}

#[inline(never)]
fn last_step(input_word: u32, input_byte: u8) -> u32 {
    let v0: u32 = ((0x0u32 as u32) << 8) | ((input_byte as u32) << 0);
    let v1: u32 = (0x2u32).wrapping_mul(v0);
    let v2: u8 = ((v1 >> 4) as u8) & 0x7u8;
    let v3: u8 = ((v1 >> 2) as u8) & 0x1u8;
    let v4: u32 = ((0x0u32 as u32) << 7)
        | ((v2 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v3 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v5: u32 = (0xffffffffu32).wrapping_mul(v4);
    let v6: u32 = ((0x64f7553au32).wrapping_add(v0)).wrapping_add(v5);
    let v7: u32 = 0x2d3ae9dcu32 ^ input_word ^ v6;
    let v8: u32 = (0x2u32).wrapping_mul(v7);
    let v9: u32 = (0xd7458680u32).wrapping_add(v8);
    let v10: u8 = ((v9 >> 31) as u8) & 0x1u8;
    let v11: u8 = ((v9 >> 28) as u8) & 0x1u8;
    let v12: u8 = ((v9 >> 23) as u8) & 0x7u8;
    let v13: u8 = ((v9 >> 19) as u8) & 0x3u8;
    let v14: u8 = ((v9 >> 16) as u8) & 0x3u8;
    let v15: u8 = ((v9 >> 11) as u8) & 0xfu8;
    let v16: u8 = ((v9 >> 6) as u8) & 0x7u8;
    let v17: u8 = ((v9 >> 2) as u8) & 0x3u8;
    let v18: u32 = ((v10 as u32) << 31)
        | ((0x0u8 as u32) << 29)
        | ((v11 as u32) << 28)
        | ((0x0u8 as u32) << 26)
        | ((v12 as u32) << 23)
        | ((0x0u8 as u32) << 21)
        | ((v13 as u32) << 19)
        | ((0x0u8 as u32) << 18)
        | ((v14 as u32) << 16)
        | ((0x0u8 as u32) << 15)
        | ((v15 as u32) << 11)
        | ((0x0u8 as u32) << 9)
        | ((v16 as u32) << 6)
        | ((0x0u8 as u32) << 4)
        | ((v17 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v19: u32 = (0xffffffffu32).wrapping_mul(v18);
    let v20: u32 = ((0x35708026u32).wrapping_add(v19)).wrapping_add(v7);
    v20
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_parameter_mixer_matches_fresh_original_control_paths() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_parameter_mixer_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 64);
        let mut shapes = std::collections::BTreeSet::new();
        for case in cases.as_array().unwrap() {
            let words = |name: &str| -> [u32; 4] {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u32)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            };
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect()
            };
            let first = bytes("first_bytes");
            let material = bytes("material");
            let output = mix_sap_request_parameter_state(
                words("state"),
                first.as_slice().try_into().unwrap(),
                material.as_slice().try_into().unwrap(),
            );
            assert_eq!(output, words("next_state"));
            let counts: Vec<u64> = case["loop_counts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap())
                .collect();
            shapes.insert(counts);
        }
        assert_eq!(shapes.len(), 6);
    }
}
