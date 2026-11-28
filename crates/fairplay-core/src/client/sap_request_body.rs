//! Input preparation and final output encoding for the first-request body.

const BODY_MASK: [u8; 16] = [
    0xe5, 0x52, 0xd3, 0x44, 0x86, 0x5e, 0x4a, 0x59, 0x28, 0xeb, 0xf4, 0xbe, 0xae, 0xfe, 0x2a, 0xba,
];

const INPUT_BASIS: [u8; 16] = [
    0x9, 0xb5, 0x7c, 0x98, 0x1c, 0xbd, 0x13, 0xa6, 0x78, 0xd9, 0x8e, 0x7d, 0x79, 0x8f, 0x97, 0x54,
];
const FEEDBACK_INITIAL: [u32; 4] = [0xcc58703d, 0x43ba7776, 0x77845ed8, 0x985ded92];

/// Terminal four-word feedback state carried into block processing.
/// Its downstream meaning is still under analysis. Debug hides the words.
#[derive(Clone, PartialEq, Eq)]
pub struct SapRequestBodyFeedbackState([u32; 4]);

impl SapRequestBodyFeedbackState {
    /// Explicitly borrow the words in EDI/EDX/R15D/ECX recurrence order.
    pub fn expose(&self) -> &[u32; 4] {
        &self.0
    }
}
impl std::fmt::Debug for SapRequestBodyFeedbackState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapRequestBodyFeedbackState([redacted])")
    }
}

/// Normalize one encoded source span and apply the fixed byte-feedback pass.
///
/// The input is the 48-byte source record preceding block processing. Each byte
/// first changes from its retained affine basis to the code-derived input basis.
/// A four-word state, initialized from code constants, then evolves per byte.
///
/// The result still requires the three-block operation before final output
/// encoding. This does not construct the source record, select cryptographic
/// operands, generate the trailer or complete a first request. Inputs are owned
/// bytes; no original executable, address or account snapshot is required.
pub fn prepare_sap_first_request_body(source: &[u8; 48]) -> [u8; 48] {
    prepare_sap_first_request_body_with_state(source).0
}

/// Prepare the body and retain all terminal feedback words for the next stage.
/// Shares `prepare_sap_first_request_body`'s input and incomplete-request scope.
pub fn prepare_sap_first_request_body_with_state(
    source: &[u8; 48],
) -> ([u8; 48], SapRequestBodyFeedbackState) {
    let mut body =
        std::array::from_fn(|i| source[i].wrapping_mul(167).wrapping_add(18) ^ INPUT_BASIS[i & 15]);
    let state = mix_body(&mut body);
    (body, SapRequestBodyFeedbackState(state))
}

fn mix_body(body: &mut [u8; 48]) -> [u32; 4] {
    let mut state = FEEDBACK_INITIAL;
    for byte in body {
        *byte = feedback_step(&mut state, *byte);
    }
    state
}

/// Apply the final output-byte basis to one completed 48-byte request body.
///
/// The preceding body producer must already have run. This pass XORs a fixed
/// sixteen-byte code-derived mask, starting at the body's own offset zero. It
/// does not generate the body, select a key or IV, derive the trailer, frame a
/// request, or establish service acceptance. Applying it twice restores input.
/// No original executable, runtime address or account snapshot is required.
pub fn encode_sap_first_request_body(body: &mut [u8; 48]) {
    for (index, byte) in body.iter_mut().enumerate() {
        *byte ^= BODY_MASK[index & 15];
    }
}

