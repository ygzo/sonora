#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

pub(crate) unsafe fn temari_payload_block_401c80(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u32 = v6 as u32;
    let mut v24: u64 = v6 & 4294967295 as u64 as u64;
    let mut v25: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v27: u32 = v26 as u32;
    let mut v28: u8 = ((v27 < 381921791 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v29: u8 = ((v23 < 549811389 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v30: u64 = (if v29 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v31: u64 = v30 | v24;
    let mut v32: u64 = v24
        .wrapping_add(18446744073159740227 as u64 as u64);
    let mut v33: u64 = v32.wrapping_add(v30);
    let mut v34: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v33 << 3 as u64;
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v40: u64 = v38
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v41: u64 = v40
        & 4536087155066493010 as u64 as u64;
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42
        .wrapping_add(2268043577533246505 as u64 as u64);
    let mut v44: u64 = v2 ^ v43;
    let mut v45: u64 = v44
        ^ 1247238597245673010 as u64 as u64;
    let mut v46: u64 = v31
        .wrapping_add(18446744073159740227 as u64 as u64);
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = v47
        ^ 16068279557624954230 as u64 as u64;
    let mut v49: u64 = v47 << 1 as u64;
    let mut v50: u64 = v49
        & 13689815041540356844 as u64 as u64;
    let mut v51: u64 = v50.wrapping_add(v48);
    let mut v52: u64 = v51
        .wrapping_add(2378464516084597386 as u64 as u64);
    let mut v53: u64 = v52 >> 32 as u64;
    let mut v54: u64 = v53
        ^ 84488827194462258 as u64 as u64;
    let mut v55: u64 = v53 << 1 as u64;
    let mut v56: u64 = v55 & 8441782170 as u64 as u64;
    let mut v57: u64 = v54.wrapping_add(v51);
    let mut v58: u64 = v57.wrapping_sub(v56);
    let mut v59: u64 = v58
        .wrapping_add(2293975688890135128 as u64 as u64);
    let mut v60: u64 = v59 >> 16 as u64;
    let mut v61: u64 = v59 >> 15 as u64;
    let mut v62: u64 = v60
        ^ 10684235000543709474 as u64 as u64;
    let mut v63: u64 = v61
        & 547280832163258 as u64 as u64;
    let mut v64: u64 = v62.wrapping_add(v58);
    let mut v65: u64 = v64.wrapping_sub(v63);
    let mut v66: u64 = v65
        .wrapping_add(10056484762055977270 as u64 as u64);
    let mut v67: u64 = v66 >> 8 as u64;
    let mut v68: u64 = v66 >> 7 as u64;
    let mut v69: u64 = v67
        ^ 12034752941745439137 as u64 as u64;
    let mut v70: u64 = v69.wrapping_add(v65);
    let mut v71: u64 = v68
        & 141845713252908220 as u64 as u64;
    let mut v72: u64 = v38
        ^ 12080808863958804391 as u64 as u64;
    let mut v73: u64 = v70.wrapping_sub(v71);
    let mut v74: u64 = v73
        .wrapping_add(18437900940465419362 as u64 as u64);
    let mut v75: u32 = v74 as u32;
    let mut v76: u32 = ((v75 as u64) << 1 as u64)
        as u32;
    let mut v77: u32 = (v76 as u64)
        .wrapping_add(230483558 as u64 as u64) as u32;
    let mut v78: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v79: u64 = temari_payload_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79.wrapping_add(v36);
    temari_payload_write_sized::<8>(ctx, v80, v72);
    let mut v82: u32 = (v77 as u64
        & 254716072 as u64 as u64) as u32;
    let mut v83: u32 = v73 as u32;
    let mut v84: u32 = (v83 as u64)
        .wrapping_add(1730586517 as u64 as u64) as u32;
    let mut v85: u32 = (v75 as u64)
        .wrapping_add(3598043015 as u64 as u64) as u32;
    let mut v86: u32 = (v85 as u64).wrapping_sub(v82 as u64) as u32;
    let mut v87: u64 = v74 << 1 as u64;
    let mut v88: u64 = v87
        .wrapping_add(1822050949594083894 as u64 as u64);
    let mut v89: u64 = v88
        & 1529570405621758096 as u64 as u64;
    let mut v90: u64 = v74.wrapping_sub(v89);
    let mut v91: u32 = (v84 as u64
        ^ 3741277630 as u64 as u64) as u32;
    let mut v92: u64 = v90
        .wrapping_add(9746261209855849827 as u64 as u64);
    let mut v93: u64 = v43 ^ v92;
    let mut v94: u64 = v93
        ^ 1577567785821524065 as u64 as u64;
    let mut v95: u64 = v46.wrapping_add(v94);
    let mut v96: u64 = v95
        ^ 6258580046120214269 as u64 as u64;
    let mut v97: u32 = ((v84 as u64) << 1 as u64)
        as u32;
    let mut v98: u32 = (v97 as u64
        & 3187587964 as u64 as u64) as u32;
    let mut v99: u32 = (v98 as u64).wrapping_add(v91 as u64) as u32;
    let mut v100: u64 = v95 << 1 as u64;
    let mut v101: u64 = v100
        & 12517160092240428538 as u64 as u64;
    let mut v102: u64 = v101.wrapping_add(v96);
    let mut v103: u64 = v102
        .wrapping_add(12188164027589337347 as u64 as u64);
    let mut v104: u64 = v103 >> 32 as u64;
    let mut v105: u32 = v17 as u32;
    let mut v106: u64 = v104 << 1 as u64;
    let mut v107: u64 = v106 & 8421964758 as u64 as u64;
    let mut v108: u64 = v104
        ^ 1183433278779130388 as u64 as u64;
    let mut v109: u64 = v108.wrapping_add(v102);
    let mut v110: u32 = ((v99 as u64) << 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64)
        .wrapping_add(566151788 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64
        & 1056808384 as u64 as u64) as u32;
    let mut v113: u64 = v109.wrapping_sub(v107);
    let mut v114: u64 = v113
        .wrapping_add(11004730748810206959 as u64 as u64);
    let mut v115: u64 = v114 >> 16 as u64;
    let mut v116: u64 = v114 >> 15 as u64;
    let mut v117: u64 = v115
        ^ 9412981790573339656 as u64 as u64;
    let mut v118: u64 = v117.wrapping_add(v113);
    let mut v119: u64 = v116
        & 208761168836590 as u64 as u64;
    let mut v120: u32 = (v99 as u64)
        .wrapping_add(2958963734 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64).wrapping_sub(v112 as u64)
        as u32;
    let mut v122: u64 = v118.wrapping_sub(v119);
    let mut v123: u64 = v122
        .wrapping_add(1591748958236867303 as u64 as u64);
    let mut v124: u64 = v123 >> 8 as u64;
    let mut v125: u64 = v123 >> 7 as u64;
    let mut v126: u64 = v124
        ^ 1239897275863351296 as u64 as u64;
    let mut v127: u64 = v126.wrapping_add(v122);
    let mut v128: u64 = v125
        & 114278833638703102 as u64 as u64;
    let mut v129: u32 = v19 as u32;
    let mut v130: u64 = v127.wrapping_sub(v128);
    let mut v131: u64 = v130
        .wrapping_add(8442913180916743764 as u64 as u64);
    let mut v132: u64 = v131 << 1 as u64;
    let mut v133: u64 = v132
        .wrapping_add(3875240230 as u64 as u64);
    let mut v134: u64 = v133 & 2313426178 as u64 as u64;
    let mut v135: u64 = v131.wrapping_sub(v134);
    let mut v136: u32 = v135 as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_add(3094333204 as u64 as u64) as u32;
    let mut v138: u32 = (v86 as u64 ^ v105 as u64) as u32;
    let mut v139: u32 = (v138 as u64
        ^ 1142285819 as u64 as u64) as u32;
    let mut v140: u32 = (v137 as u64
        ^ 1156713089 as u64 as u64) as u32;
    let mut v141: u32 = (v140 as u64 & v139 as u64) as u32;
    let mut v142: u32 = (v140 as u64).wrapping_add(v139 as u64)
        as u32;
    let mut v143: u32 = v130 as u32;
    let mut v144: u32 = (v143 as u64)
        .wrapping_add(2910796519 as u64 as u64) as u32;
    let mut v145: u32 = (v144 as u64
        ^ 2147482237 as u64 as u64) as u32;
    let mut v146: u32 = ((v144 as u64) << 1 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64
        & 4294964474 as u64 as u64) as u32;
    let mut v148: u32 = (v147 as u64).wrapping_add(v145 as u64)
        as u32;
    let mut v149: u32 = ((v148 as u64) << 1 as u64)
        as u32;
    let mut v150: u32 = (v149 as u64)
        .wrapping_add(1606258926 as u64 as u64) as u32;
    let mut v151: u32 = (v150 as u64
        & 1223635814 as u64 as u64) as u32;
    let mut v152: u32 = (v148 as u64)
        .wrapping_add(341205546 as u64 as u64) as u32;
    let mut v153: u32 = (v152 as u64).wrapping_sub(v151 as u64)
        as u32;
    let mut v154: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v155: u64 = v132
        .wrapping_add(5719679109894145270 as u64 as u64);
    let mut v156: u64 = v155
        & 11150033792940125696 as u64 as u64;
    let mut v157: u64 = v131.wrapping_sub(v156);
    let mut v158: u32 = ((v141 as u64) << 1 as u64)
        as u32;
    let mut v159: u32 = (v158 as u64
        & 1577894124 as u64 as u64) as u32;
    let mut v160: u64 = v157
        .wrapping_add(8434856451417135483 as u64 as u64);
    let mut v161: u64 = v43 ^ v160;
    let mut v162: u64 = v161
        ^ 5919917704950561577 as u64 as u64;
    let mut v163: u32 = (v141 as u64).wrapping_sub(v159 as u64)
        as u32;
    let mut v164: u64 = v46.wrapping_add(v162);
    let mut v165: u64 = v164
        ^ 13805705486418673015 as u64 as u64;
    let mut v166: u32 = ((v163 as u64) << 1 as u64)
        as u32;
    let mut v167: u32 = (v166 as u64)
        .wrapping_add(3725377772 as u64 as u64) as u32;
    let mut v168: u64 = v164 << 1 as u64;
    let mut v169: u64 = v168
        & 9164666899127794414 as u64 as u64;
    let mut v170: u64 = v169.wrapping_add(v165);
    let mut v171: u64 = v170
        .wrapping_add(4641038587290878601 as u64 as u64);
    let mut v172: u64 = v171 >> 32 as u64;
    let mut v173: u64 = v171 >> 31 as u64;
    let mut v174: u64 = v172
        ^ 739721635456123144 as u64 as u64;
    let mut v175: u64 = v173 & 4226743790 as u64 as u64;
    let mut v176: u64 = v174.wrapping_add(v170);
    let mut v177: u32 = (v167 as u64
        ^ 569589522 as u64 as u64) as u32;
    let mut v178: u64 = v176.wrapping_sub(v175);
    let mut v179: u64 = v178
        .wrapping_add(3901316951834755457 as u64 as u64);
    let mut v180: u64 = v179 >> 16 as u64;
    let mut v181: u64 = v179 >> 15 as u64;
    let mut v182: u64 = v180
        ^ 13839566211903501484 as u64 as u64;
    let mut v183: u64 = v182.wrapping_add(v178);
    let mut v184: u32 = (v142 as u64
        ^ 2076169047 as u64 as u64) as u32;
    let mut v185: u32 = (v177 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v186: u32 = ((v142 as u64) << 1 as u64)
        as u32;
    let mut v187: u32 = (v186 as u64
        & 4152338094 as u64 as u64) as u32;
    let mut v188: u32 = (v187 as u64).wrapping_add(v184 as u64)
        as u32;
    let mut v189: u32 = (v185 as u64
        ^ 3472537083 as u64 as u64) as u32;
    let mut v190: u32 = (v188 as u64).wrapping_add(v189 as u64)
        as u32;
    let mut v191: u32 = ((v185 as u64) << 1 as u64)
        as u32;
    let mut v192: u32 = (v191 as u64
        & 2650106868 as u64 as u64) as u32;
    let mut v193: u32 = (v190 as u64).wrapping_add(v192 as u64)
        as u32;
    let mut v194: u32 = ((v193 as u64) << 1 as u64)
        as u32;
    let mut v195: u32 = (v194 as u64)
        .wrapping_add(1787489628 as u64 as u64) as u32;
    let mut v196: u32 = (v195 as u64
        & 1945057682 as u64 as u64) as u32;
    let mut v197: u64 = v181
        & 553835965486758 as u64 as u64;
    let mut v198: u64 = v183.wrapping_sub(v197);
    let mut v199: u64 = v198
        .wrapping_add(8508494813640805589 as u64 as u64);
    let mut v200: u64 = v199 >> 8 as u64;
    let mut v201: u64 = v199 >> 7 as u64;
    let mut v202: u64 = v200
        ^ 41800430309317760 as u64 as u64;
    let mut v203: u64 = v202.wrapping_add(v198);
    let mut v204: u64 = v201
        & 60514327457220350 as u64 as u64;
    let mut v205: u64 = v203.wrapping_sub(v204);
    let mut v206: u64 = v205
        .wrapping_add(14088383461519699397 as u64 as u64);
    let mut v207: u32 = (v193 as u64)
        .wrapping_add(4013757303 as u64 as u64) as u32;
    let mut v208: u32 = (v207 as u64).wrapping_sub(v196 as u64)
        as u32;
    let mut v209: u64 = v206 << 1 as u64;
    let mut v210: u64 = v209
        .wrapping_add(30147872 as u64 as u64);
    let mut v211: u64 = v210 & 1681346736 as u64 as u64;
    let mut v212: u64 = v206.wrapping_sub(v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = (v213 as u64)
        .wrapping_add(3003230952 as u64 as u64) as u32;
    let mut v215: u32 = v205 as u32;
    let mut v216: u32 = (v215 as u64)
        .wrapping_add(3829706837 as u64 as u64) as u32;
    let mut v217: u32 = (v216 as u64
        ^ 444596215 as u64 as u64) as u32;
    let mut v218: u32 = ((v216 as u64) << 1 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64
        & 889192430 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64).wrapping_add(v217 as u64)
        as u32;
    let mut v221: u32 = ((v220 as u64) << 1 as u64)
        as u32;
    let mut v222: u32 = (v221 as u64)
        .wrapping_add(2864547322 as u64 as u64) as u32;
    let mut v223: u32 = (v222 as u64
        & 3515833746 as u64 as u64) as u32;
    let mut v224: u32 = (v220 as u64)
        .wrapping_add(3190190534 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64).wrapping_sub(v223 as u64)
        as u32;
    let mut v226: u64 = v209
        .wrapping_add(1435051913749401840 as u64 as u64);
    let mut v227: u64 = v226
        & 2048367009418929206 as u64 as u64;
    let mut v228: u64 = v206.wrapping_sub(v227);
    let mut v229: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v230: u64 = temari_payload_read_sized::<4>(ctx, v229);
    let mut v231: u64 = v92 ^ v230;
    let mut v232: u64 = v6.wrapping_add(1 as u64 as u64);
    let mut v233: u64 = v232 & 4294967295 as u64 as u64;
    let mut v234: u32 = (v208 as u64 ^ v214 as u64) as u32;
    let mut v235: u32 = (v234 as u64
        ^ 1215202622 as u64 as u64) as u32;
    let mut v236: u64 = v235 as u64;
    let mut v237: u64 = v228
        .wrapping_add(6353395480011553427 as u64 as u64);
    let mut v238: u64 = v231 ^ v160;
    let mut v239: u64 = v238 ^ v237;
    let mut v240: u64 = v239 & 4294967295 as u64 as u64;
    let mut v241: u32 = (v121 as u64 ^ v129 as u64) as u32;
    let mut v242: u32 = (v241 as u64 ^ v153 as u64) as u32;
    let mut v243: u32 = (v242 as u64 ^ v225 as u64) as u32;
    let mut v244: u32 = (v243 as u64
        ^ 1406073242 as u64 as u64) as u32;
    let mut v245: u64 = v244 as u64;
    let mut v246: u64 = v240 ^ 4209498451 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v229, v246);
    let mut v248: u32 = (v23 as u64)
        .wrapping_add(4127077699 as u64 as u64) as u32;
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v251: u8 = ((v248 > 381921790 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v252: u8 = ((v251 as u64 ^ v28 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v253: u32 = v250 as u32;
    let mut v254: u8 = ((v248 < v253) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v255: u8 = ((if v252 as i32 != 0 {
        v254 as i32
    } else {
        v28 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v256: u64 = v255 as u64;
    let mut v257: u8 = ((v255 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v258: u64 = v257 as u64;
    let mut v259: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v260: u64 = temari_payload_read_sized::<8>(ctx, v259);
    let mut v261: u32 = v260 as u32;
    let mut v262: u64 = v260.wrapping_add(v256);
    let mut v263: u32 = (if v255 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u32;
    let mut v264: u64 = v263 as u64;
    let mut v265: u32 = (v261 as u64).wrapping_sub(v263 as u64)
        as u32;
    let mut v266: u64 = v265 as u64;
    temari_payload_write_sized::<8>(ctx, v259, v266);
    let mut v268: u64 = v262 << 32 as u64;
    let mut v269: u64 = (v268 as i64 >> 30 as u64)
        as u64;
    let mut v270: u64 = v269.wrapping_add(v154);
    let mut v271: u64 = temari_payload_read_sized::<4>(ctx, v270);
    let mut v272: u64 = v271 << 32 as u64;
    let mut v273: u64 = (v272 as i64 >> 32 as u64)
        as u64;
    let mut v274: u64 = p1
        .wrapping_add(4201600 as u64 as u64);
    let mut v275: u64 = v273.wrapping_add(v274);
    let mut v276: u8 = ((v275 < v273) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v277: u64 = (18446744073705350015 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v278: u64 = v277 ^ v273;
    let mut v279: u64 = v275 ^ v273;
    let mut v280: u64 = v279 & v278;
    let mut v281: u8 = ((v275 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v282: u8 = v275 as u8;
    let mut v283: u8 = (v282 as u64 >> 4 as u64)
        as u8;
    let mut v284: u8 = (v283 as u64 ^ v282 as u64) as u8;
    let mut v285: u8 = (v284 as u64 >> 2 as u64)
        as u8;
    let mut v286: u8 = (v285 as u64 ^ v284 as u64) as u8;
    let mut v287: u8 = (v286 as u64 >> 1 as u64)
        as u8;
    let mut v288: u8 = (v287 as u64 ^ v286 as u64) as u8;
    *p0 = v275;
    *v0 = v204;
    *v1 = v237;
    *v3 = v274;
    *v4 = v264;
    *v5 = v233;
    *v7 = v8;
    *v9 = v10;
    *v11 = v249;
    *v12 = v162;
    *v13 = v160;
    *v14 = v154;
    *v15 = v258;
    *v16 = v236;
    *v18 = v245;
    *v20 = v240;
    let mut v305: u8 = ((v288 as u64) << 2 as u64)
        as u8;
    let mut v306: u8 = (v305 as u64
        & 4 as u64 as u64) as u8;
    let mut v307: u8 = v276;
    let mut v308: u8 = (v306 as u64 | v307 as u64) as u8;
    let mut v309: u8 = (v308 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v310: u64 = v309 as u64;
    let mut v311: u64 = (if v281 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v312: u64 = v275 >> 56 as u64;
    let mut v313: u64 = v312 & 128 as u64 as u64;
    let mut v314: u64 = v280 >> 52 as u64;
    let mut v315: u64 = v314 & 2048 as u64 as u64;
    let mut v316: u64 = v313 | v311;
    let mut v317: u64 = v316 | v315;
    let mut v318: u64 = v317 | v310;
    *v21 = v318;
    *v22 = 2245 as u64 as u64;
    let mut v321: u64 = v275.wrapping_sub(p1);
    return v321;
}
pub(crate) unsafe fn temari_payload_block_402247(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v8
        .wrapping_add(18446744073709551176 as u64 as u64);
    let mut v24: u64 = temari_payload_read_sized::<4>(ctx, v23);
    let mut v25: u64 = v8
        .wrapping_add(18446744073709550688 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v27: u64 = v26 ^ v24;
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v29 ^ v26;
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v28, v31);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709551056 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709550888 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 ^ v34;
    let mut v38: u64 = v37 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v35, v38);
    let mut v40: u64 = v8
        .wrapping_add(18446744073709550664 as u64 as u64);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 ^ v34;
    let mut v43: u64 = v42 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v40, v43);
    let mut v45: u64 = v8
        .wrapping_add(18446744073709550344 as u64 as u64);
    let mut v46: u64 = temari_payload_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 & 4274379496 as u64 as u64;
    let mut v48: u64 = v8
        .wrapping_add(18446744073709551232 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49.wrapping_sub(v47);
    let mut v51: u64 = v50 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v48, v51);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709550808 as u64 as u64);
    let mut v54: u64 = temari_payload_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v54 & 842158924 as u64 as u64;
    let mut v56: u64 = v8
        .wrapping_add(18446744073709550248 as u64 as u64);
    let mut v57: u64 = temari_payload_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57.wrapping_sub(v55);
    let mut v59: u64 = v58 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v56, v59);
    let mut v61: u64 = v8
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v62: u64 = temari_payload_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709550736 as u64 as u64);
    let mut v64: u64 = temari_payload_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 ^ v62;
    let mut v66: u32 = v65 as u32;
    let mut v67: u64 = v8
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v68: u64 = temari_payload_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 ^ v64;
    let mut v70: u32 = v69 as u32;
    let mut v71: u64 = v8
        .wrapping_add(18446744073709551040 as u64 as u64);
    let mut v72: u64 = temari_payload_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 ^ v64;
    let mut v74: u64 = v8
        .wrapping_add(18446744073709551200 as u64 as u64);
    let mut v75: u64 = temari_payload_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v75 ^ v64;
    let mut v77: u32 = v76 as u32;
    let mut v78: u64 = v8
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v79: u64 = temari_payload_read_sized::<8>(ctx, v78);
    let mut v80: u32 = v79 as u32;
    let mut v81: u32 = (v80 as u64
        ^ 4003956230 as u64 as u64) as u32;
    let mut v82: u32 = (v66 as u64
        ^ 1550079604 as u64 as u64) as u32;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = v27 & 4294967295 as u64 as u64;
    let mut v85: u64 = v84 ^ 933834182 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v23, v85);
    let mut v87: u64 = v8
        .wrapping_add(18446744073709550360 as u64 as u64);
    let mut v88: u64 = temari_payload_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v8
        .wrapping_add(18446744073709550792 as u64 as u64);
    let mut v90: u64 = temari_payload_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709550728 as u64 as u64);
    let mut v92: u64 = temari_payload_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v90 ^ v88;
    let mut v94: u64 = v93 ^ v92;
    let mut v95: u32 = v94 as u32;
    let mut v96: u32 = (v95 as u64
        ^ 814569674 as u64 as u64) as u32;
    temari_payload_write_sized::<8>(ctx, v33, v6);
    let mut v98: u64 = v8
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v99: u64 = temari_payload_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v90 ^ v99;
    let mut v101: u64 = v100 ^ v92;
    let mut v102: u32 = v101 as u32;
    let mut v103: u32 = (v102 as u64
        ^ 2183918539 as u64 as u64) as u32;
    let mut v104: u64 = v8
        .wrapping_add(18446744073709550960 as u64 as u64);
    let mut v105: u64 = temari_payload_read_sized::<8>(ctx, v104);
    let mut v106: u64 = v90 ^ v105;
    let mut v107: u64 = v106 ^ v92;
    let mut v108: u32 = v107 as u32;
    let mut v109: u32 = (v108 as u64
        ^ 1846924037 as u64 as u64) as u32;
    let mut v110: u32 = (v70 as u64
        ^ 2786964562 as u64 as u64) as u32;
    let mut v111: u64 = temari_payload_read_sized::<4>(ctx, v28);
    let mut v112: u64 = v111 & 4294967295 as u64 as u64;
    let mut v113: u64 = v112 ^ 882443499 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v28, v113);
    let mut v115: u64 = v8
        .wrapping_add(18446744073709551168 as u64 as u64);
    let mut v116: u64 = temari_payload_read_sized::<8>(ctx, v115);
    let mut v117: u64 = v116 & 3067084718 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v115, v117);
    let mut v119: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v120: u64 = v119 & 4294967295 as u64 as u64;
    let mut v121: u64 = v120 ^ 4053963215 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v35, v121);
    let mut v123: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v124: u64 = v123 & 4294967295 as u64 as u64;
    let mut v125: u64 = v124 ^ 2025170257 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v40, v125);
    let mut v127: u64 = v73 & 4294967295 as u64 as u64;
    let mut v128: u64 = v127 ^ 173490263 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v71, v128);
    let mut v130: u64 = v8
        .wrapping_add(18446744073709551216 as u64 as u64);
    let mut v131: u64 = temari_payload_read_sized::<4>(ctx, v130);
    let mut v132: u64 = v8
        .wrapping_add(18446744073709551032 as u64 as u64);
    let mut v133: u64 = temari_payload_read_sized::<4>(ctx, v132);
    let mut v134: u64 = v133 ^ v131;
    let mut v135: u64 = v134 & 4294967295 as u64 as u64;
    let mut v136: u64 = v135 ^ 602853599 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v130, v136);
    let mut v138: u64 = v8
        .wrapping_add(18446744073709550624 as u64 as u64);
    let mut v139: u64 = temari_payload_read_sized::<4>(ctx, v138);
    let mut v140: u64 = v139 ^ v133;
    let mut v141: u64 = v140 & 4294967295 as u64 as u64;
    let mut v142: u64 = v141 ^ 2980772042 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v138, v142);
    let mut v144: u32 = (v77 as u64
        ^ 3339903217 as u64 as u64) as u32;
    let mut v145: u64 = v144 as u64;
    let mut v146: u64 = v8
        .wrapping_add(18446744073709550776 as u64 as u64);
    let mut v147: u64 = temari_payload_read_sized::<4>(ctx, v146);
    let mut v148: u64 = v147 & 4294967295 as u64 as u64;
    let mut v149: u8 = ((v148 == 3131649206 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v150: u64 = v8
        .wrapping_add(18446744073709550528 as u64 as u64);
    let mut v151: u64 = temari_payload_read_sized::<4>(ctx, v150);
    let mut v152: u64 = v8
        .wrapping_add(18446744073709551256 as u64 as u64);
    let mut v153: u64 = temari_payload_read_sized::<4>(ctx, v152);
    let mut v154: u64 = if v149 as i32 != 0 { v153 } else { v151 };
    let mut v155: u64 = v154 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v150, v155);
    let mut v157: u64 = v8
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v158: u64 = temari_payload_read_sized::<4>(ctx, v157);
    let mut v159: u64 = v8
        .wrapping_add(18446744073709551208 as u64 as u64);
    let mut v160: u64 = temari_payload_read_sized::<4>(ctx, v159);
    let mut v161: u64 = if v149 as i32 != 0 { v160 } else { v158 };
    let mut v162: u64 = v161 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v157, v162);
    let mut v164: u64 = v8
        .wrapping_add(18446744073709550912 as u64 as u64);
    let mut v165: u64 = temari_payload_read_sized::<8>(ctx, v164);
    let mut v166: u64 = v8
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v167: u64 = temari_payload_read_sized::<4>(ctx, v166);
    let mut v168: u64 = if v149 as i32 != 0 { v167 } else { v165 };
    let mut v169: u64 = v168 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v164, v169);
    let mut v171: u64 = v8
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v172: u64 = temari_payload_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v8
        .wrapping_add(18446744073709551392 as u64 as u64);
    let mut v174: u64 = temari_payload_read_sized::<4>(ctx, v173);
    let mut v175: u64 = if v149 as i32 != 0 { v174 } else { v172 };
    let mut v176: u64 = v175 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v171, v176);
    let mut v178: u64 = v8
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v179: u64 = temari_payload_read_sized::<4>(ctx, v178);
    let mut v180: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v181: u64 = temari_payload_read_sized::<4>(ctx, v180);
    let mut v182: u64 = if v149 as i32 != 0 { v181 } else { v179 };
    let mut v183: u64 = v182 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v178, v183);
    let mut v185: u32 = if v149 as i32 != 0 { v103 } else { v96 };
    let mut v186: u64 = v185 as u64;
    let mut v187: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v187, v186);
    let mut v189: u32 = if v149 as i32 != 0 { v109 } else { v103 };
    let mut v190: u64 = v189 as u64;
    let mut v191: u64 = v8
        .wrapping_add(18446744073709551312 as u64 as u64);
    let mut v192: u64 = temari_payload_read_sized::<4>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = if v149 as i32 != 0 { v193 } else { v109 };
    let mut v195: u32 = if v149 as i32 != 0 { v96 } else { v193 };
    let mut v196: u64 = v195 as u64;
    let mut v197: u64 = v8
        .wrapping_add(18446744073709550552 as u64 as u64);
    let mut v198: u64 = temari_payload_read_sized::<4>(ctx, v197);
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = if v149 as i32 != 0 { v81 } else { v199 };
    let mut v201: u64 = v8
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v202: u64 = temari_payload_read_sized::<4>(ctx, v201);
    let mut v203: u32 = v202 as u32;
    let mut v204: u32 = if v149 as i32 != 0 { v203 } else { v81 };
    let mut v205: u64 = temari_payload_read_sized::<4>(ctx, v23);
    let mut v206: u64 = v8
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v207: u64 = temari_payload_read_sized::<4>(ctx, v206);
    let mut v208: u64 = if v149 as i32 != 0 { v205 } else { v207 };
    let mut v209: u64 = v208 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v206, v209);
    let mut v211: u64 = temari_payload_read_sized::<4>(ctx, v28);
    let mut v212: u64 = if v149 as i32 != 0 { v211 } else { v205 };
    let mut v213: u64 = v8
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v214: u64 = temari_payload_read_sized::<4>(ctx, v213);
    let mut v215: u64 = if v149 as i32 != 0 { v214 } else { v211 };
    let mut v216: u64 = v215 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v28, v216);
    let mut v218: u64 = v8
        .wrapping_add(18446744073709551352 as u64 as u64);
    let mut v219: u64 = temari_payload_read_sized::<4>(ctx, v218);
    let mut v220: u64 = v8
        .wrapping_add(18446744073709551496 as u64 as u64);
    let mut v221: u64 = temari_payload_read_sized::<4>(ctx, v220);
    let mut v222: u64 = if v149 as i32 != 0 { v221 } else { v219 };
    let mut v223: u64 = v222 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v218, v223);
    temari_payload_write_sized::<4>(ctx, v61, v83);
    let mut v226: u32 = if v149 as i32 != 0 { v110 } else { v82 };
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v8
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v229: u64 = temari_payload_read_sized::<8>(ctx, v228);
    let mut v230: u32 = v229 as u32;
    let mut v231: u32 = if v149 as i32 != 0 { v230 } else { v110 };
    let mut v232: u64 = v231 as u64;
    temari_payload_write_sized::<4>(ctx, v67, v232);
    temari_payload_write_sized::<4>(ctx, v74, v145);
    let mut v235: u32 = if v149 as i32 != 0 { v144 } else { v230 };
    let mut v236: u64 = v235 as u64;
    let mut v237: u64 = v8
        .wrapping_add(18446744073709550680 as u64 as u64);
    let mut v238: u64 = temari_payload_read_sized::<4>(ctx, v237);
    let mut v239: u64 = v238 & 4294967295 as u64 as u64;
    let mut v240: u8 = ((v239 == 4294967295 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v241: u64 = v8
        .wrapping_add(18446744073709550896 as u64 as u64);
    let mut v242: u64 = temari_payload_read_sized::<4>(ctx, v241);
    let mut v243: u64 = v8
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v244: u64 = temari_payload_read_sized::<4>(ctx, v243);
    let mut v245: u64 = if v240 as i32 != 0 { v244 } else { v242 };
    let mut v246: u64 = v245 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v241, v246);
    let mut v248: u64 = v8
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v249: u64 = temari_payload_read_sized::<8>(ctx, v248);
    let mut v250: u64 = v8
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v251: u64 = temari_payload_read_sized::<4>(ctx, v250);
    let mut v252: u64 = if v240 as i32 != 0 { v251 } else { v249 };
    let mut v253: u64 = v252 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v248, v253);
    let mut v255: u64 = v8
        .wrapping_add(18446744073709551048 as u64 as u64);
    let mut v256: u64 = temari_payload_read_sized::<8>(ctx, v255);
    let mut v257: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v258: u64 = temari_payload_read_sized::<4>(ctx, v257);
    let mut v259: u64 = if v240 as i32 != 0 { v258 } else { v256 };
    let mut v260: u64 = v259 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v255, v260);
    let mut v262: u64 = temari_payload_read_sized::<4>(ctx, v187);
    let mut v263: u32 = v262 as u32;
    let mut v264: u32 = if v240 as i32 != 0 { v194 } else { v263 };
    let mut v265: u64 = v264 as u64;
    temari_payload_write_sized::<4>(ctx, v250, v265);
    let mut v267: u32 = if v240 as i32 != 0 { v263 } else { v194 };
    let mut v268: u64 = v267 as u64;
    temari_payload_write_sized::<8>(ctx, v104, v268);
    let mut v270: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v271: u64 = temari_payload_read_sized::<4>(ctx, v270);
    let mut v272: u32 = v271 as u32;
    let mut v273: u32 = if v240 as i32 != 0 { v204 } else { v272 };
    let mut v274: u64 = v273 as u64;
    temari_payload_write_sized::<4>(ctx, v159, v274);
    let mut v276: u32 = if v240 as i32 != 0 { v272 } else { v204 };
    let mut v277: u64 = v276 as u64;
    temari_payload_write_sized::<8>(ctx, v78, v277);
    let mut v279: u64 = v8
        .wrapping_add(18446744073709550512 as u64 as u64);
    let mut v280: u64 = temari_payload_read_sized::<4>(ctx, v279);
    let mut v281: u32 = v280 as u32;
    let mut v282: u32 = if v240 as i32 != 0 { v200 } else { v281 };
    let mut v283: u64 = v282 as u64;
    let mut v284: u64 = v8
        .wrapping_add(18446744073709550200 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v284, v283);
    let mut v286: u32 = if v240 as i32 != 0 { v281 } else { v200 };
    let mut v287: u64 = v286 as u64;
    temari_payload_write_sized::<4>(ctx, v197, v287);
    let mut v289: u64 = v8
        .wrapping_add(18446744073709550368 as u64 as u64);
    let mut v290: u64 = temari_payload_read_sized::<4>(ctx, v289);
    let mut v291: u64 = if v240 as i32 != 0 { v290 } else { v212 };
    let mut v292: u64 = v291 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v25, v292);
    let mut v294: u64 = if v240 as i32 != 0 { v212 } else { v290 };
    let mut v295: u64 = v294 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v23, v295);
    let mut v297: u64 = temari_payload_read_sized::<4>(ctx, v28);
    let mut v298: u64 = temari_payload_read_sized::<4>(ctx, v206);
    let mut v299: u64 = if v240 as i32 != 0 { v298 } else { v297 };
    let mut v300: u64 = v299 & 4294967295 as u64 as u64;
    let mut v301: u64 = v8
        .wrapping_add(18446744073709550232 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v301, v300);
    let mut v303: u64 = if v240 as i32 != 0 { v297 } else { v298 };
    let mut v304: u64 = v303 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v28, v304);
    let mut v306: u64 = v8
        .wrapping_add(18446744073709551240 as u64 as u64);
    let mut v307: u64 = temari_payload_read_sized::<8>(ctx, v306);
    let mut v308: u64 = v8
        .wrapping_add(18446744073709550456 as u64 as u64);
    let mut v309: u64 = temari_payload_read_sized::<4>(ctx, v308);
    let mut v310: u64 = if v240 as i32 != 0 { v309 } else { v307 };
    let mut v311: u64 = v310 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v306, v311);
    let mut v313: u64 = v8
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v314: u64 = temari_payload_read_sized::<4>(ctx, v313);
    let mut v315: u64 = temari_payload_read_sized::<4>(ctx, v150);
    let mut v316: u64 = if v240 as i32 != 0 { v315 } else { v314 };
    let mut v317: u64 = v316 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v213, v317);
    temari_payload_write_sized::<4>(ctx, v98, v190);
    temari_payload_write_sized::<8>(ctx, v87, v196);
    let mut v321: u32 = if v240 as i32 != 0 { v195 } else { v189 };
    let mut v322: u64 = v321 as u64;
    let mut v323: u64 = v8
        .wrapping_add(18446744073709550256 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v323, v322);
    let mut v325: u64 = v8
        .wrapping_add(18446744073709551416 as u64 as u64);
    let mut v326: u64 = temari_payload_read_sized::<4>(ctx, v325);
    let mut v327: u64 = temari_payload_read_sized::<4>(ctx, v157);
    let mut v328: u64 = if v240 as i32 != 0 { v327 } else { v326 };
    let mut v329: u64 = v328 & 4294967295 as u64 as u64;
    let mut v330: u64 = v8
        .wrapping_add(18446744073709550280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v330, v329);
    temari_payload_write_sized::<4>(ctx, v206, v227);
    temari_payload_write_sized::<8>(ctx, v228, v236);
    let mut v334: u32 = if v240 as i32 != 0 { v235 } else { v226 };
    let mut v335: u64 = v334 as u64;
    temari_payload_write_sized::<8>(ctx, v243, v335);
    let mut v337: u64 = v8
        .wrapping_add(18446744073709550944 as u64 as u64);
    let mut v338: u64 = temari_payload_read_sized::<8>(ctx, v337);
    let mut v339: u64 = v338 ^ 3452396848 as u64 as u64;
    let mut v340: u64 = v8
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v341: u64 = temari_payload_read_sized::<8>(ctx, v340);
    let mut v342: u64 = v341 & 4294967295 as u64 as u64;
    let mut v343: u64 = v342 ^ 3681026007 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v340, v343);
    let mut v345: u64 = v8
        .wrapping_add(18446744073709550120 as u64 as u64);
    let mut v346: u64 = temari_payload_read_sized::<8>(ctx, v345);
    let mut v347: u64 = v346 << 1 as u64;
    let mut v348: u64 = v347 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v166, v348);
    let mut v350: u64 = v346 & 4294967295 as u64 as u64;
    let mut v351: u64 = v350 ^ 4157992949 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v345, v351);
    let mut v353: u64 = v8
        .wrapping_add(18446744073709550488 as u64 as u64);
    let mut v354: u64 = temari_payload_read_sized::<4>(ctx, v353);
    let mut v355: u64 = temari_payload_read_sized::<4>(ctx, v89);
    let mut v356: u64 = temari_payload_read_sized::<4>(ctx, v91);
    let mut v357: u64 = v355 ^ v354;
    let mut v358: u64 = v357 ^ v356;
    let mut v359: u64 = v358 ^ 1633724688 as u64 as u64;
    let mut v360: u64 = v8
        .wrapping_add(18446744073709550848 as u64 as u64);
    let mut v361: u64 = temari_payload_read_sized::<4>(ctx, v360);
    let mut v362: u64 = v355 ^ v361;
    let mut v363: u64 = v362 ^ v356;
    let mut v364: u64 = v363 ^ 3698524757 as u64 as u64;
    let mut v365: u64 = v8
        .wrapping_add(18446744073709550864 as u64 as u64);
    let mut v366: u64 = temari_payload_read_sized::<4>(ctx, v365);
    let mut v367: u64 = v355 ^ v366;
    let mut v368: u64 = v367 ^ v356;
    let mut v369: u64 = v368 & 4294967295 as u64 as u64;
    let mut v370: u64 = v369 ^ 1244705552 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v365, v370);
    let mut v372: u64 = temari_payload_read_sized::<8>(ctx, v48);
    let mut v373: u64 = v372
        .wrapping_add(2137189748 as u64 as u64);
    let mut v374: u64 = v373 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v48, v374);
    let mut v376: u64 = v8
        .wrapping_add(18446744073709550824 as u64 as u64);
    let mut v377: u64 = temari_payload_read_sized::<1>(ctx, v376);
    let mut v378: u64 = v377 & 1 as u64 as u64;
    let mut v379: u8 = ((v378 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v380: u64 = v8
        .wrapping_add(18446744073709551072 as u64 as u64);
    let mut v381: u64 = temari_payload_read_sized::<4>(ctx, v380);
    let mut v382: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v383: u64 = if v379 as i32 != 0 { v382 } else { v381 };
    let mut v384: u64 = v383 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v380, v384);
    let mut v386: u64 = v8
        .wrapping_add(18446744073709551224 as u64 as u64);
    let mut v387: u64 = temari_payload_read_sized::<4>(ctx, v386);
    let mut v388: u64 = v8
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v389: u64 = temari_payload_read_sized::<4>(ctx, v388);
    let mut v390: u64 = if v379 as i32 != 0 { v389 } else { v387 };
    let mut v391: u64 = v390 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v386, v391);
    let mut v393: u64 = v8
        .wrapping_add(18446744073709550656 as u64 as u64);
    let mut v394: u64 = temari_payload_read_sized::<4>(ctx, v393);
    let mut v395: u64 = v8
        .wrapping_add(18446744073709550856 as u64 as u64);
    let mut v396: u64 = temari_payload_read_sized::<4>(ctx, v395);
    let mut v397: u64 = if v379 as i32 != 0 { v396 } else { v394 };
    let mut v398: u64 = v397 & 4294967295 as u64 as u64;
    let mut v399: u64 = v8
        .wrapping_add(18446744073709550704 as u64 as u64);
    let mut v400: u64 = temari_payload_read_sized::<4>(ctx, v399);
    let mut v401: u64 = v8
        .wrapping_add(18446744073709550296 as u64 as u64);
    let mut v402: u64 = temari_payload_read_sized::<4>(ctx, v401);
    let mut v403: u64 = if v379 as i32 != 0 { v402 } else { v400 };
    let mut v404: u64 = v403 & 4294967295 as u64 as u64;
    let mut v405: u64 = v8
        .wrapping_add(18446744073709550480 as u64 as u64);
    let mut v406: u64 = temari_payload_read_sized::<4>(ctx, v405);
    let mut v407: u64 = v8
        .wrapping_add(18446744073709550312 as u64 as u64);
    let mut v408: u64 = temari_payload_read_sized::<4>(ctx, v407);
    let mut v409: u64 = if v379 as i32 != 0 { v408 } else { v406 };
    let mut v410: u64 = v409 & 4294967295 as u64 as u64;
    let mut v411: u64 = if v379 as i32 != 0 { v364 } else { v359 };
    let mut v412: u64 = v411 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v360, v412);
    let mut v414: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v415: u64 = if v379 as i32 != 0 { v339 } else { v414 };
    let mut v416: u64 = v415 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v337, v416);
    let mut v418: u64 = v8
        .wrapping_add(18446744073709550880 as u64 as u64);
    let mut v419: u64 = temari_payload_read_sized::<4>(ctx, v418);
    let mut v420: u64 = v8
        .wrapping_add(18446744073709551016 as u64 as u64);
    let mut v421: u64 = temari_payload_read_sized::<4>(ctx, v420);
    let mut v422: u32 = v421 as u32;
    let mut v423: u32 = v419 as u32;
    let mut v424: u32 = if v379 as i32 != 0 { v422 } else { v423 };
    let mut v425: u64 = v424 as u64;
    let mut v426: u64 = v8
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v427: u64 = temari_payload_read_sized::<4>(ctx, v426);
    let mut v428: u64 = temari_payload_read_sized::<4>(ctx, v71);
    let mut v429: u32 = v428 as u32;
    let mut v430: u32 = v427 as u32;
    let mut v431: u32 = if v379 as i32 != 0 { v430 } else { v429 };
    let mut v432: u64 = v431 as u64;
    let mut v433: u32 = if v379 as i32 != 0 { v429 } else { v422 };
    let mut v434: u64 = v433 as u64;
    let mut v435: u64 = v8
        .wrapping_add(18446744073709550920 as u64 as u64);
    let mut v436: u64 = temari_payload_read_sized::<4>(ctx, v435);
    let mut v437: u64 = v8
        .wrapping_add(18446744073709550744 as u64 as u64);
    let mut v438: u64 = temari_payload_read_sized::<4>(ctx, v437);
    let mut v439: u64 = if v379 as i32 != 0 { v438 } else { v436 };
    let mut v440: u64 = v439 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v435, v440);
    let mut v442: u64 = v8
        .wrapping_add(18446744073709550464 as u64 as u64);
    let mut v443: u64 = temari_payload_read_sized::<4>(ctx, v442);
    let mut v444: u64 = v8
        .wrapping_add(18446744073709551008 as u64 as u64);
    let mut v445: u64 = temari_payload_read_sized::<4>(ctx, v444);
    let mut v446: u64 = if v379 as i32 != 0 { v445 } else { v443 };
    let mut v447: u64 = v446 & 4294967295 as u64 as u64;
    let mut v448: u64 = v8
        .wrapping_add(18446744073709550840 as u64 as u64);
    let mut v449: u64 = temari_payload_read_sized::<4>(ctx, v448);
    let mut v450: u32 = v449 as u32;
    let mut v451: u64 = temari_payload_read_sized::<4>(ctx, v130);
    let mut v452: u32 = v451 as u32;
    let mut v453: u32 = if v379 as i32 != 0 { v452 } else { v450 };
    let mut v454: u64 = v453 as u64;
    let mut v455: u64 = temari_payload_read_sized::<4>(ctx, v138);
    let mut v456: u32 = v455 as u32;
    let mut v457: u64 = if v379 as i32 != 0 { v455 } else { v451 };
    let mut v458: u64 = v457 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v130, v458);
    let mut v460: u64 = v8
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v461: u64 = temari_payload_read_sized::<4>(ctx, v460);
    let mut v462: u32 = v461 as u32;
    let mut v463: u32 = if v379 as i32 != 0 { v462 } else { v456 };
    let mut v464: u64 = v463 as u64;
    let mut v465: u32 = if v379 as i32 != 0 { v450 } else { v462 };
    let mut v466: u64 = v465 as u64;
    let mut v467: u64 = v8
        .wrapping_add(18446744073709550696 as u64 as u64);
    let mut v468: u64 = temari_payload_read_sized::<4>(ctx, v467);
    let mut v469: u64 = v468 & 4294967295 as u64 as u64;
    let mut v470: u8 = ((v469 == 3617452023 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v471: u64 = v8
        .wrapping_add(18446744073709550712 as u64 as u64);
    let mut v472: u64 = temari_payload_read_sized::<4>(ctx, v471);
    let mut v473: u64 = v8
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v474: u64 = temari_payload_read_sized::<4>(ctx, v473);
    let mut v475: u64 = if v470 as i32 != 0 { v474 } else { v472 };
    let mut v476: u64 = v475 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v471, v476);
    let mut v478: u64 = v8
        .wrapping_add(18446744073709550816 as u64 as u64);
    let mut v479: u64 = temari_payload_read_sized::<4>(ctx, v478);
    let mut v480: u64 = v8
        .wrapping_add(18446744073709550544 as u64 as u64);
    let mut v481: u64 = temari_payload_read_sized::<4>(ctx, v480);
    let mut v482: u64 = if v470 as i32 != 0 { v481 } else { v479 };
    let mut v483: u64 = v482 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v478, v483);
    temari_payload_write_sized::<4>(ctx, v426, v432);
    temari_payload_write_sized::<4>(ctx, v418, v425);
    let mut v487: u32 = if v470 as i32 != 0 { v424 } else { v431 };
    let mut v488: u64 = v487 as u64;
    let mut v489: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v490: u64 = v8
        .wrapping_add(18446744073709549952 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v490, v488);
    let mut v492: u64 = v8
        .wrapping_add(18446744073709550720 as u64 as u64);
    let mut v493: u64 = temari_payload_read_sized::<4>(ctx, v492);
    let mut v494: u64 = v8
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v495: u64 = temari_payload_read_sized::<4>(ctx, v494);
    let mut v496: u64 = if v470 as i32 != 0 { v495 } else { v493 };
    let mut v497: u64 = v496 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v492, v497);
    temari_payload_write_sized::<4>(ctx, v399, v404);
    temari_payload_write_sized::<4>(ctx, v405, v410);
    let mut v501: u64 = if v470 as i32 != 0 { v409 } else { v403 };
    let mut v502: u64 = v501 & 4294967295 as u64 as u64;
    let mut v503: u64 = v8
        .wrapping_add(18446744073709549904 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v503, v502);
    temari_payload_write_sized::<4>(ctx, v173, v454);
    temari_payload_write_sized::<4>(ctx, v138, v464);
    let mut v507: u32 = if v470 as i32 != 0 { v463 } else { v453 };
    let mut v508: u64 = v507 as u64;
    let mut v509: u64 = v8
        .wrapping_add(18446744073709549896 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v509, v508);
    let mut v511: u64 = v8
        .wrapping_add(18446744073709550640 as u64 as u64);
    let mut v512: u64 = temari_payload_read_sized::<4>(ctx, v511);
    temari_payload_write_sized::<4>(ctx, v71, v434);
    let mut v514: u32 = v512 as u32;
    let mut v515: u32 = if v470 as i32 != 0 { v433 } else { v514 };
    let mut v516: u64 = v515 as u64;
    let mut v517: u64 = v8
        .wrapping_add(18446744073709549888 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v517, v516);
    temari_payload_write_sized::<4>(ctx, v393, v398);
    temari_payload_write_sized::<4>(ctx, v442, v447);
    let mut v521: u64 = if v470 as i32 != 0 { v446 } else { v397 };
    let mut v522: u64 = v521 & 4294967295 as u64 as u64;
    let mut v523: u64 = v8
        .wrapping_add(18446744073709549936 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v523, v522);
    temari_payload_write_sized::<4>(ctx, v460, v466);
    let mut v526: u64 = temari_payload_read_sized::<4>(ctx, v130);
    let mut v527: u32 = v526 as u32;
    let mut v528: u32 = if v470 as i32 != 0 { v527 } else { v465 };
    let mut v529: u64 = v528 as u64;
    let mut v530: u64 = v8
        .wrapping_add(18446744073709549912 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v530, v529);
    let mut v532: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v533: u64 = temari_payload_read_sized::<8>(ctx, v532);
    let mut v534: u64 = v533 << 32 as u64;
    let mut v535: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v536: u64 = (v534 as i64 >> 30 as u64)
        as u64;
    let mut v537: u64 = v535.wrapping_add(v536);
    let mut v538: u64 = temari_payload_read_sized::<4>(ctx, v537);
    let mut v539: u64 = v538 << 32 as u64;
    let mut v540: u64 = (v539 as i64 >> 32 as u64)
        as u64;
    let mut v541: u64 = p1
        .wrapping_add(4203079 as u64 as u64);
    let mut v542: u64 = v541.wrapping_add(v540);
    let mut v543: u64 = v533
        .wrapping_add(7 as u64 as u64);
    let mut v544: u64 = v543 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v532, v544);
    let mut v546: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v546, 16100016301 as u64);
    let mut v548: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v548, 345245571546846 as u64);
    let mut v550: u64 = v8
        .wrapping_add(18446744073709535104 as u64 as u64);
    let mut v551: u64 = temari_payload_read_sized::<8>(ctx, v550);
    temari_payload_write_sized::<8>(ctx, v180, v551);
    let mut v553: u64 = v8
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v554: u64 = temari_payload_read_sized::<8>(ctx, v553);
    temari_payload_write_sized::<8>(ctx, v270, v554);
    let mut v556: u64 = v17 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v187, v556);
    *p0 = v542;
    *v0 = v432;
    *v1 = v2;
    *v3 = v554;
    *v4 = v540;
    *v5 = v489;
    *v7 = v8;
    *v9 = v10;
    *v11 = v398;
    *v12 = v447;
    *v13 = v410;
    *v14 = v464;
    *v15 = v434;
    *v16 = v17;
    *v18 = v19;
    *v20 = v404;
    *v21 = 4 as u64 as u64;
    *v22 = 2245 as u64 as u64;
    let mut v576: u64 = v542.wrapping_sub(p1);
    return v576;
}
pub(crate) unsafe fn temari_payload_block_4028b0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v6
        .wrapping_add(3745155907 as u64 as u64);
    let mut v23: u64 = v22 & 4294967295 as u64 as u64;
    let mut v24: u64 = v23 << 1 as u64;
    let mut v25: u64 = v24 & 7555419730 as u64 as u64;
    let mut v26: u64 = v23
        .wrapping_add(1481809994875356969 as u64 as u64);
    let mut v27: u64 = v26.wrapping_sub(v25);
    let mut v28: u64 = v27
        ^ 1481809994875356969 as u64 as u64;
    let mut v29: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v28 << 3 as u64;
    let mut v32: u64 = v31.wrapping_add(v30);
    let mut v33: u64 = temari_payload_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v35: u64 = v33
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v36: u64 = v35
        & 4251971126819743084 as u64 as u64;
    let mut v37: u64 = v34.wrapping_sub(v36);
    let mut v38: u64 = v37
        .wrapping_add(2125985563409871542 as u64 as u64);
    let mut v39: u64 = v38 ^ v2;
    let mut v40: u64 = v27 ^ v39;
    let mut v41: u64 = v40
        ^ 515617856332334980 as u64 as u64;
    let mut v42: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v43: u64 = temari_payload_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v39 ^ v43;
    let mut v45: u64 = v44 & v28;
    let mut v46: u64 = v45 << 1 as u64;
    let mut v47: u64 = v46
        & 8348489205462973624 as u64 as u64;
    let mut v48: u64 = v45.wrapping_sub(v47);
    let mut v49: u64 = v48 << 1 as u64;
    let mut v50: u64 = v49
        .wrapping_add(8348489205462973624 as u64 as u64);
    let mut v51: u64 = v50 << 1 as u64;
    let mut v52: u64 = v50
        ^ 4341812295207112451 as u64 as u64;
    let mut v53: u64 = v51
        & 11472352603403708276 as u64 as u64;
    let mut v54: u64 = v53
        ^ 9742853211957715312 as u64 as u64;
    let mut v55: u64 = v41
        .wrapping_add(12710567772007697477 as u64 as u64);
    let mut v56: u64 = v55.wrapping_add(v52);
    let mut v57: u64 = v56.wrapping_add(v54);
    let mut v58: u64 = v57
        ^ 4314447343474521583 as u64 as u64;
    let mut v59: u64 = v57 << 1 as u64;
    let mut v60: u64 = v59
        & 8628894686949043166 as u64 as u64;
    let mut v61: u64 = v60.wrapping_add(v58);
    let mut v62: u64 = v61
        .wrapping_add(14132296730235030033 as u64 as u64);
    let mut v63: u64 = v62 >> 32 as u64;
    let mut v64: u64 = v63
        ^ 9588024879900804 as u64 as u64;
    let mut v65: u64 = v63 << 1 as u64;
    let mut v66: u64 = v65 & 8554229494 as u64 as u64;
    let mut v67: u64 = v64.wrapping_add(v61);
    let mut v68: u64 = v67.wrapping_sub(v66);
    let mut v69: u64 = v68
        .wrapping_add(14122708705355129229 as u64 as u64);
    let mut v70: u64 = v69 >> 16 as u64;
    let mut v71: u64 = v70
        ^ 9300042082711011472 as u64 as u64;
    let mut v72: u64 = v71.wrapping_add(v68);
    let mut v73: u64 = v70 << 1 as u64;
    let mut v74: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v75: u64 = temari_payload_read_sized::<8>(ctx, v74);
    let mut v76: u64 = v73 & v75;
    let mut v77: u64 = v72.wrapping_sub(v76);
    let mut v78: u64 = v33
        ^ 12080808863958804391 as u64 as u64;
    let mut v79: u64 = v77
        .wrapping_add(4822666622644117757 as u64 as u64);
    let mut v80: u64 = v79 >> 8 as u64;
    let mut v81: u64 = v79 >> 7 as u64;
    let mut v82: u64 = v80
        ^ 9234924335515323912 as u64 as u64;
    let mut v83: u64 = v82.wrapping_add(v77);
    let mut v84: u64 = v81
        & 121010590754759662 as u64 as u64;
    let mut v85: u64 = v83.wrapping_sub(v84);
    let mut v86: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v87: u64 = temari_payload_read_sized::<8>(ctx, v86);
    let mut v88: u64 = v87.wrapping_add(v31);
    temari_payload_write_sized::<8>(ctx, v88, v78);
    let mut v90: u64 = v85
        .wrapping_add(3055739211809529337 as u64 as u64);
    let mut v91: u64 = v90 << 1 as u64;
    let mut v92: u64 = v91
        .wrapping_add(1902373368 as u64 as u64);
    let mut v93: u64 = v92 & 3823019962 as u64 as u64;
    let mut v94: u32 = v85 as u32;
    let mut v95: u32 = (v94 as u64)
        .wrapping_add(3201667829 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64
        ^ 4271578551 as u64 as u64) as u32;
    let mut v97: u64 = v85
        .wrapping_add(818210514 as u64 as u64);
    let mut v98: u64 = v97.wrapping_sub(v93);
    let mut v99: u64 = v91
        .wrapping_add(6965808257619129800 as u64 as u64);
    let mut v100: u64 = v99
        & 17506634254015218628 as u64 as u64;
    let mut v101: u64 = v90.wrapping_sub(v100);
    let mut v102: u64 = v101
        .wrapping_add(12236221255817174214 as u64 as u64);
    let mut v103: u64 = v38 ^ v102;
    let mut v104: u64 = v103
        ^ 7276413024175838036 as u64 as u64;
    let mut v105: u64 = v104.wrapping_add(v28);
    let mut v106: u64 = v105
        ^ 18409870293412343802 as u64 as u64;
    let mut v107: u64 = v105 << 1 as u64;
    let mut v108: u64 = v107
        & 18372996513115135988 as u64 as u64;
    let mut v109: u64 = v108.wrapping_add(v106);
    let mut v110: u64 = v109
        .wrapping_add(36873780297207814 as u64 as u64);
    let mut v111: u32 = ((v95 as u64) << 1 as u64)
        as u32;
    let mut v112: u32 = (v111 as u64
        & 4248189806 as u64 as u64) as u32;
    let mut v113: u32 = (v112 as u64).wrapping_add(v96 as u64)
        as u32;
    let mut v114: u64 = v110 >> 32 as u64;
    let mut v115: u64 = v114 << 1 as u64;
    let mut v116: u64 = v115 & 8455104294 as u64 as u64;
    let mut v117: u64 = v114
        ^ 10529435170313120876 as u64 as u64;
    let mut v118: u64 = v117.wrapping_add(v109);
    let mut v119: u32 = ((v113 as u64) << 1 as u64)
        as u32;
    let mut v120: u32 = (v119 as u64)
        .wrapping_add(1653033594 as u64 as u64) as u32;
    let mut v121: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v122: u64 = temari_payload_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v98 ^ v122;
    let mut v124: u64 = v118.wrapping_sub(v116);
    let mut v125: u64 = v124
        .wrapping_add(7954182683693638554 as u64 as u64);
    let mut v126: u64 = v125 >> 16 as u64;
    let mut v127: u64 = v125 >> 15 as u64;
    let mut v128: u64 = v126
        ^ 9370594998841786945 as u64 as u64;
    let mut v129: u64 = v128.wrapping_add(v124);
    let mut v130: u64 = v127
        & 539851618745212 as u64 as u64;
    let mut v131: u32 = (v120 as u64
        & 1580864144 as u64 as u64) as u32;
    let mut v132: u64 = v129.wrapping_sub(v130);
    let mut v133: u64 = v132
        .wrapping_add(17030331758561403225 as u64 as u64);
    let mut v134: u64 = v133 >> 8 as u64;
    let mut v135: u64 = v133 >> 7 as u64;
    let mut v136: u64 = v134
        ^ 17510006695186169868 as u64 as u64;
    let mut v137: u64 = v136.wrapping_add(v132);
    let mut v138: u64 = v135
        & 144092500136493030 as u64 as u64;
    let mut v139: u64 = v137.wrapping_sub(v138);
    let mut v140: u64 = v139
        .wrapping_add(3203368325472998066 as u64 as u64);
    let mut v141: u64 = v140 << 1 as u64;
    let mut v142: u64 = v141
        .wrapping_add(1552457014 as u64 as u64);
    let mut v143: u32 = (v113 as u64)
        .wrapping_add(2690690693 as u64 as u64) as u32;
    let mut v144: u32 = (v143 as u64).wrapping_sub(v131 as u64)
        as u32;
    let mut v145: u64 = v142 & 2091418986 as u64 as u64;
    let mut v146: u32 = v139 as u32;
    let mut v147: u32 = (v146 as u64)
        .wrapping_add(3268583757 as u64 as u64) as u32;
    let mut v148: u64 = v139
        .wrapping_add(19325954 as u64 as u64);
    let mut v149: u64 = v148.wrapping_sub(v145);
    let mut v150: u64 = v141
        .wrapping_add(5312343545930295558 as u64 as u64);
    let mut v151: u64 = v150
        & 8036652547523308960 as u64 as u64;
    let mut v152: u64 = v140.wrapping_sub(v151);
    let mut v153: u32 = (v147 as u64
        ^ 787465927 as u64 as u64) as u32;
    let mut v154: u64 = v152
        .wrapping_add(11286184065154190163 as u64 as u64);
    let mut v155: u64 = v38 ^ v154;
    let mut v156: u64 = v155
        ^ 3045263408976479334 as u64 as u64;
    let mut v157: u64 = v156.wrapping_add(v28);
    let mut v158: u64 = v157
        ^ 18417395736651548670 as u64 as u64;
    let mut v159: u32 = ((v147 as u64) << 1 as u64)
        as u32;
    let mut v160: u32 = (v159 as u64
        & 1574931854 as u64 as u64) as u32;
    let mut v161: u32 = (v160 as u64).wrapping_add(v153 as u64)
        as u32;
    let mut v162: u64 = v157 << 1 as u64;
    let mut v163: u64 = v162
        & 18388047399593545724 as u64 as u64;
    let mut v164: u64 = v163.wrapping_add(v158);
    let mut v165: u64 = v164
        .wrapping_add(29348337058002946 as u64 as u64);
    let mut v166: u64 = v165 >> 32 as u64;
    let mut v167: u64 = v123 ^ v149;
    let mut v168: u64 = v166 << 1 as u64;
    let mut v169: u64 = v168 & 7882423870 as u64 as u64;
    let mut v170: u32 = ((v161 as u64) << 1 as u64)
        as u32;
    let mut v171: u32 = (v170 as u64)
        .wrapping_add(2178807898 as u64 as u64) as u32;
    let mut v172: u64 = v166
        ^ 6701673454985666784 as u64 as u64;
    let mut v173: u64 = v172.wrapping_add(v164);
    let mut v174: u64 = v173.wrapping_sub(v169);
    let mut v175: u32 = (v171 as u64
        & 4034201702 as u64 as u64) as u32;
    let mut v176: u64 = v175 as u64;
    let mut v177: u64 = v174
        .wrapping_add(11774418955781887778 as u64 as u64);
    let mut v178: u64 = v177 >> 16 as u64;
    let mut v179: u64 = v177 >> 15 as u64;
    let mut v180: u64 = v178
        ^ 12974134474459676704 as u64 as u64;
    let mut v181: u64 = v180.wrapping_add(v174);
    let mut v182: u64 = v179
        & 346204082601918 as u64 as u64;
    let mut v183: u64 = v181.wrapping_sub(v182);
    let mut v184: u64 = v183
        .wrapping_add(17247028555031762690 as u64 as u64);
    let mut v185: u64 = v184 >> 8 as u64;
    let mut v186: u64 = v184 >> 7 as u64;
    let mut v187: u64 = v185
        ^ 9297740884877939714 as u64 as u64;
    let mut v188: u64 = v6.wrapping_add(1 as u64 as u64);
    let mut v189: u64 = v188 & 4294967295 as u64 as u64;
    let mut v190: u64 = v186
        & 139492680105383930 as u64 as u64;
    let mut v191: u32 = (v161 as u64)
        .wrapping_add(3106504800 as u64 as u64) as u32;
    let mut v192: u32 = (v191 as u64).wrapping_sub(v175 as u64)
        as u32;
    let mut v193: u64 = v183
        .wrapping_add(12817638938279454966 as u64 as u64);
    let mut v194: u64 = v193.wrapping_add(v187);
    let mut v195: u64 = v194.wrapping_sub(v190);
    let mut v196: u64 = v195 << 1 as u64;
    let mut v197: u64 = v196
        .wrapping_add(723072020 as u64 as u64);
    let mut v198: u64 = v197 & 591354386 as u64 as u64;
    let mut v199: u64 = v195
        .wrapping_add(3341567763 as u64 as u64);
    let mut v200: u64 = v199.wrapping_sub(v198);
    let mut v201: u64 = v196
        .wrapping_add(1214198517239036412 as u64 as u64);
    let mut v202: u64 = v167 ^ v200;
    let mut v203: u64 = v201
        & 12072671334953655298 as u64 as u64;
    let mut v204: u64 = v195.wrapping_sub(v203);
    let mut v205: u64 = v204
        .wrapping_add(15866806962951121663 as u64 as u64);
    let mut v206: u64 = v202 & 4294967295 as u64 as u64;
    let mut v207: u64 = v206 ^ 1579465825 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v121, v207);
    let mut v209: u64 = v6 & 4294967294 as u64 as u64;
    let mut v210: u8 = ((v209 == 549811388 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v211: u32 = v18 as u32;
    let mut v212: u32 = (v144 as u64 ^ v211 as u64) as u32;
    let mut v213: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v214: u64 = temari_payload_read_sized::<8>(ctx, v213);
    let mut v215: u32 = v214 as u32;
    let mut v216: u64 = v214 & 4294967295 as u64 as u64;
    let mut v217: u64 = (if v210 as i32 != 0 {
        0 as u64
    } else {
        4294967290 as u64
    }) as u64;
    let mut v218: u32 = (v212 as u64 ^ v192 as u64) as u32;
    let mut v219: u64 = v205 << 1 as u64;
    let mut v220: u64 = v214.wrapping_add(v217);
    let mut v221: u64 = v220 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v213, v221);
    let mut v223: u64 = v219
        ^ 12072671334953655298 as u64 as u64;
    let mut v224: u64 = v223 << 1 as u64;
    let mut v225: u64 = v224
        & 17472535612593501484 as u64 as u64;
    let mut v226: u32 = v205 as u32;
    let mut v227: u32 = (v218 as u64 ^ v226 as u64) as u32;
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = v223.wrapping_sub(v225);
    let mut v230: u64 = v229
        .wrapping_add(8736267806296750743 as u64 as u64);
    let mut v231: u64 = v230
        & 10950901053490300392 as u64 as u64;
    let mut v232: u64 = v231
        ^ 18227914869943909855 as u64 as u64;
    let mut v233: u64 = v205
        ^ 10969056137066106101 as u64 as u64;
    let mut v234: u64 = v232.wrapping_add(v233);
    let mut v235: u64 = v230 << 1 as u64;
    let mut v236: u64 = v235
        & 833962431529683600 as u64 as u64;
    let mut v237: u64 = v236
        ^ 149392846864580608 as u64 as u64;
    let mut v238: u64 = v234.wrapping_add(v237);
    let mut v239: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v240: u64 = temari_payload_read_sized::<4>(ctx, v239);
    let mut v241: u64 = v102 ^ v240;
    let mut v242: u64 = v238 << 1 as u64;
    let mut v243: u64 = v242
        .wrapping_add(315287776908444994 as u64 as u64);
    let mut v244: u64 = v243
        & 2048367009418929206 as u64 as u64;
    let mut v245: u64 = v238
        .wrapping_add(2334748897770534076 as u64 as u64);
    let mut v246: u64 = v245.wrapping_sub(v244);
    let mut v247: u64 = v241 ^ v154;
    let mut v248: u32 = v210 as u32;
    let mut v249: u32 = (v215 as u64).wrapping_add(v248 as u64)
        as u32;
    let mut v250: u64 = v249 as u64;
    let mut v251: u32 = (v227 as u64
        ^ 2480767866 as u64 as u64) as u32;
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = v247 ^ v246;
    let mut v254: u32 = v253 as u32;
    let mut v255: u64 = v253 & 4294967295 as u64 as u64;
    let mut v256: u64 = v249 as i32 as u64;
    let mut v257: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v258: u64 = v256 << 2 as u64;
    let mut v259: u64 = v257.wrapping_add(v258);
    let mut v260: u64 = temari_payload_read_sized::<4>(ctx, v259);
    let mut v261: u64 = v260 << 32 as u64;
    let mut v262: u64 = (v261 as i64 >> 32 as u64)
        as u64;
    let mut v263: u64 = p1
        .wrapping_add(4204720 as u64 as u64);
    let mut v264: u64 = v262.wrapping_add(v263);
    let mut v265: u32 = (v254 as u64
        ^ 3985286441 as u64 as u64) as u32;
    let mut v266: u8 = ((v254 == 3985286441 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v267: u8 = ((v254 as i32
        > 4294967295 as u64 as i32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v268: u8 = v265 as u8;
    let mut v269: u8 = (v268 as u64 >> 4 as u64)
        as u8;
    let mut v270: u8 = (v269 as u64 ^ v268 as u64) as u8;
    let mut v271: u8 = (v270 as u64 >> 2 as u64)
        as u8;
    let mut v272: u8 = (v271 as u64 ^ v270 as u64) as u8;
    let mut v273: u8 = (v272 as u64 >> 1 as u64)
        as u8;
    let mut v274: u8 = (v273 as u64 ^ v272 as u64) as u8;
    let mut v275: u64 = v265 as u64;
    temari_payload_write_sized::<4>(ctx, v239, v275);
    *p0 = v264;
    *v0 = v250;
    *v1 = v246;
    *v3 = v263;
    *v4 = v275;
    *v5 = v189;
    *v7 = v8;
    *v9 = v10;
    *v11 = v189;
    *v12 = v255;
    *v13 = v209;
    *v14 = v216;
    *v15 = v176;
    *v16 = v228;
    *v17 = v252;
    *v19 = 12072671334953655298 as u64 as u64;
    let mut v293: u8 = ((v274 as u64) << 2 as u64)
        as u8;
    let mut v294: u8 = (v293 as u64
        & 4 as u64 as u64) as u8;
    let mut v295: u8 = (v294 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v296: u64 = v295 as u64;
    let mut v297: u64 = (if v266 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v298: u64 = (if v267 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v299: u64 = v298 | v297;
    let mut v300: u64 = v299 | v296;
    *v20 = v300;
    *v21 = 2245 as u64 as u64;
    let mut v303: u64 = v264.wrapping_sub(p1);
    return v303;
}
pub(crate) unsafe fn temari_payload_block_402e93(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = v2
        ^ 1024183504709464603 as u64 as u64;
    let mut v22: u64 = v21
        .wrapping_add(8867351449160329629 as u64 as u64);
    let mut v23: u64 = v22
        ^ 14699711798160211838 as u64 as u64;
    let mut v24: u64 = v22 << 1 as u64;
    let mut v25: u64 = v24
        & 10952679522610872060 as u64 as u64;
    let mut v26: u64 = v25.wrapping_add(v23);
    let mut v27: u64 = v26
        .wrapping_add(3747032275549339778 as u64 as u64);
    let mut v28: u64 = v27 >> 24 as u64;
    let mut v29: u64 = v27 >> 23 as u64;
    let mut v30: u64 = v28
        ^ 9223367584991116180 as u64 as u64;
    let mut v31: u64 = v29 & 2091388958504 as u64 as u64;
    let mut v32: u64 = v30.wrapping_add(v26);
    let mut v33: u64 = v32.wrapping_add(v31);
    let mut v34: u64 = v33
        .wrapping_add(12970408764267775214 as u64 as u64);
    let mut v35: u64 = v34 >> 13 as u64;
    let mut v36: u64 = v34 >> 12 as u64;
    let mut v37: u64 = v35
        ^ 9236973013955051520 as u64 as u64;
    let mut v38: u64 = v36
        & 4323243191042046 as u64 as u64;
    let mut v39: u64 = v37.wrapping_add(v33);
    let mut v40: u64 = v39.wrapping_sub(v38);
    let mut v41: u64 = v40
        .wrapping_add(3733435750312723694 as u64 as u64);
    let mut v42: u64 = v41 >> 5 as u64;
    let mut v43: u64 = v41 >> 4 as u64;
    let mut v44: u64 = v42
        ^ 3557843153939509022 as u64 as u64;
    let mut v45: u64 = v44.wrapping_add(v40);
    let mut v46: u64 = v43
        & 198157280237936188 as u64 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = v47
        .wrapping_add(5295317874350351757 as u64 as u64);
    let mut v49: u64 = v47
        .wrapping_add(12752161025632589680 as u64 as u64);
    let mut v50: u64 = v49 >> 29 as u64;
    let mut v51: u64 = v49 >> 28 as u64;
    let mut v52: u64 = v50
        ^ 14272259174550210889 as u64 as u64;
    let mut v53: u64 = v51 & 51493465452 as u64 as u64;
    let mut v54: u64 = v52.wrapping_add(v48);
    let mut v55: u64 = v54.wrapping_sub(v53);
    let mut v56: u64 = v55
        .wrapping_add(11631328050441578650 as u64 as u64);
    let mut v57: u64 = v56 >> 9 as u64;
    let mut v58: u64 = v56 >> 8 as u64;
    let mut v59: u64 = v57
        ^ 8069038166449565288 as u64 as u64;
    let mut v60: u64 = v58
        & 69232862441200848 as u64 as u64;
    let mut v61: u64 = v59
        .wrapping_add(11204955507720059384 as u64 as u64);
    let mut v62: u64 = v61.wrapping_add(v60);
    let mut v63: u64 = v62.wrapping_add(v55);
    let mut v64: u64 = v62 << 1 as u64;
    let mut v65: u64 = v63.wrapping_sub(v64);
    let mut v66: u64 = v65
        .wrapping_add(12458577650901651706 as u64 as u64);
    let mut v67: u64 = v66 >> 4 as u64;
    let mut v68: u64 = v66 >> 3 as u64;
    let mut v69: u64 = v67
        ^ 17820743714226552700 as u64 as u64;
    let mut v70: u64 = v68
        & 1053842290247696120 as u64 as u64;
    let mut v71: u64 = v65
        .wrapping_add(13092051274071394395 as u64 as u64);
    let mut v72: u64 = v71.wrapping_add(v69);
    let mut v73: u64 = v72.wrapping_add(v70);
    let mut v74: u64 = v73 << 1 as u64;
    let mut v75: u64 = v74
        .wrapping_add(9208425509481288262 as u64 as u64);
    let mut v76: u64 = v75
        & 9203526362698618676 as u64 as u64;
    let mut v77: u64 = v73.wrapping_sub(v76);
    let mut v78: u64 = v77
        .wrapping_add(4594289917662565565 as u64 as u64);
    let mut v79: u64 = v78 >> 29 as u64;
    let mut v80: u64 = v78 >> 28 as u64;
    let mut v81: u64 = v79
        ^ 18369909482854976321 as u64 as u64;
    let mut v82: u64 = v80 & 57696844656 as u64 as u64;
    let mut v83: u64 = v82 ^ 53363272048 as u64 as u64;
    let mut v84: u64 = v78
        ^ 14905558927595086214 as u64 as u64;
    let mut v85: u64 = v84
        .wrapping_add(76834565255070280 as u64 as u64);
    let mut v86: u64 = v85.wrapping_add(v81);
    let mut v87: u64 = v86.wrapping_add(v83);
    let mut v88: u64 = v87
        ^ 8354174932021644007 as u64 as u64;
    let mut v89: u64 = v87 << 1 as u64;
    let mut v90: u64 = v89
        & 16708349864043288014 as u64 as u64;
    let mut v91: u64 = v90.wrapping_add(v88);
    let mut v92: u64 = v91
        .wrapping_add(10092569141687907609 as u64 as u64);
    let mut v93: u64 = v92 >> 9 as u64;
    let mut v94: u64 = v92 >> 8 as u64;
    let mut v95: u64 = v93
        ^ 6611278719719825407 as u64 as u64;
    let mut v96: u64 = v94
        & 36017730498838526 as u64 as u64;
    let mut v97: u64 = v95.wrapping_add(v91);
    let mut v98: u64 = v97.wrapping_add(v96);
    let mut v99: u64 = v98
        .wrapping_add(3481290421968082202 as u64 as u64);
    let mut v100: u64 = v99 >> 6 as u64;
    let mut v101: u64 = v99 >> 5 as u64;
    let mut v102: u64 = v100
        ^ 14141652783958647840 as u64 as u64;
    let mut v103: u64 = v101
        & 539732047253878718 as u64 as u64;
    let mut v104: u64 = v102.wrapping_add(v98);
    let mut v105: u64 = v104.wrapping_sub(v103);
    let mut v106: u64 = v105
        .wrapping_add(12232601040016791600 as u64 as u64);
    let mut v107: u64 = v105
        .wrapping_add(4693100574039644949 as u64 as u64);
    let mut v108: u64 = v107 >> 25 as u64;
    let mut v109: u64 = v107 >> 24 as u64;
    let mut v110: u64 = v108
        ^ 4629735805941845009 as u64 as u64;
    let mut v111: u64 = v109 & 690245855196 as u64 as u64;
    let mut v112: u32 = v106 as u32;
    let mut v113: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64)
        .wrapping_add(782938516 as u64 as u64) as u32;
    let mut v115: u32 = (v114 as u64
        & 706839684 as u64 as u64) as u32;
    let mut v116: u32 = (v112 as u64)
        .wrapping_add(208018188 as u64 as u64) as u32;
    let mut v117: u32 = (v116 as u64).wrapping_sub(v115 as u64)
        as u32;
    let mut v118: u64 = v110.wrapping_add(v106);
    let mut v119: u64 = v118.wrapping_sub(v111);
    let mut v120: u64 = v119
        .wrapping_add(6277507801790559956 as u64 as u64);
    let mut v121: u64 = v120 >> 14 as u64;
    let mut v122: u64 = v120 >> 13 as u64;
    let mut v123: u64 = v121
        ^ 14447529462653777366 as u64 as u64;
    let mut v124: u64 = v123.wrapping_add(v119);
    let mut v125: u64 = v122
        & 2215515912137644 as u64 as u64;
    let mut v126: u64 = v124.wrapping_add(v125);
    let mut v127: u64 = v126
        .wrapping_add(10276722412846334206 as u64 as u64);
    let mut v128: u64 = v127 >> 8 as u64;
    let mut v129: u64 = v127 >> 7 as u64;
    let mut v130: u64 = v128
        ^ 1180000459782882688 as u64 as u64;
    let mut v131: u64 = v130.wrapping_add(v126);
    let mut v132: u64 = v129
        & 89957277723784446 as u64 as u64;
    let mut v133: u64 = v131.wrapping_sub(v132);
    let mut v134: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v135: u64 = temari_payload_read_sized::<4>(ctx, v134);
    let mut v136: u32 = v135 as u32;
    let mut v137: u32 = (v117 as u64 ^ v136 as u64) as u32;
    let mut v138: u64 = v133
        .wrapping_add(10882884728952253638 as u64 as u64);
    let mut v139: u64 = v133
        .wrapping_add(1983940674128113186 as u64 as u64);
    let mut v140: u64 = v139 >> 31 as u64;
    let mut v141: u64 = v140
        ^ 6845461464748128767 as u64 as u64;
    let mut v142: u64 = v140 << 1 as u64;
    let mut v143: u64 = v142 & 8118072318 as u64 as u64;
    let mut v144: u64 = v141.wrapping_add(v138);
    let mut v145: u64 = v144.wrapping_add(v143);
    let mut v146: u64 = v145
        .wrapping_add(2702338554137282397 as u64 as u64);
    let mut v147: u64 = v146 >> 13 as u64;
    let mut v148: u64 = v146 >> 12 as u64;
    let mut v149: u64 = v147
        ^ 16621658791342945783 as u64 as u64;
    let mut v150: u64 = v148
        & 2248733064260590 as u64 as u64;
    let mut v151: u64 = v149.wrapping_add(v145);
    let mut v152: u64 = v151.wrapping_add(v150);
    let mut v153: u64 = v152
        .wrapping_add(4527423836503888230 as u64 as u64);
    let mut v154: u64 = v153
        & 18013230278346014396 as u64 as u64;
    let mut v155: u64 = v153 >> 1 as u64;
    let mut v156: u64 = v155
        ^ 18229987176027783006 as u64 as u64;
    let mut v157: u64 = v154.wrapping_add(v152);
    let mut v158: u64 = v157.wrapping_add(v156);
    let mut v159: u64 = v158
        .wrapping_add(16903980829469830892 as u64 as u64);
    let mut v160: u64 = v159 >> 24 as u64;
    let mut v161: u64 = v159 >> 23 as u64;
    let mut v162: u64 = v160
        ^ 9105708203650318325 as u64 as u64;
    let mut v163: u64 = v161 & 807283982314 as u64 as u64;
    let mut v164: u64 = v162.wrapping_add(v158);
    let mut v165: u64 = v164.wrapping_add(v163);
    let mut v166: u64 = v165
        .wrapping_add(7798272625819512567 as u64 as u64);
    let mut v167: u64 = v166 >> 12 as u64;
    let mut v168: u64 = v166 >> 11 as u64;
    let mut v169: u64 = v167
        ^ 9185627999537986991 as u64 as u64;
    let mut v170: u64 = v168
        & 5576718659091294 as u64 as u64;
    let mut v171: u64 = v169.wrapping_add(v165);
    let mut v172: u64 = v171.wrapping_add(v170);
    let mut v173: u64 = v172
        .wrapping_add(17059388699991077192 as u64 as u64);
    let mut v174: u64 = v173 >> 3 as u64;
    let mut v175: u64 = v173 >> 2 as u64;
    let mut v176: u64 = v174
        ^ 9520752587587584561 as u64 as u64;
    let mut v177: u64 = v175
        & 4016924916961770396 as u64 as u64;
    let mut v178: u64 = v176.wrapping_add(v172);
    let mut v179: u64 = v178.wrapping_sub(v177);
    let mut v180: u64 = v179
        .wrapping_add(11586589760346054244 as u64 as u64);
    let mut v181: u32 = v180 as u32;
    let mut v182: u32 = ((v181 as u64) << 1 as u64)
        as u32;
    let mut v183: u32 = (v182 as u64)
        .wrapping_add(1447436646 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64
        & 1452162698 as u64 as u64) as u32;
    let mut v185: u32 = (v181 as u64)
        .wrapping_add(3597283320 as u64 as u64) as u32;
    let mut v186: u32 = (v185 as u64).wrapping_sub(v184 as u64)
        as u32;
    let mut v187: u32 = (v137 as u64 ^ v186 as u64) as u32;
    let mut v188: u64 = v179
        .wrapping_add(15419175990733343338 as u64 as u64);
    let mut v189: u64 = v188 >> 29 as u64;
    let mut v190: u64 = v188 >> 28 as u64;
    let mut v191: u64 = v189
        ^ 1297744864075879440 as u64 as u64;
    let mut v192: u64 = v190 & 34348652510 as u64 as u64;
    let mut v193: u64 = v191.wrapping_add(v180);
    let mut v194: u64 = v193.wrapping_sub(v192);
    let mut v195: u64 = v194
        .wrapping_add(2534841366311409654 as u64 as u64);
    let mut v196: u64 = v195 >> 12 as u64;
    let mut v197: u64 = v195 >> 11 as u64;
    let mut v198: u64 = v196
        ^ 10413450583444820005 as u64 as u64;
    let mut v199: u64 = v198.wrapping_add(v194);
    let mut v200: u64 = v197
        & 6750709326274484 as u64 as u64;
    let mut v201: u64 = v199.wrapping_sub(v200);
    let mut v202: u64 = v201
        .wrapping_add(10568134856576141265 as u64 as u64);
    let mut v203: u64 = v202 >> 2 as u64;
    let mut v204: u64 = v202 >> 1 as u64;
    let mut v205: u64 = v203
        ^ 7842156656359831663 as u64 as u64;
    let mut v206: u64 = v204
        & 6460941275864887518 as u64 as u64;
    let mut v207: u64 = v201
        .wrapping_add(15320278566460383587 as u64 as u64);
    let mut v208: u64 = v207.wrapping_add(v205);
    let mut v209: u64 = v208.wrapping_add(v206);
    let mut v210: u64 = v209 << 1 as u64;
    let mut v211: u64 = v210
        .wrapping_add(11704887414930955262 as u64 as u64);
    let mut v212: u64 = v211
        & 17489173142805416116 as u64 as u64;
    let mut v213: u64 = v209.wrapping_sub(v212);
    let mut v214: u64 = v213
        .wrapping_add(14597030278868185689 as u64 as u64);
    let mut v215: u64 = v214 >> 29 as u64;
    let mut v216: u64 = v214 >> 28 as u64;
    let mut v217: u64 = v215
        ^ 4375210711819567556 as u64 as u64;
    let mut v218: u64 = v216 & 68431067926 as u64 as u64;
    let mut v219: u64 = v218 ^ 15569598486 as u64 as u64;
    let mut v220: u64 = v214
        ^ 4180285526858070383 as u64 as u64;
    let mut v221: u64 = v220
        .wrapping_add(14071533354106774133 as u64 as u64);
    let mut v222: u64 = v221.wrapping_add(v217);
    let mut v223: u64 = v222.wrapping_add(v219);
    let mut v224: u64 = v223
        ^ 4611685742200485810 as u64 as u64;
    let mut v225: u64 = v223 << 1 as u64;
    let mut v226: u64 = v225
        & 9223371484400971620 as u64 as u64;
    let mut v227: u64 = v226.wrapping_add(v224);
    let mut v228: u64 = v227
        .wrapping_add(13835058331509065806 as u64 as u64);
    let mut v229: u64 = v228 >> 8 as u64;
    let mut v230: u64 = v228 >> 7 as u64;
    let mut v231: u64 = v229
        ^ 1173188343484384852 as u64 as u64;
    let mut v232: u64 = v230
        & 103581510320780118 as u64 as u64;
    let mut v233: u64 = v231.wrapping_add(v227);
    let mut v234: u64 = v233.wrapping_sub(v232);
    let mut v235: u64 = v234
        .wrapping_add(12661869988024680954 as u64 as u64);
    let mut v236: u64 = v235
        & 9223160791656134960 as u64 as u64;
    let mut v237: u64 = v235 >> 1 as u64;
    let mut v238: u64 = v237
        ^ 13835163677881484135 as u64 as u64;
    let mut v239: u64 = v234
        .wrapping_add(17273450383852748435 as u64 as u64);
    let mut v240: u64 = v239.wrapping_sub(v236);
    let mut v241: u64 = v240.wrapping_add(v238);
    let mut v242: u64 = v241 << 1 as u64;
    let mut v243: u64 = v242
        & 4624983917901904470 as u64 as u64;
    let mut v244: u64 = v241.wrapping_sub(v243);
    let mut v245: u64 = v244
        .wrapping_add(2312491958950952235 as u64 as u64);
    let mut v246: u64 = v245 >> 25 as u64;
    let mut v247: u64 = v246
        ^ 612632832624094029 as u64 as u64;
    let mut v248: u64 = v246 << 1 as u64;
    let mut v249: u64 = v248
        & 1099510181804 as u64 as u64;
    let mut v250: u64 = v249
        ^ 18446743380130412919 as u64 as u64;
    let mut v251: u64 = v245
        ^ 11636333621146454505 as u64 as u64;
    let mut v252: u64 = v251
        .wrapping_add(17834111587874830296 as u64 as u64);
    let mut v253: u64 = v252.wrapping_add(v247);
    let mut v254: u64 = v253.wrapping_add(v250);
    let mut v255: u64 = v254
        ^ 8916845623999719423 as u64 as u64;
    let mut v256: u64 = v254 << 1 as u64;
    let mut v257: u64 = v256
        & 17833691247999438846 as u64 as u64;
    let mut v258: u64 = v257.wrapping_add(v255);
    let mut v259: u64 = v258
        .wrapping_add(9529898449709832193 as u64 as u64);
    let mut v260: u64 = v259 >> 15 as u64;
    let mut v261: u64 = v259 >> 14 as u64;
    let mut v262: u64 = v260
        ^ 17851113678694514151 as u64 as u64;
    let mut v263: u64 = v261
        & 1067211316263886 as u64 as u64;
    let mut v264: u64 = v262.wrapping_add(v258);
    let mut v265: u64 = v264.wrapping_add(v263);
    let mut v266: u64 = v265
        .wrapping_add(10125528844724869658 as u64 as u64);
    let mut v267: u64 = v266 >> 7 as u64;
    let mut v268: u64 = v266 >> 6 as u64;
    let mut v269: u32 = v268 as u32;
    let mut v270: u32 = (v269 as u64
        & 3802670612 as u64 as u64) as u32;
    let mut v271: u32 = v267 as u32;
    let mut v272: u32 = (v271 as u64).wrapping_sub(v270 as u64)
        as u32;
    let mut v273: u32 = v265 as u32;
    let mut v274: u32 = (v273 as u64)
        .wrapping_add(1087117850 as u64 as u64) as u32;
    let mut v275: u32 = (v274 as u64
        ^ 1048473963 as u64 as u64) as u32;
    let mut v276: u32 = ((v274 as u64) << 1 as u64)
        as u32;
    let mut v277: u32 = (v276 as u64
        & 2096947926 as u64 as u64) as u32;
    let mut v278: u32 = (v277 as u64).wrapping_add(v275 as u64)
        as u32;
    let mut v279: u32 = (v272 as u64)
        .wrapping_add(1901335306 as u64 as u64) as u32;
    let mut v280: u32 = (v279 as u64
        ^ 2256260224 as u64 as u64) as u32;
    let mut v281: u32 = (v278 as u64).wrapping_add(v280 as u64)
        as u32;
    let mut v282: u32 = ((v279 as u64) << 1 as u64)
        as u32;
    let mut v283: u32 = (v282 as u64
        & 3999252244 as u64 as u64) as u32;
    let mut v284: u32 = (v283 as u64
        ^ 3792184852 as u64 as u64) as u32;
    let mut v285: u32 = (v281 as u64).wrapping_add(v284 as u64)
        as u32;
    let mut v286: u32 = ((v285 as u64) << 1 as u64)
        as u32;
    let mut v287: u32 = (v286 as u64)
        .wrapping_add(2493734422 as u64 as u64) as u32;
    let mut v288: u32 = (v287 as u64
        & 3655553914 as u64 as u64) as u32;
    let mut v289: u32 = (v285 as u64)
        .wrapping_add(927160520 as u64 as u64) as u32;
    let mut v290: u32 = (v289 as u64).wrapping_sub(v288 as u64)
        as u32;
    let mut v291: u32 = (v187 as u64 ^ v290 as u64) as u32;
    let mut v292: u64 = v291 as u64;
    let mut v293: u32 = (v291 as u64
        & 7 as u64 as u64) as u32;
    let mut v294: u32 = (v293 as u64
        ^ 1 as u64 as u64) as u32;
    let mut v295: u32 = ((v291 as u64) << 1 as u64)
        as u32;
    let mut v296: u32 = (v295 as u64
        & 4 as u64 as u64) as u32;
    let mut v297: u32 = (v294 as u64).wrapping_sub(v296 as u64)
        as u32;
    let mut v298: u32 = (v297 as u64)
        .wrapping_add(3474109082 as u64 as u64) as u32;
    let mut v299: u32 = (v298 as u64
        ^ 1602367930 as u64 as u64) as u32;
    let mut v300: u32 = ((v299 as u64) << 1 as u64)
        as u32;
    let mut v301: u32 = (v300 as u64
        & 553649726 as u64 as u64) as u32;
    let mut v302: u32 = (v299 as u64).wrapping_sub(v301 as u64)
        as u32;
    let mut v303: u32 = (v302 as u64)
        .wrapping_add(4293735199 as u64 as u64) as u32;
    let mut v304: u64 = v303 as u64;
    let mut v305: u64 = v7
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v305, v304);
    let mut v307: u8 = ((v303 == 1870508088 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v308: u32 = (v303 as u64
        ^ 1347695307 as u64 as u64) as u32;
    let mut v309: u32 = (v291 as u64
        ^ 3565491889 as u64 as u64) as u32;
    let mut v310: u32 = (v309 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v311: u32 = (v310 as u64
        ^ 5 as u64 as u64) as u32;
    let mut v312: u32 = ((v310 as u64) << 1 as u64)
        as u32;
    let mut v313: u32 = (v312 as u64
        & 2 as u64 as u64) as u32;
    let mut v314: u32 = (v313 as u64).wrapping_add(v311 as u64)
        as u32;
    let mut v315: u32 = (v314 as u64)
        .wrapping_add(3 as u64 as u64) as u32;
    let mut v316: u32 = (v315 as u64
        & 7 as u64 as u64) as u32;
    let mut v317: u32 = (v314 as u64)
        .wrapping_mul(14 as u64 as u64) as u32;
    let mut v318: u32 = (v317 as u64
        & 8 as u64 as u64) as u32;
    let mut v319: u32 = (v316 as u64).wrapping_sub(v318 as u64)
        as u32;
    let mut v320: u32 = (v319 as u64)
        .wrapping_add(793750500 as u64 as u64) as u32;
    let mut v321: u64 = v320 as u64;
    let mut v322: u64 = v308 as u64;
    let mut v323: u32 = (if v307 as i32 != 0 {
        0 as u64
    } else {
        255 as u64
    }) as u32;
    let mut v324: u64 = v7
        .wrapping_add(18446744073709551056 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v324, v321);
    let mut v326: u32 = (v320 as u64
        ^ 793750500 as u64 as u64) as u32;
    let mut v327: u64 = v326 as u64;
    let mut v328: u64 = v7
        .wrapping_add(18446744073709551496 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v328, v327);
    let mut v330: u32 = (v326 as u64
        & 31 as u64 as u64) as u32;
    let mut v331: u32 = ((v323 as u64) << v330) as u32;
    let mut v332: u32 = ((v331 as u64) << 1 as u64)
        as u32;
    let mut v333: u32 = (v332 as u64
        & 154552608 as u64 as u64) as u32;
    let mut v334: u32 = (v331 as u64).wrapping_sub(v333 as u64)
        as u32;
    let mut v335: u32 = (v334 as u64)
        .wrapping_add(77276304 as u64 as u64) as u32;
    let mut v336: u64 = v7
        .wrapping_add(18446744073709551016 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v336, v322);
    let mut v338: u32 = (v335 as u64
        ^ 4217690991 as u64 as u64) as u32;
    let mut v339: u32 = (if v307 as i32 != 0 {
        0 as u64
    } else {
        v338 as u64
    }) as u32;
    let mut v340: u64 = v7
        .wrapping_add(18446744073709550776 as u64 as u64);
    let mut v341: u64 = temari_payload_read_sized::<4>(ctx, v340);
    let mut v342: u64 = v7
        .wrapping_add(18446744073709551200 as u64 as u64);
    let mut v343: u64 = temari_payload_read_sized::<4>(ctx, v342);
    let mut v344: u64 = v341 & 4294967295 as u64 as u64;
    let mut v345: u8 = ((v344 == 3131649206 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v346: u64 = v7
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v347: u64 = temari_payload_read_sized::<4>(ctx, v346);
    let mut v348: u64 = if v345 as i32 != 0 { v347 } else { v343 };
    let mut v349: u64 = v7
        .wrapping_add(18446744073709550680 as u64 as u64);
    let mut v350: u64 = temari_payload_read_sized::<4>(ctx, v349);
    let mut v351: u64 = v350 & 4294967295 as u64 as u64;
    let mut v352: u8 = ((v351 == 4294967295 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v353: u64 = v7
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v354: u64 = temari_payload_read_sized::<4>(ctx, v353);
    let mut v355: u64 = v7
        .wrapping_add(18446744073709550336 as u64 as u64);
    let mut v356: u64 = temari_payload_read_sized::<4>(ctx, v355);
    let mut v357: u64 = if v352 as i32 != 0 { v356 } else { v354 };
    let mut v358: u64 = v357 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v353, v358);
    let mut v360: u64 = v7
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v361: u64 = temari_payload_read_sized::<8>(ctx, v360);
    let mut v362: u64 = v7
        .wrapping_add(18446744073709550928 as u64 as u64);
    let mut v363: u64 = temari_payload_read_sized::<4>(ctx, v362);
    let mut v364: u64 = if v352 as i32 != 0 { v363 } else { v361 };
    let mut v365: u64 = v364 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v360, v365);
    let mut v367: u64 = v7
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v368: u64 = temari_payload_read_sized::<4>(ctx, v367);
    let mut v369: u64 = if v352 as i32 != 0 { v368 } else { v348 };
    let mut v370: u64 = v369 & 4294967295 as u64 as u64;
    let mut v371: u64 = v7
        .wrapping_add(18446744073709550136 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v371, v370);
    let mut v373: u64 = if v352 as i32 != 0 { v348 } else { v368 };
    let mut v374: u64 = v373 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v342, v374);
    let mut v376: u64 = v7
        .wrapping_add(18446744073709550968 as u64 as u64);
    let mut v377: u64 = temari_payload_read_sized::<4>(ctx, v376);
    let mut v378: u64 = v7
        .wrapping_add(18446744073709550304 as u64 as u64);
    let mut v379: u64 = temari_payload_read_sized::<4>(ctx, v378);
    let mut v380: u64 = if v352 as i32 != 0 { v379 } else { v377 };
    let mut v381: u64 = v380 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v376, v381);
    let mut v383: u64 = v7
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v384: u64 = temari_payload_read_sized::<8>(ctx, v383);
    let mut v385: u64 = v7
        .wrapping_add(18446744073709550328 as u64 as u64);
    let mut v386: u64 = temari_payload_read_sized::<4>(ctx, v385);
    let mut v387: u64 = if v352 as i32 != 0 { v386 } else { v384 };
    let mut v388: u64 = v387 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v383, v388);
    let mut v390: u64 = v7
        .wrapping_add(18446744073709550360 as u64 as u64);
    let mut v391: u64 = temari_payload_read_sized::<8>(ctx, v390);
    let mut v392: u64 = v7
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v393: u64 = temari_payload_read_sized::<4>(ctx, v392);
    let mut v394: u64 = if v352 as i32 != 0 { v393 } else { v391 };
    let mut v395: u64 = v394 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v390, v395);
    let mut v397: u64 = v7
        .wrapping_add(18446744073709550528 as u64 as u64);
    let mut v398: u64 = temari_payload_read_sized::<4>(ctx, v397);
    let mut v399: u64 = v7
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v400: u64 = temari_payload_read_sized::<4>(ctx, v399);
    let mut v401: u64 = if v352 as i32 != 0 { v400 } else { v398 };
    let mut v402: u64 = v401 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v397, v402);
    let mut v404: u64 = v7
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v405: u64 = temari_payload_read_sized::<4>(ctx, v404);
    let mut v406: u64 = v7
        .wrapping_add(18446744073709551416 as u64 as u64);
    let mut v407: u64 = temari_payload_read_sized::<4>(ctx, v406);
    let mut v408: u64 = if v352 as i32 != 0 { v407 } else { v405 };
    let mut v409: u64 = v408 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v404, v409);
    let mut v411: u64 = v7
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v412: u64 = temari_payload_read_sized::<8>(ctx, v411);
    let mut v413: u64 = v7
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v414: u64 = temari_payload_read_sized::<4>(ctx, v413);
    let mut v415: u64 = if v352 as i32 != 0 { v414 } else { v412 };
    let mut v416: u64 = v415 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v411, v416);
    let mut v418: u64 = v7
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v419: u64 = temari_payload_read_sized::<4>(ctx, v418);
    let mut v420: u64 = v7
        .wrapping_add(18446744073709550912 as u64 as u64);
    let mut v421: u64 = temari_payload_read_sized::<8>(ctx, v420);
    let mut v422: u64 = if v352 as i32 != 0 { v421 } else { v419 };
    let mut v423: u64 = v422 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v362, v423);
    let mut v425: u64 = if v352 as i32 != 0 { v419 } else { v421 };
    let mut v426: u64 = v425 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v420, v426);
    let mut v428: u64 = v7
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v429: u64 = temari_payload_read_sized::<4>(ctx, v428);
    let mut v430: u64 = v7
        .wrapping_add(18446744073709551352 as u64 as u64);
    let mut v431: u64 = temari_payload_read_sized::<4>(ctx, v430);
    let mut v432: u64 = if v352 as i32 != 0 { v431 } else { v429 };
    let mut v433: u64 = v432 & 4294967295 as u64 as u64;
    let mut v434: u64 = v7
        .wrapping_add(18446744073709550152 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v434, v433);
    let mut v436: u64 = if v352 as i32 != 0 { v429 } else { v431 };
    let mut v437: u64 = v436 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v430, v437);
    let mut v439: u64 = v7
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v440: u64 = temari_payload_read_sized::<8>(ctx, v439);
    let mut v441: u64 = v7
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v442: u64 = temari_payload_read_sized::<4>(ctx, v441);
    let mut v443: u64 = if v352 as i32 != 0 { v442 } else { v440 };
    let mut v444: u64 = v443 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v439, v444);
    let mut v446: u64 = v7
        .wrapping_add(18446744073709551168 as u64 as u64);
    let mut v447: u64 = temari_payload_read_sized::<8>(ctx, v446);
    let mut v448: u64 = v7
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v449: u64 = temari_payload_read_sized::<4>(ctx, v448);
    let mut v450: u64 = v449.wrapping_add(v447);
    let mut v451: u64 = v450 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v446, v451);
    let mut v453: u64 = v7
        .wrapping_add(18446744073709550600 as u64 as u64);
    let mut v454: u64 = temari_payload_read_sized::<4>(ctx, v453);
    let mut v455: u64 = v7
        .wrapping_add(18446744073709550792 as u64 as u64);
    let mut v456: u64 = temari_payload_read_sized::<4>(ctx, v455);
    let mut v457: u64 = v7
        .wrapping_add(18446744073709550568 as u64 as u64);
    let mut v458: u64 = temari_payload_read_sized::<8>(ctx, v457);
    let mut v459: u64 = v458
        .wrapping_add(3229509154 as u64 as u64);
    let mut v460: u64 = v459 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v457, v460);
    let mut v462: u64 = v7
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v463: u64 = temari_payload_read_sized::<8>(ctx, v462);
    let mut v464: u64 = v463 & 4021018602 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v462, v464);
    let mut v466: u64 = v7
        .wrapping_add(18446744073709550728 as u64 as u64);
    let mut v467: u64 = temari_payload_read_sized::<4>(ctx, v466);
    let mut v468: u64 = v7
        .wrapping_add(18446744073709550824 as u64 as u64);
    let mut v469: u64 = temari_payload_read_sized::<1>(ctx, v468);
    let mut v470: u64 = v7
        .wrapping_add(18446744073709550864 as u64 as u64);
    let mut v471: u64 = temari_payload_read_sized::<4>(ctx, v470);
    let mut v472: u64 = v469 & 1 as u64 as u64;
    let mut v473: u8 = ((v472 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v474: u64 = v454 ^ v456;
    let mut v475: u64 = v474 ^ v467;
    let mut v476: u64 = v475 ^ 490674282 as u64 as u64;
    let mut v477: u64 = if v473 as i32 != 0 { v476 } else { v471 };
    let mut v478: u64 = v7
        .wrapping_add(18446744073709551232 as u64 as u64);
    let mut v479: u64 = temari_payload_read_sized::<8>(ctx, v478);
    let mut v480: u64 = v7
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v481: u64 = temari_payload_read_sized::<4>(ctx, v480);
    let mut v482: u64 = v481 ^ v479;
    let mut v483: u64 = v482 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v478, v483);
    let mut v485: u64 = v7
        .wrapping_add(18446744073709550696 as u64 as u64);
    let mut v486: u64 = temari_payload_read_sized::<4>(ctx, v485);
    let mut v487: u64 = v486 & 4294967295 as u64 as u64;
    let mut v488: u8 = ((v487 == 3617452023 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v489: u64 = v7
        .wrapping_add(18446744073709550944 as u64 as u64);
    let mut v490: u64 = temari_payload_read_sized::<8>(ctx, v489);
    let mut v491: u64 = v7
        .wrapping_add(18446744073709551072 as u64 as u64);
    let mut v492: u64 = temari_payload_read_sized::<4>(ctx, v491);
    let mut v493: u64 = if v488 as i32 != 0 { v492 } else { v490 };
    let mut v494: u64 = v493 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v489, v494);
    let mut v496: u64 = v7
        .wrapping_add(18446744073709551040 as u64 as u64);
    let mut v497: u64 = temari_payload_read_sized::<4>(ctx, v496);
    let mut v498: u64 = v7
        .wrapping_add(18446744073709550640 as u64 as u64);
    let mut v499: u64 = temari_payload_read_sized::<4>(ctx, v498);
    let mut v500: u64 = if v488 as i32 != 0 { v499 } else { v497 };
    let mut v501: u64 = v500 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v496, v501);
    let mut v503: u64 = v7
        .wrapping_add(18446744073709550624 as u64 as u64);
    let mut v504: u64 = temari_payload_read_sized::<4>(ctx, v503);
    let mut v505: u64 = v7
        .wrapping_add(18446744073709551392 as u64 as u64);
    let mut v506: u64 = temari_payload_read_sized::<4>(ctx, v505);
    let mut v507: u64 = if v488 as i32 != 0 { v506 } else { v504 };
    let mut v508: u64 = v507 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v503, v508);
    let mut v510: u64 = v7
        .wrapping_add(18446744073709550848 as u64 as u64);
    let mut v511: u64 = temari_payload_read_sized::<4>(ctx, v510);
    let mut v512: u64 = if v488 as i32 != 0 { v477 } else { v511 };
    let mut v513: u64 = v512 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v510, v513);
    let mut v515: u64 = v7
        .wrapping_add(18446744073709550880 as u64 as u64);
    let mut v516: u64 = temari_payload_read_sized::<4>(ctx, v515);
    let mut v517: u64 = v7
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v518: u64 = temari_payload_read_sized::<4>(ctx, v517);
    let mut v519: u64 = if v488 as i32 != 0 { v518 } else { v516 };
    let mut v520: u64 = v519 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v515, v520);
    let mut v522: u64 = v7
        .wrapping_add(18446744073709551224 as u64 as u64);
    let mut v523: u64 = temari_payload_read_sized::<4>(ctx, v522);
    let mut v524: u64 = v7
        .wrapping_add(18446744073709550920 as u64 as u64);
    let mut v525: u64 = temari_payload_read_sized::<4>(ctx, v524);
    let mut v526: u64 = if v488 as i32 != 0 { v525 } else { v523 };
    let mut v527: u64 = v526 & 4294967295 as u64 as u64;
    let mut v528: u64 = v7
        .wrapping_add(18446744073709549960 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v528, v527);
    let mut v530: u64 = if v488 as i32 != 0 { v523 } else { v525 };
    let mut v531: u64 = v530 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v524, v531);
    let mut v533: u64 = v7
        .wrapping_add(18446744073709550464 as u64 as u64);
    let mut v534: u64 = temari_payload_read_sized::<4>(ctx, v533);
    let mut v535: u64 = v7
        .wrapping_add(18446744073709550656 as u64 as u64);
    let mut v536: u64 = temari_payload_read_sized::<4>(ctx, v535);
    let mut v537: u64 = if v488 as i32 != 0 { v536 } else { v534 };
    let mut v538: u64 = v537 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v533, v538);
    let mut v540: u64 = v7
        .wrapping_add(18446744073709550480 as u64 as u64);
    let mut v541: u64 = temari_payload_read_sized::<4>(ctx, v540);
    let mut v542: u64 = v7
        .wrapping_add(18446744073709550704 as u64 as u64);
    let mut v543: u64 = temari_payload_read_sized::<4>(ctx, v542);
    let mut v544: u64 = if v488 as i32 != 0 { v543 } else { v541 };
    let mut v545: u64 = v544 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v540, v545);
    let mut v547: u64 = v7
        .wrapping_add(18446744073709551216 as u64 as u64);
    let mut v548: u64 = temari_payload_read_sized::<4>(ctx, v547);
    let mut v549: u64 = v7
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v550: u64 = temari_payload_read_sized::<4>(ctx, v549);
    let mut v551: u64 = if v488 as i32 != 0 { v550 } else { v548 };
    let mut v552: u64 = v551 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v547, v552);
    let mut v554: u64 = v47
        .wrapping_add(1855538707 as u64 as u64);
    let mut v555: u64 = v554.wrapping_add(v48);
    let mut v556: u32 = v555 as u32;
    let mut v557: u32 = (v556 as u64
        & 2602151520 as u64 as u64) as u32;
    let mut v558: u32 = v48 as u32;
    let mut v559: u32 = (v558 as u64)
        .wrapping_add(2149746547 as u64 as u64) as u32;
    let mut v560: u32 = (v559 as u64).wrapping_sub(v557 as u64)
        as u32;
    let mut v561: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v562: u64 = temari_payload_read_sized::<4>(ctx, v561);
    let mut v563: u32 = v562 as u32;
    let mut v564: u64 = v78 ^ v17;
    let mut v565: u32 = v564 as u32;
    let mut v566: u32 = v138 as u32;
    let mut v567: u32 = ((v566 as u64) << 1 as u64)
        as u32;
    let mut v568: u32 = (v567 as u64)
        .wrapping_add(1883151728 as u64 as u64) as u32;
    let mut v569: u32 = (v568 as u64
        & 3787223820 as u64 as u64) as u32;
    let mut v570: u32 = (v566 as u64)
        .wrapping_add(2835187774 as u64 as u64) as u32;
    let mut v571: u32 = (v570 as u64).wrapping_sub(v569 as u64)
        as u32;
    let mut v572: u32 = v158 as u32;
    let mut v573: u32 = ((v572 as u64) << 1 as u64)
        as u32;
    let mut v574: u32 = (v573 as u64)
        .wrapping_add(3871777808 as u64 as u64) as u32;
    let mut v575: u32 = (v574 as u64
        & 3542588712 as u64 as u64) as u32;
    let mut v576: u32 = (v572 as u64)
        .wrapping_add(1559699612 as u64 as u64) as u32;
    let mut v577: u32 = (v576 as u64).wrapping_sub(v575 as u64)
        as u32;
    let mut v578: u32 = (v577 as u64 ^ v565 as u64) as u32;
    let mut v579: u32 = v214 as u32;
    let mut v580: u32 = (v571 as u64 ^ v560 as u64) as u32;
    let mut v581: u32 = (v580 as u64 ^ v563 as u64) as u32;
    let mut v582: u32 = (v581 as u64 ^ v579 as u64) as u32;
    let mut v583: u64 = v582 as u64;
    let mut v584: u32 = v245 as u32;
    let mut v585: u32 = (v578 as u64 ^ v584 as u64) as u32;
    let mut v586: u64 = v585 as u64;
    let mut v587: u32 = (v582 as u64
        & 254 as u64 as u64) as u32;
    let mut v588: u32 = (v587 as u64
        ^ 218 as u64 as u64) as u32;
    let mut v589: u32 = ((v588 as u64) << 1 as u64)
        as u32;
    let mut v590: u32 = (v589 as u64
        & 468 as u64 as u64) as u32;
    let mut v591: u32 = (v588 as u64)
        .wrapping_add(1722569706 as u64 as u64) as u32;
    let mut v592: u32 = (v591 as u64).wrapping_sub(v590 as u64)
        as u32;
    let mut v593: u32 = (v592 as u64
        ^ 780493794 as u64 as u64) as u32;
    let mut v594: u32 = ((v593 as u64) << 1 as u64)
        as u32;
    let mut v595: u32 = (v594 as u64
        & 1204392 as u64 as u64) as u32;
    let mut v596: u32 = (v593 as u64)
        .wrapping_add(311275604 as u64 as u64) as u32;
    let mut v597: u32 = (v596 as u64).wrapping_sub(v595 as u64)
        as u32;
    let mut v598: u32 = (v597 as u64
        ^ 1520730280 as u64 as u64) as u32;
    let mut v599: u64 = v598 as u64;
    let mut v600: u32 = (v598 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v601: u32 = (v600 as u64
        & 1430323740 as u64 as u64) as u32;
    let mut v602: u64 = v7
        .wrapping_add(18446744073709551272 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v602, v599);
    let mut v604: u32 = (v598 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v605: u32 = (v604 as u64).wrapping_sub(v601 as u64)
        as u32;
    let mut v606: u32 = (v582 as u64
        & 4294967041 as u64 as u64) as u32;
    let mut v607: u32 = (v606 as u64
        ^ 3756615425 as u64 as u64) as u32;
    let mut v608: u32 = ((v607 as u64) << 1 as u64)
        as u32;
    let mut v609: u32 = (v608 as u64
        & 370742274 as u64 as u64) as u32;
    let mut v610: u32 = (v607 as u64)
        .wrapping_add(185371179 as u64 as u64) as u32;
    let mut v611: u32 = (v610 as u64).wrapping_sub(v609 as u64)
        as u32;
    let mut v612: u32 = (v605 as u64)
        .wrapping_add(715161870 as u64 as u64) as u32;
    let mut v613: u64 = v612 as u64;
    let mut v614: u32 = (v612 as u64
        & 1849147584 as u64 as u64) as u32;
    let mut v615: u32 = (v614 as u64
        ^ 3152592703 as u64 as u64) as u32;
    let mut v616: u32 = ((v615 as u64) << 1 as u64)
        as u32;
    let mut v617: u32 = (v616 as u64
        & 208502784 as u64 as u64) as u32;
    let mut v618: u32 = (v617 as u64
        ^ 4251968429 as u64 as u64) as u32;
    let mut v619: u32 = (v615 as u64)
        .wrapping_add(125750826 as u64 as u64) as u32;
    let mut v620: u32 = (v619 as u64).wrapping_add(v618 as u64)
        as u32;
    let mut v621: u32 = (v612 as u64 ^ v620 as u64) as u32;
    let mut v622: u32 = (v621 as u64
        ^ 769543975 as u64 as u64) as u32;
    let mut v623: u32 = (v620 as u64
        ^ 4169216471 as u64 as u64) as u32;
    let mut v624: u32 = (v623 as u64).wrapping_add(v622 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, v549, v292);
    let mut v626: u32 = (v291 as u64
        & 4294967288 as u64 as u64) as u32;
    let mut v627: u32 = (v626 as u64
        ^ 3805370528 as u64 as u64) as u32;
    let mut v628: u32 = ((v627 as u64) << 1 as u64)
        as u32;
    let mut v629: u32 = (v628 as u64
        & 1355967712 as u64 as u64) as u32;
    let mut v630: u32 = (v627 as u64)
        .wrapping_add(677983862 as u64 as u64) as u32;
    let mut v631: u32 = (v630 as u64).wrapping_sub(v629 as u64)
        as u32;
    let mut v632: u32 = (v335 as u64
        & 255 as u64 as u64) as u32;
    let mut v633: u32 = (v632 as u64
        ^ 31 as u64 as u64) as u32;
    let mut v634: u32 = ((v633 as u64) << 1 as u64)
        as u32;
    let mut v635: u32 = (v634 as u64
        & 322 as u64 as u64) as u32;
    let mut v636: u32 = (v633 as u64)
        .wrapping_add(526067105 as u64 as u64) as u32;
    let mut v637: u32 = (v636 as u64).wrapping_sub(v635 as u64)
        as u32;
    let mut v638: u32 = (v637 as u64
        ^ 188285601 as u64 as u64) as u32;
    let mut v639: u32 = ((v638 as u64) << 1 as u64)
        as u32;
    let mut v640: u32 = (v639 as u64
        & 549473920 as u64 as u64) as u32;
    let mut v641: u32 = (v638 as u64)
        .wrapping_add(284714816 as u64 as u64) as u32;
    let mut v642: u32 = (v641 as u64).wrapping_sub(v640 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, v505, v613);
    let mut v644: u32 = (v612 as u64
        ^ 715161870 as u64 as u64) as u32;
    let mut v645: u64 = v644 as u64;
    let mut v646: u64 = v7
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v647: u64 = temari_payload_read_sized::<8>(ctx, v646);
    let mut v648: u32 = v647 as u32;
    let mut v649: u32 = (v648 as u64
        ^ 1952392757 as u64 as u64) as u32;
    temari_payload_write_sized::<4>(ctx, v418, v645);
    let mut v651: u32 = (v644 as u64).wrapping_add(v649 as u64)
        as u32;
    let mut v652: u32 = (v651 as u64
        ^ 4159174647 as u64 as u64) as u32;
    let mut v653: u32 = ((v651 as u64) << 1 as u64)
        as u32;
    let mut v654: u32 = (v653 as u64
        & 4023381998 as u64 as u64) as u32;
    let mut v655: u32 = (v654 as u64).wrapping_add(v652 as u64)
        as u32;
    let mut v656: u32 = (v624 as u64
        ^ 1902439163 as u64 as u64) as u32;
    let mut v657: u32 = (v655 as u64).wrapping_add(v656 as u64)
        as u32;
    let mut v658: u32 = ((v624 as u64) << 1 as u64)
        as u32;
    let mut v659: u32 = (v658 as u64
        & 3804878326 as u64 as u64) as u32;
    let mut v660: u32 = (v657 as u64).wrapping_add(v659 as u64)
        as u32;
    let mut v661: u64 = v660 as u64;
    let mut v662: u32 = (v642 as u64
        ^ 77217999 as u64 as u64) as u32;
    let mut v663: u64 = v662 as u64;
    let mut v664: u32 = (v662 as u64)
        .wrapping_mul(3321888768 as u64 as u64) as u32;
    let mut v665: u32 = (v664 as u64
        & 2617245696 as u64 as u64) as u32;
    let mut v666: u32 = (v662 as u64)
        .wrapping_mul(1660944384 as u64 as u64) as u32;
    let mut v667: u32 = (v666 as u64)
        .wrapping_add(1324746866 as u64 as u64) as u32;
    let mut v668: u32 = (v667 as u64).wrapping_sub(v665 as u64)
        as u32;
    let mut v669: u32 = (v585 as u64
        ^ 469762048 as u64 as u64) as u32;
    let mut v670: u32 = (v668 as u64
        ^ 1324746866 as u64 as u64) as u32;
    let mut v671: u32 = (v670 as u64 & v669 as u64) as u32;
    let mut v672: u32 = (v582 as u64
        ^ 2529975107 as u64 as u64) as u32;
    let mut v673: u64 = v672 as u64;
    let mut v674: u64 = v7
        .wrapping_add(18446744073709550856 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v674, v673);
    let mut v676: u32 = (v339 as u64 & v672 as u64) as u32;
    let mut v677: u32 = ((v676 as u64) << 1 as u64)
        as u32;
    let mut v678: u32 = (v677 as u64
        & 220 as u64 as u64) as u32;
    let mut v679: u32 = (v676 as u64)
        .wrapping_add(238 as u64 as u64) as u32;
    let mut v680: u32 = (v679 as u64).wrapping_sub(v678 as u64)
        as u32;
    let mut v681: u32 = (v680 as u64
        & 255 as u64 as u64) as u32;
    let mut v682: u32 = (v681 as u64
        ^ 119 as u64 as u64) as u32;
    let mut v683: u32 = ((v682 as u64) << 1 as u64)
        as u32;
    let mut v684: u32 = (v683 as u64
        & 134 as u64 as u64) as u32;
    let mut v685: u32 = (v682 as u64)
        .wrapping_add(2153554499 as u64 as u64) as u32;
    let mut v686: u32 = (v685 as u64).wrapping_sub(v684 as u64)
        as u32;
    let mut v687: u32 = (v582 as u64 >> 16 as u64)
        as u32;
    let mut v688: u32 = (v582 as u64 >> 8 as u64)
        as u32;
    let mut v689: u32 = (v687 as u64 ^ v688 as u64) as u32;
    let mut v690: u32 = (v689 as u64 ^ v582 as u64) as u32;
    let mut v691: u32 = (v690 as u64
        & 255 as u64 as u64) as u32;
    let mut v692: u32 = ((v690 as u64) << 1 as u64)
        as u32;
    let mut v693: u32 = (v692 as u64
        & 424 as u64 as u64) as u32;
    let mut v694: u32 = (v691 as u64)
        .wrapping_add(1215090388 as u64 as u64) as u32;
    let mut v695: u32 = (v694 as u64).wrapping_sub(v693 as u64)
        as u32;
    let mut v696: u32 = (v695 as u64
        ^ 3985336 as u64 as u64) as u32;
    let mut v697: u32 = ((v696 as u64) << 1 as u64)
        as u32;
    let mut v698: u32 = (v697 as u64
        & 2157970202 as u64 as u64) as u32;
    let mut v699: u32 = (v696 as u64)
        .wrapping_add(1442518413 as u64 as u64) as u32;
    let mut v700: u32 = (v699 as u64).wrapping_sub(v698 as u64)
        as u32;
    let mut v701: u64 = v7
        .wrapping_add(18446744073709550288 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v701, v583);
    let mut v703: u32 = (v582 as u64 >> 24 as u64)
        as u32;
    let mut v704: u32 = (v585 as u64 >> 16 as u64)
        as u32;
    let mut v705: u32 = (v585 as u64 >> 8 as u64)
        as u32;
    let mut v706: u32 = (v704 as u64 ^ v705 as u64) as u32;
    let mut v707: u32 = (v706 as u64 ^ v585 as u64) as u32;
    let mut v708: u32 = (v707 as u64
        & 255 as u64 as u64) as u32;
    let mut v709: u32 = (v708 as u64
        ^ 15 as u64 as u64) as u32;
    let mut v710: u32 = ((v709 as u64) << 1 as u64)
        as u32;
    let mut v711: u32 = (v710 as u64
        & 414 as u64 as u64) as u32;
    let mut v712: u32 = (v709 as u64)
        .wrapping_add(69962447 as u64 as u64) as u32;
    let mut v713: u32 = (v712 as u64).wrapping_sub(v711 as u64)
        as u32;
    let mut v714: u32 = (v713 as u64
        ^ 4057695 as u64 as u64) as u32;
    let mut v715: u32 = ((v714 as u64) << 1 as u64)
        as u32;
    let mut v716: u32 = (v715 as u64
        & 2130626 as u64 as u64) as u32;
    let mut v717: u32 = (v714 as u64)
        .wrapping_add(2065193313 as u64 as u64) as u32;
    let mut v718: u32 = (v717 as u64).wrapping_sub(v716 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, v392, v586);
    let mut v720: u32 = (v585 as u64 >> 24 as u64)
        as u32;
    let mut v721: u32 = (v703 as u64 ^ v700 as u64) as u32;
    let mut v722: u32 = (v721 as u64
        ^ 497751236 as u64 as u64) as u32;
    let mut v723: u32 = (v722 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v724: u32 = (v722 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v725: u32 = (v724 as u64
        & 1240728450 as u64 as u64) as u32;
    let mut v726: u32 = (v723 as u64).wrapping_sub(v725 as u64)
        as u32;
    let mut v727: u32 = (v720 as u64 ^ v718 as u64) as u32;
    let mut v728: u32 = (v727 as u64
        ^ 2131638730 as u64 as u64) as u32;
    let mut v729: u32 = (v728 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v730: u32 = (v728 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v731: u32 = (v730 as u64
        & 1151139502 as u64 as u64) as u32;
    let mut v732: u32 = (v729 as u64).wrapping_sub(v731 as u64)
        as u32;
    let mut v733: u32 = (v726 as u64)
        .wrapping_add(620364225 as u64 as u64) as u32;
    let mut v734: u32 = (v732 as u64)
        .wrapping_add(575569751 as u64 as u64) as u32;
    let mut v735: u32 = (v734 as u64 ^ v733 as u64) as u32;
    let mut v736: u64 = v735 as u64;
    let mut v737: u64 = v7
        .wrapping_add(18446744073709549992 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v737, v736);
    let mut v739: u32 = (v735 as u64
        ^ 3396907610 as u64 as u64) as u32;
    let mut v740: u32 = (v739 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v741: u32 = (v740 as u64
        ^ 2835346747 as u64 as u64) as u32;
    let mut v742: u32 = (v733 as u64
        ^ 399061746 as u64 as u64) as u32;
    let mut v743: u32 = ((v740 as u64) << 1 as u64)
        as u32;
    let mut v744: u32 = (v743 as u64
        & 1375726198 as u64 as u64) as u32;
    let mut v745: u32 = (v742 as u64)
        .wrapping_add(1459620549 as u64 as u64) as u32;
    let mut v746: u32 = (v745 as u64).wrapping_add(v741 as u64)
        as u32;
    let mut v747: u32 = (v746 as u64).wrapping_add(v744 as u64)
        as u32;
    let mut v748: u32 = ((v747 as u64) << 1 as u64)
        as u32;
    let mut v749: u32 = (v748 as u64
        & 2602236850 as u64 as u64) as u32;
    let mut v750: u32 = (v734 as u64
        ^ 3719397544 as u64 as u64) as u32;
    let mut v751: u32 = ((v750 as u64) << 1 as u64)
        as u32;
    let mut v752: u32 = (v751 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v753: u32 = (v752 as u64
        & 1557758848 as u64 as u64) as u32;
    let mut v754: u32 = (v750 as u64)
        .wrapping_add(778879425 as u64 as u64) as u32;
    let mut v755: u32 = (v754 as u64).wrapping_sub(v753 as u64)
        as u32;
    let mut v756: u32 = (v747 as u64)
        .wrapping_add(1301118425 as u64 as u64) as u32;
    let mut v757: u32 = (v756 as u64).wrapping_sub(v749 as u64)
        as u32;
    let mut v758: u32 = (v755 as u64 ^ v757 as u64) as u32;
    let mut v759: u32 = (v758 as u64 ^ v734 as u64) as u32;
    let mut v760: u32 = (v759 as u64
        ^ 1102037838 as u64 as u64) as u32;
    let mut v761: u32 = (v760 as u64).wrapping_add(v742 as u64)
        as u32;
    let mut v762: u32 = (v761 as u64)
        .wrapping_add(2088247775 as u64 as u64) as u32;
    let mut v763: u64 = v762 as u64;
    temari_payload_write_sized::<8>(ctx, v448, v763);
    let mut v765: u64 = v7
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v766: u64 = temari_payload_read_sized::<8>(ctx, v765);
    let mut v767: u64 = v766
        .wrapping_add(8 as u64 as u64);
    let mut v768: u64 = temari_payload_read_sized::<8>(ctx, v767);
    let mut v769: u64 = v768 << 3 as u64;
    let mut v770: u64 = v769 & 8 as u64 as u64;
    let mut v771: u64 = v770.wrapping_add(v766);
    let mut v772: u64 = temari_payload_read_sized::<4>(ctx, v771);
    let mut v773: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v774: u64 = temari_payload_read_sized::<8>(ctx, v773);
    let mut v775: u64 = v774 << 32 as u64;
    let mut v776: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v777: u64 = (v775 as i64 >> 30 as u64)
        as u64;
    let mut v778: u64 = v776.wrapping_add(v777);
    let mut v779: u64 = temari_payload_read_sized::<4>(ctx, v778);
    let mut v780: u64 = v779 << 32 as u64;
    let mut v781: u64 = (v780 as i64 >> 32 as u64)
        as u64;
    let mut v782: u64 = p1
        .wrapping_add(4206227 as u64 as u64);
    let mut v783: u64 = v782.wrapping_add(v781);
    let mut v784: u64 = v774
        .wrapping_add(1 as u64 as u64);
    let mut v785: u64 = v784 & 4294967295 as u64 as u64;
    let mut v786: u32 = (v611 as u64
        ^ 36274787 as u64 as u64) as u32;
    let mut v787: u64 = v786 as u64;
    let mut v788: u32 = (v631 as u64
        ^ 141049334 as u64 as u64) as u32;
    let mut v789: u64 = v788 as u64;
    let mut v790: u32 = ((v671 as u64) << 1 as u64)
        as u32;
    let mut v791: u64 = v790 as u64;
    let mut v792: u64 = v7
        .wrapping_add(18446744073709551256 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v792, v791);
    let mut v794: u32 = (v671 as u64)
        .wrapping_add(1917459518 as u64 as u64) as u32;
    let mut v795: u64 = v794 as u64;
    temari_payload_write_sized::<8>(ctx, v428, v795);
    let mut v797: u32 = (v686 as u64
        ^ 46965339 as u64 as u64) as u32;
    let mut v798: u64 = v797 as u64;
    temari_payload_write_sized::<8>(ctx, v441, v798);
    let mut v800: u32 = ((v797 as u64) << 1 as u64)
        as u32;
    let mut v801: u32 = (v800 as u64
        & 2097220 as u64 as u64) as u32;
    let mut v802: u64 = v801 as u64;
    temari_payload_write_sized::<4>(ctx, v413, v802);
    let mut v804: u32 = ((v761 as u64) << 1 as u64)
        as u32;
    let mut v805: u64 = v804 as u64;
    temari_payload_write_sized::<4>(ctx, v399, v805);
    let mut v807: u64 = v772 << 3 as u64;
    let mut v808: u64 = v807 & 8 as u64 as u64;
    let mut v809: u64 = v808 ^ 8 as u64 as u64;
    let mut v810: u64 = v809.wrapping_add(v766);
    let mut v811: u64 = temari_payload_read_sized::<4>(ctx, v810);
    let mut v812: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v812, v766);
    let mut v814: u64 = v811 << 3 as u64;
    let mut v815: u64 = v814 & 8 as u64 as u64;
    let mut v816: u64 = v815 ^ 8 as u64 as u64;
    let mut v817: u64 = v816.wrapping_add(v766);
    let mut v818: u64 = temari_payload_read_sized::<4>(ctx, v817);
    let mut v819: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v820: u64 = temari_payload_read_sized::<8>(ctx, v819);
    let mut v821: u64 = v820 & 4294967295 as u64 as u64;
    let mut v822: u64 = v821 ^ 159690647 as u64 as u64;
    let mut v823: u64 = v7
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v824: u64 = temari_payload_read_sized::<8>(ctx, v823);
    let mut v825: u64 = v824 & 4294967295 as u64 as u64;
    let mut v826: u64 = v825 ^ 3532597145 as u64 as u64;
    let mut v827: u64 = v7
        .wrapping_add(18446744073709551080 as u64 as u64);
    let mut v828: u64 = temari_payload_read_sized::<4>(ctx, v827);
    let mut v829: u64 = v828 & 4294967295 as u64 as u64;
    let mut v830: u64 = v829 ^ 3042467654 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v134, v830);
    let mut v832: u64 = v818 & 1 as u64 as u64;
    let mut v833: u64 = v832
        .wrapping_add(2060617513 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v561, v833);
    let mut v835: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v835, v787);
    let mut v837: u32 = ((v786 as u64) << 1 as u64)
        as u32;
    let mut v838: u64 = v837 as u64;
    let mut v839: u64 = v7
        .wrapping_add(18446744073709551312 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v839, v838);
    let mut v841: u64 = v7
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v841, v789);
    let mut v843: u32 = ((v788 as u64) << 1 as u64)
        as u32;
    let mut v844: u64 = v843 as u64;
    temari_payload_write_sized::<4>(ctx, v646, v844);
    let mut v846: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v846, v663);
    let mut v848: u32 = (v662 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v849: u64 = v848 as u64;
    temari_payload_write_sized::<4>(ctx, v406, v849);
    temari_payload_write_sized::<8>(ctx, v498, v661);
    let mut v852: u32 = ((v660 as u64) << 1 as u64)
        as u32;
    let mut v853: u32 = (v852 as u64)
        .wrapping_add(761674268 as u64 as u64) as u32;
    let mut v854: u8 = ((v852 > 3533293027 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v855: u32 = (v852 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v856: u32 = (v853 as u64 & v855 as u64) as u32;
    let mut v857: u8 = ((v853 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v858: u8 = v853 as u8;
    let mut v859: u8 = (v858 as u64 >> 4 as u64)
        as u8;
    let mut v860: u8 = (v859 as u64 ^ v858 as u64) as u8;
    let mut v861: u8 = (v860 as u64 >> 2 as u64)
        as u8;
    let mut v862: u8 = (v861 as u64 ^ v860 as u64) as u8;
    let mut v863: u8 = (v862 as u64 >> 1 as u64)
        as u8;
    let mut v864: u8 = (v863 as u64 ^ v862 as u64) as u8;
    let mut v865: u64 = v853 as u64;
    temari_payload_write_sized::<4>(ctx, v517, v865);
    *p0 = v783;
    *v0 = v766;
    *v1 = v865;
    *v3 = v833;
    *v4 = v774;
    *v5 = v822;
    *v6 = v7;
    *v8 = v9;
    *v10 = v798;
    *v11 = v661;
    *v12 = 1075976524767148823 as u64 as u64;
    *v13 = v826;
    *v14 = v785;
    *v15 = v787;
    *v16 = v789;
    *v18 = 2141581489 as u64 as u64;
    let mut v883: u8 = ((v864 as u64) << 2 as u64)
        as u8;
    let mut v884: u8 = (v883 as u64
        & 4 as u64 as u64) as u8;
    let mut v885: u8 = v854;
    let mut v886: u8 = (v884 as u64 | v885 as u64) as u8;
    let mut v887: u8 = (v886 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v888: u64 = v887 as u64;
    let mut v889: u64 = (if v857 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v890: u32 = (v853 as u64 >> 24 as u64)
        as u32;
    let mut v891: u32 = (v890 as u64
        & 128 as u64 as u64) as u32;
    let mut v892: u64 = v891 as u64;
    let mut v893: u32 = (v856 as u64 >> 20 as u64)
        as u32;
    let mut v894: u32 = (v893 as u64
        & 2048 as u64 as u64) as u32;
    let mut v895: u64 = v894 as u64;
    let mut v896: u64 = v889 | v892;
    let mut v897: u64 = v896 | v895;
    let mut v898: u64 = v897 | v888;
    *v19 = v898;
    *v20 = 2245 as u64 as u64;
    let mut v901: u64 = v783.wrapping_sub(p1);
    return v901;
}
pub(crate) unsafe fn temari_payload_block_403e90(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v25: u64 = v5 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v24, v25);
    let mut v27: u32 = v21 as u32;
    let mut v28: u64 = v21 & 4294967295 as u64 as u64;
    let mut v29: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u8 = ((v31 == 2060617512 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u8 = ((v27 < 2141581489 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = (if v33 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v35: u64 = v28
        .wrapping_add(18446744071567970127 as u64 as u64);
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v36 << 3 as u64;
    let mut v40: u64 = v39.wrapping_add(v38);
    let mut v41: u64 = temari_payload_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        ^ 12080808863958804391 as u64 as u64;
    let mut v43: u64 = v42
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v44: u64 = v42
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v45: u64 = v44
        & 3088835390030296060 as u64 as u64;
    let mut v46: u64 = v34 | v28;
    let mut v47: u64 = v43.wrapping_sub(v45);
    let mut v48: u64 = v47
        .wrapping_add(1544417695015148030 as u64 as u64);
    let mut v49: u64 = v13 ^ v48;
    let mut v50: u64 = v49
        ^ 1877089094806300730 as u64 as u64;
    let mut v51: u64 = v46
        .wrapping_add(18446744071567970127 as u64 as u64);
    let mut v52: u64 = v51.wrapping_add(v50);
    let mut v53: u64 = v52
        ^ 6033817378746093183 as u64 as u64;
    let mut v54: u64 = v52 << 1 as u64;
    let mut v55: u64 = v54
        & 12067634757492186366 as u64 as u64;
    let mut v56: u64 = v55.wrapping_add(v53);
    let mut v57: u64 = v56
        .wrapping_add(12412926694963458433 as u64 as u64);
    let mut v58: u64 = v57 >> 32 as u64;
    let mut v59: u64 = v58
        ^ 2743277182041856144 as u64 as u64;
    let mut v60: u64 = v58 << 1 as u64;
    let mut v61: u64 = v60 & 8454393566 as u64 as u64;
    let mut v62: u64 = v59.wrapping_add(v56);
    let mut v63: u64 = v62.wrapping_sub(v61);
    let mut v64: u64 = v63
        .wrapping_add(9669649512921602289 as u64 as u64);
    let mut v65: u64 = v64 >> 16 as u64;
    let mut v66: u64 = v64 >> 15 as u64;
    let mut v67: u64 = v65
        ^ 77724768170086917 as u64 as u64;
    let mut v68: u64 = v67.wrapping_add(v63);
    let mut v69: u64 = v66
        & 487600757529588 as u64 as u64;
    let mut v70: u64 = v68.wrapping_sub(v69);
    let mut v71: u64 = v70
        .wrapping_add(9591924744751515372 as u64 as u64);
    let mut v72: u64 = v71 >> 8 as u64;
    let mut v73: u64 = v71 >> 7 as u64;
    let mut v74: u64 = v72
        ^ 2306997231229658502 as u64 as u64;
    let mut v75: u64 = v73
        & 141806744043926770 as u64 as u64;
    let mut v76: u64 = v70
        .wrapping_add(7284927513521856870 as u64 as u64);
    let mut v77: u64 = v76.wrapping_add(v74);
    let mut v78: u64 = v77.wrapping_sub(v75);
    let mut v79: u64 = v78 << 1 as u64;
    let mut v80: u64 = v79
        & 13823426094298778416 as u64 as u64;
    let mut v81: u64 = v78.wrapping_sub(v80);
    let mut v82: u64 = v81
        .wrapping_add(6911713047149389208 as u64 as u64);
    let mut v83: u64 = v82 << 1 as u64;
    let mut v84: u64 = v83
        ^ 13823426094298778416 as u64 as u64;
    let mut v85: u64 = v84 << 1 as u64;
    let mut v86: u64 = v85
        & 5056516071277054944 as u64 as u64;
    let mut v87: u64 = v84.wrapping_sub(v86);
    let mut v88: u64 = v87
        .wrapping_add(2528258035638527472 as u64 as u64);
    let mut v89: u64 = v88
        & 10950901053490300392 as u64 as u64;
    let mut v90: u64 = v88 << 1 as u64;
    let mut v91: u64 = v89
        ^ 4390648410432501469 as u64 as u64;
    let mut v92: u64 = v90
        & 3454283424912179792 as u64 as u64;
    let mut v93: u64 = v92
        ^ 441370428766749248 as u64 as u64;
    let mut v94: u64 = v82
        ^ 10671247826003650412 as u64 as u64;
    let mut v95: u64 = v94
        .wrapping_add(13835445909217414339 as u64 as u64);
    let mut v96: u64 = v95.wrapping_add(v91);
    let mut v97: u64 = v96.wrapping_add(v93);
    let mut v98: u64 = v97
        ^ 8986877376426564303 as u64 as u64;
    let mut v99: u64 = v97 << 1 as u64;
    let mut v100: u64 = v99
        & 17973754752853128606 as u64 as u64;
    let mut v101: u64 = v100.wrapping_add(v98);
    let mut v102: u64 = v101 << 1 as u64;
    let mut v103: u64 = v102
        .wrapping_add(70470242 as u64 as u64);
    let mut v104: u64 = v103 & 921306810 as u64 as u64;
    let mut v105: u64 = v101.wrapping_sub(v104);
    let mut v106: u32 = v105 as u32;
    let mut v107: u32 = (v106 as u64)
        .wrapping_add(495888526 as u64 as u64) as u32;
    let mut v108: u64 = v102
        .wrapping_add(11423890374346723402 as u64 as u64);
    let mut v109: u64 = v108
        & 14049919269607797618 as u64 as u64;
    let mut v110: u64 = v101.wrapping_sub(v109);
    let mut v111: u64 = v110
        .wrapping_add(12736904821977260510 as u64 as u64);
    let mut v112: u64 = v48 ^ v111;
    let mut v113: u64 = v112
        ^ 8364156645584216135 as u64 as u64;
    let mut v114: u64 = v51.wrapping_add(v113);
    let mut v115: u64 = v114
        ^ 9184913318995767615 as u64 as u64;
    let mut v116: u64 = v114 << 1 as u64;
    let mut v117: u64 = v116
        & 18369826637991535230 as u64 as u64;
    let mut v118: u64 = v117.wrapping_add(v115);
    let mut v119: u64 = v118
        .wrapping_add(9261830754713784001 as u64 as u64);
    let mut v120: u64 = v119 >> 32 as u64;
    let mut v121: u64 = v120 << 1 as u64;
    let mut v122: u64 = v121 & 8296200888 as u64 as u64;
    let mut v123: u64 = v120
        ^ 9585003885278331555 as u64 as u64;
    let mut v124: u64 = v123.wrapping_add(v118);
    let mut v125: u64 = v124.wrapping_sub(v122);
    let mut v126: u64 = v125
        .wrapping_add(18123570943145004062 as u64 as u64);
    let mut v127: u64 = v126 >> 16 as u64;
    let mut v128: u64 = v126 >> 15 as u64;
    let mut v129: u64 = v127
        ^ 2344708823821348868 as u64 as u64;
    let mut v130: u64 = v129.wrapping_add(v125);
    let mut v131: u64 = v128
        & 518414310252534 as u64 as u64;
    let mut v132: u64 = v130.wrapping_sub(v131);
    let mut v133: u64 = v132
        .wrapping_add(15778862119323655194 as u64 as u64);
    let mut v134: u64 = v133 >> 8 as u64;
    let mut v135: u64 = v133 >> 7 as u64;
    let mut v136: u64 = v134
        ^ 11322236932161014808 as u64 as u64;
    let mut v137: u64 = v136.wrapping_add(v132);
    let mut v138: u64 = v135
        & 125725851663198158 as u64 as u64;
    let mut v139: u64 = v137.wrapping_sub(v138);
    let mut v140: u64 = v139
        .wrapping_add(13566556434814119661 as u64 as u64);
    let mut v141: u64 = v140 << 1 as u64;
    let mut v142: u64 = v141
        .wrapping_add(1862353450 as u64 as u64);
    let mut v143: u32 = v15 as u32;
    let mut v144: u32 = (v107 as u64 ^ v143 as u64) as u32;
    let mut v145: u64 = v142 & 1453163520 as u64 as u64;
    let mut v146: u64 = v141
        .wrapping_add(3681939611677642234 as u64 as u64);
    let mut v147: u64 = v140.wrapping_sub(v145);
    let mut v148: u32 = v147 as u32;
    let mut v149: u32 = (v148 as u64)
        .wrapping_add(584016661 as u64 as u64) as u32;
    let mut v150: u64 = v146
        & 8336319448886586248 as u64 as u64;
    let mut v151: u32 = v139 as u32;
    let mut v152: u32 = (v151 as u64)
        .wrapping_add(3655553026 as u64 as u64) as u32;
    let mut v153: u64 = v140.wrapping_sub(v150);
    let mut v154: u64 = v153
        .wrapping_add(6009129530282114241 as u64 as u64);
    let mut v155: u64 = v48 ^ v154;
    let mut v156: u64 = v155
        ^ 3221930368453889082 as u64 as u64;
    let mut v157: u64 = v51.wrapping_add(v156);
    let mut v158: u64 = v157
        ^ 8475686154178381687 as u64 as u64;
    let mut v159: u64 = v157 << 1 as u64;
    let mut v160: u64 = v159
        & 16951372308356763374 as u64 as u64;
    let mut v161: u64 = v160.wrapping_add(v158);
    let mut v162: u64 = v161
        .wrapping_add(9971057919531169929 as u64 as u64);
    let mut v163: u64 = v162 >> 32 as u64;
    let mut v164: u64 = v163 << 1 as u64;
    let mut v165: u64 = v164 & 7509893076 as u64 as u64;
    let mut v166: u64 = v163
        ^ 13979388782536822805 as u64 as u64;
    let mut v167: u64 = v166.wrapping_add(v161);
    let mut v168: u32 = (v152 as u64
        ^ 3721232325 as u64 as u64) as u32;
    let mut v169: u32 = ((v152 as u64) << 1 as u64)
        as u32;
    let mut v170: u32 = (v169 as u64
        & 3147497354 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64).wrapping_add(v168 as u64)
        as u32;
    let mut v172: u64 = v167.wrapping_sub(v165);
    let mut v173: u32 = ((v171 as u64) << 1 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64)
        .wrapping_add(606242398 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        & 1335644222 as u64 as u64) as u32;
    let mut v176: u64 = v172
        .wrapping_add(14438413210703898740 as u64 as u64);
    let mut v177: u64 = v176 >> 16 as u64;
    let mut v178: u64 = v176 >> 15 as u64;
    let mut v179: u64 = v177
        ^ 11593461848594186249 as u64 as u64;
    let mut v180: u64 = v179.wrapping_add(v172);
    let mut v181: u64 = v178
        & 421934282047468 as u64 as u64;
    let mut v182: u64 = v180.wrapping_sub(v181);
    let mut v183: u64 = v182
        .wrapping_add(2844951362109712491 as u64 as u64);
    let mut v184: u64 = v183 >> 8 as u64;
    let mut v185: u64 = v183 >> 7 as u64;
    let mut v186: u64 = v184
        ^ 6648581344182472722 as u64 as u64;
    let mut v187: u64 = v186.wrapping_add(v182);
    let mut v188: u64 = v185
        & 105549802689650650 as u64 as u64;
    let mut v189: u64 = v187.wrapping_sub(v188);
    let mut v190: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v191: u64 = temari_payload_read_sized::<4>(ctx, v190);
    let mut v192: u64 = v82 ^ v191;
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = (v171 as u64)
        .wrapping_add(3118426958 as u64 as u64) as u32;
    let mut v195: u32 = (v194 as u64).wrapping_sub(v175 as u64)
        as u32;
    let mut v196: u64 = v189
        .wrapping_add(937169565235809540 as u64 as u64);
    let mut v197: u32 = (v149 as u64 ^ v193 as u64) as u32;
    let mut v198: u32 = v189 as u32;
    let mut v199: u32 = (v198 as u64)
        .wrapping_add(226957401 as u64 as u64) as u32;
    let mut v200: u32 = (v144 as u64 ^ v195 as u64) as u32;
    let mut v201: u64 = v200 as u64;
    let mut v202: u32 = (v199 as u64
        ^ 484302445 as u64 as u64) as u32;
    let mut v203: u32 = ((v199 as u64) << 1 as u64)
        as u32;
    let mut v204: u32 = (v203 as u64
        & 968604890 as u64 as u64) as u32;
    let mut v205: u32 = (v204 as u64).wrapping_add(v202 as u64)
        as u32;
    let mut v206: u32 = v196 as u32;
    let mut v207: u32 = ((v206 as u64) << 1 as u64)
        as u32;
    let mut v208: u32 = (v207 as u64)
        .wrapping_add(4004386474 as u64 as u64) as u32;
    let mut v209: u32 = (v208 as u64
        & 2845792538 as u64 as u64) as u32;
    let mut v210: u32 = (v206 as u64)
        .wrapping_add(1277605858 as u64 as u64) as u32;
    let mut v211: u32 = (v210 as u64).wrapping_sub(v209 as u64)
        as u32;
    let mut v212: u32 = (v197 as u64 ^ v211 as u64) as u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u32 = ((v205 as u64) << 1 as u64)
        as u32;
    let mut v215: u32 = (v214 as u64)
        .wrapping_add(2785134862 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64
        & 3005788606 as u64 as u64) as u32;
    let mut v217: u64 = v196 << 1 as u64;
    let mut v218: u64 = v217
        .wrapping_add(890987966294991482 as u64 as u64);
    let mut v219: u64 = v218
        & 2216960964317275016 as u64 as u64;
    let mut v220: u64 = v196.wrapping_sub(v219);
    let mut v221: u32 = (v205 as u64)
        .wrapping_add(2895461734 as u64 as u64) as u32;
    let mut v222: u32 = (v221 as u64).wrapping_sub(v216 as u64)
        as u32;
    let mut v223: u64 = temari_payload_read_sized::<4>(ctx, v24);
    let mut v224: u64 = v111 ^ v223;
    let mut v225: u64 = v21.wrapping_add(1 as u64 as u64);
    let mut v226: u64 = v225 & 4294967295 as u64 as u64;
    let mut v227: u64 = v220
        .wrapping_add(7318581988340368129 as u64 as u64);
    let mut v228: u32 = (v212 as u64
        ^ 4215589653 as u64 as u64) as u32;
    let mut v229: u64 = v228 as u64;
    temari_payload_write_sized::<4>(ctx, v190, v229);
    let mut v231: u64 = v224 ^ v154;
    let mut v232: u64 = v231 ^ v227;
    let mut v233: u64 = v232 & 4294967295 as u64 as u64;
    let mut v234: u64 = v233 ^ 889003449 as u64 as u64;
    let mut v235: u32 = (v200 as u64 ^ v222 as u64) as u32;
    let mut v236: u32 = (v235 as u64
        ^ 1697608605 as u64 as u64) as u32;
    let mut v237: u64 = v236 as u64;
    let mut v238: u32 = (v27 as u64)
        .wrapping_add(4214003321 as u64 as u64) as u32;
    let mut v239: u64 = v238 as u64;
    let mut v240: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v241: u8 = ((v238 > 2060617512 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v242: u8 = ((v241 as u64 ^ v32 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v243: u32 = v240 as u32;
    let mut v244: u8 = ((v238 < v243) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v245: u8 = ((if v242 as i32 != 0 {
        v244 as i32
    } else {
        v32 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v246: u64 = v245 as u64;
    let mut v247: u8 = ((v245 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = (if v245 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v250: u64 = v249 | v248;
    let mut v251: u64 = v250 << 1 as u64;
    let mut v252: u64 = v17.wrapping_add(v248);
    let mut v253: u64 = v252.wrapping_add(v251);
    let mut v254: u64 = v253 & 4294967295 as u64 as u64;
    let mut v255: u64 = v17.wrapping_add(v246);
    let mut v256: u64 = v255 << 32 as u64;
    let mut v257: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v258: u64 = (v256 as i64 >> 30 as u64)
        as u64;
    let mut v259: u64 = v257.wrapping_add(v258);
    let mut v260: u64 = temari_payload_read_sized::<4>(ctx, v259);
    let mut v261: u64 = v260 << 32 as u64;
    let mut v262: u64 = (v261 as i64 >> 32 as u64)
        as u64;
    let mut v263: u64 = p1
        .wrapping_add(4210320 as u64 as u64);
    let mut v264: u64 = v262.wrapping_add(v263);
    let mut v265: u8 = ((v264 < v262) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v266: u64 = (18446744073705341295 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v267: u64 = v266 ^ v262;
    let mut v268: u64 = v264 ^ v262;
    let mut v269: u64 = v268 & v267;
    let mut v270: u8 = ((v264 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v271: u8 = v264 as u8;
    let mut v272: u8 = (v271 as u64 >> 4 as u64)
        as u8;
    let mut v273: u8 = (v272 as u64 ^ v271 as u64) as u8;
    let mut v274: u8 = (v273 as u64 >> 2 as u64)
        as u8;
    let mut v275: u8 = (v274 as u64 ^ v273 as u64) as u8;
    let mut v276: u8 = (v275 as u64 >> 1 as u64)
        as u8;
    let mut v277: u8 = (v276 as u64 ^ v275 as u64) as u8;
    *p0 = v264;
    *v0 = 2216960964317275016 as u64 as u64;
    *v1 = v263;
    *v2 = v248;
    *v3 = v250;
    *v4 = v234;
    *v6 = v7;
    *v8 = v9;
    *v10 = v213;
    *v11 = v201;
    *v12 = v227;
    *v14 = v237;
    *v16 = v254;
    *v18 = v233;
    *v19 = v239;
    *v20 = v226;
    let mut v294: u8 = ((v277 as u64) << 2 as u64)
        as u8;
    let mut v295: u8 = (v294 as u64
        & 4 as u64 as u64) as u8;
    let mut v296: u8 = v265;
    let mut v297: u8 = (v295 as u64 | v296 as u64) as u8;
    let mut v298: u8 = (v297 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v299: u64 = v298 as u64;
    let mut v300: u64 = (if v270 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v301: u64 = v264 >> 56 as u64;
    let mut v302: u64 = v301 & 128 as u64 as u64;
    let mut v303: u64 = v269 >> 52 as u64;
    let mut v304: u64 = v303 & 2048 as u64 as u64;
    let mut v305: u64 = v302 | v300;
    let mut v306: u64 = v305 | v304;
    let mut v307: u64 = v306 | v299;
    *v22 = v307;
    *v23 = 2245 as u64 as u64;
    let mut v310: u64 = v264.wrapping_sub(p1);
    return v310;
}
pub(crate) unsafe fn temari_payload_block_404499(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v19
        .wrapping_add(4294967294 as u64 as u64);
    let mut v28: u64 = v27 & 4294967295 as u64 as u64;
    let mut v29: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v29, v28);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709551312 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32 & 1717919244 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v31, v33);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 & 1931402048 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v35, v37);
    let mut v39: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_mul(16843009 as u64 as u64);
    let mut v42: u64 = v41
        .wrapping_add(1781345007 as u64 as u64);
    let mut v43: u64 = v42 & 4294967295 as u64 as u64;
    let mut v44: u64 = v7
        .wrapping_add(18446744073709551072 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v44, v43);
    let mut v46: u64 = v7
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v47: u64 = temari_payload_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 & 2657370406 as u64 as u64;
    let mut v49: u64 = v7
        .wrapping_add(18446744073709550640 as u64 as u64);
    let mut v50: u64 = temari_payload_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v7
        .wrapping_add(18446744073709551256 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v52 & 3834919036 as u64 as u64;
    let mut v54: u64 = v7
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v55: u64 = temari_payload_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v55.wrapping_sub(v53);
    let mut v57: u64 = v56 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v54, v57);
    let mut v59: u64 = v7
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v60: u64 = temari_payload_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v7
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v62: u64 = temari_payload_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v60
        .wrapping_add(275968034 as u64 as u64);
    let mut v64: u64 = v63.wrapping_sub(v62);
    let mut v65: u64 = v64 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v59, v65);
    let mut v67: u64 = v7
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v68: u64 = temari_payload_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 & 4176495550 as u64 as u64;
    let mut v70: u64 = v7
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v71: u64 = temari_payload_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v71.wrapping_sub(v69);
    let mut v73: u64 = v72 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v70, v73);
    let mut v75: u64 = v7
        .wrapping_add(18446744073709550288 as u64 as u64);
    let mut v76: u64 = temari_payload_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v76 & 4294967295 as u64 as u64;
    let mut v78: u64 = v77 ^ 2329918167 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v46, v78);
    let mut v80: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v81: u64 = temari_payload_read_sized::<8>(ctx, v80);
    let mut v82: u64 = v81
        .wrapping_add(858959766 as u64 as u64);
    let mut v83: u64 = v82 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v80, v83);
    let mut v85: u64 = v7
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v86: u64 = temari_payload_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v86
        .wrapping_add(965701031 as u64 as u64);
    let mut v88: u64 = v87 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v85, v88);
    let mut v90: u64 = v7
        .wrapping_add(18446744073709551416 as u64 as u64);
    let mut v91: u64 = temari_payload_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 & 3562690014 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v90, v92);
    let mut v94: u64 = v50.wrapping_sub(v48);
    let mut v95: u64 = v94
        .wrapping_add(3857005985 as u64 as u64);
    let mut v96: u64 = v95 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v49, v96);
    let mut v98: u64 = v7
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v99: u64 = temari_payload_read_sized::<8>(ctx, v98);
    temari_payload_write_sized::<8>(ctx, v39, v99);
    let mut v101: u64 = v19 << 32 as u64;
    let mut v102: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v103: u64 = (v101 as i64 >> 30 as u64)
        as u64;
    let mut v104: u64 = v102.wrapping_add(v103);
    let mut v105: u64 = temari_payload_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v105 << 32 as u64;
    let mut v107: u64 = (v106 as i64 >> 32 as u64)
        as u64;
    let mut v108: u64 = p1
        .wrapping_add(4211865 as u64 as u64);
    let mut v109: u64 = v108.wrapping_add(v107);
    let mut v110: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v110, 259450288733502 as u64);
    let mut v112: u64 = v5 & 4294967295 as u64 as u64;
    let mut v113: u64 = v109.wrapping_sub(p1);
    *p0 = v109;
    *v0 = v112;
    *v1 = v107;
    *v2 = v69;
    *v3 = 259450288733502 as u64 as u64;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = 4294967296 as u64 as u64;
    *v21 = v22;
    *v23 = v24;
    *v25 = 0 as u64 as u64;
    *v26 = 2245 as u64 as u64;
    return v113;
}
pub(crate) unsafe fn temari_payload_block_4045c0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v25: u64 = v1 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v24, v25);
    let mut v27: u32 = v21 as u32;
    let mut v28: u8 = ((v27 < 2141581489 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v29: u64 = if v28 as i32 != 0 {
        v18
    } else {
        0 as u64
    };
    let mut v30: u64 = v21 & 4294967295 as u64 as u64;
    let mut v31: u64 = v29.wrapping_add(v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v31 << 3 as u64;
    let mut v35: u64 = v34
        .wrapping_add(18446744056576899704 as u64 as u64);
    let mut v36: u64 = v35.wrapping_add(v33);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        ^ 12080808863958804391 as u64 as u64;
    let mut v39: u64 = v38
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v40: u64 = v38
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v41: u64 = v40
        & 6916486968784860532 as u64 as u64;
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42
        .wrapping_add(3458243484392430266 as u64 as u64);
    let mut v44: u64 = v13 ^ v43;
    let mut v45: u64 = v44
        ^ 2349817977865628542 as u64 as u64;
    let mut v46: u64 = v31
        .wrapping_add(18446744071567970127 as u64 as u64);
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = v47
        ^ 8962138921963612670 as u64 as u64;
    let mut v49: u64 = v47 << 1 as u64;
    let mut v50: u64 = v49
        & 17924277843927225340 as u64 as u64;
    let mut v51: u64 = v50.wrapping_add(v48);
    let mut v52: u64 = v51
        .wrapping_add(9484605151745938946 as u64 as u64);
    let mut v53: u64 = v52 >> 32 as u64;
    let mut v54: u64 = v52 >> 31 as u64;
    let mut v55: u64 = v53
        ^ 9657077157960091656 as u64 as u64;
    let mut v56: u64 = v54 & 4269797358 as u64 as u64;
    let mut v57: u64 = v55.wrapping_add(v51);
    let mut v58: u64 = v57.wrapping_sub(v56);
    let mut v59: u64 = v58
        .wrapping_add(18274272067495398906 as u64 as u64);
    let mut v60: u64 = v59 >> 16 as u64;
    let mut v61: u64 = v60
        ^ 12758838481829055038 as u64 as u64;
    let mut v62: u64 = v60 << 1 as u64;
    let mut v63: u64 = v61.wrapping_add(v58);
    let mut v64: u64 = v62
        & 281474976541570 as u64 as u64;
    let mut v65: u64 = v63.wrapping_sub(v64);
    let mut v66: u64 = v65
        .wrapping_add(5515433585666343868 as u64 as u64);
    let mut v67: u64 = v66 >> 8 as u64;
    let mut v68: u64 = v66 >> 7 as u64;
    let mut v69: u64 = v67
        ^ 9804477135983738880 as u64 as u64;
    let mut v70: u64 = v68
        & 134826494424776702 as u64 as u64;
    let mut v71: u64 = v69.wrapping_add(v65);
    let mut v72: u64 = v71.wrapping_sub(v70);
    let mut v73: u64 = v72
        .wrapping_add(17096399700785213287 as u64 as u64);
    let mut v74: u64 = v73 << 1 as u64;
    let mut v75: u64 = v74
        .wrapping_add(193079466 as u64 as u64);
    let mut v76: u64 = v75 & 1814855988 as u64 as u64;
    let mut v77: u32 = v72 as u32;
    let mut v78: u32 = (v77 as u64)
        .wrapping_add(2233910204 as u64 as u64) as u32;
    let mut v79: u64 = v74
        .wrapping_add(16024403752194487418 as u64 as u64);
    let mut v80: u64 = v72
        .wrapping_add(3141338198 as u64 as u64);
    let mut v81: u64 = v80.wrapping_sub(v76);
    let mut v82: u64 = v79
        & 9381397824984803148 as u64 as u64;
    let mut v83: u64 = v73.wrapping_sub(v82);
    let mut v84: u64 = v83
        .wrapping_add(12702900788589645283 as u64 as u64);
    let mut v85: u64 = v43 ^ v84;
    let mut v86: u64 = v85
        ^ 7991237241801189660 as u64 as u64;
    let mut v87: u64 = v46.wrapping_add(v86);
    let mut v88: u64 = v87
        ^ 9133276623843478974 as u64 as u64;
    let mut v89: u64 = v87 << 1 as u64;
    let mut v90: u64 = v89
        & 18266553247686957948 as u64 as u64;
    let mut v91: u64 = v90.wrapping_add(v88);
    let mut v92: u64 = v91
        .wrapping_add(9313467449866072642 as u64 as u64);
    let mut v93: u64 = v92 >> 32 as u64;
    let mut v94: u64 = v92 >> 31 as u64;
    let mut v95: u64 = v93
        ^ 11533896820301582368 as u64 as u64;
    let mut v96: u64 = v94 & 4225064894 as u64 as u64;
    let mut v97: u64 = v95.wrapping_add(v91);
    let mut v98: u64 = v97.wrapping_sub(v96);
    let mut v99: u64 = v98
        .wrapping_add(16226314703274041890 as u64 as u64);
    let mut v100: u64 = v99 >> 16 as u64;
    let mut v101: u64 = v99 >> 15 as u64;
    let mut v102: u64 = v100
        ^ 12997391451913486345 as u64 as u64;
    let mut v103: u64 = v102.wrapping_add(v98);
    let mut v104: u64 = v101
        & 557095308951532 as u64 as u64;
    let mut v105: u64 = v103.wrapping_sub(v104);
    let mut v106: u64 = v105
        .wrapping_add(3228923251360555545 as u64 as u64);
    let mut v107: u64 = v106 >> 8 as u64;
    let mut v108: u64 = v106 >> 7 as u64;
    let mut v109: u64 = v107
        ^ 5192968782130335761 as u64 as u64;
    let mut v110: u64 = v109.wrapping_add(v105);
    let mut v111: u32 = (v78 as u64
        ^ 3203973071 as u64 as u64) as u32;
    let mut v112: u64 = v108
        & 134471165276807132 as u64 as u64;
    let mut v113: u32 = ((v78 as u64) << 1 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 2112978846 as u64 as u64) as u32;
    let mut v115: u32 = (v114 as u64).wrapping_add(v111 as u64)
        as u32;
    let mut v116: u64 = v110.wrapping_sub(v112);
    let mut v117: u64 = v116
        .wrapping_add(17303058175779014774 as u64 as u64);
    let mut v118: u64 = v116
        .wrapping_add(273816474 as u64 as u64);
    let mut v119: u64 = v118.wrapping_add(v117);
    let mut v120: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v121: u64 = temari_payload_read_sized::<4>(ctx, v120);
    let mut v122: u64 = v81 ^ v121;
    let mut v123: u64 = v119 & 1000651092 as u64 as u64;
    let mut v124: u32 = v116 as u32;
    let mut v125: u32 = (v124 as u64)
        .wrapping_add(3888517640 as u64 as u64) as u32;
    let mut v126: u64 = v116
        .wrapping_add(93875890 as u64 as u64);
    let mut v127: u64 = v126.wrapping_sub(v123);
    let mut v128: u64 = v117 << 1 as u64;
    let mut v129: u64 = v128
        .wrapping_add(661417262985715444 as u64 as u64);
    let mut v130: u64 = v129
        & 885671930522277026 as u64 as u64;
    let mut v131: u64 = v117.wrapping_sub(v130);
    let mut v132: u32 = ((v115 as u64) << 1 as u64)
        as u32;
    let mut v133: u32 = (v132 as u64)
        .wrapping_add(567019082 as u64 as u64) as u32;
    let mut v134: u64 = v131
        .wrapping_add(10573377385912195531 as u64 as u64);
    let mut v135: u64 = v43 ^ v134;
    let mut v136: u64 = v135
        ^ 3016113049689739499 as u64 as u64;
    let mut v137: u32 = (v133 as u64
        & 951238736 as u64 as u64) as u32;
    let mut v138: u64 = v46.wrapping_add(v136);
    let mut v139: u64 = v138
        ^ 1422007651825218543 as u64 as u64;
    let mut v140: u64 = v138 << 1 as u64;
    let mut v141: u64 = v140
        & 2844015303650437086 as u64 as u64;
    let mut v142: u64 = v141.wrapping_add(v139);
    let mut v143: u64 = v142
        .wrapping_add(17024736421884333073 as u64 as u64);
    let mut v144: u64 = v143 >> 32 as u64;
    let mut v145: u64 = v144 << 1 as u64;
    let mut v146: u64 = v145 & 8053030614 as u64 as u64;
    let mut v147: u64 = v144
        ^ 12394486716931522708 as u64 as u64;
    let mut v148: u32 = (v115 as u64)
        .wrapping_add(3443483469 as u64 as u64) as u32;
    let mut v149: u32 = (v148 as u64).wrapping_sub(v137 as u64)
        as u32;
    let mut v150: u64 = v147.wrapping_add(v142);
    let mut v151: u32 = (v125 as u64
        ^ 1874272187 as u64 as u64) as u32;
    let mut v152: u32 = ((v125 as u64) << 1 as u64)
        as u32;
    let mut v153: u32 = (v152 as u64
        & 3748544374 as u64 as u64) as u32;
    let mut v154: u32 = (v153 as u64).wrapping_add(v151 as u64)
        as u32;
    let mut v155: u32 = ((v154 as u64) << 1 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64)
        .wrapping_add(5195378 as u64 as u64) as u32;
    let mut v157: u64 = v150.wrapping_sub(v146);
    let mut v158: u64 = v157
        .wrapping_add(4630249704952810365 as u64 as u64);
    let mut v159: u64 = v122 ^ v127;
    let mut v160: u64 = v158 >> 16 as u64;
    let mut v161: u64 = v160
        ^ 145955787768463712 as u64 as u64;
    let mut v162: u64 = v160 << 1 as u64;
    let mut v163: u64 = v161.wrapping_add(v157);
    let mut v164: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v165: u64 = temari_payload_read_sized::<8>(ctx, v164);
    let mut v166: u64 = v162 & v165;
    let mut v167: u64 = v163.wrapping_sub(v166);
    let mut v168: u64 = v167
        .wrapping_add(4484293917184346653 as u64 as u64);
    let mut v169: u32 = (v156 as u64
        & 3637084918 as u64 as u64) as u32;
    let mut v170: u64 = v168 >> 8 as u64;
    let mut v171: u64 = v168 >> 7 as u64;
    let mut v172: u64 = v170
        ^ 9369185976846713283 as u64 as u64;
    let mut v173: u64 = v172.wrapping_add(v167);
    let mut v174: u64 = v171
        & 140717684243692664 as u64 as u64;
    let mut v175: u64 = v173.wrapping_sub(v174);
    let mut v176: u64 = v175
        .wrapping_add(1815169871951725659 as u64 as u64);
    let mut v177: u32 = (v154 as u64).wrapping_sub(v169 as u64)
        as u32;
    let mut v178: u64 = v176 << 1 as u64;
    let mut v179: u64 = v178
        .wrapping_add(1644988414 as u64 as u64);
    let mut v180: u64 = v179 & 1495914440 as u64 as u64;
    let mut v181: u32 = (v177 as u64)
        .wrapping_add(1821140148 as u64 as u64) as u32;
    let mut v182: u64 = v181 as u64;
    let mut v183: u64 = v175
        .wrapping_add(3192370238 as u64 as u64);
    let mut v184: u64 = v183.wrapping_sub(v180);
    let mut v185: u64 = v159 ^ v184;
    let mut v186: u64 = v21.wrapping_add(1 as u64 as u64);
    let mut v187: u64 = v186 & 4294967295 as u64 as u64;
    let mut v188: u64 = v185 & 4294967295 as u64 as u64;
    let mut v189: u64 = v188 ^ 122746836 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v120, v189);
    let mut v191: u32 = (v27 as u64
        & 4294967294 as u64 as u64) as u32;
    let mut v192: u8 = ((v191 == 2141581488 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v193: u8 = ((v192 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v194: u64 = v193 as u64;
    let mut v195: u32 = v175 as u32;
    let mut v196: u32 = (v195 as u64)
        .wrapping_add(2444413018 as u64 as u64) as u32;
    let mut v197: u32 = (v196 as u64
        ^ 4293853135 as u64 as u64) as u32;
    let mut v198: u32 = ((v196 as u64) << 1 as u64)
        as u32;
    let mut v199: u32 = (v198 as u64
        & 4292738974 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64).wrapping_add(v197 as u64)
        as u32;
    let mut v201: u32 = v15 as u32;
    let mut v202: u32 = (v149 as u64 ^ v201 as u64) as u32;
    let mut v203: u32 = ((v200 as u64) << 1 as u64)
        as u32;
    let mut v204: u32 = (v203 as u64)
        .wrapping_add(534742602 as u64 as u64) as u32;
    let mut v205: u32 = (v204 as u64
        & 608547330 as u64 as u64) as u32;
    let mut v206: u64 = v178
        .wrapping_add(1584149216111334350 as u64 as u64);
    let mut v207: u64 = v206
        & 2216960964317275016 as u64 as u64;
    let mut v208: u64 = v176.wrapping_sub(v207);
    let mut v209: u32 = (v200 as u64)
        .wrapping_add(2182257702 as u64 as u64) as u32;
    let mut v210: u32 = (v209 as u64).wrapping_sub(v205 as u64)
        as u32;
    let mut v211: u32 = (v202 as u64 ^ v210 as u64) as u32;
    let mut v212: u32 = (v211 as u64 ^ v181 as u64) as u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u64 = temari_payload_read_sized::<4>(ctx, v24);
    let mut v215: u64 = v84 ^ v214;
    let mut v216: u64 = v215 ^ v134;
    let mut v217: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v218: u64 = temari_payload_read_sized::<8>(ctx, v217);
    let mut v219: u64 = (if v192 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v220: u64 = v219 | v194;
    let mut v221: u64 = v220.wrapping_add(v218);
    let mut v222: u64 = v221 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v217, v222);
    let mut v224: u64 = v192 as u64;
    let mut v225: u64 = v218.wrapping_add(v224);
    let mut v226: u64 = v208
        .wrapping_add(5359319604034845611 as u64 as u64);
    let mut v227: u64 = v216 ^ v226;
    let mut v228: u64 = v227 & 4294967295 as u64 as u64;
    let mut v229: u64 = v228 ^ 197593139 as u64 as u64;
    let mut v230: u64 = v225 << 32 as u64;
    let mut v231: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v232: u64 = (v230 as i64 >> 30 as u64)
        as u64;
    let mut v233: u64 = v231.wrapping_add(v232);
    let mut v234: u64 = temari_payload_read_sized::<4>(ctx, v233);
    let mut v235: u64 = v234 << 32 as u64;
    let mut v236: u64 = (v235 as i64 >> 32 as u64)
        as u64;
    let mut v237: u64 = p1
        .wrapping_add(4212160 as u64 as u64);
    let mut v238: u64 = v236.wrapping_add(v237);
    let mut v239: u32 = (v212 as u64
        ^ 1646229586 as u64 as u64) as u32;
    let mut v240: u8 = ((v212 == 1646229586 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v241: u8 = v239 as u8;
    let mut v242: u8 = (v241 as u64 >> 4 as u64)
        as u8;
    let mut v243: u8 = (v242 as u64 ^ v241 as u64) as u8;
    let mut v244: u8 = (v243 as u64 >> 2 as u64)
        as u8;
    let mut v245: u8 = (v244 as u64 ^ v243 as u64) as u8;
    let mut v246: u8 = (v245 as u64 >> 1 as u64)
        as u8;
    let mut v247: u8 = (v246 as u64 ^ v245 as u64) as u8;
    let mut v248: u64 = v239 as u64;
    *p0 = v176;
    *v0 = v229;
    *v2 = v238;
    *v3 = v237;
    *v4 = v222;
    *v5 = v228;
    *v6 = v7;
    *v8 = v9;
    *v10 = v182;
    *v11 = v187;
    *v12 = v226;
    *v14 = v248;
    *v16 = v213;
    *v17 = 4294967296 as u64 as u64;
    *v19 = v194;
    *v20 = v187;
    let mut v265: u8 = ((v247 as u64) << 2 as u64)
        as u8;
    let mut v266: u8 = (v265 as u64
        & 4 as u64 as u64) as u8;
    let mut v267: u8 = (v266 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v268: u64 = v267 as u64;
    let mut v269: u64 = (if v240 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v270: u32 = (v212 as u64 >> 24 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64
        & 128 as u64 as u64) as u32;
    let mut v272: u64 = v271 as u64;
    let mut v273: u64 = v269 | v272;
    let mut v274: u64 = v273 | v268;
    *v22 = v274;
    *v23 = 2245 as u64 as u64;
    let mut v277: u64 = v238.wrapping_sub(p1);
    return v277;
}
pub(crate) unsafe fn temari_payload_block_404adf(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = *p0;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v0
        .wrapping_add(13118190571036537732 as u64 as u64);
    let mut v24: u64 = v23 >> 24 as u64;
    let mut v25: u64 = v23 >> 23 as u64;
    let mut v26: u64 = v24
        ^ 6917475116674174967 as u64 as u64;
    let mut v27: u64 = v25 & 2129228963822 as u64 as u64;
    let mut v28: u64 = v26.wrapping_add(v0);
    let mut v29: u64 = v28.wrapping_add(v27);
    let mut v30: u64 = v29
        .wrapping_add(6200715454362362765 as u64 as u64);
    let mut v31: u64 = v30 >> 13 as u64;
    let mut v32: u64 = v30 >> 12 as u64;
    let mut v33: u64 = v31
        ^ 14569461462503260199 as u64 as u64;
    let mut v34: u64 = v32
        & 3870263707959216 as u64 as u64;
    let mut v35: u64 = v29
        .wrapping_add(10077998065568654182 as u64 as u64);
    let mut v36: u64 = v35.wrapping_add(v33);
    let mut v37: u64 = v36.wrapping_sub(v34);
    let mut v38: u64 = v37 << 1 as u64;
    let mut v39: u64 = v38
        & 11438892528921633766 as u64 as u64;
    let mut v40: u64 = v37.wrapping_sub(v39);
    let mut v41: u64 = v40
        .wrapping_add(5719446264460816883 as u64 as u64);
    let mut v42: u64 = v41
        ^ 531299493730005491 as u64 as u64;
    let mut v43: u64 = v41 >> 5 as u64;
    let mut v44: u64 = v43
        ^ 178732695764400527 as u64 as u64;
    let mut v45: u64 = v44 & v42;
    let mut v46: u64 = v45 << 1 as u64;
    let mut v47: u64 = v46
        & 525459393724527026 as u64 as u64;
    let mut v48: u64 = v45.wrapping_sub(v47);
    let mut v49: u64 = v48 << 1 as u64;
    let mut v50: u64 = v49
        .wrapping_add(17819281962827231666 as u64 as u64);
    let mut v51: u64 = v50
        ^ 1454790142435854917 as u64 as u64;
    let mut v52: u64 = v50 << 1 as u64;
    let mut v53: u64 = v52
        & 14336500004471797740 as u64 as u64;
    let mut v54: u64 = v53
        ^ 14309369785772499812 as u64 as u64;
    let mut v55: u64 = v41 ^ v43;
    let mut v56: u64 = v55
        ^ 5558975086764476540 as u64 as u64;
    let mut v57: u64 = v56
        .wrapping_add(2055122034618876937 as u64 as u64);
    let mut v58: u64 = v57.wrapping_add(v51);
    let mut v59: u64 = v58.wrapping_add(v54);
    let mut v60: u64 = v59
        ^ 9213238929094522870 as u64 as u64;
    let mut v61: u64 = v59 << 1 as u64;
    let mut v62: u64 = v61
        & 18426477858189045740 as u64 as u64;
    let mut v63: u64 = v62.wrapping_add(v60);
    let mut v64: u64 = v63
        .wrapping_add(3363329500164852138 as u64 as u64);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v65, v63);
    let mut v67: u64 = v64 >> 29 as u64;
    let mut v68: u64 = v67
        ^ 9533069424635946257 as u64 as u64;
    let mut v69: u64 = v67 << 1 as u64;
    let mut v70: u64 = v69 & 50379863516 as u64 as u64;
    let mut v71: u64 = v68.wrapping_add(v63);
    let mut v72: u64 = v71.wrapping_sub(v70);
    let mut v73: u64 = v72
        .wrapping_add(12277004149238457497 as u64 as u64);
    let mut v74: u64 = v73 >> 9 as u64;
    let mut v75: u64 = v73 >> 8 as u64;
    let mut v76: u64 = v74
        ^ 2343143443248709636 as u64 as u64;
    let mut v77: u64 = v76.wrapping_add(v72);
    let mut v78: u64 = v75
        & 69514320005824502 as u64 as u64;
    let mut v79: u64 = v77.wrapping_sub(v78);
    let mut v80: u64 = v79
        .wrapping_add(9933860705989747861 as u64 as u64);
    let mut v81: u64 = v80 >> 4 as u64;
    let mut v82: u64 = v80 >> 3 as u64;
    let mut v83: u64 = v81
        ^ 16014219580921604280 as u64 as u64;
    let mut v84: u64 = v82
        & 2052480042065187184 as u64 as u64;
    let mut v85: u64 = v79
        .wrapping_add(18166472479769347486 as u64 as u64);
    let mut v86: u64 = v85.wrapping_add(v83);
    let mut v87: u64 = v86.wrapping_add(v84);
    let mut v88: u64 = v87 << 1 as u64;
    let mut v89: u64 = v88
        .wrapping_add(6846569511726247038 as u64 as u64);
    let mut v90: u64 = v89
        & 7732697106096954310 as u64 as u64;
    let mut v91: u64 = v87.wrapping_sub(v90);
    let mut v92: u64 = v91
        .wrapping_add(16513005345766376482 as u64 as u64);
    let mut v93: u64 = v92 >> 29 as u64;
    let mut v94: u64 = v92 >> 28 as u64;
    let mut v95: u64 = v93
        ^ 18291122212065384924 as u64 as u64;
    let mut v96: u64 = v94 & 33691620766 as u64 as u64;
    let mut v97: u64 = v96 ^ 18390533126 as u64 as u64;
    let mut v98: u64 = v92
        ^ 14172711901744982015 as u64 as u64;
    let mut v99: u64 = v98
        .wrapping_add(155621869652366641 as u64 as u64);
    let mut v100: u64 = v99.wrapping_add(v95);
    let mut v101: u64 = v100.wrapping_add(v97);
    let mut v102: u64 = v101
        ^ 16536936023865032581 as u64 as u64;
    let mut v103: u64 = v101 << 1 as u64;
    let mut v104: u64 = v103
        & 14627127974020513546 as u64 as u64;
    let mut v105: u64 = v104.wrapping_add(v102);
    let mut v106: u64 = v105
        .wrapping_add(1909808049844519035 as u64 as u64);
    let mut v107: u64 = v106 >> 9 as u64;
    let mut v108: u64 = v106 >> 8 as u64;
    let mut v109: u64 = v107
        ^ 7196189219989478629 as u64 as u64;
    let mut v110: u64 = v108
        & 52917226431297994 as u64 as u64;
    let mut v111: u64 = v109.wrapping_add(v105);
    let mut v112: u64 = v111.wrapping_add(v110);
    let mut v113: u64 = v112
        .wrapping_add(13160362903564592022 as u64 as u64);
    let mut v114: u64 = v113 >> 6 as u64;
    let mut v115: u64 = v113 >> 5 as u64;
    let mut v116: u64 = v114
        ^ 10457934483176628240 as u64 as u64;
    let mut v117: u64 = v115
        & 413178868873412574 as u64 as u64;
    let mut v118: u64 = v116.wrapping_add(v112);
    let mut v119: u64 = v118.wrapping_sub(v117);
    let mut v120: u64 = v119
        .wrapping_add(10626673915901269147 as u64 as u64);
    let mut v121: u64 = v119
        .wrapping_add(18055891356418174369 as u64 as u64);
    let mut v122: u64 = v121 >> 25 as u64;
    let mut v123: u64 = v121 >> 24 as u64;
    let mut v124: u64 = v122
        ^ 14231503225909988608 as u64 as u64;
    let mut v125: u64 = v123 & 478882457086 as u64 as u64;
    let mut v126: u64 = v124.wrapping_add(v120);
    let mut v127: u64 = v126.wrapping_sub(v125);
    let mut v128: u64 = v127
        .wrapping_add(11644458288316468230 as u64 as u64);
    let mut v129: u64 = v128 >> 14 as u64;
    let mut v130: u64 = v128 >> 13 as u64;
    let mut v131: u64 = v129
        ^ 4539346872083857019 as u64 as u64;
    let mut v132: u64 = v131.wrapping_add(v127);
    let mut v133: u64 = v130
        & 1688695202479350 as u64 as u64;
    let mut v134: u64 = v132.wrapping_add(v133);
    let mut v135: u32 = v120 as u32;
    let mut v136: u32 = ((v135 as u64) << 1 as u64)
        as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_add(2648792534 as u64 as u64) as u32;
    let mut v138: u32 = (v137 as u64
        & 2199245248 as u64 as u64) as u32;
    let mut v139: u32 = (v135 as u64)
        .wrapping_add(276535243 as u64 as u64) as u32;
    let mut v140: u32 = (v139 as u64).wrapping_sub(v138 as u64)
        as u32;
    let mut v141: u32 = v2 as u32;
    let mut v142: u32 = (v140 as u64 ^ v141 as u64) as u32;
    let mut v143: u64 = v134
        .wrapping_add(7105111416232611211 as u64 as u64);
    let mut v144: u64 = v143 >> 8 as u64;
    let mut v145: u64 = v143 >> 7 as u64;
    let mut v146: u64 = v144
        ^ 5080113982015015608 as u64 as u64;
    let mut v147: u64 = v146.wrapping_add(v134);
    let mut v148: u64 = v145
        & 71950389355735694 as u64 as u64;
    let mut v149: u64 = v147.wrapping_sub(v148);
    let mut v150: u64 = v149
        .wrapping_add(8199460408134084409 as u64 as u64);
    let mut v151: u64 = v149
        .wrapping_add(13358960228991808887 as u64 as u64);
    let mut v152: u64 = v151 >> 31 as u64;
    let mut v153: u64 = v152
        ^ 18302255874566958975 as u64 as u64;
    let mut v154: u64 = v152 << 1 as u64;
    let mut v155: u64 = v154 & 13685841662 as u64 as u64;
    let mut v156: u64 = v153.wrapping_add(v150);
    let mut v157: u64 = v156.wrapping_add(v155);
    let mut v158: u64 = v157
        .wrapping_add(5303988020000317119 as u64 as u64);
    let mut v159: u64 = v158 >> 13 as u64;
    let mut v160: u64 = v158 >> 12 as u64;
    let mut v161: u64 = v159
        ^ 15707974904381693631 as u64 as u64;
    let mut v162: u64 = v160
        & 3342407854177662 as u64 as u64;
    let mut v163: u64 = v161.wrapping_add(v157);
    let mut v164: u64 = v163.wrapping_add(v162);
    let mut v165: u64 = v164
        .wrapping_add(8042757189328175104 as u64 as u64);
    let mut v166: u64 = v165
        & 8699960210111831806 as u64 as u64;
    let mut v167: u64 = v165 >> 1 as u64;
    let mut v168: u64 = v167
        ^ 13573352141910691711 as u64 as u64;
    let mut v169: u64 = v166.wrapping_add(v164);
    let mut v170: u64 = v169.wrapping_add(v168);
    let mut v171: u64 = v170
        .wrapping_add(6629205142701657445 as u64 as u64);
    let mut v172: u64 = v171 >> 24 as u64;
    let mut v173: u64 = v171 >> 23 as u64;
    let mut v174: u64 = v172
        ^ 3884354162656279807 as u64 as u64;
    let mut v175: u64 = v173
        & 1167121709566 as u64 as u64;
    let mut v176: u64 = v174.wrapping_add(v170);
    let mut v177: u64 = v176.wrapping_add(v175);
    let mut v178: u64 = v177
        .wrapping_add(2744850980045377638 as u64 as u64);
    let mut v179: u64 = v178 >> 12 as u64;
    let mut v180: u64 = v178 >> 11 as u64;
    let mut v181: u64 = v179
        ^ 18443647805479178211 as u64 as u64;
    let mut v182: u64 = v180
        & 2814662793994182 as u64 as u64;
    let mut v183: u64 = v181.wrapping_add(v177);
    let mut v184: u64 = v183.wrapping_add(v182);
    let mut v185: u64 = v184
        .wrapping_add(2747947248275751043 as u64 as u64);
    let mut v186: u64 = v185 >> 3 as u64;
    let mut v187: u64 = v185 >> 2 as u64;
    let mut v188: u64 = v186
        ^ 4613948002959107075 as u64 as u64;
    let mut v189: u64 = v187
        & 4607162049363949560 as u64 as u64;
    let mut v190: u64 = v188.wrapping_add(v184);
    let mut v191: u64 = v190.wrapping_sub(v189);
    let mut v192: u64 = v191
        .wrapping_add(18201157477978802696 as u64 as u64);
    let mut v193: u64 = v191
        .wrapping_add(6014539123646494675 as u64 as u64);
    let mut v194: u64 = v193 >> 29 as u64;
    let mut v195: u64 = v194
        ^ 72550511060582420 as u64 as u64;
    let mut v196: u64 = v194 << 1 as u64;
    let mut v197: u64 = v196 & 15567945686 as u64 as u64;
    let mut v198: u32 = v192 as u32;
    let mut v199: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64)
        .wrapping_add(1161536752 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        & 1786415342 as u64 as u64) as u32;
    let mut v202: u32 = (v198 as u64)
        .wrapping_add(2547717871 as u64 as u64) as u32;
    let mut v203: u32 = (v202 as u64).wrapping_sub(v201 as u64)
        as u32;
    let mut v204: u32 = (v142 as u64 ^ v203 as u64) as u32;
    let mut v205: u64 = v195.wrapping_add(v192);
    let mut v206: u64 = v205.wrapping_sub(v197);
    let mut v207: u64 = v206
        .wrapping_add(6187575208316661175 as u64 as u64);
    let mut v208: u64 = v207 >> 12 as u64;
    let mut v209: u64 = v207 >> 11 as u64;
    let mut v210: u64 = v208
        ^ 3463409415676264784 as u64 as u64;
    let mut v211: u64 = v210.wrapping_add(v206);
    let mut v212: u64 = v209
        & 8724594798034270 as u64 as u64;
    let mut v213: u64 = v211.wrapping_sub(v212);
    let mut v214: u64 = v213
        .wrapping_add(2724165792640396391 as u64 as u64);
    let mut v215: u64 = v214 >> 2 as u64;
    let mut v216: u64 = v214 >> 1 as u64;
    let mut v217: u64 = v215
        ^ 6259927598008827007 as u64 as u64;
    let mut v218: u64 = v216
        & 3296483159162878206 as u64 as u64;
    let mut v219: u64 = v213
        .wrapping_add(11131520015945291694 as u64 as u64);
    let mut v220: u64 = v219.wrapping_add(v217);
    let mut v221: u64 = v220.wrapping_add(v218);
    let mut v222: u64 = v221 << 1 as u64;
    let mut v223: u64 = v222
        .wrapping_add(7558924504791658612 as u64 as u64);
    let mut v224: u64 = v223
        & 15582883967519101698 as u64 as u64;
    let mut v225: u64 = v221.wrapping_sub(v224);
    let mut v226: u64 = v225
        .wrapping_add(11570904236155380155 as u64 as u64);
    let mut v227: u64 = v226 >> 29 as u64;
    let mut v228: u64 = v226 >> 28 as u64;
    let mut v229: u64 = v227
        ^ 17869930269308167727 as u64 as u64;
    let mut v230: u64 = v228 & 67540088318 as u64 as u64;
    let mut v231: u64 = v230 ^ 11568001440 as u64 as u64;
    let mut v232: u64 = v226
        ^ 3420655003151725748 as u64 as u64;
    let mut v233: u64 = v232
        .wrapping_add(576813799204848897 as u64 as u64);
    let mut v234: u64 = v233.wrapping_add(v229);
    let mut v235: u64 = v234.wrapping_add(v231);
    let mut v236: u64 = v235
        ^ 18425835449205366269 as u64 as u64;
    let mut v237: u64 = v235 << 1 as u64;
    let mut v238: u64 = v237
        & 18404926824701180922 as u64 as u64;
    let mut v239: u64 = v238.wrapping_add(v236);
    let mut v240: u64 = v239
        .wrapping_add(20908624504185347 as u64 as u64);
    let mut v241: u64 = v240 >> 8 as u64;
    let mut v242: u64 = v240 >> 7 as u64;
    let mut v243: u64 = v241
        ^ 108596620339188384 as u64 as u64;
    let mut v244: u64 = v242
        & 71037135473334974 as u64 as u64;
    let mut v245: u64 = v243.wrapping_add(v239);
    let mut v246: u64 = v245.wrapping_sub(v244);
    let mut v247: u64 = v246
        .wrapping_add(18359056077874548579 as u64 as u64);
    let mut v248: u64 = v247
        & 16121722141426536262 as u64 as u64;
    let mut v249: u64 = v247 >> 1 as u64;
    let mut v250: u64 = v249
        ^ 10385883002996283484 as u64 as u64;
    let mut v251: u64 = v246
        .wrapping_add(7973173074878265095 as u64 as u64);
    let mut v252: u64 = v251.wrapping_sub(v248);
    let mut v253: u64 = v252.wrapping_add(v250);
    let mut v254: u64 = v253 << 1 as u64;
    let mut v255: u64 = v254
        & 2993572577361132456 as u64 as u64;
    let mut v256: u64 = v253.wrapping_sub(v255);
    let mut v257: u64 = v256
        .wrapping_add(1496786288680566228 as u64 as u64);
    let mut v258: u64 = v257 >> 25 as u64;
    let mut v259: u64 = v257 >> 24 as u64;
    let mut v260: u64 = v258
        ^ 576743628902098859 as u64 as u64;
    let mut v261: u64 = v259 & 992121973342 as u64 as u64;
    let mut v262: u64 = v261
        ^ 18446743503853335977 as u64 as u64;
    let mut v263: u64 = v257
        ^ 10785760308658145558 as u64 as u64;
    let mut v264: u64 = v263
        .wrapping_add(17870000693222962481 as u64 as u64);
    let mut v265: u64 = v264.wrapping_add(v260);
    let mut v266: u64 = v265.wrapping_add(v262);
    let mut v267: u64 = v266
        ^ 2007466545580507103 as u64 as u64;
    let mut v268: u64 = v266 << 1 as u64;
    let mut v269: u64 = v268
        & 4014933091161014206 as u64 as u64;
    let mut v270: u64 = v269.wrapping_add(v267);
    let mut v271: u64 = v270
        .wrapping_add(16439277528129044513 as u64 as u64);
    let mut v272: u64 = v271 >> 15 as u64;
    let mut v273: u64 = v271 >> 14 as u64;
    let mut v274: u64 = v272
        ^ 12482823807837401343 as u64 as u64;
    let mut v275: u64 = v273
        & 1068981253300734 as u64 as u64;
    let mut v276: u64 = v274.wrapping_add(v270);
    let mut v277: u64 = v276.wrapping_add(v275);
    let mut v278: u64 = v277
        .wrapping_add(3956453720291643170 as u64 as u64);
    let mut v279: u64 = v278 >> 7 as u64;
    let mut v280: u64 = v278 >> 6 as u64;
    let mut v281: u32 = v18 as u32;
    let mut v282: u32 = (v281 as u64)
        .wrapping_add(3086921118 as u64 as u64) as u32;
    let mut v283: u32 = v279 as u32;
    let mut v284: u32 = (v282 as u64 ^ v283 as u64) as u32;
    let mut v285: u32 = v277 as u32;
    let mut v286: u32 = (v284 as u64).wrapping_add(v285 as u64)
        as u32;
    let mut v287: u32 = v280 as u32;
    let mut v288: u32 = (v287 as u64
        & 1878874940 as u64 as u64) as u32;
    let mut v289: u32 = (v286 as u64).wrapping_add(v288 as u64)
        as u32;
    let mut v290: u32 = ((v289 as u64) << 1 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64)
        .wrapping_add(8766216 as u64 as u64) as u32;
    let mut v292: u32 = (v291 as u64
        & 512451582 as u64 as u64) as u32;
    let mut v293: u32 = (v289 as u64)
        .wrapping_add(2676528003 as u64 as u64) as u32;
    let mut v294: u32 = (v293 as u64).wrapping_sub(v292 as u64)
        as u32;
    let mut v295: u32 = (v204 as u64 ^ v294 as u64) as u32;
    let mut v296: u64 = v295 as u64;
    let mut v297: u32 = (v295 as u64
        & 7 as u64 as u64) as u32;
    let mut v298: u32 = (v297 as u64
        ^ 4294967290 as u64 as u64) as u32;
    let mut v299: u32 = (v298 as u64)
        .wrapping_add(153682136 as u64 as u64) as u32;
    let mut v300: u32 = (v299 as u64
        ^ 2703426679 as u64 as u64) as u32;
    let mut v301: u32 = ((v300 as u64) << 1 as u64)
        as u32;
    let mut v302: u32 = (v301 as u64
        & 2314 as u64 as u64) as u32;
    let mut v303: u32 = (v300 as u64).wrapping_sub(v302 as u64)
        as u32;
    let mut v304: u32 = (v303 as u64)
        .wrapping_add(3547676101 as u64 as u64) as u32;
    let mut v305: u64 = v304 as u64;
    let mut v306: u32 = (v295 as u64
        ^ 2290948221 as u64 as u64) as u32;
    let mut v307: u32 = (v306 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v308: u32 = (v307 as u64
        ^ 3 as u64 as u64) as u32;
    let mut v309: u32 = ((v306 as u64) << 1 as u64)
        as u32;
    let mut v310: u32 = (v309 as u64)
        .wrapping_add(7 as u64 as u64) as u32;
    let mut v311: u32 = (v310 as u64).wrapping_add(v308 as u64)
        as u32;
    let mut v312: u64 = v8
        .wrapping_add(18446744073709551384 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v312, v305);
    let mut v314: u32 = (v311 as u64
        & 7 as u64 as u64) as u32;
    let mut v315: u64 = v314 as u64;
    let mut v316: u64 = v8
        .wrapping_add(18446744073709551464 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v316, v315);
    let mut v318: u8 = ((v304 == 2071935330 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v319: u32 = (v304 as u64
        ^ 1595147486 as u64 as u64) as u32;
    let mut v320: u64 = v319 as u64;
    let mut v321: u64 = v8
        .wrapping_add(18446744073709550792 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v321, v320);
    let mut v323: u32 = (if v318 as i32 != 0 {
        0 as u64
    } else {
        255 as u64
    }) as u32;
    let mut v324: u32 = ((v323 as u64) << v314) as u32;
    let mut v325: u32 = ((v324 as u64) << 1 as u64)
        as u32;
    let mut v326: u32 = (v325 as u64
        & 46992 as u64 as u64) as u32;
    let mut v327: u32 = (v324 as u64).wrapping_sub(v326 as u64)
        as u32;
    let mut v328: u32 = (v327 as u64)
        .wrapping_add(1854921672 as u64 as u64) as u32;
    let mut v329: u32 = (v328 as u64
        ^ 2440045623 as u64 as u64) as u32;
    let mut v330: u32 = (if v318 as i32 != 0 {
        0 as u64
    } else {
        v329 as u64
    }) as u32;
    let mut v331: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v332: u64 = temari_payload_read_sized::<8>(ctx, v331);
    let mut v333: u64 = v8
        .wrapping_add(18446744073709551312 as u64 as u64);
    let mut v334: u64 = temari_payload_read_sized::<4>(ctx, v333);
    let mut v335: u64 = v332.wrapping_sub(v334);
    let mut v336: u64 = v335 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v331, v336);
    let mut v338: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v339: u64 = temari_payload_read_sized::<8>(ctx, v338);
    let mut v340: u64 = v8
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v341: u64 = temari_payload_read_sized::<4>(ctx, v340);
    let mut v342: u64 = v339.wrapping_sub(v341);
    let mut v343: u64 = v342 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v338, v343);
    let mut v345: u64 = v8
        .wrapping_add(18446744073709551416 as u64 as u64);
    let mut v346: u64 = temari_payload_read_sized::<4>(ctx, v345);
    let mut v347: u64 = v8
        .wrapping_add(18446744073709551072 as u64 as u64);
    let mut v348: u64 = temari_payload_read_sized::<4>(ctx, v347);
    let mut v349: u64 = v348.wrapping_sub(v346);
    let mut v350: u64 = v349 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v347, v350);
    let mut v352: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v353: u32 = v352 as u32;
    let mut v354: u32 = ((v353 as u64) << 1 as u64)
        as u32;
    let mut v355: u32 = (v354 as u64)
        .wrapping_add(17469460 as u64 as u64) as u32;
    let mut v356: u32 = (v355 as u64
        & 1375295884 as u64 as u64) as u32;
    let mut v357: u32 = (v353 as u64)
        .wrapping_add(696382672 as u64 as u64) as u32;
    let mut v358: u32 = (v357 as u64).wrapping_sub(v356 as u64)
        as u32;
    let mut v359: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v360: u64 = temari_payload_read_sized::<4>(ctx, v359);
    let mut v361: u32 = v360 as u32;
    let mut v362: u32 = (v358 as u64 ^ v361 as u64) as u32;
    let mut v363: u64 = v92 ^ v15;
    let mut v364: u32 = v363 as u32;
    let mut v365: u32 = v150 as u32;
    let mut v366: u32 = ((v365 as u64) << 1 as u64)
        as u32;
    let mut v367: u32 = (v366 as u64)
        .wrapping_add(30390068 as u64 as u64) as u32;
    let mut v368: u32 = (v367 as u64
        & 191891588 as u64 as u64) as u32;
    let mut v369: u32 = (v365 as u64)
        .wrapping_add(2527059932 as u64 as u64) as u32;
    let mut v370: u32 = (v369 as u64).wrapping_sub(v368 as u64)
        as u32;
    let mut v371: u32 = (v362 as u64 ^ v370 as u64) as u32;
    let mut v372: u32 = v170 as u32;
    let mut v373: u32 = ((v372 as u64) << 1 as u64)
        as u32;
    let mut v374: u32 = (v373 as u64)
        .wrapping_add(1300259074 as u64 as u64) as u32;
    let mut v375: u32 = (v374 as u64
        & 1232780926 as u64 as u64) as u32;
    let mut v376: u32 = (v372 as u64)
        .wrapping_add(2340261824 as u64 as u64) as u32;
    let mut v377: u32 = (v376 as u64).wrapping_sub(v375 as u64)
        as u32;
    let mut v378: u32 = (v377 as u64 ^ v364 as u64) as u32;
    let mut v379: u32 = v226 as u32;
    let mut v380: u32 = (v371 as u64 ^ v379 as u64) as u32;
    let mut v381: u64 = v380 as u64;
    let mut v382: u32 = v257 as u32;
    let mut v383: u32 = (v378 as u64 ^ v382 as u64) as u32;
    let mut v384: u64 = v383 as u64;
    let mut v385: u32 = (v380 as u64
        & 254 as u64 as u64) as u32;
    let mut v386: u32 = (v385 as u64
        ^ 154 as u64 as u64) as u32;
    let mut v387: u32 = ((v386 as u64) << 1 as u64)
        as u32;
    let mut v388: u32 = (v387 as u64
        & 300 as u64 as u64) as u32;
    let mut v389: u32 = (v386 as u64)
        .wrapping_add(385280151 as u64 as u64) as u32;
    let mut v390: u32 = (v389 as u64).wrapping_sub(v388 as u64)
        as u32;
    let mut v391: u32 = (v390 as u64
        ^ 182909337 as u64 as u64) as u32;
    let mut v392: u32 = ((v391 as u64) << 1 as u64)
        as u32;
    let mut v393: u32 = (v392 as u64
        & 2111860 as u64 as u64) as u32;
    let mut v394: u32 = (v391 as u64)
        .wrapping_add(596753595 as u64 as u64) as u32;
    let mut v395: u32 = (v394 as u64).wrapping_sub(v393 as u64)
        as u32;
    let mut v396: u32 = (v395 as u64
        ^ 1065463135 as u64 as u64) as u32;
    let mut v397: u32 = (v396 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v398: u32 = (v397 as u64
        & 3943879016 as u64 as u64) as u32;
    let mut v399: u32 = (v396 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v400: u32 = (v399 as u64).wrapping_sub(v398 as u64)
        as u32;
    let mut v401: u32 = (v380 as u64
        & 4294967041 as u64 as u64) as u32;
    let mut v402: u32 = (v401 as u64
        ^ 785731072 as u64 as u64) as u32;
    let mut v403: u32 = ((v402 as u64) << 1 as u64)
        as u32;
    let mut v404: u32 = (v403 as u64
        & 48522754 as u64 as u64) as u32;
    let mut v405: u32 = (v402 as u64)
        .wrapping_add(24261473 as u64 as u64) as u32;
    let mut v406: u32 = (v405 as u64).wrapping_sub(v404 as u64)
        as u32;
    let mut v407: u32 = (v406 as u64
        ^ 72022851 as u64 as u64) as u32;
    let mut v408: u32 = ((v407 as u64) << 1 as u64)
        as u32;
    let mut v409: u32 = (v408 as u64
        & 4082595350 as u64 as u64) as u32;
    let mut v410: u32 = (v407 as u64)
        .wrapping_add(2041297803 as u64 as u64) as u32;
    let mut v411: u32 = (v410 as u64).wrapping_sub(v409 as u64)
        as u32;
    let mut v412: u64 = v411 as u64;
    temari_payload_write_sized::<4>(ctx, v65, v412);
    let mut v414: u32 = (v328 as u64
        & 255 as u64 as u64) as u32;
    let mut v415: u32 = (v414 as u64
        ^ 219 as u64 as u64) as u32;
    let mut v416: u32 = ((v415 as u64) << 1 as u64)
        as u32;
    let mut v417: u32 = (v416 as u64
        & 128 as u64 as u64) as u32;
    let mut v418: u32 = (v415 as u64)
        .wrapping_add(519646272 as u64 as u64) as u32;
    let mut v419: u32 = (v418 as u64).wrapping_sub(v417 as u64)
        as u32;
    let mut v420: u32 = (v419 as u64
        ^ 1254696785 as u64 as u64) as u32;
    let mut v421: u32 = ((v420 as u64) << 1 as u64)
        as u32;
    let mut v422: u32 = (v421 as u64
        & 2281704382 as u64 as u64) as u32;
    let mut v423: u32 = (v420 as u64)
        .wrapping_add(1833600479 as u64 as u64) as u32;
    let mut v424: u32 = (v423 as u64).wrapping_sub(v422 as u64)
        as u32;
    let mut v425: u32 = (v424 as u64
        ^ 964333277 as u64 as u64) as u32;
    let mut v426: u64 = v425 as u64;
    let mut v427: u64 = v8
        .wrapping_add(18446744073709551224 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v427, v426);
    let mut v429: u32 = (v425 as u64)
        .wrapping_mul(1107296256 as u64 as u64) as u32;
    let mut v430: u32 = (v429 as u64
        & 3925868544 as u64 as u64) as u32;
    let mut v431: u32 = (v425 as u64)
        .wrapping_mul(553648128 as u64 as u64) as u32;
    let mut v432: u32 = (v431 as u64)
        .wrapping_add(1969385055 as u64 as u64) as u32;
    let mut v433: u32 = (v432 as u64).wrapping_sub(v430 as u64)
        as u32;
    let mut v434: u32 = (v433 as u64
        ^ 1969385055 as u64 as u64) as u32;
    let mut v435: u32 = (v383 as u64
        ^ 1375731712 as u64 as u64) as u32;
    let mut v436: u32 = (v434 as u64 & v435 as u64) as u32;
    let mut v437: u64 = v436 as u64;
    let mut v438: u64 = v8
        .wrapping_add(18446744073709551256 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v438, v437);
    let mut v440: u32 = (v295 as u64
        & 4294967288 as u64 as u64) as u32;
    let mut v441: u32 = (v440 as u64
        ^ 1933291832 as u64 as u64) as u32;
    let mut v442: u32 = ((v441 as u64) << 1 as u64)
        as u32;
    let mut v443: u32 = (v442 as u64
        & 221288880 as u64 as u64) as u32;
    let mut v444: u32 = (v441 as u64)
        .wrapping_add(110644442 as u64 as u64) as u32;
    let mut v445: u32 = (v444 as u64).wrapping_sub(v443 as u64)
        as u32;
    let mut v446: u32 = (v445 as u64
        ^ 43014874 as u64 as u64) as u32;
    let mut v447: u32 = ((v446 as u64) << 1 as u64)
        as u32;
    let mut v448: u32 = (v447 as u64
        & 1797449920 as u64 as u64) as u32;
    let mut v449: u32 = (v446 as u64)
        .wrapping_add(898724960 as u64 as u64) as u32;
    let mut v450: u32 = (v449 as u64).wrapping_sub(v448 as u64)
        as u32;
    let mut v451: u64 = v450 as u64;
    let mut v452: u64 = v8
        .wrapping_add(18446744073709551008 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v452, v451);
    let mut v454: u32 = (v380 as u64
        ^ 732800389 as u64 as u64) as u32;
    let mut v455: u32 = (v330 as u64 & v454 as u64) as u32;
    let mut v456: u32 = ((v455 as u64) << 1 as u64)
        as u32;
    let mut v457: u32 = (v456 as u64
        & 132 as u64 as u64) as u32;
    let mut v458: u32 = (v455 as u64)
        .wrapping_add(194 as u64 as u64) as u32;
    let mut v459: u32 = (v458 as u64).wrapping_sub(v457 as u64)
        as u32;
    let mut v460: u32 = (v459 as u64
        & 255 as u64 as u64) as u32;
    let mut v461: u32 = (v460 as u64
        ^ 189 as u64 as u64) as u32;
    let mut v462: u32 = ((v461 as u64) << 1 as u64)
        as u32;
    let mut v463: u32 = (v462 as u64
        & 434 as u64 as u64) as u32;
    let mut v464: u32 = (v461 as u64)
        .wrapping_add(79009497 as u64 as u64) as u32;
    let mut v465: u32 = (v464 as u64).wrapping_sub(v463 as u64)
        as u32;
    let mut v466: u64 = v465 as u64;
    let mut v467: u64 = v8
        .wrapping_add(18446744073709550736 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v467, v466);
    let mut v469: u32 = (v380 as u64 >> 8 as u64)
        as u32;
    let mut v470: u32 = (v380 as u64 >> 16 as u64)
        as u32;
    let mut v471: u32 = (v469 as u64 ^ v470 as u64) as u32;
    let mut v472: u32 = (v471 as u64 ^ v380 as u64) as u32;
    let mut v473: u32 = (v472 as u64
        & 255 as u64 as u64) as u32;
    let mut v474: u32 = (v473 as u64
        ^ 79 as u64 as u64) as u32;
    let mut v475: u32 = ((v474 as u64) << 1 as u64)
        as u32;
    let mut v476: u32 = (v475 as u64
        & 58 as u64 as u64) as u32;
    let mut v477: u32 = (v474 as u64)
        .wrapping_add(3799946525 as u64 as u64) as u32;
    let mut v478: u32 = (v477 as u64).wrapping_sub(v476 as u64)
        as u32;
    let mut v479: u32 = (v478 as u64
        ^ 1644465549 as u64 as u64) as u32;
    let mut v480: u32 = ((v479 as u64) << 1 as u64)
        as u32;
    let mut v481: u32 = (v480 as u64
        & 6296700 as u64 as u64) as u32;
    let mut v482: u32 = (v479 as u64)
        .wrapping_add(2964638270 as u64 as u64) as u32;
    let mut v483: u32 = (v482 as u64).wrapping_sub(v481 as u64)
        as u32;
    let mut v484: u32 = (v380 as u64 >> 24 as u64)
        as u32;
    let mut v485: u32 = (v484 as u64 ^ v483 as u64) as u32;
    let mut v486: u32 = (v485 as u64
        ^ 818860639 as u64 as u64) as u32;
    let mut v487: u32 = (v486 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v488: u32 = (v486 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v489: u32 = (v488 as u64
        & 2827126782 as u64 as u64) as u32;
    let mut v490: u32 = (v487 as u64).wrapping_sub(v489 as u64)
        as u32;
    let mut v491: u32 = (v383 as u64 >> 8 as u64)
        as u32;
    let mut v492: u32 = (v383 as u64 >> 16 as u64)
        as u32;
    let mut v493: u64 = v8
        .wrapping_add(18446744073709549984 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v493, v384);
    let mut v495: u32 = (v492 as u64 ^ v491 as u64) as u32;
    let mut v496: u32 = (v495 as u64 ^ v383 as u64) as u32;
    let mut v497: u32 = (v496 as u64
        & 255 as u64 as u64) as u32;
    let mut v498: u32 = (v497 as u64
        ^ 129 as u64 as u64) as u32;
    let mut v499: u32 = ((v498 as u64) << 1 as u64)
        as u32;
    let mut v500: u32 = (v499 as u64
        & 490 as u64 as u64) as u32;
    let mut v501: u32 = (v498 as u64)
        .wrapping_add(3878167541 as u64 as u64) as u32;
    let mut v502: u32 = (v501 as u64).wrapping_sub(v500 as u64)
        as u32;
    let mut v503: u32 = (v502 as u64
        ^ 1864369621 as u64 as u64) as u32;
    let mut v504: u32 = ((v503 as u64) << 1 as u64)
        as u32;
    let mut v505: u32 = (v504 as u64
        & 1059446 as u64 as u64) as u32;
    let mut v506: u32 = (v503 as u64)
        .wrapping_add(3062437179 as u64 as u64) as u32;
    let mut v507: u32 = (v506 as u64).wrapping_sub(v505 as u64)
        as u32;
    let mut v508: u32 = (v383 as u64 >> 24 as u64)
        as u32;
    let mut v509: u32 = (v508 as u64 ^ v507 as u64) as u32;
    let mut v510: u32 = (v509 as u64
        ^ 1048654651 as u64 as u64) as u32;
    let mut v511: u32 = (v510 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v512: u32 = (v510 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v513: u32 = (v512 as u64
        & 3777692888 as u64 as u64) as u32;
    let mut v514: u32 = (v511 as u64).wrapping_sub(v513 as u64)
        as u32;
    let mut v515: u32 = ((v304 as u64) << 2 as u64)
        as u32;
    let mut v516: u32 = (v515 as u64
        ^ 3992774024 as u64 as u64) as u32;
    let mut v517: u32 = ((v516 as u64) << 1 as u64)
        as u32;
    let mut v518: u32 = (v517 as u64
        & 1938560864 as u64 as u64) as u32;
    let mut v519: u32 = (v516 as u64)
        .wrapping_add(2043022259 as u64 as u64) as u32;
    let mut v520: u32 = (v519 as u64).wrapping_sub(v518 as u64)
        as u32;
    let mut v521: u64 = v520 as u64;
    let mut v522: u64 = v8
        .wrapping_add(18446744073709550680 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v522, v521);
    let mut v524: u32 = (v396 as u64)
        .wrapping_mul(2155905152 as u64 as u64) as u32;
    let mut v525: u32 = (v396 as u64)
        .wrapping_mul(16843008 as u64 as u64) as u32;
    let mut v526: u32 = (v525 as u64
        & 2337104896 as u64 as u64) as u32;
    let mut v527: u64 = v8
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v528: u64 = temari_payload_read_sized::<8>(ctx, v527);
    let mut v529: u32 = v528 as u32;
    let mut v530: u32 = (v529 as u64
        ^ 2088247775 as u64 as u64) as u32;
    let mut v531: u64 = v530 as u64;
    let mut v532: u32 = (v530 as u64)
        .wrapping_mul(1741139723 as u64 as u64) as u32;
    let mut v533: u32 = (v532 as u64
        ^ 3988651256 as u64 as u64) as u32;
    let mut v534: u32 = (v530 as u64)
        .wrapping_mul(3482279446 as u64 as u64) as u32;
    let mut v535: u32 = (v534 as u64
        & 3682335216 as u64 as u64) as u32;
    let mut v536: u32 = (v535 as u64).wrapping_add(v533 as u64)
        as u32;
    let mut v537: u32 = (v490 as u64)
        .wrapping_add(1413563391 as u64 as u64) as u32;
    let mut v538: u64 = v537 as u64;
    let mut v539: u32 = (v514 as u64)
        .wrapping_add(1888846444 as u64 as u64) as u32;
    let mut v540: u64 = v539 as u64;
    temari_payload_write_sized::<4>(ctx, v333, v540);
    let mut v542: u64 = v8
        .wrapping_add(18446744073709550776 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v542, v538);
    let mut v544: u32 = (v539 as u64 ^ v537 as u64) as u32;
    let mut v545: u64 = v544 as u64;
    let mut v546: u64 = v8
        .wrapping_add(18446744073709549832 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v546, v545);
    let mut v548: u32 = (v544 as u64
        ^ 2624354603 as u64 as u64) as u32;
    let mut v549: u32 = (v548 as u64)
        .wrapping_mul(812687850 as u64 as u64) as u32;
    let mut v550: u32 = (v549 as u64
        & 4022329214 as u64 as u64) as u32;
    let mut v551: u64 = v8
        .wrapping_add(18446744073709550376 as u64 as u64);
    let mut v552: u64 = temari_payload_read_sized::<8>(ctx, v551);
    let mut v553: u32 = v552 as u32;
    let mut v554: u32 = (v553 as u64
        ^ 1952392757 as u64 as u64) as u32;
    let mut v555: u32 = (v548 as u64)
        .wrapping_mul(2553827573 as u64 as u64) as u32;
    let mut v556: u32 = (v555 as u64
        ^ 4158648255 as u64 as u64) as u32;
    let mut v557: u32 = (v554 as u64)
        .wrapping_add(136319041 as u64 as u64) as u32;
    let mut v558: u32 = (v557 as u64).wrapping_add(v550 as u64)
        as u32;
    let mut v559: u32 = (v558 as u64).wrapping_add(v556 as u64)
        as u32;
    let mut v560: u64 = v8
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v561: u64 = temari_payload_read_sized::<4>(ctx, v560);
    let mut v562: u32 = v561 as u32;
    let mut v563: u32 = (v562 as u64)
        .wrapping_mul(2155905152 as u64 as u64) as u32;
    let mut v564: u32 = (v562 as u64)
        .wrapping_mul(16843008 as u64 as u64) as u32;
    let mut v565: u32 = (v564 as u64
        & 1457305856 as u64 as u64) as u32;
    let mut v566: u64 = v531
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v567: u64 = v566 >> 40 as u64;
    let mut v568: u32 = v567 as u32;
    let mut v569: u64 = v8
        .wrapping_add(18446744073709550840 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v569, v531);
    let mut v571: u32 = (v568 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v572: u32 = (v571 as u64).wrapping_add(v530 as u64)
        as u32;
    let mut v573: u64 = v8
        .wrapping_add(18446744073709551056 as u64 as u64);
    let mut v574: u64 = temari_payload_read_sized::<4>(ctx, v573);
    let mut v575: u32 = v574 as u32;
    let mut v576: u32 = ((v575 as u64) << 5 as u64)
        as u32;
    let mut v577: u32 = (v576 as u64
        ^ 3925179520 as u64 as u64) as u32;
    let mut v578: u32 = ((v577 as u64) << 1 as u64)
        as u32;
    let mut v579: u32 = (v578 as u64
        & 3219133376 as u64 as u64) as u32;
    let mut v580: u32 = (v577 as u64)
        .wrapping_add(1609566709 as u64 as u64) as u32;
    let mut v581: u32 = (v580 as u64).wrapping_sub(v579 as u64)
        as u32;
    let mut v582: u64 = v581 as u64;
    let mut v583: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v583, v582);
    let mut v585: u32 = (v572 as u64
        ^ 4015959500 as u64 as u64) as u32;
    let mut v586: u32 = ((v572 as u64) << 1 as u64)
        as u32;
    let mut v587: u32 = (v586 as u64
        & 920 as u64 as u64) as u32;
    let mut v588: u32 = (v585 as u64)
        .wrapping_add(279007796 as u64 as u64) as u32;
    let mut v589: u32 = (v588 as u64).wrapping_add(v587 as u64)
        as u32;
    let mut v590: u64 = v589 as u64;
    let mut v591: u64 = v8
        .wrapping_add(18446744073709550936 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v591, v590);
    let mut v593: u64 = v548 as u64;
    let mut v594: u64 = v593
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v595: u64 = v594 >> 40 as u64;
    let mut v596: u32 = v595 as u32;
    let mut v597: u32 = (v596 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v598: u32 = (v597 as u64).wrapping_add(v548 as u64)
        as u32;
    let mut v599: u32 = (v563 as u64)
        .wrapping_add(728652995 as u64 as u64) as u32;
    let mut v600: u32 = (v599 as u64).wrapping_sub(v565 as u64)
        as u32;
    let mut v601: u64 = v8
        .wrapping_add(18446744073709550648 as u64 as u64);
    let mut v602: u64 = temari_payload_read_sized::<4>(ctx, v601);
    let mut v603: u32 = v602 as u32;
    let mut v604: u32 = (v600 as u64 ^ v603 as u64) as u32;
    let mut v605: u32 = (v524 as u64)
        .wrapping_add(1168552540 as u64 as u64) as u32;
    let mut v606: u32 = (v605 as u64).wrapping_sub(v526 as u64)
        as u32;
    let mut v607: u32 = (v604 as u64 ^ v606 as u64) as u32;
    let mut v608: u64 = v607 as u64;
    let mut v609: u64 = v8
        .wrapping_add(18446744073709550160 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v609, v608);
    let mut v611: u32 = (v598 as u64
        ^ 3137068991 as u64 as u64) as u32;
    let mut v612: u32 = ((v598 as u64) << 1 as u64)
        as u32;
    let mut v613: u32 = (v612 as u64
        & 894 as u64 as u64) as u32;
    let mut v614: u32 = (v611 as u64)
        .wrapping_add(1157898305 as u64 as u64) as u32;
    let mut v615: u32 = (v614 as u64).wrapping_add(v613 as u64)
        as u32;
    let mut v616: u64 = v615 as u64;
    let mut v617: u64 = v8
        .wrapping_add(18446744073709550864 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v617, v616);
    let mut v619: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v620: u64 = temari_payload_read_sized::<8>(ctx, v619);
    let mut v621: u64 = v620 << 2 as u64;
    let mut v622: u64 = v621 & 4294967292 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v560, v622);
    let mut v624: u32 = v620 as u32;
    let mut v625: u32 = (v624 as u64
        ^ 1870508088 as u64 as u64) as u32;
    let mut v626: u64 = v625 as u64;
    temari_payload_write_sized::<8>(ctx, v619, v626);
    let mut v628: u32 = (v625 as u64)
        .wrapping_mul(2199680026 as u64 as u64) as u32;
    let mut v629: u32 = (v628 as u64
        & 4182507518 as u64 as u64) as u32;
    let mut v630: u32 = (v536 as u64).wrapping_add(v629 as u64)
        as u32;
    let mut v631: u32 = (v625 as u64)
        .wrapping_mul(3247323661 as u64 as u64) as u32;
    let mut v632: u32 = (v631 as u64
        ^ 4238737407 as u64 as u64) as u32;
    let mut v633: u32 = (v630 as u64).wrapping_add(v632 as u64)
        as u32;
    let mut v634: u32 = (v559 as u64
        ^ 1876948087 as u64 as u64) as u32;
    let mut v635: u32 = (v400 as u64)
        .wrapping_add(1971939508 as u64 as u64) as u32;
    let mut v636: u64 = v635 as u64;
    let mut v637: u64 = v8
        .wrapping_add(18446744073709550808 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v637, v636);
    let mut v639: u64 = v8
        .wrapping_add(18446744073709550688 as u64 as u64);
    let mut v640: u64 = temari_payload_read_sized::<8>(ctx, v639);
    let mut v641: u32 = v640 as u32;
    let mut v642: u32 = (v641 as u64
        ^ 1403213315 as u64 as u64) as u32;
    let mut v643: u32 = (v635 as u64
        ^ 1971939508 as u64 as u64) as u32;
    let mut v644: u64 = v643 as u64;
    temari_payload_write_sized::<4>(ctx, v345, v644);
    let mut v646: u32 = (v643 as u64).wrapping_add(v642 as u64)
        as u32;
    let mut v647: u32 = (v646 as u64
        ^ 4267948927 as u64 as u64) as u32;
    let mut v648: u64 = v8
        .wrapping_add(18446744073709551392 as u64 as u64);
    let mut v649: u64 = temari_payload_read_sized::<8>(ctx, v648);
    let mut v650: u32 = v649 as u32;
    let mut v651: u32 = (v650 as u64
        ^ 3579805425 as u64 as u64) as u32;
    let mut v652: u32 = (v647 as u64).wrapping_add(v651 as u64)
        as u32;
    let mut v653: u32 = ((v646 as u64) << 1 as u64)
        as u32;
    let mut v654: u32 = (v653 as u64
        & 4240930558 as u64 as u64) as u32;
    let mut v655: u32 = (v652 as u64).wrapping_add(v654 as u64)
        as u32;
    let mut v656: u64 = v655 as u64;
    let mut v657: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v657, v656);
    let mut v659: u32 = (v655 as u64)
        .wrapping_add(91191319 as u64 as u64) as u32;
    let mut v660: u64 = v659 as u64;
    temari_payload_write_sized::<4>(ctx, v601, v660);
    let mut v662: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v663: u64 = temari_payload_read_sized::<8>(ctx, v662);
    let mut v664: u64 = v663 << 32 as u64;
    let mut v665: u64 = v664
        .wrapping_add(18446699947215552512 as u64 as u64);
    let mut v666: u64 = p1
        .wrapping_add(6880032 as u64 as u64);
    let mut v667: u64 = (v665 as i64 >> 29 as u64)
        as u64;
    let mut v668: u64 = v667.wrapping_add(v666);
    let mut v669: u64 = temari_payload_read_sized::<8>(ctx, v668);
    let mut v670: u64 = v8
        .wrapping_add(18446744073709551496 as u64 as u64);
    let mut v671: u64 = temari_payload_read_sized::<4>(ctx, v670);
    let mut v672: u64 = v669
        .wrapping_add(18446744073082316333 as u64 as u64);
    let mut v673: u64 = v671 << 2 as u64;
    let mut v674: u64 = v673 & 17179869180 as u64 as u64;
    let mut v675: u64 = v674.wrapping_add(v672);
    let mut v676: u64 = temari_payload_read_sized::<4>(ctx, v675);
    let mut v677: u32 = v676 as u32;
    let mut v678: u32 = (v677 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v679: u32 = (v677 as u64)
        .wrapping_mul(1965282366 as u64 as u64) as u32;
    let mut v680: u32 = (v679 as u64)
        .wrapping_add(2002899272 as u64 as u64) as u32;
    let mut v681: u32 = (v680 as u64
        & 2948798404 as u64 as u64) as u32;
    let mut v682: u64 = v590 << 2 as u64;
    let mut v683: u64 = v672.wrapping_add(v682);
    let mut v684: u64 = temari_payload_read_sized::<4>(ctx, v683);
    let mut v685: u64 = v8
        .wrapping_add(18446744073709550888 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v685, v669);
    let mut v687: u32 = v684 as u32;
    let mut v688: u32 = (v687 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v689: u32 = (v687 as u64)
        .wrapping_mul(354669630 as u64 as u64) as u32;
    let mut v690: u32 = (v689 as u64)
        .wrapping_add(392286536 as u64 as u64) as u32;
    let mut v691: u32 = (v690 as u64
        & 483350988 as u64 as u64) as u32;
    let mut v692: u64 = v664
        .wrapping_add(18446703645182394368 as u64 as u64);
    let mut v693: u64 = (v692 as i64 >> 29 as u64)
        as u64;
    let mut v694: u64 = v693.wrapping_add(v666);
    let mut v695: u64 = temari_payload_read_sized::<8>(ctx, v694);
    temari_payload_write_sized::<8>(ctx, v359, v695);
    let mut v697: u64 = temari_payload_read_sized::<8>(ctx, v316);
    let mut v698: u64 = v695
        .wrapping_add(18446744072492188818 as u64 as u64);
    let mut v699: u64 = v697 << 2 as u64;
    let mut v700: u64 = v698.wrapping_add(v699);
    let mut v701: u64 = temari_payload_read_sized::<4>(ctx, v700);
    let mut v702: u32 = v701 as u32;
    let mut v703: u32 = ((v702 as u64) << 1 as u64)
        as u32;
    let mut v704: u32 = (v702 as u64
        ^ 1245377279 as u64 as u64) as u32;
    let mut v705: u64 = v8
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v706: u64 = temari_payload_read_sized::<8>(ctx, v705);
    let mut v707: u32 = v706 as u32;
    let mut v708: u32 = (v707 as u64
        ^ 1308763680 as u64 as u64) as u32;
    let mut v709: u32 = (v708 as u64).wrapping_add(v704 as u64)
        as u32;
    let mut v710: u32 = ((v559 as u64) << 1 as u64)
        as u32;
    let mut v711: u32 = (v710 as u64
        & 3753896174 as u64 as u64) as u32;
    let mut v712: u64 = temari_payload_read_sized::<8>(ctx, v312);
    let mut v713: u32 = v712 as u32;
    let mut v714: u32 = (v713 as u64
        ^ 2071935330 as u64 as u64) as u32;
    let mut v715: u64 = v714 as u64;
    let mut v716: u32 = (v714 as u64)
        .wrapping_mul(2095287270 as u64 as u64) as u32;
    let mut v717: u32 = (v716 as u64
        & 4143918926 as u64 as u64) as u32;
    let mut v718: u32 = (v714 as u64)
        .wrapping_mul(1047643635 as u64 as u64) as u32;
    let mut v719: u32 = (v718 as u64
        ^ 4219443111 as u64 as u64) as u32;
    let mut v720: u32 = (v633 as u64).wrapping_add(v717 as u64)
        as u32;
    let mut v721: u32 = (v720 as u64).wrapping_add(v719 as u64)
        as u32;
    let mut v722: u32 = (v721 as u64).wrapping_add(v634 as u64)
        as u32;
    let mut v723: u32 = (v722 as u64).wrapping_add(v711 as u64)
        as u32;
    let mut v724: u64 = v723 as u64;
    let mut v725: u64 = v8
        .wrapping_add(18446744073709551064 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v725, v724);
    let mut v727: u32 = (v678 as u64)
        .wrapping_add(2475848838 as u64 as u64) as u32;
    let mut v728: u32 = (v727 as u64).wrapping_sub(v681 as u64)
        as u32;
    let mut v729: u32 = (v709 as u64
        ^ 4159565823 as u64 as u64) as u32;
    let mut v730: u32 = (v728 as u64
        ^ 3010539164 as u64 as u64) as u32;
    let mut v731: u32 = ((v709 as u64) << 1 as u64)
        as u32;
    let mut v732: u32 = (v731 as u64
        & 4024164350 as u64 as u64) as u32;
    let mut v733: u32 = (v703 as u64
        ^ 1804212736 as u64 as u64) as u32;
    let mut v734: u32 = (v733 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v735: u32 = (v734 as u64
        ^ 2877259071 as u64 as u64) as u32;
    let mut v736: u32 = ((v734 as u64) << 1 as u64)
        as u32;
    let mut v737: u32 = (v736 as u64
        & 1459550844 as u64 as u64) as u32;
    let mut v738: u32 = (v730 as u64)
        .wrapping_add(1553109698 as u64 as u64) as u32;
    let mut v739: u32 = (v738 as u64).wrapping_add(v729 as u64)
        as u32;
    let mut v740: u32 = (v739 as u64).wrapping_add(v735 as u64)
        as u32;
    let mut v741: u32 = (v740 as u64).wrapping_add(v732 as u64)
        as u32;
    let mut v742: u32 = (v741 as u64).wrapping_add(v737 as u64)
        as u32;
    let mut v743: u64 = v742 as u64;
    let mut v744: u64 = v8
        .wrapping_add(18446744073709551184 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v744, v743);
    let mut v746: u64 = v8
        .wrapping_add(18446744073709550824 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v746, v296);
    let mut v748: u32 = (v295 as u64
        ^ 3384574066 as u64 as u64) as u32;
    let mut v749: u64 = v748 as u64;
    let mut v750: u64 = v8
        .wrapping_add(18446744073709550656 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v750, v749);
    let mut v752: u64 = v749
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v753: u64 = v752 >> 40 as u64;
    let mut v754: u32 = v753 as u32;
    let mut v755: u32 = (v754 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v756: u32 = (v755 as u64).wrapping_add(v748 as u64)
        as u32;
    let mut v757: u64 = v756 as u64;
    temari_payload_write_sized::<8>(ctx, v705, v757);
    let mut v759: u64 = v616 << 2 as u64;
    let mut v760: u64 = v759.wrapping_add(v672);
    let mut v761: u64 = temari_payload_read_sized::<4>(ctx, v760);
    let mut v762: u32 = v761 as u32;
    let mut v763: u32 = (v762 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v764: u32 = (v762 as u64)
        .wrapping_mul(1965282366 as u64 as u64) as u32;
    let mut v765: u32 = (v764 as u64)
        .wrapping_add(2002899272 as u64 as u64) as u32;
    let mut v766: u32 = (v765 as u64
        & 3614896678 as u64 as u64) as u32;
    let mut v767: u32 = (v763 as u64)
        .wrapping_add(2808897975 as u64 as u64) as u32;
    let mut v768: u32 = (v767 as u64).wrapping_sub(v766 as u64)
        as u32;
    let mut v769: u32 = (v768 as u64
        ^ 1892950930 as u64 as u64) as u32;
    let mut v770: u32 = (v769 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v771: u32 = (v770 as u64
        ^ 268418879 as u64 as u64) as u32;
    let mut v772: u64 = v8
        .wrapping_add(18446744073709550800 as u64 as u64);
    let mut v773: u64 = temari_payload_read_sized::<8>(ctx, v772);
    let mut v774: u32 = v773 as u32;
    let mut v775: u32 = ((v770 as u64) << 1 as u64)
        as u32;
    let mut v776: u32 = (v775 as u64
        & 536837758 as u64 as u64) as u32;
    let mut v777: u32 = (v774 as u64)
        .wrapping_add(4026548417 as u64 as u64) as u32;
    let mut v778: u32 = (v777 as u64).wrapping_add(v771 as u64)
        as u32;
    let mut v779: u32 = (v778 as u64).wrapping_add(v776 as u64)
        as u32;
    let mut v780: u64 = temari_payload_read_sized::<8>(ctx, v452);
    let mut v781: u32 = v780 as u32;
    let mut v782: u32 = (v781 as u64
        ^ 2334020392 as u64 as u64) as u32;
    temari_payload_write_sized::<4>(ctx, v340, v715);
    let mut v784: u32 = (v782 as u64 | v714 as u64) as u32;
    let mut v785: u32 = ((v784 as u64) << 1 as u64)
        as u32;
    let mut v786: u32 = (v785 as u64
        & 2352760198 as u64 as u64) as u32;
    let mut v787: u32 = (v784 as u64)
        .wrapping_add(1176380099 as u64 as u64) as u32;
    let mut v788: u32 = (v787 as u64).wrapping_sub(v786 as u64)
        as u32;
    let mut v789: u64 = v788 as u64;
    let mut v790: u64 = v8
        .wrapping_add(18446744073709550672 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v790, v789);
    let mut v792: u32 = (v784 as u64
        ^ 792099325 as u64 as u64) as u32;
    let mut v793: u32 = (v785 as u64
        & 1584198650 as u64 as u64) as u32;
    let mut v794: u32 = (v793 as u64).wrapping_add(v792 as u64)
        as u32;
    let mut v795: u64 = v794 as u64;
    temari_payload_write_sized::<4>(ctx, v772, v795);
    let mut v797: u32 = (v794 as u64)
        .wrapping_add(3502867971 as u64 as u64) as u32;
    let mut v798: u64 = v797 as u64;
    let mut v799: u64 = v798
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v800: u64 = v799 >> 40 as u64;
    let mut v801: u32 = v800 as u32;
    let mut v802: u32 = (v801 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v803: u32 = (v802 as u64).wrapping_add(v797 as u64)
        as u32;
    let mut v804: u64 = v803 as u64;
    let mut v805: u64 = v8
        .wrapping_add(18446744073709550704 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v805, v804);
    let mut v807: u64 = temari_payload_read_sized::<4>(ctx, v637);
    let mut v808: u32 = v807 as u32;
    let mut v809: u32 = (v808 as u64
        & 254 as u64 as u64) as u32;
    let mut v810: u32 = (v809 as u64
        ^ 246 as u64 as u64) as u32;
    let mut v811: u32 = ((v810 as u64) << 1 as u64)
        as u32;
    let mut v812: u32 = (v811 as u64
        & 316 as u64 as u64) as u32;
    let mut v813: u32 = (v810 as u64)
        .wrapping_add(6647199 as u64 as u64) as u32;
    let mut v814: u32 = (v813 as u64).wrapping_sub(v812 as u64)
        as u32;
    let mut v815: u32 = (v814 as u64
        ^ 3631517 as u64 as u64) as u32;
    let mut v816: u32 = ((v815 as u64) << 1 as u64)
        as u32;
    let mut v817: u32 = (v816 as u64
        & 2361460 as u64 as u64) as u32;
    let mut v818: u32 = (v815 as u64)
        .wrapping_add(817781818 as u64 as u64) as u32;
    let mut v819: u32 = (v818 as u64).wrapping_sub(v817 as u64)
        as u32;
    let mut v820: u64 = temari_payload_read_sized::<4>(ctx, v65);
    let mut v821: u32 = v820 as u32;
    let mut v822: u32 = (v821 as u64
        ^ 3341156264 as u64 as u64) as u32;
    let mut v823: u32 = (v819 as u64
        ^ 820795514 as u64 as u64) as u32;
    let mut v824: u32 = (v823 as u64 | v822 as u64) as u32;
    let mut v825: u32 = (v688 as u64)
        .wrapping_add(1243125130 as u64 as u64) as u32;
    let mut v826: u32 = (v825 as u64).wrapping_sub(v691 as u64)
        as u32;
    let mut v827: u32 = (v779 as u64
        ^ 3715825087 as u64 as u64) as u32;
    let mut v828: u32 = (v826 as u64
        ^ 3942058392 as u64 as u64) as u32;
    let mut v829: u32 = (v827 as u64).wrapping_add(v828 as u64)
        as u32;
    let mut v830: u32 = ((v779 as u64) << 1 as u64)
        as u32;
    let mut v831: u32 = (v830 as u64
        & 3136682878 as u64 as u64) as u32;
    let mut v832: u32 = (v829 as u64).wrapping_add(v831 as u64)
        as u32;
    let mut v833: u64 = v832 as u64;
    let mut v834: u64 = v8
        .wrapping_add(18446744073709550616 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v834, v833);
    let mut v836: u32 = (v832 as u64)
        .wrapping_add(579142209 as u64 as u64) as u32;
    let mut v837: u64 = v836 as u64;
    let mut v838: u64 = v8
        .wrapping_add(18446744073709550216 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v838, v837);
    let mut v840: u64 = v8
        .wrapping_add(18446744073709550048 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v840, v381);
    let mut v842: u32 = (v380 as u64
        ^ 2506343025 as u64 as u64) as u32;
    let mut v843: u32 = (v842 as u64)
        .wrapping_mul(1755702974 as u64 as u64) as u32;
    let mut v844: u32 = (v843 as u64
        & 4160561140 as u64 as u64) as u32;
    let mut v845: u64 = v8
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v846: u64 = temari_payload_read_sized::<8>(ctx, v845);
    let mut v847: u32 = v846 as u32;
    let mut v848: u32 = (v847 as u64
        ^ 1379680259 as u64 as u64) as u32;
    let mut v849: u32 = (v842 as u64)
        .wrapping_mul(877851487 as u64 as u64) as u32;
    let mut v850: u32 = (v849 as u64
        ^ 2080280570 as u64 as u64) as u32;
    let mut v851: u32 = (v848 as u64)
        .wrapping_add(2214686726 as u64 as u64) as u32;
    let mut v852: u32 = (v851 as u64).wrapping_add(v844 as u64)
        as u32;
    let mut v853: u32 = (v852 as u64).wrapping_add(v850 as u64)
        as u32;
    let mut v854: u32 = (v853 as u64
        ^ 4292861887 as u64 as u64) as u32;
    let mut v855: u32 = ((v853 as u64) << 1 as u64)
        as u32;
    let mut v856: u32 = (v855 as u64
        & 4290756478 as u64 as u64) as u32;
    let mut v857: u32 = ((v824 as u64) << 1 as u64)
        as u32;
    let mut v858: u64 = v857 as u64;
    temari_payload_write_sized::<8>(ctx, v65, v858);
    let mut v860: u32 = (v857 as u64
        & 4210023514 as u64 as u64) as u32;
    let mut v861: u32 = (v824 as u64)
        .wrapping_add(2105011757 as u64 as u64) as u32;
    let mut v862: u32 = (v861 as u64).wrapping_sub(v860 as u64)
        as u32;
    let mut v863: u32 = (v862 as u64
        ^ 2105011757 as u64 as u64) as u32;
    let mut v864: u32 = (v863 as u64)
        .wrapping_mul(391780674 as u64 as u64) as u32;
    let mut v865: u32 = (v864 as u64
        & 1056660904 as u64 as u64) as u32;
    let mut v866: u32 = (v863 as u64)
        .wrapping_mul(3417115809 as u64 as u64) as u32;
    let mut v867: u32 = (v866 as u64
        ^ 2675814100 as u64 as u64) as u32;
    let mut v868: u32 = (v867 as u64).wrapping_add(v865 as u64)
        as u32;
    let mut v869: u32 = (v868 as u64).wrapping_add(v854 as u64)
        as u32;
    let mut v870: u32 = (v869 as u64).wrapping_add(v856 as u64)
        as u32;
    let mut v871: u64 = v870 as u64;
    temari_payload_write_sized::<8>(ctx, v452, v871);
    let mut v873: u64 = temari_payload_read_sized::<8>(ctx, v648);
    let mut v874: u32 = v873 as u32;
    let mut v875: u32 = (v874 as u64
        & 254 as u64 as u64) as u32;
    let mut v876: u32 = (v875 as u64
        ^ 38 as u64 as u64) as u32;
    let mut v877: u32 = ((v876 as u64) << 1 as u64)
        as u32;
    let mut v878: u32 = (v877 as u64
        & 200 as u64 as u64) as u32;
    let mut v879: u32 = (v876 as u64)
        .wrapping_add(725605 as u64 as u64) as u32;
    let mut v880: u32 = (v879 as u64).wrapping_sub(v878 as u64)
        as u32;
    let mut v881: u32 = (v880 as u64
        ^ 118893 as u64 as u64) as u32;
    let mut v882: u32 = ((v881 as u64) << 1 as u64)
        as u32;
    let mut v883: u32 = (v882 as u64
        & 1148244 as u64 as u64) as u32;
    let mut v884: u32 = (v881 as u64)
        .wrapping_add(25807531 as u64 as u64) as u32;
    let mut v885: u32 = (v884 as u64).wrapping_sub(v883 as u64)
        as u32;
    let mut v886: u64 = temari_payload_read_sized::<8>(ctx, v331);
    let mut v887: u32 = v886 as u32;
    let mut v888: u32 = (v887 as u64
        ^ 1530532319 as u64 as u64) as u32;
    let mut v889: u64 = v888 as u64;
    temari_payload_write_sized::<8>(ctx, v331, v889);
    let mut v891: u32 = (v885 as u64
        ^ 25364619 as u64 as u64) as u32;
    let mut v892: u32 = (v891 as u64 | v888 as u64) as u32;
    let mut v893: u32 = ((v892 as u64) << 1 as u64)
        as u32;
    let mut v894: u32 = (v893 as u64
        & 3615593520 as u64 as u64) as u32;
    let mut v895: u32 = (v892 as u64).wrapping_sub(v894 as u64)
        as u32;
    let mut v896: u32 = (v895 as u64)
        .wrapping_add(1807796760 as u64 as u64) as u32;
    let mut v897: u64 = v896 as u64;
    let mut v898: u64 = v8
        .wrapping_add(18446744073709550664 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v898, v897);
    let mut v900: u64 = v8
        .wrapping_add(18446744073709551208 as u64 as u64);
    let mut v901: u64 = temari_payload_read_sized::<4>(ctx, v900);
    let mut v902: u32 = v901 as u32;
    let mut v903: u32 = (v902 as u64
        ^ 1501969631 as u64 as u64) as u32;
    let mut v904: u32 = (v896 as u64
        ^ 1807796760 as u64 as u64) as u32;
    let mut v905: u32 = (v904 as u64).wrapping_add(v903 as u64)
        as u32;
    let mut v906: u32 = (v905 as u64
        ^ 1207205473 as u64 as u64) as u32;
    let mut v907: u64 = v8
        .wrapping_add(18446744073709550288 as u64 as u64);
    let mut v908: u64 = temari_payload_read_sized::<8>(ctx, v907);
    let mut v909: u32 = v908 as u32;
    let mut v910: u32 = (v909 as u64
        ^ 1094397649 as u64 as u64) as u32;
    let mut v911: u32 = (v906 as u64).wrapping_add(v910 as u64)
        as u32;
    let mut v912: u32 = ((v905 as u64) << 1 as u64)
        as u32;
    let mut v913: u32 = (v912 as u64
        & 2414410946 as u64 as u64) as u32;
    let mut v914: u32 = (v911 as u64).wrapping_add(v913 as u64)
        as u32;
    let mut v915: u64 = v914 as u64;
    temari_payload_write_sized::<8>(ctx, v845, v915);
    let mut v917: u32 = ((v909 as u64) << 1 as u64)
        as u32;
    let mut v918: u32 = (v917 as u64
        ^ 2106171996 as u64 as u64) as u32;
    let mut v919: u32 = ((v918 as u64) << 1 as u64)
        as u32;
    let mut v920: u32 = (v919 as u64
        & 646525676 as u64 as u64) as u32;
    let mut v921: u32 = (v918 as u64)
        .wrapping_add(323262839 as u64 as u64) as u32;
    let mut v922: u32 = (v921 as u64).wrapping_sub(v920 as u64)
        as u32;
    let mut v923: u32 = (v909 as u64
        ^ 2366850328 as u64 as u64) as u32;
    let mut v924: u64 = v8
        .wrapping_add(18446744073709550896 as u64 as u64);
    let mut v925: u64 = temari_payload_read_sized::<4>(ctx, v924);
    let mut v926: u32 = v925 as u32;
    let mut v927: u32 = (v922 as u64 ^ v926 as u64) as u32;
    let mut v928: u32 = (v927 as u64 ^ v923 as u64) as u32;
    let mut v929: u64 = v928 as u64;
    let mut v930: u64 = v8
        .wrapping_add(18446744073709550352 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v930, v929);
    let mut v932: u64 = v8
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v933: u64 = temari_payload_read_sized::<8>(ctx, v932);
    let mut v934: u32 = v933 as u32;
    let mut v935: u32 = (v934 as u64
        ^ 57828134 as u64 as u64) as u32;
    let mut v936: u64 = v935 as u64;
    let mut v937: u64 = v936
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v938: u64 = v937 >> 40 as u64;
    let mut v939: u32 = v938 as u32;
    let mut v940: u32 = (v939 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v941: u32 = (v940 as u64).wrapping_add(v935 as u64)
        as u32;
    let mut v942: u32 = ((v941 as u64) << 1 as u64)
        as u32;
    let mut v943: u32 = (v942 as u64
        & 710 as u64 as u64) as u32;
    let mut v944: u32 = (v941 as u64).wrapping_sub(v943 as u64)
        as u32;
    let mut v945: u64 = temari_payload_read_sized::<8>(ctx, v338);
    let mut v946: u32 = v945 as u32;
    let mut v947: u32 = (v946 as u64
        ^ 4163722663 as u64 as u64) as u32;
    let mut v948: u64 = temari_payload_read_sized::<4>(ctx, v619);
    let mut v949: u32 = v948 as u32;
    let mut v950: u32 = (v947 as u64 | v949 as u64) as u32;
    let mut v951: u32 = ((v950 as u64) << 1 as u64)
        as u32;
    let mut v952: u32 = (v951 as u64
        & 422427404 as u64 as u64) as u32;
    let mut v953: u32 = (v950 as u64).wrapping_sub(v952 as u64)
        as u32;
    let mut v954: u32 = (v953 as u64)
        .wrapping_add(211213702 as u64 as u64) as u32;
    let mut v955: u32 = (v950 as u64
        ^ 2146430871 as u64 as u64) as u32;
    let mut v956: u32 = (v951 as u64
        & 4292861742 as u64 as u64) as u32;
    let mut v957: u32 = (v955 as u64)
        .wrapping_add(2148536425 as u64 as u64) as u32;
    let mut v958: u32 = (v957 as u64).wrapping_add(v956 as u64)
        as u32;
    let mut v959: u64 = v958 as u64;
    let mut v960: u64 = v959
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v961: u64 = v960 >> 40 as u64;
    let mut v962: u32 = v961 as u32;
    let mut v963: u32 = (v962 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v964: u32 = (v963 as u64).wrapping_add(v958 as u64)
        as u32;
    let mut v965: u64 = v964 as u64;
    let mut v966: u64 = v8
        .wrapping_add(18446744073709550928 as u64 as u64);
    let mut v967: u64 = temari_payload_read_sized::<4>(ctx, v966);
    let mut v968: u64 = temari_payload_read_sized::<4>(ctx, v573);
    let mut v969: u64 = temari_payload_read_sized::<4>(ctx, v583);
    let mut v970: u64 = v967 ^ v968;
    let mut v971: u64 = v970 ^ v969;
    let mut v972: u64 = v971 ^ v933;
    let mut v973: u32 = v972 as u32;
    let mut v974: u64 = temari_payload_read_sized::<8>(ctx, v359);
    let mut v975: u64 = v974
        .wrapping_add(18446744072492188818 as u64 as u64);
    let mut v976: u64 = v965 << 2 as u64;
    let mut v977: u64 = v975.wrapping_add(v976);
    let mut v978: u64 = temari_payload_read_sized::<4>(ctx, v977);
    let mut v979: u32 = v978 as u32;
    let mut v980: u32 = (v979 as u64
        ^ 3049590016 as u64 as u64) as u32;
    let mut v981: u32 = (v980 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v982: u32 = (v981 as u64
        ^ 1069530684 as u64 as u64) as u32;
    let mut v983: u64 = v8
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v984: u64 = temari_payload_read_sized::<8>(ctx, v983);
    let mut v985: u32 = v984 as u32;
    let mut v986: u32 = (v985 as u64
        ^ 1501969631 as u64 as u64) as u32;
    let mut v987: u32 = ((v981 as u64) << 1 as u64)
        as u32;
    let mut v988: u32 = (v987 as u64
        & 2139061368 as u64 as u64) as u32;
    let mut v989: u32 = (v986 as u64)
        .wrapping_add(3225436612 as u64 as u64) as u32;
    let mut v990: u32 = (v989 as u64).wrapping_add(v982 as u64)
        as u32;
    let mut v991: u32 = (v990 as u64).wrapping_add(v988 as u64)
        as u32;
    let mut v992: u32 = (v842 as u64)
        .wrapping_mul(1186563978 as u64 as u64) as u32;
    let mut v993: u32 = (v992 as u64
        & 4202692514 as u64 as u64) as u32;
    let mut v994: u64 = v8
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v995: u64 = temari_payload_read_sized::<8>(ctx, v994);
    let mut v996: u32 = v995 as u32;
    let mut v997: u32 = (v996 as u64
        ^ 1308763680 as u64 as u64) as u32;
    let mut v998: u32 = (v842 as u64)
        .wrapping_mul(2740765637 as u64 as u64) as u32;
    let mut v999: u32 = (v998 as u64
        ^ 2101346257 as u64 as u64) as u32;
    let mut v1000: u32 = (v997 as u64)
        .wrapping_add(2193621039 as u64 as u64) as u32;
    let mut v1001: u32 = (v1000 as u64).wrapping_add(v993 as u64)
        as u32;
    let mut v1002: u32 = (v1001 as u64).wrapping_add(v999 as u64)
        as u32;
    let mut v1003: u32 = (v875 as u64
        ^ 180 as u64 as u64) as u32;
    let mut v1004: u32 = ((v1003 as u64) << 1 as u64)
        as u32;
    let mut v1005: u32 = (v1004 as u64
        & 276 as u64 as u64) as u32;
    let mut v1006: u32 = (v1003 as u64)
        .wrapping_add(6027 as u64 as u64) as u32;
    let mut v1007: u32 = (v1006 as u64).wrapping_sub(v1005 as u64)
        as u32;
    let mut v1008: u32 = (v1007 as u64
        ^ 1329 as u64 as u64) as u32;
    let mut v1009: u32 = ((v1008 as u64) << 1 as u64)
        as u32;
    let mut v1010: u32 = (v1009 as u64
        & 1752 as u64 as u64) as u32;
    let mut v1011: u32 = (v1008 as u64)
        .wrapping_add(658400108 as u64 as u64) as u32;
    let mut v1012: u32 = (v1011 as u64).wrapping_sub(v1010 as u64)
        as u32;
    let mut v1013: u32 = (v1002 as u64
        ^ 493805471 as u64 as u64) as u32;
    let mut v1014: u32 = ((v1002 as u64) << 1 as u64)
        as u32;
    let mut v1015: u32 = (v1014 as u64
        & 987610942 as u64 as u64) as u32;
    let mut v1016: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v1017: u32 = v1016 as u32;
    let mut v1018: u32 = (v1017 as u64
        & 488974408 as u64 as u64) as u32;
    let mut v1019: u32 = (v824 as u64)
        .wrapping_add(244487204 as u64 as u64) as u32;
    let mut v1020: u32 = (v1019 as u64).wrapping_sub(v1018 as u64)
        as u32;
    let mut v1021: u32 = (v1020 as u64
        ^ 244487204 as u64 as u64) as u32;
    let mut v1022: u32 = (v1021 as u64)
        .wrapping_mul(3108403318 as u64 as u64) as u32;
    let mut v1023: u32 = (v1022 as u64
        & 4292705782 as u64 as u64) as u32;
    let mut v1024: u32 = (v1021 as u64)
        .wrapping_mul(1554201659 as u64 as u64) as u32;
    let mut v1025: u32 = (v1024 as u64
        ^ 4293836539 as u64 as u64) as u32;
    let mut v1026: u32 = (v1025 as u64).wrapping_add(v1023 as u64)
        as u32;
    let mut v1027: u32 = (v1026 as u64).wrapping_add(v1013 as u64)
        as u32;
    let mut v1028: u32 = (v1027 as u64).wrapping_add(v1015 as u64)
        as u32;
    let mut v1029: u64 = v1028 as u64;
    temari_payload_write_sized::<8>(ctx, v900, v1029);
    let mut v1031: u64 = v8
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v1032: u64 = temari_payload_read_sized::<4>(ctx, v1031);
    let mut v1033: u32 = v1032 as u32;
    let mut v1034: u32 = (v944 as u64)
        .wrapping_add(117517667 as u64 as u64) as u32;
    let mut v1035: u32 = (v1034 as u64
        ^ 117517667 as u64 as u64) as u32;
    let mut v1036: u64 = v1035 as u64;
    let mut v1037: u64 = temari_payload_read_sized::<8>(ctx, v662);
    let mut v1038: u64 = v1037 << 32 as u64;
    let mut v1039: u64 = v1038
        .wrapping_add(18446702081814298624 as u64 as u64);
    let mut v1040: u64 = (v1039 as i64 >> 29 as u64)
        as u64;
    let mut v1041: u64 = v1040.wrapping_add(v666);
    let mut v1042: u64 = temari_payload_read_sized::<8>(ctx, v1041);
    temari_payload_write_sized::<8>(ctx, v338, v1042);
    let mut v1044: u32 = (v991 as u64
        ^ 4284478455 as u64 as u64) as u32;
    let mut v1045: u64 = v1042
        .wrapping_add(18446744073387664638 as u64 as u64);
    let mut v1046: u64 = v1036 << 2 as u64;
    let mut v1047: u64 = v1045.wrapping_add(v1046);
    let mut v1048: u64 = temari_payload_read_sized::<4>(ctx, v1047);
    let mut v1049: u32 = v1048 as u32;
    let mut v1050: u32 = (v1034 as u64 ^ v1049 as u64) as u32;
    let mut v1051: u32 = (v1050 as u64
        ^ 4104347814 as u64 as u64) as u32;
    let mut v1052: u32 = ((v991 as u64) << 1 as u64)
        as u32;
    let mut v1053: u32 = (v1052 as u64
        & 4273989614 as u64 as u64) as u32;
    let mut v1054: u32 = (v1053 as u64).wrapping_add(v1044 as u64)
        as u32;
    let mut v1055: u32 = (v1054 as u64).wrapping_add(v1051 as u64)
        as u32;
    let mut v1056: u64 = v1055 as u64;
    temari_payload_write_sized::<8>(ctx, v583, v1056);
    let mut v1058: u32 = (v1055 as u64)
        .wrapping_add(10488841 as u64 as u64) as u32;
    let mut v1059: u64 = v1058 as u64;
    let mut v1060: u64 = v8
        .wrapping_add(18446744073709550320 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1060, v1059);
    let mut v1062: u32 = (v1012 as u64
        ^ 658403692 as u64 as u64) as u32;
    let mut v1063: u64 = temari_payload_read_sized::<4>(ctx, v331);
    let mut v1064: u32 = v1063 as u32;
    let mut v1065: u32 = (v1062 as u64 | v1064 as u64) as u32;
    let mut v1066: u32 = ((v1065 as u64) << 1 as u64)
        as u32;
    let mut v1067: u32 = (v1066 as u64
        & 3769088746 as u64 as u64) as u32;
    let mut v1068: u32 = (v1065 as u64).wrapping_sub(v1067 as u64)
        as u32;
    let mut v1069: u32 = (v1068 as u64)
        .wrapping_add(1884544373 as u64 as u64) as u32;
    let mut v1070: u64 = temari_payload_read_sized::<8>(ctx, v750);
    let mut v1071: u32 = v1070 as u32;
    let mut v1072: u32 = (v1071 as u64)
        .wrapping_mul(108538202 as u64 as u64) as u32;
    let mut v1073: u32 = (v1072 as u64
        & 4093580950 as u64 as u64) as u32;
    let mut v1074: u64 = v8
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v1075: u64 = temari_payload_read_sized::<8>(ctx, v1074);
    let mut v1076: u32 = v1075 as u32;
    let mut v1077: u32 = (v1076 as u64
        ^ 1378982781 as u64 as u64) as u32;
    let mut v1078: u32 = (v1071 as u64)
        .wrapping_mul(2201752749 as u64 as u64) as u32;
    let mut v1079: u32 = (v1078 as u64
        ^ 2046790475 as u64 as u64) as u32;
    let mut v1080: u32 = (v1073 as u64)
        .wrapping_add(2248176821 as u64 as u64) as u32;
    let mut v1081: u32 = (v1080 as u64).wrapping_add(v1077 as u64)
        as u32;
    let mut v1082: u32 = (v1081 as u64).wrapping_add(v1079 as u64)
        as u32;
    let mut v1083: u32 = (v1082 as u64
        ^ 230554367 as u64 as u64) as u32;
    let mut v1084: u32 = ((v1082 as u64) << 1 as u64)
        as u32;
    let mut v1085: u32 = (v1084 as u64
        & 461108734 as u64 as u64) as u32;
    let mut v1086: u64 = temari_payload_read_sized::<4>(ctx, v790);
    let mut v1087: u32 = v1086 as u32;
    let mut v1088: u32 = (v1087 as u64
        ^ 1176380099 as u64 as u64) as u32;
    let mut v1089: u32 = (v1088 as u64)
        .wrapping_mul(428332710 as u64 as u64) as u32;
    let mut v1090: u32 = (v1089 as u64
        & 369007598 as u64 as u64) as u32;
    let mut v1091: u32 = (v1088 as u64)
        .wrapping_mul(2093214547 as u64 as u64) as u32;
    let mut v1092: u32 = (v1091 as u64
        ^ 184503799 as u64 as u64) as u32;
    let mut v1093: u32 = (v1092 as u64).wrapping_add(v1090 as u64)
        as u32;
    let mut v1094: u32 = (v1093 as u64).wrapping_add(v1083 as u64)
        as u32;
    let mut v1095: u32 = (v1094 as u64).wrapping_add(v1085 as u64)
        as u32;
    let mut v1096: u64 = v1095 as u64;
    let mut v1097: u64 = v1038
        .wrapping_add(18446703361714552832 as u64 as u64);
    let mut v1098: u64 = (v1097 as i64 >> 29 as u64)
        as u64;
    let mut v1099: u64 = v1098.wrapping_add(v666);
    let mut v1100: u64 = temari_payload_read_sized::<8>(ctx, v1099);
    let mut v1101: u64 = temari_payload_read_sized::<8>(ctx, v591);
    let mut v1102: u64 = v1100
        .wrapping_add(18446744072170781522 as u64 as u64);
    let mut v1103: u64 = v1101 << 2 as u64;
    let mut v1104: u64 = v1103.wrapping_add(v1102);
    let mut v1105: u64 = temari_payload_read_sized::<4>(ctx, v1104);
    let mut v1106: u32 = v1105 as u32;
    let mut v1107: u64 = v1102.wrapping_add(v1046);
    let mut v1108: u64 = temari_payload_read_sized::<4>(ctx, v1107);
    let mut v1109: u32 = v1108 as u32;
    let mut v1110: u32 = (v954 as u64 ^ v973 as u64) as u32;
    let mut v1111: u32 = (v954 as u64
        ^ 211213702 as u64 as u64) as u32;
    let mut v1112: u64 = v1111 as u64;
    let mut v1113: u64 = v1112
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v1114: u64 = v1113 >> 40 as u64;
    let mut v1115: u32 = v1114 as u32;
    let mut v1116: u32 = (v1115 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v1117: u32 = (v1116 as u64).wrapping_add(v1111 as u64)
        as u32;
    let mut v1118: u64 = v1117 as u64;
    let mut v1119: u64 = temari_payload_read_sized::<8>(ctx, v685);
    let mut v1120: u64 = temari_payload_read_sized::<8>(ctx, v705);
    let mut v1121: u64 = v1119
        .wrapping_add(18446744073082316333 as u64 as u64);
    let mut v1122: u64 = v1120 << 2 as u64;
    let mut v1123: u64 = v1122.wrapping_add(v1121);
    let mut v1124: u64 = temari_payload_read_sized::<4>(ctx, v1123);
    let mut v1125: u64 = v1124 & 4294967295 as u64 as u64;
    let mut v1126: u64 = v1118 << 2 as u64;
    let mut v1127: u64 = v1121.wrapping_add(v1126);
    let mut v1128: u64 = temari_payload_read_sized::<4>(ctx, v1127);
    let mut v1129: u64 = v1128 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v983, v1129);
    let mut v1131: u32 = (v1069 as u64 ^ v909 as u64) as u32;
    let mut v1132: u32 = (v1131 as u64 >> 2 as u64)
        as u32;
    let mut v1133: u32 = (v1132 as u64 ^ v1033 as u64) as u32;
    let mut v1134: u32 = (v1133 as u64 ^ v923 as u64) as u32;
    let mut v1135: u32 = (v1134 as u64 ^ v1069 as u64) as u32;
    let mut v1136: u64 = v1135 as u64;
    let mut v1137: u64 = v8
        .wrapping_add(18446744073709550056 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1137, v1136);
    let mut v1139: u64 = v842 as u64;
    let mut v1140: u64 = v1139
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v1141: u64 = v1140 >> 40 as u64;
    let mut v1142: u32 = v1141 as u32;
    let mut v1143: u32 = (v1142 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v1144: u32 = (v1143 as u64).wrapping_add(v842 as u64)
        as u32;
    let mut v1145: u32 = ((v1144 as u64) << 1 as u64)
        as u32;
    let mut v1146: u32 = (v1145 as u64
        & 390 as u64 as u64) as u32;
    let mut v1147: u32 = (v1144 as u64).wrapping_sub(v1146 as u64)
        as u32;
    let mut v1148: u32 = (v824 as u64
        ^ 2079681946 as u64 as u64) as u32;
    let mut v1149: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v1150: u32 = v1149 as u32;
    let mut v1151: u32 = (v1150 as u64
        & 4159363892 as u64 as u64) as u32;
    let mut v1152: u32 = (v1148 as u64)
        .wrapping_add(2215285350 as u64 as u64) as u32;
    let mut v1153: u32 = (v1152 as u64).wrapping_add(v1151 as u64)
        as u32;
    let mut v1154: u64 = v1153 as u64;
    let mut v1155: u64 = v1154
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v1156: u64 = v1155 >> 40 as u64;
    let mut v1157: u32 = v1156 as u32;
    let mut v1158: u32 = (v1157 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v1159: u32 = (v1158 as u64).wrapping_add(v1153 as u64)
        as u32;
    let mut v1160: u64 = v1159 as u64;
    let mut v1161: u64 = temari_payload_read_sized::<8>(ctx, v359);
    let mut v1162: u64 = temari_payload_read_sized::<8>(ctx, v617);
    let mut v1163: u64 = v1161
        .wrapping_add(18446744072492188818 as u64 as u64);
    let mut v1164: u64 = v1162 << 2 as u64;
    let mut v1165: u64 = v1164.wrapping_add(v1163);
    let mut v1166: u64 = temari_payload_read_sized::<4>(ctx, v1165);
    let mut v1167: u64 = v1166 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v639, v1167);
    let mut v1169: u64 = temari_payload_read_sized::<8>(ctx, v805);
    let mut v1170: u64 = v1169 << 2 as u64;
    let mut v1171: u64 = v1170.wrapping_add(v1163);
    let mut v1172: u64 = temari_payload_read_sized::<4>(ctx, v1171);
    let mut v1173: u64 = v1172 & 4294967295 as u64 as u64;
    let mut v1174: u64 = v8
        .wrapping_add(18446744073709550600 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1174, v1173);
    let mut v1176: u64 = v1160 << 2 as u64;
    let mut v1177: u64 = v1176.wrapping_add(v1163);
    let mut v1178: u64 = temari_payload_read_sized::<4>(ctx, v1177);
    let mut v1179: u64 = v1178 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v790, v1179);
    let mut v1181: u32 = (v1147 as u64)
        .wrapping_add(1640764611 as u64 as u64) as u32;
    let mut v1182: u64 = v1181 as u64;
    temari_payload_write_sized::<8>(ctx, v805, v1182);
    let mut v1184: u32 = (v1181 as u64
        ^ 1640764611 as u64 as u64) as u32;
    let mut v1185: u64 = v1184 as u64;
    let mut v1186: u64 = temari_payload_read_sized::<8>(ctx, v338);
    let mut v1187: u64 = v1186
        .wrapping_add(18446744073387664638 as u64 as u64);
    let mut v1188: u64 = v1185 << 2 as u64;
    let mut v1189: u64 = v1187.wrapping_add(v1188);
    let mut v1190: u64 = temari_payload_read_sized::<4>(ctx, v1189);
    let mut v1191: u64 = v1190 & 4294967295 as u64 as u64;
    let mut v1192: u64 = v8
        .wrapping_add(18446744073709550744 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1192, v1191);
    let mut v1194: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v1109 as u64
    } else {
        (v1109 as u64)
            << (13 as u64 & 31 as u64)
            | v1109 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1195: u32 = (v1194 as u64)
        .wrapping_mul(2600177326 as u64 as u64) as u32;
    let mut v1196: u32 = (v1194 as u64)
        .wrapping_mul(905387356 as u64 as u64) as u32;
    let mut v1197: u64 = v1196 as u64;
    let mut v1198: u64 = v8
        .wrapping_add(18446744073709550544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1198, v1197);
    let mut v1200: u64 = v8
        .wrapping_add(18446744073709550768 as u64 as u64);
    let mut v1201: u64 = temari_payload_read_sized::<4>(ctx, v1200);
    let mut v1202: u32 = v1201 as u32;
    let mut v1203: u32 = (v1194 as u64 ^ v1202 as u64) as u32;
    let mut v1204: u64 = v1203 as u64;
    let mut v1205: u64 = v8
        .wrapping_add(18446744073709550696 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1205, v1204);
    let mut v1207: u32 = (v1071 as u64)
        .wrapping_mul(1044544890 as u64 as u64) as u32;
    let mut v1208: u32 = (v1207 as u64
        & 1878503406 as u64 as u64) as u32;
    let mut v1209: u64 = v8
        .wrapping_add(18446744073709550960 as u64 as u64);
    let mut v1210: u64 = temari_payload_read_sized::<8>(ctx, v1209);
    let mut v1211: u32 = v1210 as u32;
    let mut v1212: u32 = (v1211 as u64
        ^ 1246544170 as u64 as u64) as u32;
    let mut v1213: u32 = (v1071 as u64)
        .wrapping_mul(3743497917 as u64 as u64) as u32;
    let mut v1214: u32 = (v1213 as u64
        ^ 939251703 as u64 as u64) as u32;
    let mut v1215: u32 = (v1208 as u64)
        .wrapping_add(3355715593 as u64 as u64) as u32;
    let mut v1216: u32 = (v1215 as u64).wrapping_add(v1214 as u64)
        as u32;
    let mut v1217: u32 = (v1216 as u64).wrapping_add(v1212 as u64)
        as u32;
    let mut v1218: u32 = (v1217 as u64
        ^ 4277129118 as u64 as u64) as u32;
    let mut v1219: u32 = ((v1217 as u64) << 1 as u64)
        as u32;
    let mut v1220: u32 = (v1219 as u64
        & 4259290940 as u64 as u64) as u32;
    let mut v1221: u32 = (v1220 as u64).wrapping_add(v1218 as u64)
        as u32;
    let mut v1222: u64 = temari_payload_read_sized::<8>(ctx, v493);
    let mut v1223: u64 = v1222 << 32 as u64;
    let mut v1224: u64 = (v1223 as i64 >> 32 as u64)
        as u64;
    let mut v1225: u64 = v1224
        ^ 18446744072711063529 as u64 as u64;
    let mut v1226: u64 = v1225
        .wrapping_mul(2265364813 as u64 as u64);
    let mut v1227: u64 = v1225
        .wrapping_mul(235762330 as u64 as u64);
    let mut v1228: u64 = v1227 & 1633305744 as u64 as u64;
    let mut v1229: u64 = v8
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v1230: u64 = temari_payload_read_sized::<8>(ctx, v1229);
    let mut v1231: u64 = v1230 << 32 as u64;
    let mut v1232: u64 = (v1231 as i64 >> 32 as u64)
        as u64;
    let mut v1233: u64 = v1232 ^ 479356089 as u64 as u64;
    let mut v1234: u64 = v1233
        .wrapping_mul(2265364813 as u64 as u64);
    let mut v1235: u64 = v1233
        .wrapping_mul(235762330 as u64 as u64);
    let mut v1236: u64 = v1235 & 1552462446 as u64 as u64;
    let mut v1237: u64 = v1234
        .wrapping_add(776231223 as u64 as u64);
    let mut v1238: u64 = v1237.wrapping_sub(v1236);
    let mut v1239: u64 = v8
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v1240: u64 = temari_payload_read_sized::<4>(ctx, v1239);
    let mut v1241: u64 = v1226
        .wrapping_add(816652872 as u64 as u64);
    let mut v1242: u64 = v1241.wrapping_sub(v1228);
    let mut v1243: u64 = v1242 ^ v1240;
    let mut v1244: u64 = v1243 ^ v1238;
    let mut v1245: u64 = v1244 & 4294967295 as u64 as u64;
    let mut v1246: u64 = v8
        .wrapping_add(18446744073709549816 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1246, v1245);
    let mut v1248: u64 = temari_payload_read_sized::<4>(ctx, v772);
    let mut v1249: u32 = v1248 as u32;
    let mut v1250: u32 = (v1249 as u64)
        .wrapping_mul(551469379 as u64 as u64) as u32;
    let mut v1251: u32 = (v1221 as u64).wrapping_add(v1250 as u64)
        as u32;
    let mut v1252: u64 = v1251 as u64;
    let mut v1253: u64 = temari_payload_read_sized::<8>(ctx, v662);
    let mut v1254: u64 = v1253 << 32 as u64;
    let mut v1255: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v1256: u64 = (v1254 as i64 >> 30 as u64)
        as u64;
    let mut v1257: u64 = v1255.wrapping_add(v1256);
    let mut v1258: u64 = temari_payload_read_sized::<4>(ctx, v1257);
    let mut v1259: u64 = v1258 << 32 as u64;
    let mut v1260: u64 = (v1259 as i64 >> 32 as u64)
        as u64;
    let mut v1261: u64 = p1
        .wrapping_add(4213471 as u64 as u64);
    let mut v1262: u64 = v1261.wrapping_add(v1260);
    let mut v1263: u64 = v1253
        .wrapping_add(4294967289 as u64 as u64);
    let mut v1264: u64 = v1263 & 4294967295 as u64 as u64;
    let mut v1265: u64 = v1230 & 4294967295 as u64 as u64;
    let mut v1266: u64 = v1265 ^ 768395060 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v994, v1266);
    let mut v1268: u64 = temari_payload_read_sized::<8>(ctx, v467);
    let mut v1269: u32 = v1268 as u32;
    let mut v1270: u32 = (v1269 as u64
        ^ 32969934 as u64 as u64) as u32;
    let mut v1271: u64 = v1270 as u64;
    temari_payload_write_sized::<8>(ctx, v467, v1271);
    let mut v1273: u32 = ((v1270 as u64) << 1 as u64)
        as u32;
    let mut v1274: u32 = (v1273 as u64
        & 176227014 as u64 as u64) as u32;
    let mut v1275: u64 = v1274 as u64;
    let mut v1276: u64 = v8
        .wrapping_add(18446744073709550296 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1276, v1275);
    let mut v1278: u64 = temari_payload_read_sized::<8>(ctx, v560);
    let mut v1279: u32 = v1278 as u32;
    let mut v1280: u32 = (v1279 as u64
        ^ 3187065056 as u64 as u64) as u32;
    let mut v1281: u32 = ((v1280 as u64) << 1 as u64)
        as u32;
    let mut v1282: u64 = v1281 as u64;
    let mut v1283: u64 = v8
        .wrapping_add(18446744073709550336 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1283, v1282);
    let mut v1285: u32 = (v1280 as u64)
        .wrapping_add(1606356691 as u64 as u64) as u32;
    let mut v1286: u64 = v1285 as u64;
    temari_payload_write_sized::<8>(ctx, v560, v1286);
    let mut v1288: u64 = temari_payload_read_sized::<8>(ctx, v316);
    let mut v1289: u64 = v1288
        .wrapping_mul(4294967264 as u64 as u64);
    let mut v1290: u64 = v1289 & 4294967264 as u64 as u64;
    let mut v1291: u64 = v8
        .wrapping_add(18446744073709550304 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1291, v1290);
    let mut v1293: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v1106 as u64
    } else {
        (v1106 as u64)
            << (13 as u64 & 31 as u64)
            | v1106 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1294: u64 = v1293 as u64;
    let mut v1295: u64 = temari_payload_read_sized::<8>(ctx, v657);
    let mut v1296: u64 = v1295 << 1 as u64;
    let mut v1297: u64 = v1296
        .wrapping_add(54036740 as u64 as u64);
    let mut v1298: u64 = v1297 & 4294967294 as u64 as u64;
    let mut v1299: u64 = v8
        .wrapping_add(18446744073709550328 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1299, v1298);
    let mut v1301: u64 = temari_payload_read_sized::<8>(ctx, v834);
    let mut v1302: u64 = v1301 << 1 as u64;
    let mut v1303: u64 = v1302
        .wrapping_add(1158284418 as u64 as u64);
    let mut v1304: u64 = v1303 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v1229, v1304);
    let mut v1306: u64 = v1124
        .wrapping_mul(3130124831 as u64 as u64);
    let mut v1307: u64 = v1124
        .wrapping_mul(1965282366 as u64 as u64);
    let mut v1308: u64 = v1307
        .wrapping_add(2002899272 as u64 as u64);
    let mut v1309: u64 = v1308 & 4294967294 as u64 as u64;
    let mut v1310: u64 = v8
        .wrapping_add(18446744073709550488 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1310, v1309);
    let mut v1312: u64 = v1306
        .wrapping_add(1585483994 as u64 as u64);
    let mut v1313: u64 = v1312 & 4294967295 as u64 as u64;
    let mut v1314: u64 = v8
        .wrapping_add(18446744073709550344 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1314, v1313);
    let mut v1316: u64 = temari_payload_read_sized::<8>(ctx, v898);
    let mut v1317: u64 = v1316 << 1 as u64;
    let mut v1318: u64 = v1317 & 4294967294 as u64 as u64;
    let mut v1319: u64 = v1318 ^ 3615593520 as u64 as u64;
    let mut v1320: u32 = v1288 as u32;
    let mut v1321: u32 = (v1320 as u64)
        .wrapping_add(772484448 as u64 as u64) as u32;
    let mut v1322: u64 = v1321 as u64;
    temari_payload_write_sized::<4>(ctx, v1031, v1322);
    let mut v1324: u32 = (v1110 as u64 ^ v1321 as u64) as u32;
    let mut v1325: u64 = v1324 as u64;
    temari_payload_write_sized::<4>(ctx, v966, v1325);
    let mut v1327: u64 = temari_payload_read_sized::<8>(ctx, v583);
    let mut v1328: u64 = v1327 << 1 as u64;
    let mut v1329: u64 = v1328
        .wrapping_add(20977682 as u64 as u64);
    let mut v1330: u64 = v1329 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v1209, v1330);
    let mut v1332: u32 = (v1195 as u64)
        .wrapping_add(920166531 as u64 as u64) as u32;
    let mut v1333: u64 = v1332 as u64;
    temari_payload_write_sized::<4>(ctx, v834, v1333);
    let mut v1335: u64 = temari_payload_read_sized::<4>(ctx, v983);
    let mut v1336: u64 = v1335
        .wrapping_mul(1965282366 as u64 as u64);
    let mut v1337: u64 = v1336
        .wrapping_add(2002899272 as u64 as u64);
    let mut v1338: u64 = v1337 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v551, v1338);
    let mut v1340: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v1341: u64 = temari_payload_read_sized::<8>(ctx, v1340);
    let mut v1342: u64 = v1341 & 4294967295 as u64 as u64;
    let mut v1343: u64 = v1342 ^ 2378214979 as u64 as u64;
    let mut v1344: u64 = v8
        .wrapping_add(18446744073709551080 as u64 as u64);
    let mut v1345: u64 = temari_payload_read_sized::<4>(ctx, v1344);
    let mut v1346: u64 = v1345 & 4294967295 as u64 as u64;
    let mut v1347: u64 = v1346 ^ 1278797577 as u64 as u64;
    let mut v1348: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v1349: u64 = temari_payload_read_sized::<8>(ctx, v1348);
    let mut v1350: u64 = v1349 & 4294967295 as u64 as u64;
    let mut v1351: u64 = v1350 ^ 1550976496 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v359, v1351);
    temari_payload_write_sized::<8>(ctx, v657, 9221102507113840636 as u64);
    let mut v1354: u64 = temari_payload_read_sized::<4>(ctx, v427);
    let mut v1355: u64 = v1354
        .wrapping_mul(33686018 as u64 as u64);
    let mut v1356: u64 = v1355 & 4294967294 as u64 as u64;
    let mut v1357: u64 = v8
        .wrapping_add(18446744073709550368 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1357, v1356);
    let mut v1359: u64 = temari_payload_read_sized::<8>(ctx, v438);
    let mut v1360: u64 = v1359 << 1 as u64;
    let mut v1361: u64 = v1360 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v750, v1361);
    let mut v1363: u64 = v8
        .wrapping_add(18446744073709550456 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1363, v1294);
    let mut v1365: u32 = (v1293 as u64)
        .wrapping_mul(905387356 as u64 as u64) as u32;
    let mut v1366: u64 = v1365 as u64;
    let mut v1367: u64 = v8
        .wrapping_add(18446744073709550312 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1367, v1366);
    let mut v1369: u64 = temari_payload_read_sized::<8>(ctx, v725);
    let mut v1370: u32 = v1369 as u32;
    let mut v1371: u32 = ((v1370 as u64) << 1 as u64)
        as u32;
    let mut v1372: u32 = (v1371 as u64)
        .wrapping_add(1417211350 as u64 as u64) as u32;
    let mut v1373: u8 = ((v1371
        > 2877755945 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v1374: u32 = (v1371 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v1375: u32 = (v1372 as u64 & v1374 as u64) as u32;
    let mut v1376: u8 = ((v1372 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1377: u8 = v1372 as u8;
    let mut v1378: u8 = (v1377 as u64 >> 4 as u64)
        as u8;
    let mut v1379: u8 = (v1378 as u64 ^ v1377 as u64) as u8;
    let mut v1380: u8 = (v1379 as u64 >> 2 as u64)
        as u8;
    let mut v1381: u8 = (v1380 as u64 ^ v1379 as u64) as u8;
    let mut v1382: u8 = (v1381 as u64 >> 1 as u64)
        as u8;
    let mut v1383: u8 = (v1382 as u64 ^ v1381 as u64) as u8;
    let mut v1384: u64 = v1372 as u64;
    temari_payload_write_sized::<4>(ctx, v685, v1384);
    let mut v1386: u64 = temari_payload_read_sized::<8>(ctx, v744);
    let mut v1387: u64 = v1386 << 1 as u64;
    let mut v1388: u64 = v1387 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v772, v1388);
    let mut v1390: u64 = temari_payload_read_sized::<8>(ctx, v452);
    let mut v1391: u64 = v1390 << 1 as u64;
    let mut v1392: u64 = v1391
        .wrapping_add(3242517210 as u64 as u64);
    let mut v1393: u64 = v1392 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v617, v1393);
    let mut v1395: u64 = temari_payload_read_sized::<8>(ctx, v845);
    let mut v1396: u64 = v1395 << 1 as u64;
    let mut v1397: u64 = v1396
        .wrapping_add(1880556352 as u64 as u64);
    let mut v1398: u64 = v1397 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v705, v1398);
    temari_payload_write_sized::<8>(ctx, v338, v1319);
    let mut v1401: u64 = v1319 << 1 as u64;
    let mut v1402: u64 = v1401 & 4294967292 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v924, v1402);
    let mut v1404: u64 = temari_payload_read_sized::<8>(ctx, v900);
    let mut v1405: u64 = v1404 << 1 as u64;
    let mut v1406: u64 = v1405
        .wrapping_add(3309617868 as u64 as u64);
    let mut v1407: u64 = v1406 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v1074, v1407);
    temari_payload_write_sized::<8>(ctx, v1200, v1096);
    let mut v1410: u32 = ((v1095 as u64) << 1 as u64)
        as u32;
    let mut v1411: u32 = (v1410 as u64)
        .wrapping_add(3464850964 as u64 as u64) as u32;
    let mut v1412: u64 = v1411 as u64;
    temari_payload_write_sized::<4>(ctx, v1239, v1412);
    temari_payload_write_sized::<8>(ctx, v331, v1252);
    let mut v1415: u32 = ((v1251 as u64) << 1 as u64)
        as u32;
    let mut v1416: u32 = (v1415 as u64)
        .wrapping_add(1424034902 as u64 as u64) as u32;
    let mut v1417: u64 = v1416 as u64;
    temari_payload_write_sized::<4>(ctx, v591, v1417);
    let mut v1419: u64 = v8
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v1420: u64 = temari_payload_read_sized::<8>(ctx, v1419);
    temari_payload_write_sized::<8>(ctx, v583, v1420);
    *p0 = v1262;
    *v1 = v1288;
    *v3 = v1420;
    *v4 = v1252;
    *v5 = v1294;
    *v6 = v1319;
    *v7 = v8;
    *v9 = v10;
    *v11 = v1343;
    *v12 = v1096;
    *v13 = v1333;
    *v14 = v1125;
    *v16 = 4294967296 as u64 as u64;
    *v17 = v1325;
    *v19 = v1264;
    *v20 = v1347;
    let mut v1438: u8 = ((v1383 as u64) << 2 as u64)
        as u8;
    let mut v1439: u8 = (v1438 as u64
        & 4 as u64 as u64) as u8;
    let mut v1440: u8 = v1373;
    let mut v1441: u8 = (v1439 as u64 | v1440 as u64) as u8;
    let mut v1442: u8 = (v1441 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v1443: u64 = v1442 as u64;
    let mut v1444: u64 = (if v1376 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1445: u32 = (v1372 as u64 >> 24 as u64)
        as u32;
    let mut v1446: u32 = (v1445 as u64
        & 128 as u64 as u64) as u32;
    let mut v1447: u64 = v1446 as u64;
    let mut v1448: u32 = (v1375 as u64 >> 20 as u64)
        as u32;
    let mut v1449: u32 = (v1448 as u64
        & 2048 as u64 as u64) as u32;
    let mut v1450: u64 = v1449 as u64;
    let mut v1451: u64 = v1444 | v1447;
    let mut v1452: u64 = v1451 | v1450;
    let mut v1453: u64 = v1452 | v1443;
    *v21 = v1453;
    *v22 = 2245 as u64 as u64;
    let mut v1456: u64 = v1262.wrapping_sub(p1);
    return v1456;
}
pub(crate) unsafe fn temari_payload_block_4063a0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v6
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v23, v18);
    let mut v25: u64 = v6
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<8>(ctx, v25);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27
        ^ 12080808863958804391 as u64 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v30: u64 = v28
        .wrapping_mul(9790516842526322222 as u64 as u64);
    let mut v31: u64 = v30
        & 12606939811791625756 as u64 as u64;
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32
        .wrapping_add(6303469905895812878 as u64 as u64);
    let mut v34: u64 = v33
        ^ 4416506840439607851 as u64 as u64;
    let mut v35: u64 = v33 << 1 as u64;
    let mut v36: u64 = v35
        & 15526314161304760300 as u64 as u64;
    let mut v37: u64 = v36
        ^ 9613078896757394344 as u64 as u64;
    let mut v38: u64 = v37.wrapping_add(v34);
    let mut v39: u64 = v38
        .wrapping_add(10683586993057171466 as u64 as u64);
    let mut v40: u64 = v39 >> 32 as u64;
    let mut v41: u64 = v40
        ^ 9367795368435449920 as u64 as u64;
    let mut v42: u64 = v40 << 1 as u64;
    let mut v43: u64 = v42 & 6437601150 as u64 as u64;
    let mut v44: u64 = v41.wrapping_add(v38);
    let mut v45: u64 = v44.wrapping_sub(v43);
    let mut v46: u64 = v45
        .wrapping_add(1315791624621721546 as u64 as u64);
    let mut v47: u64 = v46 >> 16 as u64;
    let mut v48: u64 = v46 >> 15 as u64;
    let mut v49: u64 = v47
        ^ 11674137550563836160 as u64 as u64;
    let mut v50: u64 = v48 & 74217021242878 as u64 as u64;
    let mut v51: u64 = v49.wrapping_add(v45);
    let mut v52: u64 = v51.wrapping_sub(v50);
    let mut v53: u64 = v52
        .wrapping_add(8088398147767437002 as u64 as u64);
    let mut v54: u64 = v53 >> 8 as u64;
    let mut v55: u64 = v53 >> 7 as u64;
    let mut v56: u64 = v54
        ^ 2316187283383329552 as u64 as u64;
    let mut v57: u64 = v56.wrapping_add(v52);
    let mut v58: u64 = v55
        & 123426639736584670 as u64 as u64;
    let mut v59: u64 = v57.wrapping_sub(v58);
    let mut v60: u64 = v59
        .wrapping_add(10231747547544756306 as u64 as u64);
    let mut v61: u32 = v60 as u32;
    let mut v62: u32 = ((v61 as u64) << 1 as u64)
        as u32;
    let mut v63: u32 = (v62 as u64)
        .wrapping_add(42142904 as u64 as u64) as u32;
    let mut v64: u32 = (v63 as u64
        & 159630636 as u64 as u64) as u32;
    let mut v65: u32 = (v61 as u64).wrapping_sub(v64 as u64) as u32;
    let mut v66: u64 = v60 << 2 as u64;
    let mut v67: u32 = (v65 as u64)
        .wrapping_add(503539954 as u64 as u64) as u32;
    let mut v68: u64 = v60 << 3 as u64;
    let mut v69: u64 = v68
        .wrapping_add(1259739968 as u64 as u64);
    let mut v70: u64 = v69 & 2114142496 as u64 as u64;
    let mut v71: u32 = v10 as u32;
    let mut v72: u32 = (v67 as u64 ^ v71 as u64) as u32;
    let mut v73: u64 = v72 as u64;
    let mut v74: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v74, v73);
    let mut v76: u64 = v66
        .wrapping_add(1686941234 as u64 as u64);
    let mut v77: u64 = v76.wrapping_sub(v70);
    let mut v78: u64 = v77 & 2948804304 as u64 as u64;
    let mut v79: u64 = v15
        .wrapping_add(2357276224 as u64 as u64);
    let mut v80: u64 = v79 & 4294967295 as u64 as u64;
    let mut v81: u64 = v78 ^ v80;
    let mut v82: u64 = v81 << 1 as u64;
    let mut v83: u64 = v82 & 243291424 as u64 as u64;
    let mut v84: u32 = v59 as u32;
    let mut v85: u32 = (v84 as u64)
        .wrapping_add(3695436730 as u64 as u64) as u32;
    let mut v86: u64 = v60 << 1 as u64;
    let mut v87: u64 = v86
        .wrapping_add(12982728740659303072 as u64 as u64);
    let mut v88: u64 = v87
        & 13729781793848801548 as u64 as u64;
    let mut v89: u64 = v81.wrapping_sub(v83);
    let mut v90: u32 = v89 as u32;
    let mut v91: u32 = (v90 as u64)
        .wrapping_add(3345246897 as u64 as u64) as u32;
    let mut v92: u64 = v60.wrapping_sub(v88);
    let mut v93: u64 = v92
        .wrapping_add(13356255267254052310 as u64 as u64);
    let mut v94: u32 = ((v65 as u64) << 2 as u64)
        as u32;
    let mut v95: u32 = (v94 as u64)
        .wrapping_add(2014159816 as u64 as u64) as u32;
    let mut v96: u32 = (v91 as u64
        ^ 3336841840 as u64 as u64) as u32;
    let mut v97: u32 = (v95 as u64
        ^ 319261272 as u64 as u64) as u32;
    let mut v98: u32 = ((v97 as u64) << 1 as u64)
        as u32;
    let mut v99: u32 = (v98 as u64
        & 1292817032 as u64 as u64) as u32;
    let mut v100: u32 = ((v96 as u64) << 1 as u64)
        as u32;
    let mut v101: u32 = v15 as u32;
    let mut v102: u32 = (v101 as u64)
        .wrapping_add(2793892166 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64).wrapping_add(v97 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64).wrapping_sub(v99 as u64)
        as u32;
    let mut v105: u32 = (v100 as u64
        & 419870080 as u64 as u64) as u32;
    let mut v106: u32 = (v104 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = v15
        .wrapping_add(18446744072195408976 as u64 as u64);
    let mut v109: u64 = v108 ^ v107;
    let mut v110: u64 = v109 << 1 as u64;
    let mut v111: u64 = v110 & 1560674560 as u64 as u64;
    let mut v112: u32 = (v96 as u64)
        .wrapping_add(212032194 as u64 as u64) as u32;
    let mut v113: u32 = (v112 as u64).wrapping_sub(v105 as u64)
        as u32;
    let mut v114: u32 = v93 as u32;
    let mut v115: u32 = ((v114 as u64) << 2 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64
        ^ 2482467352 as u64 as u64) as u32;
    let mut v117: u32 = ((v116 as u64) << 1 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        & 3448666816 as u64 as u64) as u32;
    let mut v119: u64 = v109.wrapping_sub(v111);
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = (v120 as u64)
        .wrapping_add(4005515690 as u64 as u64) as u32;
    let mut v122: u32 = (v101 as u64)
        .wrapping_add(3871817056 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64).wrapping_add(v116 as u64)
        as u32;
    let mut v124: u32 = (v123 as u64).wrapping_sub(v118 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v126: u64 = v125 as u64;
    let mut v127: u32 = (v85 as u64 ^ v113 as u64) as u32;
    let mut v128: u32 = (v127 as u64
        ^ 782439635 as u64 as u64) as u32;
    let mut v129: u64 = v15
        .wrapping_add(18446744071604077696 as u64 as u64);
    let mut v130: u64 = v129 ^ v126;
    let mut v131: u64 = v130 << 1 as u64;
    let mut v132: u32 = (v121 as u64
        ^ 4004281771 as u64 as u64) as u32;
    let mut v133: u64 = v131 & 1602231552 as u64 as u64;
    let mut v134: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v135: u64 = temari_payload_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v93 ^ v135;
    let mut v137: u64 = v136 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v134, v137);
    let mut v139: u64 = v93 ^ v33;
    let mut v140: u64 = v139
        ^ 13242102921904573558 as u64 as u64;
    let mut v141: u64 = v139 << 1 as u64;
    let mut v142: u64 = v141
        ^ 1188144611586631440 as u64 as u64;
    let mut v143: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v144: u64 = temari_payload_read_sized::<8>(ctx, v143);
    let mut v145: u64 = v142 & v144;
    let mut v146: u64 = v145.wrapping_add(v140);
    let mut v147: u32 = ((v128 as u64) << 1 as u64)
        as u32;
    let mut v148: u64 = v146
        .wrapping_add(4612820783297855490 as u64 as u64);
    let mut v149: u64 = v148 >> 32 as u64;
    let mut v150: u64 = v149 << 1 as u64;
    let mut v151: u64 = v130.wrapping_sub(v133);
    let mut v152: u32 = v151 as u32;
    let mut v153: u32 = (v152 as u64)
        .wrapping_add(4292087468 as u64 as u64) as u32;
    let mut v154: u64 = v150 & 5831856100 as u64 as u64;
    let mut v155: u32 = (v147 as u64
        & 2638410552 as u64 as u64) as u32;
    let mut v156: u32 = ((v132 as u64) << 1 as u64)
        as u32;
    let mut v157: u32 = (v156 as u64
        & 283915938 as u64 as u64) as u32;
    let mut v158: u64 = v149
        ^ 148672549187909645 as u64 as u64;
    let mut v159: u32 = (v153 as u64
        ^ 4021429836 as u64 as u64) as u32;
    let mut v160: u64 = v158.wrapping_add(v146);
    let mut v161: u64 = v160.wrapping_sub(v154);
    let mut v162: u64 = v161
        .wrapping_add(4464148234109945845 as u64 as u64);
    let mut v163: u64 = v162 >> 16 as u64;
    let mut v164: u64 = v162 >> 15 as u64;
    let mut v165: u64 = v163
        ^ 1116946037324775440 as u64 as u64;
    let mut v166: u64 = v165.wrapping_add(v161);
    let mut v167: u64 = v164
        & 456290479636446 as u64 as u64;
    let mut v168: u64 = v166.wrapping_sub(v167);
    let mut v169: u64 = v168
        .wrapping_add(3347202196785170405 as u64 as u64);
    let mut v170: u64 = v169 >> 8 as u64;
    let mut v171: u64 = v169 >> 7 as u64;
    let mut v172: u64 = v170
        ^ 12396164761462093064 as u64 as u64;
    let mut v173: u64 = v172.wrapping_add(v168);
    let mut v174: u64 = v171
        & 139598014198879726 as u64 as u64;
    let mut v175: u64 = v173.wrapping_sub(v174);
    let mut v176: u64 = v175 << 1 as u64;
    let mut v177: u64 = v176
        .wrapping_add(348818944355706298 as u64 as u64);
    let mut v178: u64 = v177
        & 2419565915391797910 as u64 as u64;
    let mut v179: u64 = v175
        .wrapping_add(10607564466728527912 as u64 as u64);
    let mut v180: u32 = ((v159 as u64) << 1 as u64)
        as u32;
    let mut v181: u64 = v179.wrapping_sub(v178);
    let mut v182: u32 = v181 as u32;
    let mut v183: u32 = ((v182 as u64) << 2 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64
        ^ 3810809132 as u64 as u64) as u32;
    let mut v185: u32 = (v101 as u64)
        .wrapping_add(1319205276 as u64 as u64) as u32;
    let mut v186: u32 = (v185 as u64).wrapping_add(v128 as u64)
        as u32;
    let mut v187: u32 = (v186 as u64).wrapping_sub(v155 as u64)
        as u32;
    let mut v188: u32 = ((v184 as u64) << 1 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64
        & 2925356200 as u64 as u64) as u32;
    let mut v190: u32 = (v101 as u64)
        .wrapping_add(2289441617 as u64 as u64) as u32;
    let mut v191: u32 = (v190 as u64).wrapping_add(v132 as u64)
        as u32;
    let mut v192: u32 = (v191 as u64).wrapping_sub(v157 as u64)
        as u32;
    let mut v193: u32 = (v101 as u64)
        .wrapping_add(3610161749 as u64 as u64) as u32;
    let mut v194: u32 = (v193 as u64).wrapping_add(v184 as u64)
        as u32;
    let mut v195: u32 = (v194 as u64).wrapping_sub(v189 as u64)
        as u32;
    let mut v196: u32 = (v195 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v197: u32 = (v180 as u64
        & 3519370496 as u64 as u64) as u32;
    let mut v198: u32 = (v196 as u64
        ^ 41954832 as u64 as u64) as u32;
    let mut v199: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = v20 as u32;
    let mut v201: u32 = (v187 as u64 ^ v200 as u64) as u32;
    let mut v202: u32 = (v199 as u64
        & 1484918016 as u64 as u64) as u32;
    let mut v203: u32 = (v198 as u64)
        .wrapping_add(2893141899 as u64 as u64) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_sub(v202 as u64)
        as u32;
    let mut v205: u64 = temari_payload_read_sized::<4>(ctx, v74);
    let mut v206: u32 = v205 as u32;
    let mut v207: u32 = (v192 as u64 ^ v206 as u64) as u32;
    let mut v208: u32 = (v204 as u64
        ^ 3103120331 as u64 as u64) as u32;
    let mut v209: u32 = ((v208 as u64) << 1 as u64)
        as u32;
    let mut v210: u32 = (v209 as u64
        & 990768640 as u64 as u64) as u32;
    let mut v211: u32 = (v208 as u64)
        .wrapping_add(497481472 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64).wrapping_sub(v210 as u64)
        as u32;
    let mut v213: u32 = (v201 as u64 ^ v212 as u64) as u32;
    let mut v214: u32 = (v213 as u64 ^ v182 as u64) as u32;
    let mut v215: u64 = v214 as u64;
    let mut v216: u64 = v181
        ^ 1209782957695898955 as u64 as u64;
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = ((v217 as u64) << 1 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64)
        .wrapping_add(532514280 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64
        & 319587820 as u64 as u64) as u32;
    let mut v221: u32 = (v217 as u64).wrapping_sub(v220 as u64)
        as u32;
    let mut v222: u32 = (v221 as u64)
        .wrapping_add(2036663786 as u64 as u64) as u32;
    let mut v223: u32 = ((v222 as u64) << 2 as u64)
        as u32;
    let mut v224: u32 = (v223 as u64
        ^ 639175640 as u64 as u64) as u32;
    let mut v225: u32 = ((v224 as u64) << 1 as u64)
        as u32;
    let mut v226: u32 = (v225 as u64
        & 498504376 as u64 as u64) as u32;
    let mut v227: u64 = v216 << 1 as u64;
    let mut v228: u64 = v227
        .wrapping_add(1149215024057355216 as u64 as u64);
    let mut v229: u64 = v228
        & 1725296634275693698 as u64 as u64;
    let mut v230: u64 = v216.wrapping_sub(v229);
    let mut v231: u32 = (v224 as u64)
        .wrapping_add(249252188 as u64 as u64) as u32;
    let mut v232: u32 = (v231 as u64).wrapping_sub(v226 as u64)
        as u32;
    let mut v233: u64 = v230
        .wrapping_add(11813549370628147241 as u64 as u64);
    let mut v234: u32 = v233 as u32;
    let mut v235: u32 = ((v234 as u64) << 2 as u64)
        as u32;
    let mut v236: u32 = (v235 as u64
        ^ 3025930500 as u64 as u64) as u32;
    let mut v237: u32 = (v232 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v238: u32 = ((v236 as u64) << 1 as u64)
        as u32;
    let mut v239: u32 = (v238 as u64
        & 360474936 as u64 as u64) as u32;
    let mut v240: u32 = (v237 as u64
        ^ 662841472 as u64 as u64) as u32;
    let mut v241: u32 = (v101 as u64)
        .wrapping_add(2327721118 as u64 as u64) as u32;
    let mut v242: u32 = (v241 as u64).wrapping_add(v236 as u64)
        as u32;
    let mut v243: u32 = (v242 as u64).wrapping_sub(v239 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v245: u32 = ((v240 as u64) << 1 as u64)
        as u32;
    let mut v246: u32 = (v101 as u64)
        .wrapping_add(2269318144 as u64 as u64) as u32;
    let mut v247: u32 = (v244 as u64 ^ v246 as u64) as u32;
    let mut v248: u32 = ((v247 as u64) << 1 as u64)
        as u32;
    let mut v249: u32 = (v245 as u64
        & 218235936 as u64 as u64) as u32;
    let mut v250: u32 = (v248 as u64
        & 142757280 as u64 as u64) as u32;
    let mut v251: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v252: u32 = (v240 as u64)
        .wrapping_add(3333505818 as u64 as u64) as u32;
    let mut v253: u32 = (v252 as u64).wrapping_sub(v249 as u64)
        as u32;
    let mut v254: u32 = (v247 as u64)
        .wrapping_add(2219157245 as u64 as u64) as u32;
    let mut v255: u32 = (v254 as u64).wrapping_sub(v250 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64
        ^ 2362306430 as u64 as u64) as u32;
    let mut v257: u32 = (v253 as u64
        ^ 2796635096 as u64 as u64) as u32;
    let mut v258: u32 = ((v256 as u64) << 1 as u64)
        as u32;
    let mut v259: u32 = (v258 as u64
        & 2234921796 as u64 as u64) as u32;
    let mut v260: u32 = (v256 as u64)
        .wrapping_add(1117460902 as u64 as u64) as u32;
    let mut v261: u32 = (v260 as u64).wrapping_sub(v259 as u64)
        as u32;
    let mut v262: u32 = (v261 as u64 ^ v234 as u64) as u32;
    let mut v263: u64 = v262 as u64;
    let mut v264: u64 = v233 ^ v33;
    let mut v265: u32 = ((v257 as u64) << 1 as u64)
        as u32;
    let mut v266: u64 = v264
        ^ 17968295533390868658 as u64 as u64;
    let mut v267: u32 = (v265 as u64
        & 556444384 as u64 as u64) as u32;
    let mut v268: u64 = v264 << 1 as u64;
    let mut v269: u64 = v268
        & 5457747021706279930 as u64 as u64;
    let mut v270: u64 = v269
        ^ 650071763815733914 as u64 as u64;
    let mut v271: u64 = v270.wrapping_add(v266);
    let mut v272: u64 = v271
        .wrapping_add(6494498526001635843 as u64 as u64);
    let mut v273: u64 = v272 >> 32 as u64;
    let mut v274: u64 = v273 << 1 as u64;
    let mut v275: u64 = v274 & 8466954696 as u64 as u64;
    let mut v276: u64 = v273
        ^ 9805766853474796315 as u64 as u64;
    let mut v277: u64 = v276.wrapping_add(v271);
    let mut v278: u64 = v277.wrapping_sub(v275);
    let mut v279: u64 = v278
        .wrapping_add(15135475746236391144 as u64 as u64);
    let mut v280: u32 = (v101 as u64)
        .wrapping_add(2427802993 as u64 as u64) as u32;
    let mut v281: u32 = (v280 as u64).wrapping_add(v257 as u64)
        as u32;
    let mut v282: u32 = (v281 as u64).wrapping_sub(v267 as u64)
        as u32;
    let mut v283: u64 = v279 >> 16 as u64;
    let mut v284: u64 = v279 >> 15 as u64;
    let mut v285: u64 = v283
        ^ 13929761763923861648 as u64 as u64;
    let mut v286: u64 = v285.wrapping_add(v278);
    let mut v287: u64 = v284
        & 306717019586270 as u64 as u64;
    let mut v288: u64 = v286.wrapping_sub(v287);
    let mut v289: u64 = v288
        .wrapping_add(1205713982312529496 as u64 as u64);
    let mut v290: u64 = v289 >> 8 as u64;
    let mut v291: u64 = v289 >> 7 as u64;
    let mut v292: u64 = v290
        ^ 14416312682982473862 as u64 as u64;
    let mut v293: u64 = v292.wrapping_add(v288);
    let mut v294: u64 = v291
        & 134527437282082546 as u64 as u64;
    let mut v295: u64 = v293.wrapping_sub(v294);
    let mut v296: u64 = v295
        .wrapping_add(9584357246866257396 as u64 as u64);
    let mut v297: u32 = (v207 as u64 ^ v282 as u64) as u32;
    let mut v298: u32 = (v297 as u64 ^ v222 as u64) as u32;
    let mut v299: u64 = v298 as u64;
    let mut v300: u32 = v296 as u32;
    let mut v301: u32 = ((v300 as u64) << 3 as u64)
        as u32;
    let mut v302: u32 = (v301 as u64)
        .wrapping_add(23740144 as u64 as u64) as u32;
    let mut v303: u32 = (v302 as u64
        & 24719512 as u64 as u64) as u32;
    let mut v304: u64 = v296 << 2 as u64;
    let mut v305: u64 = v304.wrapping_add(v15);
    let mut v306: u32 = v305 as u32;
    let mut v307: u32 = (v306 as u64)
        .wrapping_add(2993797062 as u64 as u64) as u32;
    let mut v308: u32 = (v307 as u64).wrapping_sub(v303 as u64)
        as u32;
    let mut v309: u32 = (v308 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v310: u32 = (v309 as u64
        ^ 767633040 as u64 as u64) as u32;
    let mut v311: u32 = ((v310 as u64) << 1 as u64)
        as u32;
    let mut v312: u32 = (v311 as u64
        & 1225151648 as u64 as u64) as u32;
    let mut v313: u32 = ((v300 as u64) << 1 as u64)
        as u32;
    let mut v314: u32 = (v313 as u64)
        .wrapping_add(949491108 as u64 as u64) as u32;
    let mut v315: u32 = (v314 as u64
        & 1872481742 as u64 as u64) as u32;
    let mut v316: u32 = (v310 as u64)
        .wrapping_add(3029052283 as u64 as u64) as u32;
    let mut v317: u32 = (v316 as u64).wrapping_sub(v312 as u64)
        as u32;
    let mut v318: u32 = (v300 as u64).wrapping_sub(v315 as u64)
        as u32;
    let mut v319: u32 = (v318 as u64)
        .wrapping_add(3558470073 as u64 as u64) as u32;
    let mut v320: u32 = ((v319 as u64) << 2 as u64)
        as u32;
    let mut v321: u32 = (v320 as u64
        ^ 3744963484 as u64 as u64) as u32;
    let mut v322: u32 = (v317 as u64
        ^ 2580531053 as u64 as u64) as u32;
    let mut v323: u32 = ((v321 as u64) << 1 as u64)
        as u32;
    let mut v324: u32 = (v323 as u64
        & 2645826400 as u64 as u64) as u32;
    let mut v325: u32 = (v321 as u64)
        .wrapping_add(1322913200 as u64 as u64) as u32;
    let mut v326: u32 = (v325 as u64).wrapping_sub(v324 as u64)
        as u32;
    let mut v327: u32 = ((v322 as u64) << 1 as u64)
        as u32;
    let mut v328: u32 = (v327 as u64
        & 3055360332 as u64 as u64) as u32;
    let mut v329: u32 = (v322 as u64)
        .wrapping_add(3677260975 as u64 as u64) as u32;
    let mut v330: u32 = (v329 as u64).wrapping_sub(v328 as u64)
        as u32;
    let mut v331: u32 = v295 as u32;
    let mut v332: u32 = (v331 as u64)
        .wrapping_add(2018819538 as u64 as u64) as u32;
    let mut v333: u32 = (v326 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v334: u32 = (v333 as u64
        ^ 746594384 as u64 as u64) as u32;
    let mut v335: u32 = ((v334 as u64) << 1 as u64)
        as u32;
    let mut v336: u32 = (v335 as u64
        & 117702944 as u64 as u64) as u32;
    let mut v337: u32 = (v334 as u64)
        .wrapping_add(59392447 as u64 as u64) as u32;
    let mut v338: u32 = (v337 as u64).wrapping_sub(v336 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64
        ^ 1100631479 as u64 as u64) as u32;
    let mut v340: u32 = ((v339 as u64) << 1 as u64)
        as u32;
    let mut v341: u32 = (v340 as u64
        & 2299281104 as u64 as u64) as u32;
    let mut v342: u32 = (v339 as u64)
        .wrapping_add(1151737709 as u64 as u64) as u32;
    let mut v343: u32 = (v342 as u64).wrapping_sub(v341 as u64)
        as u32;
    let mut v344: u64 = v296 << 1 as u64;
    let mut v345: u64 = v344
        .wrapping_add(13205378359327300492 as u64 as u64);
    let mut v346: u64 = v345
        & 12536675563935926762 as u64 as u64;
    let mut v347: u32 = (v332 as u64 ^ v330 as u64) as u32;
    let mut v348: u32 = (v347 as u64
        ^ 3677081193 as u64 as u64) as u32;
    let mut v349: u64 = v296.wrapping_sub(v346);
    let mut v350: u32 = ((v348 as u64) << 1 as u64)
        as u32;
    let mut v351: u64 = v349
        .wrapping_add(12871026961631613627 as u64 as u64);
    let mut v352: u32 = (v350 as u64
        & 7683158 as u64 as u64) as u32;
    let mut v353: u32 = (v348 as u64)
        .wrapping_add(3841579 as u64 as u64) as u32;
    let mut v354: u32 = (v353 as u64).wrapping_sub(v352 as u64)
        as u32;
    let mut v355: u32 = v351 as u32;
    let mut v356: u32 = ((v355 as u64) << 2 as u64)
        as u32;
    let mut v357: u32 = (v356 as u64
        ^ 2842760148 as u64 as u64) as u32;
    let mut v358: u32 = ((v357 as u64) << 1 as u64)
        as u32;
    let mut v359: u32 = (v358 as u64
        & 2314111208 as u64 as u64) as u32;
    let mut v360: u32 = (v101 as u64)
        .wrapping_add(3304539254 as u64 as u64) as u32;
    let mut v361: u32 = (v360 as u64).wrapping_add(v357 as u64)
        as u32;
    let mut v362: u32 = (v361 as u64).wrapping_sub(v359 as u64)
        as u32;
    let mut v363: u32 = (v362 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v364: u64 = v363 as u64;
    let mut v365: u32 = (v101 as u64)
        .wrapping_add(2789224064 as u64 as u64) as u32;
    let mut v366: u64 = temari_payload_read_sized::<4>(ctx, v134);
    let mut v367: u32 = v366 as u32;
    let mut v368: u32 = (v363 as u64 ^ v365 as u64) as u32;
    let mut v369: u32 = ((v368 as u64) << 1 as u64)
        as u32;
    let mut v370: u32 = (v369 as u64
        & 134235520 as u64 as u64) as u32;
    let mut v371: u32 = (v368 as u64)
        .wrapping_add(68957131 as u64 as u64) as u32;
    let mut v372: u32 = (v371 as u64).wrapping_sub(v370 as u64)
        as u32;
    let mut v373: u32 = (v372 as u64
        ^ 71276871 as u64 as u64) as u32;
    let mut v374: u32 = ((v373 as u64) << 1 as u64)
        as u32;
    let mut v375: u32 = (v374 as u64
        & 4110823960 as u64 as u64) as u32;
    let mut v376: u32 = (v373 as u64)
        .wrapping_add(2056984876 as u64 as u64) as u32;
    let mut v377: u32 = (v376 as u64).wrapping_sub(v375 as u64)
        as u32;
    let mut v378: u32 = (v101 as u64)
        .wrapping_add(3907693186 as u64 as u64) as u32;
    let mut v379: u32 = (v378 as u64).wrapping_add(v159 as u64)
        as u32;
    let mut v380: u32 = (v379 as u64).wrapping_sub(v197 as u64)
        as u32;
    let mut v381: u64 = temari_payload_read_sized::<8>(ctx, v23);
    let mut v382: u32 = (v380 as u64 ^ v367 as u64) as u32;
    let mut v383: u32 = (v382 as u64 ^ v377 as u64) as u32;
    let mut v384: u32 = (v383 as u64 ^ v262 as u64) as u32;
    let mut v385: u32 = (v384 as u64 ^ v355 as u64) as u32;
    let mut v386: u64 = v381 << 32 as u64;
    let mut v387: u64 = v381
        .wrapping_add(8 as u64 as u64);
    let mut v388: u64 = v387 & 4294967295 as u64 as u64;
    let mut v389: u32 = (v319 as u64 ^ v343 as u64) as u32;
    let mut v390: u32 = (v389 as u64 ^ v298 as u64) as u32;
    let mut v391: u32 = (v390 as u64
        ^ 3433830145 as u64 as u64) as u32;
    let mut v392: u64 = v391 as u64;
    let mut v393: u32 = (v214 as u64 ^ v354 as u64) as u32;
    let mut v394: u32 = (v393 as u64
        ^ 2062681596 as u64 as u64) as u32;
    let mut v395: u64 = v394 as u64;
    let mut v396: u64 = (v386 as i64 >> 30 as u64)
        as u64;
    let mut v397: u64 = v396.wrapping_add(v251);
    let mut v398: u64 = temari_payload_read_sized::<4>(ctx, v397);
    let mut v399: u64 = v398 << 32 as u64;
    let mut v400: u64 = (v399 as i64 >> 32 as u64)
        as u64;
    let mut v401: u64 = p1
        .wrapping_add(4219808 as u64 as u64);
    let mut v402: u64 = v400.wrapping_add(v401);
    let mut v403: u32 = (v385 as u64
        ^ 1620169045 as u64 as u64) as u32;
    let mut v404: u8 = ((v385 == 1620169045 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v405: u8 = v403 as u8;
    let mut v406: u8 = (v405 as u64 >> 4 as u64)
        as u8;
    let mut v407: u8 = (v406 as u64 ^ v405 as u64) as u8;
    let mut v408: u8 = (v407 as u64 >> 2 as u64)
        as u8;
    let mut v409: u8 = (v408 as u64 ^ v407 as u64) as u8;
    let mut v410: u8 = (v409 as u64 >> 1 as u64)
        as u8;
    let mut v411: u8 = (v410 as u64 ^ v409 as u64) as u8;
    let mut v412: u64 = v403 as u64;
    temari_payload_write_sized::<4>(ctx, v134, v412);
    let mut v414: u64 = v402.wrapping_sub(p1);
    *p0 = v351;
    *v0 = v299;
    *v1 = v402;
    *v2 = v401;
    *v3 = v364;
    *v4 = v412;
    *v5 = v6;
    *v7 = v8;
    *v9 = v392;
    *v11 = v263;
    *v12 = v215;
    *v13 = v251;
    *v14 = v15;
    *v16 = 4541500942 as u64 as u64;
    *v17 = v388;
    *v19 = v395;
    let mut v431: u8 = ((v411 as u64) << 2 as u64)
        as u8;
    let mut v432: u8 = (v431 as u64
        & 4 as u64 as u64) as u8;
    let mut v433: u8 = (v432 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v434: u64 = v433 as u64;
    let mut v435: u64 = (if v404 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v436: u32 = (v385 as u64 >> 24 as u64)
        as u32;
    let mut v437: u32 = (v436 as u64
        & 128 as u64 as u64) as u32;
    let mut v438: u64 = v437 as u64;
    let mut v439: u64 = v435 | v438;
    let mut v440: u64 = v439 | v434;
    *v21 = v440;
    *v22 = 2245 as u64 as u64;
    return v414;
}
pub(crate) unsafe fn temari_payload_block_406c24(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = *p0;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v7
        .wrapping_add(18446744073709551224 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v27: u32 = v26 as u32;
    let mut v28: u32 = (v27 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v29: u64 = v7
        .wrapping_add(18446744073709550368 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = (v31 as u64
        & 661816430 as u64 as u64) as u32;
    let mut v33: u32 = (v28 as u64).wrapping_sub(v32 as u64) as u32;
    let mut v34: u64 = v7
        .wrapping_add(18446744073709550736 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<8>(ctx, v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u64 = v7
        .wrapping_add(18446744073709550296 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<4>(ctx, v37);
    let mut v39: u32 = v38 as u32;
    let mut v40: u64 = v7
        .wrapping_add(18446744073709550336 as u64 as u64);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 & 3212713376 as u64 as u64;
    let mut v43: u64 = v7
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v44.wrapping_sub(v42);
    let mut v46: u64 = v45 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v43, v46);
    let mut v48: u64 = v7
        .wrapping_add(18446744073709550304 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<4>(ctx, v48);
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = (v50 as u64)
        .wrapping_add(962446569 as u64 as u64) as u32;
    let mut v52: u64 = v7
        .wrapping_add(18446744073709550928 as u64 as u64);
    let mut v53: u64 = temari_payload_read_sized::<4>(ctx, v52);
    let mut v54: u32 = v53 as u32;
    let mut v55: u32 = (v51 as u64 ^ v54 as u64) as u32;
    let mut v56: u64 = v55 as u64;
    let mut v57: u64 = v7
        .wrapping_add(18446744073709550312 as u64 as u64);
    let mut v58: u64 = temari_payload_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 & 2752579120 as u64 as u64;
    let mut v60: u64 = v7
        .wrapping_add(18446744073709550456 as u64 as u64);
    let mut v61: u64 = temari_payload_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_mul(2600177326 as u64 as u64);
    let mut v63: u64 = v7
        .wrapping_add(18446744073709550328 as u64 as u64);
    let mut v64: u64 = temari_payload_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 & 128345898 as u64 as u64;
    let mut v66: u64 = v7
        .wrapping_add(18446744073709550648 as u64 as u64);
    let mut v67: u64 = temari_payload_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v67.wrapping_sub(v65);
    let mut v69: u64 = v7
        .wrapping_add(18446744073709550600 as u64 as u64);
    let mut v70: u64 = temari_payload_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v68 ^ v70;
    let mut v72: u64 = v7
        .wrapping_add(18446744073709550488 as u64 as u64);
    let mut v73: u64 = temari_payload_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 & 1168068716 as u64 as u64;
    let mut v75: u64 = v7
        .wrapping_add(18446744073709550344 as u64 as u64);
    let mut v76: u64 = temari_payload_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v76.wrapping_sub(v74);
    let mut v78: u64 = v71 ^ v77;
    let mut v79: u64 = v78 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v75, v79);
    let mut v81: u64 = v20
        .wrapping_add(4294967293 as u64 as u64);
    let mut v82: u64 = v81 & 4294967295 as u64 as u64;
    let mut v83: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v83, v82);
    let mut v85: u64 = v7
        .wrapping_add(18446744073709551256 as u64 as u64);
    let mut v86: u64 = temari_payload_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v86
        .wrapping_add(566534900 as u64 as u64);
    let mut v88: u64 = v87 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v85, v88);
    let mut v90: u32 = (v36 as u64)
        .wrapping_add(2101379427 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64).wrapping_sub(v39 as u64) as u32;
    let mut v92: u64 = v7
        .wrapping_add(18446744073709550664 as u64 as u64);
    let mut v93: u64 = temari_payload_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v7
        .wrapping_add(18446744073709550352 as u64 as u64);
    let mut v95: u64 = temari_payload_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 ^ v93;
    let mut v97: u64 = v96 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v94, v97);
    let mut v99: u64 = v7
        .wrapping_add(18446744073709550808 as u64 as u64);
    let mut v100: u64 = temari_payload_read_sized::<4>(ctx, v99);
    let mut v101: u64 = v7
        .wrapping_add(18446744073709551392 as u64 as u64);
    let mut v102: u64 = temari_payload_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 ^ v100;
    let mut v104: u64 = v103 & 4294967295 as u64 as u64;
    let mut v105: u64 = v7
        .wrapping_add(18446744073709550192 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v105, v104);
    let mut v107: u64 = v7
        .wrapping_add(18446744073709550160 as u64 as u64);
    let mut v108: u64 = temari_payload_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108 ^ v103;
    let mut v110: u64 = v109 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v107, v110);
    let mut v112: u64 = v7
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v113: u64 = temari_payload_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113
        .wrapping_add(3865290784 as u64 as u64);
    let mut v115: u64 = v114 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v112, v115);
    let mut v117: u64 = v7
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v118: u64 = temari_payload_read_sized::<8>(ctx, v117);
    let mut v119: u64 = v118
        .wrapping_add(523271865 as u64 as u64);
    let mut v120: u64 = v119 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v117, v120);
    let mut v122: u64 = v7
        .wrapping_add(18446744073709550216 as u64 as u64);
    let mut v123: u64 = temari_payload_read_sized::<4>(ctx, v122);
    let mut v124: u64 = v123
        .wrapping_add(1528527326 as u64 as u64);
    let mut v125: u64 = v124 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v122, v125);
    let mut v127: u64 = v7
        .wrapping_add(18446744073709551008 as u64 as u64);
    let mut v128: u64 = temari_payload_read_sized::<8>(ctx, v127);
    let mut v129: u64 = v128
        .wrapping_add(3053445966 as u64 as u64);
    let mut v130: u64 = v129 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v127, v130);
    let mut v132: u64 = v7
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v133: u64 = temari_payload_read_sized::<8>(ctx, v132);
    let mut v134: u64 = v133
        .wrapping_add(3808683353 as u64 as u64);
    let mut v135: u64 = v134 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v132, v135);
    let mut v137: u64 = v7
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v138: u64 = temari_payload_read_sized::<8>(ctx, v137);
    let mut v139: u64 = v138
        .wrapping_add(890657919 as u64 as u64);
    let mut v140: u64 = v139 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v137, v140);
    let mut v142: u64 = v7
        .wrapping_add(18446744073709551208 as u64 as u64);
    let mut v143: u64 = temari_payload_read_sized::<8>(ctx, v142);
    let mut v144: u64 = v143
        .wrapping_add(1096335198 as u64 as u64);
    let mut v145: u64 = v144 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v142, v145);
    let mut v147: u64 = v7
        .wrapping_add(18446744073709550320 as u64 as u64);
    let mut v148: u64 = temari_payload_read_sized::<4>(ctx, v147);
    let mut v149: u64 = v148
        .wrapping_add(1917152440 as u64 as u64);
    let mut v150: u64 = v149 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v147, v150);
    let mut v152: u64 = v7
        .wrapping_add(18446744073709550768 as u64 as u64);
    let mut v153: u64 = temari_payload_read_sized::<8>(ctx, v152);
    let mut v154: u64 = v153
        .wrapping_add(963765509 as u64 as u64);
    let mut v155: u64 = v154 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v152, v155);
    let mut v157: u64 = v7
        .wrapping_add(18446744073709550544 as u64 as u64);
    let mut v158: u64 = temari_payload_read_sized::<4>(ctx, v157);
    let mut v159: u32 = v158 as u32;
    let mut v160: u32 = (v159 as u64
        & 1840333060 as u64 as u64) as u32;
    let mut v161: u64 = v7
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v162: u64 = temari_payload_read_sized::<4>(ctx, v161);
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = (v163 as u64).wrapping_sub(v160 as u64)
        as u32;
    let mut v165: u64 = v7
        .wrapping_add(18446744073709550696 as u64 as u64);
    let mut v166: u64 = temari_payload_read_sized::<4>(ctx, v165);
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = (v164 as u64 ^ v167 as u64) as u32;
    let mut v169: u64 = v168 as u64;
    let mut v170: u64 = v7
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v171: u64 = temari_payload_read_sized::<4>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = (v172 as u64)
        .wrapping_mul(3130124831 as u64 as u64) as u32;
    let mut v174: u64 = v7
        .wrapping_add(18446744073709550376 as u64 as u64);
    let mut v175: u64 = temari_payload_read_sized::<4>(ctx, v174);
    let mut v176: u32 = v175 as u32;
    let mut v177: u32 = (v176 as u64
        & 3360007598 as u64 as u64) as u32;
    let mut v178: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v179: u64 = temari_payload_read_sized::<8>(ctx, v178);
    let mut v180: u64 = v179
        .wrapping_add(2628881344 as u64 as u64);
    let mut v181: u64 = v180 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v178, v181);
    let mut v183: u64 = v7
        .wrapping_add(18446744073709550640 as u64 as u64);
    let mut v184: u64 = temari_payload_read_sized::<8>(ctx, v183);
    let mut v185: u64 = v7
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v186: u64 = temari_payload_read_sized::<4>(ctx, v185);
    let mut v187: u64 = v186 ^ v184;
    let mut v188: u64 = v7
        .wrapping_add(18446744073709550776 as u64 as u64);
    let mut v189: u64 = temari_payload_read_sized::<4>(ctx, v188);
    let mut v190: u64 = v189 & 4294967295 as u64 as u64;
    let mut v191: u64 = v190 ^ 2045079272 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v188, v191);
    let mut v193: u64 = v7
        .wrapping_add(18446744073709551312 as u64 as u64);
    let mut v194: u64 = temari_payload_read_sized::<4>(ctx, v193);
    let mut v195: u64 = v194 & 4294967295 as u64 as u64;
    let mut v196: u64 = v195 ^ 2560451792 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v193, v196);
    let mut v198: u32 = (v33 as u64)
        .wrapping_add(330908215 as u64 as u64) as u32;
    let mut v199: u64 = v198 as u64;
    let mut v200: u64 = v7
        .wrapping_add(18446744073709550656 as u64 as u64);
    let mut v201: u64 = temari_payload_read_sized::<4>(ctx, v200);
    let mut v202: u64 = v201 & 1133069800 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v200, v202);
    temari_payload_write_sized::<4>(ctx, v170, v199);
    let mut v205: u32 = (v91 as u64 ^ v198 as u64) as u32;
    let mut v206: u64 = v205 as u64;
    temari_payload_write_sized::<8>(ctx, v34, v206);
    let mut v208: u64 = v7
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v209: u64 = temari_payload_read_sized::<4>(ctx, v208);
    let mut v210: u64 = v209 >> 1 as u64;
    let mut v211: u64 = v210 & 2147483647 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v25, v211);
    let mut v213: u64 = v7
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v214: u64 = temari_payload_read_sized::<8>(ctx, v213);
    let mut v215: u64 = v7
        .wrapping_add(18446744073709551016 as u64 as u64);
    let mut v216: u64 = temari_payload_read_sized::<4>(ctx, v215);
    let mut v217: u64 = v216 ^ v214;
    let mut v218: u64 = v217 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v213, v218);
    let mut v220: u64 = v62.wrapping_sub(v59);
    let mut v221: u64 = v220
        .wrapping_add(1376289560 as u64 as u64);
    let mut v222: u64 = v221 & 4294967294 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v92, v222);
    let mut v224: u64 = v7
        .wrapping_add(18446744073709550888 as u64 as u64);
    let mut v225: u64 = temari_payload_read_sized::<4>(ctx, v224);
    let mut v226: u64 = v225 & 2018402922 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v224, v226);
    let mut v228: u64 = v7
        .wrapping_add(18446744073709550800 as u64 as u64);
    let mut v229: u64 = temari_payload_read_sized::<4>(ctx, v228);
    let mut v230: u64 = v229 & 1046543730 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v228, v230);
    let mut v232: u64 = v7
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v233: u64 = temari_payload_read_sized::<4>(ctx, v232);
    let mut v234: u64 = v233 & 3057054652 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v232, v234);
    let mut v236: u64 = v7
        .wrapping_add(18446744073709550864 as u64 as u64);
    let mut v237: u64 = temari_payload_read_sized::<4>(ctx, v236);
    let mut v238: u64 = v237 & 2864374722 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v236, v238);
    let mut v240: u64 = v7
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v241: u64 = temari_payload_read_sized::<4>(ctx, v240);
    let mut v242: u64 = v241 & 1441843058 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v240, v242);
    let mut v244: u64 = v7
        .wrapping_add(18446744073709550896 as u64 as u64);
    let mut v245: u64 = temari_payload_read_sized::<4>(ctx, v244);
    let mut v246: u64 = v245 & 1781315836 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v244, v246);
    temari_payload_write_sized::<4>(ctx, v52, v56);
    let mut v249: u32 = (v55 as u64
        ^ 132116361 as u64 as u64) as u32;
    let mut v250: u64 = v249 as u64;
    let mut v251: u64 = v7
        .wrapping_add(18446744073709550080 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v251, v250);
    let mut v253: u64 = v7
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v254: u64 = temari_payload_read_sized::<4>(ctx, v253);
    let mut v255: u64 = v254 & 3178019824 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v253, v255);
    let mut v257: u64 = v7
        .wrapping_add(18446744073709550960 as u64 as u64);
    let mut v258: u64 = temari_payload_read_sized::<4>(ctx, v257);
    let mut v259: u64 = v258 & 3834304880 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v257, v259);
    let mut v261: u64 = v7
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v262: u64 = temari_payload_read_sized::<4>(ctx, v261);
    let mut v263: u64 = v262 & 2757647350 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v261, v263);
    let mut v265: u32 = (v173 as u64)
        .wrapping_add(2681453435 as u64 as u64) as u32;
    let mut v266: u32 = (v265 as u64).wrapping_sub(v177 as u64)
        as u32;
    let mut v267: u32 = (v266 as u64 ^ v168 as u64) as u32;
    let mut v268: u64 = v267 as u64;
    let mut v269: u64 = v7
        .wrapping_add(18446744073709550024 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v269, v268);
    let mut v271: u64 = v7
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v272: u64 = temari_payload_read_sized::<4>(ctx, v271);
    let mut v273: u64 = v272 & 3833727786 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v271, v273);
    let mut v275: u64 = v7
        .wrapping_add(18446744073709550048 as u64 as u64);
    let mut v276: u64 = temari_payload_read_sized::<4>(ctx, v275);
    let mut v277: u64 = v187 ^ v276;
    let mut v278: u64 = v277 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v183, v278);
    let mut v280: u64 = v7
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v281: u64 = temari_payload_read_sized::<8>(ctx, v280);
    let mut v282: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v282, v281);
    let mut v284: u64 = v20 << 32 as u64;
    let mut v285: u64 = (v284 as i64 >> 30 as u64)
        as u64;
    let mut v286: u64 = v285.wrapping_add(v15);
    let mut v287: u64 = temari_payload_read_sized::<4>(ctx, v286);
    let mut v288: u64 = v287 << 32 as u64;
    let mut v289: u64 = (v288 as i64 >> 32 as u64)
        as u64;
    let mut v290: u64 = p1
        .wrapping_add(4221988 as u64 as u64);
    let mut v291: u64 = v289.wrapping_add(v290);
    let mut v292: u8 = ((v291 < v290) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v293: u64 = (18446744073705329627 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v294: u64 = v293 ^ v289;
    let mut v295: u64 = v291 ^ v290;
    let mut v296: u64 = v295 & v294;
    let mut v297: u8 = ((v291 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v298: u8 = v291 as u8;
    let mut v299: u8 = (v298 as u64 >> 4 as u64)
        as u8;
    let mut v300: u8 = (v299 as u64 ^ v298 as u64) as u8;
    let mut v301: u8 = (v300 as u64 >> 2 as u64)
        as u8;
    let mut v302: u8 = (v301 as u64 ^ v300 as u64) as u8;
    let mut v303: u8 = (v302 as u64 >> 1 as u64)
        as u8;
    let mut v304: u8 = (v303 as u64 ^ v302 as u64) as u8;
    let mut v305: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v306: u64 = v11 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v305, v306);
    let mut v308: u64 = v22 & 4294967295 as u64 as u64;
    let mut v309: u64 = v291.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v268;
    *v2 = v289;
    *v3 = v291;
    *v4 = v250;
    *v5 = v278;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v169;
    *v13 = 4294967296 as u64 as u64;
    *v14 = v15;
    *v16 = v17;
    *v18 = v308;
    *v19 = v20;
    *v21 = v22;
    let mut v326: u8 = ((v304 as u64) << 2 as u64)
        as u8;
    let mut v327: u8 = (v326 as u64
        & 4 as u64 as u64) as u8;
    let mut v328: u8 = v292;
    let mut v329: u8 = (v327 as u64 | v328 as u64) as u8;
    let mut v330: u8 = (v329 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v331: u64 = v330 as u64;
    let mut v332: u64 = (if v297 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v333: u64 = v291 >> 56 as u64;
    let mut v334: u64 = v333 & 128 as u64 as u64;
    let mut v335: u64 = v296 >> 52 as u64;
    let mut v336: u64 = v335 & 2048 as u64 as u64;
    let mut v337: u64 = v334 | v332;
    let mut v338: u64 = v337 | v336;
    let mut v339: u64 = v338 | v331;
    *v23 = v339;
    *v24 = 2245 as u64 as u64;
    return v309;
}

