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

pub(crate) unsafe fn temari_payload_block_439d8c(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v8
        .wrapping_add(18446744073709550032 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551232 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v27
        .wrapping_add(240 as u64 as u64);
    let mut v31: u64 = v29 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v30, v31);
    let mut v33: u64 = v1 & 2818566628 as u64 as u64;
    let mut v34: u64 = v33 ^ 2763964772 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v28, v34);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = (v38 as u64
        ^ 1122533547 as u64 as u64) as u32;
    let mut v40: u64 = v21.wrapping_add(v34);
    let mut v41: u32 = v40 as u32;
    let mut v42: u32 = (v39 as u64).wrapping_sub(v41 as u64) as u32;
    let mut v43: u64 = v8
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v8
        .wrapping_add(18446744073709550784 as u64 as u64);
    let mut v46: u64 = temari_payload_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 ^ v44;
    let mut v48: u32 = (v42 as u64)
        .wrapping_add(3556766962 as u64 as u64) as u32;
    let mut v49: u32 = (v48 as u64
        ^ 33380090 as u64 as u64) as u32;
    let mut v50: u64 = v49 as u64;
    temari_payload_write_sized::<8>(ctx, v45, v50);
    let mut v52: u32 = ((v48 as u64) << 1 as u64)
        as u32;
    let mut v53: u32 = (v52 as u64
        & 66760180 as u64 as u64) as u32;
    let mut v54: u32 = v47 as u32;
    let mut v55: u32 = (v54 as u64
        ^ 3911817386 as u64 as u64) as u32;
    let mut v56: u32 = (v49 as u64)
        .wrapping_add(4261587206 as u64 as u64) as u32;
    let mut v57: u32 = (v56 as u64).wrapping_add(v55 as u64) as u32;
    let mut v58: u32 = (v57 as u64).wrapping_add(v53 as u64) as u32;
    let mut v59: u32 = (v58 as u64
        ^ 2575162871 as u64 as u64) as u32;
    let mut v60: u64 = v59 as u64;
    let mut v61: u64 = v8
        .wrapping_add(18446744073709550816 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v61, v60);
    let mut v63: u32 = ((v58 as u64) << 1 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        & 855358446 as u64 as u64) as u32;
    let mut v65: u64 = v8
        .wrapping_add(18446744073709550656 as u64 as u64);
    let mut v66: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v67: u32 = v66 as u32;
    let mut v68: u32 = (v64 as u64)
        .wrapping_add(1744795339 as u64 as u64) as u32;
    let mut v69: u32 = (v68 as u64).wrapping_add(v67 as u64) as u32;
    let mut v70: u32 = (v69 as u64).wrapping_add(v59 as u64) as u32;
    let mut v71: u64 = v70 as u64;
    temari_payload_write_sized::<8>(ctx, v36, v71);
    let mut v73: u64 = v8
        .wrapping_add(18446744073709551496 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v73, v4);
    let mut v75: u32 = v4 as u32;
    let mut v76: u64 = v8
        .wrapping_add(18446744073709551352 as u64 as u64);
    let mut v77: u64 = temari_payload_read_sized::<8>(ctx, v76);
    let mut v78: u32 = v77 as u32;
    let mut v79: u32 = (v78 as u64)
        .wrapping_add(2398852924 as u64 as u64) as u32;
    let mut v80: u32 = (v70 as u64).wrapping_add(v75 as u64) as u32;
    let mut v81: u32 = (v79 as u64).wrapping_sub(v80 as u64) as u32;
    let mut v82: u64 = v8
        .wrapping_add(18446744073709550544 as u64 as u64);
    let mut v83: u64 = temari_payload_read_sized::<8>(ctx, v82);
    let mut v84: u32 = v83 as u32;
    let mut v85: u32 = (v84 as u64)
        .wrapping_add(1133512965 as u64 as u64) as u32;
    let mut v86: u32 = (v81 as u64)
        .wrapping_add(1202043173 as u64 as u64) as u32;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = v8
        .wrapping_add(18446744073709550736 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v88, v87);
    let mut v90: u32 = (v81 as u64)
        .wrapping_add(1177052259 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64 ^ v85 as u64) as u32;
    let mut v92: u32 = (v91 as u64
        ^ 3019863786 as u64 as u64) as u32;
    let mut v93: u64 = v92 as u64;
    let mut v94: u64 = v8
        .wrapping_add(18446744073709550848 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v94, v93);
    let mut v96: u32 = (v91 as u64
        & 872380138 as u64 as u64) as u32;
    let mut v97: u64 = v96 as u64;
    temari_payload_write_sized::<8>(ctx, v76, v97);
    let mut v99: u32 = ((v96 as u64) << 1 as u64)
        as u32;
    let mut v100: u32 = (v92 as u64)
        .wrapping_add(1275103510 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64).wrapping_add(v99 as u64)
        as u32;
    let mut v102: u64 = v8
        .wrapping_add(18446744073709550600 as u64 as u64);
    let mut v103: u64 = temari_payload_read_sized::<4>(ctx, v102);
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = (v101 as u64 ^ v104 as u64) as u32;
    let mut v106: u32 = (v105 as u64
        ^ 1515405627 as u64 as u64) as u32;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = v8
        .wrapping_add(18446744073709550592 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v108, v107);
    let mut v110: u32 = ((v105 as u64) << 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        & 2952509950 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64
        ^ 190396808 as u64 as u64) as u32;
    let mut v113: u64 = v112 as u64;
    let mut v114: u32 = (v106 as u64)
        .wrapping_add(2818712321 as u64 as u64) as u32;
    let mut v115: u32 = (v114 as u64).wrapping_add(v112 as u64)
        as u32;
    let mut v116: u64 = v8
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v117: u64 = temari_payload_read_sized::<4>(ctx, v116);
    let mut v118: u32 = v117 as u32;
    let mut v119: u32 = (v115 as u64 ^ v118 as u64) as u32;
    let mut v120: u32 = (v119 as u64
        ^ 2336231318 as u64 as u64) as u32;
    let mut v121: u64 = v120 as u64;
    let mut v122: u64 = v8
        .wrapping_add(18446744073709550720 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v122, v121);
    let mut v124: u32 = ((v119 as u64) << 1 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 2063526334 as u64 as u64) as u32;
    let mut v126: u32 = (v125 as u64
        ^ 1753145490 as u64 as u64) as u32;
    let mut v127: u32 = (v126 as u64).wrapping_add(v120 as u64)
        as u32;
    let mut v128: u64 = v127 as u64;
    temari_payload_write_sized::<8>(ctx, v102, v128);
    let mut v130: u64 = v8
        .wrapping_add(18446744073709551216 as u64 as u64);
    let mut v131: u64 = temari_payload_read_sized::<8>(ctx, v130);
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v23 as u32;
    let mut v134: u32 = (v133 as u64)
        .wrapping_add(3154255901 as u64 as u64) as u32;
    let mut v135: u32 = (v127 as u64).wrapping_add(v132 as u64)
        as u32;
    let mut v136: u32 = (v134 as u64).wrapping_sub(v135 as u64)
        as u32;
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = v8
        .wrapping_add(18446744073709551056 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v138, v137);
    let mut v140: u32 = v15 as u32;
    let mut v141: u64 = v8
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v142: u64 = temari_payload_read_sized::<4>(ctx, v141);
    let mut v143: u32 = v142 as u32;
    let mut v144: u32 = (v143 as u64)
        .wrapping_add(3787549946 as u64 as u64) as u32;
    let mut v145: u32 = (v136 as u64).wrapping_add(v140 as u64)
        as u32;
    let mut v146: u32 = (v144 as u64).wrapping_sub(v145 as u64)
        as u32;
    let mut v147: u64 = v146 as u64;
    temari_payload_write_sized::<4>(ctx, v141, v147);
    let mut v149: u64 = v8
        .wrapping_add(18446744073709550768 as u64 as u64);
    let mut v150: u64 = temari_payload_read_sized::<8>(ctx, v149);
    let mut v151: u32 = v150 as u32;
    let mut v152: u32 = (v151 as u64).wrapping_sub(v146 as u64)
        as u32;
    let mut v153: u32 = (v152 as u64)
        .wrapping_add(24990914 as u64 as u64) as u32;
    let mut v154: u32 = (v153 as u64
        ^ 1736398835 as u64 as u64) as u32;
    let mut v155: u64 = v154 as u64;
    let mut v156: u32 = (v153 as u64
        & 3883882483 as u64 as u64) as u32;
    let mut v157: u64 = v156 as u64;
    let mut v158: u64 = v157 << 1 as u64;
    let mut v159: u32 = v158 as u32;
    let mut v160: u64 = v8
        .wrapping_add(18446744073709551032 as u64 as u64);
    let mut v161: u64 = temari_payload_read_sized::<8>(ctx, v160);
    let mut v162: u32 = v161 as u32;
    let mut v163: u32 = (v154 as u64).wrapping_add(v159 as u64)
        as u32;
    let mut v164: u32 = (v162 as u64).wrapping_sub(v163 as u64)
        as u32;
    let mut v165: u64 = v164 as u64;
    temari_payload_write_sized::<8>(ctx, v160, v165);
    let mut v167: u64 = v8
        .wrapping_add(18446744073709551200 as u64 as u64);
    let mut v168: u64 = temari_payload_read_sized::<8>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = (v169 as u64
        ^ 744935667 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64)
        .wrapping_add(1149077773 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64).wrapping_add(v164 as u64)
        as u32;
    let mut v173: u32 = (v172 as u64
        ^ 4127192795 as u64 as u64) as u32;
    let mut v174: u64 = v173 as u64;
    temari_payload_write_sized::<8>(ctx, v167, v174);
    let mut v176: u32 = (v172 as u64
        & 4127192795 as u64 as u64) as u32;
    let mut v177: u64 = v176 as u64;
    temari_payload_write_sized::<8>(ctx, v43, v177);
    let mut v179: u64 = v8
        .wrapping_add(18446744073709551224 as u64 as u64);
    let mut v180: u64 = temari_payload_read_sized::<8>(ctx, v179);
    let mut v181: u32 = ((v176 as u64) << 1 as u64)
        as u32;
    let mut v182: u32 = v180 as u32;
    let mut v183: u32 = (v182 as u64
        ^ 1685916288 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64)
        .wrapping_add(167774501 as u64 as u64) as u32;
    let mut v185: u32 = (v184 as u64).wrapping_add(v173 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64).wrapping_add(v181 as u64)
        as u32;
    let mut v187: u32 = (v186 as u64
        ^ 696115183 as u64 as u64) as u32;
    let mut v188: u64 = v187 as u64;
    let mut v189: u64 = v8
        .wrapping_add(18446744073709550712 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v189, v188);
    let mut v191: u32 = (v186 as u64
        & 696115183 as u64 as u64) as u32;
    let mut v192: u64 = v191 as u64;
    let mut v193: u32 = v12 as u32;
    let mut v194: u32 = (v193 as u64)
        .wrapping_add(3459385602 as u64 as u64) as u32;
    let mut v195: u64 = v192 << 1 as u64;
    let mut v196: u32 = v195 as u32;
    let mut v197: u32 = (v187 as u64)
        .wrapping_add(3598852113 as u64 as u64) as u32;
    let mut v198: u32 = (v197 as u64).wrapping_add(v196 as u64)
        as u32;
    let mut v199: u32 = (v198 as u64 ^ v194 as u64) as u32;
    let mut v200: u32 = (v199 as u64
        ^ 1300068067 as u64 as u64) as u32;
    let mut v201: u64 = v200 as u64;
    temari_payload_write_sized::<8>(ctx, v149, v201);
    let mut v203: u32 = (v199 as u64
        & 3447551715 as u64 as u64) as u32;
    let mut v204: u64 = v203 as u64;
    let mut v205: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v205, v204);
    let mut v207: u64 = v8
        .wrapping_add(18446744073709551256 as u64 as u64);
    let mut v208: u64 = temari_payload_read_sized::<8>(ctx, v207);
    let mut v209: u32 = v208 as u32;
    let mut v210: u32 = (v209 as u64)
        .wrapping_add(347998 as u64 as u64) as u32;
    let mut v211: u32 = ((v203 as u64) << 1 as u64)
        as u32;
    let mut v212: u32 = (v211 as u64).wrapping_add(v200 as u64)
        as u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u64 = v8
        .wrapping_add(18446744073709550696 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v214, v213);
    let mut v216: u64 = v8
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v217: u64 = temari_payload_read_sized::<8>(ctx, v216);
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = (v218 as u64)
        .wrapping_add(2557688865 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64).wrapping_add(v212 as u64)
        as u32;
    let mut v221: u32 = (v220 as u64 ^ v210 as u64) as u32;
    let mut v222: u32 = (v221 as u64
        ^ 1241374662 as u64 as u64) as u32;
    let mut v223: u64 = v222 as u64;
    temari_payload_write_sized::<8>(ctx, v82, v223);
    let mut v225: u32 = (v221 as u64
        & 3388858310 as u64 as u64) as u32;
    let mut v226: u64 = v225 as u64;
    temari_payload_write_sized::<8>(ctx, v207, v226);
    let mut v228: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v229: u64 = temari_payload_read_sized::<8>(ctx, v228);
    let mut v230: u32 = v229 as u32;
    let mut v231: u32 = ((v225 as u64) << 1 as u64)
        as u32;
    let mut v232: u32 = (v222 as u64).wrapping_add(v231 as u64)
        as u32;
    let mut v233: u32 = (v230 as u64).wrapping_sub(v232 as u64)
        as u32;
    let mut v234: u64 = v233 as u64;
    temari_payload_write_sized::<8>(ctx, v228, v234);
    let mut v236: u64 = v8
        .wrapping_add(18446744073709550896 as u64 as u64);
    let mut v237: u64 = temari_payload_read_sized::<8>(ctx, v236);
    let mut v238: u32 = v237 as u32;
    let mut v239: u32 = (v238 as u64)
        .wrapping_add(4101805086 as u64 as u64) as u32;
    let mut v240: u32 = (v239 as u64).wrapping_add(v233 as u64)
        as u32;
    let mut v241: u64 = v240 as u64;
    let mut v242: u64 = v8
        .wrapping_add(18446744073709550344 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v242, v241);
    let mut v244: u32 = v19 as u32;
    let mut v245: u32 = (v244 as u64)
        .wrapping_add(4043777772 as u64 as u64) as u32;
    let mut v246: u32 = (v245 as u64).wrapping_add(v240 as u64)
        as u32;
    let mut v247: u64 = v8
        .wrapping_add(18446744073709551040 as u64 as u64);
    let mut v248: u64 = temari_payload_read_sized::<4>(ctx, v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = (v246 as u64 ^ v249 as u64) as u32;
    let mut v251: u32 = (v250 as u64
        ^ 2546696797 as u64 as u64) as u32;
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = v8
        .wrapping_add(18446744073709550808 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v253, v252);
    let mut v255: u32 = ((v250 as u64) << 1 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64
        & 603716590 as u64 as u64) as u32;
    let mut v257: u32 = (v256 as u64
        ^ 6880068 as u64 as u64) as u32;
    let mut v258: u64 = v8
        .wrapping_add(18446744073709551168 as u64 as u64);
    let mut v259: u64 = temari_payload_read_sized::<8>(ctx, v258);
    let mut v260: u32 = v259 as u32;
    let mut v261: u32 = (v251 as u64).wrapping_add(v257 as u64)
        as u32;
    let mut v262: u32 = (v260 as u64).wrapping_sub(v261 as u64)
        as u32;
    let mut v263: u64 = v262 as u64;
    temari_payload_write_sized::<8>(ctx, v258, v263);
    let mut v265: u64 = v8
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v266: u64 = temari_payload_read_sized::<8>(ctx, v265);
    let mut v267: u32 = v266 as u32;
    let mut v268: u32 = (v267 as u64)
        .wrapping_add(2361867526 as u64 as u64) as u32;
    let mut v269: u32 = (v268 as u64).wrapping_add(v262 as u64)
        as u32;
    let mut v270: u64 = v269 as u64;
    let mut v271: u64 = v8
        .wrapping_add(18446744073709550552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v271, v270);
    temari_payload_write_sized::<8>(ctx, v179, v21);
    let mut v274: u64 = v8
        .wrapping_add(18446744073709550968 as u64 as u64);
    let mut v275: u64 = temari_payload_read_sized::<8>(ctx, v274);
    let mut v276: u32 = v275 as u32;
    let mut v277: u32 = (v276 as u64)
        .wrapping_add(2472022632 as u64 as u64) as u32;
    let mut v278: u32 = (v277 as u64).wrapping_add(v269 as u64)
        as u32;
    let mut v279: u64 = v8
        .wrapping_add(18446744073709550640 as u64 as u64);
    let mut v280: u64 = temari_payload_read_sized::<4>(ctx, v279);
    let mut v281: u32 = v280 as u32;
    let mut v282: u32 = (v278 as u64 ^ v281 as u64) as u32;
    let mut v283: u32 = (v282 as u64
        ^ 31195082 as u64 as u64) as u32;
    let mut v284: u64 = v283 as u64;
    let mut v285: u64 = v8
        .wrapping_add(18446744073709550752 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v285, v284);
    let mut v287: u32 = ((v282 as u64) << 1 as u64)
        as u32;
    let mut v288: u32 = (v287 as u64
        & 3405446534 as u64 as u64) as u32;
    let mut v289: u32 = (v288 as u64
        ^ 3360161794 as u64 as u64) as u32;
    let mut v290: u64 = v8
        .wrapping_add(18446744073709550528 as u64 as u64);
    let mut v291: u64 = temari_payload_read_sized::<8>(ctx, v290);
    let mut v292: u32 = v291 as u32;
    let mut v293: u64 = v8
        .wrapping_add(18446744073709550648 as u64 as u64);
    let mut v294: u64 = temari_payload_read_sized::<8>(ctx, v293);
    let mut v295: u32 = v294 as u32;
    let mut v296: u32 = (v295 as u64
        ^ 1477791417 as u64 as u64) as u32;
    let mut v297: u32 = (v292 as u64)
        .wrapping_add(1955534420 as u64 as u64) as u32;
    let mut v298: u32 = (v297 as u64).wrapping_add(v296 as u64)
        as u32;
    let mut v299: u32 = (v298 as u64).wrapping_add(v283 as u64)
        as u32;
    let mut v300: u32 = (v299 as u64).wrapping_add(v289 as u64)
        as u32;
    let mut v301: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v302: u64 = v301
        .wrapping_add(4 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v302, 24990915 as u64);
    let mut v304: u32 = (v300 as u64
        ^ 2952757235 as u64 as u64) as u32;
    let mut v305: u64 = v304 as u64;
    temari_payload_write_sized::<8>(ctx, v247, v305);
    let mut v307: u32 = (v300 as u64
        & 805273587 as u64 as u64) as u32;
    let mut v308: u64 = v307 as u64;
    temari_payload_write_sized::<8>(ctx, v116, v308);
    let mut v310: u32 = ((v307 as u64) << 1 as u64)
        as u32;
    let mut v311: u32 = (v310 as u64).wrapping_add(v304 as u64)
        as u32;
    let mut v312: u64 = v311 as u64;
    let mut v313: u64 = v8
        .wrapping_add(18446744073709550448 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v313, v312);
    let mut v315: u64 = v8
        .wrapping_add(18446744073709551008 as u64 as u64);
    let mut v316: u64 = temari_payload_read_sized::<8>(ctx, v315);
    let mut v317: u32 = v316 as u32;
    let mut v318: u32 = (v317 as u64)
        .wrapping_add(1334390051 as u64 as u64) as u32;
    let mut v319: u32 = (v318 as u64).wrapping_add(v311 as u64)
        as u32;
    let mut v320: u64 = v8
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v321: u64 = temari_payload_read_sized::<4>(ctx, v320);
    let mut v322: u32 = v321 as u32;
    let mut v323: u32 = (v319 as u64 ^ v322 as u64) as u32;
    let mut v324: u32 = (v323 as u64
        ^ 1735064987 as u64 as u64) as u32;
    let mut v325: u64 = v324 as u64;
    temari_payload_write_sized::<8>(ctx, v320, v325);
    let mut v327: u32 = ((v323 as u64) << 1 as u64)
        as u32;
    let mut v328: u32 = (v327 as u64
        & 4294961622 as u64 as u64) as u32;
    let mut v329: u32 = (v328 as u64
        ^ 824836288 as u64 as u64) as u32;
    let mut v330: u64 = v329 as u64;
    temari_payload_write_sized::<8>(ctx, v279, v330);
    let mut v332: u64 = v8
        .wrapping_add(18446744073709550560 as u64 as u64);
    let mut v333: u64 = temari_payload_read_sized::<8>(ctx, v332);
    let mut v334: u32 = v333 as u32;
    let mut v335: u32 = (v334 as u64
        ^ 1002570882 as u64 as u64) as u32;
    let mut v336: u32 = (v335 as u64)
        .wrapping_add(2147480811 as u64 as u64) as u32;
    let mut v337: u32 = (v324 as u64).wrapping_add(v329 as u64)
        as u32;
    let mut v338: u32 = (v336 as u64).wrapping_sub(v337 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64
        ^ 1409253338 as u64 as u64) as u32;
    let mut v340: u64 = v339 as u64;
    temari_payload_write_sized::<8>(ctx, v293, v340);
    let mut v342: u32 = (v338 as u64
        & 3556736986 as u64 as u64) as u32;
    let mut v343: u64 = v342 as u64;
    let mut v344: u64 = v343 << 1 as u64;
    let mut v345: u32 = v344 as u32;
    let mut v346: u32 = (v339 as u64)
        .wrapping_add(2910704872 as u64 as u64) as u32;
    let mut v347: u32 = (v346 as u64).wrapping_add(v345 as u64)
        as u32;
    let mut v348: u64 = v347 as u64;
    let mut v349: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v350: u64 = v349
        .wrapping_add(236 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v350, v348);
    let mut v352: u64 = temari_payload_read_sized::<8>(ctx, v242);
    let mut v353: u64 = v19
        .wrapping_add(4068768686 as u64 as u64);
    let mut v354: u64 = v353.wrapping_add(v352);
    let mut v355: u64 = v354 & 4294967295 as u64 as u64;
    let mut v356: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v357: u64 = v356
        .wrapping_add(4 as u64 as u64);
    let mut v358: u64 = temari_payload_read_sized::<4>(ctx, v357);
    let mut v359: u64 = v358 << 2 as u64;
    let mut v360: u64 = v359
        .wrapping_add(248 as u64 as u64);
    let mut v361: u64 = v360 & 1020 as u64 as u64;
    let mut v362: u64 = v361.wrapping_add(v356);
    temari_payload_write_sized::<4>(ctx, v362, v355);
    let mut v364: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v365: u64 = v8
        .wrapping_add(18446744073709550568 as u64 as u64);
    let mut v366: u64 = temari_payload_read_sized::<4>(ctx, v365);
    let mut v367: u64 = v366 & 4294967295 as u64 as u64;
    let mut v368: u64 = v364
        .wrapping_add(376 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v368, v367);
    let mut v370: u64 = temari_payload_read_sized::<8>(ctx, v61);
    let mut v371: u32 = v370 as u32;
    let mut v372: u32 = (v68 as u64).wrapping_add(v371 as u64)
        as u32;
    let mut v373: u64 = v372 as u64;
    let mut v374: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v375: u64 = v374
        .wrapping_add(220 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v375, v373);
    let mut v377: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v378: u64 = v8
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v379: u64 = temari_payload_read_sized::<4>(ctx, v378);
    let mut v380: u64 = v379 & 4294967295 as u64 as u64;
    let mut v381: u64 = v377
        .wrapping_add(20 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v381, v380);
    let mut v383: u64 = temari_payload_read_sized::<8>(ctx, v108);
    let mut v384: u64 = v113
        .wrapping_add(2843703235 as u64 as u64);
    let mut v385: u64 = v384.wrapping_add(v383);
    let mut v386: u64 = v385 & 4294967295 as u64 as u64;
    let mut v387: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v388: u64 = v387
        .wrapping_add(332 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v388, v386);
    let mut v390: u64 = v155
        .wrapping_add(2583559375 as u64 as u64);
    let mut v391: u64 = v390.wrapping_add(v158);
    let mut v392: u64 = v391 & 4294967295 as u64 as u64;
    let mut v393: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v394: u64 = v393
        .wrapping_add(428 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v394, v392);
    let mut v396: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v397: u64 = v8
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v398: u64 = temari_payload_read_sized::<8>(ctx, v397);
    let mut v399: u64 = v396
        .wrapping_add(24 as u64 as u64);
    let mut v400: u64 = v398 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v399, v400);
    let mut v402: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v403: u64 = v8
        .wrapping_add(18446744073709550872 as u64 as u64);
    let mut v404: u64 = temari_payload_read_sized::<4>(ctx, v403);
    let mut v405: u64 = v404 & 4294967295 as u64 as u64;
    let mut v406: u64 = v402
        .wrapping_add(320 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v406, v405);
    let mut v408: u64 = temari_payload_read_sized::<8>(ctx, v313);
    let mut v409: u64 = temari_payload_read_sized::<8>(ctx, v315);
    let mut v410: u64 = v408
        .wrapping_add(1359380965 as u64 as u64);
    let mut v411: u64 = v410.wrapping_add(v409);
    let mut v412: u64 = v411 & 4294967295 as u64 as u64;
    let mut v413: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v414: u64 = v413
        .wrapping_add(52 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v414, v412);
    let mut v416: u64 = temari_payload_read_sized::<8>(ctx, v122);
    let mut v417: u32 = v416 as u32;
    let mut v418: u32 = (v126 as u64)
        .wrapping_add(1140711395 as u64 as u64) as u32;
    let mut v419: u32 = (v418 as u64).wrapping_add(v417 as u64)
        as u32;
    let mut v420: u64 = v419 as u64;
    let mut v421: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v422: u64 = v421
        .wrapping_add(264 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v422, v420);
    let mut v424: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v425: u64 = v8
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v426: u64 = temari_payload_read_sized::<4>(ctx, v425);
    let mut v427: u64 = v426 & 4294967295 as u64 as u64;
    let mut v428: u64 = v424
        .wrapping_add(360 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v428, v427);
    let mut v430: u64 = temari_payload_read_sized::<8>(ctx, v228);
    let mut v431: u64 = v430
        .wrapping_add(4101805086 as u64 as u64);
    let mut v432: u64 = v431 & 4294967295 as u64 as u64;
    let mut v433: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v434: u64 = v433
        .wrapping_add(92 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v434, v432);
    let mut v436: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v437: u64 = v436
        .wrapping_add(292 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v437, 24990987 as u64);
    let mut v439: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v440: u64 = v8
        .wrapping_add(18446744073709551016 as u64 as u64);
    let mut v441: u64 = temari_payload_read_sized::<8>(ctx, v440);
    let mut v442: u64 = v439
        .wrapping_add(132 as u64 as u64);
    let mut v443: u64 = v441 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v442, v443);
    let mut v445: u64 = temari_payload_read_sized::<8>(ctx, v274);
    let mut v446: u64 = temari_payload_read_sized::<8>(ctx, v271);
    let mut v447: u64 = v445
        .wrapping_add(2497013546 as u64 as u64);
    let mut v448: u64 = v447.wrapping_add(v446);
    let mut v449: u64 = v448 & 4294967295 as u64 as u64;
    let mut v450: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v451: u64 = v450
        .wrapping_add(276 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v451, v449);
    let mut v453: u64 = temari_payload_read_sized::<8>(ctx, v189);
    let mut v454: u64 = v195
        .wrapping_add(3623843027 as u64 as u64);
    let mut v455: u64 = v454.wrapping_add(v453);
    let mut v456: u64 = v455 & 4294967295 as u64 as u64;
    let mut v457: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v458: u64 = v457
        .wrapping_add(208 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v458, v456);
    let mut v460: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v461: u64 = v8
        .wrapping_add(18446744073709550832 as u64 as u64);
    let mut v462: u64 = temari_payload_read_sized::<4>(ctx, v461);
    let mut v463: u64 = v462 & 4294967295 as u64 as u64;
    let mut v464: u64 = v460
        .wrapping_add(188 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v464, v463);
    let mut v466: u64 = v8
        .wrapping_add(18446744073709550728 as u64 as u64);
    let mut v467: u64 = temari_payload_read_sized::<8>(ctx, v466);
    let mut v468: u64 = v467 & 2542944068 as u64 as u64;
    let mut v469: u64 = v468 ^ 2516541171 as u64 as u64;
    let mut v470: u64 = v467 << 1 as u64;
    let mut v471: u64 = v470 & 723795072 as u64 as u64;
    let mut v472: u64 = v471
        .wrapping_add(1803417039 as u64 as u64);
    let mut v473: u64 = v472.wrapping_add(v469);
    let mut v474: u64 = v473 & 4294967238 as u64 as u64;
    let mut v475: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v476: u64 = v475
        .wrapping_add(292 as u64 as u64);
    let mut v477: u64 = temari_payload_read_sized::<4>(ctx, v476);
    let mut v478: u64 = v477 << 2 as u64;
    let mut v479: u64 = v478
        .wrapping_add(248 as u64 as u64);
    let mut v480: u64 = v479 & 1020 as u64 as u64;
    let mut v481: u64 = v480.wrapping_add(v475);
    temari_payload_write_sized::<4>(ctx, v481, v474);
    let mut v483: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v484: u64 = v483
        .wrapping_add(292 as u64 as u64);
    let mut v485: u64 = temari_payload_read_sized::<4>(ctx, v484);
    let mut v486: u32 = v485 as u32;
    let mut v487: u64 = v8
        .wrapping_add(18446744073709550912 as u64 as u64);
    let mut v488: u64 = temari_payload_read_sized::<4>(ctx, v487);
    let mut v489: u64 = v488 & 4294967295 as u64 as u64;
    let mut v490: u64 = v483
        .wrapping_add(136 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v490, v489);
    let mut v492: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v493: u64 = v8
        .wrapping_add(18446744073709550688 as u64 as u64);
    let mut v494: u64 = temari_payload_read_sized::<4>(ctx, v493);
    let mut v495: u64 = v494 & 4294967295 as u64 as u64;
    let mut v496: u64 = v492
        .wrapping_add(316 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v496, v495);
    let mut v498: u64 = temari_payload_read_sized::<8>(ctx, v258);
    let mut v499: u32 = v498 as u32;
    let mut v500: u32 = (v499 as u64)
        .wrapping_add(2361867526 as u64 as u64) as u32;
    let mut v501: u64 = v500 as u64;
    let mut v502: u64 = temari_payload_read_sized::<8>(ctx, v265);
    let mut v503: u32 = v502 as u32;
    let mut v504: u32 = (v503 as u64)
        .wrapping_add(3440131025 as u64 as u64) as u32;
    let mut v505: u32 = (v504 as u64).wrapping_add(v500 as u64)
        as u32;
    let mut v506: u64 = v505 as u64;
    let mut v507: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v508: u64 = v507
        .wrapping_add(336 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v508, v506);
    let mut v510: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v511: u64 = v8
        .wrapping_add(18446744073709550944 as u64 as u64);
    let mut v512: u64 = temari_payload_read_sized::<8>(ctx, v511);
    let mut v513: u64 = v510
        .wrapping_add(344 as u64 as u64);
    let mut v514: u64 = v512 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v513, v514);
    let mut v516: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v517: u64 = v8
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v518: u64 = temari_payload_read_sized::<8>(ctx, v517);
    let mut v519: u64 = v516
        .wrapping_add(16 as u64 as u64);
    let mut v520: u64 = v518 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v519, v520);
    let mut v522: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v523: u64 = v8
        .wrapping_add(18446744073709550472 as u64 as u64);
    let mut v524: u64 = temari_payload_read_sized::<4>(ctx, v523);
    let mut v525: u64 = v524 & 4294967295 as u64 as u64;
    let mut v526: u64 = v522
        .wrapping_add(80 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v526, v525);
    let mut v528: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v529: u64 = v8
        .wrapping_add(18446744073709550312 as u64 as u64);
    let mut v530: u64 = temari_payload_read_sized::<8>(ctx, v529);
    let mut v531: u64 = v528
        .wrapping_add(60 as u64 as u64);
    let mut v532: u64 = v530 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v531, v532);
    let mut v534: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v535: u64 = v8
        .wrapping_add(18446744073709550512 as u64 as u64);
    let mut v536: u64 = temari_payload_read_sized::<4>(ctx, v535);
    let mut v537: u64 = v536 & 4294967295 as u64 as u64;
    let mut v538: u64 = v534
        .wrapping_add(76 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v538, v537);
    let mut v540: u64 = v8
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v541: u64 = temari_payload_read_sized::<8>(ctx, v540);
    let mut v542: u32 = v541 as u32;
    let mut v543: u32 = (v542 as u64)
        .wrapping_add(1290970171 as u64 as u64) as u32;
    let mut v544: u32 = (v543 as u64
        & 1752023227 as u64 as u64) as u32;
    let mut v545: u32 = ((v543 as u64) << 1 as u64)
        as u32;
    let mut v546: u32 = (v545 as u64
        & 1082327300 as u64 as u64) as u32;
    let mut v547: u32 = (v544 as u64)
        .wrapping_add(549564802 as u64 as u64) as u32;
    let mut v548: u32 = (v547 as u64).wrapping_sub(v546 as u64)
        as u32;
    let mut v549: u32 = (v486 as u64)
        .wrapping_add(4269976382 as u64 as u64) as u32;
    let mut v550: u32 = (v548 as u64 ^ v549 as u64) as u32;
    let mut v551: u32 = (v550 as u64
        ^ 2571027524 as u64 as u64) as u32;
    let mut v552: u32 = ((v550 as u64) << 1 as u64)
        as u32;
    let mut v553: u32 = (v552 as u64
        & 1946086284 as u64 as u64) as u32;
    let mut v554: u32 = (v553 as u64
        ^ 1099064068 as u64 as u64) as u32;
    let mut v555: u32 = (v551 as u64)
        .wrapping_add(1199431420 as u64 as u64) as u32;
    let mut v556: u32 = (v555 as u64).wrapping_add(v554 as u64)
        as u32;
    let mut v557: u64 = v556 as u64;
    let mut v558: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v559: u64 = v558
        .wrapping_add(292 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v559, v557);
    let mut v561: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v562: u64 = v8
        .wrapping_add(18446744073709551080 as u64 as u64);
    let mut v563: u64 = temari_payload_read_sized::<4>(ctx, v562);
    let mut v564: u64 = v563 & 4294967295 as u64 as u64;
    let mut v565: u64 = v561
        .wrapping_add(356 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v565, v564);
    let mut v567: u64 = temari_payload_read_sized::<8>(ctx, v102);
    let mut v568: u64 = temari_payload_read_sized::<8>(ctx, v130);
    let mut v569: u64 = v567
        .wrapping_add(3924466499 as u64 as u64);
    let mut v570: u64 = v569.wrapping_add(v568);
    let mut v571: u64 = v570 & 4294967295 as u64 as u64;
    let mut v572: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v573: u64 = v572
        .wrapping_add(232 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v573, v571);
    let mut v575: u64 = temari_payload_read_sized::<8>(ctx, v45);
    let mut v576: u32 = v575 as u32;
    let mut v577: u32 = (v53 as u64)
        .wrapping_add(4286578120 as u64 as u64) as u32;
    let mut v578: u32 = (v577 as u64).wrapping_add(v576 as u64)
        as u32;
    let mut v579: u64 = v578 as u64;
    let mut v580: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v581: u64 = v580
        .wrapping_add(408 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v581, v579);
    let mut v583: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v584: u64 = v8
        .wrapping_add(18446744073709551048 as u64 as u64);
    let mut v585: u64 = temari_payload_read_sized::<8>(ctx, v584);
    let mut v586: u64 = v583
        .wrapping_add(200 as u64 as u64);
    let mut v587: u64 = v585 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v586, v587);
    let mut v589: u64 = temari_payload_read_sized::<8>(ctx, v285);
    let mut v590: u32 = v589 as u32;
    let mut v591: u32 = (v289 as u64)
        .wrapping_add(2617234943 as u64 as u64) as u32;
    let mut v592: u32 = (v591 as u64).wrapping_add(v590 as u64)
        as u32;
    let mut v593: u64 = v592 as u64;
    let mut v594: u64 = temari_payload_read_sized::<8>(ctx, v290);
    let mut v595: u32 = v594 as u32;
    let mut v596: u32 = (v595 as u64)
        .wrapping_add(3658257687 as u64 as u64) as u32;
    let mut v597: u32 = (v596 as u64).wrapping_add(v592 as u64)
        as u32;
    let mut v598: u64 = v597 as u64;
    let mut v599: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v600: u64 = v599
        .wrapping_add(248 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v600, v598);
    let mut v602: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v603: u64 = v8
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v604: u64 = temari_payload_read_sized::<8>(ctx, v603);
    let mut v605: u64 = v602
        .wrapping_add(404 as u64 as u64);
    let mut v606: u64 = v604 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v605, v606);
    let mut v608: u64 = temari_payload_read_sized::<8>(ctx, v138);
    let mut v609: u64 = v608
        .wrapping_add(1433798014 as u64 as u64);
    let mut v610: u64 = v609 & 4294967295 as u64 as u64;
    let mut v611: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v612: u64 = v611
        .wrapping_add(184 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v612, v610);
    let mut v614: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v615: u64 = v8
        .wrapping_add(18446744073709550496 as u64 as u64);
    let mut v616: u64 = temari_payload_read_sized::<4>(ctx, v615);
    let mut v617: u64 = v616 & 4294967295 as u64 as u64;
    let mut v618: u64 = v614
        .wrapping_add(296 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v618, v617);
    let mut v620: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v621: u64 = v8
        .wrapping_add(18446744073709550856 as u64 as u64);
    let mut v622: u64 = temari_payload_read_sized::<4>(ctx, v621);
    let mut v623: u64 = v622 & 4294967295 as u64 as u64;
    let mut v624: u64 = v620
        .wrapping_add(252 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v624, v623);
    let mut v626: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v627: u64 = v8
        .wrapping_add(18446744073709550840 as u64 as u64);
    let mut v628: u64 = temari_payload_read_sized::<4>(ctx, v627);
    let mut v629: u64 = v628 & 4294967295 as u64 as u64;
    let mut v630: u64 = v626
        .wrapping_add(440 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v630, v629);
    let mut v632: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v633: u64 = v8
        .wrapping_add(18446744073709551392 as u64 as u64);
    let mut v634: u64 = temari_payload_read_sized::<8>(ctx, v633);
    let mut v635: u64 = v632
        .wrapping_add(288 as u64 as u64);
    let mut v636: u64 = v634 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v635, v636);
    let mut v638: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v639: u64 = v8
        .wrapping_add(18446744073709550480 as u64 as u64);
    let mut v640: u64 = temari_payload_read_sized::<4>(ctx, v639);
    let mut v641: u64 = v640 & 4294967295 as u64 as u64;
    let mut v642: u64 = v638
        .wrapping_add(308 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v642, v641);
    let mut v644: u64 = temari_payload_read_sized::<8>(ctx, v253);
    let mut v645: u32 = (v257 as u64)
        .wrapping_add(1870616267 as u64 as u64) as u32;
    let mut v646: u32 = v644 as u32;
    let mut v647: u32 = (v645 as u64).wrapping_add(v646 as u64)
        as u32;
    let mut v648: u64 = v647 as u64;
    let mut v649: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v650: u64 = v649
        .wrapping_add(328 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v650, v648);
    let mut v652: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v653: u64 = v8
        .wrapping_add(18446744073709550464 as u64 as u64);
    let mut v654: u64 = temari_payload_read_sized::<4>(ctx, v653);
    let mut v655: u64 = v654 & 4294967295 as u64 as u64;
    let mut v656: u64 = v652
        .wrapping_add(340 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v656, v655);
    let mut v658: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v659: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v660: u64 = temari_payload_read_sized::<8>(ctx, v659);
    let mut v661: u64 = v658
        .wrapping_add(312 as u64 as u64);
    let mut v662: u64 = v660 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v661, v662);
    let mut v664: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v665: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v666: u64 = temari_payload_read_sized::<4>(ctx, v665);
    let mut v667: u64 = v666 & 4294967295 as u64 as u64;
    let mut v668: u64 = v664
        .wrapping_add(156 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v668, v667);
    let mut v670: u64 = temari_payload_read_sized::<8>(ctx, v293);
    let mut v671: u64 = v670.wrapping_add(v344);
    let mut v672: u32 = v671 as u32;
    let mut v673: u64 = v8
        .wrapping_add(18446744073709550864 as u64 as u64);
    let mut v674: u64 = temari_payload_read_sized::<8>(ctx, v673);
    let mut v675: u32 = v674 as u32;
    let mut v676: u32 = (v675 as u64).wrapping_sub(v672 as u64)
        as u32;
    let mut v677: u32 = (v676 as u64)
        .wrapping_add(1042443044 as u64 as u64) as u32;
    let mut v678: u64 = v677 as u64;
    let mut v679: u32 = (v676 as u64)
        .wrapping_add(1017452130 as u64 as u64) as u32;
    let mut v680: u64 = v8
        .wrapping_add(18446744073709551072 as u64 as u64);
    let mut v681: u64 = temari_payload_read_sized::<4>(ctx, v680);
    let mut v682: u32 = v681 as u32;
    let mut v683: u32 = (v679 as u64 ^ v682 as u64) as u32;
    let mut v684: u32 = (v683 as u64
        ^ 1806436983 as u64 as u64) as u32;
    let mut v685: u32 = ((v683 as u64) << 1 as u64)
        as u32;
    let mut v686: u32 = (v685 as u64
        & 2483007364 as u64 as u64) as u32;
    let mut v687: u32 = (v686 as u64
        ^ 10988288 as u64 as u64) as u32;
    let mut v688: u32 = (v684 as u64)
        .wrapping_add(3078454528 as u64 as u64) as u32;
    let mut v689: u32 = (v688 as u64).wrapping_add(v687 as u64)
        as u32;
    let mut v690: u64 = v689 as u64;
    let mut v691: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v692: u64 = v691
        .wrapping_add(380 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v692, v690);
    let mut v694: u64 = temari_payload_read_sized::<8>(ctx, v160);
    let mut v695: u64 = v694
        .wrapping_add(1174068687 as u64 as u64);
    let mut v696: u64 = v695 & 4294967295 as u64 as u64;
    let mut v697: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v698: u64 = v697
        .wrapping_add(160 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v698, v696);
    let mut v700: u64 = temari_payload_read_sized::<8>(ctx, v207);
    let mut v701: u64 = temari_payload_read_sized::<8>(ctx, v82);
    let mut v702: u64 = v701
        .wrapping_add(3078583548 as u64 as u64);
    let mut v703: u64 = v700 << 1 as u64;
    let mut v704: u64 = v702.wrapping_add(v703);
    let mut v705: u64 = v704 & 4294967295 as u64 as u64;
    let mut v706: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v707: u64 = v706
        .wrapping_add(284 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v707, v705);
    let mut v709: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v710: u64 = v8
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v711: u64 = temari_payload_read_sized::<8>(ctx, v710);
    let mut v712: u64 = v709
        .wrapping_add(68 as u64 as u64);
    let mut v713: u64 = v711 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v712, v713);
    let mut v715: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v716: u64 = v8
        .wrapping_add(18446744073709550296 as u64 as u64);
    let mut v717: u64 = temari_payload_read_sized::<4>(ctx, v716);
    let mut v718: u64 = v717 & 4294967295 as u64 as u64;
    let mut v719: u64 = v715
        .wrapping_add(400 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v719, v718);
    let mut v721: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v722: u64 = v8
        .wrapping_add(18446744073709550368 as u64 as u64);
    let mut v723: u64 = temari_payload_read_sized::<4>(ctx, v722);
    let mut v724: u64 = v723 & 4294967295 as u64 as u64;
    let mut v725: u64 = v721
        .wrapping_add(348 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v725, v724);
    let mut v727: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v728: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v729: u64 = temari_payload_read_sized::<8>(ctx, v728);
    let mut v730: u64 = v727
        .wrapping_add(412 as u64 as u64);
    let mut v731: u64 = v729 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v730, v731);
    let mut v733: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v734: u64 = v8
        .wrapping_add(18446744073709550456 as u64 as u64);
    let mut v735: u64 = temari_payload_read_sized::<4>(ctx, v734);
    let mut v736: u64 = v735 & 4294967295 as u64 as u64;
    let mut v737: u64 = v733
        .wrapping_add(224 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v737, v736);
    let mut v739: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v740: u64 = v8
        .wrapping_add(18446744073709550360 as u64 as u64);
    let mut v741: u64 = temari_payload_read_sized::<4>(ctx, v740);
    let mut v742: u64 = v741 & 4294967295 as u64 as u64;
    let mut v743: u64 = v739
        .wrapping_add(48 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v743, v742);
    let mut v745: u64 = v8
        .wrapping_add(18446744073709550744 as u64 as u64);
    let mut v746: u64 = temari_payload_read_sized::<8>(ctx, v745);
    let mut v747: u32 = v746 as u32;
    let mut v748: u32 = (v747 as u64)
        .wrapping_add(1073779722 as u64 as u64) as u32;
    let mut v749: u32 = (v748 as u64
        | 2592445301 as u64 as u64) as u32;
    let mut v750: u32 = (v749 as u64
        ^ 3514818522 as u64 as u64) as u32;
    let mut v751: u32 = ((v749 as u64) << 1 as u64)
        as u32;
    let mut v752: u32 = (v751 as u64
        & 2734669748 as u64 as u64) as u32;
    let mut v753: u32 = (v750 as u64)
        .wrapping_add(805139688 as u64 as u64) as u32;
    let mut v754: u32 = (v753 as u64).wrapping_add(v752 as u64)
        as u32;
    let mut v755: u64 = v754 as u64;
    let mut v756: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v757: u64 = v756
        .wrapping_add(148 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v757, v755);
    let mut v759: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v760: u64 = v8
        .wrapping_add(18446744073709551208 as u64 as u64);
    let mut v761: u64 = temari_payload_read_sized::<4>(ctx, v760);
    let mut v762: u64 = v761 & 4294967295 as u64 as u64;
    let mut v763: u64 = v759
        .wrapping_add(268 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v763, v762);
    let mut v765: u32 = (v748 as u64
        | 1702521994 as u64 as u64) as u32;
    let mut v766: u32 = (v748 as u64
        | 1744568030 as u64 as u64) as u32;
    let mut v767: u32 = (v765 as u64
        & 437035877 as u64 as u64) as u32;
    let mut v768: u32 = (v767 as u64 ^ v766 as u64) as u32;
    let mut v769: u32 = ((v768 as u64) << 1 as u64)
        as u32;
    let mut v770: u32 = (v769 as u64
        ^ 2058932823 as u64 as u64) as u32;
    let mut v771: u32 = (v765 as u64)
        .wrapping_add(659606095 as u64 as u64) as u32;
    let mut v772: u32 = (v771 as u64).wrapping_add(v770 as u64)
        as u32;
    let mut v773: u32 = (v772 as u64
        ^ 659606094 as u64 as u64) as u32;
    let mut v774: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v775: u64 = v774
        .wrapping_add(148 as u64 as u64);
    let mut v776: u64 = temari_payload_read_sized::<4>(ctx, v775);
    let mut v777: u32 = v776 as u32;
    let mut v778: u32 = (v777 as u64)
        .wrapping_add(4269976382 as u64 as u64) as u32;
    let mut v779: u32 = (v778 as u64 & v773 as u64) as u32;
    let mut v780: u32 = (v779 as u64
        ^ 3825204446 as u64 as u64) as u32;
    let mut v781: u32 = (v779 as u64
        & 3825204446 as u64 as u64) as u32;
    let mut v782: u64 = v781 as u64;
    let mut v783: u32 = ((v781 as u64) << 1 as u64)
        as u32;
    let mut v784: u32 = (v780 as u64)
        .wrapping_add(494753764 as u64 as u64) as u32;
    let mut v785: u32 = (v784 as u64).wrapping_add(v783 as u64)
        as u32;
    let mut v786: u64 = v785 as u64;
    temari_payload_write_sized::<4>(ctx, v775, v786);
    let mut v788: u64 = temari_payload_read_sized::<8>(ctx, v216);
    let mut v789: u64 = temari_payload_read_sized::<8>(ctx, v214);
    let mut v790: u64 = v788
        .wrapping_add(2582679779 as u64 as u64);
    let mut v791: u64 = v790.wrapping_add(v789);
    let mut v792: u64 = v791 & 4294967295 as u64 as u64;
    let mut v793: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v794: u64 = v793
        .wrapping_add(196 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v794, v792);
    let mut v796: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v797: u64 = v8
        .wrapping_add(18446744073709550336 as u64 as u64);
    let mut v798: u64 = temari_payload_read_sized::<4>(ctx, v797);
    let mut v799: u64 = v798 & 4294967295 as u64 as u64;
    let mut v800: u64 = v796
        .wrapping_add(432 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v800, v799);
    let mut v802: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v803: u64 = v8
        .wrapping_add(18446744073709550760 as u64 as u64);
    let mut v804: u64 = temari_payload_read_sized::<4>(ctx, v803);
    let mut v805: u64 = v804 & 4294967295 as u64 as u64;
    let mut v806: u64 = v802
        .wrapping_add(96 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v806, v805);
    let mut v808: u64 = temari_payload_read_sized::<8>(ctx, v94);
    let mut v809: u64 = temari_payload_read_sized::<8>(ctx, v76);
    let mut v810: u64 = v808
        .wrapping_add(1300094424 as u64 as u64);
    let mut v811: u64 = v809 << 1 as u64;
    let mut v812: u64 = v810.wrapping_add(v811);
    let mut v813: u64 = v812 & 4294967295 as u64 as u64;
    let mut v814: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v815: u64 = v814
        .wrapping_add(176 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v815, v813);
    let mut v817: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v818: u64 = temari_payload_read_sized::<4>(ctx, v88);
    let mut v819: u64 = v818 & 4294967295 as u64 as u64;
    let mut v820: u64 = v817
        .wrapping_add(384 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v820, v819);
    let mut v822: u64 = temari_payload_read_sized::<8>(ctx, v149);
    let mut v823: u64 = temari_payload_read_sized::<8>(ctx, v205);
    let mut v824: u64 = v822
        .wrapping_add(3019890143 as u64 as u64);
    let mut v825: u64 = v823 << 1 as u64;
    let mut v826: u64 = v824.wrapping_add(v825);
    let mut v827: u64 = v826 & 4294967295 as u64 as u64;
    let mut v828: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v829: u64 = v828
        .wrapping_add(272 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v829, v827);
    let mut v831: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v832: u64 = v8
        .wrapping_add(18446744073709550624 as u64 as u64);
    let mut v833: u64 = temari_payload_read_sized::<8>(ctx, v832);
    let mut v834: u64 = v831
        .wrapping_add(108 as u64 as u64);
    let mut v835: u64 = v833 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v834, v835);
    let mut v837: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v838: u64 = v8
        .wrapping_add(18446744073709550776 as u64 as u64);
    let mut v839: u64 = temari_payload_read_sized::<4>(ctx, v838);
    let mut v840: u64 = v839 & 4294967295 as u64 as u64;
    let mut v841: u64 = v837
        .wrapping_add(396 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v841, v840);
    let mut v843: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v844: u64 = v843
        .wrapping_add(36 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v844, v501);
    let mut v846: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v847: u64 = v8
        .wrapping_add(18446744073709551240 as u64 as u64);
    let mut v848: u64 = temari_payload_read_sized::<8>(ctx, v847);
    let mut v849: u64 = v846
        .wrapping_add(216 as u64 as u64);
    let mut v850: u64 = v848 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v849, v850);
    let mut v852: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v853: u64 = v8
        .wrapping_add(18446744073709550328 as u64 as u64);
    let mut v854: u64 = temari_payload_read_sized::<4>(ctx, v853);
    let mut v855: u64 = v854 & 4294967295 as u64 as u64;
    let mut v856: u64 = v852
        .wrapping_add(436 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v856, v855);
    let mut v858: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v859: u64 = v8
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v860: u64 = temari_payload_read_sized::<8>(ctx, v859);
    let mut v861: u64 = v858
        .wrapping_add(116 as u64 as u64);
    let mut v862: u64 = v860 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v861, v862);
    let mut v864: u64 = v8
        .wrapping_add(18446744073709550880 as u64 as u64);
    let mut v865: u64 = temari_payload_read_sized::<8>(ctx, v864);
    let mut v866: u64 = v608
        .wrapping_add(30545057 as u64 as u64);
    let mut v867: u64 = v866.wrapping_add(v865);
    let mut v868: u64 = v867 & 4294967295 as u64 as u64;
    let mut v869: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v870: u64 = v869
        .wrapping_add(84 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v870, v868);
    let mut v872: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v873: u64 = v8
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v874: u64 = temari_payload_read_sized::<4>(ctx, v873);
    let mut v875: u64 = v874 & 4294967295 as u64 as u64;
    let mut v876: u64 = v872
        .wrapping_add(164 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v876, v875);
    let mut v878: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v879: u64 = v8
        .wrapping_add(18446744073709550376 as u64 as u64);
    let mut v880: u64 = temari_payload_read_sized::<4>(ctx, v879);
    let mut v881: u64 = v880 & 4294967295 as u64 as u64;
    let mut v882: u64 = v878
        .wrapping_add(372 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v882, v881);
    let mut v884: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v885: u64 = v8
        .wrapping_add(18446744073709550304 as u64 as u64);
    let mut v886: u64 = temari_payload_read_sized::<4>(ctx, v885);
    let mut v887: u64 = v886 & 4294967295 as u64 as u64;
    let mut v888: u64 = v884
        .wrapping_add(8 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v888, v887);
    let mut v890: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v891: u64 = v8
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v892: u64 = temari_payload_read_sized::<4>(ctx, v891);
    let mut v893: u64 = v892 & 4294967295 as u64 as u64;
    let mut v894: u64 = v890
        .wrapping_add(172 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v894, v893);
    let mut v896: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v897: u64 = v8
        .wrapping_add(18446744073709550520 as u64 as u64);
    let mut v898: u64 = temari_payload_read_sized::<4>(ctx, v897);
    let mut v899: u64 = v898 & 4294967295 as u64 as u64;
    let mut v900: u64 = v896
        .wrapping_add(180 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v900, v899);
    let mut v902: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v903: u64 = v8
        .wrapping_add(18446744073709550824 as u64 as u64);
    let mut v904: u64 = temari_payload_read_sized::<4>(ctx, v903);
    let mut v905: u64 = v904 & 4294967295 as u64 as u64;
    let mut v906: u64 = v902
        .wrapping_add(112 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v906, v905);
    let mut v908: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v909: u64 = v8
        .wrapping_add(18446744073709550792 as u64 as u64);
    let mut v910: u64 = temari_payload_read_sized::<4>(ctx, v909);
    let mut v911: u64 = v910 & 4294967295 as u64 as u64;
    let mut v912: u64 = v908
        .wrapping_add(88 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v912, v911);
    let mut v914: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v915: u64 = v8
        .wrapping_add(18446744073709550488 as u64 as u64);
    let mut v916: u64 = temari_payload_read_sized::<4>(ctx, v915);
    let mut v917: u64 = v916 & 4294967295 as u64 as u64;
    let mut v918: u64 = v914
        .wrapping_add(44 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v918, v917);
    let mut v920: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v921: u64 = v8
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v922: u64 = temari_payload_read_sized::<4>(ctx, v921);
    let mut v923: u64 = v922 & 4294967295 as u64 as u64;
    let mut v924: u64 = v920
        .wrapping_add(204 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v924, v923);
    let mut v926: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v927: u64 = v8
        .wrapping_add(18446744073709550888 as u64 as u64);
    let mut v928: u64 = temari_payload_read_sized::<4>(ctx, v927);
    let mut v929: u64 = v928 & 4294967295 as u64 as u64;
    let mut v930: u64 = v926
        .wrapping_add(416 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v930, v929);
    let mut v932: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v933: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v934: u64 = temari_payload_read_sized::<8>(ctx, v933);
    let mut v935: u64 = v932
        .wrapping_add(104 as u64 as u64);
    let mut v936: u64 = v934 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v935, v936);
    let mut v938: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v939: u64 = v8
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v940: u64 = temari_payload_read_sized::<4>(ctx, v939);
    let mut v941: u64 = v940 & 4294967295 as u64 as u64;
    let mut v942: u64 = v938
        .wrapping_add(32 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v942, v941);
    let mut v944: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v945: u64 = v8
        .wrapping_add(18446744073709550704 as u64 as u64);
    let mut v946: u64 = temari_payload_read_sized::<4>(ctx, v945);
    let mut v947: u64 = v946 & 4294967295 as u64 as u64;
    let mut v948: u64 = v944
        .wrapping_add(120 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v948, v947);
    let mut v950: u64 = temari_payload_read_sized::<8>(ctx, v26);
    temari_payload_write_sized::<4>(ctx, v950, v593);
    let mut v952: u64 = temari_payload_read_sized::<8>(ctx, v320);
    let mut v953: u64 = temari_payload_read_sized::<8>(ctx, v279);
    let mut v954: u64 = v952
        .wrapping_add(2172477399 as u64 as u64);
    let mut v955: u64 = v954.wrapping_add(v953);
    let mut v956: u64 = v955 & 4294967295 as u64 as u64;
    let mut v957: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v958: u64 = v957
        .wrapping_add(256 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v958, v956);
    let mut v960: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v961: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v962: u64 = temari_payload_read_sized::<8>(ctx, v961);
    let mut v963: u64 = v960
        .wrapping_add(424 as u64 as u64);
    let mut v964: u64 = v962 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v963, v964);
    let mut v966: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v967: u64 = v8
        .wrapping_add(18446744073709550960 as u64 as u64);
    let mut v968: u64 = temari_payload_read_sized::<8>(ctx, v967);
    let mut v969: u64 = v966
        .wrapping_add(128 as u64 as u64);
    let mut v970: u64 = v968 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v969, v970);
    let mut v972: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v973: u64 = v8
        .wrapping_add(18446744073709550800 as u64 as u64);
    let mut v974: u64 = temari_payload_read_sized::<4>(ctx, v973);
    let mut v975: u64 = v974 & 4294967295 as u64 as u64;
    let mut v976: u64 = v972
        .wrapping_add(364 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v976, v975);
    let mut v978: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v979: u64 = v8
        .wrapping_add(18446744073709550664 as u64 as u64);
    let mut v980: u64 = temari_payload_read_sized::<4>(ctx, v979);
    let mut v981: u64 = v980 & 4294967295 as u64 as u64;
    let mut v982: u64 = v978
        .wrapping_add(260 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v982, v981);
    let mut v984: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v985: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v986: u64 = temari_payload_read_sized::<8>(ctx, v985);
    let mut v987: u64 = v984
        .wrapping_add(388 as u64 as u64);
    let mut v988: u64 = v986 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v987, v988);
    let mut v990: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v991: u64 = v990
        .wrapping_add(152 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v991, v678);
    let mut v993: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v994: u64 = v8
        .wrapping_add(18446744073709551176 as u64 as u64);
    let mut v995: u64 = temari_payload_read_sized::<4>(ctx, v994);
    let mut v996: u64 = v995 & 4294967295 as u64 as u64;
    let mut v997: u64 = v993
        .wrapping_add(100 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v997, v996);
    let mut v999: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1000: u64 = v8
        .wrapping_add(18446744073709550928 as u64 as u64);
    let mut v1001: u64 = temari_payload_read_sized::<4>(ctx, v1000);
    let mut v1002: u64 = v1001 & 4294967295 as u64 as u64;
    let mut v1003: u64 = v999
        .wrapping_add(56 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1003, v1002);
    let mut v1005: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1006: u64 = v8
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v1007: u64 = temari_payload_read_sized::<4>(ctx, v1006);
    let mut v1008: u64 = v1007 & 4294967295 as u64 as u64;
    let mut v1009: u64 = v1005
        .wrapping_add(212 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1009, v1008);
    let mut v1011: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1012: u64 = v8
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v1013: u64 = temari_payload_read_sized::<4>(ctx, v1012);
    let mut v1014: u64 = v1013 & 4294967295 as u64 as u64;
    let mut v1015: u64 = v1011
        .wrapping_add(244 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1015, v1014);
    let mut v1017: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1018: u64 = v8
        .wrapping_add(18446744073709550920 as u64 as u64);
    let mut v1019: u64 = temari_payload_read_sized::<4>(ctx, v1018);
    let mut v1020: u64 = v1019 & 4294967295 as u64 as u64;
    let mut v1021: u64 = v1017
        .wrapping_add(304 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1021, v1020);
    let mut v1023: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1024: u64 = v8
        .wrapping_add(18446744073709550680 as u64 as u64);
    let mut v1025: u64 = temari_payload_read_sized::<4>(ctx, v1024);
    let mut v1026: u64 = v1025 & 4294967295 as u64 as u64;
    let mut v1027: u64 = v1023
        .wrapping_add(228 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1027, v1026);
    let mut v1029: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1030: u64 = v8
        .wrapping_add(18446744073709551312 as u64 as u64);
    let mut v1031: u64 = temari_payload_read_sized::<4>(ctx, v1030);
    let mut v1032: u64 = v1031 & 4294967295 as u64 as u64;
    let mut v1033: u64 = v1029
        .wrapping_add(124 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1033, v1032);
    let mut v1035: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v1036: u64 = temari_payload_read_sized::<8>(ctx, v167);
    let mut v1037: u64 = v1036
        .wrapping_add(192765415 as u64 as u64);
    let mut v1038: u64 = v1035 << 1 as u64;
    let mut v1039: u64 = v1037.wrapping_add(v1038);
    let mut v1040: u64 = v1039 & 4294967295 as u64 as u64;
    let mut v1041: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1042: u64 = v1041
        .wrapping_add(280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1042, v1040);
    let mut v1044: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1045: u64 = v8
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v1046: u64 = temari_payload_read_sized::<4>(ctx, v1045);
    let mut v1047: u64 = v1046 & 4294967295 as u64 as u64;
    let mut v1048: u64 = v1044
        .wrapping_add(192 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1048, v1047);
    let mut v1050: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1051: u64 = v8
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v1052: u64 = temari_payload_read_sized::<4>(ctx, v1051);
    let mut v1053: u64 = v1052 & 4294967295 as u64 as u64;
    let mut v1054: u64 = v1050
        .wrapping_add(140 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1054, v1053);
    let mut v1056: u64 = temari_payload_read_sized::<8>(ctx, v116);
    let mut v1057: u64 = temari_payload_read_sized::<8>(ctx, v247);
    let mut v1058: u64 = v1057
        .wrapping_add(1367200975 as u64 as u64);
    let mut v1059: u64 = v1056 << 1 as u64;
    let mut v1060: u64 = v1058.wrapping_add(v1059);
    let mut v1061: u64 = v1060 & 4294967295 as u64 as u64;
    let mut v1062: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1063: u64 = v1062
        .wrapping_add(144 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1063, v1061);
    let mut v1065: u64 = temari_payload_read_sized::<8>(ctx, v236);
    let mut v1066: u64 = v430
        .wrapping_add(932853279 as u64 as u64);
    let mut v1067: u64 = v1066.wrapping_add(v1065);
    let mut v1068: u64 = v1067 & 4294967295 as u64 as u64;
    let mut v1069: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1070: u64 = v1069
        .wrapping_add(324 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1070, v1068);
    let mut v1072: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v1073: u64 = temari_payload_read_sized::<8>(ctx, v179);
    let mut v1074: u64 = v1072
        .wrapping_add(763191248 as u64 as u64);
    let mut v1075: u64 = v1074.wrapping_add(v1073);
    let mut v1076: u64 = v1075 & 4294967295 as u64 as u64;
    let mut v1077: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1078: u64 = v1077
        .wrapping_add(12 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1078, v1076);
    let mut v1080: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1081: u64 = temari_payload_read_sized::<4>(ctx, v141);
    let mut v1082: u64 = v1081 & 4294967295 as u64 as u64;
    let mut v1083: u64 = v1080
        .wrapping_add(168 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1083, v1082);
    let mut v1085: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v1086: u64 = temari_payload_read_sized::<8>(ctx, v73);
    let mut v1087: u64 = v1085
        .wrapping_add(718582272 as u64 as u64);
    let mut v1088: u64 = v1087.wrapping_add(v1086);
    let mut v1089: u64 = v1088 & 4294967295 as u64 as u64;
    let mut v1090: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1091: u64 = v1090
        .wrapping_add(64 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1091, v1089);
    let mut v1093: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1094: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v1095: u64 = temari_payload_read_sized::<4>(ctx, v1094);
    let mut v1096: u64 = v1095 & 4294967295 as u64 as u64;
    let mut v1097: u64 = v1093
        .wrapping_add(300 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1097, v1096);
    let mut v1099: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1100: u64 = v8
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v1101: u64 = temari_payload_read_sized::<4>(ctx, v1100);
    let mut v1102: u64 = v1101 & 4294967295 as u64 as u64;
    let mut v1103: u64 = v1099
        .wrapping_add(40 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1103, v1102);
    let mut v1105: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1106: u64 = v8
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v1107: u64 = temari_payload_read_sized::<4>(ctx, v1106);
    let mut v1108: u64 = v1107 & 4294967295 as u64 as u64;
    let mut v1109: u64 = v1105
        .wrapping_add(392 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1109, v1108);
    let mut v1111: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1112: u64 = v8
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v1113: u64 = temari_payload_read_sized::<4>(ctx, v1112);
    let mut v1114: u64 = v1113 & 4294967295 as u64 as u64;
    let mut v1115: u64 = v1111
        .wrapping_add(72 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1115, v1114);
    let mut v1117: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1118: u64 = v8
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v1119: u64 = temari_payload_read_sized::<4>(ctx, v1118);
    let mut v1120: u64 = v1119 & 4294967295 as u64 as u64;
    let mut v1121: u64 = v1117
        .wrapping_add(368 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1121, v1120);
    let mut v1123: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1124: u64 = v8
        .wrapping_add(18446744073709551416 as u64 as u64);
    let mut v1125: u64 = temari_payload_read_sized::<4>(ctx, v1124);
    let mut v1126: u64 = v1125 & 4294967295 as u64 as u64;
    let mut v1127: u64 = v1123
        .wrapping_add(420 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1127, v1126);
    let mut v1129: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1130: u64 = v8
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v1131: u64 = temari_payload_read_sized::<4>(ctx, v1130);
    let mut v1132: u64 = v1131 & 4294967295 as u64 as u64;
    let mut v1133: u64 = v1129
        .wrapping_add(352 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1133, v1132);
    let mut v1135: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v1136: u32 = v1135 as u32;
    let mut v1137: u32 = (v372 as u64)
        .wrapping_add(1896114372 as u64 as u64) as u32;
    let mut v1138: u32 = (v1137 as u64).wrapping_add(v1136 as u64)
        as u32;
    let mut v1139: u64 = v1138 as u64;
    let mut v1140: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v1141: u64 = v1140
        .wrapping_add(28 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1141, v1139);
    let mut v1143: u64 = v8
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v1144: u64 = temari_payload_read_sized::<8>(ctx, v1143);
    let mut v1145: u64 = v1144
        .wrapping_add(3 as u64 as u64);
    let mut v1146: u64 = v1145 & 4294967295 as u64 as u64;
    let mut v1147: u64 = v1144 << 32 as u64;
    let mut v1148: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v1149: u64 = (v1147 as i64 >> 30 as u64)
        as u64;
    let mut v1150: u64 = v1149.wrapping_add(v1148);
    let mut v1151: u64 = temari_payload_read_sized::<4>(ctx, v1150);
    let mut v1152: u64 = v1151 << 32 as u64;
    let mut v1153: u64 = (v1152 as i64 >> 32 as u64)
        as u64;
    let mut v1154: u64 = p1
        .wrapping_add(4431244 as u64 as u64);
    let mut v1155: u64 = v1153.wrapping_add(v1154);
    let mut v1156: u8 = ((v1155 < v1154) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v1157: u64 = (18446744073705120371 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v1158: u64 = v1157 ^ v1153;
    let mut v1159: u64 = v1155 ^ v1154;
    let mut v1160: u64 = v1159 & v1158;
    let mut v1161: u8 = ((v1155 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1162: u8 = v1155 as u8;
    let mut v1163: u8 = (v1162 as u64 >> 4 as u64)
        as u8;
    let mut v1164: u8 = (v1163 as u64 ^ v1162 as u64) as u8;
    let mut v1165: u8 = (v1164 as u64 >> 2 as u64)
        as u8;
    let mut v1166: u8 = (v1165 as u64 ^ v1164 as u64) as u8;
    let mut v1167: u8 = (v1166 as u64 >> 1 as u64)
        as u8;
    let mut v1168: u8 = (v1167 as u64 ^ v1166 as u64) as u8;
    let mut v1169: u32 = (v770 as u64
        & 3042930433 as u64 as u64) as u32;
    let mut v1170: u64 = v1169 as u64;
    let mut v1171: u64 = v8
        .wrapping_add(18446744073709549448 as u64 as u64);
    let mut v1172: u64 = temari_payload_read_sized::<8>(ctx, v1171);
    let mut v1173: u64 = v1155.wrapping_sub(p1);
    *p0 = v1153;
    *v0 = v756;
    *v2 = v1146;
    *v3 = v1155;
    *v5 = v828;
    *v6 = v1170;
    *v7 = v8;
    *v9 = v10;
    *v11 = v1172;
    *v13 = 145343976 as u64 as u64;
    *v14 = v782;
    *v16 = v1148;
    *v17 = v373;
    *v18 = v355;
    *v20 = v430;
    *v22 = v192;
    let mut v1190: u8 = ((v1168 as u64) << 2 as u64)
        as u8;
    let mut v1191: u8 = (v1190 as u64
        & 4 as u64 as u64) as u8;
    let mut v1192: u8 = v1156;
    let mut v1193: u8 = (v1191 as u64 | v1192 as u64) as u8;
    let mut v1194: u8 = (v1193 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v1195: u64 = v1194 as u64;
    let mut v1196: u64 = (if v1161 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1197: u64 = v1155 >> 56 as u64;
    let mut v1198: u64 = v1197 & 128 as u64 as u64;
    let mut v1199: u64 = v1160 >> 52 as u64;
    let mut v1200: u64 = v1199 & 2048 as u64 as u64;
    let mut v1201: u64 = v1198 | v1196;
    let mut v1202: u64 = v1201 | v1200;
    let mut v1203: u64 = v1202 | v1195;
    *v24 = v1203;
    *v25 = 2245 as u64 as u64;
    return v1173;
}
pub(crate) unsafe fn temari_payload_block_43ac5b(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: u64 = v1 & 255 as u64 as u64;
    let mut v3: u8 = ((v2 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: u64 = v2 ^ 1 as u64 as u64;
    let mut v7: u64 = v6.wrapping_mul(6 as u64 as u64);
    let mut v8: u64 = v1 << 1 as u64;
    let mut v9: u64 = v8 & 510 as u64 as u64;
    let mut v10: u64 = v9.wrapping_add(v5);
    let mut v11: u64 = v10.wrapping_add(v7);
    let mut v12: u64 = v11 & 4294967295 as u64 as u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v34: u64 = *v33;
    let mut v35: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v36: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v37: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v38: u64 = *v37;
    let mut v39: u64 = (if v3 as i32 != 0 {
        244853250 as u64
    } else {
        244853270 as u64
    }) as u64;
    let mut v40: u64 = v2.wrapping_add(v5);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v24.wrapping_add(v42);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(4435035 as u64 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073705116580 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v51: u64 = v50 ^ v46;
    let mut v52: u64 = v48 ^ v47;
    let mut v53: u64 = v52 & v51;
    let mut v54: u8 = ((v48 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = v48 as u8;
    let mut v56: u8 = (v55 as u64 >> 4 as u64) as u8;
    let mut v57: u8 = (v56 as u64 ^ v55 as u64) as u8;
    let mut v58: u8 = (v57 as u64 >> 2 as u64) as u8;
    let mut v59: u8 = (v58 as u64 ^ v57 as u64) as u8;
    let mut v60: u8 = (v59 as u64 >> 1 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    *p0 = 244853250 as u64 as u64;
    *v37 = v38;
    *v4 = v46;
    *v36 = v12;
    *v35 = v48;
    *v0 = v39;
    *v33 = v34;
    *v31 = v32;
    *v29 = v30;
    *v27 = v28;
    *v25 = v26;
    *v23 = v24;
    *v21 = v22;
    *v19 = v20;
    *v17 = v18;
    *v15 = v16;
    let mut v78: u8 = ((v61 as u64) << 2 as u64)
        as u8;
    let mut v79: u8 = (v78 as u64 & 4 as u64 as u64)
        as u8;
    let mut v80: u8 = v49;
    let mut v81: u8 = (v79 as u64 | v80 as u64) as u8;
    let mut v82: u8 = (v81 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u64 = v48 >> 56 as u64;
    let mut v86: u64 = v85 & 128 as u64 as u64;
    let mut v87: u64 = v53 >> 52 as u64;
    let mut v88: u64 = v87 & 2048 as u64 as u64;
    let mut v89: u64 = v86 | v84;
    let mut v90: u64 = v89 | v88;
    let mut v91: u64 = v90 | v83;
    *v14 = v91;
    *v13 = 2245 as u64 as u64;
    let mut v94: u64 = v48.wrapping_sub(p1);
    return v94;
}
pub(crate) unsafe fn temari_payload_block_43ac96(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v4: u64 = *v3;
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
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v8
        .wrapping_add(18446744073709539560 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30
        .wrapping_add(18343163847945696832 as u64 as u64);
    let mut v32: u8 = ((v31 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v8
        .wrapping_add(18446744073709531032 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v33, v12);
    let mut v35: u32 = (if v32 as i32 != 0 {
        13 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = (if v32 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v38: u64 = v37.wrapping_add(v4);
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = (v35 as u64).wrapping_add(v39 as u64) as u32;
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v32 as u64;
    let mut v43: u64 = v4.wrapping_add(v42);
    let mut v44: u64 = v43 << 32 as u64;
    let mut v45: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v46: u64 = v45.wrapping_add(v18);
    let mut v47: u64 = temari_payload_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 32 as u64)
        as u64;
    let mut v50: u64 = p1
        .wrapping_add(4435094 as u64 as u64);
    let mut v51: u64 = v49.wrapping_add(v50);
    let mut v52: u8 = ((v51 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u64 = (18446744073705116521 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v54: u64 = v53 ^ v49;
    let mut v55: u64 = v51 ^ v50;
    let mut v56: u64 = v55 & v54;
    let mut v57: u8 = ((v51 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u8 = v51 as u8;
    let mut v59: u8 = (v58 as u64 >> 4 as u64) as u8;
    let mut v60: u8 = (v59 as u64 ^ v58 as u64) as u8;
    let mut v61: u8 = (v60 as u64 >> 2 as u64) as u8;
    let mut v62: u8 = (v61 as u64 ^ v60 as u64) as u8;
    let mut v63: u8 = (v62 as u64 >> 1 as u64) as u8;
    let mut v64: u8 = (v63 as u64 ^ v62 as u64) as u8;
    *p0 = v0;
    *v1 = v36;
    *v2 = v41;
    *v3 = v49;
    *v5 = v31;
    *v6 = v51;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v81: u8 = ((v64 as u64) << 2 as u64)
        as u8;
    let mut v82: u8 = (v81 as u64 & 4 as u64 as u64)
        as u8;
    let mut v83: u8 = v52;
    let mut v84: u8 = (v82 as u64 | v83 as u64) as u8;
    let mut v85: u8 = (v84 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = v51 >> 56 as u64;
    let mut v89: u64 = v88 & 128 as u64 as u64;
    let mut v90: u64 = v56 >> 52 as u64;
    let mut v91: u64 = v90 & 2048 as u64 as u64;
    let mut v92: u64 = v89 | v87;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 | v86;
    *v27 = v94;
    *v28 = 2245 as u64 as u64;
    let mut v97: u64 = v51.wrapping_sub(p1);
    return v97;
}
pub(crate) unsafe fn temari_payload_block_43acdb(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v4: u64 = *v3;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
        .wrapping_add(18446744073709550008 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v7);
    let mut v32: u8 = ((v14 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u8 = ((v32 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v34: u32 = v33 as u32;
    let mut v35: u64 = v32 as u64;
    let mut v36: u32 = (if v32 as i32 != 0 {
        11 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v37: u64 = v36 as u64;
    let mut v38: u32 = (if v32 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u32;
    let mut v39: u32 = v4 as u32;
    let mut v40: u32 = (v34 as u64).wrapping_add(v39 as u64) as u32;
    let mut v41: u32 = (v40 as u64).wrapping_add(v38 as u64) as u32;
    let mut v42: u32 = (v41 as u64).wrapping_add(v36 as u64) as u32;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v4.wrapping_add(v35);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 30 as u64)
        as u64;
    let mut v47: u64 = v46.wrapping_add(v19);
    let mut v48: u64 = temari_payload_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(4435163 as u64 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v51) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073705116452 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v51;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    *p0 = v0;
    *v1 = v2;
    *v3 = v43;
    *v5 = v52;
    *v6 = v35;
    *v8 = v37;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v43;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v82: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v83: u8 = (v82 as u64 & 4 as u64 as u64)
        as u8;
    let mut v84: u8 = v53;
    let mut v85: u8 = (v83 as u64 | v84 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v52 >> 56 as u64;
    let mut v90: u64 = v89 & 128 as u64 as u64;
    let mut v91: u64 = v57 >> 52 as u64;
    let mut v92: u64 = v91 & 2048 as u64 as u64;
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v28 = v95;
    *v29 = 2245 as u64 as u64;
    let mut v98: u64 = v52.wrapping_sub(p1);
    return v98;
}

