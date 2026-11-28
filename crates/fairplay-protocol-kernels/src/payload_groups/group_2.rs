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

pub(crate) unsafe fn temari_payload_block_3c8f20(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v9
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v26, v7);
    let mut v28: u32 = v1 as u32;
    let mut v29: u64 = v1 & 4294967295 as u64 as u64;
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u8 = ((v32 < 271968741 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v35: u64 = v33 as u64;
    temari_payload_write_sized::<4>(ctx, v34, v35);
    let mut v37: u8 = ((v28 < 1519606996 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v38: u64 = if v37 as i32 != 0 {
        v5
    } else {
        0 as u64
    };
    let mut v39: u64 = v38.wrapping_add(v29);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v41: u64 = temari_payload_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v39 << 3 as u64;
    let mut v43: u64 = v42
        .wrapping_add(18446744061552695648 as u64 as u64);
    let mut v44: u64 = v41.wrapping_add(v43);
    let mut v45: u64 = temari_payload_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        ^ 289360691352306692 as u64 as u64;
    let mut v47: u64 = v46.wrapping_mul(v15);
    let mut v48: u64 = v46
        .wrapping_mul(1132350442048980798 as u64 as u64);
    let mut v49: u64 = v48
        & 609934113942081876 as u64 as u64;
    let mut v50: u64 = v47.wrapping_sub(v49);
    let mut v51: u64 = v50
        .wrapping_add(304967056971040938 as u64 as u64);
    let mut v52: u64 = v22 ^ v51;
    let mut v53: u64 = v52
        ^ 330209227275461532 as u64 as u64;
    let mut v54: u64 = v39
        .wrapping_add(18446744072189944620 as u64 as u64);
    let mut v55: u64 = v54.wrapping_add(v53);
    let mut v56: u64 = v55
        ^ 1432003078343080956 as u64 as u64;
    let mut v57: u64 = v55 << 1 as u64;
    let mut v58: u64 = v57
        & 2864006156686161912 as u64 as u64;
    let mut v59: u64 = v58.wrapping_add(v56);
    let mut v60: u64 = v59
        .wrapping_add(17014740995366470660 as u64 as u64);
    let mut v61: u64 = v60 >> 32 as u64;
    let mut v62: u64 = v61
        ^ 6331181260334414334 as u64 as u64;
    let mut v63: u64 = v61 << 1 as u64;
    let mut v64: u64 = v63 & 8014230524 as u64 as u64;
    let mut v65: u64 = v62.wrapping_add(v59);
    let mut v66: u64 = v65.wrapping_add(v64);
    let mut v67: u64 = v66
        .wrapping_add(10683559735032056326 as u64 as u64);
    let mut v68: u64 = v67 >> 16 as u64;
    let mut v69: u64 = v67 >> 15 as u64;
    let mut v70: u64 = v68
        ^ 9223563768503222402 as u64 as u64;
    let mut v71: u64 = v69
        & 179486656528122 as u64 as u64;
    let mut v72: u64 = v70.wrapping_add(v66);
    let mut v73: u64 = v72.wrapping_sub(v71);
    let mut v74: u64 = v73
        .wrapping_add(1459995966528833924 as u64 as u64);
    let mut v75: u64 = v74 >> 8 as u64;
    let mut v76: u64 = v74 >> 7 as u64;
    let mut v77: u64 = v75
        ^ 8573726548144156669 as u64 as u64;
    let mut v78: u64 = v77.wrapping_add(v73);
    let mut v79: u64 = v76
        & 141860903337320442 as u64 as u64;
    let mut v80: u64 = v78.wrapping_add(v79);
    let mut v81: u64 = v80
        .wrapping_add(14869722604392073720 as u64 as u64);
    let mut v82: u64 = v81 << 1 as u64;
    let mut v83: u64 = v82
        .wrapping_add(255008542 as u64 as u64);
    let mut v84: u64 = v83 & 141928354 as u64 as u64;
    let mut v85: u32 = v80 as u32;
    let mut v86: u32 = (v85 as u64)
        .wrapping_add(3875297671 as u64 as u64) as u32;
    let mut v87: u64 = v80
        .wrapping_add(3946261848 as u64 as u64);
    let mut v88: u64 = v87.wrapping_sub(v84);
    let mut v89: u64 = v82
        .wrapping_add(4879672586854580814 as u64 as u64);
    let mut v90: u64 = v89
        & 8631259004090565614 as u64 as u64;
    let mut v91: u64 = v81.wrapping_sub(v90);
    let mut v92: u64 = v91
        .wrapping_add(15978837832327349022 as u64 as u64);
    let mut v93: u64 = v51 ^ v92;
    let mut v94: u64 = v93
        ^ 4602476262364965213 as u64 as u64;
    let mut v95: u64 = v54.wrapping_add(v94);
    let mut v96: u64 = v95
        ^ 18264347445762603939 as u64 as u64;
    let mut v97: u64 = v95 << 1 as u64;
    let mut v98: u64 = v97
        & 18081950817815656262 as u64 as u64;
    let mut v99: u64 = v98.wrapping_add(v96);
    let mut v100: u64 = v99
        .wrapping_add(182396627946947677 as u64 as u64);
    let mut v101: u64 = v100 >> 32 as u64;
    let mut v102: u64 = v101 << 1 as u64;
    let mut v103: u64 = v102 & 8052395740 as u64 as u64;
    let mut v104: u64 = v101
        ^ 13685285871022696302 as u64 as u64;
    let mut v105: u64 = v104.wrapping_add(v99);
    let mut v106: u32 = (v86 as u64
        ^ 398392725 as u64 as u64) as u32;
    let mut v107: u32 = ((v86 as u64) << 1 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64
        & 796785450 as u64 as u64) as u32;
    let mut v109: u32 = (v108 as u64).wrapping_add(v106 as u64)
        as u32;
    let mut v110: u64 = v105.wrapping_add(v103);
    let mut v111: u64 = v110
        .wrapping_add(4943854830633802991 as u64 as u64);
    let mut v112: u64 = v111 >> 16 as u64;
    let mut v113: u64 = v112
        ^ 12416424243823184940 as u64 as u64;
    let mut v114: u64 = v113.wrapping_add(v110);
    let mut v115: u64 = v112 << 1 as u64;
    let mut v116: u64 = v9
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v117: u64 = temari_payload_read_sized::<8>(ctx, v116);
    let mut v118: u64 = v115 & v117;
    let mut v119: u64 = v88 ^ v13;
    let mut v120: u64 = v114.wrapping_sub(v118);
    let mut v121: u64 = v120
        .wrapping_add(10974174660520169667 as u64 as u64);
    let mut v122: u64 = v121 >> 8 as u64;
    let mut v123: u64 = v121 >> 7 as u64;
    let mut v124: u64 = v122
        ^ 18286791491887685630 as u64 as u64;
    let mut v125: u64 = v124.wrapping_add(v120);
    let mut v126: u32 = ((v109 as u64) << 1 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64)
        .wrapping_add(1958696558 as u64 as u64) as u32;
    let mut v128: u32 = (v127 as u64
        & 3317023110 as u64 as u64) as u32;
    let mut v129: u64 = v123
        & 112440400583835644 as u64 as u64;
    let mut v130: u64 = v125.wrapping_add(v129);
    let mut v131: u64 = v130
        .wrapping_add(4384774699383898776 as u64 as u64);
    let mut v132: u32 = v130 as u32;
    let mut v133: u32 = (v132 as u64)
        .wrapping_add(1540092101 as u64 as u64) as u32;
    let mut v134: u32 = (v133 as u64
        ^ 502936559 as u64 as u64) as u32;
    let mut v135: u32 = ((v133 as u64) << 1 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64
        & 1005873118 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64).wrapping_add(v134 as u64)
        as u32;
    let mut v138: u64 = v131 << 1 as u64;
    let mut v139: u64 = v138
        .wrapping_add(97279066 as u64 as u64);
    let mut v140: u64 = v139 & 478216928 as u64 as u64;
    let mut v141: u64 = v130
        .wrapping_add(1779200565 as u64 as u64);
    let mut v142: u64 = v141.wrapping_sub(v140);
    let mut v143: u64 = v138
        .wrapping_add(7005051823656992650 as u64 as u64);
    let mut v144: u64 = v143
        & 6317422752528983726 as u64 as u64;
    let mut v145: u64 = v131.wrapping_sub(v144);
    let mut v146: u64 = v145
        .wrapping_add(6661237288092988188 as u64 as u64);
    let mut v147: u64 = v51 ^ v146;
    let mut v148: u64 = v147
        ^ 3453850448208755709 as u64 as u64;
    let mut v149: u64 = v54.wrapping_add(v148);
    let mut v150: u64 = v149
        ^ 18439988622660591295 as u64 as u64;
    let mut v151: u64 = v149 << 1 as u64;
    let mut v152: u64 = v151
        & 18433233171611630974 as u64 as u64;
    let mut v153: u64 = v152.wrapping_add(v150);
    let mut v154: u64 = v153
        .wrapping_add(6755451048960321 as u64 as u64);
    let mut v155: u64 = v119 ^ v142;
    let mut v156: u64 = v154 >> 32 as u64;
    let mut v157: u64 = v154 >> 31 as u64;
    let mut v158: u64 = v156
        ^ 13834475225803980735 as u64 as u64;
    let mut v159: u64 = v157 & 3757703038 as u64 as u64;
    let mut v160: u64 = v158.wrapping_add(v153);
    let mut v161: u64 = v160.wrapping_add(v159);
    let mut v162: u64 = v161
        .wrapping_add(4619024298954531202 as u64 as u64);
    let mut v163: u64 = v162 >> 16 as u64;
    let mut v164: u64 = v162 >> 15 as u64;
    let mut v165: u64 = v163
        ^ 9835863922724456468 as u64 as u64;
    let mut v166: u64 = v165.wrapping_add(v161);
    let mut v167: u32 = ((v137 as u64) << 1 as u64)
        as u32;
    let mut v168: u32 = (v167 as u64)
        .wrapping_add(675867066 as u64 as u64) as u32;
    let mut v169: u32 = (v168 as u64
        & 634419196 as u64 as u64) as u32;
    let mut v170: u64 = v164
        & 558276858834902 as u64 as u64;
    let mut v171: u64 = v166.wrapping_sub(v170);
    let mut v172: u64 = v171
        .wrapping_add(13229904449939626350 as u64 as u64);
    let mut v173: u64 = v172 >> 8 as u64;
    let mut v174: u64 = v172 >> 7 as u64;
    let mut v175: u64 = v173
        ^ 17422174951250460543 as u64 as u64;
    let mut v176: u64 = v175.wrapping_add(v171);
    let mut v177: u64 = v1.wrapping_add(1 as u64 as u64);
    let mut v178: u64 = v177 & 4294967295 as u64 as u64;
    let mut v179: u64 = v174
        & 112589576219655934 as u64 as u64;
    let mut v180: u32 = (v109 as u64)
        .wrapping_add(490376186 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64).wrapping_sub(v128 as u64)
        as u32;
    let mut v182: u64 = v176.wrapping_add(v179);
    let mut v183: u64 = v182
        .wrapping_add(8402046706819259539 as u64 as u64);
    let mut v184: u64 = v183 << 1 as u64;
    let mut v185: u64 = v184
        .wrapping_add(430045880 as u64 as u64);
    let mut v186: u32 = (v137 as u64)
        .wrapping_add(3339497691 as u64 as u64) as u32;
    let mut v187: u32 = (v186 as u64).wrapping_sub(v169 as u64)
        as u32;
    let mut v188: u64 = v185 & 779319616 as u64 as u64;
    let mut v189: u64 = v182
        .wrapping_add(3862861455 as u64 as u64);
    let mut v190: u64 = v189.wrapping_sub(v188);
    let mut v191: u64 = v155 ^ v190;
    let mut v192: u64 = v191 & 4294967295 as u64 as u64;
    let mut v193: u64 = v192 ^ 490991105 as u64 as u64;
    let mut v194: u32 = (v28 as u64)
        .wrapping_add(3047329042 as u64 as u64) as u32;
    let mut v195: u64 = v194 as u64;
    let mut v196: u64 = temari_payload_read_sized::<4>(ctx, v34);
    let mut v197: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v198: u8 = ((v194 < 271968741 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v199: u64 = v198 as u64;
    let mut v200: u64 = v196 & 255 as u64 as u64;
    let mut v201: u8 = ((v200 == v199) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v202: u32 = v197 as u32;
    let mut v203: u8 = ((v194 < v202) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v204: u64 = v203 as u64;
    let mut v205: u64 = if v201 as i32 != 0 { v204 } else { v196 };
    let mut v206: u64 = v205 & 4294967295 as u64 as u64;
    let mut v207: u32 = v182 as u32;
    let mut v208: u32 = (v207 as u64)
        .wrapping_add(3473201647 as u64 as u64) as u32;
    let mut v209: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v210: u64 = temari_payload_read_sized::<4>(ctx, v209);
    let mut v211: u32 = v210 as u32;
    let mut v212: u32 = (v181 as u64 ^ v211 as u64) as u32;
    let mut v213: u32 = (v208 as u64
        ^ 2073912815 as u64 as u64) as u32;
    let mut v214: u32 = ((v208 as u64) << 1 as u64)
        as u32;
    let mut v215: u32 = (v214 as u64
        & 4147825630 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64).wrapping_add(v213 as u64)
        as u32;
    let mut v217: u32 = (v212 as u64 ^ v187 as u64) as u32;
    let mut v218: u32 = ((v216 as u64) << 1 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64)
        .wrapping_add(2902623674 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64
        & 3364229544 as u64 as u64) as u32;
    let mut v221: u32 = (v216 as u64)
        .wrapping_add(3133426609 as u64 as u64) as u32;
    let mut v222: u32 = (v221 as u64).wrapping_sub(v220 as u64)
        as u32;
    let mut v223: u32 = (v217 as u64 ^ v222 as u64) as u32;
    let mut v224: u64 = v184
        .wrapping_add(23053698168823272 as u64 as u64);
    let mut v225: u64 = v224
        & 98143290770577004 as u64 as u64;
    let mut v226: u64 = v183.wrapping_sub(v225);
    let mut v227: u64 = v92 ^ v18;
    let mut v228: u64 = v227 ^ v146;
    let mut v229: u64 = v205 & 255 as u64 as u64;
    let mut v230: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v231: u64 = v229 ^ 1 as u64 as u64;
    let mut v232: u64 = v231
        .wrapping_mul(3 as u64 as u64);
    let mut v233: u64 = v232.wrapping_add(v230);
    let mut v234: u64 = v233 & 4294967295 as u64 as u64;
    let mut v235: u64 = v229.wrapping_add(v230);
    let mut v236: u64 = v226
        .wrapping_add(2654671879835105834 as u64 as u64);
    let mut v237: u64 = v228 ^ v236;
    let mut v238: u64 = v237 & 4294967295 as u64 as u64;
    let mut v239: u64 = v238 ^ 2786851222 as u64 as u64;
    let mut v240: u64 = v235 << 32 as u64;
    let mut v241: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v242: u64 = (v240 as i64 >> 30 as u64)
        as u64;
    let mut v243: u64 = v241.wrapping_add(v242);
    let mut v244: u64 = temari_payload_read_sized::<4>(ctx, v243);
    let mut v245: u64 = v244 << 32 as u64;
    let mut v246: u64 = (v245 as i64 >> 32 as u64)
        as u64;
    let mut v247: u64 = p1
        .wrapping_add(3968800 as u64 as u64);
    let mut v248: u64 = v246.wrapping_add(v247);
    let mut v249: u32 = (v223 as u64
        ^ 343004137 as u64 as u64) as u32;
    let mut v250: u8 = ((v223 == 343004137 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v251: u8 = v249 as u8;
    let mut v252: u8 = (v251 as u64 >> 4 as u64)
        as u8;
    let mut v253: u8 = (v252 as u64 ^ v251 as u64) as u8;
    let mut v254: u8 = (v253 as u64 >> 2 as u64)
        as u8;
    let mut v255: u8 = (v254 as u64 ^ v253 as u64) as u8;
    let mut v256: u8 = (v255 as u64 >> 1 as u64)
        as u8;
    let mut v257: u8 = (v256 as u64 ^ v255 as u64) as u8;
    let mut v258: u64 = v249 as u64;
    temari_payload_write_sized::<4>(ctx, v209, v258);
    *p0 = v248;
    *v0 = v178;
    *v2 = v247;
    *v3 = v258;
    *v4 = 4294967296 as u64 as u64;
    *v6 = v234;
    *v8 = v9;
    *v10 = v11;
    *v12 = v193;
    *v14 = 16707076285520348063 as u64 as u64;
    *v16 = v146;
    *v17 = v239;
    *v19 = v238;
    *v20 = v206;
    *v21 = v236;
    *v23 = v195;
    let mut v276: u8 = ((v257 as u64) << 2 as u64)
        as u8;
    let mut v277: u8 = (v276 as u64
        & 4 as u64 as u64) as u8;
    let mut v278: u8 = (v277 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v279: u64 = v278 as u64;
    let mut v280: u64 = (if v250 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v281: u32 = (v223 as u64 >> 24 as u64)
        as u32;
    let mut v282: u32 = (v281 as u64
        & 128 as u64 as u64) as u32;
    let mut v283: u64 = v282 as u64;
    let mut v284: u64 = v280 | v283;
    let mut v285: u64 = v284 | v279;
    *v24 = v285;
    *v25 = 2245 as u64 as u64;
    let mut v288: u64 = v248.wrapping_sub(p1);
    return v288;
}
pub(crate) unsafe fn temari_payload_block_3c9458(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: u64 = v5.wrapping_add(7 as u64 as u64);
    let mut v21: u64 = v20 & 4294967295 as u64 as u64;
    let mut v22: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v22, v21);
    let mut v24: u64 = v7
        .wrapping_add(18446744073709550072 as u64 as u64);
    let mut v25: u64 = temari_payload_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25
        .wrapping_add(3472831113 as u64 as u64);
    let mut v27: u64 = v26 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v24, v27);
    let mut v29: u64 = v7
        .wrapping_add(18446744073709550624 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30
        .wrapping_add(973940721 as u64 as u64);
    let mut v32: u64 = v31 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v29, v32);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v7
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v39: u64 = temari_payload_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39
        .wrapping_add(510861344 as u64 as u64);
    let mut v41: u64 = v40 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v38, v41);
    let mut v43: u64 = v7
        .wrapping_add(18446744073709551240 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v7
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v46: u64 = temari_payload_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v7
        .wrapping_add(18446744073709549992 as u64 as u64);
    let mut v48: u64 = temari_payload_read_sized::<8>(ctx, v47);
    let mut v49: u32 = v44 as u32;
    let mut v50: u32 = (v49 as u64
        & 3061812936 as u64 as u64) as u32;
    let mut v51: u64 = v44 & 3061812936 as u64 as u64;
    let mut v52: u32 = v37 as u32;
    let mut v53: u32 = v35 as u32;
    let mut v54: u32 = (v53 as u64
        & 3456494526 as u64 as u64) as u32;
    let mut v55: u32 = (v52 as u64).wrapping_sub(v54 as u64) as u32;
    let mut v56: u64 = v55 as u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = v46 << 58 as u64;
    let mut v65: u64 = v48 << 26 as u64;
    let mut v66: u64 = v65
        & 288230371856744448 as u64 as u64;
    let mut v67: u64 = v66 | v64;
    let mut v68: u64 = v67 >> 32 as u64;
    let mut v69: u32 = v68 as u32;
    let mut v70: u64 = v7
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v71: u64 = temari_payload_read_sized::<8>(ctx, v70);
    let mut v72: u32 = v71 as u32;
    let mut v73: u32 = (v72 as u64).wrapping_sub(v50 as u64) as u32;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = v7
        .wrapping_add(18446744073709550488 as u64 as u64);
    let mut v76: u64 = temari_payload_read_sized::<8>(ctx, v75);
    let mut v77: u32 = v76 as u32;
    let mut v78: u32 = (if 26 as u64
        & 31 as u64 == 0 as u64
    {
        v77 as u64
    } else {
        (v77 as u64)
            << (26 as u64 & 31 as u64)
            | v77 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        26 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v79: u64 = v7
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v80: u64 = temari_payload_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & 1265330964 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v7
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v84: u64 = temari_payload_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & 872126928 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709551080 as u64 as u64);
    let mut v88: u64 = temari_payload_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v88
        .wrapping_add(2003763120 as u64 as u64);
    let mut v90: u64 = v89 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v87, v90);
    let mut v92: u64 = v7
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v93: u64 = temari_payload_read_sized::<4>(ctx, v92);
    let mut v94: u64 = v93 & 1021722688 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v92, v94);
    let mut v96: u64 = v7
        .wrapping_add(18446744073709550816 as u64 as u64);
    let mut v97: u64 = temari_payload_read_sized::<4>(ctx, v96);
    let mut v98: u64 = v7
        .wrapping_add(18446744073709550864 as u64 as u64);
    let mut v99: u64 = temari_payload_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 ^ v97;
    let mut v101: u64 = v7
        .wrapping_add(18446744073709550336 as u64 as u64);
    let mut v102: u64 = temari_payload_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v100 ^ v102;
    let mut v104: u64 = v7
        .wrapping_add(18446744073709550848 as u64 as u64);
    let mut v105: u64 = temari_payload_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v103 ^ v105;
    let mut v107: u64 = v7
        .wrapping_add(18446744073709550712 as u64 as u64);
    let mut v108: u64 = temari_payload_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v106 ^ v108;
    let mut v110: u64 = v7
        .wrapping_add(18446744073709550176 as u64 as u64);
    let mut v111: u64 = temari_payload_read_sized::<4>(ctx, v110);
    let mut v112: u64 = v109 ^ v111;
    let mut v113: u64 = v7
        .wrapping_add(18446744073709550728 as u64 as u64);
    let mut v114: u64 = temari_payload_read_sized::<4>(ctx, v113);
    let mut v115: u64 = v112 ^ v114;
    let mut v116: u64 = v7
        .wrapping_add(18446744073709550928 as u64 as u64);
    let mut v117: u64 = temari_payload_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v115 ^ v117;
    let mut v119: u64 = v7
        .wrapping_add(18446744073709550640 as u64 as u64);
    let mut v120: u64 = temari_payload_read_sized::<4>(ctx, v119);
    let mut v121: u64 = v118 ^ v120;
    let mut v122: u64 = v7
        .wrapping_add(18446744073709550720 as u64 as u64);
    let mut v123: u64 = temari_payload_read_sized::<4>(ctx, v122);
    let mut v124: u64 = v121 ^ v123;
    let mut v125: u64 = v7
        .wrapping_add(18446744073709550360 as u64 as u64);
    let mut v126: u64 = temari_payload_read_sized::<4>(ctx, v125);
    let mut v127: u64 = v124 ^ v126;
    let mut v128: u64 = v7
        .wrapping_add(18446744073709551200 as u64 as u64);
    let mut v129: u64 = temari_payload_read_sized::<4>(ctx, v128);
    let mut v130: u64 = v127 ^ v129;
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = (v55 as u64 ^ v131 as u64) as u32;
    let mut v133: u32 = (v132 as u64 ^ v73 as u64) as u32;
    let mut v134: u64 = v133 as u64;
    let mut v135: u64 = v7
        .wrapping_add(18446744073709550520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v135, v134);
    let mut v137: u32 = (v78 as u64 ^ v69 as u64) as u32;
    let mut v138: u32 = (v137 as u64
        ^ 3717073826 as u64 as u64) as u32;
    let mut v139: u32 = (if 6 as u64
        & 31 as u64 == 0 as u64
    {
        v138 as u64
    } else {
        (v138 as u64)
            << (6 as u64 & 31 as u64)
            | v138 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        6 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v140: u64 = v7
        .wrapping_add(18446744073709550040 as u64 as u64);
    let mut v141: u64 = temari_payload_read_sized::<4>(ctx, v140);
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = (v139 as u64 ^ v142 as u64) as u32;
    let mut v144: u64 = v143 as u64;
    temari_payload_write_sized::<8>(ctx, v75, v144);
    let mut v146: u64 = v7
        .wrapping_add(18446744073709546456 as u64 as u64);
    let mut v147: u64 = temari_payload_read_sized::<8>(ctx, v146);
    let mut v148: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v148, v147);
    let mut v150: u64 = v5 << 32 as u64;
    let mut v151: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v152: u64 = (v150 as i64 >> 30 as u64)
        as u64;
    let mut v153: u64 = v151.wrapping_add(v152);
    let mut v154: u64 = temari_payload_read_sized::<4>(ctx, v153);
    let mut v155: u64 = v154 << 32 as u64;
    let mut v156: u64 = (v155 as i64 >> 32 as u64)
        as u64;
    let mut v157: u64 = p1
        .wrapping_add(3970136 as u64 as u64);
    let mut v158: u64 = v157.wrapping_add(v156);
    let mut v159: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v159, 562399794917374 as u64);
    *p0 = v158;
    *v0 = v1;
    *v63 = v156;
    *v62 = v51;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v61 = v56;
    *v60 = 562399794917374 as u64 as u64;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v59 = v74;
    *v58 = 0 as u64 as u64;
    *v57 = 2245 as u64 as u64;
    let mut v179: u64 = v158.wrapping_sub(p1);
    return v179;
}
pub(crate) unsafe fn temari_payload_block_3c95c0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v5: u64 = *v4;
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v24, v1);
    let mut v26: u32 = v1 as u32;
    let mut v27: u64 = v1 & 4294967295 as u64 as u64;
    let mut v28: u8 = ((v26 < 1519606996 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v29: u64 = if v28 as i32 != 0 {
        v5
    } else {
        0 as u64
    };
    let mut v30: u64 = v29.wrapping_add(v27);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v30 << 3 as u64;
    let mut v34: u64 = v33
        .wrapping_add(18446744061552695648 as u64 as u64);
    let mut v35: u64 = v32.wrapping_add(v34);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        ^ 289360691352306692 as u64 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(16707076285520348063 as u64 as u64);
    let mut v39: u64 = v37
        .wrapping_mul(14967408497331144510 as u64 as u64);
    let mut v40: u64 = v39
        & 13332135784746207206 as u64 as u64;
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u64 = v41
        .wrapping_add(6666067892373103603 as u64 as u64);
    let mut v43: u64 = v20 ^ v42;
    let mut v44: u64 = v43
        ^ 6641955167454546117 as u64 as u64;
    let mut v45: u64 = v30
        .wrapping_add(18446744072189944620 as u64 as u64);
    let mut v46: u64 = v45.wrapping_add(v44);
    let mut v47: u64 = v46
        ^ 9432293402327117810 as u64 as u64;
    let mut v48: u64 = v46 << 1 as u64;
    let mut v49: u64 = v48
        & 417842730944684004 as u64 as u64;
    let mut v50: u64 = v49.wrapping_add(v47);
    let mut v51: u64 = v50
        .wrapping_add(9014450671382433806 as u64 as u64);
    let mut v52: u64 = v51 >> 32 as u64;
    let mut v53: u64 = v51 >> 31 as u64;
    let mut v54: u64 = v52
        ^ 9128714764832694135 as u64 as u64;
    let mut v55: u64 = v53 & 3681468142 as u64 as u64;
    let mut v56: u64 = v54.wrapping_add(v50);
    let mut v57: u64 = v56.wrapping_add(v55);
    let mut v58: u64 = v57
        .wrapping_add(18332479980259291287 as u64 as u64);
    let mut v59: u64 = v58 >> 16 as u64;
    let mut v60: u64 = v58 >> 15 as u64;
    let mut v61: u64 = v59
        ^ 3388695214334464 as u64 as u64;
    let mut v62: u64 = v60
        & 540958965808126 as u64 as u64;
    let mut v63: u64 = v61.wrapping_add(v57);
    let mut v64: u64 = v63.wrapping_sub(v62);
    let mut v65: u64 = v64
        .wrapping_add(18329091285044956823 as u64 as u64);
    let mut v66: u64 = v65 >> 8 as u64;
    let mut v67: u64 = v65 >> 7 as u64;
    let mut v68: u64 = v66
        ^ 2299930935186665855 as u64 as u64;
    let mut v69: u64 = v68.wrapping_add(v64);
    let mut v70: u64 = v67
        & 132291040021799678 as u64 as u64;
    let mut v71: u64 = v69.wrapping_add(v70);
    let mut v72: u64 = v71
        .wrapping_add(17210228460596874913 as u64 as u64);
    let mut v73: u64 = v72 << 1 as u64;
    let mut v74: u64 = v73
        .wrapping_add(667229422 as u64 as u64);
    let mut v75: u64 = v74 & 4124510626 as u64 as u64;
    let mut v76: u32 = v71 as u32;
    let mut v77: u32 = (v76 as u64)
        .wrapping_add(2098486552 as u64 as u64) as u32;
    let mut v78: u64 = v72.wrapping_sub(v75);
    let mut v79: u32 = v78 as u32;
    let mut v80: u32 = (v79 as u64)
        .wrapping_add(248386376 as u64 as u64) as u32;
    let mut v81: u64 = v73
        .wrapping_add(9590954589973102622 as u64 as u64);
    let mut v82: u64 = v81
        & 11060811100320730456 as u64 as u64;
    let mut v83: u64 = v72.wrapping_sub(v82);
    let mut v84: u32 = (v77 as u64
        ^ 3283083187 as u64 as u64) as u32;
    let mut v85: u64 = v83
        .wrapping_add(1102510808292140731 as u64 as u64);
    let mut v86: u64 = v42 ^ v85;
    let mut v87: u64 = v86
        ^ 1170183725168813407 as u64 as u64;
    let mut v88: u64 = v45.wrapping_add(v87);
    let mut v89: u64 = v88
        ^ 18444280811969560503 as u64 as u64;
    let mut v90: u32 = ((v77 as u64) << 1 as u64)
        as u32;
    let mut v91: u32 = (v90 as u64
        & 2271199078 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_add(v84 as u64) as u32;
    let mut v93: u64 = v88 << 1 as u64;
    let mut v94: u64 = v93
        & 18441817550229569390 as u64 as u64;
    let mut v95: u64 = v94.wrapping_add(v89);
    let mut v96: u64 = v95
        .wrapping_add(2463261739991113 as u64 as u64);
    let mut v97: u64 = v96 >> 32 as u64;
    let mut v98: u32 = v12 as u32;
    let mut v99: u32 = (v80 as u64 ^ v98 as u64) as u32;
    let mut v100: u64 = v97 << 1 as u64;
    let mut v101: u64 = v100 & 7566381022 as u64 as u64;
    let mut v102: u32 = ((v92 as u64) << 1 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64)
        .wrapping_add(484282930 as u64 as u64) as u32;
    let mut v104: u32 = (v103 as u64
        & 1146357378 as u64 as u64) as u32;
    let mut v105: u64 = v97
        ^ 6754238356265035759 as u64 as u64;
    let mut v106: u64 = v105.wrapping_add(v95);
    let mut v107: u64 = v106.wrapping_add(v101);
    let mut v108: u64 = v107
        .wrapping_add(11694968979184506970 as u64 as u64);
    let mut v109: u64 = v108 >> 16 as u64;
    let mut v110: u64 = v109
        ^ 14057142086986123264 as u64 as u64;
    let mut v111: u64 = v109 << 1 as u64;
    let mut v112: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v113: u64 = temari_payload_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v111 & v113;
    let mut v115: u64 = v110.wrapping_add(v107);
    let mut v116: u32 = (v92 as u64)
        .wrapping_add(815320154 as u64 as u64) as u32;
    let mut v117: u32 = (v116 as u64).wrapping_sub(v104 as u64)
        as u32;
    let mut v118: u64 = v115.wrapping_sub(v114);
    let mut v119: u64 = v118
        .wrapping_add(16084570965907935322 as u64 as u64);
    let mut v120: u64 = v119 >> 8 as u64;
    let mut v121: u64 = v119 >> 7 as u64;
    let mut v122: u64 = v120
        ^ 4322228444818071530 as u64 as u64;
    let mut v123: u64 = v122.wrapping_add(v118);
    let mut v124: u64 = v121
        & 141660793160646612 as u64 as u64;
    let mut v125: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v126: u64 = temari_payload_read_sized::<4>(ctx, v125);
    let mut v127: u32 = v126 as u32;
    let mut v128: u32 = (v117 as u64 ^ v127 as u64) as u32;
    let mut v129: u64 = v123.wrapping_add(v124);
    let mut v130: u64 = v129
        .wrapping_add(2591447529347278334 as u64 as u64);
    let mut v131: u64 = v130 << 1 as u64;
    let mut v132: u64 = v131
        .wrapping_add(2658374884 as u64 as u64);
    let mut v133: u64 = v132 & 2938909570 as u64 as u64;
    let mut v134: u32 = v129 as u32;
    let mut v135: u32 = (v134 as u64)
        .wrapping_add(269004912 as u64 as u64) as u32;
    let mut v136: u32 = (v135 as u64
        ^ 4294958843 as u64 as u64) as u32;
    let mut v137: u64 = v130.wrapping_sub(v133);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = (v138 as u64)
        .wrapping_add(651158579 as u64 as u64) as u32;
    let mut v140: u32 = ((v135 as u64) << 1 as u64)
        as u32;
    let mut v141: u32 = (v140 as u64
        & 4294950390 as u64 as u64) as u32;
    let mut v142: u32 = (v141 as u64).wrapping_add(v136 as u64)
        as u32;
    let mut v143: u32 = ((v142 as u64) << 1 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64)
        .wrapping_add(2755498914 as u64 as u64) as u32;
    let mut v145: u32 = (v99 as u64 ^ v139 as u64) as u32;
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = v131
        .wrapping_add(2624764684371114004 as u64 as u64);
    let mut v148: u64 = v147
        & 8463651007417284674 as u64 as u64;
    let mut v149: u64 = v130.wrapping_sub(v148);
    let mut v150: u64 = v149
        .wrapping_add(10155893864321587243 as u64 as u64);
    let mut v151: u64 = v42 ^ v150;
    let mut v152: u64 = v151
        ^ 7365874349505830866 as u64 as u64;
    let mut v153: u64 = v45.wrapping_add(v152);
    let mut v154: u64 = v153
        ^ 8930637645496647652 as u64 as u64;
    let mut v155: u64 = v153 << 1 as u64;
    let mut v156: u64 = v155
        & 17861275290993295304 as u64 as u64;
    let mut v157: u64 = v156.wrapping_add(v154);
    let mut v158: u64 = v157
        .wrapping_add(9516106428212903964 as u64 as u64);
    let mut v159: u32 = (v144 as u64
        & 2588020196 as u64 as u64) as u32;
    let mut v160: u64 = v158 >> 32 as u64;
    let mut v161: u64 = v158 >> 31 as u64;
    let mut v162: u64 = v160
        ^ 17544255980999505903 as u64 as u64;
    let mut v163: u64 = v161 & 4160679902 as u64 as u64;
    let mut v164: u64 = v162.wrapping_add(v157);
    let mut v165: u64 = v164.wrapping_add(v163);
    let mut v166: u64 = v165
        .wrapping_add(10418594520922949677 as u64 as u64);
    let mut v167: u64 = v166 >> 16 as u64;
    let mut v168: u64 = v166 >> 15 as u64;
    let mut v169: u64 = v167
        ^ 4332578812106645531 as u64 as u64;
    let mut v170: u64 = v168
        & 331008800964552 as u64 as u64;
    let mut v171: u64 = v169.wrapping_add(v165);
    let mut v172: u64 = v171.wrapping_sub(v170);
    let mut v173: u64 = v172
        .wrapping_add(6086015708816304146 as u64 as u64);
    let mut v174: u32 = (v142 as u64)
        .wrapping_add(524275907 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64).wrapping_sub(v159 as u64)
        as u32;
    let mut v176: u64 = v173 >> 8 as u64;
    let mut v177: u64 = v173 >> 7 as u64;
    let mut v178: u64 = v176
        ^ 11515625082280920883 as u64 as u64;
    let mut v179: u64 = v178.wrapping_add(v172);
    let mut v180: u64 = v177
        & 116935260500758118 as u64 as u64;
    let mut v181: u64 = v179.wrapping_add(v180);
    let mut v182: u64 = v181
        .wrapping_add(1694191109309590248 as u64 as u64);
    let mut v183: u32 = (v128 as u64 ^ v175 as u64) as u32;
    let mut v184: u64 = v182 << 1 as u64;
    let mut v185: u64 = v184
        .wrapping_add(720989166 as u64 as u64);
    let mut v186: u64 = v185 & 2078797566 as u64 as u64;
    let mut v187: u64 = v182.wrapping_sub(v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = (v188 as u64)
        .wrapping_add(2473635190 as u64 as u64) as u32;
    let mut v190: u32 = v181 as u32;
    let mut v191: u32 = (v190 as u64)
        .wrapping_add(3380781279 as u64 as u64) as u32;
    let mut v192: u32 = (v191 as u64
        ^ 1065205077 as u64 as u64) as u32;
    let mut v193: u32 = (v189 as u64 ^ v145 as u64) as u32;
    let mut v194: u64 = v193 as u64;
    let mut v195: u32 = ((v191 as u64) << 1 as u64)
        as u32;
    let mut v196: u32 = (v195 as u64
        & 2130410154 as u64 as u64) as u32;
    let mut v197: u32 = (v196 as u64).wrapping_add(v192 as u64)
        as u32;
    let mut v198: u32 = ((v197 as u64) << 1 as u64)
        as u32;
    let mut v199: u32 = (v198 as u64)
        .wrapping_add(625071854 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64
        & 4200952340 as u64 as u64) as u32;
    let mut v201: u32 = (v193 as u64
        ^ 277768815 as u64 as u64) as u32;
    let mut v202: u64 = v201 as u64;
    let mut v203: u32 = (v197 as u64)
        .wrapping_add(265528449 as u64 as u64) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_sub(v200 as u64)
        as u32;
    let mut v205: u64 = v184
        .wrapping_add(11332855115550494 as u64 as u64);
    let mut v206: u32 = (v183 as u64 ^ v204 as u64) as u32;
    let mut v207: u64 = v206 as u64;
    let mut v208: u64 = v205
        & 98143290770577004 as u64 as u64;
    let mut v209: u64 = v182.wrapping_sub(v208);
    let mut v210: u64 = v209
        .wrapping_add(8125188605190992581 as u64 as u64);
    let mut v211: u32 = (v206 as u64
        ^ 305773753 as u64 as u64) as u32;
    let mut v212: u64 = v211 as u64;
    temari_payload_write_sized::<4>(ctx, v125, v212);
    let mut v214: u64 = temari_payload_read_sized::<8>(ctx, v24);
    let mut v215: u64 = v214
        .wrapping_add(1 as u64 as u64);
    let mut v216: u64 = v215 & 4294967295 as u64 as u64;
    let mut v217: u32 = v214 as u32;
    let mut v218: u32 = (v217 as u64)
        .wrapping_add(2775360301 as u64 as u64) as u32;
    let mut v219: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v220: u64 = temari_payload_read_sized::<4>(ctx, v219);
    let mut v221: u32 = v220 as u32;
    let mut v222: u8 = ((v218 < v221) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v223: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v224: u64 = temari_payload_read_sized::<8>(ctx, v223);
    let mut v225: u64 = v222 as u64;
    let mut v226: u64 = v224.wrapping_add(v225);
    let mut v227: u64 = (if v222 as i32 != 0 {
        0 as u64
    } else {
        4294967293 as u64
    }) as u64;
    let mut v228: u64 = v227.wrapping_add(v224);
    let mut v229: u64 = v228 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v223, v229);
    let mut v231: u64 = v85 ^ v16;
    let mut v232: u64 = v231 ^ v150;
    let mut v233: u64 = v232 ^ v210;
    let mut v234: u32 = v233 as u32;
    let mut v235: u64 = v233 & 4294967295 as u64 as u64;
    let mut v236: u64 = v226 << 32 as u64;
    let mut v237: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v238: u64 = (v236 as i64 >> 30 as u64)
        as u64;
    let mut v239: u64 = v237.wrapping_add(v238);
    let mut v240: u64 = temari_payload_read_sized::<4>(ctx, v239);
    let mut v241: u64 = v240 << 32 as u64;
    let mut v242: u64 = (v241 as i64 >> 32 as u64)
        as u64;
    let mut v243: u64 = p1
        .wrapping_add(3970496 as u64 as u64);
    let mut v244: u64 = v242.wrapping_add(v243);
    let mut v245: u32 = (v234 as u64
        ^ 4117647803 as u64 as u64) as u32;
    let mut v246: u8 = ((v234 == 4117647803 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v247: u8 = ((v234 as i32
        > 4294967295 as u64 as i32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v248: u8 = v245 as u8;
    let mut v249: u8 = (v248 as u64 >> 4 as u64)
        as u8;
    let mut v250: u8 = (v249 as u64 ^ v248 as u64) as u8;
    let mut v251: u8 = (v250 as u64 >> 2 as u64)
        as u8;
    let mut v252: u8 = (v251 as u64 ^ v250 as u64) as u8;
    let mut v253: u8 = (v252 as u64 >> 1 as u64)
        as u8;
    let mut v254: u8 = (v253 as u64 ^ v252 as u64) as u8;
    let mut v255: u64 = v245 as u64;
    *p0 = v182;
    *v0 = v216;
    *v2 = v244;
    *v3 = v216;
    *v4 = 4294967296 as u64 as u64;
    *v6 = v243;
    *v7 = v8;
    *v9 = v10;
    *v11 = v202;
    *v13 = v146;
    *v14 = v194;
    *v15 = v255;
    *v17 = v30;
    *v18 = v207;
    *v19 = v210;
    *v21 = v235;
    let mut v272: u8 = ((v254 as u64) << 2 as u64)
        as u8;
    let mut v273: u8 = (v272 as u64
        & 4 as u64 as u64) as u8;
    let mut v274: u8 = (v273 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = (if v246 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v277: u64 = (if v247 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v278: u64 = v277 | v276;
    let mut v279: u64 = v278 | v275;
    *v22 = v279;
    *v23 = 2245 as u64 as u64;
    let mut v282: u64 = v244.wrapping_sub(p1);
    return v282;
}
pub(crate) unsafe fn temari_payload_block_3c9af4(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v23: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v24: u64 = temari_payload_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v24.wrapping_add(1 as u64 as u64);
    let mut v26: u64 = v25 & 4294967295 as u64 as u64;
    let mut v27: u64 = v7
        .wrapping_add(18446744073709550072 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v7
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709550624 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v7
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v7
        .wrapping_add(18446744073709551416 as u64 as u64);
    let mut v42: u64 = temari_payload_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(4249870696 as u64 as u64);
    let mut v44: u64 = v43 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v7
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v47: u64 = temari_payload_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v7
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v47.wrapping_sub(v49);
    let mut v51: u64 = v7
        .wrapping_add(18446744073709550520 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v50 ^ v52;
    let mut v54: u64 = v53 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v51, v54);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v57: u64 = temari_payload_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 & 4294967295 as u64 as u64;
    let mut v59: u64 = v58 ^ 3823245541 as u64 as u64;
    let mut v60: u64 = v7
        .wrapping_add(18446744073709550248 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v60, v59);
    let mut v62: u64 = v0
        .wrapping_add(11399092572087958354 as u64 as u64);
    let mut v63: u64 = v62 >> 30 as u64;
    let mut v64: u64 = v62 >> 29 as u64;
    let mut v65: u64 = v63
        ^ 7865679014828057155 as u64 as u64;
    let mut v66: u64 = v64 & 1742453624 as u64 as u64;
    let mut v67: u64 = v65.wrapping_add(v0);
    let mut v68: u64 = v67.wrapping_sub(v66);
    let mut v69: u64 = v68
        .wrapping_add(3533413557259901199 as u64 as u64);
    let mut v70: u64 = v69 >> 12 as u64;
    let mut v71: u64 = v69 >> 11 as u64;
    let mut v72: u64 = v70
        ^ 39459274172157192 as u64 as u64;
    let mut v73: u64 = v72.wrapping_add(v68);
    let mut v74: u64 = v71
        & 2146244948354542 as u64 as u64;
    let mut v75: u64 = v73.wrapping_sub(v74);
    let mut v76: u64 = v75
        .wrapping_add(3493954283087744007 as u64 as u64);
    let mut v77: u64 = v76 >> 2 as u64;
    let mut v78: u64 = v76 >> 1 as u64;
    let mut v79: u64 = v77
        ^ 1156299549864371216 as u64 as u64;
    let mut v80: u64 = v78
        & 6910772937126033374 as u64 as u64;
    let mut v81: u64 = v75
        .wrapping_add(2337654733223372791 as u64 as u64);
    let mut v82: u64 = v81.wrapping_add(v79);
    let mut v83: u64 = v82.wrapping_sub(v80);
    let mut v84: u64 = v83 << 1 as u64;
    let mut v85: u64 = v84
        & 1424803377499011978 as u64 as u64;
    let mut v86: u64 = v83.wrapping_sub(v85);
    let mut v87: u64 = v86
        .wrapping_add(712401688749505989 as u64 as u64);
    let mut v88: u64 = v87
        ^ 2290257919761742918 as u64 as u64;
    let mut v89: u64 = v87 ^ v13;
    let mut v90: u64 = v87 >> 30 as u64;
    let mut v91: u64 = v90
        ^ 72341283054978502 as u64 as u64;
    let mut v92: u64 = v90 << 1 as u64;
    let mut v93: u64 = v92 & 8583118846 as u64 as u64;
    let mut v94: u64 = v93
        ^ 18446744069447808115 as u64 as u64;
    let mut v95: u64 = v88
        .wrapping_add(18374402792783347713 as u64 as u64);
    let mut v96: u64 = v95.wrapping_add(v91);
    let mut v97: u64 = v96.wrapping_add(v94);
    let mut v98: u64 = v97
        ^ 3133237585824953599 as u64 as u64;
    let mut v99: u64 = v97 << 1 as u64;
    let mut v100: u64 = v99
        & 6266475171649907198 as u64 as u64;
    let mut v101: u64 = v100.wrapping_add(v98);
    let mut v102: u64 = v101
        .wrapping_add(15313506487884598017 as u64 as u64);
    let mut v103: u64 = v102 >> 11 as u64;
    let mut v104: u64 = v102 >> 10 as u64;
    let mut v105: u64 = v103
        ^ 442478742359506946 as u64 as u64;
    let mut v106: u64 = v104
        & 15762440755085306 as u64 as u64;
    let mut v107: u64 = v105.wrapping_add(v101);
    let mut v108: u64 = v107.wrapping_sub(v106);
    let mut v109: u64 = v108
        .wrapping_add(14871027745525091071 as u64 as u64);
    let mut v110: u64 = v109 >> 2 as u64;
    let mut v111: u64 = v109 >> 1 as u64;
    let mut v112: u64 = v110
        ^ 3084976465138180168 as u64 as u64;
    let mut v113: u64 = v112.wrapping_add(v108);
    let mut v114: u64 = v111
        & 3053419106578415470 as u64 as u64;
    let mut v115: u64 = v113.wrapping_sub(v114);
    let mut v116: u64 = v115
        .wrapping_add(1018395513132428483 as u64 as u64);
    let mut v117: u64 = v116 << 1 as u64;
    let mut v118: u64 = v117
        .wrapping_add(1573354472 as u64 as u64);
    let mut v119: u64 = v118 & 1569394396 as u64 as u64;
    let mut v120: u64 = v115
        .wrapping_add(4005917221 as u64 as u64);
    let mut v121: u64 = v120.wrapping_sub(v119);
    let mut v122: u64 = v115
        .wrapping_add(1856367557350108112 as u64 as u64);
    let mut v123: u64 = v122 >> 25 as u64;
    let mut v124: u64 = v122 >> 24 as u64;
    let mut v125: u64 = v123
        ^ 9168201753787852791 as u64 as u64;
    let mut v126: u64 = v124 & 923271614446 as u64 as u64;
    let mut v127: u64 = v125.wrapping_add(v116);
    let mut v128: u64 = v127.wrapping_add(v126);
    let mut v129: u64 = v128
        .wrapping_add(10116514364139378454 as u64 as u64);
    let mut v130: u64 = v129 >> 9 as u64;
    let mut v131: u64 = v129 >> 8 as u64;
    let mut v132: u64 = v130
        ^ 2612237601896400512 as u64 as u64;
    let mut v133: u64 = v131
        & 35729160975938302 as u64 as u64;
    let mut v134: u64 = v132.wrapping_add(v128);
    let mut v135: u64 = v134.wrapping_sub(v133);
    let mut v136: u64 = v135
        .wrapping_add(7504276762242977942 as u64 as u64);
    let mut v137: u64 = v136 >> 6 as u64;
    let mut v138: u64 = v136 >> 5 as u64;
    let mut v139: u64 = v137
        ^ 12116092640271795008 as u64 as u64;
    let mut v140: u64 = v139.wrapping_add(v135);
    let mut v141: u64 = v138
        & 555627068503619966 as u64 as u64;
    let mut v142: u64 = v140.wrapping_sub(v141);
    let mut v143: u64 = v142
        .wrapping_add(16716601184332027253 as u64 as u64);
    let mut v144: u64 = v143 << 1 as u64;
    let mut v145: u64 = v144
        .wrapping_add(2167664578 as u64 as u64);
    let mut v146: u64 = v145 & 3891300080 as u64 as u64;
    let mut v147: u64 = v143.wrapping_sub(v146);
    let mut v148: u32 = v147 as u32;
    let mut v149: u32 = (v148 as u64)
        .wrapping_add(3029482329 as u64 as u64) as u32;
    let mut v150: u64 = v149 as u64;
    let mut v151: u64 = v142
        .wrapping_add(8760795847847519242 as u64 as u64);
    let mut v152: u64 = v151 >> 29 as u64;
    let mut v153: u64 = v151 >> 28 as u64;
    let mut v154: u64 = v152
        ^ 4842415778159632383 as u64 as u64;
    let mut v155: u64 = v153 & 55564517374 as u64 as u64;
    let mut v156: u64 = v154.wrapping_add(v143);
    let mut v157: u64 = v156.wrapping_add(v155);
    let mut v158: u64 = v157
        .wrapping_add(5648522959065411222 as u64 as u64);
    let mut v159: u64 = v158 >> 14 as u64;
    let mut v160: u64 = v158 >> 13 as u64;
    let mut v161: u64 = v159
        ^ 4408951054838257405 as u64 as u64;
    let mut v162: u64 = v160
        & 2105839098768890 as u64 as u64;
    let mut v163: u64 = v161.wrapping_add(v157);
    let mut v164: u64 = v163.wrapping_add(v162);
    let mut v165: u64 = v164
        .wrapping_add(1239571904227153817 as u64 as u64);
    let mut v166: u64 = v165 >> 5 as u64;
    let mut v167: u64 = v165 >> 4 as u64;
    let mut v168: u64 = v166
        ^ 9241387076656593952 as u64 as u64;
    let mut v169: u64 = v167
        & 1116891425003210686 as u64 as u64;
    let mut v170: u64 = v164
        .wrapping_add(10444928901280111481 as u64 as u64);
    let mut v171: u64 = v170.wrapping_add(v168);
    let mut v172: u64 = v171.wrapping_sub(v169);
    let mut v173: u64 = v172 << 1 as u64;
    let mut v174: u64 = v173
        & 2174618233945138800 as u64 as u64;
    let mut v175: u64 = v172.wrapping_sub(v174);
    let mut v176: u64 = v175
        .wrapping_add(1087309116972569400 as u64 as u64);
    let mut v177: u64 = v176
        ^ 16576085306578551787 as u64 as u64;
    let mut v178: u64 = v89 ^ v176;
    let mut v179: u64 = v176 >> 26 as u64;
    let mut v180: u64 = v176 >> 25 as u64;
    let mut v181: u64 = v179
        ^ 16933498102180482917 as u64 as u64;
    let mut v182: u64 = v180 & 480624967506 as u64 as u64;
    let mut v183: u64 = v182 ^ 425286361360 as u64 as u64;
    let mut v184: u64 = v177
        .wrapping_add(1513245793245626455 as u64 as u64);
    let mut v185: u64 = v184.wrapping_add(v181);
    let mut v186: u64 = v185.wrapping_add(v183);
    let mut v187: u64 = v186
        ^ 18410644752887144407 as u64 as u64;
    let mut v188: u64 = v186 << 1 as u64;
    let mut v189: u64 = v188
        & 18374545432064737198 as u64 as u64;
    let mut v190: u64 = v189.wrapping_add(v187);
    let mut v191: u64 = v190
        .wrapping_add(36099320822407209 as u64 as u64);
    let mut v192: u64 = v191 >> 9 as u64;
    let mut v193: u64 = v191 >> 8 as u64;
    let mut v194: u64 = v192
        ^ 16636283794969583554 as u64 as u64;
    let mut v195: u64 = v193
        & 54016738454388612 as u64 as u64;
    let mut v196: u64 = v194.wrapping_add(v190);
    let mut v197: u64 = v196.wrapping_add(v195);
    let mut v198: u64 = v197
        .wrapping_add(1846559599562375271 as u64 as u64);
    let mut v199: u64 = v198 >> 4 as u64;
    let mut v200: u64 = v198 >> 3 as u64;
    let mut v201: u64 = v199
        ^ 18437559937193080831 as u64 as u64;
    let mut v202: u64 = v200
        & 2287474736180752382 as u64 as u64;
    let mut v203: u64 = v201.wrapping_add(v197);
    let mut v204: u64 = v203.wrapping_add(v202);
    let mut v205: u64 = v204 << 1 as u64;
    let mut v206: u64 = v205
        .wrapping_add(3711487472157692112 as u64 as u64);
    let mut v207: u64 = v206
        & 9915814673496931830 as u64 as u64;
    let mut v208: u64 = v204.wrapping_sub(v207);
    let mut v209: u64 = v208
        .wrapping_add(6813651072827311971 as u64 as u64);
    let mut v210: u64 = v209
        ^ 9250559853455323078 as u64 as u64;
    let mut v211: u64 = v121 ^ v17;
    let mut v212: u64 = v209 >> 29 as u64;
    let mut v213: u64 = v209 >> 28 as u64;
    let mut v214: u64 = v212
        ^ 18149486431022563989 as u64 as u64;
    let mut v215: u64 = v213 & 32073316326 as u64 as u64;
    let mut v216: u64 = v215 ^ 100758212 as u64 as u64;
    let mut v217: u64 = v210
        .wrapping_add(297257659816739853 as u64 as u64);
    let mut v218: u64 = v217.wrapping_add(v214);
    let mut v219: u64 = v218.wrapping_add(v216);
    let mut v220: u64 = v219
        ^ 4593671611327966451 as u64 as u64;
    let mut v221: u64 = v219 << 1 as u64;
    let mut v222: u64 = v221
        & 9187343222655932902 as u64 as u64;
    let mut v223: u64 = v222.wrapping_add(v220);
    let mut v224: u64 = v223
        .wrapping_add(13853072462381585165 as u64 as u64);
    let mut v225: u64 = v224 >> 9 as u64;
    let mut v226: u64 = v224 >> 8 as u64;
    let mut v227: u64 = v225
        ^ 18442077471483356919 as u64 as u64;
    let mut v228: u64 = v226
        & 62724389585538542 as u64 as u64;
    let mut v229: u64 = v227.wrapping_add(v223);
    let mut v230: u64 = v229.wrapping_add(v228);
    let mut v231: u64 = v230
        .wrapping_add(13857739064607779862 as u64 as u64);
    let mut v232: u64 = v231 >> 4 as u64;
    let mut v233: u64 = v231 >> 3 as u64;
    let mut v234: u64 = v232
        ^ 17283662788958052078 as u64 as u64;
    let mut v235: u64 = v233
        & 2285523448924388828 as u64 as u64;
    let mut v236: u64 = v234.wrapping_add(v230);
    let mut v237: u64 = v236.wrapping_add(v235);
    let mut v238: u64 = v237 << 1 as u64;
    let mut v239: u64 = v238
        .wrapping_add(11594896625009007184 as u64 as u64);
    let mut v240: u64 = v239
        & 15541217546615465306 as u64 as u64;
    let mut v241: u64 = v237.wrapping_sub(v240);
    let mut v242: u64 = v241
        .wrapping_add(4344685048957460437 as u64 as u64);
    let mut v243: u64 = v242
        ^ 14453220759618359814 as u64 as u64;
    let mut v244: u64 = v242 ^ v20;
    let mut v245: u32 = v244 as u32;
    let mut v246: u64 = v242 >> 29 as u64;
    let mut v247: u64 = v242 >> 28 as u64;
    let mut v248: u64 = v246
        ^ 1126483094901666 as u64 as u64;
    let mut v249: u64 = v247 & 55428948990 as u64 as u64;
    let mut v250: u64 = v249
        ^ 18446744020001348795 as u64 as u64;
    let mut v251: u64 = v243
        .wrapping_add(18445617617401631233 as u64 as u64);
    let mut v252: u64 = v251.wrapping_add(v248);
    let mut v253: u64 = v252.wrapping_add(v250);
    let mut v254: u64 = v253
        ^ 5759786559578405500 as u64 as u64;
    let mut v255: u64 = v253 << 1 as u64;
    let mut v256: u64 = v255
        & 11519573119156811000 as u64 as u64;
    let mut v257: u64 = v256.wrapping_add(v254);
    let mut v258: u64 = v257
        .wrapping_add(12686957514131146116 as u64 as u64);
    let mut v259: u64 = v258 >> 11 as u64;
    let mut v260: u64 = v258 >> 10 as u64;
    let mut v261: u64 = v259
        ^ 3458473228056258854 as u64 as u64;
    let mut v262: u64 = v260
        & 17431826980917836 as u64 as u64;
    let mut v263: u64 = v261.wrapping_add(v257);
    let mut v264: u64 = v263.wrapping_add(v262);
    let mut v265: u64 = v264
        .wrapping_add(9228484286074887262 as u64 as u64);
    let mut v266: u64 = v265 >> 8 as u64;
    let mut v267: u64 = v265 >> 7 as u64;
    let mut v268: u64 = v266
        ^ 459371218059977920 as u64 as u64;
    let mut v269: u64 = v267
        & 90063880411035262 as u64 as u64;
    let mut v270: u64 = v264
        .wrapping_add(8769113068014909342 as u64 as u64);
    let mut v271: u64 = v270.wrapping_add(v268);
    let mut v272: u64 = v271.wrapping_sub(v269);
    let mut v273: u64 = v272 << 1 as u64;
    let mut v274: u64 = v273
        & 3535849554616213736 as u64 as u64;
    let mut v275: u64 = v272.wrapping_sub(v274);
    let mut v276: u64 = v275
        .wrapping_add(1767924777308106868 as u64 as u64);
    let mut v277: u64 = v276
        ^ 10166554609649015150 as u64 as u64;
    let mut v278: u64 = v178 ^ v276;
    let mut v279: u64 = v276 >> 30 as u64;
    let mut v280: u64 = v276 >> 29 as u64;
    let mut v281: u64 = v279
        ^ 8070448871435967721 as u64 as u64;
    let mut v282: u64 = v280 & 29922158014 as u64 as u64;
    let mut v283: u64 = v282 ^ 18794071084 as u64 as u64;
    let mut v284: u64 = v277
        .wrapping_add(10376295192947854625 as u64 as u64);
    let mut v285: u64 = v284.wrapping_add(v281);
    let mut v286: u64 = v285.wrapping_add(v283);
    let mut v287: u64 = v286
        ^ 8049586199379705305 as u64 as u64;
    let mut v288: u64 = v286 << 1 as u64;
    let mut v289: u64 = v288
        & 16099172398759410610 as u64 as u64;
    let mut v290: u64 = v289.wrapping_add(v287);
    let mut v291: u64 = v290
        .wrapping_add(10397157874329846311 as u64 as u64);
    let mut v292: u64 = v291 >> 14 as u64;
    let mut v293: u64 = v291 >> 13 as u64;
    let mut v294: u64 = v292
        ^ 13795977012624367605 as u64 as u64;
    let mut v295: u64 = v293
        & 650908163391466 as u64 as u64;
    let mut v296: u64 = v294.wrapping_add(v290);
    let mut v297: u64 = v296.wrapping_add(v295);
    let mut v298: u64 = v297
        .wrapping_add(15047924935415030322 as u64 as u64);
    let mut v299: u64 = v298 >> 5 as u64;
    let mut v300: u64 = v298 >> 4 as u64;
    let mut v301: u64 = v299
        ^ 16357188825050518024 as u64 as u64;
    let mut v302: u64 = v300
        & 720345983497526254 as u64 as u64;
    let mut v303: u64 = v301.wrapping_add(v297);
    let mut v304: u64 = v303.wrapping_sub(v302);
    let mut v305: u64 = v304
        .wrapping_add(7586215448309240206 as u64 as u64);
    let mut v306: u64 = v305 << 1 as u64;
    let mut v307: u64 = v306
        .wrapping_add(1173650744 as u64 as u64);
    let mut v308: u64 = v307 & 1969754724 as u64 as u64;
    let mut v309: u64 = v304
        .wrapping_add(398186844 as u64 as u64);
    let mut v310: u64 = v309.wrapping_sub(v308);
    let mut v311: u64 = v304
        .wrapping_add(5237974577127569317 as u64 as u64);
    let mut v312: u64 = v311 >> 30 as u64;
    let mut v313: u64 = v311 >> 29 as u64;
    let mut v314: u64 = v312
        ^ 1308613365316208720 as u64 as u64;
    let mut v315: u64 = v313 & 33151741790 as u64 as u64;
    let mut v316: u64 = v314.wrapping_add(v305);
    let mut v317: u64 = v316.wrapping_sub(v315);
    let mut v318: u64 = v317
        .wrapping_add(14789889837211672007 as u64 as u64);
    let mut v319: u64 = v318 >> 8 as u64;
    let mut v320: u64 = v318 >> 7 as u64;
    let mut v321: u64 = v319
        ^ 7348429751375098611 as u64 as u64;
    let mut v322: u64 = v321.wrapping_add(v317);
    let mut v323: u64 = v278 & 4294967295 as u64 as u64;
    let mut v324: u64 = v323 ^ 4045252028 as u64 as u64;
    let mut v325: u64 = v320
        & 141225507088754150 as u64 as u64;
    let mut v326: u64 = v322.wrapping_add(v325);
    let mut v327: u64 = v326
        .wrapping_add(7441460085836573396 as u64 as u64);
    let mut v328: u64 = v327 >> 5 as u64;
    let mut v329: u64 = v327 >> 4 as u64;
    let mut v330: u32 = v328 as u32;
    let mut v331: u32 = (v330 as u64
        ^ 609620104 as u64 as u64) as u32;
    let mut v332: u32 = v326 as u32;
    let mut v333: u32 = (v331 as u64).wrapping_add(v332 as u64)
        as u32;
    let mut v334: u64 = v211 ^ v310;
    let mut v335: u64 = v334 ^ v209;
    let mut v336: u64 = v335 & 4294967295 as u64 as u64;
    let mut v337: u64 = v336 ^ 898618505 as u64 as u64;
    let mut v338: u32 = v329 as u32;
    let mut v339: u32 = (v338 as u64
        & 3075727086 as u64 as u64) as u32;
    let mut v340: u32 = (v333 as u64).wrapping_sub(v339 as u64)
        as u32;
    let mut v341: u64 = v340 as u64;
    let mut v342: u64 = v7
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v343: u64 = temari_payload_read_sized::<8>(ctx, v342);
    let mut v344: u32 = ((v340 as u64) << 1 as u64)
        as u32;
    let mut v345: u32 = (v344 as u64)
        .wrapping_add(1013363864 as u64 as u64) as u32;
    let mut v346: u32 = (v345 as u64
        & 552477766 as u64 as u64) as u32;
    let mut v347: u32 = (v340 as u64)
        .wrapping_add(1856662639 as u64 as u64) as u32;
    let mut v348: u32 = (v347 as u64).wrapping_sub(v346 as u64)
        as u32;
    let mut v349: u32 = (v348 as u64 ^ v245 as u64) as u32;
    let mut v350: u32 = (v349 as u64 ^ v149 as u64) as u32;
    let mut v351: u32 = (v350 as u64
        ^ 2813744741 as u64 as u64) as u32;
    let mut v352: u64 = v351 as u64;
    let mut v353: u64 = v343
        .wrapping_add(10 as u64 as u64);
    let mut v354: u64 = temari_payload_read_sized::<1>(ctx, v353);
    let mut v355: u64 = v354
        .wrapping_add(5 as u64 as u64);
    let mut v356: u64 = v355 & 15 as u64 as u64;
    let mut v357: u64 = v356.wrapping_add(v343);
    let mut v358: u64 = temari_payload_read_sized::<1>(ctx, v357);
    let mut v359: u64 = v358
        .wrapping_add(15 as u64 as u64);
    let mut v360: u64 = v359 & 15 as u64 as u64;
    let mut v361: u64 = v360.wrapping_add(v343);
    let mut v362: u64 = temari_payload_read_sized::<1>(ctx, v361);
    let mut v363: u64 = v362 & 15 as u64 as u64;
    let mut v364: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v364, v343);
    let mut v366: u64 = v363.wrapping_add(v343);
    let mut v367: u64 = temari_payload_read_sized::<1>(ctx, v366);
    let mut v368: u64 = v367
        .wrapping_add(12 as u64 as u64);
    let mut v369: u64 = v368 & 15 as u64 as u64;
    let mut v370: u64 = v368 << 1 as u64;
    let mut v371: u64 = v370 & 26 as u64 as u64;
    let mut v372: u64 = v369.wrapping_sub(v371);
    let mut v373: u32 = v372 as u32;
    let mut v374: u32 = (v373 as u64)
        .wrapping_add(125 as u64 as u64) as u32;
    let mut v375: u32 = (v374 as u64
        ^ 4277874370 as u64 as u64) as u32;
    let mut v376: u32 = ((v374 as u64) << 1 as u64)
        as u32;
    let mut v377: u32 = (v376 as u64
        & 382 as u64 as u64) as u32;
    let mut v378: u32 = (v377 as u64
        ^ 122 as u64 as u64) as u32;
    let mut v379: u32 = (v375 as u64)
        .wrapping_add(542314178 as u64 as u64) as u32;
    let mut v380: u32 = (v379 as u64).wrapping_add(v378 as u64)
        as u32;
    let mut v381: u64 = v380 as u64;
    let mut v382: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v382, v381);
    let mut v384: u64 = v24 << 32 as u64;
    let mut v385: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v386: u64 = (v384 as i64 >> 30 as u64)
        as u64;
    let mut v387: u64 = v386.wrapping_add(v385);
    let mut v388: u64 = temari_payload_read_sized::<4>(ctx, v387);
    let mut v389: u64 = v388 << 32 as u64;
    let mut v390: u64 = (v389 as i64 >> 32 as u64)
        as u64;
    let mut v391: u64 = p1
        .wrapping_add(3971828 as u64 as u64);
    let mut v392: u64 = v390.wrapping_add(v391);
    let mut v393: u8 = ((v392 < v391) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v394: u64 = (18446744073705579787 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v395: u64 = v394 ^ v390;
    let mut v396: u64 = v392 ^ v391;
    let mut v397: u64 = v396 & v395;
    let mut v398: u8 = ((v392 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v399: u8 = v392 as u8;
    let mut v400: u8 = (v399 as u64 >> 4 as u64)
        as u8;
    let mut v401: u8 = (v400 as u64 ^ v399 as u64) as u8;
    let mut v402: u8 = (v401 as u64 >> 2 as u64)
        as u8;
    let mut v403: u8 = (v402 as u64 ^ v401 as u64) as u8;
    let mut v404: u8 = (v403 as u64 >> 1 as u64)
        as u8;
    let mut v405: u8 = (v404 as u64 ^ v403 as u64) as u8;
    let mut v406: u64 = v392.wrapping_sub(p1);
    *p0 = 2947805333 as u64 as u64;
    *v1 = v352;
    *v2 = v385;
    *v3 = v392;
    *v4 = v341;
    *v5 = v317;
    *v6 = v7;
    *v8 = v9;
    *v10 = 2101191547 as u64 as u64;
    *v11 = 55564517374 as u64 as u64;
    *v12 = v324;
    *v14 = 31684627980 as u64 as u64;
    *v15 = v150;
    *v16 = v337;
    *v18 = v26;
    *v19 = v20;
    let mut v423: u8 = ((v405 as u64) << 2 as u64)
        as u8;
    let mut v424: u8 = (v423 as u64
        & 4 as u64 as u64) as u8;
    let mut v425: u8 = v393;
    let mut v426: u8 = (v424 as u64 | v425 as u64) as u8;
    let mut v427: u8 = (v426 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v428: u64 = v427 as u64;
    let mut v429: u64 = (if v398 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v430: u64 = v392 >> 56 as u64;
    let mut v431: u64 = v430 & 128 as u64 as u64;
    let mut v432: u64 = v397 >> 52 as u64;
    let mut v433: u64 = v432 & 2048 as u64 as u64;
    let mut v434: u64 = v431 | v429;
    let mut v435: u64 = v434 | v433;
    let mut v436: u64 = v435 | v428;
    *v21 = v436;
    *v22 = 2245 as u64 as u64;
    return v406;
}
pub(crate) unsafe fn temari_payload_block_3ca490(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v25, v21);
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<4>(ctx, v27);
    let mut v29: u32 = v28 as u32;
    let mut v30: u8 = ((v29 < 525221249 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u32 = v12 as u32;
    let mut v32: u64 = v12
        .wrapping_add(2193775749 as u64 as u64);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    let mut v34: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35.wrapping_add(v33);
    let mut v37: u64 = temari_payload_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v37 & 255 as u64 as u64;
    let mut v39: u64 = v38 ^ 2021391871 as u64 as u64;
    let mut v40: u64 = v37 << 1 as u64;
    let mut v41: u64 = v40 & 510 as u64 as u64;
    let mut v42: u64 = v39.wrapping_add(v41);
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = (v43 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v45: u32 = (v43 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v46: u32 = (v45 as u64)
        .wrapping_add(1169743582 as u64 as u64) as u32;
    let mut v47: u32 = (v46 as u64
        & 2969748806 as u64 as u64) as u32;
    let mut v48: u32 = (v44 as u64).wrapping_sub(v47 as u64) as u32;
    let mut v49: u32 = (v48 as u64)
        .wrapping_add(4217229842 as u64 as u64) as u32;
    let mut v50: u32 = v0 as u32;
    let mut v51: u32 = (v49 as u64 ^ v50 as u64) as u32;
    let mut v52: u32 = (v51 as u64
        ^ 1148088151 as u64 as u64) as u32;
    let mut v53: u32 = (v31 as u64)
        .wrapping_add(2193775749 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64).wrapping_add(v52 as u64) as u32;
    let mut v55: u32 = (v54 as u64
        ^ 4026523567 as u64 as u64) as u32;
    let mut v56: u32 = ((v54 as u64) << 1 as u64)
        as u32;
    let mut v57: u32 = (v56 as u64
        & 3758079838 as u64 as u64) as u32;
    let mut v58: u32 = (v57 as u64).wrapping_add(v55 as u64) as u32;
    let mut v59: u32 = (v58 as u64)
        .wrapping_add(268443729 as u64 as u64) as u32;
    let mut v60: u32 = (v59 as u64 >> 16 as u64)
        as u32;
    let mut v61: u32 = (v60 as u64
        ^ 3810660581 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64).wrapping_add(v58 as u64) as u32;
    let mut v63: u32 = (v59 as u64 >> 15 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        & 122420 as u64 as u64) as u32;
    let mut v65: u32 = (v62 as u64).wrapping_sub(v64 as u64) as u32;
    let mut v66: u32 = (v65 as u64)
        .wrapping_add(752750444 as u64 as u64) as u32;
    let mut v67: u32 = (v66 as u64 >> 8 as u64)
        as u32;
    let mut v68: u32 = (v67 as u64
        ^ 2134826473 as u64 as u64) as u32;
    let mut v69: u32 = (v66 as u64 >> 7 as u64)
        as u32;
    let mut v70: u32 = (v68 as u64).wrapping_add(v65 as u64) as u32;
    let mut v71: u32 = (v69 as u64
        & 8240082 as u64 as u64) as u32;
    let mut v72: u32 = (v70 as u64).wrapping_add(v71 as u64) as u32;
    let mut v73: u32 = (v72 as u64)
        .wrapping_add(1295831100 as u64 as u64) as u32;
    let mut v74: u32 = (v72 as u64)
        .wrapping_add(2912891267 as u64 as u64) as u32;
    let mut v75: u32 = v15 as u32;
    let mut v76: u32 = (v74 as u64 ^ v75 as u64) as u32;
    let mut v77: u32 = (v76 as u64
        ^ 1211887509 as u64 as u64) as u32;
    let mut v78: u32 = ((v77 as u64) << 1 as u64)
        as u32;
    let mut v79: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v80: u32 = (v79 as u64)
        .wrapping_add(1504755450 as u64 as u64) as u32;
    let mut v81: u32 = (v78 as u64
        & 467899044 as u64 as u64) as u32;
    let mut v82: u32 = (v80 as u64
        & 1511702996 as u64 as u64) as u32;
    let mut v83: u32 = (v79 as u64)
        .wrapping_add(1922874214 as u64 as u64) as u32;
    let mut v84: u32 = (v72 as u64)
        .wrapping_add(656576675 as u64 as u64) as u32;
    let mut v85: u32 = (v84 as u64).wrapping_sub(v82 as u64) as u32;
    let mut v86: u32 = (v83 as u64
        & 2106601672 as u64 as u64) as u32;
    let mut v87: u32 = (v73 as u64).wrapping_sub(v86 as u64) as u32;
    let mut v88: u32 = (v87 as u64)
        .wrapping_add(940996119 as u64 as u64) as u32;
    let mut v89: u32 = (v49 as u64 ^ v88 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        ^ 1716091591 as u64 as u64) as u32;
    let mut v91: u32 = (v53 as u64).wrapping_add(v90 as u64) as u32;
    let mut v92: u32 = v19 as u32;
    let mut v93: u32 = (v91 as u64
        ^ 2146106879 as u64 as u64) as u32;
    let mut v94: u32 = ((v91 as u64) << 1 as u64)
        as u32;
    let mut v95: u32 = (v94 as u64
        & 4292213758 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64).wrapping_add(v93 as u64) as u32;
    let mut v97: u32 = (v96 as u64)
        .wrapping_add(2148860417 as u64 as u64) as u32;
    let mut v98: u32 = (v97 as u64 >> 16 as u64)
        as u32;
    let mut v99: u32 = (v98 as u64
        ^ 2877298746 as u64 as u64) as u32;
    let mut v100: u32 = (v97 as u64 >> 15 as u64)
        as u32;
    let mut v101: u32 = (v99 as u64).wrapping_add(v96 as u64) as u32;
    let mut v102: u32 = (v100 as u64
        & 118666 as u64 as u64) as u32;
    let mut v103: u32 = (v101 as u64).wrapping_sub(v102 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64)
        .wrapping_add(3566528967 as u64 as u64) as u32;
    let mut v105: u32 = (v77 as u64)
        .wrapping_add(233949522 as u64 as u64) as u32;
    let mut v106: u32 = (v105 as u64).wrapping_sub(v81 as u64)
        as u32;
    let mut v107: u32 = (v104 as u64 >> 8 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64
        ^ 3195002212 as u64 as u64) as u32;
    let mut v109: u32 = (v104 as u64 >> 7 as u64)
        as u32;
    let mut v110: u32 = (v108 as u64).wrapping_add(v103 as u64)
        as u32;
    let mut v111: u32 = (v109 as u64
        & 14662344 as u64 as u64) as u32;
    let mut v112: u32 = (v110 as u64).wrapping_add(v111 as u64)
        as u32;
    let mut v113: u32 = (v112 as u64)
        .wrapping_add(1795100357 as u64 as u64) as u32;
    let mut v114: u32 = (v112 as u64)
        .wrapping_add(371526755 as u64 as u64) as u32;
    let mut v115: u32 = (v106 as u64 ^ v114 as u64) as u32;
    let mut v116: u32 = (v115 as u64
        ^ 233949522 as u64 as u64) as u32;
    let mut v117: u32 = ((v113 as u64) << 1 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64)
        .wrapping_add(4013422504 as u64 as u64) as u32;
    let mut v119: u32 = (v117 as u64)
        .wrapping_add(136573972 as u64 as u64) as u32;
    let mut v120: u32 = (v118 as u64
        & 4037125384 as u64 as u64) as u32;
    let mut v121: u32 = (v119 as u64
        & 1012371608 as u64 as u64) as u32;
    let mut v122: u32 = (v113 as u64).wrapping_sub(v121 as u64)
        as u32;
    let mut v123: u32 = (v122 as u64)
        .wrapping_add(1648214614 as u64 as u64) as u32;
    let mut v124: u64 = v123 as u64;
    let mut v125: u32 = (v49 as u64 ^ v123 as u64) as u32;
    let mut v126: u32 = (v125 as u64
        ^ 1185589999 as u64 as u64) as u32;
    let mut v127: u32 = (v53 as u64).wrapping_add(v126 as u64)
        as u32;
    let mut v128: u32 = (v112 as u64)
        .wrapping_add(3672890653 as u64 as u64) as u32;
    let mut v129: u32 = (v128 as u64).wrapping_sub(v120 as u64)
        as u32;
    let mut v130: u32 = (v127 as u64
        ^ 3749179150 as u64 as u64) as u32;
    let mut v131: u32 = ((v127 as u64) << 1 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64
        & 3203391004 as u64 as u64) as u32;
    let mut v133: u32 = (v132 as u64).wrapping_add(v130 as u64)
        as u32;
    let mut v134: u32 = (v133 as u64)
        .wrapping_add(545788146 as u64 as u64) as u32;
    let mut v135: u32 = (v134 as u64 >> 16 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64
        ^ 3221506248 as u64 as u64) as u32;
    let mut v137: u32 = (v134 as u64 >> 15 as u64)
        as u32;
    let mut v138: u32 = (v136 as u64).wrapping_add(v133 as u64)
        as u32;
    let mut v139: u32 = (v137 as u64
        & 93806 as u64 as u64) as u32;
    let mut v140: u32 = (v138 as u64).wrapping_sub(v139 as u64)
        as u32;
    let mut v141: u32 = (v140 as u64)
        .wrapping_add(1619249194 as u64 as u64) as u32;
    let mut v142: u32 = (v141 as u64 >> 8 as u64)
        as u32;
    let mut v143: u32 = (v142 as u64
        ^ 1809842141 as u64 as u64) as u32;
    let mut v144: u32 = (v141 as u64 >> 7 as u64)
        as u32;
    let mut v145: u32 = (v143 as u64).wrapping_add(v140 as u64)
        as u32;
    let mut v146: u32 = (v144 as u64
        & 29360058 as u64 as u64) as u32;
    let mut v147: u32 = (v145 as u64).wrapping_add(v146 as u64)
        as u32;
    let mut v148: u32 = (v147 as u64)
        .wrapping_add(803345731 as u64 as u64) as u32;
    let mut v149: u32 = (v147 as u64)
        .wrapping_add(4104374349 as u64 as u64) as u32;
    let mut v150: u32 = v2 as u32;
    let mut v151: u64 = v2 & 4294967295 as u64 as u64;
    let mut v152: u32 = ((v116 as u64) << 1 as u64)
        as u32;
    let mut v153: u32 = (v152 as u64
        & 207019370 as u64 as u64) as u32;
    let mut v154: u32 = (v116 as u64)
        .wrapping_add(103509685 as u64 as u64) as u32;
    let mut v155: u32 = (v154 as u64).wrapping_sub(v153 as u64)
        as u32;
    let mut v156: u32 = ((v147 as u64) << 1 as u64)
        as u32;
    let mut v157: u32 = (v156 as u64)
        .wrapping_add(36932870 as u64 as u64) as u32;
    let mut v158: u32 = (v157 as u64
        & 673242916 as u64 as u64) as u32;
    let mut v159: u32 = (v155 as u64 ^ v149 as u64) as u32;
    let mut v160: u32 = (v159 as u64
        ^ 103509685 as u64 as u64) as u32;
    let mut v161: u64 = v160 as u64;
    let mut v162: u32 = (v147 as u64)
        .wrapping_add(1428829717 as u64 as u64) as u32;
    let mut v163: u32 = (v162 as u64).wrapping_sub(v158 as u64)
        as u32;
    let mut v164: u32 = (v156 as u64)
        .wrapping_add(455051634 as u64 as u64) as u32;
    let mut v165: u32 = (v164 as u64
        & 970857448 as u64 as u64) as u32;
    let mut v166: u32 = (v148 as u64).wrapping_sub(v165 as u64)
        as u32;
    let mut v167: u64 = v12.wrapping_add(1 as u64 as u64);
    let mut v168: u64 = v167 & 4294967295 as u64 as u64;
    let mut v169: u32 = (v166 as u64)
        .wrapping_add(2057092458 as u64 as u64) as u32;
    let mut v170: u64 = v169 as u64;
    let mut v171: u32 = (v85 as u64 ^ v92 as u64) as u32;
    let mut v172: u32 = (v171 as u64 ^ v129 as u64) as u32;
    let mut v173: u32 = (v172 as u64 ^ v163 as u64) as u32;
    let mut v174: u32 = (v173 as u64
        ^ 1095622140 as u64 as u64) as u32;
    let mut v175: u64 = v174 as u64;
    let mut v176: u32 = (v31 as u64)
        .wrapping_add(2718996999 as u64 as u64) as u32;
    let mut v177: u64 = v176 as u64;
    let mut v178: u32 = ((v160 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 2423775018 as u64 as u64) as u32;
    let mut v180: u32 = (v160 as u64)
        .wrapping_add(1211887509 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64).wrapping_sub(v179 as u64)
        as u32;
    let mut v182: u64 = v181 as u64;
    let mut v183: u64 = temari_payload_read_sized::<4>(ctx, v27);
    let mut v184: u8 = ((v176 > 525221248 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v185: u8 = ((v184 as u64 ^ v30 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v186: u32 = v183 as u32;
    let mut v187: u8 = ((v176 < v186) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v188: u8 = ((if v185 as i32 != 0 {
        v187 as i32
    } else {
        v30 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v189: u64 = v188 as u64;
    let mut v190: u64 = temari_payload_read_sized::<8>(ctx, v25);
    let mut v191: u8 = ((v188 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v192: u64 = v191 as u64;
    let mut v193: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v194: u64 = v190.wrapping_add(v189);
    let mut v195: u64 = (if v188 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v196: u64 = v195 | v192;
    let mut v197: u64 = v196 << 1 as u64;
    let mut v198: u64 = v197.wrapping_add(v190);
    let mut v199: u64 = v198 & 4294967295 as u64 as u64;
    let mut v200: u32 = (v88 as u64 ^ v150 as u64) as u32;
    let mut v201: u32 = (v200 as u64 ^ v123 as u64) as u32;
    let mut v202: u32 = (v201 as u64 ^ v169 as u64) as u32;
    let mut v203: u64 = v194 << 32 as u64;
    let mut v204: u64 = (v203 as i64 >> 30 as u64)
        as u64;
    let mut v205: u64 = v204.wrapping_add(v193);
    let mut v206: u64 = temari_payload_read_sized::<4>(ctx, v205);
    let mut v207: u64 = v206 << 32 as u64;
    let mut v208: u64 = (v207 as i64 >> 32 as u64)
        as u64;
    let mut v209: u64 = p1
        .wrapping_add(3974288 as u64 as u64);
    let mut v210: u64 = v208.wrapping_add(v209);
    let mut v211: u32 = (v202 as u64
        ^ 1007476188 as u64 as u64) as u32;
    let mut v212: u8 = ((v202 == 1007476188 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v213: u8 = v211 as u8;
    let mut v214: u8 = (v213 as u64 >> 4 as u64)
        as u8;
    let mut v215: u8 = (v214 as u64 ^ v213 as u64) as u8;
    let mut v216: u8 = (v215 as u64 >> 2 as u64)
        as u8;
    let mut v217: u8 = (v216 as u64 ^ v215 as u64) as u8;
    let mut v218: u8 = (v217 as u64 >> 1 as u64)
        as u8;
    let mut v219: u8 = (v218 as u64 ^ v217 as u64) as u8;
    let mut v220: u64 = v211 as u64;
    *p0 = v170;
    *v1 = v220;
    *v3 = v210;
    *v4 = v209;
    *v5 = v124;
    *v6 = v190;
    *v7 = v8;
    *v9 = v10;
    *v11 = v168;
    *v13 = v177;
    *v14 = v182;
    *v16 = v193;
    *v17 = v151;
    *v18 = v175;
    *v20 = v199;
    *v22 = v161;
    let mut v237: u8 = ((v219 as u64) << 2 as u64)
        as u8;
    let mut v238: u8 = (v237 as u64
        & 4 as u64 as u64) as u8;
    let mut v239: u8 = (v238 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v240: u64 = v239 as u64;
    let mut v241: u64 = (if v212 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v242: u32 = (v202 as u64 >> 24 as u64)
        as u32;
    let mut v243: u32 = (v242 as u64
        & 128 as u64 as u64) as u32;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = v241 | v244;
    let mut v246: u64 = v245 | v240;
    *v23 = v246;
    *v24 = 2245 as u64 as u64;
    let mut v249: u64 = v210.wrapping_sub(p1);
    return v249;
}
pub(crate) unsafe fn temari_payload_block_3ca7e5(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = v10
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v14 & 4294967295 as u64 as u64;
    let mut v35: u64 = v25 << 32 as u64;
    let mut v36: u64 = v25
        .wrapping_add(4294967294 as u64 as u64);
    let mut v37: u64 = v36 & 4294967295 as u64 as u64;
    let mut v38: u64 = (v35 as i64 >> 30 as u64)
        as u64;
    let mut v39: u64 = v38.wrapping_add(v19);
    let mut v40: u64 = temari_payload_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 32 as u64)
        as u64;
    let mut v43: u64 = p1
        .wrapping_add(3975141 as u64 as u64);
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u8 = ((v44 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v46: u64 = (18446744073705576474 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v47: u64 = v46 ^ v42;
    let mut v48: u64 = v44 ^ v43;
    let mut v49: u64 = v48 & v47;
    let mut v50: u8 = ((v44 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u8 = v44 as u8;
    let mut v52: u8 = (v51 as u64 >> 4 as u64) as u8;
    let mut v53: u8 = (v52 as u64 ^ v51 as u64) as u8;
    let mut v54: u8 = (v53 as u64 >> 2 as u64) as u8;
    let mut v55: u8 = (v54 as u64 ^ v53 as u64) as u8;
    let mut v56: u8 = (v55 as u64 >> 1 as u64) as u8;
    let mut v57: u8 = (v56 as u64 ^ v55 as u64) as u8;
    let mut v58: u64 = v44.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v42;
    *v4 = v44;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v34;
    *v15 = v34;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v37;
    *v26 = v27;
    let mut v75: u8 = ((v57 as u64) << 2 as u64)
        as u8;
    let mut v76: u8 = (v75 as u64 & 4 as u64 as u64)
        as u8;
    let mut v77: u8 = v45;
    let mut v78: u8 = (v76 as u64 | v77 as u64) as u8;
    let mut v79: u8 = (v78 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v50 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v44 >> 56 as u64;
    let mut v83: u64 = v82 & 128 as u64 as u64;
    let mut v84: u64 = v49 >> 52 as u64;
    let mut v85: u64 = v84 & 2048 as u64 as u64;
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v28 = v88;
    *v29 = 2245 as u64 as u64;
    return v58;
}
pub(crate) unsafe fn temari_payload_block_3ca820(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u32 = v12 as u32;
    let mut v27: u64 = v12
        .wrapping_add(2193775749 as u64 as u64);
    let mut v28: u64 = v27 & 4294967295 as u64 as u64;
    let mut v29: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30.wrapping_add(v28);
    let mut v32: u64 = temari_payload_read_sized::<1>(ctx, v31);
    let mut v33: u64 = v32 & 255 as u64 as u64;
    let mut v34: u64 = v33 ^ 2004877109 as u64 as u64;
    let mut v35: u64 = v32 << 1 as u64;
    let mut v36: u64 = v35 & 106 as u64 as u64;
    let mut v37: u64 = v36.wrapping_add(v34);
    let mut v38: u64 = v2 & 4294967295 as u64 as u64;
    let mut v39: u32 = v37 as u32;
    let mut v40: u32 = (v39 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v41: u32 = (v39 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(2082776586 as u64 as u64) as u32;
    let mut v43: u32 = (v42 as u64
        & 3157681754 as u64 as u64) as u32;
    let mut v44: u32 = (v40 as u64).wrapping_sub(v43 as u64) as u32;
    let mut v45: u32 = (v44 as u64)
        .wrapping_add(2620229170 as u64 as u64) as u32;
    let mut v46: u32 = v0 as u32;
    let mut v47: u32 = (v45 as u64 ^ v46 as u64) as u32;
    let mut v48: u32 = (v47 as u64
        ^ 1123303129 as u64 as u64) as u32;
    let mut v49: u32 = (v26 as u64)
        .wrapping_add(2193775749 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64).wrapping_add(v48 as u64) as u32;
    let mut v51: u32 = (v50 as u64
        ^ 3684261871 as u64 as u64) as u32;
    let mut v52: u32 = ((v50 as u64) << 1 as u64)
        as u32;
    let mut v53: u32 = (v52 as u64
        & 3073556446 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64).wrapping_add(v51 as u64) as u32;
    let mut v55: u32 = (v54 as u64)
        .wrapping_add(610705425 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64 >> 16 as u64)
        as u32;
    let mut v57: u32 = (v56 as u64
        ^ 145625393 as u64 as u64) as u32;
    let mut v58: u32 = (v57 as u64).wrapping_add(v54 as u64) as u32;
    let mut v59: u32 = (v55 as u64 >> 15 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64
        & 122268 as u64 as u64) as u32;
    let mut v61: u32 = (v58 as u64).wrapping_sub(v60 as u64) as u32;
    let mut v62: u32 = (v61 as u64)
        .wrapping_add(465080032 as u64 as u64) as u32;
    let mut v63: u32 = (v62 as u64 >> 8 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        ^ 1800785848 as u64 as u64) as u32;
    let mut v65: u32 = (v62 as u64 >> 7 as u64)
        as u32;
    let mut v66: u32 = (v64 as u64).wrapping_add(v61 as u64) as u32;
    let mut v67: u32 = (v65 as u64
        & 11247472 as u64 as u64) as u32;
    let mut v68: u32 = (v66 as u64).wrapping_add(v67 as u64) as u32;
    let mut v69: u32 = (v68 as u64)
        .wrapping_add(430472306 as u64 as u64) as u32;
    let mut v70: u32 = (v68 as u64)
        .wrapping_add(2959261480 as u64 as u64) as u32;
    let mut v71: u32 = v16 as u32;
    let mut v72: u32 = (v70 as u64 ^ v71 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 1211887509 as u64 as u64) as u32;
    let mut v74: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v75: u32 = (v74 as u64
        & 2096486078 as u64 as u64) as u32;
    let mut v76: u32 = ((v68 as u64) << 1 as u64)
        as u32;
    let mut v77: u32 = (v76 as u64)
        .wrapping_add(4189158076 as u64 as u64) as u32;
    let mut v78: u32 = (v77 as u64
        & 2473473232 as u64 as u64) as u32;
    let mut v79: u32 = (v68 as u64)
        .wrapping_add(1183832006 as u64 as u64) as u32;
    let mut v80: u32 = (v79 as u64).wrapping_sub(v78 as u64) as u32;
    let mut v81: u32 = (v76 as u64)
        .wrapping_add(312309544 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64
        & 688999166 as u64 as u64) as u32;
    let mut v83: u32 = (v69 as u64).wrapping_sub(v82 as u64) as u32;
    let mut v84: u32 = (v83 as u64)
        .wrapping_add(1143923873 as u64 as u64) as u32;
    let mut v85: u32 = (v45 as u64 ^ v84 as u64) as u32;
    let mut v86: u32 = (v85 as u64
        ^ 1251186258 as u64 as u64) as u32;
    let mut v87: u32 = v20 as u32;
    let mut v88: u32 = (v49 as u64).wrapping_add(v86 as u64) as u32;
    let mut v89: u32 = (v88 as u64
        ^ 1862261439 as u64 as u64) as u32;
    let mut v90: u32 = ((v88 as u64) << 1 as u64)
        as u32;
    let mut v91: u32 = (v90 as u64
        & 3724522878 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_add(v89 as u64) as u32;
    let mut v93: u32 = (v92 as u64)
        .wrapping_add(2432705857 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64 >> 16 as u64)
        as u32;
    let mut v95: u32 = (v94 as u64
        ^ 540610320 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64).wrapping_add(v92 as u64) as u32;
    let mut v97: u32 = (v93 as u64 >> 15 as u64)
        as u32;
    let mut v98: u32 = (v97 as u64
        & 123358 as u64 as u64) as u32;
    let mut v99: u32 = (v96 as u64).wrapping_sub(v98 as u64) as u32;
    let mut v100: u32 = (v73 as u64)
        .wrapping_add(1048243039 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64).wrapping_sub(v75 as u64)
        as u32;
    let mut v102: u32 = (v99 as u64)
        .wrapping_add(1892095537 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64 >> 8 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64
        ^ 3136659311 as u64 as u64) as u32;
    let mut v105: u32 = (v104 as u64).wrapping_add(v99 as u64)
        as u32;
    let mut v106: u32 = (v102 as u64 >> 7 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64
        & 32194270 as u64 as u64) as u32;
    let mut v108: u32 = (v105 as u64).wrapping_add(v107 as u64)
        as u32;
    let mut v109: u32 = (v108 as u64)
        .wrapping_add(921958133 as u64 as u64) as u32;
    let mut v110: u32 = (v108 as u64)
        .wrapping_add(3050403522 as u64 as u64) as u32;
    let mut v111: u32 = ((v108 as u64) << 1 as u64)
        as u32;
    let mut v112: u32 = (v111 as u64)
        .wrapping_add(76474864 as u64 as u64) as u32;
    let mut v113: u32 = (v101 as u64 ^ v110 as u64) as u32;
    let mut v114: u32 = (v113 as u64
        ^ 1048243039 as u64 as u64) as u32;
    let mut v115: u32 = (v111 as u64)
        .wrapping_add(494593628 as u64 as u64) as u32;
    let mut v116: u32 = (v115 as u64
        & 1197436200 as u64 as u64) as u32;
    let mut v117: u32 = (v109 as u64).wrapping_sub(v116 as u64)
        as u32;
    let mut v118: u32 = (v112 as u64
        & 3710736148 as u64 as u64) as u32;
    let mut v119: u32 = (v117 as u64)
        .wrapping_add(997798605 as u64 as u64) as u32;
    let mut v120: u32 = (v45 as u64 ^ v119 as u64) as u32;
    let mut v121: u32 = (v120 as u64
        ^ 2108982713 as u64 as u64) as u32;
    let mut v122: u32 = (v49 as u64).wrapping_add(v121 as u64)
        as u32;
    let mut v123: u32 = (v122 as u64
        ^ 1058011626 as u64 as u64) as u32;
    let mut v124: u32 = ((v122 as u64) << 1 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 2116023252 as u64 as u64) as u32;
    let mut v126: u32 = (v125 as u64).wrapping_add(v123 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64)
        .wrapping_add(3236955670 as u64 as u64) as u32;
    let mut v128: u32 = (v127 as u64 >> 16 as u64)
        as u32;
    let mut v129: u32 = (v128 as u64
        ^ 1214582789 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64).wrapping_add(v126 as u64)
        as u32;
    let mut v131: u32 = ((v114 as u64) << 1 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64
        & 1084184000 as u64 as u64) as u32;
    let mut v133: u32 = (v108 as u64)
        .wrapping_add(1893605506 as u64 as u64) as u32;
    let mut v134: u32 = (v133 as u64).wrapping_sub(v118 as u64)
        as u32;
    let mut v135: u32 = (v127 as u64 >> 15 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64
        & 122868 as u64 as u64) as u32;
    let mut v137: u32 = (v130 as u64).wrapping_sub(v136 as u64)
        as u32;
    let mut v138: u64 = v14.wrapping_add(1 as u64 as u64);
    let mut v139: u32 = (v137 as u64)
        .wrapping_add(2022372881 as u64 as u64) as u32;
    let mut v140: u32 = (v139 as u64 >> 8 as u64)
        as u32;
    let mut v141: u32 = (v140 as u64
        ^ 4286570431 as u64 as u64) as u32;
    let mut v142: u32 = (v141 as u64).wrapping_add(v137 as u64)
        as u32;
    let mut v143: u32 = (v139 as u64 >> 7 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64
        & 16760702 as u64 as u64) as u32;
    let mut v145: u32 = (v114 as u64)
        .wrapping_add(542092000 as u64 as u64) as u32;
    let mut v146: u32 = (v145 as u64).wrapping_sub(v132 as u64)
        as u32;
    let mut v147: u32 = (v142 as u64).wrapping_add(v144 as u64)
        as u32;
    let mut v148: u32 = (v147 as u64)
        .wrapping_add(855624297 as u64 as u64) as u32;
    let mut v149: u64 = v148 as u64;
    let mut v150: u32 = (v147 as u64)
        .wrapping_add(2030769746 as u64 as u64) as u32;
    let mut v151: u32 = (v146 as u64 ^ v150 as u64) as u32;
    let mut v152: u32 = (v151 as u64
        ^ 542092000 as u64 as u64) as u32;
    let mut v153: u64 = v152 as u64;
    let mut v154: u32 = ((v147 as u64) << 1 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64)
        .wrapping_add(184690960 as u64 as u64) as u32;
    let mut v156: u32 = (v155 as u64
        & 2022004906 as u64 as u64) as u32;
    let mut v157: u32 = (v154 as u64)
        .wrapping_add(602809724 as u64 as u64) as u32;
    let mut v158: u32 = (v157 as u64
        & 970857448 as u64 as u64) as u32;
    let mut v159: u32 = (v148 as u64).wrapping_sub(v158 as u64)
        as u32;
    let mut v160: u32 = ((v152 as u64) << 1 as u64)
        as u32;
    let mut v161: u32 = (v160 as u64
        & 2423775018 as u64 as u64) as u32;
    let mut v162: u32 = (0 as u64 as u64)
        .wrapping_sub(v161 as u64) as u32;
    let mut v163: u64 = v162 as u64;
    let mut v164: u32 = (v147 as u64)
        .wrapping_add(29606109 as u64 as u64) as u32;
    let mut v165: u32 = (v164 as u64).wrapping_sub(v156 as u64)
        as u32;
    let mut v166: u32 = (v159 as u64)
        .wrapping_add(4226176585 as u64 as u64) as u32;
    let mut v167: u64 = v166 as u64;
    let mut v168: u32 = (v80 as u64 ^ v87 as u64) as u32;
    let mut v169: u32 = (v168 as u64 ^ v134 as u64) as u32;
    let mut v170: u32 = (v169 as u64 ^ v165 as u64) as u32;
    let mut v171: u32 = (v170 as u64
        ^ 459480503 as u64 as u64) as u32;
    let mut v172: u64 = v171 as u64;
    let mut v173: u32 = (v26 as u64)
        .wrapping_add(2193775750 as u64 as u64) as u32;
    let mut v174: u8 = ((v173 < 16 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v175: u32 = v2 as u32;
    let mut v176: u32 = (v84 as u64 ^ v175 as u64) as u32;
    let mut v177: u32 = (v176 as u64 ^ v119 as u64) as u32;
    let mut v178: u32 = (v177 as u64 ^ v166 as u64) as u32;
    let mut v179: u32 = (v178 as u64
        ^ 734535199 as u64 as u64) as u32;
    let mut v180: u64 = v179 as u64;
    let mut v181: u32 = (v26 as u64)
        .wrapping_add(2193775734 as u64 as u64) as u32;
    let mut v182: u8 = ((v181 < 4294967280 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v183: u64 = (if v182 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v184: u64 = v183.wrapping_add(v22);
    let mut v185: u64 = v184 & 4294967295 as u64 as u64;
    let mut v186: u64 = v178 as u64;
    let mut v187: u64 = v174 as u64;
    let mut v188: u64 = v22.wrapping_add(v187);
    let mut v189: u64 = v188 << 32 as u64;
    let mut v190: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v191: u64 = (v189 as i64 >> 30 as u64)
        as u64;
    let mut v192: u64 = v190.wrapping_add(v191);
    let mut v193: u64 = temari_payload_read_sized::<4>(ctx, v192);
    let mut v194: u64 = v193 << 32 as u64;
    let mut v195: u64 = (v194 as i64 >> 32 as u64)
        as u64;
    let mut v196: u64 = p1
        .wrapping_add(3975200 as u64 as u64);
    let mut v197: u64 = v195.wrapping_add(v196);
    let mut v198: u32 = (v152 as u64).wrapping_sub(v161 as u64)
        as u32;
    let mut v199: u32 = (v198 as u64)
        .wrapping_add(1211887509 as u64 as u64) as u32;
    let mut v200: u8 = ((v198 > 3083079786 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v201: u32 = (v198 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v202: u32 = (v199 as u64 & v201 as u64) as u32;
    let mut v203: u8 = ((v199 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v204: u8 = v199 as u8;
    let mut v205: u8 = (v204 as u64 >> 4 as u64)
        as u8;
    let mut v206: u8 = (v205 as u64 ^ v204 as u64) as u8;
    let mut v207: u8 = (v206 as u64 >> 2 as u64)
        as u8;
    let mut v208: u8 = (v207 as u64 ^ v206 as u64) as u8;
    let mut v209: u8 = (v208 as u64 >> 1 as u64)
        as u8;
    let mut v210: u8 = (v209 as u64 ^ v208 as u64) as u8;
    let mut v211: u64 = v199 as u64;
    *p0 = v167;
    *v1 = v180;
    *v3 = v197;
    *v4 = v196;
    *v5 = v153;
    *v6 = v163;
    *v7 = v8;
    *v9 = v10;
    *v11 = v138;
    *v13 = v138;
    *v15 = v211;
    *v17 = v186;
    *v18 = v149;
    *v19 = v172;
    *v21 = v185;
    *v23 = v38;
    let mut v228: u8 = ((v210 as u64) << 2 as u64)
        as u8;
    let mut v229: u8 = (v228 as u64
        & 4 as u64 as u64) as u8;
    let mut v230: u8 = v200;
    let mut v231: u8 = (v229 as u64 | v230 as u64) as u8;
    let mut v232: u8 = (v231 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v233: u64 = v232 as u64;
    let mut v234: u64 = (if v203 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v235: u32 = (v199 as u64 >> 24 as u64)
        as u32;
    let mut v236: u32 = (v235 as u64
        & 128 as u64 as u64) as u32;
    let mut v237: u64 = v236 as u64;
    let mut v238: u32 = (v202 as u64 >> 20 as u64)
        as u32;
    let mut v239: u32 = (v238 as u64
        & 2048 as u64 as u64) as u32;
    let mut v240: u64 = v239 as u64;
    let mut v241: u64 = v234 | v237;
    let mut v242: u64 = v241 | v240;
    let mut v243: u64 = v242 | v233;
    *v24 = v243;
    *v25 = 2245 as u64 as u64;
    let mut v246: u64 = v197.wrapping_sub(p1);
    return v246;
}
pub(crate) unsafe fn temari_payload_block_3cab25(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v489: u64 = 0;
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
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u32 = v16 as u32;
    let mut v25: u32 = (v24 as u64)
        .wrapping_add(3490105478 as u64 as u64) as u32;
    let mut v26: u32 = (v25 as u64 >> 10 as u64)
        as u32;
    let mut v27: u32 = (v26 as u64
        ^ 3674209271 as u64 as u64) as u32;
    let mut v28: u32 = (v27 as u64).wrapping_add(v24 as u64) as u32;
    let mut v29: u32 = (v25 as u64 >> 9 as u64)
        as u32;
    let mut v30: u32 = (v29 as u64
        & 8386542 as u64 as u64) as u32;
    let mut v31: u32 = (v28 as u64).wrapping_add(v30 as u64) as u32;
    let mut v32: u32 = (v31 as u64)
        .wrapping_add(4110863503 as u64 as u64) as u32;
    let mut v33: u32 = (v32 as u64 >> 7 as u64)
        as u32;
    let mut v34: u32 = (v33 as u64
        ^ 2918699007 as u64 as u64) as u32;
    let mut v35: u32 = (v34 as u64).wrapping_add(v31 as u64) as u32;
    let mut v36: u32 = (v32 as u64 >> 6 as u64)
        as u32;
    let mut v37: u32 = (v36 as u64
        & 66035710 as u64 as u64) as u32;
    let mut v38: u32 = (v35 as u64).wrapping_add(v37 as u64) as u32;
    let mut v39: u32 = ((v38 as u64) << 1 as u64)
        as u32;
    let mut v40: u32 = (v39 as u64)
        .wrapping_add(2384328992 as u64 as u64) as u32;
    let mut v41: u32 = (v40 as u64
        & 3876430598 as u64 as u64) as u32;
    let mut v42: u32 = (v38 as u64).wrapping_sub(v41 as u64) as u32;
    let mut v43: u32 = (v42 as u64)
        .wrapping_add(3130379795 as u64 as u64) as u32;
    let mut v44: u32 = (v43 as u64
        ^ 1938215299 as u64 as u64) as u32;
    let mut v45: u32 = (v44 as u64)
        .wrapping_add(1012878727 as u64 as u64) as u32;
    let mut v46: u32 = (v45 as u64
        ^ 2143252389 as u64 as u64) as u32;
    let mut v47: u32 = ((v45 as u64) << 1 as u64)
        as u32;
    let mut v48: u32 = (v47 as u64
        & 4286504778 as u64 as u64) as u32;
    let mut v49: u32 = (v48 as u64).wrapping_add(v46 as u64) as u32;
    let mut v50: u32 = (v49 as u64)
        .wrapping_add(2151714907 as u64 as u64) as u32;
    let mut v51: u32 = (v50 as u64 >> 12 as u64)
        as u32;
    let mut v52: u32 = (v51 as u64
        ^ 672138242 as u64 as u64) as u32;
    let mut v53: u32 = (v52 as u64).wrapping_add(v49 as u64) as u32;
    let mut v54: u32 = (v50 as u64 >> 11 as u64)
        as u32;
    let mut v55: u32 = (v54 as u64
        & 2095098 as u64 as u64) as u32;
    let mut v56: u32 = (v53 as u64).wrapping_sub(v55 as u64) as u32;
    let mut v57: u32 = (v56 as u64)
        .wrapping_add(1479576665 as u64 as u64) as u32;
    let mut v58: u32 = (v57 as u64 >> 7 as u64)
        as u32;
    let mut v59: u32 = (v58 as u64
        ^ 3825270843 as u64 as u64) as u32;
    let mut v60: u32 = (v57 as u64 >> 6 as u64)
        as u32;
    let mut v61: u32 = (v60 as u64
        & 66977672 as u64 as u64) as u32;
    let mut v62: u32 = (v56 as u64)
        .wrapping_add(1949273118 as u64 as u64) as u32;
    let mut v63: u32 = (v62 as u64).wrapping_add(v59 as u64) as u32;
    let mut v64: u32 = (v63 as u64).wrapping_sub(v61 as u64) as u32;
    let mut v65: u32 = ((v64 as u64) << 1 as u64)
        as u32;
    let mut v66: u32 = (v65 as u64
        & 3269271890 as u64 as u64) as u32;
    let mut v67: u32 = (v64 as u64).wrapping_sub(v66 as u64) as u32;
    let mut v68: u32 = (v67 as u64)
        .wrapping_add(1634635945 as u64 as u64) as u32;
    let mut v69: u32 = (v68 as u64 >> 15 as u64)
        as u32;
    let mut v70: u32 = (v69 as u64
        ^ 1908549 as u64 as u64) as u32;
    let mut v71: u32 = (v68 as u64 >> 14 as u64)
        as u32;
    let mut v72: u32 = (v71 as u64
        & 261886 as u64 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 4294820213 as u64 as u64) as u32;
    let mut v74: u32 = (v68 as u64
        ^ 2414008640 as u64 as u64) as u32;
    let mut v75: u32 = (v74 as u64)
        .wrapping_add(4293132161 as u64 as u64) as u32;
    let mut v76: u32 = (v75 as u64).wrapping_add(v70 as u64) as u32;
    let mut v77: u32 = (v76 as u64).wrapping_add(v73 as u64) as u32;
    let mut v78: u32 = (v77 as u64
        ^ 3186786301 as u64 as u64) as u32;
    let mut v79: u32 = ((v77 as u64) << 1 as u64)
        as u32;
    let mut v80: u32 = (v79 as u64
        & 2078605306 as u64 as u64) as u32;
    let mut v81: u32 = (v80 as u64).wrapping_add(v78 as u64) as u32;
    let mut v82: u32 = (v81 as u64)
        .wrapping_add(1108180995 as u64 as u64) as u32;
    let mut v83: u32 = (v82 as u64 >> 5 as u64)
        as u32;
    let mut v84: u32 = (v83 as u64
        ^ 2069610175 as u64 as u64) as u32;
    let mut v85: u32 = (v84 as u64).wrapping_add(v81 as u64) as u32;
    let mut v86: u32 = (v82 as u64 >> 4 as u64)
        as u32;
    let mut v87: u32 = (v86 as u64
        & 112688510 as u64 as u64) as u32;
    let mut v88: u32 = (v85 as u64).wrapping_add(v87 as u64) as u32;
    let mut v89: u32 = ((v88 as u64) << 1 as u64)
        as u32;
    let mut v90: u32 = (v89 as u64)
        .wrapping_add(2372108936 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64
        & 4175731266 as u64 as u64) as u32;
    let mut v92: u32 = (v88 as u64).wrapping_sub(v91 as u64) as u32;
    let mut v93: u32 = (v92 as u64)
        .wrapping_add(1126436453 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64 >> 14 as u64)
        as u32;
    let mut v95: u32 = (v94 as u64
        ^ 4273100334 as u64 as u64) as u32;
    let mut v96: u32 = (v93 as u64 >> 13 as u64)
        as u32;
    let mut v97: u32 = (v96 as u64
        & 390852 as u64 as u64) as u32;
    let mut v98: u32 = (v97 as u64
        ^ 86656 as u64 as u64) as u32;
    let mut v99: u32 = (v93 as u64
        ^ 726869714 as u64 as u64) as u32;
    let mut v100: u32 = (v99 as u64)
        .wrapping_add(21824670 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64).wrapping_add(v95 as u64)
        as u32;
    let mut v102: u32 = (v101 as u64).wrapping_add(v98 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64
        ^ 1870659187 as u64 as u64) as u32;
    let mut v104: u32 = ((v102 as u64) << 1 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64
        & 3741318374 as u64 as u64) as u32;
    let mut v106: u32 = (v105 as u64).wrapping_add(v103 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64)
        .wrapping_add(2424308109 as u64 as u64) as u32;
    let mut v108: u32 = (v107 as u64 >> 7 as u64)
        as u32;
    let mut v109: u32 = (v108 as u64
        ^ 3254980865 as u64 as u64) as u32;
    let mut v110: u32 = (v109 as u64).wrapping_add(v106 as u64)
        as u32;
    let mut v111: u32 = (v107 as u64 >> 6 as u64)
        as u32;
    let mut v112: u32 = (v111 as u64
        & 66706940 as u64 as u64) as u32;
    let mut v113: u32 = (v110 as u64).wrapping_sub(v112 as u64)
        as u32;
    let mut v114: u32 = v1 as u32;
    let mut v115: u32 = ((v113 as u64) << 1 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64)
        .wrapping_add(2633621784 as u64 as u64) as u32;
    let mut v117: u32 = (v116 as u64
        & 2333385488 as u64 as u64) as u32;
    let mut v118: u32 = (v113 as u64)
        .wrapping_add(336019988 as u64 as u64) as u32;
    let mut v119: u32 = (v118 as u64).wrapping_sub(v117 as u64)
        as u32;
    let mut v120: u64 = v119 as u64;
    let mut v121: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v121, v120);
    let mut v123: u32 = (v119 as u64
        ^ 1166692744 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64)
        .wrapping_add(1823944505 as u64 as u64) as u32;
    let mut v125: u32 = (v124 as u64
        ^ 297393655 as u64 as u64) as u32;
    let mut v126: u32 = ((v124 as u64) << 1 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64
        & 594787310 as u64 as u64) as u32;
    let mut v128: u32 = (v127 as u64).wrapping_add(v125 as u64)
        as u32;
    let mut v129: u32 = (v128 as u64)
        .wrapping_add(3997573641 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64 >> 8 as u64)
        as u32;
    let mut v131: u32 = (v130 as u64
        ^ 1235756080 as u64 as u64) as u32;
    let mut v132: u32 = (v131 as u64).wrapping_add(v128 as u64)
        as u32;
    let mut v133: u32 = (v129 as u64 >> 7 as u64)
        as u32;
    let mut v134: u32 = (v133 as u64
        & 11515806 as u64 as u64) as u32;
    let mut v135: u32 = (v132 as u64).wrapping_sub(v134 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64)
        .wrapping_add(2761817561 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64 >> 4 as u64)
        as u32;
    let mut v138: u32 = (v137 as u64
        ^ 3483762685 as u64 as u64) as u32;
    let mut v139: u32 = (v138 as u64).wrapping_add(v135 as u64)
        as u32;
    let mut v140: u32 = (v136 as u64 >> 3 as u64)
        as u32;
    let mut v141: u32 = (v140 as u64
        & 525074426 as u64 as u64) as u32;
    let mut v142: u32 = (v139 as u64).wrapping_add(v141 as u64)
        as u32;
    let mut v143: u32 = ((v142 as u64) << 1 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64)
        .wrapping_add(2851077048 as u64 as u64) as u32;
    let mut v145: u32 = (v144 as u64
        & 3978555566 as u64 as u64) as u32;
    let mut v146: u32 = (v142 as u64)
        .wrapping_add(1267332659 as u64 as u64) as u32;
    let mut v147: u32 = (v146 as u64).wrapping_sub(v145 as u64)
        as u32;
    let mut v148: u64 = v147 as u64;
    let mut v149: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v149, v148);
    let mut v151: u32 = (v147 as u64
        ^ 1989277783 as u64 as u64) as u32;
    let mut v152: u32 = (v151 as u64)
        .wrapping_add(2365516487 as u64 as u64) as u32;
    let mut v153: u32 = (v152 as u64
        ^ 4152164347 as u64 as u64) as u32;
    let mut v154: u32 = ((v152 as u64) << 1 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        & 4009361398 as u64 as u64) as u32;
    let mut v156: u32 = (v155 as u64).wrapping_add(v153 as u64)
        as u32;
    let mut v157: u32 = (v156 as u64)
        .wrapping_add(142802949 as u64 as u64) as u32;
    let mut v158: u32 = (v157 as u64 >> 10 as u64)
        as u32;
    let mut v159: u32 = (v158 as u64
        ^ 242204476 as u64 as u64) as u32;
    let mut v160: u32 = (v159 as u64).wrapping_add(v156 as u64)
        as u32;
    let mut v161: u32 = (v157 as u64 >> 9 as u64)
        as u32;
    let mut v162: u32 = (v161 as u64
        & 6258296 as u64 as u64) as u32;
    let mut v163: u32 = (v160 as u64).wrapping_add(v162 as u64)
        as u32;
    let mut v164: u32 = (v163 as u64)
        .wrapping_add(4195565769 as u64 as u64) as u32;
    let mut v165: u32 = (v164 as u64 >> 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        ^ 4248305655 as u64 as u64) as u32;
    let mut v167: u32 = (v164 as u64
        & 4201644014 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64).wrapping_add(v163 as u64)
        as u32;
    let mut v169: u32 = (v168 as u64).wrapping_add(v166 as u64)
        as u32;
    let mut v170: u32 = ((v169 as u64) << 1 as u64)
        as u32;
    let mut v171: u32 = (v170 as u64)
        .wrapping_add(2042003876 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64
        & 1106708256 as u64 as u64) as u32;
    let mut v173: u32 = (v169 as u64).wrapping_sub(v172 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64)
        .wrapping_add(500614242 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 553354128 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64)
        .wrapping_add(3194235058 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        ^ 4009717479 as u64 as u64) as u32;
    let mut v178: u32 = ((v176 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 3724467662 as u64 as u64) as u32;
    let mut v180: u32 = (v179 as u64).wrapping_add(v177 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64)
        .wrapping_add(285249817 as u64 as u64) as u32;
    let mut v182: u32 = (v181 as u64 >> 10 as u64)
        as u32;
    let mut v183: u32 = (v182 as u64
        ^ 2069887922 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64).wrapping_add(v180 as u64)
        as u32;
    let mut v185: u32 = (v181 as u64 >> 9 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64
        & 4192100 as u64 as u64) as u32;
    let mut v187: u32 = (v184 as u64).wrapping_add(v186 as u64)
        as u32;
    let mut v188: u32 = (v187 as u64)
        .wrapping_add(2510329191 as u64 as u64) as u32;
    let mut v189: u32 = (v188 as u64 >> 8 as u64)
        as u32;
    let mut v190: u32 = (v189 as u64
        ^ 2138733311 as u64 as u64) as u32;
    let mut v191: u32 = (v190 as u64).wrapping_add(v187 as u64)
        as u32;
    let mut v192: u32 = (v188 as u64 >> 7 as u64)
        as u32;
    let mut v193: u32 = (v192 as u64
        & 16053758 as u64 as u64) as u32;
    let mut v194: u32 = (v191 as u64).wrapping_add(v193 as u64)
        as u32;
    let mut v195: u32 = ((v194 as u64) << 1 as u64)
        as u32;
    let mut v196: u32 = (v195 as u64)
        .wrapping_add(743191760 as u64 as u64) as u32;
    let mut v197: u32 = (v196 as u64
        & 3985578380 as u64 as u64) as u32;
    let mut v198: u32 = (v194 as u64).wrapping_sub(v197 as u64)
        as u32;
    let mut v199: u32 = (v198 as u64)
        .wrapping_add(2364385070 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64
        ^ 1992789190 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64)
        .wrapping_add(2389116918 as u64 as u64) as u32;
    let mut v202: u32 = (v201 as u64
        ^ 1871101427 as u64 as u64) as u32;
    let mut v203: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v204: u32 = (v203 as u64
        & 3742202854 as u64 as u64) as u32;
    let mut v205: u32 = (v204 as u64).wrapping_add(v202 as u64)
        as u32;
    let mut v206: u32 = (v205 as u64)
        .wrapping_add(2423865869 as u64 as u64) as u32;
    let mut v207: u32 = (v206 as u64 >> 10 as u64)
        as u32;
    let mut v208: u32 = (v207 as u64
        ^ 3883925068 as u64 as u64) as u32;
    let mut v209: u32 = (v208 as u64).wrapping_add(v205 as u64)
        as u32;
    let mut v210: u32 = (v206 as u64 >> 9 as u64)
        as u32;
    let mut v211: u32 = (v210 as u64
        & 8387736 as u64 as u64) as u32;
    let mut v212: u32 = (v209 as u64).wrapping_add(v211 as u64)
        as u32;
    let mut v213: u32 = (v212 as u64)
        .wrapping_add(2834908097 as u64 as u64) as u32;
    let mut v214: u32 = (v213 as u64 >> 2 as u64)
        as u32;
    let mut v215: u32 = (v214 as u64
        ^ 405866949 as u64 as u64) as u32;
    let mut v216: u32 = (v213 as u64 >> 1 as u64)
        as u32;
    let mut v217: u32 = (v216 as u64
        & 1335749748 as u64 as u64) as u32;
    let mut v218: u32 = (v212 as u64)
        .wrapping_add(2429041148 as u64 as u64) as u32;
    let mut v219: u32 = (v218 as u64).wrapping_add(v215 as u64)
        as u32;
    let mut v220: u32 = (v219 as u64).wrapping_sub(v217 as u64)
        as u32;
    let mut v221: u32 = ((v220 as u64) << 1 as u64)
        as u32;
    let mut v222: u32 = (v221 as u64
        & 4090268490 as u64 as u64) as u32;
    let mut v223: u32 = (v220 as u64).wrapping_sub(v222 as u64)
        as u32;
    let mut v224: u32 = (v223 as u64)
        .wrapping_add(2045134245 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64
        ^ 2045134245 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64)
        .wrapping_add(4004812012 as u64 as u64) as u32;
    let mut v227: u32 = (v226 as u64
        ^ 1048506315 as u64 as u64) as u32;
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v229, v228);
    let mut v231: u32 = (v226 as u64
        & 1048506315 as u64 as u64) as u32;
    let mut v232: u64 = v231 as u64;
    let mut v233: u32 = ((v231 as u64) << 1 as u64)
        as u32;
    let mut v234: u32 = (v233 as u64).wrapping_add(v227 as u64)
        as u32;
    let mut v235: u32 = (v234 as u64)
        .wrapping_add(3246460981 as u64 as u64) as u32;
    let mut v236: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v236, v232);
    let mut v238: u32 = (v235 as u64 >> 8 as u64)
        as u32;
    let mut v239: u32 = (v238 as u64
        ^ 3556772136 as u64 as u64) as u32;
    let mut v240: u32 = (v239 as u64).wrapping_add(v234 as u64)
        as u32;
    let mut v241: u32 = (v235 as u64 >> 7 as u64)
        as u32;
    let mut v242: u32 = (v241 as u64
        & 33549742 as u64 as u64) as u32;
    let mut v243: u32 = (v240 as u64).wrapping_sub(v242 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64)
        .wrapping_add(3984656141 as u64 as u64) as u32;
    let mut v245: u32 = (v244 as u64 >> 4 as u64)
        as u32;
    let mut v246: u32 = (v245 as u64
        ^ 2147551256 as u64 as u64) as u32;
    let mut v247: u32 = (v244 as u64 >> 3 as u64)
        as u32;
    let mut v248: u32 = (v247 as u64
        & 536735694 as u64 as u64) as u32;
    let mut v249: u32 = (v243 as u64)
        .wrapping_add(1837104885 as u64 as u64) as u32;
    let mut v250: u32 = (v249 as u64).wrapping_add(v246 as u64)
        as u32;
    let mut v251: u32 = (v250 as u64).wrapping_sub(v248 as u64)
        as u32;
    let mut v252: u32 = ((v251 as u64) << 1 as u64)
        as u32;
    let mut v253: u32 = (v252 as u64
        & 2848216732 as u64 as u64) as u32;
    let mut v254: u32 = (v251 as u64)
        .wrapping_add(1424108366 as u64 as u64) as u32;
    let mut v255: u32 = (v254 as u64).wrapping_sub(v253 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64 ^ v114 as u64) as u32;
    let mut v257: u32 = (v256 as u64 ^ v93 as u64) as u32;
    let mut v258: u32 = (v257 as u64 ^ v174 as u64) as u32;
    let mut v259: u64 = v258 as u64;
    let mut v260: u32 = (v258 as u64
        & 7 as u64 as u64) as u32;
    let mut v261: u32 = ((v258 as u64) << 1 as u64)
        as u32;
    let mut v262: u32 = (v261 as u64
        & 12 as u64 as u64) as u32;
    let mut v263: u32 = (v260 as u64)
        .wrapping_add(139718 as u64 as u64) as u32;
    let mut v264: u32 = (v263 as u64).wrapping_sub(v262 as u64)
        as u32;
    let mut v265: u32 = (v264 as u64
        ^ 1081798 as u64 as u64) as u32;
    let mut v266: u32 = ((v265 as u64) << 1 as u64)
        as u32;
    let mut v267: u32 = (v266 as u64
        & 2441274 as u64 as u64) as u32;
    let mut v268: u32 = (v265 as u64).wrapping_sub(v267 as u64)
        as u32;
    let mut v269: u32 = (v268 as u64)
        .wrapping_add(467385757 as u64 as u64) as u32;
    let mut v270: u64 = v269 as u64;
    let mut v271: u64 = v7
        .wrapping_add(18446744073709550544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v271, v270);
    let mut v273: u8 = ((v269 == 466165149 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v274: u32 = (v269 as u64
        ^ 1805188816 as u64 as u64) as u32;
    let mut v275: u32 = (v258 as u64
        ^ 160709527 as u64 as u64) as u32;
    let mut v276: u32 = (v275 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v277: u32 = (v276 as u64
        ^ 6 as u64 as u64) as u32;
    let mut v278: u32 = ((v276 as u64) << 1 as u64)
        as u32;
    let mut v279: u32 = (v278 as u64
        & 4 as u64 as u64) as u32;
    let mut v280: u32 = (v277 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v281: u32 = (v280 as u64).wrapping_add(v279 as u64)
        as u32;
    let mut v282: u32 = (v281 as u64
        & 7 as u64 as u64) as u32;
    let mut v283: u32 = (v280 as u64
        & 3 as u64 as u64) as u32;
    let mut v284: u32 = (v276 as u64
        & 1 as u64 as u64) as u32;
    let mut v285: u32 = (v283 as u64 ^ v284 as u64) as u32;
    let mut v286: u32 = ((v285 as u64) << 1 as u64)
        as u32;
    let mut v287: u32 = (v282 as u64).wrapping_sub(v286 as u64)
        as u32;
    let mut v288: u32 = (v287 as u64)
        .wrapping_add(412101186 as u64 as u64) as u32;
    let mut v289: u64 = v288 as u64;
    let mut v290: u64 = v274 as u64;
    let mut v291: u64 = v7
        .wrapping_add(18446744073709551368 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v291, v289);
    let mut v293: u32 = (v288 as u64
        ^ 412101186 as u64 as u64) as u32;
    let mut v294: u64 = v293 as u64;
    let mut v295: u64 = v7
        .wrapping_add(18446744073709550896 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v295, v294);
    let mut v297: u64 = v7
        .wrapping_add(18446744073709549712 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v297, v290);
    let mut v299: u32 = (if v273 as i32 != 0 {
        0 as u64
    } else {
        255 as u64
    }) as u32;
    let mut v300: u32 = (v293 as u64
        & 31 as u64 as u64) as u32;
    let mut v301: u32 = ((v299 as u64) << v300) as u32;
    let mut v302: u32 = ((v301 as u64) << 1 as u64)
        as u32;
    let mut v303: u32 = (v302 as u64
        & 756443324 as u64 as u64) as u32;
    let mut v304: u32 = (v301 as u64).wrapping_sub(v303 as u64)
        as u32;
    let mut v305: u32 = (v304 as u64)
        .wrapping_add(378221662 as u64 as u64) as u32;
    let mut v306: u32 = (v305 as u64
        ^ 3916745633 as u64 as u64) as u32;
    let mut v307: u32 = (if v273 as i32 != 0 {
        0 as u64
    } else {
        v306 as u64
    }) as u32;
    let mut v308: u64 = temari_payload_read_sized::<4>(ctx, v121);
    let mut v309: u64 = v308 ^ v13;
    let mut v310: u32 = v309 as u32;
    let mut v311: u32 = (v43 as u64 ^ v310 as u64) as u32;
    let mut v312: u32 = (v311 as u64 ^ v199 as u64) as u32;
    let mut v313: u64 = v312 as u64;
    let mut v314: u64 = temari_payload_read_sized::<4>(ctx, v149);
    let mut v315: u64 = v314 ^ v18;
    let mut v316: u32 = v315 as u32;
    let mut v317: u32 = (v68 as u64 ^ v316 as u64) as u32;
    let mut v318: u32 = (v317 as u64 ^ v224 as u64) as u32;
    let mut v319: u64 = v318 as u64;
    let mut v320: u32 = (v312 as u64
        & 127 as u64 as u64) as u32;
    let mut v321: u32 = (v320 as u64
        ^ 62 as u64 as u64) as u32;
    let mut v322: u32 = ((v321 as u64) << 1 as u64)
        as u32;
    let mut v323: u32 = (v322 as u64
        & 10 as u64 as u64) as u32;
    let mut v324: u32 = (v321 as u64)
        .wrapping_add(115106821 as u64 as u64) as u32;
    let mut v325: u32 = (v324 as u64).wrapping_sub(v323 as u64)
        as u32;
    let mut v326: u32 = (v325 as u64
        ^ 51341191 as u64 as u64) as u32;
    let mut v327: u32 = ((v326 as u64) << 1 as u64)
        as u32;
    let mut v328: u32 = (v327 as u64
        & 145098958 as u64 as u64) as u32;
    let mut v329: u32 = (v326 as u64)
        .wrapping_add(878675047 as u64 as u64) as u32;
    let mut v330: u32 = (v329 as u64).wrapping_sub(v328 as u64)
        as u32;
    let mut v331: u64 = v330 as u64;
    let mut v332: u64 = v7
        .wrapping_add(18446744073709550760 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v332, v331);
    let mut v334: u32 = (v312 as u64
        & 4294967168 as u64 as u64) as u32;
    let mut v335: u32 = (v334 as u64
        ^ 2971647360 as u64 as u64) as u32;
    let mut v336: u32 = ((v335 as u64) << 1 as u64)
        as u32;
    let mut v337: u32 = (v336 as u64
        & 1599389952 as u64 as u64) as u32;
    let mut v338: u32 = (v335 as u64)
        .wrapping_add(799695097 as u64 as u64) as u32;
    let mut v339: u32 = (v338 as u64).wrapping_sub(v337 as u64)
        as u32;
    let mut v340: u64 = v339 as u64;
    let mut v341: u64 = v7
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v341, v340);
    let mut v343: u64 = v7
        .wrapping_add(18446744073709551048 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v343, v259);
    let mut v345: u32 = (v258 as u64
        & 4294967288 as u64 as u64) as u32;
    let mut v346: u32 = (v345 as u64
        ^ 1813842952 as u64 as u64) as u32;
    let mut v347: u32 = ((v346 as u64) << 1 as u64)
        as u32;
    let mut v348: u32 = (v347 as u64
        & 3408710224 as u64 as u64) as u32;
    let mut v349: u32 = (v346 as u64)
        .wrapping_add(1704355119 as u64 as u64) as u32;
    let mut v350: u32 = (v349 as u64).wrapping_sub(v348 as u64)
        as u32;
    let mut v351: u64 = v350 as u64;
    let mut v352: u64 = v7
        .wrapping_add(18446744073709551400 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v352, v351);
    let mut v354: u32 = (v305 as u64
        & 255 as u64 as u64) as u32;
    let mut v355: u32 = ((v304 as u64) << 1 as u64)
        as u32;
    let mut v356: u32 = (v355 as u64)
        .wrapping_add(60 as u64 as u64) as u32;
    let mut v357: u32 = (v354 as u64
        ^ 137 as u64 as u64) as u32;
    let mut v358: u32 = (v356 as u64
        & 104 as u64 as u64) as u32;
    let mut v359: u32 = (v357 as u64).wrapping_sub(v358 as u64)
        as u32;
    let mut v360: u32 = (v359 as u64)
        .wrapping_add(1118165812 as u64 as u64) as u32;
    let mut v361: u32 = (v360 as u64
        ^ 177198628 as u64 as u64) as u32;
    let mut v362: u32 = ((v361 as u64) << 1 as u64)
        as u32;
    let mut v363: u32 = (v362 as u64
        & 2416184928 as u64 as u64) as u32;
    let mut v364: u32 = (v361 as u64).wrapping_sub(v363 as u64)
        as u32;
    let mut v365: u32 = (v364 as u64)
        .wrapping_add(2042857264 as u64 as u64) as u32;
    let mut v366: u32 = (v365 as u64
        ^ 837389047 as u64 as u64) as u32;
    let mut v367: u32 = (v366 as u64)
        .wrapping_mul(3590324224 as u64 as u64) as u32;
    let mut v368: u32 = (v367 as u64
        & 3690987520 as u64 as u64) as u32;
    let mut v369: u32 = (v366 as u64)
        .wrapping_mul(3942645760 as u64 as u64) as u32;
    let mut v370: u32 = (v369 as u64)
        .wrapping_add(1850170854 as u64 as u64) as u32;
    let mut v371: u32 = (v370 as u64).wrapping_sub(v368 as u64)
        as u32;
    let mut v372: u32 = (v371 as u64
        ^ 1850170854 as u64 as u64) as u32;
    let mut v373: u32 = (v318 as u64
        ^ 1275068416 as u64 as u64) as u32;
    let mut v374: u32 = (v372 as u64 & v373 as u64) as u32;
    let mut v375: u64 = v374 as u64;
    let mut v376: u32 = ((v365 as u64) << 1 as u64)
        as u32;
    let mut v377: u32 = (v376 as u64
        ^ 219965969 as u64 as u64) as u32;
    let mut v378: u64 = v7
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v379: u64 = temari_payload_read_sized::<8>(ctx, v378);
    let mut v380: u32 = v379 as u32;
    let mut v381: u32 = ((v365 as u64) << 2 as u64)
        as u32;
    let mut v382: u32 = (v381 as u64
        & 3718184956 as u64 as u64) as u32;
    let mut v383: u32 = (v382 as u64
        ^ 3313904604 as u64 as u64) as u32;
    let mut v384: u32 = (v380 as u64)
        .wrapping_add(2435874817 as u64 as u64) as u32;
    let mut v385: u32 = (v384 as u64).wrapping_add(v377 as u64)
        as u32;
    let mut v386: u32 = (v385 as u64).wrapping_add(v383 as u64)
        as u32;
    let mut v387: u32 = (v376 as u64
        ^ 2620189200 as u64 as u64) as u32;
    let mut v388: u32 = (v387 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v389: u32 = (v388 as u64
        ^ 4250848831 as u64 as u64) as u32;
    let mut v390: u32 = ((v388 as u64) << 1 as u64)
        as u32;
    let mut v391: u32 = (v390 as u64
        & 4206730364 as u64 as u64) as u32;
    let mut v392: u32 = (v391 as u64).wrapping_add(v389 as u64)
        as u32;
    let mut v393: u32 = (v386 as u64
        ^ 4294279150 as u64 as u64) as u32;
    let mut v394: u32 = (v392 as u64).wrapping_add(v393 as u64)
        as u32;
    let mut v395: u32 = ((v386 as u64) << 1 as u64)
        as u32;
    let mut v396: u32 = (v395 as u64
        & 4293591004 as u64 as u64) as u32;
    let mut v397: u32 = (v394 as u64).wrapping_add(v396 as u64)
        as u32;
    let mut v398: u64 = v397 as u64;
    let mut v399: u64 = v7
        .wrapping_add(18446744073709550576 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v399, v398);
    let mut v401: u32 = (v312 as u64
        ^ 150004568 as u64 as u64) as u32;
    let mut v402: u32 = (v307 as u64 & v401 as u64) as u32;
    let mut v403: u32 = ((v402 as u64) << 1 as u64)
        as u32;
    let mut v404: u32 = (v403 as u64
        & 204 as u64 as u64) as u32;
    let mut v405: u32 = (v402 as u64).wrapping_sub(v404 as u64)
        as u32;
    let mut v406: u32 = (v405 as u64)
        .wrapping_add(102 as u64 as u64) as u32;
    let mut v407: u32 = (v406 as u64
        & 255 as u64 as u64) as u32;
    let mut v408: u32 = (v407 as u64
        ^ 34 as u64 as u64) as u32;
    let mut v409: u32 = ((v405 as u64) << 1 as u64)
        as u32;
    let mut v410: u32 = (v409 as u64)
        .wrapping_add(204 as u64 as u64) as u32;
    let mut v411: u32 = (v410 as u64
        & 432 as u64 as u64) as u32;
    let mut v412: u32 = (v408 as u64).wrapping_sub(v411 as u64)
        as u32;
    let mut v413: u32 = (v412 as u64)
        .wrapping_add(3499376088 as u64 as u64) as u32;
    let mut v414: u32 = (v413 as u64
        ^ 1943280796 as u64 as u64) as u32;
    let mut v415: u32 = ((v414 as u64) << 1 as u64)
        as u32;
    let mut v416: u32 = (v415 as u64
        & 8389650 as u64 as u64) as u32;
    let mut v417: u32 = (v414 as u64)
        .wrapping_add(1078888969 as u64 as u64) as u32;
    let mut v418: u32 = (v417 as u64).wrapping_sub(v416 as u64)
        as u32;
    let mut v419: u64 = v418 as u64;
    let mut v420: u64 = v7
        .wrapping_add(18446744073709550224 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v420, v419);
    let mut v422: u32 = (v312 as u64 >> 8 as u64)
        as u32;
    let mut v423: u32 = (v312 as u64 >> 16 as u64)
        as u32;
    let mut v424: u32 = (v423 as u64 ^ v422 as u64) as u32;
    let mut v425: u32 = (v424 as u64 ^ v312 as u64) as u32;
    let mut v426: u32 = (v425 as u64
        & 255 as u64 as u64) as u32;
    let mut v427: u32 = (v426 as u64
        ^ 229 as u64 as u64) as u32;
    let mut v428: u32 = ((v427 as u64) << 1 as u64)
        as u32;
    let mut v429: u32 = (v428 as u64
        & 56 as u64 as u64) as u32;
    let mut v430: u32 = (v427 as u64)
        .wrapping_add(9391388 as u64 as u64) as u32;
    let mut v431: u32 = (v430 as u64).wrapping_sub(v429 as u64)
        as u32;
    let mut v432: u32 = (v431 as u64
        ^ 302996756 as u64 as u64) as u32;
    let mut v433: u32 = ((v432 as u64) << 1 as u64)
        as u32;
    let mut v434: u32 = (v433 as u64
        & 10764 as u64 as u64) as u32;
    let mut v435: u32 = (v432 as u64)
        .wrapping_add(91493638 as u64 as u64) as u32;
    let mut v436: u32 = (v435 as u64).wrapping_sub(v434 as u64)
        as u32;
    let mut v437: u64 = temari_payload_read_sized::<8>(ctx, v229);
    let mut v438: u64 = temari_payload_read_sized::<8>(ctx, v236);
    let mut v439: u64 = v438 << 1 as u64;
    let mut v440: u64 = v437
        .wrapping_add(21 as u64 as u64);
    let mut v441: u64 = v440.wrapping_add(v439);
    let mut v442: u64 = v441 & 24 as u64 as u64;
    let mut v443: u64 = v7
        .wrapping_add(18446744073709551424 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v443, v313);
    let mut v445: u32 = (v312 as u64 >> 24 as u64)
        as u32;
    let mut v446: u32 = (v318 as u64
        ^ 2078099274 as u64 as u64) as u32;
    let mut v447: u64 = v446 as u64;
    let mut v448: u64 = v447 >> v442;
    let mut v449: u64 = v448 << 1 as u64;
    let mut v450: u64 = v449 & 168190708 as u64 as u64;
    let mut v451: u64 = v448
        .wrapping_add(84095354 as u64 as u64);
    let mut v452: u64 = v451.wrapping_sub(v450);
    let mut v453: u32 = (v318 as u64 >> 8 as u64)
        as u32;
    let mut v454: u32 = (v318 as u64 >> 16 as u64)
        as u32;
    let mut v455: u64 = v452 ^ 84095354 as u64 as u64;
    let mut v456: u64 = v442 ^ 24 as u64 as u64;
    let mut v457: u64 = v455 >> v456;
    let mut v458: u32 = v457 as u32;
    let mut v459: u64 = v7
        .wrapping_add(18446744073709551376 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v459, v319);
    let mut v461: u32 = ((v458 as u64) << 1 as u64)
        as u32;
    let mut v462: u32 = (v461 as u64
        & 24 as u64 as u64) as u32;
    let mut v463: u32 = (v458 as u64)
        .wrapping_add(12 as u64 as u64) as u32;
    let mut v464: u32 = (v463 as u64).wrapping_sub(v462 as u64)
        as u32;
    let mut v465: u32 = (v454 as u64 ^ v453 as u64) as u32;
    let mut v466: u32 = (v465 as u64 ^ v464 as u64) as u32;
    let mut v467: u32 = (v466 as u64 ^ v318 as u64) as u32;
    let mut v468: u32 = (v467 as u64
        & 255 as u64 as u64) as u32;
    let mut v469: u32 = (v468 as u64
        ^ 165 as u64 as u64) as u32;
    let mut v470: u32 = ((v469 as u64) << 1 as u64)
        as u32;
    let mut v471: u32 = (v470 as u64
        & 126 as u64 as u64) as u32;
    let mut v472: u32 = (v469 as u64)
        .wrapping_add(1266257727 as u64 as u64) as u32;
    let mut v473: u32 = (v472 as u64).wrapping_sub(v471 as u64)
        as u32;
    let mut v474: u32 = (v473 as u64
        ^ 201034262 as u64 as u64) as u32;
    let mut v475: u32 = ((v474 as u64) << 1 as u64)
        as u32;
    let mut v476: u32 = (v475 as u64
        & 2147582322 as u64 as u64) as u32;
    let mut v477: u32 = (v474 as u64)
        .wrapping_add(1982382265 as u64 as u64) as u32;
    let mut v478: u32 = (v477 as u64).wrapping_sub(v476 as u64)
        as u32;
    let mut v479: u32 = (v478 as u64
        ^ 917161386 as u64 as u64) as u32;
    let mut v480: u32 = (v479 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v481: u32 = (v479 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v482: u32 = (v481 as u64
        & 551777616 as u64 as u64) as u32;
    let mut v483: u32 = (v480 as u64).wrapping_sub(v482 as u64)
        as u32;
    let mut v484: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v485: u64 = temari_payload_read_sized::<4>(ctx, v484);
    let mut v486: u32 = v485 as u32;
    let mut v487: u8 = ((v486 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    if v487 != 0 {
        v489 = 9223372036858753771 as u64 as u64;
    } else {
        let mut v491: u32 = (3436214342 as u64 as u64)
            .wrapping_rem(v486 as u64) as u32;
        let mut v492: u64 = v491 as u64;
        let mut v493: u64 = v7
            .wrapping_add(18446744073709546456 as u64 as u64);
        let mut v494: u64 = temari_payload_read_sized::<8>(ctx, v493);
        let mut v495: u64 = v492 << 3 as u64;
        let mut v496: u64 = v495.wrapping_add(v494);
        let mut v497: u64 = temari_payload_read_sized::<8>(ctx, v496);
        let mut v498: u64 = v7
            .wrapping_add(18446744073709550792 as u64 as u64);
        let mut v499: u64 = temari_payload_read_sized::<8>(ctx, v498);
        let mut v500: u8 = ((v499 == 0 as u64 as u64)
            as i32 as u8 as u64
            & 1 as u64) as u8;
        if v500 != 0 {
            v489 = 9223372036858753862 as u64 as u64;
        } else {
            let mut v502: u64 = v497
                ^ 289360691352306692 as u64 as u64;
            let mut v503: u64 = v502
                .wrapping_add(3617597150 as u64 as u64);
            let mut v504: u64 = v503
                ^ 17723916329221618303 as u64 as u64;
            let mut v505: u64 = v503 << 1 as u64;
            let mut v506: u64 = v505
                & 17001088584733684990 as u64 as u64;
            let mut v507: u64 = v504
                .wrapping_add(
                    722827744487933313 as u64 as u64,
                );
            let mut v508: u64 = v507.wrapping_add(v506);
            let mut v509: u64 = v508.wrapping_rem(v499);
            let mut v510: u64 = v509 << 3 as u64;
            let mut v511: u64 = v510.wrapping_add(v494);
            let mut v512: u64 = temari_payload_read_sized::<8>(ctx, v511);
            let mut v513: u64 = v512
                ^ 289360691352306692 as u64 as u64;
            let mut v514: u64 = v513
                .wrapping_add(872899949 as u64 as u64);
            let mut v515: u64 = v514
                ^ 17205999506768223733 as u64 as u64;
            let mut v516: u64 = v514 << 1 as u64;
            let mut v517: u64 = v516
                & 15965254939826895850 as u64 as u64;
            let mut v518: u64 = v515
                .wrapping_add(
                    1240744566941327883 as u64 as u64,
                );
            let mut v519: u64 = v518.wrapping_add(v517);
            let mut v520: u64 = v519.wrapping_rem(v499);
            let mut v521: u64 = v520 << 3 as u64;
            let mut v522: u64 = v521.wrapping_add(v494);
            let mut v523: u64 = temari_payload_read_sized::<8>(ctx, v522);
            let mut v524: u32 = (v483 as u64)
                .wrapping_add(1907323525 as u64 as u64)
                as u32;
            let mut v525: u64 = v524 as u64;
            let mut v526: u64 = v7
                .wrapping_add(
                    18446744073709549960 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v526, v525);
            let mut v528: u32 = (v483 as u64)
                .wrapping_add(275888808 as u64 as u64)
                as u32;
            let mut v529: u64 = v528 as u64;
            let mut v530: u32 = (935255 as u64 as u64)
                .wrapping_sub(v483 as u64) as u32;
            let mut v531: u32 = (v530 as u64
                & 4194304 as u64 as u64) as u32;
            let mut v532: u64 = v523
                ^ 289360691352306692 as u64 as u64;
            let mut v533: u64 = v532
                .wrapping_add(688974712 as u64 as u64);
            let mut v534: u64 = v533
                ^ 9214364115630024667 as u64 as u64;
            let mut v535: u64 = v533 << 1 as u64;
            let mut v536: u64 = v535
                & 18428728231260049334 as u64 as u64;
            let mut v537: u64 = v534
                .wrapping_add(
                    9232379958079526949 as u64 as u64,
                );
            let mut v538: u64 = v537.wrapping_add(v536);
            let mut v539: u64 = v538.wrapping_rem(v499);
            let mut v540: u64 = v7
                .wrapping_add(
                    18446744073709551512 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v540, v494);
            let mut v542: u64 = v539 << 3 as u64;
            let mut v543: u64 = v542.wrapping_add(v494);
            let mut v544: u64 = temari_payload_read_sized::<8>(ctx, v543);
            let mut v545: u64 = v544
                ^ 289360691352306692 as u64 as u64;
            let mut v546: u64 = v545
                .wrapping_add(1789004109 as u64 as u64);
            let mut v547: u64 = v546
                ^ 6601272364751510008 as u64 as u64;
            let mut v548: u64 = v546 << 1 as u64;
            let mut v549: u64 = v548
                & 13202544729503020016 as u64 as u64;
            let mut v550: u64 = v547
                .wrapping_add(
                    11845471708958041608 as u64 as u64,
                );
            let mut v551: u64 = v550.wrapping_add(v549);
            let mut v552: u64 = v551.wrapping_rem(v499);
            let mut v553: u32 = v552 as u32;
            let mut v554: u32 = ((v553 as u64)
                << 1 as u64) as u32;
            let mut v555: u32 = (v554 as u64
                & 440468200 as u64 as u64) as u32;
            let mut v556: u32 = (v553 as u64).wrapping_sub(v555 as u64)
                as u32;
            let mut v557: u32 = (v556 as u64)
                .wrapping_add(220234100 as u64 as u64)
                as u32;
            let mut v558: u64 = v7
                .wrapping_add(
                    18446744073709551336 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v558, v529);
            let mut v560: u32 = (v528 as u64
                & 4290772991 as u64 as u64) as u32;
            let mut v561: u32 = (v560 as u64
                ^ 4009920719 as u64 as u64) as u32;
            let mut v562: u32 = ((v561 as u64)
                << 1 as u64) as u32;
            let mut v563: u32 = (v562 as u64
                & 642867780 as u64 as u64) as u32;
            let mut v564: u32 = (v561 as u64)
                .wrapping_add(325628194 as u64 as u64)
                as u32;
            let mut v565: u32 = (v564 as u64).wrapping_sub(v563 as u64)
                as u32;
            let mut v566: u32 = (v557 as u64
                ^ 2588409483 as u64 as u64) as u32;
            let mut v567: u32 = ((v556 as u64)
                << 1 as u64) as u32;
            let mut v568: u32 = (v567 as u64)
                .wrapping_add(440468200 as u64 as u64)
                as u32;
            let mut v569: u32 = (v568 as u64
                & 785317886 as u64 as u64) as u32;
            let mut v570: u32 = (v569 as u64
                ^ 171967208 as u64 as u64) as u32;
            let mut v571: u32 = (v566 as u64)
                .wrapping_add(2268665520 as u64 as u64)
                as u32;
            let mut v572: u32 = (v571 as u64).wrapping_add(v570 as u64)
                as u32;
            let mut v573: u64 = v572 as u64;
            temari_payload_write_sized::<4>(ctx, v236, v573);
            let mut v575: u64 = v20 << 32 as u64;
            let mut v576: u64 = p1
                .wrapping_add(29520 as u64 as u64);
            let mut v577: u64 = (v575 as i64 >> 30 as u64)
                as u64;
            let mut v578: u64 = v576.wrapping_add(v577);
            let mut v579: u64 = temari_payload_read_sized::<4>(ctx, v578);
            let mut v580: u64 = v579 << 32 as u64;
            let mut v581: u64 = (v580 as i64 >> 32 as u64)
                as u64;
            let mut v582: u64 = p1
                .wrapping_add(3975973 as u64 as u64);
            let mut v583: u64 = v582.wrapping_add(v581);
            let mut v584: u64 = v20
                .wrapping_add(1 as u64 as u64);
            let mut v585: u64 = v584
                & 4294967295 as u64 as u64;
            temari_payload_write_sized::<8>(ctx, v229, v585);
            let mut v587: u64 = temari_payload_read_sized::<4>(ctx, v332);
            let mut v588: u32 = v587 as u32;
            let mut v589: u32 = (v588 as u64
                ^ 831293391 as u64 as u64) as u32;
            let mut v590: u64 = v589 as u64;
            let mut v591: u64 = temari_payload_read_sized::<8>(ctx, v341);
            let mut v592: u64 = v591
                & 4294967295 as u64 as u64;
            let mut v593: u64 = v592
                ^ 2408065114 as u64 as u64;
            let mut v594: u64 = temari_payload_read_sized::<8>(ctx, v352);
            let mut v595: u64 = v594
                & 4294967295 as u64 as u64;
            let mut v596: u64 = v595
                ^ 94262829 as u64 as u64;
            let mut v597: u32 = (v366 as u64)
                .wrapping_mul(16843009 as u64 as u64)
                as u32;
            let mut v598: u32 = (v366 as u64)
                .wrapping_mul(33686018 as u64 as u64)
                as u32;
            let mut v599: u64 = v598 as u64;
            let mut v600: u64 = v7
                .wrapping_add(
                    18446744073709550952 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v600, v599);
            let mut v602: u32 = (v597 as u64)
                .wrapping_add(1418227160 as u64 as u64)
                as u32;
            let mut v603: u64 = v602 as u64;
            let mut v604: u64 = v7
                .wrapping_add(
                    18446744073709550992 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v604, v603);
            let mut v606: u32 = (v445 as u64 ^ v436 as u64) as u32;
            let mut v607: u32 = (v606 as u64
                ^ 401868068 as u64 as u64) as u32;
            let mut v608: u64 = v607 as u64;
            let mut v609: u32 = (v531 as u64
                ^ 711600682 as u64 as u64) as u32;
            let mut v610: u32 = ((v609 as u64)
                << 1 as u64) as u32;
            let mut v611: u32 = (v610 as u64
                & 8388608 as u64 as u64) as u32;
            let mut v612: u64 = v611 as u64;
            let mut v613: u64 = v7
                .wrapping_add(
                    18446744073709550936 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v613, v612);
            let mut v615: u32 = (v609 as u64)
                .wrapping_add(1523383559 as u64 as u64)
                as u32;
            let mut v616: u64 = v615 as u64;
            let mut v617: u64 = v7
                .wrapping_add(
                    18446744073709551192 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v617, v616);
            let mut v619: u32 = (v565 as u64
                ^ 90222892 as u64 as u64) as u32;
            let mut v620: u64 = v619 as u64;
            let mut v621: u64 = v7
                .wrapping_add(
                    18446744073709550512 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v621, v620);
            let mut v623: u32 = ((v619 as u64)
                << 1 as u64) as u32;
            let mut v624: u32 = (v623 as u64
                & 641241862 as u64 as u64) as u32;
            let mut v625: u64 = v624 as u64;
            let mut v626: u64 = v7
                .wrapping_add(
                    18446744073709551000 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v626, v625);
            let mut v628: u64 = v7
                .wrapping_add(
                    18446744073709550824 as u64 as u64,
                );
            let mut v629: u64 = temari_payload_read_sized::<8>(ctx, v628);
            let mut v630: u64 = v629
                & 4294967295 as u64 as u64;
            let mut v631: u64 = v630
                ^ 546470764 as u64 as u64;
            let mut v632: u64 = v7
                .wrapping_add(
                    18446744073709551544 as u64 as u64,
                );
            let mut v633: u64 = temari_payload_read_sized::<4>(ctx, v632);
            let mut v634: u64 = v633
                & 4294967295 as u64 as u64;
            let mut v635: u64 = v634
                ^ 1361581971 as u64 as u64;
            let mut v636: u64 = v7
                .wrapping_add(
                    18446744073709551440 as u64 as u64,
                );
            let mut v637: u64 = temari_payload_read_sized::<4>(ctx, v636);
            let mut v638: u64 = v637
                & 4294967295 as u64 as u64;
            let mut v639: u64 = v638
                ^ 89180110 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v332, v590);
            let mut v641: u32 = (v589 as u64)
                .wrapping_mul(33686018 as u64 as u64)
                as u32;
            let mut v642: u64 = v641 as u64;
            let mut v643: u64 = v7
                .wrapping_add(
                    18446744073709550768 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v643, v642);
            temari_payload_write_sized::<8>(ctx, v341, v593);
            let mut v646: u64 = v593 << 1 as u64;
            let mut v647: u64 = v646
                & 4294967294 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v378, v647);
            temari_payload_write_sized::<8>(ctx, v352, v596);
            let mut v650: u64 = v596 << 1 as u64;
            let mut v651: u64 = v650
                & 4294967294 as u64 as u64;
            let mut v652: u64 = v7
                .wrapping_add(
                    18446744073709551104 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v652, v651);
            let mut v654: u64 = v7
                .wrapping_add(
                    18446744073709550672 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v654, v375);
            let mut v656: u32 = ((v374 as u64)
                << 1 as u64) as u32;
            let mut v657: u64 = v656 as u64;
            let mut v658: u64 = v7
                .wrapping_add(
                    18446744073709551384 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v658, v657);
            let mut v660: u64 = temari_payload_read_sized::<8>(ctx, v399);
            let mut v661: u64 = v660 << 1 as u64;
            let mut v662: u64 = v661
                .wrapping_add(89613222 as u64 as u64);
            let mut v663: u64 = v662
                & 4294967294 as u64 as u64;
            let mut v664: u64 = v7
                .wrapping_add(
                    18446744073709550888 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v664, v663);
            let mut v666: u64 = v7
                .wrapping_add(
                    18446744073709551240 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v666, v608);
            let mut v668: u64 = v608
                .wrapping_mul(33686018 as u64 as u64);
            let mut v669: u64 = v608
                .wrapping_mul(
                    144680345642467328 as u64 as u64,
                );
            let mut v670: u64 = (v669 as i64 >> 32 as u64)
                as u64;
            let mut v671: u8 = ((v668 == v670) as i32 as u8
                as u64 & 1 as u64) as u8;
            let mut v672: u64 = v668
                & 4294967294 as u64 as u64;
            let mut v673: u64 = v7
                .wrapping_add(
                    18446744073709550976 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v673, v672);
            let mut v675: u64 = v583.wrapping_sub(p1);
            *p0 = v672;
            *v0 = v593;
            *v2 = v599;
            *v3 = v596;
            *v4 = v616;
            *v5 = v590;
            *v6 = v7;
            *v8 = v9;
            *v10 = v583;
            *v11 = v635;
            *v12 = v608;
            *v14 = v631;
            *v15 = v639;
            *v17 = 4294967296 as u64 as u64;
            *v19 = 1095876352 as u64 as u64;
            *v21 = 3394571829202863099 as u64 as u64;
            let mut v692: u64 = (if v671 as i32 != 0 {
                0 as u64
            } else {
                2049 as u64
            }) as u64;
            *v22 = v692;
            *v23 = 2049 as u64 as u64;
            v489 = v675;
        }
    }
    return v489;
}
pub(crate) unsafe fn temari_payload_block_3cb600(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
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
    let mut v25: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v27: u32 = v26 as u32;
    let mut v28: u8 = ((v27 < 513840815 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v29: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v30: u64 = v28 as u64;
    temari_payload_write_sized::<4>(ctx, v29, v30);
    let mut v32: u64 = v6
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v32, v20);
    let mut v34: u32 = v20 as u32;
    let mut v35: u8 = ((v34 < 1095876352 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v36: u64 = if v35 as i32 != 0 {
        v18
    } else {
        0 as u64
    };
    let mut v37: u64 = v20 & 4294967295 as u64 as u64;
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v38 << 3 as u64;
    let mut v42: u64 = v41
        .wrapping_add(18446744064942540800 as u64 as u64);
    let mut v43: u64 = v40.wrapping_add(v42);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v44
        ^ 289360691352306692 as u64 as u64;
    let mut v46: u64 = v45
        .wrapping_mul(16707076285520348063 as u64 as u64);
    let mut v47: u64 = v45
        .wrapping_mul(14967408497331144510 as u64 as u64);
    let mut v48: u64 = v47
        & 11761867178780751290 as u64 as u64;
    let mut v49: u64 = v46.wrapping_sub(v48);
    let mut v50: u64 = v49
        .wrapping_add(5880933589390375645 as u64 as u64);
    let mut v51: u64 = v22 ^ v50;
    let mut v52: u64 = v51
        ^ 438511933814015190 as u64 as u64;
    let mut v53: u64 = v38
        .wrapping_add(18446744072613675264 as u64 as u64);
    let mut v54: u64 = v53.wrapping_add(v52);
    let mut v55: u64 = v54
        ^ 18445615832105718687 as u64 as u64;
    let mut v56: u64 = v54 << 1 as u64;
    let mut v57: u64 = v56
        & 18444487590501885758 as u64 as u64;
    let mut v58: u64 = v57.wrapping_add(v55);
    let mut v59: u64 = v58
        .wrapping_add(1128241603832929 as u64 as u64);
    let mut v60: u64 = v59 >> 32 as u64;
    let mut v61: u64 = v60
        ^ 9166986323213339631 as u64 as u64;
    let mut v62: u64 = v60 << 1 as u64;
    let mut v63: u64 = v62 & 8589776862 as u64 as u64;
    let mut v64: u64 = v61.wrapping_add(v58);
    let mut v65: u64 = v64.wrapping_add(v63);
    let mut v66: u64 = v65
        .wrapping_add(9280885992100044914 as u64 as u64);
    let mut v67: u64 = v66 >> 16 as u64;
    let mut v68: u64 = v66 >> 15 as u64;
    let mut v69: u64 = v67
        ^ 4797534434291195924 as u64 as u64;
    let mut v70: u64 = v68
        & 413087483871190 as u64 as u64;
    let mut v71: u64 = v69.wrapping_add(v65);
    let mut v72: u64 = v71.wrapping_sub(v70);
    let mut v73: u64 = v72
        .wrapping_add(4483351557808848990 as u64 as u64);
    let mut v74: u64 = v73 >> 8 as u64;
    let mut v75: u64 = v73 >> 7 as u64;
    let mut v76: u64 = v74
        ^ 18246329354730273227 as u64 as u64;
    let mut v77: u64 = v76.wrapping_add(v72);
    let mut v78: u64 = v75
        & 31516126269010838 as u64 as u64;
    let mut v79: u64 = v77.wrapping_add(v78);
    let mut v80: u64 = v79
        .wrapping_add(13357667526478162341 as u64 as u64);
    let mut v81: u64 = v80 << 1 as u64;
    let mut v82: u64 = v81
        .wrapping_add(382810588 as u64 as u64);
    let mut v83: u64 = v82 & 2192394570 as u64 as u64;
    let mut v84: u32 = v79 as u32;
    let mut v85: u32 = (v84 as u64)
        .wrapping_add(4075357843 as u64 as u64) as u32;
    let mut v86: u32 = (v85 as u64
        ^ 3758051307 as u64 as u64) as u32;
    let mut v87: u64 = v81
        .wrapping_add(3828660348924976396 as u64 as u64);
    let mut v88: u64 = v87
        & 3253227944545647788 as u64 as u64;
    let mut v89: u64 = v79
        .wrapping_add(876587832 as u64 as u64);
    let mut v90: u64 = v89.wrapping_sub(v83);
    let mut v91: u64 = v80.wrapping_sub(v88);
    let mut v92: u64 = v91
        .wrapping_add(8152630165162699996 as u64 as u64);
    let mut v93: u32 = ((v85 as u64) << 1 as u64)
        as u32;
    let mut v94: u32 = (v93 as u64
        & 3221135318 as u64 as u64) as u32;
    let mut v95: u32 = (v94 as u64).wrapping_add(v86 as u64) as u32;
    let mut v96: u64 = v50 ^ v92;
    let mut v97: u64 = v96
        ^ 5120488575099765899 as u64 as u64;
    let mut v98: u64 = v53.wrapping_add(v97);
    let mut v99: u64 = v98
        ^ 6917452059945860351 as u64 as u64;
    let mut v100: u64 = v98 << 1 as u64;
    let mut v101: u64 = v100
        & 13834904119891720702 as u64 as u64;
    let mut v102: u64 = v101.wrapping_add(v99);
    let mut v103: u64 = v102
        .wrapping_add(11529292013763691265 as u64 as u64);
    let mut v104: u64 = v103 >> 32 as u64;
    let mut v105: u64 = v90 ^ v14;
    let mut v106: u64 = v104 << 1 as u64;
    let mut v107: u64 = v106 & 7012714476 as u64 as u64;
    let mut v108: u64 = v104
        ^ 9220970698376135670 as u64 as u64;
    let mut v109: u64 = v108.wrapping_add(v102);
    let mut v110: u32 = ((v95 as u64) << 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64)
        .wrapping_add(3829313986 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64
        & 3670059838 as u64 as u64) as u32;
    let mut v113: u64 = v109.wrapping_add(v107);
    let mut v114: u64 = v113
        .wrapping_add(2308321315387555595 as u64 as u64);
    let mut v115: u64 = v114 >> 16 as u64;
    let mut v116: u64 = v114 >> 15 as u64;
    let mut v117: u64 = v115
        ^ 12952959649862271264 as u64 as u64;
    let mut v118: u64 = v116
        & 474606770814398 as u64 as u64;
    let mut v119: u64 = v117.wrapping_add(v113);
    let mut v120: u32 = (v95 as u64)
        .wrapping_add(1602203264 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64).wrapping_sub(v112 as u64)
        as u32;
    let mut v122: u64 = v119.wrapping_sub(v118);
    let mut v123: u64 = v122
        .wrapping_add(7802105739234835947 as u64 as u64);
    let mut v124: u64 = v123 >> 8 as u64;
    let mut v125: u64 = v123 >> 7 as u64;
    let mut v126: u64 = v124
        ^ 15275034624414037941 as u64 as u64;
    let mut v127: u64 = v126.wrapping_add(v122);
    let mut v128: u64 = v125
        & 141764564822486890 as u64 as u64;
    let mut v129: u32 = v11 as u32;
    let mut v130: u32 = (v121 as u64 ^ v129 as u64) as u32;
    let mut v131: u64 = v130 as u64;
    let mut v132: u64 = v127.wrapping_add(v128);
    let mut v133: u64 = v132
        .wrapping_add(1402127204731835407 as u64 as u64);
    let mut v134: u64 = v132
        .wrapping_add(240302173 as u64 as u64);
    let mut v135: u64 = v134.wrapping_add(v133);
    let mut v136: u64 = v135 & 602818726 as u64 as u64;
    let mut v137: u32 = v132 as u32;
    let mut v138: u32 = (v137 as u64)
        .wrapping_add(2938324534 as u64 as u64) as u32;
    let mut v139: u64 = v133 << 1 as u64;
    let mut v140: u64 = v139
        .wrapping_add(544046906965854078 as u64 as u64);
    let mut v141: u64 = v132
        .wrapping_add(3239733897 as u64 as u64);
    let mut v142: u64 = v141.wrapping_sub(v136);
    let mut v143: u64 = v140
        & 430538980578345670 as u64 as u64;
    let mut v144: u64 = v133.wrapping_sub(v143);
    let mut v145: u32 = (v138 as u64
        ^ 4127194541 as u64 as u64) as u32;
    let mut v146: u64 = v144
        .wrapping_add(6540130842958046498 as u64 as u64);
    let mut v147: u64 = v50 ^ v146;
    let mut v148: u64 = v147
        ^ 6008241179767659454 as u64 as u64;
    let mut v149: u64 = v53.wrapping_add(v148);
    let mut v150: u64 = v149
        ^ 2572398600172535743 as u64 as u64;
    let mut v151: u64 = v149 << 1 as u64;
    let mut v152: u64 = v151
        & 5144797200345071486 as u64 as u64;
    let mut v153: u64 = v152.wrapping_add(v150);
    let mut v154: u32 = ((v138 as u64) << 1 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        & 3959421786 as u64 as u64) as u32;
    let mut v156: u32 = (v155 as u64).wrapping_add(v145 as u64)
        as u32;
    let mut v157: u64 = v153
        .wrapping_add(15874345473537015873 as u64 as u64);
    let mut v158: u64 = v157 >> 32 as u64;
    let mut v159: u64 = v158 << 1 as u64;
    let mut v160: u64 = v159 & 6375332246 as u64 as u64;
    let mut v161: u64 = v158
        ^ 7777716529591741643 as u64 as u64;
    let mut v162: u64 = v161.wrapping_add(v153);
    let mut v163: u64 = v105 ^ v142;
    let mut v164: u64 = v162.wrapping_add(v160);
    let mut v165: u64 = v164
        .wrapping_add(8096628943945274230 as u64 as u64);
    let mut v166: u64 = v165 >> 16 as u64;
    let mut v167: u64 = v165 >> 15 as u64;
    let mut v168: u64 = v166
        ^ 36327900693137536 as u64 as u64;
    let mut v169: u64 = v168.wrapping_add(v164);
    let mut v170: u32 = ((v156 as u64) << 1 as u64)
        as u32;
    let mut v171: u32 = (v170 as u64)
        .wrapping_add(943543870 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64
        & 1132385206 as u64 as u64) as u32;
    let mut v173: u64 = v167
        & 527692558495486 as u64 as u64;
    let mut v174: u64 = v169.wrapping_sub(v173);
    let mut v175: u64 = v174
        .wrapping_add(8060301043252136694 as u64 as u64);
    let mut v176: u64 = v175 >> 8 as u64;
    let mut v177: u64 = v175 >> 7 as u64;
    let mut v178: u64 = v176
        ^ 18392064809093282740 as u64 as u64;
    let mut v179: u64 = v178.wrapping_add(v174);
    let mut v180: u32 = (v156 as u64)
        .wrapping_add(4259190010 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64).wrapping_sub(v172 as u64)
        as u32;
    let mut v182: u64 = v177
        & 34756658843318120 as u64 as u64;
    let mut v183: u64 = v179.wrapping_add(v182);
    let mut v184: u32 = (v181 as u64 ^ v130 as u64) as u32;
    let mut v185: u64 = v184 as u64;
    let mut v186: u64 = v183
        .wrapping_add(7168034293214865736 as u64 as u64);
    let mut v187: u64 = v186 << 1 as u64;
    let mut v188: u64 = v187
        .wrapping_add(835374068 as u64 as u64);
    let mut v189: u64 = v188 & 606607072 as u64 as u64;
    let mut v190: u64 = v183
        .wrapping_add(1675451058 as u64 as u64);
    let mut v191: u64 = v190.wrapping_sub(v189);
    let mut v192: u64 = v163 ^ v191;
    let mut v193: u32 = v183 as u32;
    let mut v194: u32 = (v193 as u64)
        .wrapping_add(1372147522 as u64 as u64) as u32;
    let mut v195: u32 = (v194 as u64
        ^ 60727259 as u64 as u64) as u32;
    let mut v196: u32 = ((v194 as u64) << 1 as u64)
        as u32;
    let mut v197: u32 = (v196 as u64
        & 121454518 as u64 as u64) as u32;
    let mut v198: u32 = (v197 as u64).wrapping_add(v195 as u64)
        as u32;
    let mut v199: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64)
        .wrapping_add(486543842 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        & 1471990770 as u64 as u64) as u32;
    let mut v202: u32 = (v198 as u64)
        .wrapping_add(4200492778 as u64 as u64) as u32;
    let mut v203: u32 = (v202 as u64).wrapping_sub(v201 as u64)
        as u32;
    let mut v204: u64 = v187
        .wrapping_add(13846982840757350180 as u64 as u64);
    let mut v205: u64 = v204
        & 12614964560706632726 as u64 as u64;
    let mut v206: u64 = v186.wrapping_sub(v205);
    let mut v207: u64 = v92 ^ v16;
    let mut v208: u64 = temari_payload_read_sized::<8>(ctx, v32);
    let mut v209: u64 = v208
        .wrapping_add(1 as u64 as u64);
    let mut v210: u64 = v209 & 4294967295 as u64 as u64;
    let mut v211: u64 = v192 & 4294967295 as u64 as u64;
    let mut v212: u64 = v211 ^ 1119193990 as u64 as u64;
    let mut v213: u64 = v206
        .wrapping_add(4007601663877215645 as u64 as u64);
    let mut v214: u64 = v207 ^ v146;
    let mut v215: u32 = (v184 as u64 ^ v203 as u64) as u32;
    let mut v216: u32 = (v215 as u64
        ^ 1728141757 as u64 as u64) as u32;
    let mut v217: u64 = v216 as u64;
    let mut v218: u64 = v214 ^ v213;
    let mut v219: u64 = v218 & 4294967295 as u64 as u64;
    let mut v220: u64 = v219 ^ 4096778558 as u64 as u64;
    let mut v221: u32 = v208 as u32;
    let mut v222: u32 = (v221 as u64)
        .wrapping_add(3712931760 as u64 as u64) as u32;
    let mut v223: u64 = v222 as u64;
    let mut v224: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v225: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v226: u8 = ((v222 < 513840815 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v224 & 255 as u64 as u64;
    let mut v229: u8 = ((v228 == v227) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v230: u32 = v225 as u32;
    let mut v231: u8 = ((v222 < v230) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v232: u64 = v231 as u64;
    let mut v233: u64 = if v229 as i32 != 0 { v232 } else { v224 };
    let mut v234: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v235: u64 = temari_payload_read_sized::<8>(ctx, v234);
    let mut v236: u64 = v233 & 255 as u64 as u64;
    let mut v237: u64 = v236.wrapping_add(v235);
    let mut v238: u64 = v236 ^ 1 as u64 as u64;
    let mut v239: u64 = v238 << 3 as u64;
    let mut v240: u64 = v239.wrapping_add(v235);
    let mut v241: u64 = v240 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v234, v241);
    let mut v243: u64 = v237 << 32 as u64;
    let mut v244: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v245: u64 = (v243 as i64 >> 30 as u64)
        as u64;
    let mut v246: u64 = v244.wrapping_add(v245);
    let mut v247: u64 = temari_payload_read_sized::<4>(ctx, v246);
    let mut v248: u64 = v247 << 32 as u64;
    let mut v249: u64 = (v248 as i64 >> 32 as u64)
        as u64;
    let mut v250: u64 = p1
        .wrapping_add(3978752 as u64 as u64);
    let mut v251: u64 = v249.wrapping_add(v250);
    let mut v252: u8 = ((v251 < v249) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v253: u64 = (18446744073705572863 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v254: u64 = v253 ^ v249;
    let mut v255: u64 = v251 ^ v249;
    let mut v256: u64 = v255 & v254;
    let mut v257: u8 = ((v251 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v258: u8 = v251 as u8;
    let mut v259: u8 = (v258 as u64 >> 4 as u64)
        as u8;
    let mut v260: u8 = (v259 as u64 ^ v258 as u64) as u8;
    let mut v261: u8 = (v260 as u64 >> 2 as u64)
        as u8;
    let mut v262: u8 = (v261 as u64 ^ v260 as u64) as u8;
    let mut v263: u8 = (v262 as u64 >> 1 as u64)
        as u8;
    let mut v264: u8 = (v263 as u64 ^ v262 as u64) as u8;
    *p0 = v251;
    *v0 = v185;
    *v1 = v250;
    *v2 = v238;
    *v3 = v223;
    *v4 = 527692558495486 as u64 as u64;
    *v5 = v6;
    *v7 = v8;
    *v9 = v148;
    *v10 = v217;
    *v12 = v131;
    *v13 = v212;
    *v15 = v220;
    *v17 = 4294967296 as u64 as u64;
    *v19 = v210;
    *v21 = v213;
    let mut v281: u8 = ((v264 as u64) << 2 as u64)
        as u8;
    let mut v282: u8 = (v281 as u64
        & 4 as u64 as u64) as u8;
    let mut v283: u8 = v252;
    let mut v284: u8 = (v282 as u64 | v283 as u64) as u8;
    let mut v285: u8 = (v284 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v286: u64 = v285 as u64;
    let mut v287: u64 = (if v257 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v288: u64 = v251 >> 56 as u64;
    let mut v289: u64 = v288 & 128 as u64 as u64;
    let mut v290: u64 = v256 >> 52 as u64;
    let mut v291: u64 = v290 & 2048 as u64 as u64;
    let mut v292: u64 = v289 | v287;
    let mut v293: u64 = v292 | v291;
    let mut v294: u64 = v293 | v286;
    *v23 = v294;
    *v24 = 2245 as u64 as u64;
    let mut v297: u64 = v251.wrapping_sub(p1);
    return v297;
}
pub(crate) unsafe fn temari_payload_block_3cbb58(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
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
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27
        .wrapping_add(4294967292 as u64 as u64);
    let mut v29: u64 = v28 & 4294967295 as u64 as u64;
    let mut v30: u64 = v6
        .wrapping_add(18446744073709550760 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31
        .wrapping_mul(16843009 as u64 as u64);
    let mut v33: u64 = v32
        .wrapping_add(133748694 as u64 as u64);
    let mut v34: u64 = v33 & 4294967295 as u64 as u64;
    let mut v35: u64 = v6
        .wrapping_add(18446744073709551088 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v35, v34);
    let mut v37: u64 = v6
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 & 4133453638 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v37, v39);
    let mut v41: u64 = v6
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v42: u64 = temari_payload_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 & 221818404 as u64 as u64;
    let mut v44: u64 = v6
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v45: u64 = temari_payload_read_sized::<4>(ctx, v44);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = (v46 as u64
        & 2836454320 as u64 as u64) as u32;
    let mut v48: u64 = v6
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<4>(ctx, v48);
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = (v50 as u64).wrapping_sub(v47 as u64) as u32;
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v6
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v54: u64 = temari_payload_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1940797060 as u64 as u64);
    let mut v56: u64 = v55 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v53, v56);
    let mut v58: u64 = v6
        .wrapping_add(18446744073709550888 as u64 as u64);
    let mut v59: u64 = temari_payload_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v59 & 2460061568 as u64 as u64;
    let mut v61: u64 = v6
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v62: u64 = temari_payload_read_sized::<8>(ctx, v61);
    temari_payload_write_sized::<4>(ctx, v48, v52);
    let mut v64: u64 = v6
        .wrapping_add(18446744073709550224 as u64 as u64);
    let mut v65: u64 = temari_payload_read_sized::<4>(ctx, v64);
    let mut v66: u32 = v65 as u32;
    let mut v67: u32 = (v51 as u64 ^ v66 as u64) as u32;
    let mut v68: u64 = v67 as u64;
    temari_payload_write_sized::<4>(ctx, v64, v68);
    let mut v70: u64 = v6
        .wrapping_add(18446744073709551240 as u64 as u64);
    let mut v71: u64 = temari_payload_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71
        .wrapping_mul(16843009 as u64 as u64);
    let mut v73: u64 = v6
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v74: u64 = temari_payload_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 & 2293240560 as u64 as u64;
    let mut v76: u64 = v6
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v77: u64 = temari_payload_read_sized::<4>(ctx, v76);
    let mut v78: u32 = v77 as u32;
    let mut v79: u32 = (v78 as u64
        ^ 3958353915 as u64 as u64) as u32;
    let mut v80: u64 = v6
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v81: u64 = temari_payload_read_sized::<8>(ctx, v80);
    let mut v82: u32 = v81 as u32;
    let mut v83: u32 = (v79 as u64).wrapping_add(v82 as u64) as u32;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = v6
        .wrapping_add(18446744073709550512 as u64 as u64);
    let mut v86: u64 = temari_payload_read_sized::<8>(ctx, v85);
    let mut v87: u32 = v86 as u32;
    let mut v88: u64 = v6
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v89: u64 = temari_payload_read_sized::<4>(ctx, v88);
    let mut v90: u32 = v89 as u32;
    let mut v91: u32 = (v87 as u64)
        .wrapping_add(320620931 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_sub(v90 as u64) as u32;
    let mut v93: u32 = (v92 as u64 ^ v83 as u64) as u32;
    let mut v94: u64 = v93 as u64;
    temari_payload_write_sized::<8>(ctx, v85, v94);
    let mut v96: u64 = v6
        .wrapping_add(18446744073709550768 as u64 as u64);
    let mut v97: u64 = temari_payload_read_sized::<8>(ctx, v96);
    let mut v98: u64 = v97 & 267497388 as u64 as u64;
    let mut v99: u64 = v6
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v99, v98);
    let mut v101: u64 = v6
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v102: u64 = temari_payload_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v102
        .wrapping_add(2066726823 as u64 as u64);
    let mut v104: u64 = v103 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v101, v104);
    let mut v106: u64 = v6
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v107: u64 = temari_payload_read_sized::<8>(ctx, v106);
    let mut v108: u64 = v107.wrapping_sub(v43);
    let mut v109: u64 = v108
        .wrapping_add(110909206 as u64 as u64);
    let mut v110: u64 = v109 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v106, v110);
    let mut v112: u64 = v6
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v113: u64 = temari_payload_read_sized::<4>(ctx, v112);
    let mut v114: u64 = v113 & 3881594120 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v112, v114);
    let mut v116: u64 = v62.wrapping_sub(v60);
    let mut v117: u64 = v116
        .wrapping_add(1274837395 as u64 as u64);
    let mut v118: u64 = v117 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v61, v118);
    let mut v120: u64 = v72
        .wrapping_add(1146620280 as u64 as u64);
    let mut v121: u64 = v120.wrapping_sub(v75);
    let mut v122: u64 = v121 & 4294967295 as u64 as u64;
    let mut v123: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v123, v122);
    let mut v125: u64 = v6
        .wrapping_add(18446744073709546456 as u64 as u64);
    let mut v126: u64 = temari_payload_read_sized::<8>(ctx, v125);
    let mut v127: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v127, v126);
    let mut v129: u64 = v27 << 32 as u64;
    let mut v130: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v131: u64 = (v129 as i64 >> 30 as u64)
        as u64;
    let mut v132: u64 = v130.wrapping_add(v131);
    let mut v133: u64 = temari_payload_read_sized::<4>(ctx, v132);
    let mut v134: u64 = v133 << 32 as u64;
    let mut v135: u64 = (v134 as i64 >> 32 as u64)
        as u64;
    let mut v136: u64 = p1
        .wrapping_add(3980120 as u64 as u64);
    let mut v137: u64 = v135.wrapping_add(v136);
    let mut v138: u8 = ((v137 < v136) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v139: u64 = (18446744073705571495 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v140: u64 = v139 ^ v135;
    let mut v141: u64 = v137 ^ v136;
    let mut v142: u64 = v141 & v140;
    let mut v143: u8 = ((v137 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v144: u8 = v137 as u8;
    let mut v145: u8 = (v144 as u64 >> 4 as u64)
        as u8;
    let mut v146: u8 = (v145 as u64 ^ v144 as u64) as u8;
    let mut v147: u8 = (v146 as u64 >> 2 as u64)
        as u8;
    let mut v148: u8 = (v147 as u64 ^ v146 as u64) as u8;
    let mut v149: u8 = (v148 as u64 >> 1 as u64)
        as u8;
    let mut v150: u8 = (v149 as u64 ^ v148 as u64) as u8;
    let mut v151: u64 = v137.wrapping_sub(p1);
    *p0 = v135;
    *v0 = v43;
    *v1 = v137;
    *v2 = v29;
    *v3 = v84;
    *v4 = v122;
    *v5 = v6;
    *v7 = v8;
    *v9 = v27;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v168: u8 = ((v150 as u64) << 2 as u64)
        as u8;
    let mut v169: u8 = (v168 as u64
        & 4 as u64 as u64) as u8;
    let mut v170: u8 = v138;
    let mut v171: u8 = (v169 as u64 | v170 as u64) as u8;
    let mut v172: u8 = (v171 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v173: u64 = v172 as u64;
    let mut v174: u64 = (if v143 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v175: u64 = v137 >> 56 as u64;
    let mut v176: u64 = v175 & 128 as u64 as u64;
    let mut v177: u64 = v142 >> 52 as u64;
    let mut v178: u64 = v177 & 2048 as u64 as u64;
    let mut v179: u64 = v176 | v174;
    let mut v180: u64 = v179 | v178;
    let mut v181: u64 = v180 | v173;
    *v24 = v181;
    *v25 = 2245 as u64 as u64;
    return v151;
}
pub(crate) unsafe fn temari_payload_block_3cbca0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v3: u64 = *v2;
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
    let mut v12: u64 = *v11;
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
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v25, v3);
    let mut v27: u32 = v20 as u32;
    let mut v28: u64 = v20 & 4294967295 as u64 as u64;
    let mut v29: u8 = ((v27 < 1095876352 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v30: u64 = (if v29 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v31: u64 = v28
        .wrapping_add(18446744072613675264 as u64 as u64);
    let mut v32: u64 = v31.wrapping_add(v30);
    let mut v33: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v32 << 3 as u64;
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        ^ 289360691352306692 as u64 as u64;
    let mut v39: u64 = v38
        .wrapping_mul(16707076285520348063 as u64 as u64);
    let mut v40: u64 = v38
        .wrapping_mul(14967408497331144510 as u64 as u64);
    let mut v41: u64 = v40
        & 14299141089427556564 as u64 as u64;
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42
        .wrapping_add(7149570544713778282 as u64 as u64);
    let mut v44: u64 = v30 | v28;
    let mut v45: u64 = v22 ^ v43;
    let mut v46: u64 = v45
        ^ 3796760095904594529 as u64 as u64;
    let mut v47: u64 = v44
        .wrapping_add(18446744072613675264 as u64 as u64);
    let mut v48: u64 = v47.wrapping_add(v46);
    let mut v49: u64 = v48
        ^ 14621750103740284413 as u64 as u64;
    let mut v50: u64 = v48 << 1 as u64;
    let mut v51: u64 = v50
        & 10796756133771017210 as u64 as u64;
    let mut v52: u64 = v51.wrapping_add(v49);
    let mut v53: u64 = v52
        .wrapping_add(3824993969969267203 as u64 as u64);
    let mut v54: u64 = v53 >> 32 as u64;
    let mut v55: u64 = v54
        ^ 18428342474636777467 as u64 as u64;
    let mut v56: u64 = v54 << 1 as u64;
    let mut v57: u64 = v56 & 7246688246 as u64 as u64;
    let mut v58: u64 = v55.wrapping_add(v52);
    let mut v59: u64 = v58.wrapping_add(v57);
    let mut v60: u64 = v59
        .wrapping_add(3843395569042041352 as u64 as u64);
    let mut v61: u64 = v60 >> 16 as u64;
    let mut v62: u64 = v60 >> 15 as u64;
    let mut v63: u64 = v61
        ^ 14555713175707738396 as u64 as u64;
    let mut v64: u64 = v62
        & 404589860830662 as u64 as u64;
    let mut v65: u64 = v63.wrapping_add(v59);
    let mut v66: u64 = v65.wrapping_sub(v64);
    let mut v67: u64 = v66
        .wrapping_add(7734426467043854572 as u64 as u64);
    let mut v68: u64 = v67 >> 8 as u64;
    let mut v69: u64 = v67 >> 7 as u64;
    let mut v70: u64 = v68
        ^ 12664047101755948735 as u64 as u64;
    let mut v71: u64 = v70.wrapping_add(v66);
    let mut v72: u64 = v69
        & 107936290237119870 as u64 as u64;
    let mut v73: u64 = v71.wrapping_add(v72);
    let mut v74: u64 = v73
        .wrapping_add(17750152237044390565 as u64 as u64);
    let mut v75: u64 = v74 << 1 as u64;
    let mut v76: u64 = v75
        .wrapping_add(13885200 as u64 as u64);
    let mut v77: u64 = v76 & 260892826 as u64 as u64;
    let mut v78: u32 = v73 as u32;
    let mut v79: u32 = (v78 as u64)
        .wrapping_add(2794244653 as u64 as u64) as u32;
    let mut v80: u32 = (v79 as u64
        ^ 4271797215 as u64 as u64) as u32;
    let mut v81: u32 = ((v79 as u64) << 1 as u64)
        as u32;
    let mut v82: u32 = (v81 as u64
        & 4248627134 as u64 as u64) as u32;
    let mut v83: u32 = (v82 as u64).wrapping_add(v80 as u64) as u32;
    let mut v84: u64 = v73
        .wrapping_add(2924691066 as u64 as u64);
    let mut v85: u64 = v84.wrapping_sub(v77);
    let mut v86: u64 = v75
        .wrapping_add(3487033215356404288 as u64 as u64);
    let mut v87: u64 = v86
        & 14655638032764964398 as u64 as u64;
    let mut v88: u64 = v74.wrapping_sub(v87);
    let mut v89: u64 = v88
        .wrapping_add(18294707660915460151 as u64 as u64);
    let mut v90: u64 = v43 ^ v89;
    let mut v91: u64 = v90
        ^ 471123234529887101 as u64 as u64;
    let mut v92: u64 = v47.wrapping_add(v91);
    let mut v93: u64 = v92
        ^ 18297491966187990767 as u64 as u64;
    let mut v94: u64 = v92 << 1 as u64;
    let mut v95: u64 = v94
        & 18148239858666429918 as u64 as u64;
    let mut v96: u64 = v95.wrapping_add(v93);
    let mut v97: u64 = v96
        .wrapping_add(149252107521560849 as u64 as u64);
    let mut v98: u64 = v85 ^ v15;
    let mut v99: u64 = v98 & 4294967295 as u64 as u64;
    let mut v100: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v100, v99);
    let mut v102: u64 = v97 >> 32 as u64;
    let mut v103: u64 = v102 << 1 as u64;
    let mut v104: u64 = v103 & 7756839934 as u64 as u64;
    let mut v105: u32 = ((v83 as u64) << 1 as u64)
        as u32;
    let mut v106: u32 = (v105 as u64)
        .wrapping_add(654338522 as u64 as u64) as u32;
    let mut v107: u64 = v102
        ^ 9206061187931569663 as u64 as u64;
    let mut v108: u64 = v107.wrapping_add(v96);
    let mut v109: u32 = (v106 as u64
        & 1412452928 as u64 as u64) as u32;
    let mut v110: u64 = v108.wrapping_add(v104);
    let mut v111: u64 = v110
        .wrapping_add(9389934993299542802 as u64 as u64);
    let mut v112: u64 = v111 >> 16 as u64;
    let mut v113: u64 = v111 >> 15 as u64;
    let mut v114: u64 = v112
        ^ 12303842024721760260 as u64 as u64;
    let mut v115: u64 = v113
        & 547264462290934 as u64 as u64;
    let mut v116: u64 = v114.wrapping_add(v110);
    let mut v117: u64 = v116.wrapping_sub(v115);
    let mut v118: u64 = v117
        .wrapping_add(15532837042287334158 as u64 as u64);
    let mut v119: u64 = v118 >> 8 as u64;
    let mut v120: u64 = v118 >> 7 as u64;
    let mut v121: u64 = v119
        ^ 18149005112155012079 as u64 as u64;
    let mut v122: u64 = v121.wrapping_add(v117);
    let mut v123: u64 = v120
        & 125098017270200286 as u64 as u64;
    let mut v124: u32 = (v83 as u64)
        .wrapping_add(4254621197 as u64 as u64) as u32;
    let mut v125: u32 = (v124 as u64).wrapping_sub(v109 as u64)
        as u32;
    let mut v126: u64 = v122.wrapping_add(v123);
    let mut v127: u64 = v126
        .wrapping_add(8698325014840095713 as u64 as u64);
    let mut v128: u64 = v127 << 1 as u64;
    let mut v129: u64 = v128
        .wrapping_add(818038396 as u64 as u64);
    let mut v130: u32 = v12 as u32;
    let mut v131: u32 = (v125 as u64 ^ v130 as u64) as u32;
    let mut v132: u64 = v129 & 549750380 as u64 as u64;
    let mut v133: u32 = v126 as u32;
    let mut v134: u32 = (v133 as u64)
        .wrapping_add(1657886495 as u64 as u64) as u32;
    let mut v135: u64 = v127.wrapping_sub(v132);
    let mut v136: u32 = v135 as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_add(2294507124 as u64 as u64) as u32;
    let mut v138: u32 = (v134 as u64
        ^ 4227278719 as u64 as u64) as u32;
    let mut v139: u32 = ((v134 as u64) << 1 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64
        & 4159590142 as u64 as u64) as u32;
    let mut v141: u32 = (v140 as u64).wrapping_add(v138 as u64)
        as u32;
    let mut v142: u32 = ((v141 as u64) << 1 as u64)
        as u32;
    let mut v143: u32 = (v142 as u64)
        .wrapping_add(743375514 as u64 as u64) as u32;
    let mut v144: u64 = v128
        .wrapping_add(7770848715744274860 as u64 as u64);
    let mut v145: u64 = v144
        & 16020690091759761020 as u64 as u64;
    let mut v146: u64 = v127.wrapping_sub(v145);
    let mut v147: u64 = v146
        .wrapping_add(11895769403752017940 as u64 as u64);
    let mut v148: u64 = v43 ^ v147;
    let mut v149: u64 = v148
        ^ 869782860196233044 as u64 as u64;
    let mut v150: u64 = v47.wrapping_add(v149);
    let mut v151: u64 = v150
        ^ 5739555146428006391 as u64 as u64;
    let mut v152: u64 = v150 << 1 as u64;
    let mut v153: u64 = v152
        & 11479110292856012782 as u64 as u64;
    let mut v154: u64 = v153.wrapping_add(v151);
    let mut v155: u64 = v154
        .wrapping_add(12707188927281545225 as u64 as u64);
    let mut v156: u64 = temari_payload_read_sized::<4>(ctx, v100);
    let mut v157: u32 = v156 as u32;
    let mut v158: u32 = (v137 as u64 ^ v157 as u64) as u32;
    let mut v159: u64 = v155 >> 32 as u64;
    let mut v160: u64 = v155 >> 31 as u64;
    let mut v161: u64 = v159
        ^ 6737384730351529663 as u64 as u64;
    let mut v162: u64 = v160 & 2675760510 as u64 as u64;
    let mut v163: u64 = v161.wrapping_add(v154);
    let mut v164: u64 = v163.wrapping_add(v162);
    let mut v165: u64 = v164
        .wrapping_add(5969804196930015562 as u64 as u64);
    let mut v166: u32 = (v143 as u64
        & 1938088550 as u64 as u64) as u32;
    let mut v167: u64 = v165 >> 16 as u64;
    let mut v168: u64 = v165 >> 15 as u64;
    let mut v169: u64 = v167
        ^ 11642158054075746931 as u64 as u64;
    let mut v170: u64 = v168
        & 419865260813080 as u64 as u64;
    let mut v171: u64 = v169.wrapping_add(v164);
    let mut v172: u64 = v171.wrapping_sub(v170);
    let mut v173: u32 = (v141 as u64)
        .wrapping_add(266990208 as u64 as u64) as u32;
    let mut v174: u32 = (v173 as u64).wrapping_sub(v166 as u64)
        as u32;
    let mut v175: u64 = v172
        .wrapping_add(12774390216563820247 as u64 as u64);
    let mut v176: u64 = v175 >> 8 as u64;
    let mut v177: u64 = v175 >> 7 as u64;
    let mut v178: u64 = v176
        ^ 8646477381147270387 as u64 as u64;
    let mut v179: u64 = v178.wrapping_add(v172);
    let mut v180: u64 = v177
        & 143247381267692006 as u64 as u64;
    let mut v181: u64 = v179.wrapping_add(v180);
    let mut v182: u32 = (v131 as u64 ^ v174 as u64) as u32;
    let mut v183: u64 = v182 as u64;
    let mut v184: u64 = v181
        .wrapping_add(10988042932315742840 as u64 as u64);
    let mut v185: u64 = v184 << 1 as u64;
    let mut v186: u64 = v185
        .wrapping_add(4206300888 as u64 as u64);
    let mut v187: u64 = v186 & 2707842052 as u64 as u64;
    let mut v188: u64 = v184.wrapping_sub(v187);
    let mut v189: u32 = v188 as u32;
    let mut v190: u32 = (v189 as u64)
        .wrapping_add(1309587822 as u64 as u64) as u32;
    let mut v191: u32 = v181 as u32;
    let mut v192: u32 = (v191 as u64)
        .wrapping_add(1791453668 as u64 as u64) as u32;
    let mut v193: u32 = (v192 as u64
        ^ 3481236474 as u64 as u64) as u32;
    let mut v194: u32 = (v158 as u64 ^ v190 as u64) as u32;
    let mut v195: u64 = v194 as u64;
    let mut v196: u32 = ((v192 as u64) << 1 as u64)
        as u32;
    let mut v197: u32 = (v196 as u64
        & 2667505652 as u64 as u64) as u32;
    let mut v198: u32 = (v197 as u64).wrapping_add(v193 as u64)
        as u32;
    let mut v199: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64)
        .wrapping_add(87976356 as u64 as u64) as u32;
    let mut v201: u32 = (v194 as u64
        ^ 1192691065 as u64 as u64) as u32;
    let mut v202: u64 = v201 as u64;
    let mut v203: u32 = (v200 as u64
        & 4111451158 as u64 as u64) as u32;
    let mut v204: u64 = v20.wrapping_add(1 as u64 as u64);
    let mut v205: u64 = v204 & 4294967295 as u64 as u64;
    let mut v206: u64 = v185
        .wrapping_add(16679574691361436168 as u64 as u64);
    let mut v207: u64 = v206
        & 12614964560706632726 as u64 as u64;
    let mut v208: u64 = v184.wrapping_sub(v207);
    let mut v209: u64 = v208
        .wrapping_add(14647269626034034447 as u64 as u64);
    let mut v210: u32 = (v198 as u64)
        .wrapping_add(2099713757 as u64 as u64) as u32;
    let mut v211: u32 = (v210 as u64).wrapping_sub(v203 as u64)
        as u32;
    let mut v212: u64 = v89 ^ v17;
    let mut v213: u64 = v212 ^ v147;
    let mut v214: u64 = v213 ^ v209;
    let mut v215: u64 = v214 & 4294967295 as u64 as u64;
    let mut v216: u32 = (v211 as u64 ^ v182 as u64) as u32;
    let mut v217: u64 = v216 as u64;
    let mut v218: u64 = v215 ^ 3920216610 as u64 as u64;
    let mut v219: u32 = (v216 as u64
        ^ 1767750168 as u64 as u64) as u32;
    let mut v220: u64 = v219 as u64;
    let mut v221: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v222: u64 = temari_payload_read_sized::<4>(ctx, v221);
    let mut v223: u64 = temari_payload_read_sized::<8>(ctx, v25);
    let mut v224: u32 = (v27 as u64)
        .wrapping_add(3199090945 as u64 as u64) as u32;
    let mut v225: u32 = v222 as u32;
    let mut v226: u8 = ((v224 < v225) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v223.wrapping_add(v227);
    let mut v229: u64 = (if v226 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v230: u64 = v229.wrapping_add(v223);
    let mut v231: u64 = v230 & 4294967295 as u64 as u64;
    let mut v232: u64 = v228 << 32 as u64;
    let mut v233: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v234: u64 = (v232 as i64 >> 30 as u64)
        as u64;
    let mut v235: u64 = v233.wrapping_add(v234);
    let mut v236: u64 = temari_payload_read_sized::<4>(ctx, v235);
    let mut v237: u64 = v236 << 32 as u64;
    let mut v238: u64 = (v237 as i64 >> 32 as u64)
        as u64;
    let mut v239: u64 = p1
        .wrapping_add(3980448 as u64 as u64);
    let mut v240: u64 = v238.wrapping_add(v239);
    let mut v241: u8 = ((v240 < v238) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v242: u64 = (18446744073705571167 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v243: u64 = v242 ^ v238;
    let mut v244: u64 = v240 ^ v238;
    let mut v245: u64 = v244 & v243;
    let mut v246: u8 = ((v240 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v247: u8 = v240 as u8;
    let mut v248: u8 = (v247 as u64 >> 4 as u64)
        as u8;
    let mut v249: u8 = (v248 as u64 ^ v247 as u64) as u8;
    let mut v250: u8 = (v249 as u64 >> 2 as u64)
        as u8;
    let mut v251: u8 = (v250 as u64 ^ v249 as u64) as u8;
    let mut v252: u8 = (v251 as u64 >> 1 as u64)
        as u8;
    let mut v253: u8 = (v252 as u64 ^ v251 as u64) as u8;
    *p0 = v240;
    *v0 = v184;
    *v1 = v239;
    *v2 = v231;
    *v4 = v217;
    *v5 = v215;
    *v6 = v7;
    *v8 = v9;
    *v10 = v183;
    *v11 = v220;
    *v13 = v205;
    *v14 = v202;
    *v16 = v218;
    *v18 = v195;
    *v19 = v205;
    *v21 = v209;
    let mut v270: u8 = ((v253 as u64) << 2 as u64)
        as u8;
    let mut v271: u8 = (v270 as u64
        & 4 as u64 as u64) as u8;
    let mut v272: u8 = v241;
    let mut v273: u8 = (v271 as u64 | v272 as u64) as u8;
    let mut v274: u8 = (v273 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = (if v246 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v277: u64 = v240 >> 56 as u64;
    let mut v278: u64 = v277 & 128 as u64 as u64;
    let mut v279: u64 = v245 >> 52 as u64;
    let mut v280: u64 = v279 & 2048 as u64 as u64;
    let mut v281: u64 = v278 | v276;
    let mut v282: u64 = v281 | v280;
    let mut v283: u64 = v282 | v275;
    *v23 = v283;
    *v24 = 2245 as u64 as u64;
    let mut v286: u64 = v240.wrapping_sub(p1);
    return v286;
}
pub(crate) unsafe fn temari_payload_block_3cc1c8(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v4: u64 = *v3;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u32 = v8 as u32;
    let mut v26: u64 = v4
        .wrapping_add(4294967292 as u64 as u64);
    let mut v27: u64 = v26 & 4294967295 as u64 as u64;
    let mut v28: u64 = v10
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v27);
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v33.wrapping_sub(v31);
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v32, v35);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u64 = v41 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v37, v42);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v45: u64 = temari_payload_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 & 4294967295 as u64 as u64;
    let mut v47: u64 = v46 ^ 66 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v44, v47);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v50: u64 = temari_payload_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v10
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709550224 as u64 as u64);
    let mut v57: u64 = temari_payload_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 & 4294967295 as u64 as u64;
    let mut v59: u64 = v58 ^ 2668099139 as u64 as u64;
    let mut v60: u64 = v10
        .wrapping_add(18446744073709549448 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v60, v59);
    let mut v62: u64 = v1
        .wrapping_add(11662762957962972359 as u64 as u64);
    let mut v63: u64 = v62 >> 30 as u64;
    let mut v64: u64 = v62 >> 29 as u64;
    let mut v65: u64 = v63
        ^ 9630544903356715396 as u64 as u64;
    let mut v66: u64 = v64 & 29325712630 as u64 as u64;
    let mut v67: u64 = v65.wrapping_add(v1);
    let mut v68: u64 = v67.wrapping_sub(v66);
    let mut v69: u64 = v68
        .wrapping_add(2032218054606256963 as u64 as u64);
    let mut v70: u64 = v69 >> 12 as u64;
    let mut v71: u64 = v69 >> 11 as u64;
    let mut v72: u64 = v70
        ^ 9809157747378274340 as u64 as u64;
    let mut v73: u64 = v72.wrapping_add(v68);
    let mut v74: u64 = v71
        & 8371681324072886 as u64 as u64;
    let mut v75: u64 = v73.wrapping_sub(v74);
    let mut v76: u64 = v75
        .wrapping_add(10669804380937534239 as u64 as u64);
    let mut v77: u64 = v76 >> 2 as u64;
    let mut v78: u64 = v76 >> 1 as u64;
    let mut v79: u64 = v77
        ^ 11669459976929331264 as u64 as u64;
    let mut v80: u64 = v78
        & 4331196156705664894 as u64 as u64;
    let mut v81: u64 = v75
        .wrapping_add(17447088477717754591 as u64 as u64);
    let mut v82: u64 = v81.wrapping_add(v79);
    let mut v83: u64 = v82.wrapping_sub(v80);
    let mut v84: u64 = v83 << 1 as u64;
    let mut v85: u64 = v84
        & 15874919329215050626 as u64 as u64;
    let mut v86: u64 = v83.wrapping_sub(v85);
    let mut v87: u64 = v86
        .wrapping_add(7937459664607525313 as u64 as u64);
    let mut v88: u64 = v87
        ^ 8650800791966005314 as u64 as u64;
    let mut v89: u64 = v87 ^ v20;
    let mut v90: u64 = v87 >> 30 as u64;
    let mut v91: u64 = v90
        ^ 450725171324476914 as u64 as u64;
    let mut v92: u64 = v90 << 1 as u64;
    let mut v93: u64 = v92 & 16100872190 as u64 as u64;
    let mut v94: u64 = v93
        ^ 18446744058674115611 as u64 as u64;
    let mut v95: u64 = v88
        .wrapping_add(17996018909363824641 as u64 as u64);
    let mut v96: u64 = v95.wrapping_add(v91);
    let mut v97: u64 = v96.wrapping_add(v94);
    let mut v98: u64 = v97
        ^ 4544070152291876861 as u64 as u64;
    let mut v99: u64 = v97 << 1 as u64;
    let mut v100: u64 = v99
        & 9088140304583753722 as u64 as u64;
    let mut v101: u64 = v100.wrapping_add(v98);
    let mut v102: u64 = v101
        .wrapping_add(13902673921417674755 as u64 as u64);
    let mut v103: u64 = v102 >> 11 as u64;
    let mut v104: u64 = v102 >> 10 as u64;
    let mut v105: u64 = v103
        ^ 1304357445111690624 as u64 as u64;
    let mut v106: u64 = v104
        & 3372893651506430 as u64 as u64;
    let mut v107: u64 = v105.wrapping_add(v101);
    let mut v108: u64 = v107.wrapping_sub(v106);
    let mut v109: u64 = v108
        .wrapping_add(12598316476305984131 as u64 as u64);
    let mut v110: u64 = v109 >> 2 as u64;
    let mut v111: u64 = v109 >> 1 as u64;
    let mut v112: u64 = v110
        ^ 16720742386649022480 as u64 as u64;
    let mut v113: u64 = v112.wrapping_add(v108);
    let mut v114: u64 = v111
        & 3452003374121058270 as u64 as u64;
    let mut v115: u64 = v113.wrapping_sub(v114);
    let mut v116: u64 = v115
        .wrapping_add(15965427073060623241 as u64 as u64);
    let mut v117: u64 = v116 << 1 as u64;
    let mut v118: u64 = v117
        .wrapping_add(2145938900 as u64 as u64);
    let mut v119: u64 = v118 & 2725267590 as u64 as u64;
    let mut v120: u64 = v115
        .wrapping_add(844836534 as u64 as u64);
    let mut v121: u64 = v120.wrapping_sub(v119);
    let mut v122: u64 = v115
        .wrapping_add(4394634440329710476 as u64 as u64);
    let mut v123: u64 = v122 >> 25 as u64;
    let mut v124: u64 = v122 >> 24 as u64;
    let mut v125: u64 = v123
        ^ 12500971660444171922 as u64 as u64;
    let mut v126: u64 = v124
        & 1082331757860 as u64 as u64;
    let mut v127: u64 = v125.wrapping_add(v116);
    let mut v128: u64 = v127.wrapping_add(v126);
    let mut v129: u64 = v128
        .wrapping_add(12821723854244018545 as u64 as u64);
    let mut v130: u64 = v129 >> 9 as u64;
    let mut v131: u64 = v129 >> 8 as u64;
    let mut v132: u64 = v130
        ^ 10389839546777929856 as u64 as u64;
    let mut v133: u64 = v131
        & 44965583405313790 as u64 as u64;
    let mut v134: u64 = v132.wrapping_add(v128);
    let mut v135: u64 = v134.wrapping_sub(v133);
    let mut v136: u64 = v135
        .wrapping_add(2431884307466088689 as u64 as u64);
    let mut v137: u64 = v136 >> 6 as u64;
    let mut v138: u64 = v136 >> 5 as u64;
    let mut v139: u64 = v137
        ^ 282169355111488 as u64 as u64;
    let mut v140: u64 = v139.wrapping_add(v135);
    let mut v141: u64 = v138
        & 575896413593200510 as u64 as u64;
    let mut v142: u64 = v140.wrapping_sub(v141);
    let mut v143: u64 = v142
        .wrapping_add(4305472014062782819 as u64 as u64);
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = ((v144 as u64) << 1 as u64)
        as u32;
    let mut v146: u32 = (v145 as u64)
        .wrapping_add(1361884828 as u64 as u64) as u32;
    let mut v147: u32 = (v146 as u64
        & 3763702114 as u64 as u64) as u32;
    let mut v148: u32 = (v144 as u64)
        .wrapping_add(415309823 as u64 as u64) as u32;
    let mut v149: u32 = (v148 as u64).wrapping_sub(v147 as u64)
        as u32;
    let mut v150: u64 = v142
        .wrapping_add(15804213863987313509 as u64 as u64);
    let mut v151: u64 = v150 >> 29 as u64;
    let mut v152: u64 = v150 >> 28 as u64;
    let mut v153: u64 = v151
        ^ 8013979580381528063 as u64 as u64;
    let mut v154: u64 = v152 & 68111302654 as u64 as u64;
    let mut v155: u64 = v153.wrapping_add(v143);
    let mut v156: u64 = v155.wrapping_add(v154);
    let mut v157: u64 = v156
        .wrapping_add(3484762269543002627 as u64 as u64);
    let mut v158: u64 = v157 >> 14 as u64;
    let mut v159: u64 = v157 >> 13 as u64;
    let mut v160: u64 = v158
        ^ 858493043885718778 as u64 as u64;
    let mut v161: u64 = v159
        & 1114629743278580 as u64 as u64;
    let mut v162: u64 = v160.wrapping_add(v156);
    let mut v163: u64 = v162.wrapping_add(v161);
    let mut v164: u64 = v163
        .wrapping_add(2626269225657283849 as u64 as u64);
    let mut v165: u64 = v164 >> 5 as u64;
    let mut v166: u64 = v164 >> 4 as u64;
    let mut v167: u64 = v165
        ^ 1224981916487257352 as u64 as u64;
    let mut v168: u64 = v166
        & 1008800680846026222 as u64 as u64;
    let mut v169: u64 = v163
        .wrapping_add(1401287309170026497 as u64 as u64);
    let mut v170: u64 = v169.wrapping_add(v167);
    let mut v171: u64 = v170.wrapping_sub(v168);
    let mut v172: u64 = v171 << 1 as u64;
    let mut v173: u64 = v172
        & 5460205420789567404 as u64 as u64;
    let mut v174: u64 = v171.wrapping_sub(v173);
    let mut v175: u64 = v174
        .wrapping_add(2730102710394783702 as u64 as u64);
    let mut v176: u64 = v175
        ^ 14771725216119248645 as u64 as u64;
    let mut v177: u64 = v89 ^ v175;
    let mut v178: u64 = v175 >> 26 as u64;
    let mut v179: u64 = v175 >> 25 as u64;
    let mut v180: u64 = v178
        ^ 18301957676198891423 as u64 as u64;
    let mut v181: u64 = v179 & 505732003782 as u64 as u64;
    let mut v182: u64 = v181 ^ 430567907520 as u64 as u64;
    let mut v183: u64 = v176
        .wrapping_add(144786187058611229 as u64 as u64);
    let mut v184: u64 = v183.wrapping_add(v180);
    let mut v185: u64 = v184.wrapping_add(v182);
    let mut v186: u64 = v185
        ^ 14627691443658927031 as u64 as u64;
    let mut v187: u64 = v185 << 1 as u64;
    let mut v188: u64 = v187
        & 10808638813608302446 as u64 as u64;
    let mut v189: u64 = v188.wrapping_add(v186);
    let mut v190: u64 = v189
        .wrapping_add(3819052630050624585 as u64 as u64);
    let mut v191: u64 = v190 >> 9 as u64;
    let mut v192: u64 = v190 >> 8 as u64;
    let mut v193: u64 = v191
        ^ 14915816412600351952 as u64 as u64;
    let mut v194: u64 = v192
        & 71846487536466336 as u64 as u64;
    let mut v195: u64 = v193.wrapping_add(v189);
    let mut v196: u64 = v195.wrapping_add(v194);
    let mut v197: u64 = v196
        .wrapping_add(7349980291159824249 as u64 as u64);
    let mut v198: u64 = v197 >> 4 as u64;
    let mut v199: u64 = v197 >> 3 as u64;
    let mut v200: u64 = v198
        ^ 8495458496823152559 as u64 as u64;
    let mut v201: u64 = v199
        & 850015929150447454 as u64 as u64;
    let mut v202: u64 = v10
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v203: u64 = temari_payload_read_sized::<8>(ctx, v202);
    let mut v204: u64 = v203 & 4294967295 as u64 as u64;
    let mut v205: u64 = v204 ^ 1750848538 as u64 as u64;
    let mut v206: u64 = v10
        .wrapping_add(18446744073709549816 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v206, v205);
    let mut v208: u64 = v200.wrapping_add(v196);
    let mut v209: u64 = v208.wrapping_add(v201);
    let mut v210: u64 = v209 << 1 as u64;
    let mut v211: u64 = v210
        .wrapping_add(2320729607100731284 as u64 as u64);
    let mut v212: u64 = v211
        & 3227447629806308296 as u64 as u64;
    let mut v213: u64 = v209.wrapping_sub(v212);
    let mut v214: u64 = v213
        .wrapping_add(468245609239825838 as u64 as u64);
    let mut v215: u64 = v214
        ^ 15189383814333093081 as u64 as u64;
    let mut v216: u64 = v121 ^ v6;
    let mut v217: u64 = v214 >> 29 as u64;
    let mut v218: u64 = v217
        ^ 9223336823116504078 as u64 as u64;
    let mut v219: u64 = v217 << 1 as u64;
    let mut v220: u64 = v219 & 66571975102 as u64 as u64;
    let mut v221: u64 = v220 ^ 56584864162 as u64 as u64;
    let mut v222: u64 = v215
        .wrapping_add(9223407222300615457 as u64 as u64);
    let mut v223: u64 = v222.wrapping_add(v218);
    let mut v224: u64 = v223.wrapping_add(v221);
    let mut v225: u64 = v224
        ^ 1152112261900204767 as u64 as u64;
    let mut v226: u64 = v224 << 1 as u64;
    let mut v227: u64 = v226
        & 2304224523800409534 as u64 as u64;
    let mut v228: u64 = v227.wrapping_add(v225);
    let mut v229: u64 = v228
        .wrapping_add(17294631811809346849 as u64 as u64);
    let mut v230: u64 = v229 >> 9 as u64;
    let mut v231: u64 = v229 >> 8 as u64;
    let mut v232: u64 = v230
        ^ 9060818863347400415 as u64 as u64;
    let mut v233: u64 = v231
        & 35181623174888894 as u64 as u64;
    let mut v234: u64 = v232.wrapping_add(v228);
    let mut v235: u64 = v234.wrapping_add(v233);
    let mut v236: u64 = v235
        .wrapping_add(8233812948461946434 as u64 as u64);
    let mut v237: u64 = v236 >> 4 as u64;
    let mut v238: u64 = v236 >> 3 as u64;
    let mut v239: u64 = v237
        ^ 17401343119558964666 as u64 as u64;
    let mut v240: u64 = v238
        & 215041100912520052 as u64 as u64;
    let mut v241: u64 = v239.wrapping_add(v235);
    let mut v242: u64 = v241.wrapping_add(v240);
    let mut v243: u64 = v242 << 1 as u64;
    let mut v244: u64 = v243
        .wrapping_add(111683731515515152 as u64 as u64);
    let mut v245: u64 = v244
        & 9860757466369550502 as u64 as u64;
    let mut v246: u64 = v242.wrapping_sub(v245);
    let mut v247: u64 = v246
        .wrapping_add(14209592635797308635 as u64 as u64);
    let mut v248: u64 = v247
        ^ 16658429522412991736 as u64 as u64;
    let mut v249: u32 = (v149 as u64 ^ v25 as u64) as u32;
    let mut v250: u32 = v247 as u32;
    let mut v251: u32 = (v249 as u64 ^ v250 as u64) as u32;
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = v247 >> 29 as u64;
    let mut v254: u64 = v247 >> 28 as u64;
    let mut v255: u64 = v253
        ^ 1478451746125744953 as u64 as u64;
    let mut v256: u64 = v254 & 63884951474 as u64 as u64;
    let mut v257: u64 = v256
        ^ 18446744012191558093 as u64 as u64;
    let mut v258: u64 = v248
        .wrapping_add(16968292358073057243 as u64 as u64);
    let mut v259: u64 = v258.wrapping_add(v255);
    let mut v260: u64 = v259.wrapping_add(v257);
    let mut v261: u64 = v260
        ^ 13814791839745210359 as u64 as u64;
    let mut v262: u64 = v260 << 1 as u64;
    let mut v263: u64 = v262
        & 9182839605780869102 as u64 as u64;
    let mut v264: u64 = v263.wrapping_add(v261);
    let mut v265: u64 = v264
        .wrapping_add(4631952233964341257 as u64 as u64);
    let mut v266: u64 = v265 >> 11 as u64;
    let mut v267: u64 = v265 >> 10 as u64;
    let mut v268: u64 = v266
        ^ 18335420445490931615 as u64 as u64;
    let mut v269: u64 = v267
        & 11539924186025790 as u64 as u64;
    let mut v270: u64 = v268.wrapping_add(v264);
    let mut v271: u64 = v270.wrapping_add(v269);
    let mut v272: u64 = v271
        .wrapping_add(4743275862182961258 as u64 as u64);
    let mut v273: u64 = v272 >> 8 as u64;
    let mut v274: u64 = v272 >> 7 as u64;
    let mut v275: u64 = v273
        ^ 12808243950250147874 as u64 as u64;
    let mut v276: u64 = v274
        & 36015577002049466 as u64 as u64;
    let mut v277: u64 = v271
        .wrapping_add(10381775985642365000 as u64 as u64);
    let mut v278: u64 = v277.wrapping_add(v275);
    let mut v279: u64 = v278.wrapping_sub(v276);
    let mut v280: u64 = v279 << 1 as u64;
    let mut v281: u64 = v280
        & 1954292009036575152 as u64 as u64;
    let mut v282: u64 = v279.wrapping_sub(v281);
    let mut v283: u64 = v282
        .wrapping_add(977146004518287576 as u64 as u64);
    let mut v284: u64 = v283
        ^ 10957733601716982210 as u64 as u64;
    let mut v285: u64 = v177 ^ v283;
    let mut v286: u64 = v283 >> 30 as u64;
    let mut v287: u64 = v286
        ^ 17361092741533280464 as u64 as u64;
    let mut v288: u64 = v286 << 1 as u64;
    let mut v289: u64 = v288 & 33686934682 as u64 as u64;
    let mut v290: u64 = v289 ^ 20409844762 as u64 as u64;
    let mut v291: u64 = v284
        .wrapping_add(1085651321971611059 as u64 as u64);
    let mut v292: u64 = v291.wrapping_add(v287);
    let mut v293: u64 = v292.wrapping_add(v290);
    let mut v294: u64 = v293
        ^ 5757227538623459257 as u64 as u64;
    let mut v295: u64 = v293 << 1 as u64;
    let mut v296: u64 = v295
        & 11514455077246918514 as u64 as u64;
    let mut v297: u64 = v296.wrapping_add(v294);
    let mut v298: u64 = v297
        .wrapping_add(12689516535086092359 as u64 as u64);
    let mut v299: u64 = v298 >> 14 as u64;
    let mut v300: u64 = v298 >> 13 as u64;
    let mut v301: u64 = v299
        ^ 18281799183289499319 as u64 as u64;
    let mut v302: u64 = v300
        & 1124791771626862 as u64 as u64;
    let mut v303: u64 = v301.wrapping_add(v297);
    let mut v304: u64 = v303.wrapping_add(v302);
    let mut v305: u64 = v285 & 4294967295 as u64 as u64;
    let mut v306: u64 = v305 ^ 2209323475 as u64 as u64;
    let mut v307: u64 = v304
        .wrapping_add(12854461425506144656 as u64 as u64);
    let mut v308: u64 = v307 >> 5 as u64;
    let mut v309: u64 = v307 >> 4 as u64;
    let mut v310: u64 = v308
        ^ 1324146287985295616 as u64 as u64;
    let mut v311: u64 = v309
        & 810471937849949694 as u64 as u64;
    let mut v312: u64 = v310.wrapping_add(v304);
    let mut v313: u64 = v312.wrapping_sub(v311);
    let mut v314: u64 = v313
        .wrapping_add(14899711805710275843 as u64 as u64);
    let mut v315: u64 = v314 << 1 as u64;
    let mut v316: u64 = v315
        .wrapping_add(173963034 as u64 as u64);
    let mut v317: u64 = v316 & 1138635230 as u64 as u64;
    let mut v318: u64 = v313
        .wrapping_add(573335935 as u64 as u64);
    let mut v319: u64 = v318.wrapping_sub(v317);
    let mut v320: u64 = v313
        .wrapping_add(18077553604283906059 as u64 as u64);
    let mut v321: u64 = v320 >> 30 as u64;
    let mut v322: u64 = v321
        ^ 14025370341423842564 as u64 as u64;
    let mut v323: u64 = v321 << 1 as u64;
    let mut v324: u64 = v323 & 33693103606 as u64 as u64;
    let mut v325: u64 = v216 ^ v319;
    let mut v326: u64 = v325 ^ v214;
    let mut v327: u64 = v326 & 4294967295 as u64 as u64;
    let mut v328: u64 = v327 ^ 2339958070 as u64 as u64;
    let mut v329: u64 = v10
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v329, v328);
    let mut v331: u64 = v322.wrapping_add(v314);
    let mut v332: u64 = v331.wrapping_sub(v324);
    let mut v333: u64 = v332
        .wrapping_add(7599215530859339268 as u64 as u64);
    let mut v334: u64 = v333 >> 8 as u64;
    let mut v335: u64 = v333 >> 7 as u64;
    let mut v336: u64 = v334
        ^ 4159069574149289341 as u64 as u64;
    let mut v337: u64 = v336.wrapping_add(v332);
    let mut v338: u64 = v335
        & 103573427974793978 as u64 as u64;
    let mut v339: u64 = v337.wrapping_add(v338);
    let mut v340: u32 = v339 as u32;
    let mut v341: u64 = v339
        .wrapping_add(3440145956710049927 as u64 as u64);
    let mut v342: u64 = v341 >> 5 as u64;
    let mut v343: u64 = v341 >> 4 as u64;
    let mut v344: u32 = v342 as u32;
    let mut v345: u32 = (v344 as u64
        ^ 268441696 as u64 as u64) as u32;
    let mut v346: u32 = (v345 as u64).wrapping_add(v340 as u64)
        as u32;
    let mut v347: u32 = v343 as u32;
    let mut v348: u32 = (v347 as u64
        & 3758083902 as u64 as u64) as u32;
    let mut v349: u32 = (v346 as u64).wrapping_sub(v348 as u64)
        as u32;
    let mut v350: u64 = v10
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v351: u64 = temari_payload_read_sized::<8>(ctx, v350);
    let mut v352: u64 = v351
        .wrapping_add(4 as u64 as u64);
    let mut v353: u64 = temari_payload_read_sized::<1>(ctx, v352);
    let mut v354: u64 = v353
        .wrapping_add(12 as u64 as u64);
    let mut v355: u64 = v354 & 15 as u64 as u64;
    let mut v356: u64 = v355.wrapping_add(v351);
    let mut v357: u64 = temari_payload_read_sized::<1>(ctx, v356);
    let mut v358: u32 = ((v349 as u64) << 1 as u64)
        as u32;
    let mut v359: u32 = (v358 as u64)
        .wrapping_add(2590351438 as u64 as u64) as u32;
    let mut v360: u32 = (v359 as u64
        & 2579628732 as u64 as u64) as u32;
    let mut v361: u64 = v360 as u64;
    let mut v362: u32 = (v349 as u64)
        .wrapping_add(2584990085 as u64 as u64) as u32;
    let mut v363: u32 = (v362 as u64).wrapping_sub(v360 as u64)
        as u32;
    let mut v364: u32 = (v251 as u64 ^ v363 as u64) as u32;
    let mut v365: u32 = (v364 as u64
        ^ 766428037 as u64 as u64) as u32;
    let mut v366: u64 = v365 as u64;
    let mut v367: u64 = v357
        .wrapping_add(3 as u64 as u64);
    let mut v368: u64 = v367 & 15 as u64 as u64;
    let mut v369: u64 = v368.wrapping_add(v351);
    let mut v370: u64 = temari_payload_read_sized::<1>(ctx, v369);
    let mut v371: u64 = v370
        .wrapping_add(13 as u64 as u64);
    let mut v372: u64 = v371 & 15 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v30, v351);
    let mut v374: u64 = v372.wrapping_add(v351);
    let mut v375: u64 = temari_payload_read_sized::<1>(ctx, v374);
    let mut v376: u64 = v375
        .wrapping_add(13 as u64 as u64);
    let mut v377: u64 = v376 & 15 as u64 as u64;
    let mut v378: u64 = v376 << 1 as u64;
    let mut v379: u64 = v378 & 28 as u64 as u64;
    let mut v380: u64 = v377.wrapping_sub(v379);
    let mut v381: u32 = v380 as u32;
    let mut v382: u32 = (v381 as u64)
        .wrapping_add(46 as u64 as u64) as u32;
    let mut v383: u32 = (v382 as u64
        ^ 3983923082 as u64 as u64) as u32;
    let mut v384: u32 = ((v382 as u64) << 1 as u64)
        as u32;
    let mut v385: u32 = (v384 as u64
        & 328 as u64 as u64) as u32;
    let mut v386: u32 = (v385 as u64
        ^ 72 as u64 as u64) as u32;
    let mut v387: u32 = (v383 as u64)
        .wrapping_add(2159788239 as u64 as u64) as u32;
    let mut v388: u32 = (v387 as u64).wrapping_add(v386 as u64)
        as u32;
    let mut v389: u64 = v388 as u64;
    let mut v390: u64 = v10
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v390, v389);
    let mut v392: u64 = v4 << 32 as u64;
    let mut v393: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v394: u64 = (v392 as i64 >> 30 as u64)
        as u64;
    let mut v395: u64 = v393.wrapping_add(v394);
    let mut v396: u64 = temari_payload_read_sized::<4>(ctx, v395);
    let mut v397: u64 = v396 << 32 as u64;
    let mut v398: u64 = (v397 as i64 >> 32 as u64)
        as u64;
    let mut v399: u64 = p1
        .wrapping_add(3981768 as u64 as u64);
    let mut v400: u64 = v398.wrapping_add(v399);
    let mut v401: u8 = ((v400 < v399) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v402: u64 = (18446744073705569847 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v403: u64 = v402 ^ v398;
    let mut v404: u64 = v400 ^ v399;
    let mut v405: u64 = v404 & v403;
    let mut v406: u8 = ((v400 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v407: u8 = v400 as u8;
    let mut v408: u8 = (v407 as u64 >> 4 as u64)
        as u8;
    let mut v409: u8 = (v408 as u64 ^ v407 as u64) as u8;
    let mut v410: u8 = (v409 as u64 >> 2 as u64)
        as u8;
    let mut v411: u8 = (v410 as u64 ^ v409 as u64) as u8;
    let mut v412: u8 = (v411 as u64 >> 1 as u64)
        as u8;
    let mut v413: u8 = (v412 as u64 ^ v411 as u64) as u8;
    let mut v414: u64 = v400.wrapping_sub(p1);
    *p0 = 3571931905 as u64 as u64;
    *v0 = v246;
    *v2 = v400;
    *v3 = v361;
    *v5 = v351;
    *v7 = v324;
    *v9 = v10;
    *v11 = v12;
    *v13 = v366;
    *v14 = v252;
    *v15 = 18446744058225612011 as u64 as u64;
    *v16 = v306;
    *v17 = v18;
    *v19 = v306;
    *v21 = 649370780 as u64 as u64;
    *v22 = 20308131310 as u64 as u64;
    let mut v431: u8 = ((v413 as u64) << 2 as u64)
        as u8;
    let mut v432: u8 = (v431 as u64
        & 4 as u64 as u64) as u8;
    let mut v433: u8 = v401;
    let mut v434: u8 = (v432 as u64 | v433 as u64) as u8;
    let mut v435: u8 = (v434 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v436: u64 = v435 as u64;
    let mut v437: u64 = (if v406 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v438: u64 = v400 >> 56 as u64;
    let mut v439: u64 = v438 & 128 as u64 as u64;
    let mut v440: u64 = v405 >> 52 as u64;
    let mut v441: u64 = v440 & 2048 as u64 as u64;
    let mut v442: u64 = v439 | v437;
    let mut v443: u64 = v442 | v441;
    let mut v444: u64 = v443 | v436;
    *v23 = v444;
    *v24 = 2245 as u64 as u64;
    return v414;
}
pub(crate) unsafe fn temari_payload_block_3ccb80(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v24: u64 = temari_payload_read_sized::<4>(ctx, v23);
    let mut v25: u64 = v19
        .wrapping_add(3645596516 as u64 as u64);
    let mut v26: u64 = v25 & 4294967295 as u64 as u64;
    let mut v27: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28.wrapping_add(v26);
    let mut v30: u64 = temari_payload_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v30 & 255 as u64 as u64;
    let mut v32: u32 = v24 as u32;
    let mut v33: u8 = ((v32 < 1848744051 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u32 = v19 as u32;
    let mut v35: u64 = v31 ^ 2096605679 as u64 as u64;
    let mut v36: u64 = v30 << 1 as u64;
    let mut v37: u64 = v36 & 478 as u64 as u64;
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = (v39 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v41: u32 = (v39 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(2169758910 as u64 as u64) as u32;
    let mut v43: u32 = (v42 as u64
        & 4049897966 as u64 as u64) as u32;
    let mut v44: u32 = (v40 as u64).wrapping_sub(v43 as u64) as u32;
    let mut v45: u32 = (v44 as u64)
        .wrapping_add(962344790 as u64 as u64) as u32;
    let mut v46: u32 = v0 as u32;
    let mut v47: u32 = (v45 as u64 ^ v46 as u64) as u32;
    let mut v48: u32 = (v47 as u64
        ^ 520741527 as u64 as u64) as u32;
    let mut v49: u32 = (v34 as u64)
        .wrapping_add(3645596516 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64).wrapping_add(v48 as u64) as u32;
    let mut v51: u32 = (v50 as u64
        ^ 1978826751 as u64 as u64) as u32;
    let mut v52: u32 = ((v50 as u64) << 1 as u64)
        as u32;
    let mut v53: u32 = (v52 as u64
        & 3957653502 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64).wrapping_add(v51 as u64) as u32;
    let mut v55: u32 = (v54 as u64)
        .wrapping_add(2316140545 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64 >> 16 as u64)
        as u32;
    let mut v57: u32 = (v56 as u64
        ^ 2817000264 as u64 as u64) as u32;
    let mut v58: u32 = (v55 as u64 >> 15 as u64)
        as u32;
    let mut v59: u32 = (v57 as u64).wrapping_add(v54 as u64) as u32;
    let mut v60: u32 = (v58 as u64
        & 129390 as u64 as u64) as u32;
    let mut v61: u32 = (v59 as u64).wrapping_sub(v60 as u64) as u32;
    let mut v62: u32 = (v61 as u64)
        .wrapping_add(3794107577 as u64 as u64) as u32;
    let mut v63: u32 = (v62 as u64 >> 8 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        ^ 1535113062 as u64 as u64) as u32;
    let mut v65: u32 = (v62 as u64 >> 7 as u64)
        as u32;
    let mut v66: u32 = (v65 as u64
        & 16772812 as u64 as u64) as u32;
    let mut v67: u32 = (v64 as u64).wrapping_add(v61 as u64) as u32;
    let mut v68: u32 = (v67 as u64).wrapping_add(v66 as u64) as u32;
    let mut v69: u32 = (v68 as u64)
        .wrapping_add(1147503861 as u64 as u64) as u32;
    let mut v70: u32 = (v68 as u64)
        .wrapping_add(2258994515 as u64 as u64) as u32;
    let mut v71: u32 = v15 as u32;
    let mut v72: u32 = (v70 as u64 ^ v71 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 1394931916 as u64 as u64) as u32;
    let mut v74: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v75: u32 = ((v69 as u64) << 1 as u64)
        as u32;
    let mut v76: u32 = (v75 as u64)
        .wrapping_add(493616424 as u64 as u64) as u32;
    let mut v77: u32 = (v76 as u64
        & 1402492614 as u64 as u64) as u32;
    let mut v78: u32 = v11 as u32;
    let mut v79: u32 = (v75 as u64)
        .wrapping_add(3059218836 as u64 as u64) as u32;
    let mut v80: u32 = (v79 as u64
        & 2508842130 as u64 as u64) as u32;
    let mut v81: u32 = (v69 as u64).wrapping_sub(v80 as u64) as u32;
    let mut v82: u32 = (v74 as u64
        & 1076335812 as u64 as u64) as u32;
    let mut v83: u32 = (v81 as u64)
        .wrapping_add(636546835 as u64 as u64) as u32;
    let mut v84: u32 = (v45 as u64 ^ v83 as u64) as u32;
    let mut v85: u32 = (v84 as u64
        ^ 846640830 as u64 as u64) as u32;
    let mut v86: u32 = (v49 as u64).wrapping_add(v85 as u64) as u32;
    let mut v87: u32 = (v86 as u64
        ^ 3015630813 as u64 as u64) as u32;
    let mut v88: u32 = ((v86 as u64) << 1 as u64)
        as u32;
    let mut v89: u32 = (v88 as u64
        & 1736294330 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64).wrapping_add(v87 as u64) as u32;
    let mut v91: u32 = (v90 as u64)
        .wrapping_add(1279336483 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64 >> 16 as u64)
        as u32;
    let mut v93: u32 = (v92 as u64
        ^ 2768250306 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64).wrapping_add(v90 as u64) as u32;
    let mut v95: u32 = (v91 as u64 >> 15 as u64)
        as u32;
    let mut v96: u32 = (v95 as u64
        & 111738 as u64 as u64) as u32;
    let mut v97: u32 = (v94 as u64).wrapping_sub(v96 as u64) as u32;
    let mut v98: u32 = (v73 as u64)
        .wrapping_add(538167906 as u64 as u64) as u32;
    let mut v99: u32 = (v98 as u64).wrapping_sub(v82 as u64) as u32;
    let mut v100: u32 = (v97 as u64)
        .wrapping_add(2806053473 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64 >> 8 as u64)
        as u32;
    let mut v102: u32 = (v101 as u64
        ^ 260636631 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64).wrapping_add(v97 as u64)
        as u32;
    let mut v104: u32 = (v100 as u64 >> 7 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64
        & 17956782 as u64 as u64) as u32;
    let mut v106: u32 = (v103 as u64).wrapping_add(v105 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64)
        .wrapping_add(3452814570 as u64 as u64) as u32;
    let mut v108: u32 = (v106 as u64)
        .wrapping_add(2545416842 as u64 as u64) as u32;
    let mut v109: u32 = ((v106 as u64) << 1 as u64)
        as u32;
    let mut v110: u32 = (v109 as u64)
        .wrapping_add(1632103916 as u64 as u64) as u32;
    let mut v111: u32 = (v99 as u64 ^ v108 as u64) as u32;
    let mut v112: u32 = (v111 as u64
        ^ 538167906 as u64 as u64) as u32;
    let mut v113: u32 = (v110 as u64
        & 2251465028 as u64 as u64) as u32;
    let mut v114: u32 = (v107 as u64).wrapping_sub(v113 as u64)
        as u32;
    let mut v115: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64
        & 2645356806 as u64 as u64) as u32;
    let mut v117: u32 = (v114 as u64)
        .wrapping_add(2783937198 as u64 as u64) as u32;
    let mut v118: u64 = v117 as u64;
    let mut v119: u32 = (v112 as u64).wrapping_sub(v116 as u64)
        as u32;
    let mut v120: u32 = (v119 as u64)
        .wrapping_add(1322678403 as u64 as u64) as u32;
    let mut v121: u32 = (v45 as u64 ^ v117 as u64) as u32;
    let mut v122: u32 = (v121 as u64
        ^ 1001067605 as u64 as u64) as u32;
    let mut v123: u32 = (v49 as u64).wrapping_add(v122 as u64)
        as u32;
    let mut v124: u32 = (v123 as u64
        ^ 2147188451 as u64 as u64) as u32;
    let mut v125: u32 = ((v123 as u64) << 1 as u64)
        as u32;
    let mut v126: u32 = (v125 as u64
        & 4294376902 as u64 as u64) as u32;
    let mut v127: u32 = (v126 as u64).wrapping_add(v124 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64)
        .wrapping_add(2147778845 as u64 as u64) as u32;
    let mut v129: u32 = (v128 as u64 >> 16 as u64)
        as u32;
    let mut v130: u32 = (v129 as u64
        ^ 2130072 as u64 as u64) as u32;
    let mut v131: u32 = (v130 as u64).wrapping_add(v127 as u64)
        as u32;
    let mut v132: u32 = (v128 as u64 >> 15 as u64)
        as u32;
    let mut v133: u32 = (v132 as u64
        & 65230 as u64 as u64) as u32;
    let mut v134: u32 = (v131 as u64).wrapping_sub(v133 as u64)
        as u32;
    let mut v135: u64 = v134 as u64;
    let mut v136: u32 = (v134 as u64)
        .wrapping_add(2145648773 as u64 as u64) as u32;
    let mut v137: u32 = (v120 as u64
        & 8 as u64 as u64) as u32;
    let mut v138: u32 = (v136 as u64 >> v137) as u32;
    let mut v139: u32 = ((v138 as u64) << 1 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64
        & 3717805378 as u64 as u64) as u32;
    let mut v141: u32 = (v138 as u64)
        .wrapping_add(1858902689 as u64 as u64) as u32;
    let mut v142: u32 = (v141 as u64).wrapping_sub(v140 as u64)
        as u32;
    let mut v143: u32 = (v68 as u64)
        .wrapping_add(4243042028 as u64 as u64) as u32;
    let mut v144: u32 = (v143 as u64).wrapping_sub(v77 as u64)
        as u32;
    let mut v145: u32 = (v109 as u64)
        .wrapping_add(140243328 as u64 as u64) as u32;
    let mut v146: u32 = (v142 as u64
        ^ 1858902689 as u64 as u64) as u32;
    let mut v147: u32 = (v145 as u64
        & 459657180 as u64 as u64) as u32;
    let mut v148: u32 = (v137 as u64
        ^ 8 as u64 as u64) as u32;
    let mut v149: u32 = (v146 as u64 >> v148) as u32;
    let mut v150: u32 = (v107 as u64).wrapping_sub(v147 as u64)
        as u32;
    let mut v151: u32 = (v149 as u64
        ^ 857472975 as u64 as u64) as u32;
    let mut v152: u32 = (v151 as u64).wrapping_add(v134 as u64)
        as u32;
    let mut v153: u32 = (v150 as u64)
        .wrapping_add(605232068 as u64 as u64) as u32;
    let mut v154: u64 = v153 as u64;
    let mut v155: u32 = ((v149 as u64) << 1 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64
        & 1714945950 as u64 as u64) as u32;
    let mut v157: u32 = (v152 as u64).wrapping_add(v156 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64)
        .wrapping_add(1288175798 as u64 as u64) as u32;
    let mut v159: u64 = v19.wrapping_add(1 as u64 as u64);
    let mut v160: u64 = v159 & 4294967295 as u64 as u64;
    let mut v161: u32 = (v157 as u64)
        .wrapping_add(2833310086 as u64 as u64) as u32;
    let mut v162: u32 = (v120 as u64 ^ v158 as u64) as u32;
    let mut v163: u32 = (v162 as u64
        ^ 1322678403 as u64 as u64) as u32;
    let mut v164: u32 = ((v163 as u64) << 1 as u64)
        as u32;
    let mut v165: u32 = (v164 as u64
        & 2789863832 as u64 as u64) as u32;
    let mut v166: u64 = temari_payload_read_sized::<4>(ctx, v23);
    let mut v167: u32 = (v34 as u64)
        .wrapping_add(1199373272 as u64 as u64) as u32;
    let mut v168: u8 = ((v167 > 1848744050 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v169: u8 = ((v168 as u64 ^ v33 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v170: u32 = v166 as u32;
    let mut v171: u8 = ((v167 < v170) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v172: u8 = ((if v169 as i32 != 0 {
        v171 as i32
    } else {
        v33 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v173: u64 = v172 as u64;
    let mut v174: u32 = ((v161 as u64) << 1 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64)
        .wrapping_add(3770301132 as u64 as u64) as u32;
    let mut v176: u32 = (v163 as u64)
        .wrapping_add(1394931916 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64).wrapping_sub(v165 as u64)
        as u32;
    let mut v178: u64 = v177 as u64;
    let mut v179: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v180: u32 = (v175 as u64
        & 2420954856 as u64 as u64) as u32;
    let mut v181: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v182: u64 = temari_payload_read_sized::<4>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = (v157 as u64)
        .wrapping_add(3781454432 as u64 as u64) as u32;
    let mut v185: u32 = (v184 as u64).wrapping_sub(v180 as u64)
        as u32;
    let mut v186: u32 = (v174 as u64)
        .wrapping_add(2040936248 as u64 as u64) as u32;
    let mut v187: u32 = (v186 as u64
        & 3480702144 as u64 as u64) as u32;
    let mut v188: u32 = (v161 as u64).wrapping_sub(v187 as u64)
        as u32;
    let mut v189: u32 = (v83 as u64 ^ v78 as u64) as u32;
    let mut v190: u32 = (v189 as u64 ^ v117 as u64) as u32;
    let mut v191: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v192: u64 = temari_payload_read_sized::<8>(ctx, v191);
    let mut v193: u8 = ((v172 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v194: u64 = v193 as u64;
    let mut v195: u64 = (if v172 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v196: u64 = v192.wrapping_add(v194);
    let mut v197: u64 = v196.wrapping_add(v195);
    let mut v198: u64 = v197 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v191, v198);
    let mut v200: u64 = v192.wrapping_add(v173);
    let mut v201: u32 = (v188 as u64)
        .wrapping_add(2760819196 as u64 as u64) as u32;
    let mut v202: u64 = v201 as u64;
    let mut v203: u32 = (v190 as u64 ^ v201 as u64) as u32;
    let mut v204: u64 = v203 as u64;
    let mut v205: u32 = (v144 as u64 ^ v183 as u64) as u32;
    let mut v206: u32 = (v205 as u64 ^ v185 as u64) as u32;
    let mut v207: u32 = (v206 as u64 ^ v153 as u64) as u32;
    let mut v208: u32 = (v207 as u64
        ^ 1817749497 as u64 as u64) as u32;
    let mut v209: u64 = v208 as u64;
    temari_payload_write_sized::<8>(ctx, v181, v209);
    let mut v211: u64 = v200 << 32 as u64;
    let mut v212: u64 = (v211 as i64 >> 30 as u64)
        as u64;
    let mut v213: u64 = v212.wrapping_add(v179);
    let mut v214: u64 = temari_payload_read_sized::<4>(ctx, v213);
    let mut v215: u64 = v214 << 32 as u64;
    let mut v216: u64 = (v215 as i64 >> 32 as u64)
        as u64;
    let mut v217: u64 = p1
        .wrapping_add(3984256 as u64 as u64);
    let mut v218: u64 = v216.wrapping_add(v217);
    let mut v219: u32 = (v203 as u64
        ^ 1852179595 as u64 as u64) as u32;
    let mut v220: u8 = ((v203 == 1852179595 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v221: u8 = v219 as u8;
    let mut v222: u8 = (v221 as u64 >> 4 as u64)
        as u8;
    let mut v223: u8 = (v222 as u64 ^ v221 as u64) as u8;
    let mut v224: u8 = (v223 as u64 >> 2 as u64)
        as u8;
    let mut v225: u8 = (v224 as u64 ^ v223 as u64) as u8;
    let mut v226: u8 = (v225 as u64 >> 1 as u64)
        as u8;
    let mut v227: u8 = (v226 as u64 ^ v225 as u64) as u8;
    let mut v228: u64 = v219 as u64;
    *p0 = v202;
    *v1 = v194;
    *v2 = v218;
    *v3 = v217;
    *v4 = v204;
    *v5 = v198;
    *v6 = v7;
    *v8 = v9;
    *v10 = v228;
    *v12 = v179;
    *v13 = v154;
    *v14 = v178;
    *v16 = v118;
    *v17 = v135;
    *v18 = v160;
    *v20 = v173;
    let mut v245: u8 = ((v227 as u64) << 2 as u64)
        as u8;
    let mut v246: u8 = (v245 as u64
        & 4 as u64 as u64) as u8;
    let mut v247: u8 = (v246 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = (if v220 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v250: u32 = (v203 as u64 >> 24 as u64)
        as u32;
    let mut v251: u32 = (v250 as u64
        & 128 as u64 as u64) as u32;
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = v249 | v252;
    let mut v254: u64 = v253 | v248;
    *v21 = v254;
    *v22 = 2245 as u64 as u64;
    let mut v257: u64 = v218.wrapping_sub(p1);
    return v257;
}
pub(crate) unsafe fn temari_payload_block_3ccedd(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v10
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v24 & 4294967295 as u64 as u64;
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = v34.wrapping_add(8 as u64 as u64);
    let mut v37: u64 = v36 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v33, v37);
    let mut v39: u64 = (v35 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v16);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(3985117 as u64 as u64);
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u8 = ((v45 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u64 = (18446744073705566498 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v48: u64 = v47 ^ v43;
    let mut v49: u64 = v45 ^ v44;
    let mut v50: u64 = v49 & v48;
    let mut v51: u8 = ((v45 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = v45 as u8;
    let mut v53: u8 = (v52 as u64 >> 4 as u64) as u8;
    let mut v54: u8 = (v53 as u64 ^ v52 as u64) as u8;
    let mut v55: u8 = (v54 as u64 >> 2 as u64) as u8;
    let mut v56: u8 = (v55 as u64 ^ v54 as u64) as u8;
    let mut v57: u8 = (v56 as u64 >> 1 as u64) as u8;
    let mut v58: u8 = (v57 as u64 ^ v56 as u64) as u8;
    let mut v59: u64 = v10
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v60: u64 = temari_payload_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v14 & 4294967295 as u64 as u64;
    let mut v62: u64 = v45.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v43;
    *v4 = v45;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v32;
    *v22 = v60;
    *v23 = v32;
    *v25 = v61;
    let mut v79: u8 = ((v58 as u64) << 2 as u64)
        as u8;
    let mut v80: u8 = (v79 as u64 & 4 as u64 as u64)
        as u8;
    let mut v81: u8 = v46;
    let mut v82: u8 = (v80 as u64 | v81 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v45 >> 56 as u64;
    let mut v87: u64 = v86 & 128 as u64 as u64;
    let mut v88: u64 = v50 >> 52 as u64;
    let mut v89: u64 = v88 & 2048 as u64 as u64;
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v26 = v92;
    *v27 = 2245 as u64 as u64;
    return v62;
}
pub(crate) unsafe fn temari_payload_block_3ccf20(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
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
    let mut v25: u64 = v16
        .wrapping_add(3645596516 as u64 as u64);
    let mut v26: u64 = v25 & 4294967295 as u64 as u64;
    let mut v27: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28.wrapping_add(v26);
    let mut v30: u64 = temari_payload_read_sized::<1>(ctx, v29);
    let mut v31: u32 = v18 as u32;
    let mut v32: u32 = (v31 as u64
        & 131072 as u64 as u64) as u32;
    let mut v33: u32 = (v32 as u64
        | 773909975 as u64 as u64) as u32;
    let mut v34: u32 = v30 as u32;
    let mut v35: u32 = ((v34 as u64) << 1 as u64)
        as u32;
    let mut v36: u32 = (v35 as u64
        & 502 as u64 as u64) as u32;
    let mut v37: u32 = (v34 as u64
        & 255 as u64 as u64) as u32;
    let mut v38: u32 = (v37 as u64
        ^ 3805282299 as u64 as u64) as u32;
    let mut v39: u32 = (v36 as u64).wrapping_add(v38 as u64) as u32;
    let mut v40: u32 = (v39 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v41: u32 = (v39 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(2122821206 as u64 as u64) as u32;
    let mut v43: u32 = (v42 as u64
        & 2132065346 as u64 as u64) as u32;
    let mut v44: u32 = (v40 as u64).wrapping_sub(v43 as u64) as u32;
    let mut v45: u32 = (v44 as u64)
        .wrapping_add(3201185100 as u64 as u64) as u32;
    let mut v46: u32 = v0 as u32;
    let mut v47: u32 = (v45 as u64 ^ v46 as u64) as u32;
    let mut v48: u32 = (v47 as u64
        ^ 1479669825 as u64 as u64) as u32;
    let mut v49: u32 = v16 as u32;
    let mut v50: u32 = (v49 as u64)
        .wrapping_add(3645596516 as u64 as u64) as u32;
    let mut v51: u32 = (v50 as u64).wrapping_add(v48 as u64) as u32;
    let mut v52: u32 = (v51 as u64
        ^ 529514493 as u64 as u64) as u32;
    let mut v53: u32 = ((v51 as u64) << 1 as u64)
        as u32;
    let mut v54: u32 = (v53 as u64
        & 1059028986 as u64 as u64) as u32;
    let mut v55: u32 = (v54 as u64).wrapping_add(v52 as u64) as u32;
    let mut v56: u32 = (v55 as u64)
        .wrapping_add(3765452803 as u64 as u64) as u32;
    let mut v57: u32 = (v56 as u64 >> 16 as u64)
        as u32;
    let mut v58: u32 = (v57 as u64
        ^ 341050370 as u64 as u64) as u32;
    let mut v59: u32 = (v58 as u64).wrapping_add(v55 as u64) as u32;
    let mut v60: u32 = (v56 as u64 >> 15 as u64)
        as u32;
    let mut v61: u32 = (v60 as u64
        & 129018 as u64 as u64) as u32;
    let mut v62: u32 = (v59 as u64).wrapping_sub(v61 as u64) as u32;
    let mut v63: u32 = (v62 as u64)
        .wrapping_add(3424402433 as u64 as u64) as u32;
    let mut v64: u32 = (v63 as u64 >> 7 as u64)
        as u32;
    let mut v65: u32 = (v64 as u64
        & 33008638 as u64 as u64) as u32;
    let mut v66: u32 = (v63 as u64 >> 8 as u64)
        as u32;
    let mut v67: u32 = (v66 as u64
        ^ 133944831 as u64 as u64) as u32;
    let mut v68: u32 = (v67 as u64).wrapping_add(v62 as u64) as u32;
    let mut v69: u32 = (v68 as u64).wrapping_add(v65 as u64) as u32;
    let mut v70: u32 = (v69 as u64)
        .wrapping_add(3290457602 as u64 as u64) as u32;
    let mut v71: u32 = v14 as u32;
    let mut v72: u32 = (v70 as u64 ^ v71 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 1394931916 as u64 as u64) as u32;
    let mut v74: u32 = (v73 as u64)
        .wrapping_add(1582815797 as u64 as u64) as u32;
    let mut v75: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v76: u32 = (v75 as u64
        & 3165631594 as u64 as u64) as u32;
    let mut v77: u32 = (v74 as u64).wrapping_sub(v76 as u64) as u32;
    let mut v78: u32 = (v69 as u64)
        .wrapping_add(156728 as u64 as u64) as u32;
    let mut v79: u32 = (v32 as u64 & v78 as u64) as u32;
    let mut v80: u8 = ((v79 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v81: u32 = ((v69 as u64) << 1 as u64)
        as u32;
    let mut v82: u32 = (v81 as u64)
        .wrapping_add(974701788 as u64 as u64) as u32;
    let mut v83: u32 = (v82 as u64
        & 1951525042 as u64 as u64) as u32;
    let mut v84: u32 = (v69 as u64)
        .wrapping_add(2536855239 as u64 as u64) as u32;
    let mut v85: u32 = (v84 as u64).wrapping_sub(v83 as u64) as u32;
    let mut v86: u32 = (v31 as u64
        & 4294836223 as u64 as u64) as u32;
    let mut v87: u32 = (v86 as u64
        ^ 1316050820 as u64 as u64) as u32;
    let mut v88: u32 = ((v87 as u64) << 1 as u64)
        as u32;
    let mut v89: u32 = (v88 as u64
        & 253866226 as u64 as u64) as u32;
    let mut v90: u32 = (v87 as u64)
        .wrapping_add(126933113 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64).wrapping_sub(v89 as u64) as u32;
    let mut v92: u32 = (v91 as u64
        ^ 59821177 as u64 as u64) as u32;
    let mut v93: u32 = ((v92 as u64) << 1 as u64)
        as u32;
    let mut v94: u32 = (v93 as u64
        & 4054267656 as u64 as u64) as u32;
    let mut v95: u32 = (773909975 as u64 as u64)
        .wrapping_sub(v32 as u64) as u32;
    let mut v96: u32 = if v80 as i32 != 0 { v33 } else { v95 };
    let mut v97: u32 = (v92 as u64)
        .wrapping_add(2027133828 as u64 as u64) as u32;
    let mut v98: u32 = (v97 as u64).wrapping_sub(v94 as u64) as u32;
    let mut v99: u32 = (v69 as u64)
        .wrapping_add(13194532 as u64 as u64) as u32;
    let mut v100: u32 = (v99 as u64).wrapping_add(v96 as u64) as u32;
    let mut v101: u32 = ((v100 as u64) << 1 as u64)
        as u32;
    let mut v102: u32 = (v101 as u64)
        .wrapping_add(56115834 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64
        & 943107730 as u64 as u64) as u32;
    let mut v104: u32 = (v45 as u64 ^ v85 as u64) as u32;
    let mut v105: u32 = (v104 as u64
        ^ 94546552 as u64 as u64) as u32;
    let mut v106: u32 = (v50 as u64).wrapping_add(v105 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64
        ^ 2079847246 as u64 as u64) as u32;
    let mut v108: u32 = ((v106 as u64) << 1 as u64)
        as u32;
    let mut v109: u32 = (v108 as u64
        & 4159694492 as u64 as u64) as u32;
    let mut v110: u32 = (v109 as u64).wrapping_add(v107 as u64)
        as u32;
    let mut v111: u32 = (v100 as u64)
        .wrapping_add(4257708166 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64).wrapping_sub(v103 as u64)
        as u32;
    let mut v113: u32 = (v110 as u64)
        .wrapping_add(2215120050 as u64 as u64) as u32;
    let mut v114: u32 = (v113 as u64 >> 16 as u64)
        as u32;
    let mut v115: u32 = (v114 as u64
        ^ 620955152 as u64 as u64) as u32;
    let mut v116: u32 = (v115 as u64).wrapping_add(v110 as u64)
        as u32;
    let mut v117: u32 = (v113 as u64 >> 15 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        & 127966 as u64 as u64) as u32;
    let mut v119: u32 = (v116 as u64).wrapping_sub(v118 as u64)
        as u32;
    let mut v120: u32 = (v119 as u64)
        .wrapping_add(1594164898 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64 >> 8 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64
        ^ 3622829829 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64).wrapping_add(v119 as u64)
        as u32;
    let mut v124: u32 = (v120 as u64 >> 7 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 31456778 as u64 as u64) as u32;
    let mut v126: u32 = (v123 as u64).wrapping_add(v125 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64)
        .wrapping_add(969522489 as u64 as u64) as u32;
    let mut v128: u32 = (v126 as u64)
        .wrapping_add(2266302365 as u64 as u64) as u32;
    let mut v129: u32 = ((v126 as u64) << 1 as u64)
        as u32;
    let mut v130: u32 = (v129 as u64)
        .wrapping_add(655756198 as u64 as u64) as u32;
    let mut v131: u32 = (v77 as u64 ^ v128 as u64) as u32;
    let mut v132: u32 = (v131 as u64
        ^ 1582815797 as u64 as u64) as u32;
    let mut v133: u32 = (v130 as u64
        & 1075207706 as u64 as u64) as u32;
    let mut v134: u32 = ((v132 as u64) << 1 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64
        & 592429276 as u64 as u64) as u32;
    let mut v136: u32 = (v129 as u64)
        .wrapping_add(1073874962 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64
        & 4046910582 as u64 as u64) as u32;
    let mut v138: u32 = (v127 as u64).wrapping_sub(v137 as u64)
        as u32;
    let mut v139: u32 = (v126 as u64)
        .wrapping_add(4086707424 as u64 as u64) as u32;
    let mut v140: u32 = (v139 as u64).wrapping_sub(v133 as u64)
        as u32;
    let mut v141: u32 = (v138 as u64)
        .wrapping_add(1590870283 as u64 as u64) as u32;
    let mut v142: u32 = (v45 as u64 ^ v141 as u64) as u32;
    let mut v143: u32 = (v142 as u64
        ^ 1192305690 as u64 as u64) as u32;
    let mut v144: u32 = (v50 as u64).wrapping_add(v143 as u64)
        as u32;
    let mut v145: u32 = (v144 as u64
        ^ 1552899007 as u64 as u64) as u32;
    let mut v146: u32 = ((v144 as u64) << 1 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64
        & 3105798014 as u64 as u64) as u32;
    let mut v148: u32 = (v147 as u64).wrapping_add(v145 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64)
        .wrapping_add(2742068289 as u64 as u64) as u32;
    let mut v150: u32 = (v149 as u64 >> 16 as u64)
        as u32;
    let mut v151: u32 = (v150 as u64
        ^ 2149582224 as u64 as u64) as u32;
    let mut v152: u32 = (v151 as u64).wrapping_add(v148 as u64)
        as u32;
    let mut v153: u32 = (v149 as u64 >> 15 as u64)
        as u32;
    let mut v154: u32 = (v153 as u64
        & 128222 as u64 as u64) as u32;
    let mut v155: u32 = (v132 as u64)
        .wrapping_add(296214638 as u64 as u64) as u32;
    let mut v156: u32 = (v155 as u64).wrapping_sub(v135 as u64)
        as u32;
    let mut v157: u32 = (v152 as u64).wrapping_sub(v154 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64)
        .wrapping_add(592486065 as u64 as u64) as u32;
    let mut v159: u32 = (v158 as u64 >> 8 as u64)
        as u32;
    let mut v160: u32 = (v159 as u64
        ^ 2078007167 as u64 as u64) as u32;
    let mut v161: u32 = (v160 as u64).wrapping_add(v157 as u64)
        as u32;
    let mut v162: u32 = (v158 as u64 >> 7 as u64)
        as u32;
    let mut v163: u32 = (v162 as u64
        & 28819198 as u64 as u64) as u32;
    let mut v164: u32 = (v161 as u64).wrapping_add(v163 as u64)
        as u32;
    let mut v165: u32 = (v164 as u64)
        .wrapping_add(759024939 as u64 as u64) as u32;
    let mut v166: u64 = v165 as u64;
    let mut v167: u32 = (v164 as u64)
        .wrapping_add(2809446194 as u64 as u64) as u32;
    let mut v168: u32 = ((v164 as u64) << 1 as u64)
        as u32;
    let mut v169: u32 = (v168 as u64)
        .wrapping_add(3889527504 as u64 as u64) as u32;
    let mut v170: u32 = (v169 as u64
        & 3398957604 as u64 as u64) as u32;
    let mut v171: u32 = (v168 as u64)
        .wrapping_add(2160162620 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64
        & 3480702144 as u64 as u64) as u32;
    let mut v173: u32 = (v165 as u64).wrapping_sub(v172 as u64)
        as u32;
    let mut v174: u32 = (v156 as u64 ^ v167 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 296214638 as u64 as u64) as u32;
    let mut v176: u64 = v175 as u64;
    let mut v177: u32 = (v164 as u64)
        .wrapping_add(1496758906 as u64 as u64) as u32;
    let mut v178: u32 = (v177 as u64).wrapping_sub(v170 as u64)
        as u32;
    let mut v179: u32 = ((v175 as u64) << 1 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64
        & 2789863832 as u64 as u64) as u32;
    let mut v181: u64 = v20.wrapping_add(1 as u64 as u64);
    let mut v182: u32 = (0 as u64 as u64)
        .wrapping_sub(v180 as u64) as u32;
    let mut v183: u64 = v182 as u64;
    let mut v184: u32 = (v173 as u64)
        .wrapping_add(2061407443 as u64 as u64) as u32;
    let mut v185: u64 = v184 as u64;
    let mut v186: u32 = v22 as u32;
    let mut v187: u32 = (v85 as u64 ^ v186 as u64) as u32;
    let mut v188: u32 = (v187 as u64 ^ v141 as u64) as u32;
    let mut v189: u32 = (v98 as u64 ^ v112 as u64) as u32;
    let mut v190: u32 = (v189 as u64 ^ v140 as u64) as u32;
    let mut v191: u32 = (v190 as u64 ^ v178 as u64) as u32;
    let mut v192: u32 = (v191 as u64
        ^ 1811504470 as u64 as u64) as u32;
    let mut v193: u64 = v192 as u64;
    let mut v194: u32 = (v188 as u64 ^ v184 as u64) as u32;
    let mut v195: u64 = v194 as u64;
    let mut v196: u32 = (v194 as u64
        ^ 621291522 as u64 as u64) as u32;
    let mut v197: u64 = v196 as u64;
    let mut v198: u32 = (v49 as u64)
        .wrapping_add(3645596501 as u64 as u64) as u32;
    let mut v199: u8 = ((v198 < 4294967280 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v200: u32 = (if v199 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v201: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v202: u64 = temari_payload_read_sized::<8>(ctx, v201);
    let mut v203: u32 = v202 as u32;
    let mut v204: u32 = (v203 as u64).wrapping_sub(v200 as u64)
        as u32;
    let mut v205: u64 = v204 as u64;
    temari_payload_write_sized::<8>(ctx, v201, v205);
    let mut v207: u32 = (v49 as u64)
        .wrapping_add(3645596517 as u64 as u64) as u32;
    let mut v208: u8 = ((v207 < 16 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v209: u64 = v200 as u64;
    let mut v210: u32 = v208 as u32;
    let mut v211: u32 = (v203 as u64).wrapping_add(v210 as u64)
        as u32;
    let mut v212: u64 = v211 as u64;
    let mut v213: u64 = v211 as i32 as u64;
    let mut v214: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v215: u64 = v213 << 2 as u64;
    let mut v216: u64 = v214.wrapping_add(v215);
    let mut v217: u64 = temari_payload_read_sized::<4>(ctx, v216);
    let mut v218: u64 = v217 << 32 as u64;
    let mut v219: u64 = (v218 as i64 >> 32 as u64)
        as u64;
    let mut v220: u64 = p1
        .wrapping_add(3985184 as u64 as u64);
    let mut v221: u64 = v219.wrapping_add(v220);
    let mut v222: u32 = (v175 as u64).wrapping_sub(v180 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64)
        .wrapping_add(1394931916 as u64 as u64) as u32;
    let mut v224: u8 = ((v222 > 2900035379 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v225: u32 = (v222 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v226: u32 = (v223 as u64 & v225 as u64) as u32;
    let mut v227: u8 = ((v223 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v228: u8 = v223 as u8;
    let mut v229: u8 = (v228 as u64 >> 4 as u64)
        as u8;
    let mut v230: u8 = (v229 as u64 ^ v228 as u64) as u8;
    let mut v231: u8 = (v230 as u64 >> 2 as u64)
        as u8;
    let mut v232: u8 = (v231 as u64 ^ v230 as u64) as u8;
    let mut v233: u8 = (v232 as u64 >> 1 as u64)
        as u8;
    let mut v234: u8 = (v233 as u64 ^ v232 as u64) as u8;
    let mut v235: u64 = v223 as u64;
    *p0 = v185;
    *v1 = v209;
    *v2 = v220;
    *v3 = v183;
    *v4 = v221;
    *v5 = v212;
    *v6 = v7;
    *v8 = v9;
    *v10 = v195;
    *v11 = v166;
    *v12 = v176;
    *v13 = v235;
    *v15 = v181;
    *v17 = v193;
    *v19 = v181;
    *v21 = v197;
    let mut v252: u8 = ((v234 as u64) << 2 as u64)
        as u8;
    let mut v253: u8 = (v252 as u64
        & 4 as u64 as u64) as u8;
    let mut v254: u8 = v224;
    let mut v255: u8 = (v253 as u64 | v254 as u64) as u8;
    let mut v256: u8 = (v255 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v257: u64 = v256 as u64;
    let mut v258: u64 = (if v227 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v259: u32 = (v223 as u64 >> 24 as u64)
        as u32;
    let mut v260: u32 = (v259 as u64
        & 128 as u64 as u64) as u32;
    let mut v261: u64 = v260 as u64;
    let mut v262: u32 = (v226 as u64 >> 20 as u64)
        as u32;
    let mut v263: u32 = (v262 as u64
        & 2048 as u64 as u64) as u32;
    let mut v264: u64 = v263 as u64;
    let mut v265: u64 = v258 | v261;
    let mut v266: u64 = v265 | v264;
    let mut v267: u64 = v266 | v257;
    *v23 = v267;
    *v24 = 2245 as u64 as u64;
    let mut v270: u64 = v221.wrapping_sub(p1);
    return v270;
}