// Straight-line data semantics from CoreFP 0x35127C..0x3514DC.
// Control-flow parity is checked separately over complete original 48-byte loops.
#[inline(never)]
fn feedback_step(state: &mut [u32; 4], input_byte: u8) -> u8 {
    let [state_0, state_1, state_2, state_3] = *state;
    let v0: u8 = ((state_0 >> 7) as u8) & 0x1u8;
    let v1: u8 = ((input_byte >> 4) as u8) & 0xfu8;
    let v2: u8 = ((input_byte >> 1) as u8) & 0x1u8;
    let v3: u32 = ((0x0u32 as u32) << 8)
        | ((v1 as u32) << 4)
        | ((0x0u8 as u32) << 2)
        | ((v2 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v4: u32 = (0x2u32).wrapping_mul(v3);
    let v5: u8 = (!v1) & 0xfu8;
    let v6: u8 = ((input_byte >> 2) as u8) & 0x3u8;
    let v7: u8 = (!v2) & 0x1u8;
    let v8: u8 = ((input_byte >> 0) as u8) & 0x1u8;
    let v9: u32 = ((0xf977b3u32 as u32) << 8)
        | ((v5 as u32) << 4)
        | ((v6 as u32) << 2)
        | ((v7 as u32) << 1)
        | ((v8 as u32) << 0);
    let v10: u32 = ((0x6884c0eu32).wrapping_add(v4)).wrapping_add(v9);
    let v11: u8 = ((v10 >> 7) as u8) & 0x1u8;
    let v12: u8 = (0x1u8 ^ v0 ^ v11) & 0x1u8;
    let v13: u8 = ((state_0 >> 6) as u8) & 0x1u8;
    let v14: u8 = (!v13) & 0x1u8;
    let v15: u8 = ((v10 >> 6) as u8) & 0x1u8;
    let v16: u8 = (v14 ^ v15) & 0x1u8;
    let v17: u8 = ((state_0 >> 3) as u8) & 0x7u8;
    let v18: u8 = (!v17) & 0x7u8;
    let v19: u8 = ((input_byte >> 4) as u8) & 0x3u8;
    let v20: u8 =
        (((v19 as u8) << 4) | ((0x0u8 as u8) << 2) | ((v2 as u8) << 1) | ((0x0u8 as u8) << 0))
            & 0x3fu8;
    let v21: u8 = ((0x2u8).wrapping_mul(v20)) & 0x3fu8;
    let v22: u8 = (!v19) & 0x3u8;
    let v23: u8 =
        (((v22 as u8) << 4) | ((v6 as u8) << 2) | ((v7 as u8) << 1) | ((v8 as u8) << 0)) & 0x3fu8;
    let v24: u8 = (((0xeu8).wrapping_add(v21)).wrapping_add(v23)) & 0x3fu8;
    let v25: u8 = ((v24 >> 3) as u8) & 0x7u8;
    let v26: u8 = (0x4u8 ^ v18 ^ v25) & 0x7u8;
    let v27: u8 = ((state_0 >> 2) as u8) & 0x1u8;
    let v28: u8 = (((0x0u8 as u8) << 2) | ((v2 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x7u8;
    let v29: u8 = ((0x2u8).wrapping_mul(v28)) & 0x7u8;
    let v30: u8 = ((input_byte >> 2) as u8) & 0x1u8;
    let v31: u8 = (((v30 as u8) << 2) | ((v7 as u8) << 1) | ((v8 as u8) << 0)) & 0x7u8;
    let v32: u8 = (((0x6u8).wrapping_add(v29)).wrapping_add(v31)) & 0x7u8;
    let v33: u8 = ((v32 >> 2) as u8) & 0x1u8;
    let v34: u8 = (0x1u8 ^ v27 ^ v33) & 0x1u8;
    let v35: u8 = ((state_0 >> 0) as u8) & 0x3u8;
    let v36: u8 = (!v35) & 0x3u8;
    let v37: u8 = (((v2 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x3u8;
    let v38: u8 = ((0x2u8).wrapping_mul(v37)) & 0x3u8;
    let v39: u8 = (((v7 as u8) << 1) | ((v8 as u8) << 0)) & 0x3u8;
    let v40: u8 = (((0x2u8).wrapping_add(v38)).wrapping_add(v39)) & 0x3u8;
    let v41: u8 = (v36 ^ v40) & 0x3u8;
    let v42: u8 = ((v12 as u8) << 7)
        | ((v16 as u8) << 6)
        | ((v26 as u8) << 3)
        | ((v34 as u8) << 2)
        | ((v41 as u8) << 0);
    let v43: u8 = (0x2u8).wrapping_mul(v42);
    let v44: u8 = ((v43 >> 4) as u8) & 0x3u8;
    let v45: u8 = ((v43 >> 1) as u8) & 0x1u8;
    let v46: u8 = ((0x0u8 as u8) << 6)
        | ((v44 as u8) << 4)
        | ((0x0u8 as u8) << 2)
        | ((v45 as u8) << 1)
        | ((0x0u8 as u8) << 0);
    let v47: u8 = (0xffu8).wrapping_mul(v46);
    let v48: u8 = ((0x19u8).wrapping_add(v47)).wrapping_add(v42);
    let v49: u8 = ((v48 >> 7) as u8) & 0x1u8;
    let v50: u8 = (!v49) & 0x1u8;
    let v51: u8 = ((v48 >> 6) as u8) & 0x1u8;
    let v52: u8 = ((v48 >> 2) as u8) & 0xfu8;
    let v53: u8 = (!v52) & 0xfu8;
    let v54: u8 = ((v48 >> 1) as u8) & 0x1u8;
    let v55: u8 = ((state_0 >> 0) as u8) & 0x1u8;
    let v56: u8 = (!v55) & 0x1u8;
    let v57: u8 = (v8 ^ v56) & 0x1u8;
    let v58: u8 = ((0x1u8).wrapping_add(v57)) & 0x1u8;
    let v59: u8 = (!v58) & 0x1u8;
    let v60: u8 = ((v50 as u8) << 7)
        | ((v51 as u8) << 6)
        | ((v53 as u8) << 2)
        | ((v54 as u8) << 1)
        | ((v59 as u8) << 0);
    let v61: u32 = (0xffffffffu32).wrapping_mul(state_1);
    let v62: u32 = ((0xe84ed3cau32).wrapping_add(v4)).wrapping_add(v9);
    let v63: u32 = (v62).wrapping_mul(v62);
    let v64: u8 = ((v63 >> 27) as u8) & 0x1fu8;
    let v65: u8 = ((v63 >> 25) as u8) & 0x1u8;
    let v66: u8 = ((v63 >> 20) as u8) & 0xfu8;
    let v67: u8 = ((v63 >> 16) as u8) & 0x7u8;
    let v68: u8 = ((v63 >> 8) as u8) & 0x1fu8;
    let v69: u8 = ((v63 >> 3) as u8) & 0xfu8;
    let v70: u8 = ((v40).wrapping_mul(v40)) & 0x3u8;
    let v71: u32 = ((v64 as u32) << 27)
        | ((0x0u8 as u32) << 26)
        | ((v65 as u32) << 25)
        | ((0x0u8 as u32) << 24)
        | ((v66 as u32) << 20)
        | ((0x0u8 as u32) << 19)
        | ((v67 as u32) << 16)
        | ((0x0u8 as u32) << 13)
        | ((v68 as u32) << 8)
        | ((0x0u8 as u32) << 7)
        | ((v69 as u32) << 3)
        | ((0x0u8 as u32) << 2)
        | ((v70 as u32) << 0);
    let v72: u32 = (0x2u32).wrapping_mul(v71);
    let v73: u32 = ((0xe3248fc8u32).wrapping_add(v4)).wrapping_add(v9);
    let v74: u32 = (v73).wrapping_mul(v73);
    let v75: u32 = (0x2u32).wrapping_mul(v74);
    let v76: u32 = ((v75 >> 19) as u32) & 0xfffu32;
    let v77: u8 = (v75 >> 9) as u8;
    let v78: u8 = ((v75 >> 3) as u8) & 0x1fu8;
    let v79: u32 = ((0x0u8 as u32) << 31)
        | ((v76 as u32) << 19)
        | ((0x0u8 as u32) << 17)
        | ((v77 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v78 as u32) << 3)
        | ((0x0u8 as u32) << 0);
    let v80: u32 = (0xffffffffu32).wrapping_mul(v79);
    let v81: u8 = ((v74 >> 30) as u8) & 0x3u8;
    let v82: u8 = (!v81) & 0x3u8;
    let v83: u32 = ((v74 >> 18) as u32) & 0xfffu32;
    let v84: u8 = ((v74 >> 16) as u8) & 0x3u8;
    let v85: u8 = (!v84) & 0x3u8;
    let v86: u8 = (v74 >> 8) as u8;
    let v87: u8 = ((v74 >> 7) as u8) & 0x1u8;
    let v88: u8 = (!v87) & 0x1u8;
    let v89: u8 = ((v74 >> 2) as u8) & 0x1fu8;
    let v90: u8 = ((v38).wrapping_add(v39)) & 0x3u8;
    let v91: u8 = ((v90).wrapping_mul(v90)) & 0x3u8;
    let v92: u8 = (!v91) & 0x3u8;
    let v93: u32 = ((v82 as u32) << 30)
        | ((v83 as u32) << 18)
        | ((v85 as u32) << 16)
        | ((v86 as u32) << 8)
        | ((v88 as u32) << 7)
        | ((v89 as u32) << 2)
        | ((v92 as u32) << 0);
    let v94: u8 = (!v64) & 0x1fu8;
    let v95: u8 = ((v63 >> 26) as u8) & 0x1u8;
    let v96: u8 = (!v65) & 0x1u8;
    let v97: u8 = ((v63 >> 24) as u8) & 0x1u8;
    let v98: u8 = (!v66) & 0xfu8;
    let v99: u8 = ((v63 >> 19) as u8) & 0x1u8;
    let v100: u8 = (!v67) & 0x7u8;
    let v101: u8 = ((v63 >> 13) as u8) & 0x7u8;
    let v102: u8 = (!v68) & 0x1fu8;
    let v103: u8 = ((v63 >> 7) as u8) & 0x1u8;
    let v104: u8 = (!v69) & 0xfu8;
    let v105: u8 = ((v63 >> 2) as u8) & 0x1u8;
    let v106: u8 = (!v70) & 0x3u8;
    let v107: u32 = ((v94 as u32) << 27)
        | ((v95 as u32) << 26)
        | ((v96 as u32) << 25)
        | ((v97 as u32) << 24)
        | ((v98 as u32) << 20)
        | ((v99 as u32) << 19)
        | ((v100 as u32) << 16)
        | ((v101 as u32) << 13)
        | ((v102 as u32) << 8)
        | ((v103 as u32) << 7)
        | ((v104 as u32) << 3)
        | ((v105 as u32) << 2)
        | ((v106 as u32) << 0);
    let v108: u8 = ((state_0 >> 30) as u8) & 0x3u8;
    let v109: u8 = ((state_0 >> 29) as u8) & 0x1u8;
    let v110: u8 = (!v109) & 0x1u8;
    let v111: u8 = ((state_0 >> 27) as u8) & 0x3u8;
    let v112: u8 = ((state_0 >> 24) as u8) & 0x7u8;
    let v113: u8 = (!v112) & 0x7u8;
    let v114: u8 = (state_0 >> 16) as u8;
    let v115: u8 = ((state_0 >> 15) as u8) & 0x1u8;
    let v116: u8 = (!v115) & 0x1u8;
    let v117: u8 = ((state_0 >> 13) as u8) & 0x3u8;
    let v118: u8 = ((state_0 >> 12) as u8) & 0x1u8;
    let v119: u8 = (!v118) & 0x1u8;
    let v120: u8 = ((state_0 >> 11) as u8) & 0x1u8;
    let v121: u8 = ((state_0 >> 9) as u8) & 0x3u8;
    let v122: u8 = (!v121) & 0x3u8;
    let v123: u8 = ((state_0 >> 7) as u8) & 0x3u8;
    let v124: u8 = ((state_0 >> 3) as u8) & 0xfu8;
    let v125: u8 = (!v124) & 0xfu8;
    let v126: u32 = ((v108 as u32) << 30)
        | ((v110 as u32) << 29)
        | ((v111 as u32) << 27)
        | ((v113 as u32) << 24)
        | ((v114 as u32) << 16)
        | ((v116 as u32) << 15)
        | ((v117 as u32) << 13)
        | ((v119 as u32) << 12)
        | ((v120 as u32) << 11)
        | ((v122 as u32) << 9)
        | ((v123 as u32) << 7)
        | ((v125 as u32) << 3)
        | ((v27 as u32) << 2)
        | ((v36 as u32) << 0);
    let v127: u32 = (((((((0x2abf91cbu32).wrapping_add(v4)).wrapping_add(v72))
        .wrapping_add(v80))
    .wrapping_add(v9))
    .wrapping_add(v93))
    .wrapping_add(v107))
    .wrapping_add(v126);
    let v128: u8 = ((v127 >> 30) as u8) & 0x3u8;
    let v129: u8 = ((v127 >> 28) as u8) & 0x1u8;
    let v130: u8 = ((v127 >> 20) as u8) & 0x7fu8;
    let v131: u8 = ((v127 >> 17) as u8) & 0x3u8;
    let v132: u8 = (v127 >> 8) as u8;
    let v133: u8 = ((v74 >> 2) as u8) & 0xfu8;
    let v134: u8 = (((v133 as u8) << 2) | ((v92 as u8) << 0)) & 0x3fu8;
    let v135: u8 = ((v63 >> 3) as u8) & 0x7u8;
    let v136: u8 = (((v135 as u8) << 3) | ((0x0u8 as u8) << 2) | ((v70 as u8) << 0)) & 0x3fu8;
    let v137: u8 = ((0x2u8).wrapping_mul(v136)) & 0x3fu8;
    let v138: u8 = ((v75 >> 3) as u8) & 0x7u8;
    let v139: u8 = (((v138 as u8) << 3) | ((0x0u8 as u8) << 0)) & 0x3fu8;
    let v140: u8 = ((0x3fu8).wrapping_mul(v139)) & 0x3fu8;
    let v141: u8 = (((v18 as u8) << 3) | ((v27 as u8) << 2) | ((v36 as u8) << 0)) & 0x3fu8;
    let v142: u8 = (!v135) & 0x7u8;
    let v143: u8 = (((v142 as u8) << 3) | ((v105 as u8) << 2) | ((v106 as u8) << 0)) & 0x3fu8;
    let v144: u8 = ((((((((0xbu8).wrapping_add(v21)).wrapping_add(v134)).wrapping_add(v137))
        .wrapping_add(v140))
    .wrapping_add(v141))
    .wrapping_add(v143))
    .wrapping_add(v23))
        & 0x3fu8;
    let v145: u32 = ((v128 as u32) << 30)
        | ((0x0u8 as u32) << 29)
        | ((v129 as u32) << 28)
        | ((0x0u8 as u32) << 27)
        | ((v130 as u32) << 20)
        | ((0x0u8 as u32) << 19)
        | ((v131 as u32) << 17)
        | ((0x0u8 as u32) << 16)
        | ((v132 as u32) << 8)
        | ((0x0u8 as u32) << 6)
        | ((v144 as u32) << 0);
    let v146: u32 = (0x2u32).wrapping_mul(v145);
    let v147: u8 = ((v127 >> 31) as u8) & 0x1u8;
    let v148: u8 = ((v127 >> 30) as u8) & 0x1u8;
    let v149: u8 = (!v148) & 0x1u8;
    let v150: u8 = ((v127 >> 29) as u8) & 0x1u8;
    let v151: u8 = (!v129) & 0x1u8;
    let v152: u8 = ((v127 >> 27) as u8) & 0x1u8;
    let v153: u8 = (!v130) & 0x7fu8;
    let v154: u8 = ((v127 >> 19) as u8) & 0x1u8;
    let v155: u8 = (!v131) & 0x3u8;
    let v156: u8 = ((v127 >> 16) as u8) & 0x1u8;
    let v157: u8 = !v132;
    let v158: u8 = ((v127 >> 6) as u8) & 0x3u8;
    let v159: u8 = (!v144) & 0x3fu8;
    let v160: u32 = ((v147 as u32) << 31)
        | ((v149 as u32) << 30)
        | ((v150 as u32) << 29)
        | ((v151 as u32) << 28)
        | ((v152 as u32) << 27)
        | ((v153 as u32) << 20)
        | ((v154 as u32) << 19)
        | ((v155 as u32) << 17)
        | ((v156 as u32) << 16)
        | ((v157 as u32) << 8)
        | ((v158 as u32) << 6)
        | ((v159 as u32) << 0);
    let v161: u32 = ((0xa80900c1u32).wrapping_add(v146)).wrapping_add(v160);
    let v162: u64 = ((0x0u32 as u64) << 32) | ((v161 as u64) << 0);
    let v163: u64 = (0xff00ff01u64).wrapping_mul(v162);
    let v164: u32 = ((v163 >> 40) as u32) & 0xffffffu32;
    let v165: u32 = ((0x0u8 as u32) << 24) | ((v164 as u32) << 0);
    let v166: u32 = (0xffffffffu32).wrapping_mul(v165);
    let v167: u32 = ((v164 as u32) << 8) | ((0x0u8 as u32) << 0);
    let v168: u32 = (0xffffffffu32).wrapping_mul(v167);
    let v169: u32 = ((((0xa80900c1u32).wrapping_add(v146)).wrapping_add(v166)).wrapping_add(v168))
        .wrapping_add(v160);
    let v170: u8 = ((v169 >> 7) as u8) & 0x3u8;
    let v171: u8 = ((v169 >> 1) as u8) & 0x1fu8;
    let v172: u32 = ((0x0u32 as u32) << 9)
        | ((v170 as u32) << 7)
        | ((0x0u8 as u32) << 6)
        | ((v171 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v173: u32 = (0x2u32).wrapping_mul(v172);
    let v174: u32 = (0xfffffffeu32).wrapping_mul(state_1);
    let v175: u32 = (0x4u32).wrapping_mul(v145);
    let v176: u32 = (0x2u32).wrapping_mul(v160);
    let v177: u32 = (0x4u32).wrapping_mul(v172);
    let v178: u8 = ((v169 >> 29) as u8) & 0x7u8;
    let v179: u8 = ((v169 >> 24) as u8) & 0x1fu8;
    let v180: u8 = (!v179) & 0x1fu8;
    let v181: u8 = ((v169 >> 22) as u8) & 0x3u8;
    let v182: u8 = ((v169 >> 17) as u8) & 0x1fu8;
    let v183: u8 = (!v182) & 0x1fu8;
    let v184: u8 = ((v169 >> 16) as u8) & 0x1u8;
    let v185: u32 = ((v169 >> 7) as u32) & 0x1ffu32;
    let v186: u32 = (!v185) & 0x1ffu32;
    let v187: u8 = ((v169 >> 6) as u8) & 0x1u8;
    let v188: u8 = (!v171) & 0x1fu8;
    let v189: u8 = (((0x1u8).wrapping_add(v8)).wrapping_add(v56)) & 0x1u8;
    let v190: u8 = (!v189) & 0x1u8;
    let v191: u8 = ((v163 >> 40) as u8) & 0x1u8;
    let v192: u8 = (((0x1u8).wrapping_add(v190)).wrapping_add(v191)) & 0x1u8;
    let v193: u32 = ((v178 as u32) << 29)
        | ((v180 as u32) << 24)
        | ((v181 as u32) << 22)
        | ((v183 as u32) << 17)
        | ((v184 as u32) << 16)
        | ((v186 as u32) << 7)
        | ((v187 as u32) << 6)
        | ((v188 as u32) << 1)
        | ((v192 as u32) << 0);
    let v194: u32 = (0x2u32).wrapping_mul(v193);
    let v195: u32 = (((((0xb3619c16u32).wrapping_add(v174)).wrapping_add(v175))
        .wrapping_add(v176))
    .wrapping_add(v177))
    .wrapping_add(v194);
    let v196: u8 = ((v195 >> 30) as u8) & 0x3u8;
    let v197: u8 = ((v195 >> 26) as u8) & 0x1u8;
    let v198: u8 = ((v195 >> 23) as u8) & 0x1u8;
    let v199: u8 = ((v195 >> 15) as u8) & 0xfu8;
    let v200: u8 = ((v195 >> 9) as u8) & 0x1u8;
    let v201: u8 = ((v195 >> 5) as u8) & 0x7u8;
    let v202: u8 = ((v195 >> 2) as u8) & 0x3u8;
    let v203: u32 = ((v196 as u32) << 30)
        | ((0x0u8 as u32) << 27)
        | ((v197 as u32) << 26)
        | ((0x0u8 as u32) << 24)
        | ((v198 as u32) << 23)
        | ((0x0u8 as u32) << 19)
        | ((v199 as u32) << 15)
        | ((0x0u8 as u32) << 10)
        | ((v200 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v201 as u32) << 5)
        | ((0x0u8 as u32) << 4)
        | ((v202 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v204: u32 = (0xffffffffu32).wrapping_mul(v203);
    let v205: u32 = ((((((0x3bf48f81u32).wrapping_add(v61)).wrapping_add(v146))
        .wrapping_add(v173))
    .wrapping_add(v204))
    .wrapping_add(v193))
    .wrapping_add(v160);
    let v206: u32 = 0xb712e31u32 ^ state_2 ^ state_3 ^ v205;
    let v207: u32 = (0x277d6942u32).wrapping_add(v206);
    let v208: u8 = ((v207 >> 30) as u8) & 0x3u8;
    let v209: u8 = ((v207 >> 24) as u8) & 0xfu8;
    let v210: u8 = ((v207 >> 17) as u8) & 0x1fu8;
    let v211: u8 = ((v207 >> 12) as u8) & 0x7u8;
    let v212: u8 = ((v207 >> 7) as u8) & 0xfu8;
    let v213: u8 = ((v207 >> 4) as u8) & 0x1u8;
    let v214: u8 = ((state_2 >> 0) as u8) & 0x3u8;
    let v215: u8 = ((state_3 >> 0) as u8) & 0x3u8;
    let v216: u8 = ((0x2u8).wrapping_mul(v70)) & 0x3u8;
    let v217: u8 = (((((((0x3u8).wrapping_add(v36)).wrapping_add(v92)).wrapping_add(v106))
        .wrapping_add(v38))
    .wrapping_add(v39))
    .wrapping_add(v216))
        & 0x3u8;
    let v218: u8 = (!v217) & 0x3u8;
    let v219: u8 = ((state_1 >> 0) as u8) & 0x3u8;
    let v220: u8 = ((0x3u8).wrapping_mul(v219)) & 0x3u8;
    let v221: u8 = ((0x2u8).wrapping_mul(v36)) & 0x3u8;
    let v222: u8 = ((0x2u8).wrapping_mul(v39)) & 0x3u8;
    let v223: u8 = ((0x2u8).wrapping_mul(v92)) & 0x3u8;
    let v224: u8 = ((0x2u8).wrapping_mul(v106)) & 0x3u8;
    let v225: u8 = ((v169 >> 1) as u8) & 0x1u8;
    let v226: u8 = (((v225 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x3u8;
    let v227: u8 = ((0x2u8).wrapping_mul(v226)) & 0x3u8;
    let v228: u8 = (!v225) & 0x1u8;
    let v229: u8 = (((v228 as u8) << 1) | ((v192 as u8) << 0)) & 0x3u8;
    let v230: u8 = (((((((((0x3u8).wrapping_add(v218)).wrapping_add(v220)).wrapping_add(v221))
        .wrapping_add(v222))
    .wrapping_add(v223))
    .wrapping_add(v224))
    .wrapping_add(v227))
    .wrapping_add(v229))
        & 0x3u8;
    let v231: u8 = (0x1u8 ^ v214 ^ v215 ^ v230) & 0x3u8;
    let v232: u8 = ((0x2u8).wrapping_add(v231)) & 0x3u8;
    let v233: u32 = ((v208 as u32) << 30)
        | ((0x0u8 as u32) << 28)
        | ((v209 as u32) << 24)
        | ((0x0u8 as u32) << 22)
        | ((v210 as u32) << 17)
        | ((0x0u8 as u32) << 15)
        | ((v211 as u32) << 12)
        | ((0x0u8 as u32) << 11)
        | ((v212 as u32) << 7)
        | ((0x0u8 as u32) << 5)
        | ((v213 as u32) << 4)
        | ((0x0u8 as u32) << 2)
        | ((v232 as u32) << 0);
    let v234: u32 = (0x2u32).wrapping_mul(v233);
    let v235: u8 = (!v208) & 0x3u8;
    let v236: u8 = ((v207 >> 28) as u8) & 0x3u8;
    let v237: u8 = (!v209) & 0xfu8;
    let v238: u8 = ((v207 >> 22) as u8) & 0x3u8;
    let v239: u8 = (!v210) & 0x1fu8;
    let v240: u8 = ((v207 >> 15) as u8) & 0x3u8;
    let v241: u8 = (!v211) & 0x7u8;
    let v242: u8 = ((v207 >> 11) as u8) & 0x1u8;
    let v243: u8 = (!v212) & 0xfu8;
    let v244: u8 = ((v207 >> 5) as u8) & 0x3u8;
    let v245: u8 = (!v213) & 0x1u8;
    let v246: u8 = ((v207 >> 2) as u8) & 0x3u8;
    let v247: u8 = (!v232) & 0x3u8;
    let v248: u32 = ((v235 as u32) << 30)
        | ((v236 as u32) << 28)
        | ((v237 as u32) << 24)
        | ((v238 as u32) << 22)
        | ((v239 as u32) << 17)
        | ((v240 as u32) << 15)
        | ((v241 as u32) << 12)
        | ((v242 as u32) << 11)
        | ((v243 as u32) << 7)
        | ((v244 as u32) << 5)
        | ((v245 as u32) << 4)
        | ((v246 as u32) << 2)
        | ((v247 as u32) << 0);
    let v249: u32 = ((0x30c1886du32).wrapping_add(v234)).wrapping_add(v248);
    let v250: u32 = 0x49cdbce6u32 ^ state_3 ^ v249;
    let v251: u32 = (0x2u32).wrapping_mul(v250);
    let v252: u8 = ((v251 >> 30) as u8) & 0x1u8;
    let v253: u8 = ((v251 >> 25) as u8) & 0x1u8;
    let v254: u8 = ((v251 >> 18) as u8) & 0x3fu8;
    let v255: u8 = ((v251 >> 14) as u8) & 0x7u8;
    let v256: u8 = ((v251 >> 12) as u8) & 0x1u8;
    let v257: u8 = ((v251 >> 7) as u8) & 0x7u8;
    let v258: u8 = ((v251 >> 4) as u8) & 0x1u8;
    let v259: u8 = ((v251 >> 2) as u8) & 0x1u8;
    let v260: u32 = ((0x0u8 as u32) << 31)
        | ((v252 as u32) << 30)
        | ((0x0u8 as u32) << 26)
        | ((v253 as u32) << 25)
        | ((0x0u8 as u32) << 24)
        | ((v254 as u32) << 18)
        | ((0x0u8 as u32) << 17)
        | ((v255 as u32) << 14)
        | ((0x0u8 as u32) << 13)
        | ((v256 as u32) << 12)
        | ((0x0u8 as u32) << 10)
        | ((v257 as u32) << 7)
        | ((0x0u8 as u32) << 5)
        | ((v258 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v259 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v261: u32 = (0xffffffffu32).wrapping_mul(v260);
    let v262: u32 = ((0x217ee9cau32).wrapping_add(v261)).wrapping_add(v250);
    let v263: u32 = (0xfffffffeu32).wrapping_mul(v233);
    let v264: u32 = (0xffffffffu32).wrapping_mul(v248);
    let v265: u32 = (0x2u32).wrapping_mul(state_1);
    let v266: u32 = (0xfffffffcu32).wrapping_mul(v233);
    let v267: u32 = (0xfffffffeu32).wrapping_mul(v248);
    let v268: u32 = (((0xfcaf5516u32).wrapping_add(v265)).wrapping_add(v266)).wrapping_add(v267);
    let v269: u8 = ((v268 >> 31) as u8) & 0x1u8;
    let v270: u8 = ((v268 >> 28) as u8) & 0x1u8;
    let v271: u8 = ((v268 >> 26) as u8) & 0x1u8;
    let v272: u8 = ((v268 >> 23) as u8) & 0x1u8;
    let v273: u8 = ((v268 >> 21) as u8) & 0x1u8;
    let v274: u8 = ((v268 >> 18) as u8) & 0x1u8;
    let v275: u8 = ((v268 >> 16) as u8) & 0x1u8;
    let v276: u8 = ((v268 >> 12) as u8) & 0x1u8;
    let v277: u8 = ((v268 >> 9) as u8) & 0x3u8;
    let v278: u8 = ((v268 >> 2) as u8) & 0x3fu8;
    let v279: u32 = ((v269 as u32) << 31)
        | ((0x0u8 as u32) << 29)
        | ((v270 as u32) << 28)
        | ((0x0u8 as u32) << 27)
        | ((v271 as u32) << 26)
        | ((0x0u8 as u32) << 24)
        | ((v272 as u32) << 23)
        | ((0x0u8 as u32) << 22)
        | ((v273 as u32) << 21)
        | ((0x0u8 as u32) << 19)
        | ((v274 as u32) << 18)
        | ((0x0u8 as u32) << 17)
        | ((v275 as u32) << 16)
        | ((0x0u8 as u32) << 13)
        | ((v276 as u32) << 12)
        | ((0x0u8 as u32) << 11)
        | ((v277 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v278 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v280: u32 = (0xffffffffu32).wrapping_mul(v279);
    let v281: u32 = ((((0xc8aa3609u32).wrapping_add(state_1)).wrapping_add(v263))
        .wrapping_add(v264))
    .wrapping_add(v280);
    let v282: u8 = ((v281 >> 31) as u8) & 0x1u8;
    let v283: u8 = (!v282) & 0x1u8;
    let v284: u8 = ((v281 >> 30) as u8) & 0x1u8;
    let v285: u8 = ((v281 >> 28) as u8) & 0x3u8;
    let v286: u8 = (!v285) & 0x3u8;
    let v287: u8 = ((v281 >> 27) as u8) & 0x1u8;
    let v288: u8 = ((v281 >> 26) as u8) & 0x1u8;
    let v289: u8 = (!v288) & 0x1u8;
    let v290: u8 = ((v281 >> 25) as u8) & 0x1u8;
    let v291: u8 = ((v281 >> 23) as u8) & 0x3u8;
    let v292: u8 = (!v291) & 0x3u8;
    let v293: u8 = ((v281 >> 22) as u8) & 0x1u8;
    let v294: u8 = ((v281 >> 21) as u8) & 0x1u8;
    let v295: u8 = (!v294) & 0x1u8;
    let v296: u8 = ((v281 >> 20) as u8) & 0x1u8;
    let v297: u8 = ((v281 >> 18) as u8) & 0x3u8;
    let v298: u8 = (!v297) & 0x3u8;
    let v299: u8 = ((v281 >> 17) as u8) & 0x1u8;
    let v300: u8 = ((v281 >> 16) as u8) & 0x1u8;
    let v301: u8 = (!v300) & 0x1u8;
    let v302: u8 = ((v281 >> 15) as u8) & 0x1u8;
    let v303: u8 = ((v281 >> 12) as u8) & 0x7u8;
    let v304: u8 = (!v303) & 0x7u8;
    let v305: u8 = ((v281 >> 11) as u8) & 0x1u8;
    let v306: u8 = ((v281 >> 10) as u8) & 0x1u8;
    let v307: u8 = (!v306) & 0x1u8;
    let v308: u8 = ((v281 >> 8) as u8) & 0x3u8;
    let v309: u8 = ((v281 >> 7) as u8) & 0x1u8;
    let v310: u8 = (!v309) & 0x1u8;
    let v311: u8 = ((v281 >> 1) as u8) & 0x3fu8;
    let v312: u8 = ((state_1 >> 0) as u8) & 0x1u8;
    let v313: u8 = ((state_2 >> 0) as u8) & 0x1u8;
    let v314: u8 = ((state_3 >> 0) as u8) & 0x1u8;
    let v315: u8 = ((v312).wrapping_add(v191)) & 0x1u8;
    let v316: u8 = (0x1u8 ^ v313 ^ v314 ^ v315) & 0x1u8;
    let v317: u8 = (!v316) & 0x1u8;
    let v318: u8 = (((0x1u8).wrapping_add(v312)).wrapping_add(v317)) & 0x1u8;
    let v319: u8 = (!v318) & 0x1u8;
    let v320: u32 = ((v283 as u32) << 31)
        | ((v284 as u32) << 30)
        | ((v286 as u32) << 28)
        | ((v287 as u32) << 27)
        | ((v289 as u32) << 26)
        | ((v290 as u32) << 25)
        | ((v292 as u32) << 23)
        | ((v293 as u32) << 22)
        | ((v295 as u32) << 21)
        | ((v296 as u32) << 20)
        | ((v298 as u32) << 18)
        | ((v299 as u32) << 17)
        | ((v301 as u32) << 16)
        | ((v302 as u32) << 15)
        | ((v304 as u32) << 12)
        | ((v305 as u32) << 11)
        | ((v307 as u32) << 10)
        | ((v308 as u32) << 8)
        | ((v310 as u32) << 7)
        | ((v311 as u32) << 1)
        | ((v319 as u32) << 0);
    let v321: u32 = (((0x30c1886eu32).wrapping_add(v234)).wrapping_add(v248)).wrapping_add(v320);
    let v322: u8 = ((v321 >> 26) as u8) & 0xfu8;
    let v323: u32 = ((v321 >> 15) as u32) & 0x3ffu32;
    let v324: u8 = (v321 >> 6) as u8;
    let v325: u8 = ((v321 >> 4) as u8) & 0x1u8;
    let v326: u8 = ((v321 >> 2) as u8) & 0x1u8;
    let v327: u32 = ((0x0u8 as u32) << 30)
        | ((v322 as u32) << 26)
        | ((0x0u8 as u32) << 25)
        | ((v323 as u32) << 15)
        | ((0x0u8 as u32) << 14)
        | ((v324 as u32) << 6)
        | ((0x0u8 as u32) << 5)
        | ((v325 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v326 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v328: u32 = (0x2u32).wrapping_mul(v327);
    let v329: u8 = ((state_2 >> 30) as u8) & 0x3u8;
    let v330: u8 = ((state_2 >> 29) as u8) & 0x1u8;
    let v331: u8 = (!v330) & 0x1u8;
    let v332: u8 = ((state_2 >> 24) as u8) & 0x1fu8;
    let v333: u8 = (state_2 >> 16) as u8;
    let v334: u8 = !v333;
    let v335: u8 = ((state_2 >> 15) as u8) & 0x1u8;
    let v336: u8 = ((state_2 >> 14) as u8) & 0x1u8;
    let v337: u8 = (!v336) & 0x1u8;
    let v338: u8 = ((state_2 >> 13) as u8) & 0x1u8;
    let v339: u8 = ((state_2 >> 12) as u8) & 0x1u8;
    let v340: u8 = (!v339) & 0x1u8;
    let v341: u8 = ((state_2 >> 10) as u8) & 0x3u8;
    let v342: u8 = ((state_2 >> 7) as u8) & 0x7u8;
    let v343: u8 = (!v342) & 0x7u8;
    let v344: u8 = ((state_2 >> 6) as u8) & 0x1u8;
    let v345: u8 = ((state_2 >> 5) as u8) & 0x1u8;
    let v346: u8 = (!v345) & 0x1u8;
    let v347: u8 = ((state_2 >> 1) as u8) & 0xfu8;
    let v348: u8 = (!v313) & 0x1u8;
    let v349: u32 = ((v329 as u32) << 30)
        | ((v331 as u32) << 29)
        | ((v332 as u32) << 24)
        | ((v334 as u32) << 16)
        | ((v335 as u32) << 15)
        | ((v337 as u32) << 14)
        | ((v338 as u32) << 13)
        | ((v340 as u32) << 12)
        | ((v341 as u32) << 10)
        | ((v343 as u32) << 7)
        | ((v344 as u32) << 6)
        | ((v346 as u32) << 5)
        | ((v347 as u32) << 1)
        | ((v348 as u32) << 0);
    let v350: u32 = (0x2u32).wrapping_mul(v349);
    let v351: u32 = (0x4u32).wrapping_mul(v233);
    let v352: u32 = (0x2u32).wrapping_mul(v248);
    let v353: u32 = (((0x618310dau32).wrapping_add(v350)).wrapping_add(v351)).wrapping_add(v352);
    let v354: u32 = ((v353 >> 21) as u32) & 0x7ffu32;
    let v355: u8 = ((v353 >> 18) as u8) & 0x1u8;
    let v356: u8 = ((v353 >> 13) as u8) & 0x1u8;
    let v357: u8 = ((v353 >> 1) as u8) & 0x7u8;
    let v358: u32 = ((v354 as u32) << 21)
        | ((0x0u8 as u32) << 19)
        | ((v355 as u32) << 18)
        | ((0x0u8 as u32) << 14)
        | ((v356 as u32) << 13)
        | ((0x0u32 as u32) << 4)
        | ((v357 as u32) << 1)
        | ((0x0u8 as u32) << 0);
    let v359: u32 = (0xffffffffu32).wrapping_mul(v358);
    let v360: u32 = ((((0xb0b39874u32).wrapping_add(v234)).wrapping_add(v359)).wrapping_add(v248))
        .wrapping_add(v349);
    let v361: u8 = ((v360 >> 31) as u8) & 0x1u8;
    let v362: u8 = (!v361) & 0x1u8;
    let v363: u32 = ((v360 >> 20) as u32) & 0x7ffu32;
    let v364: u8 = ((v360 >> 18) as u8) & 0x3u8;
    let v365: u8 = (!v364) & 0x3u8;
    let v366: u8 = ((v360 >> 17) as u8) & 0x1u8;
    let v367: u8 = ((v360 >> 13) as u8) & 0xfu8;
    let v368: u8 = (!v367) & 0xfu8;
    let v369: u8 = ((v360 >> 12) as u8) & 0x1u8;
    let v370: u32 = ((v360 >> 3) as u32) & 0x1ffu32;
    let v371: u32 = (!v370) & 0x1ffu32;
    let v372: u8 = ((state_2 >> 1) as u8) & 0x3u8;
    let v373: u8 = (((v372 as u8) << 1) | ((v348 as u8) << 0)) & 0x7u8;
    let v374: u8 = (((0x0u8 as u8) << 2) | ((v232 as u8) << 0)) & 0x7u8;
    let v375: u8 = ((0x2u8).wrapping_mul(v374)) & 0x7u8;
    let v376: u8 = ((v207 >> 2) as u8) & 0x1u8;
    let v377: u8 = (((v376 as u8) << 2) | ((v247 as u8) << 0)) & 0x7u8;
    let v378: u8 = ((v353 >> 1) as u8) & 0x3u8;
    let v379: u8 = (((v378 as u8) << 1) | ((0x0u8 as u8) << 0)) & 0x7u8;
    let v380: u8 = ((0x7u8).wrapping_mul(v379)) & 0x7u8;
    let v381: u8 = (((((0x4u8).wrapping_add(v373)).wrapping_add(v375)).wrapping_add(v377))
        .wrapping_add(v380))
        & 0x7u8;
    let v382: u32 = ((v362 as u32) << 31)
        | ((v363 as u32) << 20)
        | ((v365 as u32) << 18)
        | ((v366 as u32) << 17)
        | ((v368 as u32) << 13)
        | ((v369 as u32) << 12)
        | ((v371 as u32) << 3)
        | ((v381 as u32) << 0);
    let v383: u32 = (0x2u32).wrapping_mul(v382);
    let v384: u32 = (0x4u32).wrapping_mul(v327);
    let v385: u8 = ((v321 >> 30) as u8) & 0x3u8;
    let v386: u8 = (!v322) & 0xfu8;
    let v387: u8 = ((v321 >> 25) as u8) & 0x1u8;
    let v388: u32 = (!v323) & 0x3ffu32;
    let v389: u8 = ((v321 >> 14) as u8) & 0x1u8;
    let v390: u8 = !v324;
    let v391: u8 = ((v321 >> 5) as u8) & 0x1u8;
    let v392: u8 = (!v325) & 0x1u8;
    let v393: u8 = ((v321 >> 3) as u8) & 0x1u8;
    let v394: u8 = (!v326) & 0x1u8;
    let v395: u8 = ((0x2u8).wrapping_mul(v231)) & 0x3u8;
    let v396: u8 = ((v281 >> 1) as u8) & 0x1u8;
    let v397: u8 = (((v396 as u8) << 1) | ((v319 as u8) << 0)) & 0x3u8;
    let v398: u8 = ((((0x2u8).wrapping_add(v247)).wrapping_add(v395)).wrapping_add(v397)) & 0x3u8;
    let v399: u32 = ((v385 as u32) << 30)
        | ((v386 as u32) << 26)
        | ((v387 as u32) << 25)
        | ((v388 as u32) << 15)
        | ((v389 as u32) << 14)
        | ((v390 as u32) << 6)
        | ((v391 as u32) << 5)
        | ((v392 as u32) << 4)
        | ((v393 as u32) << 3)
        | ((v394 as u32) << 2)
        | ((v398 as u32) << 0);
    let v400: u32 = (0x2u32).wrapping_mul(v399);
    let v401: u32 = (((0x400805au32).wrapping_add(v383)).wrapping_add(v384)).wrapping_add(v400);
    let v402: u8 = ((v401 >> 30) as u8) & 0x1u8;
    let v403: u8 = ((v401 >> 19) as u8) & 0x1u8;
    let v404: u8 = ((v401 >> 15) as u8) & 0x7u8;
    let v405: u8 = ((v401 >> 9) as u8) & 0x1u8;
    let v406: u8 = ((v401 >> 7) as u8) & 0x1u8;
    let v407: u8 = ((v401 >> 2) as u8) & 0x3u8;
    let v408: u32 = ((0x0u8 as u32) << 31)
        | ((v402 as u32) << 30)
        | ((0x0u32 as u32) << 20)
        | ((v403 as u32) << 19)
        | ((0x0u8 as u32) << 18)
        | ((v404 as u32) << 15)
        | ((0x0u8 as u32) << 10)
        | ((v405 as u32) << 9)
        | ((0x0u8 as u32) << 8)
        | ((v406 as u32) << 7)
        | ((0x0u8 as u32) << 4)
        | ((v407 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v409: u32 = (0xffffffffu32).wrapping_mul(v408);
    let v410: u32 = ((((0xe2060173u32).wrapping_add(v328)).wrapping_add(v409)).wrapping_add(v382))
        .wrapping_add(v399);
    let v411: u32 = 0xa523dc12u32 ^ v262 ^ v410;
    let v412: u32 = 0x16863ecdu32 ^ v262 ^ v281 ^ v410;
    let v413: u32 = v262 ^ v281 ^ v410;
    let v414: u32 = (0x2u32).wrapping_mul(v413);
    let v415: u8 = ((v414 >> 31) as u8) & 0x1u8;
    let v416: u8 = (!v415) & 0x1u8;
    let v417: u8 = ((v414 >> 29) as u8) & 0x1u8;
    let v418: u8 = ((v414 >> 28) as u8) & 0x1u8;
    let v419: u8 = (!v418) & 0x1u8;
    let v420: u8 = ((v414 >> 26) as u8) & 0x3u8;
    let v421: u8 = ((v414 >> 24) as u8) & 0x1u8;
    let v422: u8 = ((v414 >> 21) as u8) & 0x7u8;
    let v423: u8 = (!v422) & 0x7u8;
    let v424: u8 = ((v414 >> 18) as u8) & 0x3u8;
    let v425: u8 = ((v414 >> 15) as u8) & 0x7u8;
    let v426: u8 = (!v425) & 0x7u8;
    let v427: u8 = ((v414 >> 10) as u8) & 0x1fu8;
    let v428: u8 = ((v414 >> 9) as u8) & 0x1u8;
    let v429: u8 = (!v428) & 0x1u8;
    let v430: u8 = ((v414 >> 7) as u8) & 0x3u8;
    let v431: u8 = ((v414 >> 5) as u8) & 0x1u8;
    let v432: u8 = (!v431) & 0x1u8;
    let v433: u8 = ((v414 >> 4) as u8) & 0x1u8;
    let v434: u8 = ((v414 >> 2) as u8) & 0x1u8;
    let v435: u8 = (!v434) & 0x1u8;
    let v436: u32 = ((v416 as u32) << 31)
        | ((0x0u8 as u32) << 30)
        | ((v417 as u32) << 29)
        | ((v419 as u32) << 28)
        | ((v420 as u32) << 26)
        | ((0x0u8 as u32) << 25)
        | ((v421 as u32) << 24)
        | ((v423 as u32) << 21)
        | ((0x0u8 as u32) << 20)
        | ((v424 as u32) << 18)
        | ((v426 as u32) << 15)
        | ((v427 as u32) << 10)
        | ((v429 as u32) << 9)
        | ((v430 as u32) << 7)
        | ((0x0u8 as u32) << 6)
        | ((v432 as u32) << 5)
        | ((v433 as u32) << 4)
        | ((0x0u8 as u32) << 3)
        | ((v435 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v437: u32 = ((0x71eecd2eu32).wrapping_add(v412)).wrapping_add(v436);
    let v438: u32 = 0xdd2e09cfu32 ^ v262 ^ v360 ^ v410;
    let v439: u8 = ((v262 >> 30) as u8) & 0x3u8;
    let v440: u8 = ((v262 >> 29) as u8) & 0x1u8;
    let v441: u8 = (!v440) & 0x1u8;
    let v442: u8 = ((v262 >> 25) as u8) & 0xfu8;
    let v443: u8 = ((v262 >> 24) as u8) & 0x1u8;
    let v444: u8 = (!v443) & 0x1u8;
    let v445: u8 = ((v262 >> 23) as u8) & 0x1u8;
    let v446: u8 = ((v262 >> 17) as u8) & 0x3fu8;
    let v447: u8 = (!v446) & 0x3fu8;
    let v448: u8 = ((v262 >> 16) as u8) & 0x1u8;
    let v449: u8 = ((v262 >> 13) as u8) & 0x7u8;
    let v450: u8 = (!v449) & 0x7u8;
    let v451: u8 = ((v262 >> 12) as u8) & 0x1u8;
    let v452: u8 = ((v262 >> 11) as u8) & 0x1u8;
    let v453: u8 = (!v452) & 0x1u8;
    let v454: u8 = ((v262 >> 9) as u8) & 0x3u8;
    let v455: u8 = ((v262 >> 6) as u8) & 0x7u8;
    let v456: u8 = (!v455) & 0x7u8;
    let v457: u8 = ((v262 >> 4) as u8) & 0x3u8;
    let v458: u8 = ((v262 >> 3) as u8) & 0x1u8;
    let v459: u8 = (!v458) & 0x1u8;
    let v460: u8 = ((v262 >> 2) as u8) & 0x1u8;
    let v461: u8 = ((v262 >> 1) as u8) & 0x1u8;
    let v462: u8 = (!v461) & 0x1u8;
    let v463: u8 = ((0x1u8).wrapping_add(v317)) & 0x1u8;
    let v464: u8 = (v314 ^ v463) & 0x1u8;
    let v465: u32 = ((v439 as u32) << 30)
        | ((v441 as u32) << 29)
        | ((v442 as u32) << 25)
        | ((v444 as u32) << 24)
        | ((v445 as u32) << 23)
        | ((v447 as u32) << 17)
        | ((v448 as u32) << 16)
        | ((v450 as u32) << 13)
        | ((v451 as u32) << 12)
        | ((v453 as u32) << 11)
        | ((v454 as u32) << 9)
        | ((v456 as u32) << 6)
        | ((v457 as u32) << 4)
        | ((v459 as u32) << 3)
        | ((v460 as u32) << 2)
        | ((v462 as u32) << 1)
        | ((v464 as u32) << 0);
    let v466: u32 = (0x2u32).wrapping_mul(v465);
    let v467: u32 = 0x82234a69u32 ^ v262 ^ v410;
    let v468: u32 = (0x2u32).wrapping_mul(v467);
    let v469: u32 = (v466).wrapping_add(v468);
    let v470: u8 = ((v469 >> 31) as u8) & 0x1u8;
    let v471: u8 = ((v469 >> 28) as u8) & 0x1u8;
    let v472: u8 = ((v469 >> 23) as u8) & 0x7u8;
    let v473: u8 = ((v469 >> 19) as u8) & 0x3u8;
    let v474: u8 = ((v469 >> 16) as u8) & 0x3u8;
    let v475: u8 = ((v469 >> 11) as u8) & 0xfu8;
    let v476: u8 = ((v469 >> 6) as u8) & 0x7u8;
    let v477: u8 = ((v469 >> 2) as u8) & 0x3u8;
    let v478: u32 = ((v470 as u32) << 31)
        | ((0x0u8 as u32) << 29)
        | ((v471 as u32) << 28)
        | ((0x0u8 as u32) << 26)
        | ((v472 as u32) << 23)
        | ((0x0u8 as u32) << 21)
        | ((v473 as u32) << 19)
        | ((0x0u8 as u32) << 18)
        | ((v474 as u32) << 16)
        | ((0x0u8 as u32) << 15)
        | ((v475 as u32) << 11)
        | ((0x0u8 as u32) << 9)
        | ((v476 as u32) << 6)
        | ((0x0u8 as u32) << 4)
        | ((v477 as u32) << 2)
        | ((0x0u8 as u32) << 0);
    let v479: u32 = (0xffffffffu32).wrapping_mul(v478);
    let v480: u32 = (((0x49cdbce6u32).wrapping_add(v479)).wrapping_add(v467)).wrapping_add(v465);
    *state = [v411, v437, v438, v480];
    v60
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_encoding_matches_original_full_span_replay_at_fresh_addresses() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_request_body_mask_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 32);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> [u8; 48] {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            };
            let mut body = bytes("input");
            encode_sap_first_request_body(&mut body);
            assert_eq!(body, bytes("output"));
        }
    }

    #[test]
    fn feedback_step_matches_original_byte_and_four_state_words() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_body_feedback_step_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 512);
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
            let mut state = words("state");
            assert_eq!(
                feedback_step(&mut state, case["input"].as_u64().unwrap() as u8),
                case["output"].as_u64().unwrap() as u8
            );
            assert_eq!(state, words("next_state"));
        }
    }

    #[test]
    fn full_feedback_loop_matches_original_unmodified_control_flow() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_body_feedback_loop_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 32);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> [u8; 48] {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            };
            let mut body = bytes("input");
            let state = mix_body(&mut body);
            assert_eq!(body, bytes("output"));
            let expected: Vec<u32> = case["next_state"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(state.as_slice(), expected);
        }
    }

    #[test]
    fn preparation_matches_original_normalization_and_feedback_chain() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_body_preparation_chain_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 4);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> [u8; 48] {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            };
            let input = bytes("input");
            let (body, state) = prepare_sap_first_request_body_with_state(&input);
            assert_eq!(body, bytes("output"));
            assert_eq!(prepare_sap_first_request_body(&input), body);
            let expected: Vec<u32> = case["next_state"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(state.expose().as_slice(), expected);
            assert_eq!(
                format!("{:?}", state),
                "SapRequestBodyFeedbackState([redacted])"
            );
        }
    }
}
