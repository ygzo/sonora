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

pub(crate) unsafe fn temari_payload_block_3d2330(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v27: u64 = v21 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v26, v27);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v29, v23);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v33: u32 = v32 as u32;
    let mut v34: u8 = ((v33 < 2051350543 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v35: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v36: u64 = v34 as u64;
    temari_payload_write_sized::<4>(ctx, v35, v36);
    let mut v38: u32 = v23 as u32;
    let mut v39: u8 = ((v38 < 1734542545 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u64 = if v39 as i32 != 0 {
        v19
    } else {
        0 as u64
    };
    let mut v41: u64 = v23 & 4294967295 as u64 as u64;
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v42 << 3 as u64;
    let mut v46: u64 = v45
        .wrapping_add(18446744059833211256 as u64 as u64);
    let mut v47: u64 = v46.wrapping_add(v44);
    let mut v48: u64 = temari_payload_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48 ^ v1;
    let mut v50: u64 = v49.wrapping_mul(v6);
    let mut v51: u64 = v49
        .wrapping_mul(14967408497331144510 as u64 as u64);
    let mut v52: u64 = v51
        & 9230766615219710940 as u64 as u64;
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53
        .wrapping_add(4615383307609855470 as u64 as u64);
    let mut v55: u64 = v12 ^ v54;
    let mut v56: u64 = v55
        ^ 5783283178808768761 as u64 as u64;
    let mut v57: u64 = v42
        .wrapping_add(18446744071975009071 as u64 as u64);
    let mut v58: u64 = v57.wrapping_add(v56);
    let mut v59: u64 = v58
        ^ 9043050263599617979 as u64 as u64;
    let mut v60: u64 = v58 << 1 as u64;
    let mut v61: u64 = v60
        & 18086100527199235958 as u64 as u64;
    let mut v62: u64 = v61.wrapping_add(v59);
    let mut v63: u64 = v62
        .wrapping_add(9403693810109933637 as u64 as u64);
    let mut v64: u64 = v63 >> 32 as u64;
    let mut v65: u64 = v63 >> 31 as u64;
    let mut v66: u64 = v64
        ^ 18297538694383793135 as u64 as u64;
    let mut v67: u64 = v65 & 4251707358 as u64 as u64;
    let mut v68: u64 = v66.wrapping_add(v62);
    let mut v69: u64 = v68.wrapping_add(v67);
    let mut v70: u64 = v69
        .wrapping_add(9552899189435692118 as u64 as u64);
    let mut v71: u64 = v70 >> 16 as u64;
    let mut v72: u64 = v70 >> 15 as u64;
    let mut v73: u64 = v71
        ^ 4617215554342682627 as u64 as u64;
    let mut v74: u64 = v72
        & 199927237836792 as u64 as u64;
    let mut v75: u64 = v73.wrapping_add(v69);
    let mut v76: u64 = v75.wrapping_sub(v74);
    let mut v77: u64 = v76
        .wrapping_add(4935683635093009491 as u64 as u64);
    let mut v78: u64 = v77 >> 8 as u64;
    let mut v79: u64 = v77 >> 7 as u64;
    let mut v80: u64 = v78
        ^ 18152528368539533102 as u64 as u64;
    let mut v81: u64 = v79
        & 132144530039242332 as u64 as u64;
    let mut v82: u64 = v76
        .wrapping_add(6905754893197436343 as u64 as u64);
    let mut v83: u64 = v82.wrapping_add(v80);
    let mut v84: u64 = v83.wrapping_add(v81);
    let mut v85: u64 = v84 << 1 as u64;
    let mut v86: u64 = v85
        .wrapping_add(15095032967840734940 as u64 as u64);
    let mut v87: u64 = v86
        & 16730690937085928074 as u64 as u64;
    let mut v88: u64 = v84.wrapping_sub(v87);
    let mut v89: u64 = v88
        .wrapping_add(6689489915608555699 as u64 as u64);
    let mut v90: u64 = v89 ^ v17;
    let mut v91: u32 = v90 as u32;
    let mut v92: u64 = v89 >> 2 as u64;
    let mut v93: u64 = v92 & 803419021 as u64 as u64;
    let mut v94: u64 = v93 ^ 589443468 as u64 as u64;
    let mut v95: u64 = v94 << 1 as u64;
    let mut v96: u64 = v95 & 1120166418 as u64 as u64;
    let mut v97: u64 = v89
        ^ 8365345468542964037 as u64 as u64;
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = ((v98 as u64) << 1 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64)
        .wrapping_add(2755482008 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64
        & 2876626892 as u64 as u64) as u32;
    let mut v102: u32 = (v98 as u64).wrapping_sub(v101 as u64)
        as u32;
    let mut v103: u64 = v97 << 1 as u64;
    let mut v104: u64 = v103
        .wrapping_add(2729718774595494704 as u64 as u64);
    let mut v105: u32 = (v102 as u64)
        .wrapping_add(2816054450 as u64 as u64) as u32;
    let mut v106: u64 = v104
        & 3465284929436376250 as u64 as u64;
    let mut v107: u64 = v97.wrapping_sub(v106);
    let mut v108: u64 = v107
        .wrapping_add(16932559907298099189 as u64 as u64);
    let mut v109: u64 = v94
        .wrapping_add(560921945 as u64 as u64);
    let mut v110: u64 = v109.wrapping_sub(v96);
    let mut v111: u64 = v54 ^ v108;
    let mut v112: u64 = v111
        ^ 6342958947591437235 as u64 as u64;
    let mut v113: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v113, v108);
    let mut v115: u64 = v57.wrapping_add(v112);
    let mut v116: u64 = v110 & 4294967295 as u64 as u64;
    let mut v117: u64 = v116 ^ 657125462 as u64 as u64;
    let mut v118: u64 = v115
        ^ 17072967988627046395 as u64 as u64;
    let mut v119: u64 = v115 << 1 as u64;
    let mut v120: u64 = v119
        & 15699191903544541174 as u64 as u64;
    let mut v121: u64 = v120.wrapping_add(v118);
    let mut v122: u64 = v117 << 1 as u64;
    let mut v123: u64 = v121
        .wrapping_add(1373776085082505221 as u64 as u64);
    let mut v124: u64 = v123 >> 32 as u64;
    let mut v125: u64 = v124 << 1 as u64;
    let mut v126: u64 = v125 & 7851605492 as u64 as u64;
    let mut v127: u32 = (v105 as u64 >> 2 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v129: u64 = v122 & 1108301512 as u64 as u64;
    let mut v130: u32 = (v128 as u64
        ^ 260190728 as u64 as u64) as u32;
    let mut v131: u64 = v124
        ^ 18439404966368968442 as u64 as u64;
    let mut v132: u64 = v131.wrapping_add(v121);
    let mut v133: u32 = v108 as u32;
    let mut v134: u32 = (v133 as u64 >> 2 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v136: u32 = (v135 as u64
        ^ 652288260 as u64 as u64) as u32;
    let mut v137: u64 = v117.wrapping_sub(v129);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = (v138 as u64)
        .wrapping_add(554150756 as u64 as u64) as u32;
    let mut v140: u32 = ((v136 as u64) << 1 as u64)
        as u32;
    let mut v141: u32 = (v140 as u64
        & 8791560 as u64 as u64) as u32;
    let mut v142: u32 = (v136 as u64)
        .wrapping_add(3226935142 as u64 as u64) as u32;
    let mut v143: u32 = (v142 as u64).wrapping_sub(v141 as u64)
        as u32;
    let mut v144: u32 = ((v130 as u64) << 1 as u64)
        as u32;
    let mut v145: u32 = (v144 as u64
        & 63176712 as u64 as u64) as u32;
    let mut v146: u32 = (v130 as u64)
        .wrapping_add(3253092470 as u64 as u64) as u32;
    let mut v147: u32 = (v146 as u64).wrapping_sub(v145 as u64)
        as u32;
    let mut v148: u64 = v132.wrapping_add(v126);
    let mut v149: u64 = v148
        .wrapping_add(1381115192423088395 as u64 as u64);
    let mut v150: u64 = v149 >> 16 as u64;
    let mut v151: u64 = v149 >> 15 as u64;
    let mut v152: u64 = v150
        ^ 2550877311993856 as u64 as u64;
    let mut v153: u64 = v151
        & 527744910225406 as u64 as u64;
    let mut v154: u64 = v152.wrapping_add(v148);
    let mut v155: u32 = (v143 as u64
        ^ 4109770710 as u64 as u64) as u32;
    let mut v156: u64 = v154.wrapping_sub(v153);
    let mut v157: u64 = v156
        .wrapping_add(1378564315111094539 as u64 as u64);
    let mut v158: u64 = v157 >> 8 as u64;
    let mut v159: u64 = v157 >> 7 as u64;
    let mut v160: u32 = (v147 as u64
        ^ 3381019700 as u64 as u64) as u32;
    let mut v161: u64 = v158
        ^ 18266078834110231679 as u64 as u64;
    let mut v162: u32 = ((v160 as u64) << 1 as u64)
        as u32;
    let mut v163: u64 = v159
        & 71015085028927742 as u64 as u64;
    let mut v164: u32 = (v162 as u64
        & 405446398 as u64 as u64) as u32;
    let mut v165: u32 = ((v155 as u64) << 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        & 1015065370 as u64 as u64) as u32;
    let mut v167: u64 = v156
        .wrapping_add(1738853824001307820 as u64 as u64);
    let mut v168: u64 = v167.wrapping_add(v161);
    let mut v169: u64 = v168.wrapping_add(v163);
    let mut v170: u32 = (v155 as u64).wrapping_sub(v166 as u64)
        as u32;
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v172, v171);
    let mut v174: u64 = v169 << 1 as u64;
    let mut v175: u64 = v174
        .wrapping_add(18087495535127764928 as u64 as u64);
    let mut v176: u64 = v175
        & 17633343568283632052 as u64 as u64;
    let mut v177: u64 = v169.wrapping_sub(v176);
    let mut v178: u64 = v177
        .wrapping_add(8637047514850922682 as u64 as u64);
    let mut v179: u32 = v178 as u32;
    let mut v180: u32 = (v179 as u64 >> 2 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v182: u32 = (v160 as u64)
        .wrapping_add(202755967 as u64 as u64) as u32;
    let mut v183: u32 = (v182 as u64).wrapping_sub(v164 as u64)
        as u32;
    let mut v184: u32 = (v181 as u64
        ^ 266416897 as u64 as u64) as u32;
    let mut v185: u32 = ((v184 as u64) << 1 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64
        & 1124221210 as u64 as u64) as u32;
    let mut v187: u32 = (v184 as u64)
        .wrapping_add(2978327791 as u64 as u64) as u32;
    let mut v188: u32 = (v187 as u64).wrapping_sub(v186 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64
        ^ 2962636012 as u64 as u64) as u32;
    let mut v190: u32 = ((v189 as u64) << 1 as u64)
        as u32;
    let mut v191: u32 = (v190 as u64
        & 137381910 as u64 as u64) as u32;
    let mut v192: u32 = (v189 as u64)
        .wrapping_add(2216174603 as u64 as u64) as u32;
    let mut v193: u32 = (v192 as u64).wrapping_sub(v191 as u64)
        as u32;
    let mut v194: u64 = v178
        ^ 8816671784141816026 as u64 as u64;
    let mut v195: u64 = v194 << 1 as u64;
    let mut v196: u64 = v195
        .wrapping_add(2729718774595494704 as u64 as u64);
    let mut v197: u64 = v196
        & 4566325889132928228 as u64 as u64;
    let mut v198: u32 = v194 as u32;
    let mut v199: u64 = v194.wrapping_sub(v197);
    let mut v200: u64 = v199
        .wrapping_add(17483080387146375178 as u64 as u64);
    let mut v201: u64 = v54 ^ v200;
    let mut v202: u64 = v201
        ^ 6891156364192799644 as u64 as u64;
    let mut v203: u64 = v57.wrapping_add(v202);
    let mut v204: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64)
        .wrapping_add(2755482008 as u64 as u64) as u32;
    let mut v206: u32 = (v205 as u64
        & 4060205916 as u64 as u64) as u32;
    let mut v207: u32 = (v198 as u64).wrapping_sub(v206 as u64)
        as u32;
    let mut v208: u64 = v203
        ^ 916288996666961399 as u64 as u64;
    let mut v209: u64 = v203 << 1 as u64;
    let mut v210: u64 = v209
        & 1832577993333922798 as u64 as u64;
    let mut v211: u64 = v210.wrapping_add(v208);
    let mut v212: u64 = v211
        .wrapping_add(17530455077042590217 as u64 as u64);
    let mut v213: u64 = v212 >> 32 as u64;
    let mut v214: u64 = v212 >> 31 as u64;
    let mut v215: u64 = v213
        ^ 18433209632237640694 as u64 as u64;
    let mut v216: u64 = v215.wrapping_add(v211);
    let mut v217: u64 = v214 & 2410330092 as u64 as u64;
    let mut v218: u64 = v216.wrapping_add(v217);
    let mut v219: u64 = v218
        .wrapping_add(17543989518514501139 as u64 as u64);
    let mut v220: u64 = v219 >> 16 as u64;
    let mut v221: u64 = v219 >> 15 as u64;
    let mut v222: u64 = v220
        ^ 1156492882123850571 as u64 as u64;
    let mut v223: u64 = v221
        & 175594360469864 as u64 as u64;
    let mut v224: u64 = v218
        .wrapping_add(16387496636390650568 as u64 as u64);
    let mut v225: u64 = v224.wrapping_add(v222);
    let mut v226: u64 = v225.wrapping_sub(v223);
    let mut v227: u64 = v226 << 1 as u64;
    let mut v228: u64 = v227
        & 16069226561064057324 as u64 as u64;
    let mut v229: u64 = v226.wrapping_sub(v228);
    let mut v230: u32 = v200 as u32;
    let mut v231: u32 = (v230 as u64 >> 2 as u64)
        as u32;
    let mut v232: u32 = (v231 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v233: u32 = (v232 as u64
        ^ 222364552 as u64 as u64) as u32;
    let mut v234: u32 = ((v233 as u64) << 1 as u64)
        as u32;
    let mut v235: u32 = (v234 as u64
        & 1518600714 as u64 as u64) as u32;
    let mut v236: u32 = (v233 as u64)
        .wrapping_add(2906784119 as u64 as u64) as u32;
    let mut v237: u32 = (v236 as u64).wrapping_sub(v235 as u64)
        as u32;
    let mut v238: u32 = (v207 as u64)
        .wrapping_add(1260360314 as u64 as u64) as u32;
    let mut v239: u64 = v238 as u64;
    let mut v240: u32 = (v238 as u64 >> 2 as u64)
        as u32;
    let mut v241: u32 = (v240 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v242: u32 = (v241 as u64
        ^ 98771332 as u64 as u64) as u32;
    let mut v243: u32 = ((v242 as u64) << 1 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64
        & 381822722 as u64 as u64) as u32;
    let mut v245: u32 = (v242 as u64)
        .wrapping_add(1534677907 as u64 as u64) as u32;
    let mut v246: u32 = (v245 as u64).wrapping_sub(v244 as u64)
        as u32;
    let mut v247: u64 = v229
        .wrapping_add(8034613280532028662 as u64 as u64);
    let mut v248: u64 = v247 >> 8 as u64;
    let mut v249: u64 = v247
        ^ 36220342322027766 as u64 as u64;
    let mut v250: u64 = v247 ^ v248;
    let mut v251: u64 = v250
        ^ 8065716703719515050 as u64 as u64;
    let mut v252: u64 = v248
        ^ 31385208127078236 as u64 as u64;
    let mut v253: u64 = v252 & v249;
    let mut v254: u32 = (v246 as u64
        ^ 174866455 as u64 as u64) as u32;
    let mut v255: u32 = ((v254 as u64) << 1 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64
        & 2526633750 as u64 as u64) as u32;
    let mut v257: u64 = v253 << 1 as u64;
    let mut v258: u64 = v257
        & 132304984890553652 as u64 as u64;
    let mut v259: u64 = v253.wrapping_sub(v258);
    let mut v260: u64 = v259 << 1 as u64;
    let mut v261: u64 = v260
        .wrapping_add(8490985893290194228 as u64 as u64);
    let mut v262: u64 = v261
        ^ 1309946511653458543 as u64 as u64;
    let mut v263: u64 = v262.wrapping_add(v251);
    let mut v264: u64 = v261 << 1 as u64;
    let mut v265: u64 = v264
        & 14985639315951832756 as u64 as u64;
    let mut v266: u64 = v265
        ^ 14673859039612652064 as u64 as u64;
    let mut v267: u64 = v263.wrapping_add(v266);
    let mut v268: u64 = v267 << 1 as u64;
    let mut v269: u64 = v268
        .wrapping_add(3461104757757718858 as u64 as u64);
    let mut v270: u64 = v269
        & 6027293622890788658 as u64 as u64;
    let mut v271: u64 = v267
        .wrapping_add(13967571227179029566 as u64 as u64);
    let mut v272: u64 = v271.wrapping_sub(v270);
    let mut v273: u32 = (v237 as u64
        ^ 3166833015 as u64 as u64) as u32;
    let mut v274: u32 = ((v273 as u64) << 1 as u64)
        as u32;
    let mut v275: u32 = (v274 as u64
        & 3925828956 as u64 as u64) as u32;
    let mut v276: u32 = (v273 as u64)
        .wrapping_add(1962914478 as u64 as u64) as u32;
    let mut v277: u32 = (v276 as u64).wrapping_sub(v275 as u64)
        as u32;
    let mut v278: u32 = v272 as u32;
    let mut v279: u32 = (v278 as u64 >> 2 as u64)
        as u32;
    let mut v280: u32 = (v279 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v281: u32 = (v280 as u64
        ^ 549589256 as u64 as u64) as u32;
    let mut v282: u32 = ((v281 as u64) << 1 as u64)
        as u32;
    let mut v283: u32 = (v282 as u64
        & 1149657858 as u64 as u64) as u32;
    let mut v284: u32 = (v281 as u64)
        .wrapping_add(2991324593 as u64 as u64) as u32;
    let mut v285: u32 = (v284 as u64).wrapping_sub(v283 as u64)
        as u32;
    let mut v286: u32 = (v277 as u64 ^ v230 as u64) as u32;
    let mut v287: u64 = v286 as u64;
    let mut v288: u32 = (v285 as u64
        ^ 2986712885 as u64 as u64) as u32;
    let mut v289: u32 = ((v288 as u64) << 1 as u64)
        as u32;
    let mut v290: u32 = (v289 as u64
        & 3779880988 as u64 as u64) as u32;
    let mut v291: u64 = temari_payload_read_sized::<4>(ctx, v26);
    let mut v292: u32 = (v254 as u64)
        .wrapping_add(3410800523 as u64 as u64) as u32;
    let mut v293: u32 = (v292 as u64).wrapping_sub(v256 as u64)
        as u32;
    let mut v294: u32 = (v288 as u64)
        .wrapping_add(4037424174 as u64 as u64) as u32;
    let mut v295: u32 = (v294 as u64).wrapping_sub(v290 as u64)
        as u32;
    let mut v296: u64 = v272
        ^ 3013646811445394329 as u64 as u64;
    let mut v297: u32 = v296 as u32;
    let mut v298: u32 = ((v297 as u64) << 1 as u64)
        as u32;
    let mut v299: u32 = (v298 as u64)
        .wrapping_add(607998360 as u64 as u64) as u32;
    let mut v300: u32 = (v299 as u64
        & 625542238 as u64 as u64) as u32;
    let mut v301: u32 = (v297 as u64).wrapping_sub(v300 as u64)
        as u32;
    let mut v302: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v303: u64 = temari_payload_read_sized::<4>(ctx, v302);
    let mut v304: u32 = v303 as u32;
    let mut v305: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v306: u32 = (v301 as u64)
        .wrapping_add(1690512123 as u64 as u64) as u32;
    let mut v307: u32 = (v306 as u64 >> 2 as u64)
        as u32;
    let mut v308: u32 = (v307 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v309: u32 = (v308 as u64
        ^ 576856580 as u64 as u64) as u32;
    let mut v310: u32 = ((v309 as u64) << 1 as u64)
        as u32;
    let mut v311: u32 = (v310 as u64
        & 1447184154 as u64 as u64) as u32;
    let mut v312: u32 = (v309 as u64)
        .wrapping_add(2067623919 as u64 as u64) as u32;
    let mut v313: u32 = (v312 as u64).wrapping_sub(v311 as u64)
        as u32;
    let mut v314: u64 = v296 << 1 as u64;
    let mut v315: u64 = v314
        .wrapping_add(2729718774595494704 as u64 as u64);
    let mut v316: u64 = v315
        & 2350588208694319662 as u64 as u64;
    let mut v317: u64 = v296.wrapping_sub(v316);
    let mut v318: u32 = (v313 as u64
        ^ 2046684667 as u64 as u64) as u32;
    let mut v319: u32 = ((v318 as u64) << 1 as u64)
        as u32;
    let mut v320: u32 = (v319 as u64
        & 2847295786 as u64 as u64) as u32;
    let mut v321: u32 = (v318 as u64)
        .wrapping_add(1423647893 as u64 as u64) as u32;
    let mut v322: u32 = (v321 as u64).wrapping_sub(v320 as u64)
        as u32;
    let mut v323: u64 = v317
        .wrapping_add(16375211546927070895 as u64 as u64);
    let mut v324: u32 = v323 as u32;
    let mut v325: u32 = (v324 as u64 >> 2 as u64)
        as u32;
    let mut v326: u32 = (v325 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v327: u32 = (v326 as u64
        ^ 623063556 as u64 as u64) as u32;
    let mut v328: u32 = ((v327 as u64) << 1 as u64)
        as u32;
    let mut v329: u32 = (v328 as u64
        & 457311762 as u64 as u64) as u32;
    let mut v330: u64 = temari_payload_read_sized::<4>(ctx, v172);
    let mut v331: u32 = v330 as u32;
    let mut v332: u32 = (v331 as u64)
        .wrapping_add(2655016397 as u64 as u64) as u32;
    let mut v333: u32 = (v327 as u64)
        .wrapping_add(2644887371 as u64 as u64) as u32;
    let mut v334: u32 = (v333 as u64).wrapping_sub(v329 as u64)
        as u32;
    let mut v335: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v336: u64 = v335
        .wrapping_add(1 as u64 as u64);
    let mut v337: u64 = v336 & 4294967295 as u64 as u64;
    let mut v338: u32 = (v334 as u64
        ^ 2610294651 as u64 as u64) as u32;
    let mut v339: u32 = ((v338 as u64) << 1 as u64)
        as u32;
    let mut v340: u32 = (v139 as u64 ^ v91 as u64) as u32;
    let mut v341: u32 = (v340 as u64 ^ v193 as u64) as u32;
    let mut v342: u32 = (v341 as u64 ^ v295 as u64) as u32;
    let mut v343: u32 = (v342 as u64 ^ v179 as u64) as u32;
    let mut v344: u32 = (v343 as u64 ^ v278 as u64) as u32;
    let mut v345: u32 = (v344 as u64
        ^ 1072070603 as u64 as u64) as u32;
    let mut v346: u64 = v345 as u64;
    let mut v347: u32 = (v339 as u64
        & 1328808534 as u64 as u64) as u32;
    let mut v348: u32 = (v338 as u64)
        .wrapping_add(2811887915 as u64 as u64) as u32;
    let mut v349: u32 = (v348 as u64).wrapping_sub(v347 as u64)
        as u32;
    let mut v350: u32 = (v183 as u64 ^ v304 as u64) as u32;
    let mut v351: u32 = (v350 as u64 ^ v293 as u64) as u32;
    let mut v352: u32 = (v351 as u64 ^ v322 as u64) as u32;
    let mut v353: u32 = (v352 as u64 ^ v105 as u64) as u32;
    let mut v354: u32 = (v353 as u64 ^ v238 as u64) as u32;
    let mut v355: u32 = (v354 as u64 ^ v306 as u64) as u32;
    let mut v356: u32 = (v355 as u64
        ^ 3517530197 as u64 as u64) as u32;
    let mut v357: u64 = v356 as u64;
    temari_payload_write_sized::<4>(ctx, v302, v357);
    let mut v359: u32 = v335 as u32;
    let mut v360: u32 = (v359 as u64)
        .wrapping_add(316807999 as u64 as u64) as u32;
    let mut v361: u64 = v360 as u64;
    let mut v362: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v363: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v364: u8 = ((v360 < 2051350543 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v365: u64 = v364 as u64;
    let mut v366: u64 = v362 & 255 as u64 as u64;
    let mut v367: u8 = ((v366 == v365) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v368: u32 = v363 as u32;
    let mut v369: u8 = ((v360 < v368) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v370: u64 = v369 as u64;
    let mut v371: u64 = if v367 as i32 != 0 { v370 } else { v362 };
    let mut v372: u64 = temari_payload_read_sized::<4>(ctx, v113);
    let mut v373: u64 = v372 ^ v291;
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = (v332 as u64 ^ v374 as u64) as u32;
    let mut v376: u32 = (v375 as u64 ^ v349 as u64) as u32;
    let mut v377: u32 = (v376 as u64 ^ v286 as u64) as u32;
    let mut v378: u32 = (v377 as u64 ^ v324 as u64) as u32;
    let mut v379: u64 = v371 & 255 as u64 as u64;
    let mut v380: u64 = v379 ^ 1 as u64 as u64;
    let mut v381: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v382: u64 = temari_payload_read_sized::<8>(ctx, v381);
    let mut v383: u64 = v379.wrapping_add(v382);
    let mut v384: u64 = v382.wrapping_sub(v380);
    let mut v385: u64 = v384 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v381, v385);
    let mut v387: u64 = v383 << 32 as u64;
    let mut v388: u64 = (v387 as i64 >> 30 as u64)
        as u64;
    let mut v389: u64 = v388.wrapping_add(v305);
    let mut v390: u64 = temari_payload_read_sized::<4>(ctx, v389);
    let mut v391: u64 = v390 << 32 as u64;
    let mut v392: u64 = (v391 as i64 >> 32 as u64)
        as u64;
    let mut v393: u64 = p1
        .wrapping_add(4006704 as u64 as u64);
    let mut v394: u64 = v392.wrapping_add(v393);
    let mut v395: u32 = (v378 as u64
        ^ 440150132 as u64 as u64) as u32;
    let mut v396: u8 = ((v378 == 440150132 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v397: u8 = v395 as u8;
    let mut v398: u8 = (v397 as u64 >> 4 as u64)
        as u8;
    let mut v399: u8 = (v398 as u64 ^ v397 as u64) as u8;
    let mut v400: u8 = (v399 as u64 >> 2 as u64)
        as u8;
    let mut v401: u8 = (v400 as u64 ^ v399 as u64) as u8;
    let mut v402: u8 = (v401 as u64 >> 1 as u64)
        as u8;
    let mut v403: u8 = (v402 as u64 ^ v401 as u64) as u8;
    let mut v404: u64 = v395 as u64;
    *p0 = v394;
    *v0 = 289360691352306692 as u64 as u64;
    *v2 = v393;
    *v3 = v361;
    *v4 = v385;
    *v5 = 16707076285520348063 as u64 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v323;
    *v13 = v287;
    *v14 = v239;
    *v15 = v305;
    *v16 = v346;
    *v18 = 4294967296 as u64 as u64;
    *v20 = v404;
    *v22 = v337;
    let mut v421: u8 = ((v403 as u64) << 2 as u64)
        as u8;
    let mut v422: u8 = (v421 as u64
        & 4 as u64 as u64) as u8;
    let mut v423: u8 = (v422 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v424: u64 = v423 as u64;
    let mut v425: u64 = (if v396 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v426: u32 = (v378 as u64 >> 24 as u64)
        as u32;
    let mut v427: u32 = (v426 as u64
        & 128 as u64 as u64) as u32;
    let mut v428: u64 = v427 as u64;
    let mut v429: u64 = v425 | v428;
    let mut v430: u64 = v429 | v424;
    *v24 = v430;
    *v25 = 2245 as u64 as u64;
    let mut v433: u64 = v394.wrapping_sub(p1);
    return v433;
}
pub(crate) unsafe fn temari_payload_block_3d2bb5(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = v9
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28.wrapping_add(11 as u64 as u64);
    let mut v30: u64 = v29 & 4294967295 as u64 as u64;
    let mut v31: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v31, v30);
    let mut v33: u64 = v9
        .wrapping_add(18446744073709550792 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 & 4056208322 as u64 as u64;
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 & 3319678174 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v36, v38);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v41: u64 = temari_payload_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709550256 as u64 as u64);
    let mut v43: u64 = temari_payload_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v41
        .wrapping_add(1349509118 as u64 as u64);
    let mut v45: u64 = v44.wrapping_sub(v43);
    let mut v46: u64 = v9
        .wrapping_add(18446744073709550944 as u64 as u64);
    let mut v47: u64 = temari_payload_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v45 ^ v47;
    let mut v49: u64 = v48 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v46, v49);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709550272 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709551496 as u64 as u64);
    let mut v54: u64 = temari_payload_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v54 ^ v52;
    let mut v56: u64 = v9
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v57: u64 = temari_payload_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v9
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v59: u64 = temari_payload_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v59 ^ v57;
    let mut v61: u64 = v60 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = v9
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v64: u64 = temari_payload_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64.wrapping_sub(v35);
    let mut v66: u64 = v65
        .wrapping_add(4175587813 as u64 as u64);
    let mut v67: u64 = v55 ^ v66;
    let mut v68: u64 = v67 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v63, v68);
    let mut v70: u64 = v9
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v71: u64 = temari_payload_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v71
        .wrapping_add(1659839087 as u64 as u64);
    let mut v73: u64 = v72 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v70, v73);
    let mut v75: u64 = v9
        .wrapping_add(18446744073709546456 as u64 as u64);
    let mut v76: u64 = temari_payload_read_sized::<8>(ctx, v75);
    temari_payload_write_sized::<8>(ctx, v40, v76);
    let mut v78: u64 = v28 << 32 as u64;
    let mut v79: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v80: u64 = (v78 as i64 >> 30 as u64)
        as u64;
    let mut v81: u64 = v79.wrapping_add(v80);
    let mut v82: u64 = temari_payload_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 << 32 as u64;
    let mut v84: u64 = (v83 as i64 >> 32 as u64)
        as u64;
    let mut v85: u64 = p1
        .wrapping_add(4008885 as u64 as u64);
    let mut v86: u64 = v85.wrapping_add(v84);
    temari_payload_write_sized::<8>(ctx, v58, 281449071640508 as u64);
    temari_payload_write_sized::<8>(ctx, v53, 562949953421312 as u64);
    let mut v89: u64 = v86.wrapping_sub(p1);
    *p0 = v86;
    *v0 = v1;
    *v2 = v84;
    *v3 = v4;
    *v5 = v35;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = 562949953421312 as u64 as u64;
    *v15 = 281449071640508 as u64 as u64;
    *v16 = v28;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = 4 as u64 as u64;
    *v26 = 2245 as u64 as u64;
    return v89;
}
pub(crate) unsafe fn temari_payload_block_3d2ca0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v25: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v26: u64 = v20 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v25, v26);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v22);
    let mut v30: u32 = v22 as u32;
    let mut v31: u8 = ((v30 < 1734542545 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u64 = v22 & 4294967295 as u64 as u64;
    let mut v33: u64 = (if v31 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v34: u64 = v33 | v32;
    let mut v35: u64 = v8
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v34 << 3 as u64;
    let mut v38: u64 = v36
        .wrapping_add(18446744059833211256 as u64 as u64);
    let mut v39: u64 = v38.wrapping_add(v37);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40 ^ v1;
    let mut v42: u64 = v41.wrapping_mul(v6);
    let mut v43: u64 = v41
        .wrapping_mul(14967408497331144510 as u64 as u64);
    let mut v44: u64 = v43
        & 15589397563078539754 as u64 as u64;
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45
        .wrapping_add(7794698781539269877 as u64 as u64);
    let mut v47: u64 = v12 ^ v46;
    let mut v48: u64 = v47
        ^ 8963059346097852898 as u64 as u64;
    let mut v49: u64 = v34
        .wrapping_add(18446744071975009071 as u64 as u64);
    let mut v50: u64 = v49.wrapping_add(v48);
    let mut v51: u64 = v50
        ^ 15816571376417234466 as u64 as u64;
    let mut v52: u64 = v50 << 1 as u64;
    let mut v53: u64 = v52
        & 13186398679124917316 as u64 as u64;
    let mut v54: u64 = v53.wrapping_add(v51);
    let mut v55: u64 = v54
        .wrapping_add(2630172697292317150 as u64 as u64);
    let mut v56: u64 = v55 >> 32 as u64;
    let mut v57: u64 = v56
        ^ 3096180212479553855 as u64 as u64;
    let mut v58: u64 = v56 << 1 as u64;
    let mut v59: u64 = v58 & 6356460158 as u64 as u64;
    let mut v60: u64 = v57.wrapping_add(v54);
    let mut v61: u64 = v60.wrapping_add(v59);
    let mut v62: u64 = v61
        .wrapping_add(17980736558522314911 as u64 as u64);
    let mut v63: u64 = v62 >> 16 as u64;
    let mut v64: u64 = v62 >> 15 as u64;
    let mut v65: u64 = v63
        ^ 16161221826126840912 as u64 as u64;
    let mut v66: u64 = v64
        & 453823337789278 as u64 as u64;
    let mut v67: u64 = v65.wrapping_add(v61);
    let mut v68: u64 = v67.wrapping_sub(v66);
    let mut v69: u64 = v68
        .wrapping_add(1819514732395473999 as u64 as u64);
    let mut v70: u64 = v69 >> 8 as u64;
    let mut v71: u64 = v69 >> 7 as u64;
    let mut v72: u64 = v70
        ^ 3367129938988367519 as u64 as u64;
    let mut v73: u64 = v71
        & 104961226487364926 as u64 as u64;
    let mut v74: u64 = v68
        .wrapping_add(6634031275224867062 as u64 as u64);
    let mut v75: u64 = v74.wrapping_add(v72);
    let mut v76: u64 = v75.wrapping_add(v73);
    let mut v77: u64 = v76 << 1 as u64;
    let mut v78: u64 = v77
        .wrapping_add(2083451110074030452 as u64 as u64);
    let mut v79: u64 = v78
        & 8482668320886133932 as u64 as u64;
    let mut v80: u64 = v76.wrapping_sub(v79);
    let mut v81: u64 = v80
        .wrapping_add(14506431752334858000 as u64 as u64);
    let mut v82: u64 = v81 >> 2 as u64;
    let mut v83: u64 = v82 & 803419021 as u64 as u64;
    let mut v84: u64 = v83 ^ 266343308 as u64 as u64;
    let mut v85: u64 = v84 << 1 as u64;
    let mut v86: u64 = v85 & 25190666 as u64 as u64;
    let mut v87: u64 = v84.wrapping_sub(v86);
    let mut v88: u32 = v87 as u32;
    let mut v89: u32 = (v88 as u64)
        .wrapping_add(2430122213 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        ^ 2827009509 as u64 as u64) as u32;
    let mut v91: u64 = v81
        ^ 4241334160443066966 as u64 as u64;
    let mut v92: u32 = ((v90 as u64) << 1 as u64)
        as u32;
    let mut v93: u32 = v91 as u32;
    let mut v94: u32 = ((v93 as u64) << 1 as u64)
        as u32;
    let mut v95: u32 = (v94 as u64)
        .wrapping_add(607998360 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64
        & 1299860110 as u64 as u64) as u32;
    let mut v97: u32 = (v92 as u64
        & 366153030 as u64 as u64) as u32;
    let mut v98: u32 = (v93 as u64).wrapping_sub(v96 as u64) as u32;
    let mut v99: u32 = (v98 as u64)
        .wrapping_add(2027671059 as u64 as u64) as u32;
    let mut v100: u32 = (v99 as u64 >> 2 as u64)
        as u32;
    let mut v101: u32 = (v90 as u64).wrapping_sub(v97 as u64) as u32;
    let mut v102: u64 = v101 as u64;
    let mut v103: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v103, v102);
    let mut v105: u32 = (v100 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v106: u32 = (v105 as u64
        ^ 788664961 as u64 as u64) as u32;
    let mut v107: u32 = ((v106 as u64) << 1 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64
        & 423904016 as u64 as u64) as u32;
    let mut v109: u64 = v91 << 1 as u64;
    let mut v110: u64 = v109
        .wrapping_add(11953090811450270512 as u64 as u64);
    let mut v111: u64 = v110
        & 14468718546671067538 as u64 as u64;
    let mut v112: u64 = v91.wrapping_sub(v111);
    let mut v113: u64 = v112
        .wrapping_add(3987532642205893217 as u64 as u64);
    let mut v114: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v114, v113);
    let mut v116: u64 = v113 >> 2 as u64;
    let mut v117: u64 = v116 & 803419021 as u64 as u64;
    let mut v118: u32 = (v106 as u64)
        .wrapping_add(480404954 as u64 as u64) as u32;
    let mut v119: u32 = (v118 as u64).wrapping_sub(v108 as u64)
        as u32;
    let mut v120: u64 = v117 ^ 130101513 as u64 as u64;
    let mut v121: u64 = v120 << 1 as u64;
    let mut v122: u64 = v121 & 1086604802 as u64 as u64;
    let mut v123: u64 = v120.wrapping_sub(v122);
    let mut v124: u32 = v123 as u32;
    let mut v125: u32 = (v124 as u64)
        .wrapping_add(3764527889 as u64 as u64) as u32;
    let mut v126: u64 = v46 ^ v113;
    let mut v127: u64 = v126
        ^ 597235270414683196 as u64 as u64;
    let mut v128: u64 = v49.wrapping_add(v127);
    let mut v129: u64 = v128
        ^ 9190438690667952119 as u64 as u64;
    let mut v130: u64 = v128 << 1 as u64;
    let mut v131: u64 = v130
        & 18380877381335904238 as u64 as u64;
    let mut v132: u64 = v131.wrapping_add(v129);
    let mut v133: u64 = v132
        .wrapping_add(9256305383041599497 as u64 as u64);
    let mut v134: u64 = v133 >> 32 as u64;
    let mut v135: u64 = v134 << 1 as u64;
    let mut v136: u64 = v135 & 8320872444 as u64 as u64;
    let mut v137: u64 = v134
        ^ 18413483434517936126 as u64 as u64;
    let mut v138: u64 = v137.wrapping_add(v132);
    let mut v139: u64 = v138.wrapping_add(v136);
    let mut v140: u32 = (v125 as u64
        ^ 4098501424 as u64 as u64) as u32;
    let mut v141: u32 = ((v140 as u64) << 1 as u64)
        as u32;
    let mut v142: u32 = (v141 as u64
        & 3974057554 as u64 as u64) as u32;
    let mut v143: u32 = (v140 as u64)
        .wrapping_add(1987028777 as u64 as u64) as u32;
    let mut v144: u32 = (v143 as u64).wrapping_sub(v142 as u64)
        as u32;
    let mut v145: u64 = v144 as u64;
    let mut v146: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v146, v145);
    let mut v148: u64 = v139
        .wrapping_add(9289566022233214987 as u64 as u64);
    let mut v149: u64 = v148 >> 16 as u64;
    let mut v150: u64 = v148 >> 15 as u64;
    let mut v151: u64 = v149
        ^ 14701035666431848984 as u64 as u64;
    let mut v152: u64 = v151.wrapping_add(v139);
    let mut v153: u64 = v150
        & 241784378006478 as u64 as u64;
    let mut v154: u64 = v152.wrapping_sub(v153);
    let mut v155: u64 = v154
        .wrapping_add(13035274429510917619 as u64 as u64);
    let mut v156: u64 = v155 >> 8 as u64;
    let mut v157: u64 = v155 >> 7 as u64;
    let mut v158: u64 = v156
        ^ 7997653648697876413 as u64 as u64;
    let mut v159: u64 = v157
        & 142636609051606906 as u64 as u64;
    let mut v160: u64 = v154
        .wrapping_add(3707660785181606546 as u64 as u64);
    let mut v161: u64 = v160.wrapping_add(v158);
    let mut v162: u64 = v161.wrapping_add(v159);
    let mut v163: u64 = v162 << 1 as u64;
    let mut v164: u64 = v163
        .wrapping_add(2659919991262869320 as u64 as u64);
    let mut v165: u64 = v164
        & 13515377599177046340 as u64 as u64;
    let mut v166: u64 = v162.wrapping_sub(v165);
    let mut v167: u64 = v166
        .wrapping_add(8087648795219957830 as u64 as u64);
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = (v168 as u64 >> 2 as u64)
        as u32;
    let mut v170: u32 = (v169 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64
        ^ 671162764 as u64 as u64) as u32;
    let mut v172: u32 = ((v171 as u64) << 1 as u64)
        as u32;
    let mut v173: u32 = (v172 as u64
        & 344064000 as u64 as u64) as u32;
    let mut v174: u32 = (v171 as u64)
        .wrapping_add(3662515282 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64).wrapping_sub(v173 as u64)
        as u32;
    let mut v176: u32 = (v175 as u64
        ^ 2521804370 as u64 as u64) as u32;
    let mut v177: u32 = ((v176 as u64) << 1 as u64)
        as u32;
    let mut v178: u32 = (v177 as u64
        & 3736208128 as u64 as u64) as u32;
    let mut v179: u32 = (v119 as u64
        ^ 1317496650 as u64 as u64) as u32;
    let mut v180: u32 = ((v179 as u64) << 1 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64
        & 2373667002 as u64 as u64) as u32;
    let mut v182: u32 = (v179 as u64)
        .wrapping_add(1186833501 as u64 as u64) as u32;
    let mut v183: u32 = (v182 as u64).wrapping_sub(v181 as u64)
        as u32;
    let mut v184: u64 = v183 as u64;
    let mut v185: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v185, v184);
    let mut v187: u32 = (v176 as u64)
        .wrapping_add(4015622640 as u64 as u64) as u32;
    let mut v188: u32 = (v187 as u64).wrapping_sub(v178 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64 ^ v168 as u64) as u32;
    let mut v190: u64 = v189 as u64;
    let mut v191: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v191, v190);
    let mut v193: u64 = v167
        ^ 6757688799588523170 as u64 as u64;
    let mut v194: u64 = v193 << 1 as u64;
    let mut v195: u64 = v194
        .wrapping_add(11953090811450270512 as u64 as u64);
    let mut v196: u64 = v195
        & 12246832021987633894 as u64 as u64;
    let mut v197: u64 = v193.wrapping_sub(v196);
    let mut v198: u64 = v197
        .wrapping_add(2876589379864176395 as u64 as u64);
    let mut v199: u64 = v46 ^ v198;
    let mut v200: u64 = v199
        ^ 4095719662919657862 as u64 as u64;
    let mut v201: u64 = v49.wrapping_add(v200);
    let mut v202: u64 = v201
        ^ 18155931606168992703 as u64 as u64;
    let mut v203: u64 = v201 << 1 as u64;
    let mut v204: u64 = v203
        & 17865119138628433790 as u64 as u64;
    let mut v205: u64 = v204.wrapping_add(v202);
    let mut v206: u64 = v205
        .wrapping_add(290812467540558913 as u64 as u64);
    let mut v207: u64 = v206 >> 32 as u64;
    let mut v208: u64 = v207 << 1 as u64;
    let mut v209: u64 = v208 & 7776234802 as u64 as u64;
    let mut v210: u64 = v207
        ^ 8466727278544418457 as u64 as u64;
    let mut v211: u64 = v210.wrapping_add(v205);
    let mut v212: u64 = v211.wrapping_add(v209);
    let mut v213: u64 = v212
        .wrapping_add(10270829262705692072 as u64 as u64);
    let mut v214: u64 = v213 >> 16 as u64;
    let mut v215: u64 = v214
        ^ 9800255014575800353 as u64 as u64;
    let mut v216: u64 = v215.wrapping_add(v212);
    let mut v217: u64 = v214 << 1 as u64;
    let mut v218: u64 = v8
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v219: u64 = temari_payload_read_sized::<8>(ctx, v218);
    let mut v220: u64 = v217 & v219;
    let mut v221: u64 = v216.wrapping_sub(v220);
    let mut v222: u64 = v221
        .wrapping_add(470574248129891719 as u64 as u64);
    let mut v223: u64 = v222 >> 8 as u64;
    let mut v224: u64 = v222 >> 7 as u64;
    let mut v225: u64 = v223
        ^ 3897548523657944563 as u64 as u64;
    let mut v226: u64 = v225.wrapping_add(v221);
    let mut v227: u64 = v224
        & 12876891219672038 as u64 as u64;
    let mut v228: u64 = v226.wrapping_add(v227);
    let mut v229: u64 = v228
        .wrapping_add(4194019051947391518 as u64 as u64);
    let mut v230: u64 = v228
        .wrapping_add(12180 as u64 as u64);
    let mut v231: u64 = v228
        .wrapping_add(15019769798181498772 as u64 as u64);
    let mut v232: u32 = v198 as u32;
    let mut v233: u32 = (v232 as u64 >> 2 as u64)
        as u32;
    let mut v234: u32 = (v233 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v235: u32 = (v234 as u64
        ^ 111149057 as u64 as u64) as u32;
    let mut v236: u32 = ((v235 as u64) << 1 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64
        & 29623826 as u64 as u64) as u32;
    let mut v238: u32 = (v235 as u64)
        .wrapping_add(15634217 as u64 as u64) as u32;
    let mut v239: u32 = (v238 as u64).wrapping_sub(v237 as u64)
        as u32;
    let mut v240: u32 = (v239 as u64
        ^ 1084153645 as u64 as u64) as u32;
    let mut v241: u32 = ((v240 as u64) << 1 as u64)
        as u32;
    let mut v242: u32 = (v241 as u64
        & 3293167206 as u64 as u64) as u32;
    let mut v243: u32 = (v240 as u64)
        .wrapping_add(3794067251 as u64 as u64) as u32;
    let mut v244: u32 = (v243 as u64).wrapping_sub(v242 as u64)
        as u32;
    let mut v245: u32 = v193 as u32;
    let mut v246: u32 = ((v245 as u64) << 1 as u64)
        as u32;
    let mut v247: u32 = (v246 as u64)
        .wrapping_add(2755482008 as u64 as u64) as u32;
    let mut v248: u32 = (v247 as u64
        & 4002590500 as u64 as u64) as u32;
    let mut v249: u32 = (v245 as u64).wrapping_sub(v248 as u64)
        as u32;
    let mut v250: u32 = (v249 as u64)
        .wrapping_add(3379036254 as u64 as u64) as u32;
    let mut v251: u32 = (v250 as u64 >> 2 as u64)
        as u32;
    let mut v252: u32 = (v251 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v253: u32 = (v252 as u64
        ^ 10490633 as u64 as u64) as u32;
    let mut v254: u32 = ((v253 as u64) << 1 as u64)
        as u32;
    let mut v255: u32 = (v254 as u64
        & 1098932744 as u64 as u64) as u32;
    let mut v256: u32 = (v253 as u64)
        .wrapping_add(1891907892 as u64 as u64) as u32;
    let mut v257: u32 = (v256 as u64).wrapping_sub(v255 as u64)
        as u32;
    let mut v258: u32 = (v257 as u64
        ^ 2514533176 as u64 as u64) as u32;
    let mut v259: u32 = ((v258 as u64) << 1 as u64)
        as u32;
    let mut v260: u32 = (v259 as u64
        & 2521375272 as u64 as u64) as u32;
    let mut v261: u32 = (v258 as u64)
        .wrapping_add(3408695574 as u64 as u64) as u32;
    let mut v262: u32 = (v261 as u64).wrapping_sub(v260 as u64)
        as u32;
    let mut v263: u128 = v231 as u128;
    let mut v264: u128 = v230 as u128;
    let mut v265: u128 = v264
        << ((0 as u64 as u128) << 64 as i32
            | 114 as u128);
    let mut v266: u128 = v263
        << ((0 as u64 as u128) << 64 as i32
            | 50 as u128);
    let mut v267: u128 = v265 | v266;
    let mut v268: u128 = v267
        >> ((0 as u64 as u128) << 64 as i32
            | 64 as u128);
    let mut v269: u64 = v268 as u64;
    let mut v270: u32 = (v244 as u64 ^ v232 as u64) as u32;
    let mut v271: u64 = v270 as u64;
    let mut v272: u32 = v231 as u32;
    let mut v273: u32 = (v272 as u64 >> 15 as u64)
        as u32;
    let mut v274: u32 = (v272 as u64 >> 16 as u64)
        as u32;
    let mut v275: u32 = (v273 as u64
        & 24364 as u64 as u64) as u32;
    let mut v276: u32 = (v274 as u64)
        .wrapping_add(44950 as u64 as u64) as u32;
    let mut v277: u32 = (v276 as u64).wrapping_sub(v275 as u64)
        as u32;
    let mut v278: u32 = (v277 as u64
        & 49036 as u64 as u64) as u32;
    let mut v279: u32 = (v278 as u64
        ^ 48780 as u64 as u64) as u32;
    let mut v280: u64 = v279 as u64;
    let mut v281: u32 = ((v279 as u64) << 1 as u64)
        as u32;
    let mut v282: u32 = (v281 as u64
        & 17928 as u64 as u64) as u32;
    let mut v283: u64 = v282 as u64;
    let mut v284: u64 = v280
        .wrapping_add(16985016626456847156 as u64 as u64);
    let mut v285: u64 = v284.wrapping_sub(v283);
    let mut v286: u64 = v285
        ^ 4311249642244694908 as u64 as u64;
    let mut v287: u64 = v286 << 1 as u64;
    let mut v288: u64 = v287
        & 2305851982609931880 as u64 as u64;
    let mut v289: u64 = v229 << 48 as u64;
    let mut v290: u64 = v8
        .wrapping_add(18446744073709551496 as u64 as u64);
    let mut v291: u64 = temari_payload_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v229.wrapping_mul(v291);
    let mut v293: u64 = v292
        .wrapping_add(7704533062524076032 as u64 as u64);
    let mut v294: u64 = v293
        & 14560137595288813568 as u64 as u64;
    let mut v295: u64 = v289
        .wrapping_add(11132594176430017346 as u64 as u64);
    let mut v296: u64 = v295.wrapping_sub(v294);
    let mut v297: u64 = v296
        & 14858501070602108928 as u64 as u64;
    let mut v298: u64 = v297
        ^ 9945073877140897792 as u64 as u64;
    let mut v299: u64 = v298 << 1 as u64;
    let mut v300: u64 = v299
        & 10097070364564652032 as u64 as u64;
    let mut v301: u64 = v298
        .wrapping_add(6294119074226637042 as u64 as u64);
    let mut v302: u64 = v301.wrapping_sub(v300);
    let mut v303: u64 = v302
        ^ 2259544019227607219 as u64 as u64;
    let mut v304: u64 = v303 << 1 as u64;
    let mut v305: u64 = v304
        & 14439948897600340098 as u64 as u64;
    let mut v306: u64 = v286
        .wrapping_add(13554909497170603831 as u64 as u64);
    let mut v307: u64 = v306.wrapping_sub(v288);
    let mut v308: u64 = v307
        ^ 7817952404170227319 as u64 as u64;
    let mut v309: u64 = v303
        .wrapping_add(16445678635897176777 as u64 as u64);
    let mut v310: u64 = v309.wrapping_sub(v305);
    let mut v311: u64 = v310
        ^ 7078665983056956040 as u64 as u64;
    let mut v312: u64 = v308 | v311;
    let mut v313: u64 = v312 << 1 as u64;
    let mut v314: u64 = v313
        & 16236435295647668754 as u64 as u64;
    let mut v315: u64 = v312
        .wrapping_add(8118217647823834377 as u64 as u64);
    let mut v316: u64 = v315.wrapping_sub(v314);
    let mut v317: u64 = v316 ^ v269;
    let mut v318: u64 = v317
        ^ 13021914550802845705 as u64 as u64;
    let mut v319: u64 = v229 << 1 as u64;
    let mut v320: u64 = v319
        .wrapping_add(883276932 as u64 as u64);
    let mut v321: u64 = v320 & 759295758 as u64 as u64;
    let mut v322: u64 = v229.wrapping_sub(v321);
    let mut v323: u32 = v322 as u32;
    let mut v324: u32 = (v323 as u64)
        .wrapping_add(2968769993 as u64 as u64) as u32;
    let mut v325: u32 = (v324 as u64 >> 2 as u64)
        as u32;
    let mut v326: u32 = (v325 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v327: u32 = (v326 as u64
        ^ 136446345 as u64 as u64) as u32;
    let mut v328: u32 = ((v327 as u64) << 1 as u64)
        as u32;
    let mut v329: u32 = (v328 as u64
        & 172377344 as u64 as u64) as u32;
    let mut v330: u32 = (v327 as u64)
        .wrapping_add(3308990162 as u64 as u64) as u32;
    let mut v331: u32 = (v330 as u64).wrapping_sub(v329 as u64)
        as u32;
    let mut v332: u64 = v319
        .wrapping_add(1322790174926769692 as u64 as u64);
    let mut v333: u64 = v332
        & 2350588208694319662 as u64 as u64;
    let mut v334: u64 = v229.wrapping_sub(v333);
    let mut v335: u64 = v334
        .wrapping_add(8754218219451626533 as u64 as u64);
    let mut v336: u32 = v335 as u32;
    let mut v337: u32 = (v336 as u64 >> 2 as u64)
        as u32;
    let mut v338: u32 = (v337 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v339: u32 = (v338 as u64
        ^ 658644996 as u64 as u64) as u32;
    let mut v340: u32 = ((v339 as u64) << 1 as u64)
        as u32;
    let mut v341: u32 = (v340 as u64
        & 180363520 as u64 as u64) as u32;
    let mut v342: u32 = (v339 as u64)
        .wrapping_add(1433459856 as u64 as u64) as u32;
    let mut v343: u32 = (v342 as u64).wrapping_sub(v341 as u64)
        as u32;
    let mut v344: u32 = (v343 as u64
        ^ 1361116289 as u64 as u64) as u32;
    let mut v345: u32 = ((v344 as u64) << 1 as u64)
        as u32;
    let mut v346: u32 = (v345 as u64
        & 417123072 as u64 as u64) as u32;
    let mut v347: u32 = (v331 as u64
        ^ 3626964690 as u64 as u64) as u32;
    let mut v348: u32 = ((v347 as u64) << 1 as u64)
        as u32;
    let mut v349: u32 = (v348 as u64
        & 2338328832 as u64 as u64) as u32;
    let mut v350: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v351: u64 = temari_payload_read_sized::<4>(ctx, v350);
    let mut v352: u64 = temari_payload_read_sized::<4>(ctx, v185);
    let mut v353: u64 = v352 ^ v351;
    let mut v354: u32 = v353 as u32;
    let mut v355: u32 = (v347 as u64)
        .wrapping_add(3316648160 as u64 as u64) as u32;
    let mut v356: u32 = (v355 as u64).wrapping_sub(v349 as u64)
        as u32;
    let mut v357: u32 = (v262 as u64 ^ v354 as u64) as u32;
    let mut v358: u32 = (v357 as u64 ^ v356 as u64) as u32;
    let mut v359: u32 = (v358 as u64 ^ v99 as u64) as u32;
    let mut v360: u32 = (v359 as u64 ^ v250 as u64) as u32;
    let mut v361: u32 = (v360 as u64 ^ v324 as u64) as u32;
    let mut v362: u64 = v361 as u64;
    let mut v363: u64 = if 14 as u64
        & 63 as u64 == 0 as u64
    {
        v318
    } else {
        v318 << (14 as u64 & 63 as u64)
            | v318
                >> (64 as u64)
                    .wrapping_sub(
                        14 as u64 & 63 as u64,
                    )
    };
    let mut v364: u64 = temari_payload_read_sized::<4>(ctx, v103);
    let mut v365: u32 = v364 as u32;
    let mut v366: u32 = (v365 as u64)
        .wrapping_add(2330822307 as u64 as u64) as u32;
    let mut v367: u64 = v366 as u64;
    let mut v368: u32 = (v344 as u64)
        .wrapping_add(2356045184 as u64 as u64) as u32;
    let mut v369: u32 = (v368 as u64).wrapping_sub(v346 as u64)
        as u32;
    let mut v370: u64 = v363 << 1 as u64;
    let mut v371: u64 = v370 & 2424851154 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v103, v362);
    let mut v373: u32 = (v361 as u64
        ^ 589373792 as u64 as u64) as u32;
    let mut v374: u64 = v373 as u64;
    temari_payload_write_sized::<4>(ctx, v350, v374);
    let mut v376: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v377: u64 = v376
        .wrapping_add(1 as u64 as u64);
    let mut v378: u64 = v377 & 4294967295 as u64 as u64;
    let mut v379: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v380: u64 = temari_payload_read_sized::<4>(ctx, v379);
    let mut v381: u64 = v363
        .wrapping_add(1212425577 as u64 as u64);
    let mut v382: u64 = v381.wrapping_sub(v371);
    let mut v383: u32 = v376 as u32;
    let mut v384: u32 = (v383 as u64)
        .wrapping_add(2560424752 as u64 as u64) as u32;
    let mut v385: u32 = v380 as u32;
    let mut v386: u8 = ((v384 >= v385) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v387: u8 = ((v386 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v388: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v389: u64 = temari_payload_read_sized::<8>(ctx, v388);
    let mut v390: u64 = -(v386 as i32) as u64;
    let mut v391: u64 = v389.wrapping_add(v390);
    let mut v392: u64 = v391 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v388, v392);
    let mut v394: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v395: u64 = temari_payload_read_sized::<4>(ctx, v114);
    let mut v396: u64 = v395 ^ v394;
    let mut v397: u64 = temari_payload_read_sized::<4>(ctx, v146);
    let mut v398: u64 = v396 ^ v397;
    let mut v399: u32 = v398 as u32;
    let mut v400: u32 = (v369 as u64 ^ v399 as u64) as u32;
    let mut v401: u32 = (v400 as u64 ^ v270 as u64) as u32;
    let mut v402: u32 = (v401 as u64 ^ v336 as u64) as u32;
    let mut v403: u64 = v402 as u64;
    let mut v404: u64 = temari_payload_read_sized::<4>(ctx, v191);
    let mut v405: u64 = v404 ^ v17;
    let mut v406: u64 = v405 ^ v382;
    let mut v407: u64 = v406 ^ v81;
    let mut v408: u32 = v407 as u32;
    let mut v409: u32 = (v366 as u64 ^ v408 as u64) as u32;
    let mut v410: u64 = v409 as u64;
    let mut v411: u64 = v387 as u64;
    let mut v412: u64 = v389.wrapping_add(v411);
    let mut v413: u32 = (v402 as u64
        ^ 3025677830 as u64 as u64) as u32;
    let mut v414: u64 = v413 as u64;
    let mut v415: u64 = v412 << 32 as u64;
    let mut v416: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v417: u64 = (v415 as i64 >> 30 as u64)
        as u64;
    let mut v418: u64 = v416.wrapping_add(v417);
    let mut v419: u64 = temari_payload_read_sized::<4>(ctx, v418);
    let mut v420: u64 = v419 << 32 as u64;
    let mut v421: u64 = (v420 as i64 >> 32 as u64)
        as u64;
    let mut v422: u64 = p1
        .wrapping_add(4009120 as u64 as u64);
    let mut v423: u64 = v421.wrapping_add(v422);
    let mut v424: u32 = (v409 as u64
        ^ 415516996 as u64 as u64) as u32;
    let mut v425: u8 = ((v409 == 415516996 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v426: u8 = v424 as u8;
    let mut v427: u8 = (v426 as u64 >> 4 as u64)
        as u8;
    let mut v428: u8 = (v427 as u64 ^ v426 as u64) as u8;
    let mut v429: u8 = (v428 as u64 >> 2 as u64)
        as u8;
    let mut v430: u8 = (v429 as u64 ^ v428 as u64) as u8;
    let mut v431: u8 = (v430 as u64 >> 1 as u64)
        as u8;
    let mut v432: u8 = (v431 as u64 ^ v430 as u64) as u8;
    let mut v433: u64 = v424 as u64;
    *p0 = v423;
    *v0 = 289360691352306692 as u64 as u64;
    *v2 = v410;
    *v3 = v422;
    *v4 = v367;
    *v5 = 16707076285520348063 as u64 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v335;
    *v13 = v378;
    *v14 = v229;
    *v15 = v403;
    *v16 = v433;
    *v18 = v271;
    *v19 = v414;
    *v21 = v378;
    let mut v450: u8 = ((v432 as u64) << 2 as u64)
        as u8;
    let mut v451: u8 = (v450 as u64
        & 4 as u64 as u64) as u8;
    let mut v452: u8 = (v451 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v453: u64 = v452 as u64;
    let mut v454: u64 = (if v425 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v455: u32 = (v409 as u64 >> 24 as u64)
        as u32;
    let mut v456: u32 = (v455 as u64
        & 128 as u64 as u64) as u32;
    let mut v457: u64 = v456 as u64;
    let mut v458: u64 = v454 | v457;
    let mut v459: u64 = v458 | v453;
    *v23 = v459;
    *v24 = 2245 as u64 as u64;
    let mut v462: u64 = v423.wrapping_sub(p1);
    return v462;
}
pub(crate) unsafe fn temari_payload_block_3d3595(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u64 = v3
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v11: u64 = temari_payload_read_sized::<8>(ctx, v10);
    let mut v12: u64 = v3
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v13: u64 = temari_payload_read_sized::<4>(ctx, v12);
    let mut v14: u64 = v11.wrapping_sub(v13);
    let mut v15: u64 = v3
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v16: u64 = temari_payload_read_sized::<8>(ctx, v15);
    let mut v17: u64 = v14 ^ v16;
    let mut v18: u64 = v17 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v15, v18);
    let mut v20: u64 = v7
        .wrapping_add(10901899727386720977 as u64 as u64);
    let mut v21: u64 = v20 >> 30 as u64;
    let mut v22: u64 = v21
        ^ 7205902031072005384 as u64 as u64;
    let mut v23: u64 = v21 << 1 as u64;
    let mut v24: u64 = v3
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v25: u64 = v9 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v24, v25);
    let mut v27: u64 = v23 & 34349245934 as u64 as u64;
    let mut v28: u64 = v22.wrapping_add(v7);
    let mut v29: u64 = v28.wrapping_sub(v27);
    let mut v30: u64 = v29
        .wrapping_add(3695997696314715593 as u64 as u64);
    let mut v31: u64 = v30 >> 12 as u64;
    let mut v32: u64 = v30 >> 11 as u64;
    let mut v33: u64 = v31
        ^ 11538662660057154562 as u64 as u64;
    let mut v34: u64 = v33.wrapping_add(v29);
    let mut v35: u64 = v32
        & 8126369786853370 as u64 as u64;
    let mut v36: u64 = v34.wrapping_sub(v35);
    let mut v37: u64 = v36
        .wrapping_add(10604079109967112647 as u64 as u64);
    let mut v38: u64 = v37 >> 2 as u64;
    let mut v39: u64 = v37 >> 1 as u64;
    let mut v40: u64 = v38
        ^ 563578898356424 as u64 as u64;
    let mut v41: u64 = v39
        & 9222244879058062958 as u64 as u64;
    let mut v42: u64 = v36
        .wrapping_add(10603515531068756223 as u64 as u64);
    let mut v43: u64 = v42.wrapping_add(v40);
    let mut v44: u64 = v43.wrapping_sub(v41);
    let mut v45: u64 = v44 << 1 as u64;
    let mut v46: u64 = v45
        & 14820210304650232924 as u64 as u64;
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47
        .wrapping_add(7410105152325116462 as u64 as u64);
    let mut v49: u64 = v48
        ^ 8142419744524362669 as u64 as u64;
    let mut v50: u64 = v48 >> 30 as u64;
    let mut v51: u64 = v50
        ^ 2346482061836926717 as u64 as u64;
    let mut v52: u64 = v50 << 1 as u64;
    let mut v53: u64 = v52 & 25622609652 as u64 as u64;
    let mut v54: u64 = v53
        ^ 18446744067145892623 as u64 as u64;
    let mut v55: u64 = v49
        .wrapping_add(16100262010853064572 as u64 as u64);
    let mut v56: u64 = v55.wrapping_add(v51);
    let mut v57: u64 = v56.wrapping_add(v54);
    let mut v58: u64 = v57
        ^ 9004870468129774743 as u64 as u64;
    let mut v59: u64 = v57 << 1 as u64;
    let mut v60: u64 = v59
        & 18009740936259549486 as u64 as u64;
    let mut v61: u64 = v60.wrapping_add(v58);
    let mut v62: u64 = v61
        .wrapping_add(9441873605579776873 as u64 as u64);
    let mut v63: u64 = v62 >> 11 as u64;
    let mut v64: u64 = v62 >> 10 as u64;
    let mut v65: u64 = v63
        ^ 15025699484246446400 as u64 as u64;
    let mut v66: u64 = v64
        & 14632143832538494 as u64 as u64;
    let mut v67: u64 = v65.wrapping_add(v61);
    let mut v68: u64 = v67.wrapping_sub(v66);
    let mut v69: u64 = v68
        .wrapping_add(12862918195042882089 as u64 as u64);
    let mut v70: u64 = v69 >> 2 as u64;
    let mut v71: u64 = v69 >> 1 as u64;
    let mut v72: u64 = v70
        ^ 11529382722111835681 as u64 as u64;
    let mut v73: u64 = v72.wrapping_add(v68);
    let mut v74: u64 = v71
        & 4611350666340656060 as u64 as u64;
    let mut v75: u64 = v73.wrapping_sub(v74);
    let mut v76: u64 = v75
        .wrapping_add(3871982896938628403 as u64 as u64);
    let mut v77: u64 = v75
        .wrapping_add(9850595823603795233 as u64 as u64);
    let mut v78: u64 = v77 >> 25 as u64;
    let mut v79: u64 = v78
        ^ 11524566310063176927 as u64 as u64;
    let mut v80: u64 = v78 << 1 as u64;
    let mut v81: u64 = v80 & 1097825515966 as u64 as u64;
    let mut v82: u64 = v79.wrapping_add(v76);
    let mut v83: u64 = v82.wrapping_add(v81);
    let mut v84: u64 = v83
        .wrapping_add(12900790690311541519 as u64 as u64);
    let mut v85: u64 = v84 >> 9 as u64;
    let mut v86: u64 = v84 >> 8 as u64;
    let mut v87: u64 = v85
        ^ 14746931843336482 as u64 as u64;
    let mut v88: u64 = v86
        & 42563730351254970 as u64 as u64;
    let mut v89: u64 = v87.wrapping_add(v83);
    let mut v90: u64 = v89.wrapping_sub(v88);
    let mut v91: u64 = v90
        .wrapping_add(12886043758468205037 as u64 as u64);
    let mut v92: u64 = v91 >> 6 as u64;
    let mut v93: u64 = v91 >> 5 as u64;
    let mut v94: u64 = v92
        ^ 16146122095462193170 as u64 as u64;
    let mut v95: u64 = v94.wrapping_add(v90);
    let mut v96: u64 = v93
        & 566018690370752474 as u64 as u64;
    let mut v97: u64 = v95.wrapping_sub(v96);
    let mut v98: u64 = v97
        .wrapping_add(3705315706197973961 as u64 as u64);
    let mut v99: u32 = v97 as u32;
    let mut v100: u32 = (v99 as u64)
        .wrapping_add(1871114715 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64 >> 2 as u64)
        as u32;
    let mut v102: u32 = (v100 as u64 >> 1 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64
        & 805996262 as u64 as u64) as u32;
    let mut v104: u64 = v98 << 1 as u64;
    let mut v105: u64 = v104
        .wrapping_add(500673572 as u64 as u64);
    let mut v106: u64 = v105 & 433604792 as u64 as u64;
    let mut v107: u64 = v97
        .wrapping_add(2087917111 as u64 as u64);
    let mut v108: u64 = v107.wrapping_sub(v106);
    let mut v109: u64 = v108 & 4294967295 as u64 as u64;
    let mut v110: u64 = v3
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v110, v109);
    let mut v112: u32 = (v101 as u64)
        .wrapping_add(939869043 as u64 as u64) as u32;
    let mut v113: u32 = (v112 as u64).wrapping_sub(v103 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v115: u32 = (v114 as u64
        ^ 593502465 as u64 as u64) as u32;
    let mut v116: u32 = ((v115 as u64) << 1 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64
        & 360866304 as u64 as u64) as u32;
    let mut v118: u32 = (v115 as u64)
        .wrapping_add(181007682 as u64 as u64) as u32;
    let mut v119: u32 = (v118 as u64).wrapping_sub(v117 as u64)
        as u32;
    let mut v120: u32 = (v119 as u64
        ^ 44954976 as u64 as u64) as u32;
    let mut v121: u32 = ((v120 as u64) << 1 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64
        & 2932916042 as u64 as u64) as u32;
    let mut v123: u32 = (v120 as u64)
        .wrapping_add(1466458101 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64).wrapping_sub(v122 as u64)
        as u32;
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = v3
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v126, v125);
    let mut v128: u64 = v97
        .wrapping_add(10112533388882348175 as u64 as u64);
    let mut v129: u64 = v128 >> 29 as u64;
    let mut v130: u64 = v129
        ^ 18428659205755616360 as u64 as u64;
    let mut v131: u64 = v130.wrapping_add(v98);
    let mut v132: u64 = v129 << 1 as u64;
    let mut v133: u64 = v132 & 4757878992 as u64 as u64;
    let mut v134: u64 = v131.wrapping_add(v133);
    let mut v135: u64 = v134 << 1 as u64;
    let mut v136: u64 = v135
        .wrapping_add(12850605101276618940 as u64 as u64);
    let mut v137: u64 = v136
        & 12745306258816805462 as u64 as u64;
    let mut v138: u64 = v134.wrapping_sub(v137);
    let mut v139: u64 = v138
        .wrapping_add(12797955680046712201 as u64 as u64);
    let mut v140: u64 = v139 >> 14 as u64;
    let mut v141: u64 = v139 ^ v140;
    let mut v142: u64 = v141
        ^ 6372971160311482758 as u64 as u64;
    let mut v143: u64 = v139
        ^ 59656679150891 as u64 as u64;
    let mut v144: u64 = v140
        ^ 388955879480493 as u64 as u64;
    let mut v145: u64 = v144 & v143;
    let mut v146: u64 = v145 << 1 as u64;
    let mut v147: u64 = v146
        & 2075647867801334 as u64 as u64;
    let mut v148: u64 = v145.wrapping_sub(v147);
    let mut v149: u64 = v148 << 1 as u64;
    let mut v150: u64 = v149
        .wrapping_add(1127975554710425334 as u64 as u64);
    let mut v151: u64 = v150
        ^ 17318628887481643821 as u64 as u64;
    let mut v152: u64 = v150 << 1 as u64;
    let mut v153: u64 = v152
        & 9223088341346384820 as u64 as u64;
    let mut v154: u64 = v153
        ^ 2255948893184137636 as u64 as u64;
    let mut v155: u64 = v142
        .wrapping_add(141847754195493 as u64 as u64);
    let mut v156: u64 = v155.wrapping_add(v151);
    let mut v157: u64 = v156.wrapping_add(v154);
    let mut v158: u64 = v157
        ^ 6563854851784953719 as u64 as u64;
    let mut v159: u64 = v157 << 1 as u64;
    let mut v160: u64 = v159
        & 13127709703569907438 as u64 as u64;
    let mut v161: u64 = v160.wrapping_add(v158);
    let mut v162: u64 = v161
        .wrapping_add(11882889221924597897 as u64 as u64);
    let mut v163: u64 = v162 >> 5 as u64;
    let mut v164: u64 = v163
        ^ 2351090396301378048 as u64 as u64;
    let mut v165: u64 = v164.wrapping_add(v161);
    let mut v166: u64 = v162 >> 4 as u64;
    let mut v167: u64 = v166
        & 1062426730431478782 as u64 as u64;
    let mut v168: u64 = v165.wrapping_sub(v167);
    let mut v169: u64 = v168
        .wrapping_add(649 as u64 as u64);
    let mut v170: u64 = v168
        .wrapping_add(9531798825623219849 as u64 as u64);
    let mut v171: u32 = v75 as u32;
    let mut v172: u32 = (v171 as u64)
        .wrapping_add(2138047496 as u64 as u64) as u32;
    let mut v173: u32 = (v172 as u64 >> 2 as u64)
        as u32;
    let mut v174: u32 = (v172 as u64 >> 1 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64
        & 185112676 as u64 as u64) as u32;
    let mut v176: u32 = (v173 as u64)
        .wrapping_add(629427250 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64).wrapping_sub(v175 as u64)
        as u32;
    let mut v178: u32 = (v177 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v179: u32 = (v178 as u64
        ^ 178258188 as u64 as u64) as u32;
    let mut v180: u32 = ((v179 as u64) << 1 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64
        & 1203897362 as u64 as u64) as u32;
    let mut v182: u32 = (v179 as u64)
        .wrapping_add(871974475 as u64 as u64) as u32;
    let mut v183: u32 = (v182 as u64).wrapping_sub(v181 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64
        ^ 466175583 as u64 as u64) as u32;
    let mut v185: u32 = ((v184 as u64) << 1 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64
        & 2743634830 as u64 as u64) as u32;
    let mut v187: u32 = (v184 as u64)
        .wrapping_add(1371817415 as u64 as u64) as u32;
    let mut v188: u32 = (v187 as u64).wrapping_sub(v186 as u64)
        as u32;
    let mut v189: u64 = v76 << 1 as u64;
    let mut v190: u64 = v189
        .wrapping_add(1175166378 as u64 as u64);
    let mut v191: u64 = v190 & 1460950912 as u64 as u64;
    let mut v192: u64 = v76.wrapping_sub(v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = (v193 as u64)
        .wrapping_add(2391800469 as u64 as u64) as u32;
    let mut v195: u32 = v48 as u32;
    let mut v196: u32 = (v195 as u64 >> 2 as u64)
        as u32;
    let mut v197: u32 = (v196 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v198: u32 = (v197 as u64
        ^ 738202369 as u64 as u64) as u32;
    let mut v199: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64
        & 448922386 as u64 as u64) as u32;
    let mut v201: u32 = (v198 as u64)
        .wrapping_add(3445722585 as u64 as u64) as u32;
    let mut v202: u32 = (v201 as u64).wrapping_sub(v200 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        ^ 3479276763 as u64 as u64) as u32;
    let mut v204: u32 = ((v203 as u64) << 1 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64
        & 946042568 as u64 as u64) as u32;
    let mut v206: u32 = (v203 as u64)
        .wrapping_add(473021284 as u64 as u64) as u32;
    let mut v207: u32 = (v206 as u64).wrapping_sub(v205 as u64)
        as u32;
    let mut v208: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v209: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v210: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v211: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v212: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v213: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v214: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v215: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v216: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v217: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v218: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v219: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v220: u128 = v170 as u128;
    let mut v221: u128 = v169 as u128;
    let mut v222: u128 = v221
        << ((0 as u64 as u128) << 64 as i32
            | 118 as u128);
    let mut v223: u128 = v220
        << ((0 as u64 as u128) << 64 as i32
            | 54 as u128);
    let mut v224: u128 = v222 | v223;
    let mut v225: u128 = v224
        >> ((0 as u64 as u128) << 64 as i32
            | 64 as u128);
    let mut v226: u64 = v225 as u64;
    let mut v227: u32 = v170 as u32;
    let mut v228: u32 = (v227 as u64 >> 2 as u64)
        as u32;
    let mut v229: u32 = (v227 as u64 >> 1 as u64)
        as u32;
    let mut v230: u32 = (v229 as u64
        & 352098140 as u64 as u64) as u32;
    let mut v231: u64 = v226
        ^ 2401663092573466114 as u64 as u64;
    let mut v232: u32 = (v228 as u64)
        .wrapping_add(712919982 as u64 as u64) as u32;
    let mut v233: u32 = (v232 as u64).wrapping_sub(v230 as u64)
        as u32;
    let mut v234: u32 = (v233 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v235: u32 = (v234 as u64
        ^ 782238093 as u64 as u64) as u32;
    let mut v236: u32 = ((v235 as u64) << 1 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64
        & 226648592 as u64 as u64) as u32;
    let mut v238: u32 = (v235 as u64)
        .wrapping_add(381760856 as u64 as u64) as u32;
    let mut v239: u32 = (v238 as u64).wrapping_sub(v237 as u64)
        as u32;
    let mut v240: u32 = (v239 as u64
        ^ 111097162 as u64 as u64) as u32;
    let mut v241: u32 = ((v240 as u64) << 1 as u64)
        as u32;
    let mut v242: u32 = (v241 as u64
        & 2947602084 as u64 as u64) as u32;
    let mut v243: u32 = (v240 as u64).wrapping_sub(v242 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64)
        .wrapping_add(1473801042 as u64 as u64) as u32;
    let mut v245: u64 = v244 as u64;
    let mut v246: u64 = v168 << 1 as u64;
    let mut v247: u64 = v246
        .wrapping_add(2139348242 as u64 as u64);
    let mut v248: u64 = v247 & 3516005924 as u64 as u64;
    let mut v249: u64 = if 10 as u64
        & 63 as u64 == 0 as u64
    {
        v231
    } else {
        v231 << (10 as u64 & 63 as u64)
            | v231
                >> (64 as u64)
                    .wrapping_sub(
                        10 as u64 & 63 as u64,
                    )
    };
    let mut v250: u64 = v168.wrapping_sub(v248);
    let mut v251: u32 = v250 as u32;
    let mut v252: u32 = (v251 as u64)
        .wrapping_add(680193435 as u64 as u64) as u32;
    let mut v253: u64 = v252 as u64;
    let mut v254: u64 = v249 >> 26 as u64;
    let mut v255: u64 = v249 >> 25 as u64;
    let mut v256: u64 = v254
        ^ 9196315193634249077 as u64 as u64;
    let mut v257: u64 = v249
        ^ 13309155728349878358 as u64 as u64;
    let mut v258: u64 = v255 & 274206752182 as u64 as u64;
    let mut v259: u64 = v258 ^ 121631558932 as u64 as u64;
    let mut v260: u64 = v257
        .wrapping_add(9250428956765618469 as u64 as u64);
    let mut v261: u64 = v260.wrapping_add(v256);
    let mut v262: u64 = v261.wrapping_add(v259);
    let mut v263: u64 = v262
        ^ 4485302473967067129 as u64 as u64;
    let mut v264: u64 = v262 << 1 as u64;
    let mut v265: u64 = v264
        & 8970604947934134258 as u64 as u64;
    let mut v266: u64 = v265.wrapping_add(v263);
    let mut v267: u64 = v266
        .wrapping_add(13961441599742484487 as u64 as u64);
    let mut v268: u64 = v267 >> 9 as u64;
    let mut v269: u64 = v267 >> 8 as u64;
    let mut v270: u64 = v268
        ^ 11238696516942409599 as u64 as u64;
    let mut v271: u64 = v269
        & 67481288089231102 as u64 as u64;
    let mut v272: u64 = v270.wrapping_add(v266);
    let mut v273: u64 = v272.wrapping_add(v271);
    let mut v274: u64 = v273
        .wrapping_add(2722745082800074888 as u64 as u64);
    let mut v275: u64 = v274 >> 4 as u64;
    let mut v276: u64 = v274 >> 3 as u64;
    let mut v277: u64 = v275
        ^ 4031819933589626857 as u64 as u64;
    let mut v278: u64 = v276
        & 1146110839538171858 as u64 as u64;
    let mut v279: u64 = v277.wrapping_add(v273);
    let mut v280: u64 = v279.wrapping_add(v278);
    let mut v281: u64 = v280 << 1 as u64;
    let mut v282: u64 = v281
        .wrapping_add(15828594372130447678 as u64 as u64);
    let mut v283: u64 = v282
        & 17086093337579263916 as u64 as u64;
    let mut v284: u64 = v280.wrapping_sub(v283);
    let mut v285: u64 = v284
        .wrapping_add(7233971818000079989 as u64 as u64);
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = (v286 as u64 >> 2 as u64)
        as u32;
    let mut v288: u32 = (v287 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v289: u32 = (v288 as u64
        ^ 67109504 as u64 as u64) as u32;
    let mut v290: u32 = ((v289 as u64) << 1 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64
        & 80110616 as u64 as u64) as u32;
    let mut v292: u32 = (v289 as u64)
        .wrapping_add(1114339950 as u64 as u64) as u32;
    let mut v293: u32 = (v292 as u64).wrapping_sub(v291 as u64)
        as u32;
    let mut v294: u32 = (v293 as u64
        ^ 575496782 as u64 as u64) as u32;
    let mut v295: u32 = ((v294 as u64) << 1 as u64)
        as u32;
    let mut v296: u32 = (v295 as u64
        & 349716736 as u64 as u64) as u32;
    let mut v297: u32 = (v294 as u64)
        .wrapping_add(175906946 as u64 as u64) as u32;
    let mut v298: u32 = (v297 as u64).wrapping_sub(v296 as u64)
        as u32;
    let mut v299: u64 = v285 >> 29 as u64;
    let mut v300: u64 = v285 >> 28 as u64;
    let mut v301: u64 = v299
        ^ 8214310579652839491 as u64 as u64;
    let mut v302: u64 = v3
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v303: u64 = temari_payload_read_sized::<4>(ctx, v302);
    let mut v304: u32 = v303 as u32;
    let mut v305: u64 = v285
        ^ 12835380941287987947 as u64 as u64;
    let mut v306: u64 = v300 & 60127936486 as u64 as u64;
    let mut v307: u64 = v306 ^ 39225552736 as u64 as u64;
    let mut v308: u64 = v305
        .wrapping_add(10232433478738919437 as u64 as u64);
    let mut v309: u64 = v308.wrapping_add(v301);
    let mut v310: u64 = v309.wrapping_add(v307);
    let mut v311: u64 = v310
        ^ 18260231700348923631 as u64 as u64;
    let mut v312: u64 = v310 << 1 as u64;
    let mut v313: u64 = v312
        & 18073719326988295646 as u64 as u64;
    let mut v314: u64 = v313.wrapping_add(v311);
    let mut v315: u64 = v314
        .wrapping_add(186512373360627985 as u64 as u64);
    let mut v316: u64 = v315 >> 9 as u64;
    let mut v317: u64 = v315 >> 8 as u64;
    let mut v318: u64 = v316
        ^ 6196811720020971437 as u64 as u64;
    let mut v319: u64 = v317
        & 71774859556265818 as u64 as u64;
    let mut v320: u64 = v318.wrapping_add(v314);
    let mut v321: u64 = v320.wrapping_add(v319);
    let mut v322: u64 = v321
        .wrapping_add(12436444727049208164 as u64 as u64);
    let mut v323: u64 = v322 >> 4 as u64;
    let mut v324: u64 = v322 >> 3 as u64;
    let mut v325: u64 = v323
        ^ 4023305442276397007 as u64 as u64;
    let mut v326: u64 = v324
        & 1129081856911712158 as u64 as u64;
    let mut v327: u64 = v325.wrapping_add(v321);
    let mut v328: u64 = v327.wrapping_add(v326);
    let mut v329: u64 = v328 << 1 as u64;
    let mut v330: u64 = v329
        .wrapping_add(2991220514263458602 as u64 as u64);
    let mut v331: u64 = v330
        & 3758177053498146090 as u64 as u64;
    let mut v332: u64 = v328.wrapping_sub(v331);
    let mut v333: u64 = v332
        .wrapping_add(10292227811521884202 as u64 as u64);
    let mut v334: u32 = v333 as u32;
    let mut v335: u32 = (v334 as u64 >> 2 as u64)
        as u32;
    let mut v336: u32 = (v335 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v337: u32 = (v336 as u64
        ^ 6300297 as u64 as u64) as u32;
    let mut v338: u32 = ((v337 as u64) << 1 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64
        & 1426482688 as u64 as u64) as u32;
    let mut v340: u32 = (v337 as u64)
        .wrapping_add(4204737296 as u64 as u64) as u32;
    let mut v341: u32 = (v340 as u64).wrapping_sub(v339 as u64)
        as u32;
    let mut v342: u32 = (v341 as u64
        ^ 3894356792 as u64 as u64) as u32;
    let mut v343: u32 = ((v342 as u64) << 1 as u64)
        as u32;
    let mut v344: u32 = (v343 as u64
        & 675234904 as u64 as u64) as u32;
    let mut v345: u32 = (v342 as u64)
        .wrapping_add(337617532 as u64 as u64) as u32;
    let mut v346: u32 = (v345 as u64).wrapping_sub(v344 as u64)
        as u32;
    let mut v347: u64 = v333 >> 29 as u64;
    let mut v348: u64 = v333 >> 28 as u64;
    let mut v349: u64 = v347
        ^ 9307821286280118336 as u64 as u64;
    let mut v350: u64 = v333
        ^ 13353530482230558270 as u64 as u64;
    let mut v351: u64 = v348 & 61639240940 as u64 as u64;
    let mut v352: u64 = v351
        ^ 18446744030473355135 as u64 as u64;
    let mut v353: u64 = v350
        .wrapping_add(9138922805792740984 as u64 as u64);
    let mut v354: u64 = v353.wrapping_add(v349);
    let mut v355: u64 = v354.wrapping_add(v352);
    let mut v356: u64 = v355
        ^ 11733844028081569663 as u64 as u64;
    let mut v357: u64 = v355 << 1 as u64;
    let mut v358: u64 = v357
        & 5020943982453587710 as u64 as u64;
    let mut v359: u64 = v358.wrapping_add(v356);
    let mut v360: u64 = v359
        .wrapping_add(6712900045627981953 as u64 as u64);
    let mut v361: u64 = v360 >> 11 as u64;
    let mut v362: u64 = v360 >> 10 as u64;
    let mut v363: u64 = v361
        ^ 8627766574557691188 as u64 as u64;
    let mut v364: u64 = v362
        & 15753775541123688 as u64 as u64;
    let mut v365: u64 = v363.wrapping_add(v359);
    let mut v366: u64 = v365.wrapping_add(v364);
    let mut v367: u64 = v366
        .wrapping_add(16531877544779842381 as u64 as u64);
    let mut v368: u64 = v367 >> 8 as u64;
    let mut v369: u64 = v367 >> 7 as u64;
    let mut v370: u64 = v368
        ^ 8071827467761950728 as u64 as u64;
    let mut v371: u64 = v369
        & 141361317047812078 as u64 as u64;
    let mut v372: u64 = v366
        .wrapping_add(8460050077017891653 as u64 as u64);
    let mut v373: u64 = v372.wrapping_add(v370);
    let mut v374: u64 = v373.wrapping_sub(v371);
    let mut v375: u64 = v374 << 1 as u64;
    let mut v376: u64 = v375
        & 16678313152432402246 as u64 as u64;
    let mut v377: u64 = v374.wrapping_sub(v376);
    let mut v378: u64 = v377
        .wrapping_add(8339156576216201123 as u64 as u64);
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = (v379 as u64 >> 2 as u64)
        as u32;
    let mut v381: u32 = (v380 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v382: u32 = (v381 as u64
        ^ 551621260 as u64 as u64) as u32;
    let mut v383: u32 = ((v382 as u64) << 1 as u64)
        as u32;
    let mut v384: u32 = (v383 as u64
        & 1195640576 as u64 as u64) as u32;
    let mut v385: u32 = (v382 as u64)
        .wrapping_add(3014559712 as u64 as u64) as u32;
    let mut v386: u32 = (v385 as u64).wrapping_sub(v384 as u64)
        as u32;
    let mut v387: u32 = (v386 as u64
        ^ 564338150 as u64 as u64) as u32;
    let mut v388: u32 = ((v387 as u64) << 1 as u64)
        as u32;
    let mut v389: u32 = (v388 as u64
        & 724486152 as u64 as u64) as u32;
    let mut v390: u32 = (v387 as u64)
        .wrapping_add(362243108 as u64 as u64) as u32;
    let mut v391: u32 = (v390 as u64).wrapping_sub(v389 as u64)
        as u32;
    let mut v392: u64 = v378
        ^ 16583545769156959929 as u64 as u64;
    let mut v393: u64 = v378 >> 30 as u64;
    let mut v394: u64 = v393
        ^ 18402829048455487787 as u64 as u64;
    let mut v395: u64 = v393 << 1 as u64;
    let mut v396: u64 = v395 & 34359704140 as u64 as u64;
    let mut v397: u64 = v396 ^ 30889228296 as u64 as u64;
    let mut v398: u64 = temari_payload_read_sized::<4>(ctx, v24);
    let mut v399: u64 = v392
        .wrapping_add(43915009809466074 as u64 as u64);
    let mut v400: u64 = v399.wrapping_add(v394);
    let mut v401: u64 = v400.wrapping_add(v397);
    let mut v402: u64 = v401 << 1 as u64;
    let mut v403: u64 = v402
        & 14612157087998493192 as u64 as u64;
    let mut v404: u64 = v401.wrapping_sub(v403);
    let mut v405: u64 = v404
        .wrapping_add(7306078543999246596 as u64 as u64);
    let mut v406: u64 = v405
        ^ 114048497459460 as u64 as u64;
    let mut v407: u64 = v405 >> 14 as u64;
    let mut v408: u64 = v407
        ^ 445927645507766 as u64 as u64;
    let mut v409: u64 = v408 & v406;
    let mut v410: u64 = v409 << 1 as u64;
    let mut v411: u64 = v410
        & 1614658812683142 as u64 as u64;
    let mut v412: u64 = v409.wrapping_sub(v411);
    let mut v413: u64 = v412 << 1 as u64;
    let mut v414: u64 = v413
        .wrapping_add(17185099037044810630 as u64 as u64);
    let mut v415: u64 = v414
        ^ 10558515044298259736 as u64 as u64;
    let mut v416: u64 = v414 << 1 as u64;
    let mut v417: u64 = v416
        & 18011508956684008764 as u64 as u64;
    let mut v418: u64 = v417
        ^ 15632338471088555276 as u64 as u64;
    let mut v419: u64 = v405 ^ v407;
    let mut v420: u64 = v419
        ^ 7306512225748537778 as u64 as u64;
    let mut v421: u64 = v420
        .wrapping_add(9440989595367547234 as u64 as u64);
    let mut v422: u64 = v421.wrapping_add(v415);
    let mut v423: u64 = v422.wrapping_add(v418);
    let mut v424: u64 = v423
        ^ 9223368557853204479 as u64 as u64;
    let mut v425: u64 = v423 << 1 as u64;
    let mut v426: u64 = v425
        & 18446737115706408958 as u64 as u64;
    let mut v427: u64 = v426.wrapping_add(v424);
    let mut v428: u64 = v427
        .wrapping_add(9223375515856347137 as u64 as u64);
    let mut v429: u64 = v428 >> 5 as u64;
    let mut v430: u64 = v428 >> 4 as u64;
    let mut v431: u64 = v429
        ^ 199851975117849617 as u64 as u64;
    let mut v432: u64 = v430
        & 753217554371147740 as u64 as u64;
    let mut v433: u64 = v427
        .wrapping_add(9023523540738497520 as u64 as u64);
    let mut v434: u64 = v433.wrapping_add(v431);
    let mut v435: u64 = v434.wrapping_sub(v432);
    let mut v436: u64 = v435 << 1 as u64;
    let mut v437: u64 = v436
        & 9292627361240672278 as u64 as u64;
    let mut v438: u64 = v435.wrapping_sub(v437);
    let mut v439: u64 = v438
        .wrapping_add(4646313680620336139 as u64 as u64);
    let mut v440: u32 = v439 as u32;
    let mut v441: u32 = (v440 as u64 >> 2 as u64)
        as u32;
    let mut v442: u32 = (v441 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v443: u32 = (v442 as u64
        ^ 123802368 as u64 as u64) as u32;
    let mut v444: u32 = ((v443 as u64) << 1 as u64)
        as u32;
    let mut v445: u32 = (v444 as u64
        & 42075648 as u64 as u64) as u32;
    let mut v446: u32 = (v443 as u64)
        .wrapping_add(290784018 as u64 as u64) as u32;
    let mut v447: u32 = (v446 as u64).wrapping_sub(v445 as u64)
        as u32;
    let mut v448: u32 = (v447 as u64
        ^ 1393000722 as u64 as u64) as u32;
    let mut v449: u32 = ((v448 as u64) << 1 as u64)
        as u32;
    let mut v450: u32 = (v449 as u64
        & 1870227986 as u64 as u64) as u32;
    let mut v451: u32 = (v448 as u64)
        .wrapping_add(3082597739 as u64 as u64) as u32;
    let mut v452: u32 = (v451 as u64).wrapping_sub(v450 as u64)
        as u32;
    let mut v453: u64 = v439
        ^ 4646313680620336139 as u64 as u64;
    let mut v454: u64 = v453
        .wrapping_add(6547238466763057019 as u64 as u64);
    let mut v455: u64 = v454
        ^ 18039711529727688631 as u64 as u64;
    let mut v456: u64 = v454 << 1 as u64;
    let mut v457: u64 = v456
        & 17632678985745825646 as u64 as u64;
    let mut v458: u64 = v457.wrapping_add(v455);
    let mut v459: u64 = v458
        .wrapping_add(407032543981862985 as u64 as u64);
    let mut v460: u64 = v459 >> 30 as u64;
    let mut v461: u64 = v460
        ^ 1441435627807084576 as u64 as u64;
    let mut v462: u64 = v460 << 1 as u64;
    let mut v463: u64 = v462 & 25701572542 as u64 as u64;
    let mut v464: u64 = v461.wrapping_add(v458);
    let mut v465: u64 = v464.wrapping_sub(v463);
    let mut v466: u64 = v465
        .wrapping_add(17412340989884330025 as u64 as u64);
    let mut v467: u64 = v466 >> 8 as u64;
    let mut v468: u64 = v466 >> 7 as u64;
    let mut v469: u64 = v467
        ^ 9222808536474448371 as u64 as u64;
    let mut v470: u64 = v469.wrapping_add(v465);
    let mut v471: u64 = v468
        & 142988187315200998 as u64 as u64;
    let mut v472: u64 = v470.wrapping_add(v471);
    let mut v473: u64 = v472
        .wrapping_add(8189532453409881654 as u64 as u64);
    let mut v474: u64 = v473 >> 5 as u64;
    let mut v475: u64 = v473 >> 4 as u64;
    let mut v476: u64 = v474 ^ 269291072 as u64 as u64;
    let mut v477: u64 = v476.wrapping_add(v472);
    let mut v478: u64 = v475 & 3756385150 as u64 as u64;
    let mut v479: u64 = v477.wrapping_sub(v478);
    let mut v480: u32 = v479 as u32;
    let mut v481: u32 = (v480 as u64)
        .wrapping_add(1241149430 as u64 as u64) as u32;
    let mut v482: u32 = ((v481 as u64) << 1 as u64)
        as u32;
    let mut v483: u32 = (v482 as u64
        & 4244797292 as u64 as u64) as u32;
    let mut v484: u32 = (v481 as u64).wrapping_sub(v483 as u64)
        as u32;
    let mut v485: u32 = (v484 as u64)
        .wrapping_add(4269882294 as u64 as u64) as u32;
    let mut v486: u32 = (v485 as u64 >> 2 as u64)
        as u32;
    let mut v487: u32 = (v486 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v488: u32 = (v487 as u64
        ^ 723718668 as u64 as u64) as u32;
    let mut v489: u32 = ((v488 as u64) << 1 as u64)
        as u32;
    let mut v490: u32 = (v489 as u64
        & 1594106650 as u64 as u64) as u32;
    let mut v491: u32 = (v488 as u64)
        .wrapping_add(4019083711 as u64 as u64) as u32;
    let mut v492: u32 = (v491 as u64).wrapping_sub(v490 as u64)
        as u32;
    let mut v493: u32 = (v492 as u64
        ^ 3952070061 as u64 as u64) as u32;
    let mut v494: u32 = ((v493 as u64) << 1 as u64)
        as u32;
    let mut v495: u32 = (v494 as u64
        & 2005743142 as u64 as u64) as u32;
    let mut v496: u64 = v3
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v497: u64 = temari_payload_read_sized::<8>(ctx, v496);
    let mut v498: u64 = v497
        .wrapping_add(4294967294 as u64 as u64);
    let mut v499: u64 = v498 & 4294967295 as u64 as u64;
    let mut v500: u64 = v1 ^ v48;
    let mut v501: u32 = v500 as u32;
    let mut v502: u32 = (v207 as u64 ^ v501 as u64) as u32;
    let mut v503: u32 = (v502 as u64 ^ v391 as u64) as u32;
    let mut v504: u32 = (v503 as u64 ^ v252 as u64) as u32;
    let mut v505: u32 = (v504 as u64 ^ v244 as u64) as u32;
    let mut v506: u32 = (v505 as u64 ^ v379 as u64) as u32;
    let mut v507: u32 = (v506 as u64
        ^ 2929202916 as u64 as u64) as u32;
    let mut v508: u64 = v507 as u64;
    let mut v509: u64 = v3
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v509, v508);
    let mut v511: u32 = (v194 as u64 ^ v304 as u64) as u32;
    let mut v512: u32 = (v511 as u64 ^ v188 as u64) as u32;
    let mut v513: u32 = (v512 as u64 ^ v298 as u64) as u32;
    let mut v514: u32 = (v513 as u64 ^ v452 as u64) as u32;
    let mut v515: u32 = (v514 as u64 ^ v286 as u64) as u32;
    let mut v516: u32 = (v515 as u64 ^ v440 as u64) as u32;
    let mut v517: u32 = (v516 as u64
        ^ 3233464940 as u64 as u64) as u32;
    let mut v518: u64 = v517 as u64;
    let mut v519: u32 = (v493 as u64)
        .wrapping_add(3150355219 as u64 as u64) as u32;
    let mut v520: u32 = (v519 as u64).wrapping_sub(v495 as u64)
        as u32;
    let mut v521: u32 = (v520 as u64 ^ v485 as u64) as u32;
    let mut v522: u64 = v521 as u64;
    let mut v523: u64 = v3
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v524: u64 = temari_payload_read_sized::<8>(ctx, v523);
    let mut v525: u64 = temari_payload_read_sized::<4>(ctx, v110);
    let mut v526: u64 = v525 ^ v398;
    let mut v527: u64 = v524
        .wrapping_add(9 as u64 as u64);
    let mut v528: u64 = temari_payload_read_sized::<1>(ctx, v527);
    let mut v529: u64 = temari_payload_read_sized::<4>(ctx, v126);
    let mut v530: u64 = v526 ^ v529;
    let mut v531: u64 = v530 ^ v333;
    let mut v532: u32 = v531 as u32;
    let mut v533: u32 = (v346 as u64 ^ v532 as u64) as u32;
    let mut v534: u32 = (v533 as u64 ^ v521 as u64) as u32;
    let mut v535: u32 = (v534 as u64
        ^ 2337266126 as u64 as u64) as u32;
    let mut v536: u64 = v535 as u64;
    let mut v537: u64 = v528
        .wrapping_add(4 as u64 as u64);
    let mut v538: u64 = v537 & 15 as u64 as u64;
    let mut v539: u64 = v538.wrapping_add(v524);
    let mut v540: u64 = temari_payload_read_sized::<1>(ctx, v539);
    let mut v541: u64 = v540
        .wrapping_add(12 as u64 as u64);
    let mut v542: u64 = v541 & 15 as u64 as u64;
    let mut v543: u64 = v542.wrapping_add(v524);
    let mut v544: u64 = temari_payload_read_sized::<1>(ctx, v543);
    let mut v545: u64 = v544
        .wrapping_add(15 as u64 as u64);
    let mut v546: u64 = v545 & 15 as u64 as u64;
    let mut v547: u64 = v3
        .wrapping_add(18446744073709551496 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v547, v524);
    let mut v549: u64 = v546.wrapping_add(v524);
    let mut v550: u64 = temari_payload_read_sized::<1>(ctx, v549);
    let mut v551: u64 = v550
        .wrapping_add(15 as u64 as u64);
    let mut v552: u64 = v551 & 15 as u64 as u64;
    let mut v553: u64 = v551 << 1 as u64;
    let mut v554: u64 = v553 & 2 as u64 as u64;
    let mut v555: u64 = v552.wrapping_sub(v554);
    let mut v556: u32 = v555 as u32;
    let mut v557: u32 = (v556 as u64)
        .wrapping_add(49 as u64 as u64) as u32;
    let mut v558: u32 = (v557 as u64
        ^ 3721198171 as u64 as u64) as u32;
    let mut v559: u32 = ((v557 as u64) << 1 as u64)
        as u32;
    let mut v560: u32 = (v559 as u64
        & 212 as u64 as u64) as u32;
    let mut v561: u32 = (v560 as u64
        ^ 64 as u64 as u64) as u32;
    let mut v562: u32 = (v558 as u64)
        .wrapping_add(1395589758 as u64 as u64) as u32;
    let mut v563: u32 = (v562 as u64).wrapping_add(v561 as u64)
        as u32;
    let mut v564: u64 = v563 as u64;
    temari_payload_write_sized::<4>(ctx, v24, v564);
    let mut v566: u64 = v497 << 32 as u64;
    let mut v567: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v568: u64 = (v566 as i64 >> 30 as u64)
        as u64;
    let mut v569: u64 = v567.wrapping_add(v568);
    let mut v570: u64 = temari_payload_read_sized::<4>(ctx, v569);
    let mut v571: u64 = v570 << 32 as u64;
    let mut v572: u64 = (v571 as i64 >> 32 as u64)
        as u64;
    let mut v573: u64 = p1
        .wrapping_add(4011413 as u64 as u64);
    let mut v574: u64 = v572.wrapping_add(v573);
    let mut v575: u8 = ((v574 < v573) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v576: u64 = (18446744073705540202 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v577: u64 = v576 ^ v572;
    let mut v578: u64 = v574 ^ v573;
    let mut v579: u64 = v578 & v577;
    let mut v580: u8 = ((v574 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v581: u8 = v574 as u8;
    let mut v582: u8 = (v581 as u64 >> 4 as u64)
        as u8;
    let mut v583: u8 = (v582 as u64 ^ v581 as u64) as u8;
    let mut v584: u8 = (v583 as u64 >> 2 as u64)
        as u8;
    let mut v585: u8 = (v584 as u64 ^ v583 as u64) as u8;
    let mut v586: u8 = (v585 as u64 >> 1 as u64)
        as u8;
    let mut v587: u8 = (v586 as u64 ^ v585 as u64) as u8;
    *p0 = v572;
    *v219 = 4294967296 as u64 as u64;
    *v0 = v574;
    *v218 = v522;
    *v217 = 3050606019 as u64 as u64;
    *v216 = v499;
    *v2 = v3;
    *v4 = v5;
    *v215 = 1868685426 as u64 as u64;
    *v214 = v508;
    *v6 = v351;
    *v8 = v536;
    *v213 = v245;
    *v212 = v253;
    *v211 = v463;
    *v210 = v518;
    let mut v604: u8 = ((v587 as u64) << 2 as u64)
        as u8;
    let mut v605: u8 = (v604 as u64
        & 4 as u64 as u64) as u8;
    let mut v606: u8 = v575;
    let mut v607: u8 = (v605 as u64 | v606 as u64) as u8;
    let mut v608: u8 = (v607 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v609: u64 = v608 as u64;
    let mut v610: u64 = (if v580 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v611: u64 = v574 >> 56 as u64;
    let mut v612: u64 = v611 & 128 as u64 as u64;
    let mut v613: u64 = v579 >> 52 as u64;
    let mut v614: u64 = v613 & 2048 as u64 as u64;
    let mut v615: u64 = v612 | v610;
    let mut v616: u64 = v615 | v614;
    let mut v617: u64 = v616 | v609;
    *v209 = v617;
    *v208 = 2245 as u64 as u64;
    let mut v620: u64 = v574.wrapping_sub(p1);
    return v620;
}
pub(crate) unsafe fn temari_payload_block_3d4300(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v4: u64 = *v3;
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
    let mut v24: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v24, v6);
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<4>(ctx, v26);
    let mut v28: u64 = v12
        .wrapping_add(2426281870 as u64 as u64);
    let mut v29: u64 = v28 & 4294967295 as u64 as u64;
    let mut v30: u64 = v8
        .wrapping_add(18446744073709551496 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31.wrapping_add(v29);
    let mut v33: u64 = temari_payload_read_sized::<1>(ctx, v32);
    let mut v34: u64 = v33 & 255 as u64 as u64;
    let mut v35: u32 = v27 as u32;
    let mut v36: u8 = ((v35 < 821820648 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v38: u64 = v36 as u64;
    temari_payload_write_sized::<4>(ctx, v37, v38);
    let mut v40: u64 = v34 ^ 2089287679 as u64 as u64;
    let mut v41: u64 = v33 << 1 as u64;
    let mut v42: u64 = v41 & 510 as u64 as u64;
    let mut v43: u64 = v40.wrapping_add(v42);
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = (v44 as u64)
        .wrapping_mul(16458462 as u64 as u64) as u32;
    let mut v46: u32 = (v44 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v47: u32 = (v45 as u64)
        .wrapping_add(17507038 as u64 as u64) as u32;
    let mut v48: u32 = (v47 as u64
        & 22644926 as u64 as u64) as u32;
    let mut v49: u32 = (v46 as u64).wrapping_sub(v48 as u64) as u32;
    let mut v50: u32 = (v49 as u64)
        .wrapping_add(456283598 as u64 as u64) as u32;
    let mut v51: u32 = v4 as u32;
    let mut v52: u32 = (v50 as u64 ^ v51 as u64) as u32;
    let mut v53: u32 = (v52 as u64
        ^ 103068925 as u64 as u64) as u32;
    let mut v54: u32 = v12 as u32;
    let mut v55: u32 = (v54 as u64)
        .wrapping_add(2426281870 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64).wrapping_add(v53 as u64) as u32;
    let mut v57: u32 = (v56 as u64
        ^ 3152534747 as u64 as u64) as u32;
    let mut v58: u32 = ((v56 as u64) << 1 as u64)
        as u32;
    let mut v59: u32 = (v58 as u64
        & 2010102198 as u64 as u64) as u32;
    let mut v60: u32 = (v59 as u64).wrapping_add(v57 as u64) as u32;
    let mut v61: u32 = (v60 as u64)
        .wrapping_add(1142432549 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64 >> 16 as u64)
        as u32;
    let mut v63: u32 = (v62 as u64
        ^ 2717909640 as u64 as u64) as u32;
    let mut v64: u32 = (v61 as u64 >> 15 as u64)
        as u32;
    let mut v65: u32 = (v64 as u64
        & 129774 as u64 as u64) as u32;
    let mut v66: u32 = (v63 as u64).wrapping_add(v60 as u64) as u32;
    let mut v67: u32 = (v66 as u64).wrapping_sub(v65 as u64) as u32;
    let mut v68: u32 = (v67 as u64)
        .wrapping_add(2719490205 as u64 as u64) as u32;
    let mut v69: u32 = (v68 as u64 >> 8 as u64)
        as u32;
    let mut v70: u32 = (v69 as u64
        ^ 3174658931 as u64 as u64) as u32;
    let mut v71: u32 = (v70 as u64).wrapping_add(v67 as u64) as u32;
    let mut v72: u32 = (v68 as u64 >> 7 as u64)
        as u32;
    let mut v73: u32 = (v72 as u64
        & 7530214 as u64 as u64) as u32;
    let mut v74: u32 = (v71 as u64).wrapping_add(v73 as u64) as u32;
    let mut v75: u32 = ((v74 as u64) << 1 as u64)
        as u32;
    let mut v76: u32 = (v75 as u64)
        .wrapping_add(1237146196 as u64 as u64) as u32;
    let mut v77: u32 = (v76 as u64
        & 1748602778 as u64 as u64) as u32;
    let mut v78: u32 = (v74 as u64)
        .wrapping_add(419132663 as u64 as u64) as u32;
    let mut v79: u32 = (v78 as u64).wrapping_sub(v77 as u64) as u32;
    let mut v80: u32 = (v79 as u64 >> 2 as u64)
        as u32;
    let mut v81: u32 = (v80 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64
        ^ 572653576 as u64 as u64) as u32;
    let mut v83: u32 = ((v82 as u64) << 1 as u64)
        as u32;
    let mut v84: u32 = (v83 as u64
        & 1589642240 as u64 as u64) as u32;
    let mut v85: u32 = (v82 as u64)
        .wrapping_add(1063798290 as u64 as u64) as u32;
    let mut v86: u32 = (v85 as u64).wrapping_sub(v84 as u64) as u32;
    let mut v87: u32 = (v86 as u64
        ^ 459883281 as u64 as u64) as u32;
    let mut v88: u32 = (v79 as u64
        ^ 874301389 as u64 as u64) as u32;
    let mut v89: u32 = ((v88 as u64) << 1 as u64)
        as u32;
    let mut v90: u32 = (v89 as u64)
        .wrapping_add(2565602412 as u64 as u64) as u32;
    let mut v91: u32 = ((v87 as u64) << 1 as u64)
        as u32;
    let mut v92: u32 = (v90 as u64
        & 3830998506 as u64 as u64) as u32;
    let mut v93: u32 = (v88 as u64).wrapping_sub(v92 as u64) as u32;
    let mut v94: u32 = (v93 as u64)
        .wrapping_add(3198300459 as u64 as u64) as u32;
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v96, v95);
    let mut v98: u32 = (v91 as u64
        & 163725080 as u64 as u64) as u32;
    let mut v99: u32 = (v94 as u64 >> 2 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64
        ^ 662909577 as u64 as u64) as u32;
    let mut v102: u32 = ((v101 as u64) << 1 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64
        & 436207618 as u64 as u64) as u32;
    let mut v104: u32 = (v89 as u64)
        .wrapping_add(836237528 as u64 as u64) as u32;
    let mut v105: u32 = (v104 as u64
        & 2051884134 as u64 as u64) as u32;
    let mut v106: u32 = (v88 as u64).wrapping_sub(v105 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64)
        .wrapping_add(3591544479 as u64 as u64) as u32;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v109, v108);
    let mut v111: u32 = (v87 as u64)
        .wrapping_add(83697564 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64).wrapping_sub(v98 as u64)
        as u32;
    let mut v113: u64 = v112 as u64;
    let mut v114: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v114, v113);
    let mut v116: u32 = (v107 as u64 >> 2 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v118: u32 = (v117 as u64
        ^ 228589952 as u64 as u64) as u32;
    let mut v119: u32 = (v101 as u64)
        .wrapping_add(218942577 as u64 as u64) as u32;
    let mut v120: u32 = (v119 as u64).wrapping_sub(v103 as u64)
        as u32;
    let mut v121: u32 = ((v118 as u64) << 1 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64
        & 1233397258 as u64 as u64) as u32;
    let mut v123: u32 = (v118 as u64)
        .wrapping_add(4107935573 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64).wrapping_sub(v122 as u64)
        as u32;
    let mut v125: u32 = (v50 as u64 ^ v107 as u64) as u32;
    let mut v126: u32 = (v125 as u64
        ^ 1032480364 as u64 as u64) as u32;
    let mut v127: u32 = (v55 as u64).wrapping_add(v126 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64
        ^ 3094993276 as u64 as u64) as u32;
    let mut v129: u32 = ((v127 as u64) << 1 as u64)
        as u32;
    let mut v130: u32 = (v129 as u64
        & 1895019256 as u64 as u64) as u32;
    let mut v131: u32 = (v130 as u64).wrapping_add(v128 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64)
        .wrapping_add(1199974020 as u64 as u64) as u32;
    let mut v133: u32 = (v120 as u64
        ^ 84708467 as u64 as u64) as u32;
    let mut v134: u32 = ((v133 as u64) << 1 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64
        & 2302674718 as u64 as u64) as u32;
    let mut v136: u32 = (v133 as u64)
        .wrapping_add(1152159663 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64).wrapping_sub(v135 as u64)
        as u32;
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v139, v138);
    let mut v141: u32 = (v132 as u64 >> 16 as u64)
        as u32;
    let mut v142: u32 = (v141 as u64
        ^ 67245074 as u64 as u64) as u32;
    let mut v143: u32 = (v142 as u64).wrapping_add(v131 as u64)
        as u32;
    let mut v144: u32 = (v132 as u64 >> 15 as u64)
        as u32;
    let mut v145: u32 = (v144 as u64
        & 120794 as u64 as u64) as u32;
    let mut v146: u32 = (v143 as u64).wrapping_sub(v145 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64)
        .wrapping_add(1132728946 as u64 as u64) as u32;
    let mut v148: u32 = (v147 as u64 >> 8 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64
        ^ 4261146586 as u64 as u64) as u32;
    let mut v150: u32 = (v149 as u64).wrapping_add(v146 as u64)
        as u32;
    let mut v151: u32 = (v147 as u64 >> 7 as u64)
        as u32;
    let mut v152: u32 = (v151 as u64
        & 33021876 as u64 as u64) as u32;
    let mut v153: u32 = (v150 as u64).wrapping_add(v152 as u64)
        as u32;
    let mut v154: u32 = (v153 as u64)
        .wrapping_add(228208429 as u64 as u64) as u32;
    let mut v155: u32 = (v153 as u64)
        .wrapping_add(1166549656 as u64 as u64) as u32;
    let mut v156: u32 = (v124 as u64
        ^ 1951612493 as u64 as u64) as u32;
    let mut v157: u32 = ((v156 as u64) << 1 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64
        & 421305074 as u64 as u64) as u32;
    let mut v159: u32 = (v156 as u64)
        .wrapping_add(2358136185 as u64 as u64) as u32;
    let mut v160: u32 = (v159 as u64).wrapping_sub(v158 as u64)
        as u32;
    let mut v161: u64 = v160 as u64;
    let mut v162: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v162, v161);
    let mut v164: u32 = (v155 as u64 >> 2 as u64)
        as u32;
    let mut v165: u32 = (v155 as u64 >> 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        & 805359822 as u64 as u64) as u32;
    let mut v167: u32 = (v164 as u64)
        .wrapping_add(402679911 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64).wrapping_sub(v166 as u64)
        as u32;
    let mut v169: u32 = (v168 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v170: u32 = (v169 as u64
        ^ 702554637 as u64 as u64) as u32;
    let mut v171: u32 = ((v170 as u64) << 1 as u64)
        as u32;
    let mut v172: u32 = (v171 as u64
        & 1535378434 as u64 as u64) as u32;
    let mut v173: u32 = (v170 as u64)
        .wrapping_add(768262691 as u64 as u64) as u32;
    let mut v174: u32 = (v173 as u64).wrapping_sub(v172 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64
        ^ 229277737 as u64 as u64) as u32;
    let mut v176: u32 = ((v175 as u64) << 1 as u64)
        as u32;
    let mut v177: u32 = (v176 as u64
        & 299239946 as u64 as u64) as u32;
    let mut v178: u32 = (v175 as u64)
        .wrapping_add(149652805 as u64 as u64) as u32;
    let mut v179: u32 = (v178 as u64).wrapping_sub(v177 as u64)
        as u32;
    let mut v180: u32 = ((v153 as u64) << 1 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64)
        .wrapping_add(603734428 as u64 as u64) as u32;
    let mut v182: u32 = (v181 as u64
        & 1391225222 as u64 as u64) as u32;
    let mut v183: u32 = (v154 as u64).wrapping_sub(v182 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64)
        .wrapping_add(2916755044 as u64 as u64) as u32;
    let mut v185: u64 = v184 as u64;
    let mut v186: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v186, v185);
    let mut v188: u32 = (v184 as u64 >> 2 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v190: u32 = (v189 as u64
        ^ 255930508 as u64 as u64) as u32;
    let mut v191: u32 = ((v190 as u64) << 1 as u64)
        as u32;
    let mut v192: u32 = (v191 as u64
        & 263442 as u64 as u64) as u32;
    let mut v193: u32 = (v190 as u64)
        .wrapping_add(1491691 as u64 as u64) as u32;
    let mut v194: u32 = (v193 as u64).wrapping_sub(v192 as u64)
        as u32;
    let mut v195: u32 = (v180 as u64)
        .wrapping_add(1021853192 as u64 as u64) as u32;
    let mut v196: u32 = (v195 as u64
        & 1199073696 as u64 as u64) as u32;
    let mut v197: u32 = (v154 as u64).wrapping_sub(v196 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64)
        .wrapping_add(4103480487 as u64 as u64) as u32;
    let mut v199: u64 = v198 as u64;
    let mut v200: u32 = (v194 as u64
        ^ 193325 as u64 as u64) as u32;
    let mut v201: u32 = ((v200 as u64) << 1 as u64)
        as u32;
    let mut v202: u32 = (v201 as u64
        & 1412358188 as u64 as u64) as u32;
    let mut v203: u32 = (v200 as u64)
        .wrapping_add(706211862 as u64 as u64) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_sub(v202 as u64)
        as u32;
    let mut v205: u32 = (v50 as u64 ^ v198 as u64) as u32;
    let mut v206: u32 = (v205 as u64
        ^ 588312719 as u64 as u64) as u32;
    let mut v207: u32 = (v55 as u64).wrapping_add(v206 as u64)
        as u32;
    let mut v208: u32 = (v207 as u64
        ^ 3849319935 as u64 as u64) as u32;
    let mut v209: u32 = ((v207 as u64) << 1 as u64)
        as u32;
    let mut v210: u32 = (v209 as u64
        & 3403672574 as u64 as u64) as u32;
    let mut v211: u32 = (v210 as u64).wrapping_add(v208 as u64)
        as u32;
    let mut v212: u32 = (v211 as u64)
        .wrapping_add(445647361 as u64 as u64) as u32;
    let mut v213: u32 = (v155 as u64 ^ v179 as u64) as u32;
    let mut v214: u32 = (v213 as u64
        ^ 158057799 as u64 as u64) as u32;
    let mut v215: u32 = ((v214 as u64) << 1 as u64)
        as u32;
    let mut v216: u32 = (v215 as u64
        & 1209468228 as u64 as u64) as u32;
    let mut v217: u32 = (v214 as u64)
        .wrapping_add(604734114 as u64 as u64) as u32;
    let mut v218: u32 = (v217 as u64).wrapping_sub(v216 as u64)
        as u32;
    let mut v219: u32 = (v212 as u64 >> 16 as u64)
        as u32;
    let mut v220: u32 = (v219 as u64
        ^ 2684518656 as u64 as u64) as u32;
    let mut v221: u32 = (v220 as u64).wrapping_add(v211 as u64)
        as u32;
    let mut v222: u32 = (v212 as u64 >> 15 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64
        & 65022 as u64 as u64) as u32;
    let mut v224: u32 = (v221 as u64).wrapping_sub(v223 as u64)
        as u32;
    let mut v225: u32 = (v224 as u64)
        .wrapping_add(2056096001 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64 >> 8 as u64)
        as u32;
    let mut v227: u32 = (v226 as u64
        ^ 4226729983 as u64 as u64) as u32;
    let mut v228: u32 = (v227 as u64).wrapping_add(v224 as u64)
        as u32;
    let mut v229: u32 = (v225 as u64 >> 7 as u64)
        as u32;
    let mut v230: u32 = (v229 as u64
        & 31297534 as u64 as u64) as u32;
    let mut v231: u32 = (v228 as u64).wrapping_add(v230 as u64)
        as u32;
    let mut v232: u32 = ((v231 as u64) << 1 as u64)
        as u32;
    let mut v233: u32 = (v232 as u64)
        .wrapping_add(2101182980 as u64 as u64) as u32;
    let mut v234: u32 = (v233 as u64
        & 1638943276 as u64 as u64) as u32;
    let mut v235: u32 = (v231 as u64)
        .wrapping_add(2943804952 as u64 as u64) as u32;
    let mut v236: u32 = (v235 as u64).wrapping_sub(v234 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64 >> 2 as u64)
        as u32;
    let mut v238: u32 = (v237 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v239: u32 = (v238 as u64
        ^ 247669252 as u64 as u64) as u32;
    let mut v240: u32 = ((v239 as u64) << 1 as u64)
        as u32;
    let mut v241: u32 = (v240 as u64
        & 172245264 as u64 as u64) as u32;
    let mut v242: u32 = (v239 as u64)
        .wrapping_add(1160439018 as u64 as u64) as u32;
    let mut v243: u32 = (v242 as u64).wrapping_sub(v241 as u64)
        as u32;
    let mut v244: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v245: u64 = temari_payload_read_sized::<4>(ctx, v244);
    let mut v246: u64 = temari_payload_read_sized::<4>(ctx, v114);
    let mut v247: u64 = v246 ^ v245;
    let mut v248: u32 = v247 as u32;
    let mut v249: u32 = (v243 as u64
        ^ 2548810923 as u64 as u64) as u32;
    let mut v250: u32 = ((v249 as u64) << 1 as u64)
        as u32;
    let mut v251: u32 = (v250 as u64
        & 387842074 as u64 as u64) as u32;
    let mut v252: u32 = (v249 as u64)
        .wrapping_add(2341404685 as u64 as u64) as u32;
    let mut v253: u32 = (v252 as u64).wrapping_sub(v251 as u64)
        as u32;
    let mut v254: u32 = (v236 as u64
        ^ 819471638 as u64 as u64) as u32;
    let mut v255: u64 = v254 as u64;
    let mut v256: u32 = ((v254 as u64) << 1 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64)
        .wrapping_add(418118764 as u64 as u64) as u32;
    let mut v258: u32 = (v257 as u64
        & 370768408 as u64 as u64) as u32;
    let mut v259: u32 = (v254 as u64).wrapping_sub(v258 as u64)
        as u32;
    let mut v260: u32 = (v259 as u64)
        .wrapping_add(1468185410 as u64 as u64) as u32;
    let mut v261: u64 = v260 as u64;
    temari_payload_write_sized::<4>(ctx, v114, v261);
    let mut v263: u32 = (v260 as u64 >> 2 as u64)
        as u32;
    let mut v264: u32 = (v263 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v265: u32 = (v264 as u64
        ^ 792932364 as u64 as u64) as u32;
    let mut v266: u32 = ((v265 as u64) << 1 as u64)
        as u32;
    let mut v267: u32 = (v266 as u64
        & 1229324298 as u64 as u64) as u32;
    let mut v268: u32 = (v265 as u64)
        .wrapping_add(883673109 as u64 as u64) as u32;
    let mut v269: u32 = (v268 as u64).wrapping_sub(v267 as u64)
        as u32;
    let mut v270: u32 = (v218 as u64 ^ v248 as u64) as u32;
    let mut v271: u32 = (v270 as u64 ^ v253 as u64) as u32;
    let mut v272: u32 = (v271 as u64 ^ v79 as u64) as u32;
    let mut v273: u32 = (v272 as u64 ^ v236 as u64) as u32;
    let mut v274: u32 = (v273 as u64
        ^ 1958561826 as u64 as u64) as u32;
    let mut v275: u64 = v274 as u64;
    temari_payload_write_sized::<4>(ctx, v244, v275);
    let mut v277: u32 = (v269 as u64
        ^ 1362350597 as u64 as u64) as u32;
    let mut v278: u32 = ((v277 as u64) << 1 as u64)
        as u32;
    let mut v279: u32 = (v278 as u64
        & 1051992950 as u64 as u64) as u32;
    let mut v280: u64 = v12.wrapping_add(1 as u64 as u64);
    let mut v281: u64 = v280 & 4294967295 as u64 as u64;
    let mut v282: u32 = (v54 as u64)
        .wrapping_add(3248102519 as u64 as u64) as u32;
    let mut v283: u8 = ((v282 < 821820648 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v284: u32 = (v198 as u64 >> 2 as u64)
        as u32;
    let mut v285: u32 = (v284 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v286: u32 = (v285 as u64
        ^ 564265481 as u64 as u64) as u32;
    let mut v287: u32 = ((v286 as u64) << 1 as u64)
        as u32;
    let mut v288: u32 = (v287 as u64
        & 386146328 as u64 as u64) as u32;
    let mut v289: u32 = (v286 as u64)
        .wrapping_add(194384942 as u64 as u64) as u32;
    let mut v290: u32 = (v289 as u64).wrapping_sub(v288 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64
        ^ 42439722 as u64 as u64) as u32;
    let mut v292: u32 = ((v291 as u64) << 1 as u64)
        as u32;
    let mut v293: u32 = (v292 as u64
        & 379372080 as u64 as u64) as u32;
    let mut v294: u64 = v12 & 4294967040 as u64 as u64;
    let mut v295: u64 = temari_payload_read_sized::<4>(ctx, v37);
    let mut v296: u64 = v283 as u64;
    let mut v297: u64 = v295 & 255 as u64 as u64;
    let mut v298: u64 = v297 ^ v296;
    let mut v299: u64 = v298 | v294;
    let mut v300: u64 = temari_payload_read_sized::<4>(ctx, v26);
    let mut v301: u32 = (v291 as u64)
        .wrapping_add(189688088 as u64 as u64) as u32;
    let mut v302: u32 = (v301 as u64).wrapping_sub(v293 as u64)
        as u32;
    let mut v303: u8 = ((v297 == v296) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v304: u32 = v300 as u32;
    let mut v305: u8 = ((v282 < v304) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v306: u64 = v305 as u64;
    let mut v307: u64 = if v303 as i32 != 0 { v306 } else { v295 };
    let mut v308: u64 = v307 & 4294967295 as u64 as u64;
    let mut v309: u32 = (v277 as u64)
        .wrapping_add(526045627 as u64 as u64) as u32;
    let mut v310: u32 = (v309 as u64).wrapping_sub(v279 as u64)
        as u32;
    let mut v311: u32 = (v256 as u64)
        .wrapping_add(30931160 as u64 as u64) as u32;
    let mut v312: u32 = (v311 as u64
        & 219210052 as u64 as u64) as u32;
    let mut v313: u32 = (v254 as u64).wrapping_sub(v312 as u64)
        as u32;
    let mut v314: u32 = (v313 as u64)
        .wrapping_add(2675207438 as u64 as u64) as u32;
    let mut v315: u64 = v314 as u64;
    let mut v316: u64 = temari_payload_read_sized::<4>(ctx, v96);
    let mut v317: u64 = v316 ^ v21;
    let mut v318: u64 = temari_payload_read_sized::<4>(ctx, v139);
    let mut v319: u64 = v317 ^ v318;
    let mut v320: u64 = temari_payload_read_sized::<4>(ctx, v186);
    let mut v321: u64 = v319 ^ v320;
    let mut v322: u32 = (v314 as u64 >> 2 as u64)
        as u32;
    let mut v323: u32 = (v322 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v324: u32 = (v323 as u64
        ^ 157421829 as u64 as u64) as u32;
    let mut v325: u32 = ((v324 as u64) << 1 as u64)
        as u32;
    let mut v326: u32 = (v325 as u64
        & 29770752 as u64 as u64) as u32;
    let mut v327: u32 = (v324 as u64)
        .wrapping_add(16493058 as u64 as u64) as u32;
    let mut v328: u32 = (v327 as u64).wrapping_sub(v326 as u64)
        as u32;
    let mut v329: u64 = temari_payload_read_sized::<4>(ctx, v114);
    let mut v330: u64 = temari_payload_read_sized::<4>(ctx, v109);
    let mut v331: u64 = v330 ^ v16;
    let mut v332: u32 = (v328 as u64
        ^ 8367651 as u64 as u64) as u32;
    let mut v333: u32 = ((v332 as u64) << 1 as u64)
        as u32;
    let mut v334: u32 = (v333 as u64
        & 2994782482 as u64 as u64) as u32;
    let mut v335: u32 = (v332 as u64)
        .wrapping_add(1498439881 as u64 as u64) as u32;
    let mut v336: u32 = (v335 as u64).wrapping_sub(v334 as u64)
        as u32;
    let mut v337: u64 = temari_payload_read_sized::<4>(ctx, v162);
    let mut v338: u64 = v331 ^ v337;
    let mut v339: u32 = v338 as u32;
    let mut v340: u64 = temari_payload_read_sized::<8>(ctx, v24);
    let mut v341: u32 = (v302 as u64 ^ v339 as u64) as u32;
    let mut v342: u32 = (v341 as u64 ^ v336 as u64) as u32;
    let mut v343: u32 = (v342 as u64 ^ v198 as u64) as u32;
    let mut v344: u32 = (v343 as u64 ^ v314 as u64) as u32;
    let mut v345: u64 = v307 & 255 as u64 as u64;
    let mut v346: u64 = v308 ^ 1 as u64 as u64;
    let mut v347: u64 = v346 & 255 as u64 as u64;
    let mut v348: u64 = v347
        .wrapping_mul(5 as u64 as u64);
    let mut v349: u64 = v348.wrapping_add(v340);
    let mut v350: u64 = v349 & 4294967295 as u64 as u64;
    let mut v351: u64 = v340.wrapping_add(v345);
    let mut v352: u64 = v321 ^ v329;
    let mut v353: u32 = v352 as u32;
    let mut v354: u32 = (v204 as u64 ^ v353 as u64) as u32;
    let mut v355: u32 = (v354 as u64 ^ v310 as u64) as u32;
    let mut v356: u32 = (v355 as u64
        ^ 1337683561 as u64 as u64) as u32;
    let mut v357: u64 = v356 as u64;
    let mut v358: u64 = v351 << 32 as u64;
    let mut v359: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v360: u64 = (v358 as i64 >> 30 as u64)
        as u64;
    let mut v361: u64 = v359.wrapping_add(v360);
    let mut v362: u64 = temari_payload_read_sized::<4>(ctx, v361);
    let mut v363: u64 = v362 << 32 as u64;
    let mut v364: u64 = (v363 as i64 >> 32 as u64)
        as u64;
    let mut v365: u64 = p1
        .wrapping_add(4014848 as u64 as u64);
    let mut v366: u64 = v364.wrapping_add(v365);
    let mut v367: u32 = (v344 as u64
        ^ 1828594904 as u64 as u64) as u32;
    let mut v368: u8 = ((v344 == 1828594904 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v369: u8 = v367 as u8;
    let mut v370: u8 = (v369 as u64 >> 4 as u64)
        as u8;
    let mut v371: u8 = (v370 as u64 ^ v369 as u64) as u8;
    let mut v372: u8 = (v371 as u64 >> 2 as u64)
        as u8;
    let mut v373: u8 = (v372 as u64 ^ v371 as u64) as u8;
    let mut v374: u8 = (v373 as u64 >> 1 as u64)
        as u8;
    let mut v375: u8 = (v374 as u64 ^ v373 as u64) as u8;
    let mut v376: u64 = v367 as u64;
    *p0 = v340;
    *v0 = v346;
    *v1 = v366;
    *v2 = v365;
    *v3 = v315;
    *v5 = v350;
    *v7 = v8;
    *v9 = v10;
    *v11 = v281;
    *v13 = v308;
    *v14 = v255;
    *v15 = v376;
    *v17 = v199;
    *v18 = v299;
    *v19 = v306;
    *v20 = v357;
    let mut v393: u8 = ((v375 as u64) << 2 as u64)
        as u8;
    let mut v394: u8 = (v393 as u64
        & 4 as u64 as u64) as u8;
    let mut v395: u8 = (v394 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v396: u64 = v395 as u64;
    let mut v397: u64 = (if v368 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v398: u32 = (v344 as u64 >> 24 as u64)
        as u32;
    let mut v399: u32 = (v398 as u64
        & 128 as u64 as u64) as u32;
    let mut v400: u64 = v399 as u64;
    let mut v401: u64 = v397 | v400;
    let mut v402: u64 = v401 | v396;
    *v22 = v402;
    *v23 = 2245 as u64 as u64;
    let mut v405: u64 = v366.wrapping_sub(p1);
    return v405;
}
pub(crate) unsafe fn temari_payload_block_3d48b9(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v9
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v13 & 4294967295 as u64 as u64;
    let mut v33: u64 = v7 << 32 as u64;
    let mut v34: u64 = v7.wrapping_add(1 as u64 as u64);
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v39: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(4016313 as u64 as u64);
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u8 = ((v45 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u64 = (18446744073705535302 as u64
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
    let mut v59: u64 = v18 & 4294967295 as u64 as u64;
    let mut v60: u64 = v45.wrapping_sub(p1);
    *p0 = v43;
    *v0 = v1;
    *v2 = v45;
    *v3 = v32;
    *v4 = v5;
    *v6 = v35;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v32;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v59;
    *v22 = v23;
    *v24 = v25;
    let mut v77: u8 = ((v58 as u64) << 2 as u64)
        as u8;
    let mut v78: u8 = (v77 as u64 & 4 as u64 as u64)
        as u8;
    let mut v79: u8 = v46;
    let mut v80: u8 = (v78 as u64 | v79 as u64) as u8;
    let mut v81: u8 = (v80 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u64 = v45 >> 56 as u64;
    let mut v85: u64 = v84 & 128 as u64 as u64;
    let mut v86: u64 = v50 >> 52 as u64;
    let mut v87: u64 = v86 & 2048 as u64 as u64;
    let mut v88: u64 = v85 | v83;
    let mut v89: u64 = v88 | v87;
    let mut v90: u64 = v89 | v82;
    *v26 = v90;
    *v27 = 2245 as u64 as u64;
    return v60;
}
pub(crate) unsafe fn temari_payload_block_3d4900(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: u32 = v3 as u32;
    let mut v25: u64 = v3
        .wrapping_add(2426281870 as u64 as u64);
    let mut v26: u64 = v25 & 4294967295 as u64 as u64;
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28.wrapping_add(v26);
    let mut v30: u64 = temari_payload_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v30 & 255 as u64 as u64;
    let mut v32: u64 = v31 ^ 3774610943 as u64 as u64;
    let mut v33: u64 = v30 << 1 as u64;
    let mut v34: u64 = v33 & 510 as u64 as u64;
    let mut v35: u64 = v32.wrapping_add(v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = (v36 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v38: u32 = (v36 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v39: u32 = (v38 as u64)
        .wrapping_add(2797133534 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64
        & 3433914586 as u64 as u64) as u32;
    let mut v41: u32 = (v37 as u64).wrapping_sub(v40 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(968040412 as u64 as u64) as u32;
    let mut v43: u32 = v5 as u32;
    let mut v44: u32 = (v42 as u64 ^ v43 as u64) as u32;
    let mut v45: u32 = (v44 as u64
        ^ 1625211087 as u64 as u64) as u32;
    let mut v46: u32 = (v24 as u64)
        .wrapping_add(2426281870 as u64 as u64) as u32;
    let mut v47: u32 = (v46 as u64).wrapping_add(v45 as u64) as u32;
    let mut v48: u32 = (v47 as u64
        ^ 1960312575 as u64 as u64) as u32;
    let mut v49: u32 = ((v47 as u64) << 1 as u64)
        as u32;
    let mut v50: u32 = (v49 as u64
        & 3920625150 as u64 as u64) as u32;
    let mut v51: u32 = (v50 as u64).wrapping_add(v48 as u64) as u32;
    let mut v52: u32 = (v51 as u64)
        .wrapping_add(2334654721 as u64 as u64) as u32;
    let mut v53: u32 = (v52 as u64 >> 16 as u64)
        as u32;
    let mut v54: u32 = (v53 as u64
        ^ 2893054017 as u64 as u64) as u32;
    let mut v55: u32 = (v54 as u64).wrapping_add(v51 as u64) as u32;
    let mut v56: u32 = (v52 as u64 >> 15 as u64)
        as u32;
    let mut v57: u32 = (v56 as u64
        & 65404 as u64 as u64) as u32;
    let mut v58: u32 = (v55 as u64).wrapping_sub(v57 as u64) as u32;
    let mut v59: u32 = (v58 as u64)
        .wrapping_add(3736568000 as u64 as u64) as u32;
    let mut v60: u32 = (v59 as u64 >> 8 as u64)
        as u32;
    let mut v61: u32 = (v60 as u64
        ^ 1668475869 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64).wrapping_add(v58 as u64) as u32;
    let mut v63: u32 = (v59 as u64 >> 7 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        & 15062970 as u64 as u64) as u32;
    let mut v65: u32 = (v62 as u64).wrapping_add(v64 as u64) as u32;
    let mut v66: u32 = ((v65 as u64) << 1 as u64)
        as u32;
    let mut v67: u32 = (v66 as u64)
        .wrapping_add(1988700614 as u64 as u64) as u32;
    let mut v68: u32 = (v67 as u64
        & 2073572606 as u64 as u64) as u32;
    let mut v69: u32 = (v65 as u64)
        .wrapping_add(3104878434 as u64 as u64) as u32;
    let mut v70: u32 = (v69 as u64).wrapping_sub(v68 as u64) as u32;
    let mut v71: u32 = (v70 as u64 >> 2 as u64)
        as u32;
    let mut v72: u32 = (v71 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 551563533 as u64 as u64) as u32;
    let mut v74: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v75: u32 = (v74 as u64
        & 293864202 as u64 as u64) as u32;
    let mut v76: u32 = (v73 as u64)
        .wrapping_add(1222263285 as u64 as u64) as u32;
    let mut v77: u32 = (v76 as u64).wrapping_sub(v75 as u64) as u32;
    let mut v78: u32 = (v77 as u64
        ^ 265299415 as u64 as u64) as u32;
    let mut v79: u32 = (v70 as u64
        ^ 1036786303 as u64 as u64) as u32;
    let mut v80: u32 = ((v79 as u64) << 1 as u64)
        as u32;
    let mut v81: u32 = (v80 as u64)
        .wrapping_add(418118764 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64
        & 880473092 as u64 as u64) as u32;
    let mut v83: u32 = ((v78 as u64) << 1 as u64)
        as u32;
    let mut v84: u32 = (v79 as u64).wrapping_sub(v82 as u64) as u32;
    let mut v85: u32 = (v84 as u64)
        .wrapping_add(1723037752 as u64 as u64) as u32;
    let mut v86: u32 = v21 as u32;
    let mut v87: u32 = (v83 as u64
        & 1687955644 as u64 as u64) as u32;
    let mut v88: u32 = (v85 as u64 >> 2 as u64)
        as u32;
    let mut v89: u32 = (v88 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        ^ 585114373 as u64 as u64) as u32;
    let mut v91: u32 = ((v90 as u64) << 1 as u64)
        as u32;
    let mut v92: u32 = (v91 as u64
        & 411313922 as u64 as u64) as u32;
    let mut v93: u32 = (v80 as u64)
        .wrapping_add(299366616 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64
        & 468000506 as u64 as u64) as u32;
    let mut v95: u32 = (v79 as u64).wrapping_sub(v94 as u64) as u32;
    let mut v96: u32 = (v95 as u64)
        .wrapping_add(2799602665 as u64 as u64) as u32;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v98, v97);
    let mut v100: u32 = (v78 as u64)
        .wrapping_add(845026398 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64).wrapping_sub(v87 as u64)
        as u32;
    let mut v102: u64 = v101 as u64;
    let mut v103: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v103, v102);
    let mut v105: u32 = (v96 as u64 >> 2 as u64)
        as u32;
    let mut v106: u32 = (v105 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v107: u32 = (v106 as u64
        ^ 58728449 as u64 as u64) as u32;
    let mut v108: u32 = (v90 as u64)
        .wrapping_add(2622626787 as u64 as u64) as u32;
    let mut v109: u32 = (v108 as u64).wrapping_sub(v92 as u64)
        as u32;
    let mut v110: u32 = ((v107 as u64) << 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        & 8537362 as u64 as u64) as u32;
    let mut v112: u32 = (v109 as u64
        ^ 1014042180 as u64 as u64) as u32;
    let mut v113: u32 = (v107 as u64)
        .wrapping_add(5072555 as u64 as u64) as u32;
    let mut v114: u32 = (v113 as u64).wrapping_sub(v111 as u64)
        as u32;
    let mut v115: u32 = (v42 as u64 ^ v96 as u64) as u32;
    let mut v116: u32 = (v115 as u64
        ^ 1805926160 as u64 as u64) as u32;
    let mut v117: u32 = (v114 as u64
        ^ 2450483 as u64 as u64) as u32;
    let mut v118: u32 = (v46 as u64).wrapping_add(v116 as u64)
        as u32;
    let mut v119: u32 = (v118 as u64
        ^ 3852463852 as u64 as u64) as u32;
    let mut v120: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v121: u32 = ((v118 as u64) << 1 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64
        & 3409960408 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64).wrapping_add(v119 as u64)
        as u32;
    let mut v124: u32 = (v123 as u64)
        .wrapping_add(442503444 as u64 as u64) as u32;
    let mut v125: u32 = (v124 as u64 >> 16 as u64)
        as u32;
    let mut v126: u32 = (v120 as u64
        & 2407485442 as u64 as u64) as u32;
    let mut v127: u32 = (v125 as u64
        ^ 167777419 as u64 as u64) as u32;
    let mut v128: u32 = (v127 as u64).wrapping_add(v123 as u64)
        as u32;
    let mut v129: u32 = ((v117 as u64) << 1 as u64)
        as u32;
    let mut v130: u32 = (v129 as u64
        & 3639688288 as u64 as u64) as u32;
    let mut v131: u32 = (v124 as u64 >> 15 as u64)
        as u32;
    let mut v132: u32 = (v112 as u64)
        .wrapping_add(3351226433 as u64 as u64) as u32;
    let mut v133: u32 = (v132 as u64).wrapping_sub(v126 as u64)
        as u32;
    let mut v134: u32 = (v131 as u64
        & 120552 as u64 as u64) as u32;
    let mut v135: u32 = (v128 as u64).wrapping_sub(v134 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64)
        .wrapping_add(274726025 as u64 as u64) as u32;
    let mut v137: u32 = (v117 as u64)
        .wrapping_add(1819844144 as u64 as u64) as u32;
    let mut v138: u32 = (v137 as u64).wrapping_sub(v130 as u64)
        as u32;
    let mut v139: u64 = v138 as u64;
    let mut v140: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v140, v139);
    let mut v142: u32 = (v136 as u64 >> 8 as u64)
        as u32;
    let mut v143: u32 = (v142 as u64
        ^ 4024795119 as u64 as u64) as u32;
    let mut v144: u32 = (v136 as u64 >> 7 as u64)
        as u32;
    let mut v145: u32 = (v143 as u64).wrapping_add(v135 as u64)
        as u32;
    let mut v146: u32 = (v144 as u64
        & 30080990 as u64 as u64) as u32;
    let mut v147: u32 = (v145 as u64).wrapping_add(v146 as u64)
        as u32;
    let mut v148: u32 = (v147 as u64)
        .wrapping_add(1428468607 as u64 as u64) as u32;
    let mut v149: u32 = (v147 as u64)
        .wrapping_add(544898202 as u64 as u64) as u32;
    let mut v150: u32 = (v149 as u64 >> 2 as u64)
        as u32;
    let mut v151: u32 = (v149 as u64 >> 1 as u64)
        as u32;
    let mut v152: u32 = (v151 as u64
        & 1055644370 as u64 as u64) as u32;
    let mut v153: u32 = (v150 as u64)
        .wrapping_add(527822185 as u64 as u64) as u32;
    let mut v154: u32 = (v153 as u64).wrapping_sub(v152 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v156: u32 = (v155 as u64
        ^ 767697805 as u64 as u64) as u32;
    let mut v157: u32 = ((v156 as u64) << 1 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64
        & 100942592 as u64 as u64) as u32;
    let mut v159: u32 = (v156 as u64).wrapping_sub(v158 as u64)
        as u32;
    let mut v160: u32 = (v159 as u64)
        .wrapping_add(50750946 as u64 as u64) as u32;
    let mut v161: u32 = ((v148 as u64) << 1 as u64)
        as u32;
    let mut v162: u32 = (v161 as u64)
        .wrapping_add(798461602 as u64 as u64) as u32;
    let mut v163: u32 = (v162 as u64
        & 3094514498 as u64 as u64) as u32;
    let mut v164: u32 = (v148 as u64).wrapping_sub(v163 as u64)
        as u32;
    let mut v165: u32 = (v164 as u64)
        .wrapping_add(1946488050 as u64 as u64) as u32;
    let mut v166: u32 = (v165 as u64 >> 2 as u64)
        as u32;
    let mut v167: u32 = (v166 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64
        ^ 27468420 as u64 as u64) as u32;
    let mut v169: u32 = ((v168 as u64) << 1 as u64)
        as u32;
    let mut v170: u32 = (v169 as u64
        & 171991296 as u64 as u64) as u32;
    let mut v171: u32 = (v168 as u64)
        .wrapping_add(356318386 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64).wrapping_sub(v170 as u64)
        as u32;
    let mut v173: u32 = (v160 as u64
        ^ 20063648 as u64 as u64) as u32;
    let mut v174: u32 = ((v159 as u64) << 1 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64)
        .wrapping_add(101501892 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64
        & 3843788942 as u64 as u64) as u32;
    let mut v177: u32 = (v161 as u64)
        .wrapping_add(3364064014 as u64 as u64) as u32;
    let mut v178: u32 = (v177 as u64
        & 2751101246 as u64 as u64) as u32;
    let mut v179: u32 = (v148 as u64).wrapping_sub(v178 as u64)
        as u32;
    let mut v180: u32 = (v173 as u64)
        .wrapping_add(1921894471 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64).wrapping_sub(v176 as u64)
        as u32;
    let mut v182: u32 = (v179 as u64)
        .wrapping_add(3057582630 as u64 as u64) as u32;
    let mut v183: u64 = v182 as u64;
    let mut v184: u32 = (v182 as u64 >> 2 as u64)
        as u32;
    let mut v185: u32 = (v184 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v186: u32 = (v185 as u64
        ^ 755114624 as u64 as u64) as u32;
    let mut v187: u32 = ((v186 as u64) << 1 as u64)
        as u32;
    let mut v188: u32 = (v187 as u64
        & 327443728 as u64 as u64) as u32;
    let mut v189: u32 = (v172 as u64
        ^ 119389982 as u64 as u64) as u32;
    let mut v190: u32 = (v186 as u64)
        .wrapping_add(165328616 as u64 as u64) as u32;
    let mut v191: u32 = (v190 as u64).wrapping_sub(v188 as u64)
        as u32;
    let mut v192: u32 = ((v189 as u64) << 1 as u64)
        as u32;
    let mut v193: u32 = (v149 as u64 ^ v181 as u64) as u32;
    let mut v194: u32 = (v193 as u64
        ^ 1377471105 as u64 as u64) as u32;
    let mut v195: u32 = (v192 as u64
        & 191844114 as u64 as u64) as u32;
    let mut v196: u32 = (v191 as u64
        ^ 1085970031 as u64 as u64) as u32;
    let mut v197: u32 = (v189 as u64).wrapping_sub(v195 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64)
        .wrapping_add(95922073 as u64 as u64) as u32;
    let mut v199: u64 = v198 as u64;
    let mut v200: u32 = ((v196 as u64) << 1 as u64)
        as u32;
    let mut v201: u32 = (v200 as u64
        & 2177493286 as u64 as u64) as u32;
    let mut v202: u32 = (v196 as u64)
        .wrapping_add(1089795283 as u64 as u64) as u32;
    let mut v203: u32 = (v202 as u64).wrapping_sub(v201 as u64)
        as u32;
    let mut v204: u64 = v203 as u64;
    let mut v205: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v205, v204);
    let mut v207: u32 = ((v194 as u64) << 1 as u64)
        as u32;
    let mut v208: u32 = (v207 as u64
        & 2157038706 as u64 as u64) as u32;
    let mut v209: u32 = (v194 as u64)
        .wrapping_add(1078519353 as u64 as u64) as u32;
    let mut v210: u32 = (v209 as u64).wrapping_sub(v208 as u64)
        as u32;
    let mut v211: u32 = (v42 as u64 ^ v182 as u64) as u32;
    let mut v212: u32 = (v211 as u64
        ^ 933989618 as u64 as u64) as u32;
    let mut v213: u32 = (v46 as u64).wrapping_add(v212 as u64)
        as u32;
    let mut v214: u32 = (v213 as u64
        ^ 2952084895 as u64 as u64) as u32;
    let mut v215: u32 = ((v213 as u64) << 1 as u64)
        as u32;
    let mut v216: u32 = (v215 as u64
        & 1609202494 as u64 as u64) as u32;
    let mut v217: u32 = (v216 as u64).wrapping_add(v214 as u64)
        as u32;
    let mut v218: u32 = (v217 as u64)
        .wrapping_add(1342882401 as u64 as u64) as u32;
    let mut v219: u32 = (v218 as u64 >> 16 as u64)
        as u32;
    let mut v220: u32 = (v219 as u64
        ^ 1111492690 as u64 as u64) as u32;
    let mut v221: u32 = (v220 as u64).wrapping_add(v217 as u64)
        as u32;
    let mut v222: u32 = (v218 as u64 >> 15 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64
        & 126810 as u64 as u64) as u32;
    let mut v224: u32 = (v221 as u64).wrapping_sub(v223 as u64)
        as u32;
    let mut v225: u32 = (v224 as u64)
        .wrapping_add(231389711 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64 >> 8 as u64)
        as u32;
    let mut v227: u32 = (v226 as u64
        ^ 1592487919 as u64 as u64) as u32;
    let mut v228: u32 = (v227 as u64).wrapping_add(v224 as u64)
        as u32;
    let mut v229: u32 = (v225 as u64 >> 7 as u64)
        as u32;
    let mut v230: u32 = (v229 as u64
        & 30859230 as u64 as u64) as u32;
    let mut v231: u32 = (v228 as u64).wrapping_add(v230 as u64)
        as u32;
    let mut v232: u32 = (v231 as u64)
        .wrapping_add(969872776 as u64 as u64) as u32;
    let mut v233: u64 = v232 as u64;
    let mut v234: u32 = (v231 as u64)
        .wrapping_add(2933869088 as u64 as u64) as u32;
    let mut v235: u32 = (v234 as u64 >> 1 as u64)
        as u32;
    let mut v236: u32 = (v234 as u64 >> 2 as u64)
        as u32;
    let mut v237: u32 = (v235 as u64
        & 146655026 as u64 as u64) as u32;
    let mut v238: u32 = ((v231 as u64) << 1 as u64)
        as u32;
    let mut v239: u32 = (v238 as u64)
        .wrapping_add(111841452 as u64 as u64) as u32;
    let mut v240: u32 = (v239 as u64
        & 209205384 as u64 as u64) as u32;
    let mut v241: u32 = (v232 as u64).wrapping_sub(v240 as u64)
        as u32;
    let mut v242: u32 = (v236 as u64)
        .wrapping_add(73327513 as u64 as u64) as u32;
    let mut v243: u32 = (v242 as u64).wrapping_sub(v237 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v245: u32 = (v244 as u64
        ^ 224403976 as u64 as u64) as u32;
    let mut v246: u32 = ((v245 as u64) << 1 as u64)
        as u32;
    let mut v247: u32 = (v246 as u64
        & 1451230232 as u64 as u64) as u32;
    let mut v248: u32 = (v245 as u64)
        .wrapping_add(3947105820 as u64 as u64) as u32;
    let mut v249: u32 = (v248 as u64).wrapping_sub(v247 as u64)
        as u32;
    let mut v250: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v251: u64 = temari_payload_read_sized::<4>(ctx, v250);
    let mut v252: u64 = temari_payload_read_sized::<4>(ctx, v103);
    let mut v253: u64 = v252 ^ v251;
    let mut v254: u32 = v253 as u32;
    let mut v255: u32 = (v249 as u64
        ^ 1784021532 as u64 as u64) as u32;
    let mut v256: u32 = ((v255 as u64) << 1 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64
        & 2103999178 as u64 as u64) as u32;
    let mut v258: u32 = (v241 as u64)
        .wrapping_add(3351400210 as u64 as u64) as u32;
    let mut v259: u64 = v258 as u64;
    let mut v260: u32 = (v258 as u64 >> 2 as u64)
        as u32;
    let mut v261: u32 = (v255 as u64)
        .wrapping_add(3199483237 as u64 as u64) as u32;
    let mut v262: u32 = (v261 as u64).wrapping_sub(v257 as u64)
        as u32;
    let mut v263: u32 = (v260 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v264: u32 = (v263 as u64
        ^ 84018049 as u64 as u64) as u32;
    let mut v265: u32 = ((v264 as u64) << 1 as u64)
        as u32;
    let mut v266: u32 = (v265 as u64
        & 197288466 as u64 as u64) as u32;
    let mut v267: u32 = (v264 as u64)
        .wrapping_add(99989849 as u64 as u64) as u32;
    let mut v268: u32 = (v267 as u64).wrapping_sub(v266 as u64)
        as u32;
    let mut v269: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v270: u64 = temari_payload_read_sized::<8>(ctx, v269);
    let mut v271: u32 = (v268 as u64
        ^ 25031113 as u64 as u64) as u32;
    let mut v272: u32 = ((v271 as u64) << 1 as u64)
        as u32;
    let mut v273: u32 = (v272 as u64
        & 518945640 as u64 as u64) as u32;
    let mut v274: u32 = (v271 as u64)
        .wrapping_add(259472820 as u64 as u64) as u32;
    let mut v275: u32 = (v274 as u64).wrapping_sub(v273 as u64)
        as u32;
    let mut v276: u32 = (v238 as u64)
        .wrapping_add(261524760 as u64 as u64) as u32;
    let mut v277: u32 = (v276 as u64
        & 219210052 as u64 as u64) as u32;
    let mut v278: u32 = (v232 as u64).wrapping_sub(v277 as u64)
        as u32;
    let mut v279: u32 = (v234 as u64 ^ v262 as u64) as u32;
    let mut v280: u32 = (v279 as u64
        ^ 914632932 as u64 as u64) as u32;
    let mut v281: u32 = ((v280 as u64) << 1 as u64)
        as u32;
    let mut v282: u32 = (v281 as u64
        & 2703090124 as u64 as u64) as u32;
    let mut v283: u64 = v13.wrapping_add(1 as u64 as u64);
    let mut v284: u32 = (v278 as u64)
        .wrapping_add(344236454 as u64 as u64) as u32;
    let mut v285: u64 = v284 as u64;
    let mut v286: u32 = (v280 as u64)
        .wrapping_add(1351545062 as u64 as u64) as u32;
    let mut v287: u32 = (v286 as u64).wrapping_sub(v282 as u64)
        as u32;
    let mut v288: u32 = (v133 as u64 ^ v86 as u64) as u32;
    let mut v289: u32 = (v288 as u64 ^ v275 as u64) as u32;
    let mut v290: u32 = (v289 as u64 ^ v85 as u64) as u32;
    let mut v291: u32 = (v290 as u64 ^ v165 as u64) as u32;
    let mut v292: u32 = (v291 as u64 ^ v198 as u64) as u32;
    let mut v293: u32 = (v292 as u64 ^ v258 as u64) as u32;
    let mut v294: u32 = (v293 as u64
        ^ 495848857 as u64 as u64) as u32;
    let mut v295: u64 = v294 as u64;
    let mut v296: u32 = (v210 as u64 ^ v254 as u64) as u32;
    let mut v297: u32 = (v296 as u64 ^ v287 as u64) as u32;
    let mut v298: u32 = (v297 as u64 ^ v70 as u64) as u32;
    let mut v299: u32 = (v298 as u64
        ^ 2010992476 as u64 as u64) as u32;
    let mut v300: u64 = v299 as u64;
    temari_payload_write_sized::<4>(ctx, v250, v300);
    let mut v302: u32 = (v24 as u64)
        .wrapping_add(2426281871 as u64 as u64) as u32;
    let mut v303: u64 = v302 as u64;
    let mut v304: u32 = (v24 as u64)
        .wrapping_add(2426281855 as u64 as u64) as u32;
    let mut v305: u8 = ((v304 < 4294967280 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v306: u64 = temari_payload_read_sized::<4>(ctx, v98);
    let mut v307: u64 = temari_payload_read_sized::<4>(ctx, v140);
    let mut v308: u64 = (if v305 as i32 != 0 {
        4294967289 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v309: u64 = temari_payload_read_sized::<4>(ctx, v205);
    let mut v310: u64 = v270.wrapping_add(v308);
    let mut v311: u64 = v310 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v269, v311);
    let mut v313: u8 = ((v302 < 16 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v314: u32 = (v284 as u64 >> 2 as u64)
        as u32;
    let mut v315: u32 = (v314 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v316: u32 = (v315 as u64
        ^ 608252172 as u64 as u64) as u32;
    let mut v317: u32 = ((v316 as u64) << 1 as u64)
        as u32;
    let mut v318: u32 = (v317 as u64
        & 1384129280 as u64 as u64) as u32;
    let mut v319: u32 = (v316 as u64)
        .wrapping_add(961551778 as u64 as u64) as u32;
    let mut v320: u32 = (v319 as u64).wrapping_sub(v318 as u64)
        as u32;
    let mut v321: u32 = (v320 as u64
        ^ 2366676388 as u64 as u64) as u32;
    let mut v322: u32 = ((v321 as u64) << 1 as u64)
        as u32;
    let mut v323: u32 = (v322 as u64
        & 3464192030 as u64 as u64) as u32;
    let mut v324: u32 = (v321 as u64)
        .wrapping_add(3879579727 as u64 as u64) as u32;
    let mut v325: u32 = (v324 as u64).wrapping_sub(v323 as u64)
        as u32;
    let mut v326: u64 = v306 ^ v18;
    let mut v327: u64 = v326 ^ v307;
    let mut v328: u64 = v327 ^ v309;
    let mut v329: u32 = v328 as u32;
    let mut v330: u32 = (v325 as u64 ^ v329 as u64) as u32;
    let mut v331: u32 = (v330 as u64 ^ v182 as u64) as u32;
    let mut v332: u32 = (v331 as u64 ^ v284 as u64) as u32;
    let mut v333: u32 = (v332 as u64
        ^ 1612495096 as u64 as u64) as u32;
    let mut v334: u64 = v333 as u64;
    let mut v335: u64 = v313 as u64;
    let mut v336: u64 = v270.wrapping_add(v335);
    let mut v337: u64 = v336 << 32 as u64;
    let mut v338: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v339: u64 = (v337 as i64 >> 30 as u64)
        as u64;
    let mut v340: u64 = v338.wrapping_add(v339);
    let mut v341: u64 = temari_payload_read_sized::<4>(ctx, v340);
    let mut v342: u64 = v341 << 32 as u64;
    let mut v343: u64 = (v342 as i64 >> 32 as u64)
        as u64;
    let mut v344: u64 = p1
        .wrapping_add(4016384 as u64 as u64);
    let mut v345: u64 = v343.wrapping_add(v344);
    let mut v346: u8 = ((v345 < v343) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v347: u64 = (18446744073705535231 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v348: u64 = v347 ^ v343;
    let mut v349: u64 = v345 ^ v343;
    let mut v350: u64 = v349 & v348;
    let mut v351: u8 = ((v345 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v352: u8 = v345 as u8;
    let mut v353: u8 = (v352 as u64 >> 4 as u64)
        as u8;
    let mut v354: u8 = (v353 as u64 ^ v352 as u64) as u8;
    let mut v355: u8 = (v354 as u64 >> 2 as u64)
        as u8;
    let mut v356: u8 = (v355 as u64 ^ v354 as u64) as u8;
    let mut v357: u8 = (v356 as u64 >> 1 as u64)
        as u8;
    let mut v358: u8 = (v357 as u64 ^ v356 as u64) as u8;
    *p0 = v345;
    *v0 = v311;
    *v1 = v344;
    *v2 = v283;
    *v4 = v285;
    *v6 = v303;
    *v7 = v8;
    *v9 = v10;
    *v11 = v199;
    *v12 = v283;
    *v14 = v3;
    *v15 = v259;
    *v16 = v183;
    *v17 = v334;
    *v19 = v233;
    *v20 = v295;
    let mut v375: u8 = ((v358 as u64) << 2 as u64)
        as u8;
    let mut v376: u8 = (v375 as u64
        & 4 as u64 as u64) as u8;
    let mut v377: u8 = v346;
    let mut v378: u8 = (v376 as u64 | v377 as u64) as u8;
    let mut v379: u8 = (v378 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v380: u64 = v379 as u64;
    let mut v381: u64 = (if v351 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v382: u64 = v345 >> 56 as u64;
    let mut v383: u64 = v382 & 128 as u64 as u64;
    let mut v384: u64 = v350 >> 52 as u64;
    let mut v385: u64 = v384 & 2048 as u64 as u64;
    let mut v386: u64 = v383 | v381;
    let mut v387: u64 = v386 | v385;
    let mut v388: u64 = v387 | v380;
    *v22 = v388;
    *v23 = 2245 as u64 as u64;
    let mut v391: u64 = v345.wrapping_sub(p1);
    return v391;
}
pub(crate) unsafe fn temari_payload_block_3d4ea9(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v17
        .wrapping_add(4278956341 as u64 as u64);
    let mut v23: u64 = v22 >> 10 as u64;
    let mut v24: u64 = v23 & 4194303 as u64 as u64;
    let mut v25: u64 = v24 ^ 4206340959 as u64 as u64;
    let mut v26: u64 = v22 >> 9 as u64;
    let mut v27: u64 = v26 & 7296702 as u64 as u64;
    let mut v28: u64 = v27.wrapping_add(v17);
    let mut v29: u64 = v28.wrapping_add(v25);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = (v30 as u64)
        .wrapping_add(72615382 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64 >> 7 as u64)
        as u32;
    let mut v33: u32 = (v32 as u64
        ^ 2147220863 as u64 as u64) as u32;
    let mut v34: u32 = (v33 as u64).wrapping_add(v30 as u64) as u32;
    let mut v35: u32 = (v31 as u64 >> 6 as u64)
        as u32;
    let mut v36: u32 = (v35 as u64
        & 66583294 as u64 as u64) as u32;
    let mut v37: u32 = (v34 as u64).wrapping_add(v36 as u64) as u32;
    let mut v38: u32 = ((v37 as u64) << 1 as u64)
        as u32;
    let mut v39: u32 = (v38 as u64)
        .wrapping_add(145756334 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64
        & 341320494 as u64 as u64) as u32;
    let mut v41: u32 = (v37 as u64).wrapping_sub(v40 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(2391022062 as u64 as u64) as u32;
    let mut v43: u32 = (v42 as u64 >> 2 as u64)
        as u32;
    let mut v44: u32 = (v43 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v45: u32 = (v44 as u64
        ^ 729940237 as u64 as u64) as u32;
    let mut v46: u32 = ((v45 as u64) << 1 as u64)
        as u32;
    let mut v47: u32 = (v46 as u64
        & 46154258 as u64 as u64) as u32;
    let mut v48: u32 = (v45 as u64)
        .wrapping_add(23389467 as u64 as u64) as u32;
    let mut v49: u32 = (v48 as u64).wrapping_sub(v47 as u64) as u32;
    let mut v50: u32 = (v49 as u64
        ^ 7398427 as u64 as u64) as u32;
    let mut v51: u32 = ((v50 as u64) << 1 as u64)
        as u32;
    let mut v52: u32 = (v51 as u64
        & 1711555776 as u64 as u64) as u32;
    let mut v53: u32 = (v50 as u64)
        .wrapping_add(855777888 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64).wrapping_sub(v52 as u64) as u32;
    let mut v55: u64 = v6
        .wrapping_add(18446744073709550312 as u64 as u64);
    let mut v56: u64 = temari_payload_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v6
        .wrapping_add(18446744073709550856 as u64 as u64);
    let mut v58: u64 = temari_payload_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 ^ v56;
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = (v60 as u64 >> 2 as u64)
        as u32;
    let mut v62: u32 = (v61 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v63: u32 = (v62 as u64
        ^ 14692608 as u64 as u64) as u32;
    let mut v64: u32 = ((v63 as u64) << 1 as u64)
        as u32;
    let mut v65: u32 = (v64 as u64
        & 495083536 as u64 as u64) as u32;
    let mut v66: u32 = (v63 as u64)
        .wrapping_add(517058600 as u64 as u64) as u32;
    let mut v67: u32 = (v66 as u64).wrapping_sub(v65 as u64) as u32;
    let mut v68: u32 = (v67 as u64
        ^ 175747234 as u64 as u64) as u32;
    let mut v69: u32 = ((v68 as u64) << 1 as u64)
        as u32;
    let mut v70: u32 = (v69 as u64
        & 2135795492 as u64 as u64) as u32;
    let mut v71: u32 = (v68 as u64)
        .wrapping_add(1067897810 as u64 as u64) as u32;
    let mut v72: u32 = (v71 as u64).wrapping_sub(v70 as u64) as u32;
    let mut v73: u64 = v6
        .wrapping_add(18446744073709550776 as u64 as u64);
    let mut v74: u64 = temari_payload_read_sized::<8>(ctx, v73);
    let mut v75: u32 = v74 as u32;
    let mut v76: u32 = (v75 as u64 >> 2 as u64)
        as u32;
    let mut v77: u32 = (v76 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v78: u32 = (v77 as u64
        ^ 803345025 as u64 as u64) as u32;
    let mut v79: u32 = ((v78 as u64) << 1 as u64)
        as u32;
    let mut v80: u32 = (v79 as u64
        & 1359242778 as u64 as u64) as u32;
    let mut v81: u32 = (v78 as u64)
        .wrapping_add(949679981 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64).wrapping_sub(v80 as u64) as u32;
    let mut v83: u32 = (v82 as u64
        ^ 502855012 as u64 as u64) as u32;
    let mut v84: u32 = ((v83 as u64) << 1 as u64)
        as u32;
    let mut v85: u32 = (v84 as u64
        & 1586572618 as u64 as u64) as u32;
    let mut v86: u32 = (v83 as u64)
        .wrapping_add(793286309 as u64 as u64) as u32;
    let mut v87: u32 = (v86 as u64).wrapping_sub(v85 as u64) as u32;
    let mut v88: u64 = v6
        .wrapping_add(18446744073709550824 as u64 as u64);
    let mut v89: u64 = temari_payload_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v6
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v91: u64 = temari_payload_read_sized::<4>(ctx, v90);
    let mut v92: u32 = (v42 as u64
        ^ 170660247 as u64 as u64) as u32;
    let mut v93: u32 = (v92 as u64)
        .wrapping_add(1012878727 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64
        ^ 1045929959 as u64 as u64) as u32;
    let mut v95: u32 = ((v93 as u64) << 1 as u64)
        as u32;
    let mut v96: u32 = (v95 as u64
        & 2091859918 as u64 as u64) as u32;
    let mut v97: u32 = (v96 as u64).wrapping_add(v94 as u64) as u32;
    let mut v98: u32 = (v97 as u64)
        .wrapping_add(3249037337 as u64 as u64) as u32;
    let mut v99: u32 = (v98 as u64 >> 12 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64
        ^ 2151701520 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64).wrapping_add(v97 as u64)
        as u32;
    let mut v102: u32 = (v98 as u64 >> 11 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64
        & 2050014 as u64 as u64) as u32;
    let mut v104: u32 = (v101 as u64).wrapping_sub(v103 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64)
        .wrapping_add(1097335817 as u64 as u64) as u32;
    let mut v106: u32 = (v105 as u64 >> 7 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64
        ^ 2450657824 as u64 as u64) as u32;
    let mut v108: u32 = (v105 as u64 >> 6 as u64)
        as u32;
    let mut v109: u32 = (v108 as u64
        & 64740286 as u64 as u64) as u32;
    let mut v110: u32 = (v104 as u64)
        .wrapping_add(2941645289 as u64 as u64) as u32;
    let mut v111: u32 = (v110 as u64).wrapping_add(v107 as u64)
        as u32;
    let mut v112: u32 = (v111 as u64).wrapping_sub(v109 as u64)
        as u32;
    let mut v113: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 301163542 as u64 as u64) as u32;
    let mut v115: u32 = (v112 as u64).wrapping_sub(v114 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64)
        .wrapping_add(150581771 as u64 as u64) as u32;
    let mut v117: u32 = (v116 as u64 >> 2 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v119: u32 = (v118 as u64
        ^ 729952388 as u64 as u64) as u32;
    let mut v120: u32 = ((v119 as u64) << 1 as u64)
        as u32;
    let mut v121: u32 = (v120 as u64
        & 398721026 as u64 as u64) as u32;
    let mut v122: u32 = (v119 as u64)
        .wrapping_add(469108851 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64).wrapping_sub(v121 as u64)
        as u32;
    let mut v124: u32 = (v123 as u64
        ^ 181798963 as u64 as u64) as u32;
    let mut v125: u32 = ((v124 as u64) << 1 as u64)
        as u32;
    let mut v126: u32 = (v125 as u64
        & 3101173366 as u64 as u64) as u32;
    let mut v127: u32 = (v124 as u64)
        .wrapping_add(1550619451 as u64 as u64) as u32;
    let mut v128: u32 = (v127 as u64).wrapping_sub(v126 as u64)
        as u32;
    let mut v129: u64 = v6
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v130: u64 = temari_payload_read_sized::<8>(ctx, v129);
    let mut v131: u64 = v6
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v132: u64 = temari_payload_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v132 ^ v130;
    let mut v134: u32 = v133 as u32;
    let mut v135: u32 = (v134 as u64 >> 2 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64
        ^ 753086464 as u64 as u64) as u32;
    let mut v138: u32 = ((v137 as u64) << 1 as u64)
        as u32;
    let mut v139: u32 = (v138 as u64
        & 1409687816 as u64 as u64) as u32;
    let mut v140: u32 = (v137 as u64)
        .wrapping_add(2048596100 as u64 as u64) as u32;
    let mut v141: u32 = (v140 as u64).wrapping_sub(v139 as u64)
        as u32;
    let mut v142: u32 = (v141 as u64
        ^ 180031636 as u64 as u64) as u32;
    let mut v143: u32 = ((v142 as u64) << 1 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64
        & 157221594 as u64 as u64) as u32;
    let mut v145: u32 = (v142 as u64)
        .wrapping_add(79659375 as u64 as u64) as u32;
    let mut v146: u32 = (v145 as u64).wrapping_sub(v144 as u64)
        as u32;
    let mut v147: u32 = v130 as u32;
    let mut v148: u32 = (v147 as u64 >> 2 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v150: u32 = (v149 as u64
        ^ 245498497 as u64 as u64) as u32;
    let mut v151: u32 = ((v150 as u64) << 1 as u64)
        as u32;
    let mut v152: u32 = (v151 as u64
        & 25608 as u64 as u64) as u32;
    let mut v153: u32 = (v150 as u64)
        .wrapping_add(65124 as u64 as u64) as u32;
    let mut v154: u32 = (v153 as u64).wrapping_sub(v152 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        ^ 406116 as u64 as u64) as u32;
    let mut v156: u32 = ((v155 as u64) << 1 as u64)
        as u32;
    let mut v157: u32 = (v156 as u64
        & 1809115210 as u64 as u64) as u32;
    let mut v158: u32 = (v155 as u64)
        .wrapping_add(904557669 as u64 as u64) as u32;
    let mut v159: u32 = (v158 as u64).wrapping_sub(v157 as u64)
        as u32;
    let mut v160: u64 = v6
        .wrapping_add(18446744073709551392 as u64 as u64);
    let mut v161: u64 = temari_payload_read_sized::<8>(ctx, v160);
    let mut v162: u64 = v6
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v163: u64 = temari_payload_read_sized::<4>(ctx, v162);
    let mut v164: u64 = v163 ^ v161;
    let mut v165: u64 = v6
        .wrapping_add(18446744073709549712 as u64 as u64);
    let mut v166: u64 = temari_payload_read_sized::<4>(ctx, v165);
    let mut v167: u64 = v164 ^ v166;
    let mut v168: u64 = v6
        .wrapping_add(18446744073709549696 as u64 as u64);
    let mut v169: u64 = temari_payload_read_sized::<4>(ctx, v168);
    let mut v170: u64 = v167 ^ v169;
    let mut v171: u32 = (v116 as u64 >> 15 as u64)
        as u32;
    let mut v172: u32 = (v171 as u64
        ^ 3779128443 as u64 as u64) as u32;
    let mut v173: u32 = (v116 as u64 >> 14 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64
        & 114398 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 4294862633 as u64 as u64) as u32;
    let mut v176: u32 = (v116 as u64
        ^ 3866491874 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64)
        .wrapping_add(515825521 as u64 as u64) as u32;
    let mut v178: u32 = (v177 as u64).wrapping_add(v172 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64).wrapping_add(v175 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64
        ^ 930979807 as u64 as u64) as u32;
    let mut v181: u32 = ((v179 as u64) << 1 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        & 1861959614 as u64 as u64) as u32;
    let mut v183: u32 = (v182 as u64).wrapping_add(v180 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64)
        .wrapping_add(3363987489 as u64 as u64) as u32;
    let mut v185: u32 = (v184 as u64 >> 5 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64
        ^ 3753770943 as u64 as u64) as u32;
    let mut v187: u32 = (v186 as u64).wrapping_add(v183 as u64)
        as u32;
    let mut v188: u32 = (v184 as u64 >> 4 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64
        & 259784574 as u64 as u64) as u32;
    let mut v190: u32 = (v187 as u64).wrapping_add(v189 as u64)
        as u32;
    let mut v191: u32 = ((v190 as u64) << 1 as u64)
        as u32;
    let mut v192: u32 = (v191 as u64)
        .wrapping_add(1367916740 as u64 as u64) as u32;
    let mut v193: u32 = (v192 as u64
        & 1478146380 as u64 as u64) as u32;
    let mut v194: u32 = (v190 as u64).wrapping_sub(v193 as u64)
        as u32;
    let mut v195: u64 = v6
        .wrapping_add(18446744073709550688 as u64 as u64);
    let mut v196: u64 = temari_payload_read_sized::<8>(ctx, v195);
    let mut v197: u64 = v6
        .wrapping_add(18446744073709551048 as u64 as u64);
    let mut v198: u64 = temari_payload_read_sized::<8>(ctx, v197);
    let mut v199: u64 = v198 ^ v196;
    let mut v200: u32 = v199 as u32;
    let mut v201: u32 = (v200 as u64 >> 2 as u64)
        as u32;
    let mut v202: u32 = (v201 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v203: u32 = (v202 as u64
        ^ 117444749 as u64 as u64) as u32;
    let mut v204: u32 = ((v203 as u64) << 1 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64
        & 4220698 as u64 as u64) as u32;
    let mut v206: u32 = (v203 as u64)
        .wrapping_add(2128813 as u64 as u64) as u32;
    let mut v207: u32 = (v206 as u64).wrapping_sub(v205 as u64)
        as u32;
    let mut v208: u32 = (v207 as u64
        ^ 147372 as u64 as u64) as u32;
    let mut v209: u32 = ((v208 as u64) << 1 as u64)
        as u32;
    let mut v210: u32 = (v209 as u64
        & 1689696516 as u64 as u64) as u32;
    let mut v211: u32 = (v208 as u64)
        .wrapping_add(844848322 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64).wrapping_sub(v210 as u64)
        as u32;
    let mut v213: u32 = v196 as u32;
    let mut v214: u32 = (v213 as u64 >> 2 as u64)
        as u32;
    let mut v215: u32 = (v214 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64
        ^ 33693956 as u64 as u64) as u32;
    let mut v217: u32 = ((v216 as u64) << 1 as u64)
        as u32;
    let mut v218: u32 = (v217 as u64
        & 8545296 as u64 as u64) as u32;
    let mut v219: u32 = (v216 as u64)
        .wrapping_add(5865000 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64).wrapping_sub(v218 as u64)
        as u32;
    let mut v221: u32 = (v220 as u64
        ^ 1408524 as u64 as u64) as u32;
    let mut v222: u32 = ((v221 as u64) << 1 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64
        & 1323144528 as u64 as u64) as u32;
    let mut v224: u32 = (v221 as u64)
        .wrapping_add(662620906 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64).wrapping_sub(v223 as u64)
        as u32;
    let mut v226: u64 = v6
        .wrapping_add(18446744073709551232 as u64 as u64);
    let mut v227: u64 = temari_payload_read_sized::<8>(ctx, v226);
    let mut v228: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v229: u64 = temari_payload_read_sized::<8>(ctx, v228);
    let mut v230: u64 = v229
        .wrapping_add(10 as u64 as u64);
    let mut v231: u64 = v230 & 4294967295 as u64 as u64;
    let mut v232: u32 = (v194 as u64)
        .wrapping_add(349289736 as u64 as u64) as u32;
    let mut v233: u64 = v6
        .wrapping_add(18446744073709550248 as u64 as u64);
    let mut v234: u64 = temari_payload_read_sized::<4>(ctx, v233);
    let mut v235: u32 = (v232 as u64 >> 14 as u64)
        as u32;
    let mut v236: u32 = (v235 as u64
        ^ 2143875981 as u64 as u64) as u32;
    let mut v237: u32 = (v232 as u64 >> 13 as u64)
        as u32;
    let mut v238: u32 = (v237 as u64
        & 147066 as u64 as u64) as u32;
    let mut v239: u32 = (v238 as u64
        ^ 137312 as u64 as u64) as u32;
    let mut v240: u32 = (v232 as u64
        ^ 2066495317 as u64 as u64) as u32;
    let mut v241: u32 = (v240 as u64)
        .wrapping_add(2151080131 as u64 as u64) as u32;
    let mut v242: u32 = (v241 as u64).wrapping_add(v236 as u64)
        as u32;
    let mut v243: u32 = (v242 as u64).wrapping_add(v239 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64
        ^ 2671927038 as u64 as u64) as u32;
    let mut v245: u32 = ((v243 as u64) << 1 as u64)
        as u32;
    let mut v246: u32 = (v245 as u64
        & 1048886780 as u64 as u64) as u32;
    let mut v247: u32 = (v246 as u64).wrapping_add(v244 as u64)
        as u32;
    let mut v248: u32 = (v232 as u64 >> 2 as u64)
        as u32;
    let mut v249: u32 = (v248 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v250: u32 = (v249 as u64
        ^ 109183236 as u64 as u64) as u32;
    let mut v251: u32 = ((v250 as u64) << 1 as u64)
        as u32;
    let mut v252: u32 = (v251 as u64
        & 33947656 as u64 as u64) as u32;
    let mut v253: u32 = (v250 as u64)
        .wrapping_add(18320484 as u64 as u64) as u32;
    let mut v254: u32 = (v253 as u64).wrapping_sub(v252 as u64)
        as u32;
    let mut v255: u32 = (v254 as u64
        ^ 1449569 as u64 as u64) as u32;
    let mut v256: u32 = ((v255 as u64) << 1 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64
        & 1838031976 as u64 as u64) as u32;
    let mut v258: u32 = (v255 as u64)
        .wrapping_add(919035508 as u64 as u64) as u32;
    let mut v259: u32 = (v258 as u64).wrapping_sub(v257 as u64)
        as u32;
    let mut v260: u32 = (v247 as u64)
        .wrapping_add(1623040258 as u64 as u64) as u32;
    let mut v261: u32 = (v260 as u64 >> 7 as u64)
        as u32;
    let mut v262: u32 = (v261 as u64
        ^ 3360555072 as u64 as u64) as u32;
    let mut v263: u32 = (v260 as u64 >> 6 as u64)
        as u32;
    let mut v264: u32 = (v263 as u64
        & 56885118 as u64 as u64) as u32;
    let mut v265: u32 = (v247 as u64)
        .wrapping_add(2557452482 as u64 as u64) as u32;
    let mut v266: u32 = (v265 as u64).wrapping_add(v262 as u64)
        as u32;
    let mut v267: u32 = (v266 as u64).wrapping_sub(v264 as u64)
        as u32;
    let mut v268: u32 = ((v267 as u64) << 1 as u64)
        as u32;
    let mut v269: u32 = (v268 as u64
        & 2296568648 as u64 as u64) as u32;
    let mut v270: u32 = (v267 as u64).wrapping_sub(v269 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64)
        .wrapping_add(1148284324 as u64 as u64) as u32;
    let mut v272: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v273: u64 = temari_payload_read_sized::<4>(ctx, v272);
    let mut v274: u32 = v273 as u32;
    let mut v275: u32 = (v271 as u64 >> 2 as u64)
        as u32;
    let mut v276: u32 = (v275 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v277: u32 = (v276 as u64
        ^ 88092932 as u64 as u64) as u32;
    let mut v278: u32 = ((v277 as u64) << 1 as u64)
        as u32;
    let mut v279: u32 = (v278 as u64
        & 184820752 as u64 as u64) as u32;
    let mut v280: u32 = (v277 as u64)
        .wrapping_add(93232666 as u64 as u64) as u32;
    let mut v281: u32 = (v280 as u64).wrapping_sub(v279 as u64)
        as u32;
    let mut v282: u32 = (v281 as u64
        ^ 293788231 as u64 as u64) as u32;
    let mut v283: u32 = ((v282 as u64) << 1 as u64)
        as u32;
    let mut v284: u32 = (v283 as u64
        & 3413956794 as u64 as u64) as u32;
    let mut v285: u32 = (v282 as u64)
        .wrapping_add(1706978397 as u64 as u64) as u32;
    let mut v286: u32 = (v285 as u64).wrapping_sub(v284 as u64)
        as u32;
    let mut v287: u32 = (v271 as u64
        ^ 1148284324 as u64 as u64) as u32;
    let mut v288: u32 = (v287 as u64)
        .wrapping_add(1823944505 as u64 as u64) as u32;
    let mut v289: u32 = (v288 as u64
        ^ 2080230874 as u64 as u64) as u32;
    let mut v290: u32 = ((v288 as u64) << 1 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64
        & 4160461748 as u64 as u64) as u32;
    let mut v292: u32 = (v291 as u64).wrapping_add(v289 as u64)
        as u32;
    let mut v293: u32 = (v292 as u64)
        .wrapping_add(2214736422 as u64 as u64) as u32;
    let mut v294: u32 = (v293 as u64 >> 8 as u64)
        as u32;
    let mut v295: u32 = (v294 as u64
        ^ 2168857218 as u64 as u64) as u32;
    let mut v296: u32 = (v295 as u64).wrapping_add(v292 as u64)
        as u32;
    let mut v297: u32 = (v293 as u64 >> 7 as u64)
        as u32;
    let mut v298: u32 = (v297 as u64
        & 24361722 as u64 as u64) as u32;
    let mut v299: u32 = (v296 as u64).wrapping_sub(v298 as u64)
        as u32;
    let mut v300: u32 = (v299 as u64)
        .wrapping_add(45879204 as u64 as u64) as u32;
    let mut v301: u32 = (v300 as u64 >> 4 as u64)
        as u32;
    let mut v302: u32 = (v301 as u64
        ^ 2072730407 as u64 as u64) as u32;
    let mut v303: u32 = (v300 as u64 >> 3 as u64)
        as u32;
    let mut v304: u32 = (v303 as u64
        & 387364430 as u64 as u64) as u32;
    let mut v305: u32 = (v299 as u64)
        .wrapping_add(1505417156 as u64 as u64) as u32;
    let mut v306: u32 = (v305 as u64).wrapping_add(v302 as u64)
        as u32;
    let mut v307: u32 = (v306 as u64).wrapping_add(v304 as u64)
        as u32;
    let mut v308: u32 = ((v307 as u64) << 1 as u64)
        as u32;
    let mut v309: u32 = (v308 as u64)
        .wrapping_add(451656050 as u64 as u64) as u32;
    let mut v310: u32 = (v309 as u64
        & 506717680 as u64 as u64) as u32;
    let mut v311: u32 = (v307 as u64).wrapping_sub(v310 as u64)
        as u32;
    let mut v312: u32 = (v311 as u64)
        .wrapping_add(1016057777 as u64 as u64) as u32;
    let mut v313: u32 = (v312 as u64 >> 2 as u64)
        as u32;
    let mut v314: u32 = (v313 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v315: u32 = (v314 as u64
        ^ 614609549 as u64 as u64) as u32;
    let mut v316: u32 = ((v315 as u64) << 1 as u64)
        as u32;
    let mut v317: u32 = (v316 as u64
        & 193201154 as u64 as u64) as u32;
    let mut v318: u32 = (v315 as u64)
        .wrapping_add(96895491 as u64 as u64) as u32;
    let mut v319: u32 = (v318 as u64).wrapping_sub(v317 as u64)
        as u32;
    let mut v320: u32 = (v319 as u64
        ^ 65963107 as u64 as u64) as u32;
    let mut v321: u32 = ((v320 as u64) << 1 as u64)
        as u32;
    let mut v322: u32 = (v321 as u64
        & 2627168716 as u64 as u64) as u32;
    let mut v323: u32 = (v320 as u64).wrapping_sub(v322 as u64)
        as u32;
    let mut v324: u32 = (v323 as u64)
        .wrapping_add(1313584358 as u64 as u64) as u32;
    let mut v325: u64 = v324 as u64;
    let mut v326: u32 = (v312 as u64
        ^ 253358840 as u64 as u64) as u32;
    let mut v327: u32 = (v326 as u64)
        .wrapping_add(2365516487 as u64 as u64) as u32;
    let mut v328: u32 = (v327 as u64
        ^ 1610594813 as u64 as u64) as u32;
    let mut v329: u32 = ((v327 as u64) << 1 as u64)
        as u32;
    let mut v330: u32 = (v329 as u64
        & 3221189626 as u64 as u64) as u32;
    let mut v331: u32 = (v330 as u64).wrapping_add(v328 as u64)
        as u32;
    let mut v332: u32 = (v331 as u64)
        .wrapping_add(2684372483 as u64 as u64) as u32;
    let mut v333: u32 = (v332 as u64 >> 10 as u64)
        as u32;
    let mut v334: u32 = (v333 as u64
        ^ 1844916202 as u64 as u64) as u32;
    let mut v335: u32 = (v334 as u64).wrapping_add(v331 as u64)
        as u32;
    let mut v336: u32 = (v332 as u64 >> 9 as u64)
        as u32;
    let mut v337: u32 = (v336 as u64
        & 7233492 as u64 as u64) as u32;
    let mut v338: u32 = (v335 as u64).wrapping_add(v337 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64)
        .wrapping_add(839456281 as u64 as u64) as u32;
    let mut v340: u32 = (v339 as u64 >> 1 as u64)
        as u32;
    let mut v341: u32 = (v340 as u64
        ^ 4017400638 as u64 as u64) as u32;
    let mut v342: u32 = (v339 as u64
        & 3739833980 as u64 as u64) as u32;
    let mut v343: u32 = (v342 as u64).wrapping_add(v338 as u64)
        as u32;
    let mut v344: u32 = (v343 as u64).wrapping_add(v341 as u64)
        as u32;
    let mut v345: u32 = ((v344 as u64) << 1 as u64)
        as u32;
    let mut v346: u32 = (v345 as u64)
        .wrapping_add(2234045878 as u64 as u64) as u32;
    let mut v347: u32 = (v346 as u64
        & 3983767778 as u64 as u64) as u32;
    let mut v348: u32 = (v344 as u64).wrapping_sub(v347 as u64)
        as u32;
    let mut v349: u32 = (v348 as u64)
        .wrapping_add(3108906828 as u64 as u64) as u32;
    let mut v350: u32 = (v349 as u64
        ^ 1991883889 as u64 as u64) as u32;
    let mut v351: u32 = (v350 as u64)
        .wrapping_add(3194235058 as u64 as u64) as u32;
    let mut v352: u32 = (v351 as u64
        ^ 3150428669 as u64 as u64) as u32;
    let mut v353: u32 = ((v351 as u64) << 1 as u64)
        as u32;
    let mut v354: u32 = (v353 as u64
        & 2005890042 as u64 as u64) as u32;
    let mut v355: u32 = (v354 as u64).wrapping_add(v352 as u64)
        as u32;
    let mut v356: u32 = (v355 as u64)
        .wrapping_add(1144538627 as u64 as u64) as u32;
    let mut v357: u32 = (v356 as u64 >> 10 as u64)
        as u32;
    let mut v358: u32 = (v357 as u64
        ^ 2088498995 as u64 as u64) as u32;
    let mut v359: u32 = (v358 as u64).wrapping_add(v355 as u64)
        as u32;
    let mut v360: u32 = (v356 as u64 >> 9 as u64)
        as u32;
    let mut v361: u32 = (v360 as u64
        & 7859814 as u64 as u64) as u32;
    let mut v362: u32 = (v359 as u64).wrapping_add(v361 as u64)
        as u32;
    let mut v363: u32 = (v362 as u64)
        .wrapping_add(3351006928 as u64 as u64) as u32;
    let mut v364: u32 = (v363 as u64 >> 8 as u64)
        as u32;
    let mut v365: u32 = (v364 as u64
        ^ 3753902079 as u64 as u64) as u32;
    let mut v366: u32 = (v365 as u64).wrapping_add(v362 as u64)
        as u32;
    let mut v367: u32 = (v363 as u64 >> 7 as u64)
        as u32;
    let mut v368: u32 = (v367 as u64
        & 25165822 as u64 as u64) as u32;
    let mut v369: u32 = (v366 as u64).wrapping_add(v368 as u64)
        as u32;
    let mut v370: u32 = ((v369 as u64) << 1 as u64)
        as u32;
    let mut v371: u32 = (v370 as u64)
        .wrapping_add(1341693346 as u64 as u64) as u32;
    let mut v372: u32 = (v371 as u64
        & 1219317114 as u64 as u64) as u32;
    let mut v373: u32 = (v369 as u64).wrapping_sub(v372 as u64)
        as u32;
    let mut v374: u32 = (v373 as u64)
        .wrapping_add(206763406 as u64 as u64) as u32;
    let mut v375: u64 = v374 as u64;
    let mut v376: u32 = (v349 as u64 >> 2 as u64)
        as u32;
    let mut v377: u32 = (v376 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v378: u32 = (v377 as u64
        ^ 734016388 as u64 as u64) as u32;
    let mut v379: u32 = ((v378 as u64) << 1 as u64)
        as u32;
    let mut v380: u32 = (v379 as u64
        & 1262887680 as u64 as u64) as u32;
    let mut v381: u32 = (v378 as u64)
        .wrapping_add(3853507040 as u64 as u64) as u32;
    let mut v382: u32 = (v381 as u64).wrapping_sub(v380 as u64)
        as u32;
    let mut v383: u32 = (v382 as u64
        ^ 1167035880 as u64 as u64) as u32;
    let mut v384: u32 = ((v383 as u64) << 1 as u64)
        as u32;
    let mut v385: u32 = (v384 as u64
        & 357417490 as u64 as u64) as u32;
    let mut v386: u32 = (v383 as u64).wrapping_sub(v385 as u64)
        as u32;
    let mut v387: u32 = (v386 as u64)
        .wrapping_add(2326192395 as u64 as u64) as u32;
    let mut v388: u64 = v387 as u64;
    let mut v389: u32 = (v374 as u64 >> 2 as u64)
        as u32;
    let mut v390: u32 = (v389 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v391: u32 = (v390 as u64
        ^ 172036096 as u64 as u64) as u32;
    let mut v392: u32 = ((v391 as u64) << 1 as u64)
        as u32;
    let mut v393: u32 = (v392 as u64
        & 419430424 as u64 as u64) as u32;
    let mut v394: u32 = (v391 as u64)
        .wrapping_add(480021614 as u64 as u64) as u32;
    let mut v395: u32 = (v394 as u64).wrapping_sub(v393 as u64)
        as u32;
    let mut v396: u32 = (v395 as u64
        ^ 244879856 as u64 as u64) as u32;
    let mut v397: u64 = v396 as u64;
    let mut v398: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v398, v375);
    let mut v400: u32 = (v374 as u64
        ^ 609658557 as u64 as u64) as u32;
    let mut v401: u32 = (v400 as u64)
        .wrapping_add(2389116918 as u64 as u64) as u32;
    let mut v402: u32 = (v401 as u64
        ^ 4226637628 as u64 as u64) as u32;
    let mut v403: u32 = ((v401 as u64) << 1 as u64)
        as u32;
    let mut v404: u32 = (v403 as u64
        & 4158307960 as u64 as u64) as u32;
    let mut v405: u32 = (v404 as u64).wrapping_add(v402 as u64)
        as u32;
    let mut v406: u32 = (v405 as u64)
        .wrapping_add(68329668 as u64 as u64) as u32;
    let mut v407: u32 = (v406 as u64 >> 10 as u64)
        as u32;
    let mut v408: u32 = (v407 as u64
        ^ 4294967259 as u64 as u64) as u32;
    let mut v409: u32 = (v408 as u64).wrapping_add(v405 as u64)
        as u32;
    let mut v410: u32 = (v406 as u64 >> 9 as u64)
        as u32;
    let mut v411: u32 = (v410 as u64
        & 8388534 as u64 as u64) as u32;
    let mut v412: u32 = (v409 as u64).wrapping_add(v411 as u64)
        as u32;
    let mut v413: u32 = (v412 as u64)
        .wrapping_add(68329705 as u64 as u64) as u32;
    let mut v414: u32 = (v413 as u64 >> 2 as u64)
        as u32;
    let mut v415: u32 = (v414 as u64
        ^ 3288334890 as u64 as u64) as u32;
    let mut v416: u32 = (v413 as u64 >> 1 as u64)
        as u32;
    let mut v417: u32 = (v416 as u64
        & 2013264810 as u64 as u64) as u32;
    let mut v418: u32 = (v412 as u64)
        .wrapping_add(1074962111 as u64 as u64) as u32;
    let mut v419: u32 = (v418 as u64).wrapping_add(v415 as u64)
        as u32;
    let mut v420: u32 = (v419 as u64).wrapping_sub(v417 as u64)
        as u32;
    let mut v421: u32 = ((v420 as u64) << 1 as u64)
        as u32;
    let mut v422: u32 = (v421 as u64
        & 3009239348 as u64 as u64) as u32;
    let mut v423: u32 = (v420 as u64).wrapping_sub(v422 as u64)
        as u32;
    let mut v424: u32 = (v423 as u64)
        .wrapping_add(1504619674 as u64 as u64) as u32;
    let mut v425: u64 = v170 ^ v19;
    let mut v426: u32 = v425 as u32;
    let mut v427: u32 = (v159 as u64 ^ v426 as u64) as u32;
    let mut v428: u32 = (v427 as u64 ^ v146 as u64) as u32;
    let mut v429: u32 = (v428 as u64 ^ v128 as u64) as u32;
    let mut v430: u32 = (v429 as u64 ^ v116 as u64) as u32;
    let mut v431: u32 = (v430 as u64 ^ v312 as u64) as u32;
    let mut v432: u32 = (v431 as u64 ^ v324 as u64) as u32;
    let mut v433: u32 = (v432 as u64 ^ v424 as u64) as u32;
    let mut v434: u64 = v433 as u64;
    temari_payload_write_sized::<8>(ctx, v160, v434);
    let mut v436: u32 = (v424 as u64 >> 2 as u64)
        as u32;
    let mut v437: u32 = (v436 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v438: u32 = (v437 as u64
        ^ 608174732 as u64 as u64) as u32;
    let mut v439: u32 = ((v438 as u64) << 1 as u64)
        as u32;
    let mut v440: u32 = (v439 as u64
        & 1220698394 as u64 as u64) as u32;
    let mut v441: u32 = (v438 as u64)
        .wrapping_add(610876621 as u64 as u64) as u32;
    let mut v442: u32 = (v441 as u64).wrapping_sub(v440 as u64)
        as u32;
    let mut v443: u32 = (v424 as u64
        ^ 1504619674 as u64 as u64) as u32;
    let mut v444: u32 = (v443 as u64)
        .wrapping_add(4004812012 as u64 as u64) as u32;
    let mut v445: u32 = (v444 as u64
        ^ 240754047 as u64 as u64) as u32;
    let mut v446: u32 = ((v444 as u64) << 1 as u64)
        as u32;
    let mut v447: u32 = (v446 as u64
        & 481508094 as u64 as u64) as u32;
    let mut v448: u32 = (v447 as u64).wrapping_add(v445 as u64)
        as u32;
    let mut v449: u32 = (v448 as u64)
        .wrapping_add(4054213249 as u64 as u64) as u32;
    let mut v450: u32 = (v449 as u64 >> 8 as u64)
        as u32;
    let mut v451: u32 = (v450 as u64
        ^ 2203059208 as u64 as u64) as u32;
    let mut v452: u32 = (v451 as u64).wrapping_add(v448 as u64)
        as u32;
    let mut v453: u32 = (v449 as u64 >> 7 as u64)
        as u32;
    let mut v454: u32 = (v453 as u64
        & 23066606 as u64 as u64) as u32;
    let mut v455: u32 = (v452 as u64).wrapping_sub(v454 as u64)
        as u32;
    let mut v456: u64 = v455 as u64;
    let mut v457: u32 = (v455 as u64)
        .wrapping_add(1851154041 as u64 as u64) as u32;
    let mut v458: u32 = (v457 as u64 >> 4 as u64)
        as u32;
    let mut v459: u32 = (v458 as u64
        ^ 2516599844 as u64 as u64) as u32;
    let mut v460: u32 = (v459 as u64).wrapping_add(v455 as u64)
        as u32;
    let mut v461: u64 = v6
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v461, v397);
    let mut v463: u32 = ((v396 as u64) << 1 as u64)
        as u32;
    let mut v464: u64 = v463 as u64;
    let mut v465: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v465, v464);
    let mut v467: u32 = (v442 as u64
        ^ 71900389 as u64 as u64) as u32;
    let mut v468: u64 = v467 as u64;
    let mut v469: u32 = (v457 as u64 >> 3 as u64)
        as u32;
    let mut v470: u32 = (v469 as u64
        & 335509430 as u64 as u64) as u32;
    let mut v471: u32 = (v460 as u64).wrapping_sub(v470 as u64)
        as u32;
    let mut v472: u32 = ((v471 as u64) << 1 as u64)
        as u32;
    let mut v473: u32 = (v472 as u64)
        .wrapping_add(2964075690 as u64 as u64) as u32;
    let mut v474: u32 = (v473 as u64
        & 3970859270 as u64 as u64) as u32;
    let mut v475: u64 = v6
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v475, v468);
    let mut v477: u32 = ((v467 as u64) << 1 as u64)
        as u32;
    let mut v478: u32 = (v477 as u64
        & 471657948 as u64 as u64) as u32;
    let mut v479: u64 = v478 as u64;
    let mut v480: u64 = v6
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v480, v479);
    let mut v482: u32 = (v471 as u64)
        .wrapping_add(1319983832 as u64 as u64) as u32;
    let mut v483: u32 = (v482 as u64).wrapping_sub(v474 as u64)
        as u32;
    let mut v484: u64 = v227 ^ v15;
    let mut v485: u64 = v484 ^ v234;
    let mut v486: u64 = v485 ^ v198;
    let mut v487: u32 = v486 as u32;
    let mut v488: u32 = (v225 as u64 ^ v487 as u64) as u32;
    let mut v489: u32 = (v488 as u64 ^ v212 as u64) as u32;
    let mut v490: u32 = (v489 as u64 ^ v259 as u64) as u32;
    let mut v491: u32 = (v490 as u64 ^ v232 as u64) as u32;
    let mut v492: u32 = (v491 as u64 ^ v349 as u64) as u32;
    let mut v493: u32 = (v492 as u64 ^ v387 as u64) as u32;
    let mut v494: u32 = (v493 as u64 ^ v483 as u64) as u32;
    let mut v495: u64 = v494 as u64;
    temari_payload_write_sized::<4>(ctx, v272, v495);
    let mut v497: u32 = (v483 as u64 >> 2 as u64)
        as u32;
    let mut v498: u32 = (v497 as u64
        & 803419021 as u64 as u64) as u32;
    let mut v499: u32 = (v498 as u64
        ^ 698360705 as u64 as u64) as u32;
    let mut v500: u32 = ((v499 as u64) << 1 as u64)
        as u32;
    let mut v501: u32 = (v500 as u64
        & 1275463168 as u64 as u64) as u32;
    let mut v502: u32 = (0 as u64 as u64)
        .wrapping_sub(v501 as u64) as u32;
    let mut v503: u64 = v502 as u64;
    let mut v504: u32 = (v499 as u64)
        .wrapping_add(907266928 as u64 as u64) as u32;
    let mut v505: u32 = (v504 as u64).wrapping_sub(v501 as u64)
        as u32;
    let mut v506: u32 = (v505 as u64
        ^ 302176467 as u64 as u64) as u32;
    let mut v507: u64 = v506 as u64;
    let mut v508: u64 = v6
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v508, v507);
    let mut v510: u32 = ((v506 as u64) << 1 as u64)
        as u32;
    let mut v511: u32 = (v510 as u64
        & 2158760968 as u64 as u64) as u32;
    let mut v512: u64 = v511 as u64;
    let mut v513: u64 = v6
        .wrapping_add(18446744073709551496 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v513, v512);
    let mut v515: u64 = v89 ^ v91;
    let mut v516: u64 = v515 ^ v58;
    let mut v517: u32 = v516 as u32;
    let mut v518: u32 = (v87 as u64 ^ v517 as u64) as u32;
    let mut v519: u32 = (v518 as u64 ^ v72 as u64) as u32;
    let mut v520: u32 = (v519 as u64 ^ v274 as u64) as u32;
    let mut v521: u32 = (v520 as u64 ^ v54 as u64) as u32;
    let mut v522: u32 = (v521 as u64 ^ v286 as u64) as u32;
    let mut v523: u32 = (v522 as u64 ^ v42 as u64) as u32;
    let mut v524: u32 = (v523 as u64 ^ v271 as u64) as u32;
    let mut v525: u64 = v524 as u64;
    let mut v526: u64 = v6
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v526, v525);
    let mut v528: u64 = v6
        .wrapping_add(18446744073709551240 as u64 as u64);
    let mut v529: u64 = temari_payload_read_sized::<8>(ctx, v528);
    let mut v530: u64 = v529 & 4294967295 as u64 as u64;
    let mut v531: u64 = v530 ^ 869266386 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v528, v531);
    let mut v533: u64 = v6
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v534: u64 = temari_payload_read_sized::<4>(ctx, v533);
    let mut v535: u64 = v6
        .wrapping_add(18446744073709550280 as u64 as u64);
    let mut v536: u64 = temari_payload_read_sized::<4>(ctx, v535);
    let mut v537: u64 = v536 ^ v534;
    let mut v538: u64 = v537 & 4294967295 as u64 as u64;
    let mut v539: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v539, v538);
    let mut v541: u64 = v6
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v542: u64 = temari_payload_read_sized::<4>(ctx, v541);
    let mut v543: u64 = v6
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v544: u64 = temari_payload_read_sized::<4>(ctx, v543);
    let mut v545: u64 = v544 ^ v542;
    let mut v546: u64 = v545 & 4294967295 as u64 as u64;
    let mut v547: u64 = v546 ^ 3638142115 as u64 as u64;
    let mut v548: u64 = v229 << 32 as u64;
    let mut v549: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v550: u64 = (v548 as i64 >> 30 as u64)
        as u64;
    let mut v551: u64 = v549.wrapping_add(v550);
    let mut v552: u64 = temari_payload_read_sized::<4>(ctx, v551);
    let mut v553: u64 = v552 << 32 as u64;
    let mut v554: u64 = (v553 as i64 >> 32 as u64)
        as u64;
    let mut v555: u64 = p1
        .wrapping_add(4017833 as u64 as u64);
    let mut v556: u64 = v554.wrapping_add(v555);
    let mut v557: u8 = ((v556 < v555) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v558: u64 = (18446744073705533782 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v559: u64 = v558 ^ v554;
    let mut v560: u64 = v556 ^ v555;
    let mut v561: u64 = v560 & v559;
    let mut v562: u8 = ((v556 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v563: u8 = v556 as u8;
    let mut v564: u8 = (v563 as u64 >> 4 as u64)
        as u8;
    let mut v565: u8 = (v564 as u64 ^ v563 as u64) as u8;
    let mut v566: u8 = (v565 as u64 >> 2 as u64)
        as u8;
    let mut v567: u8 = (v566 as u64 ^ v565 as u64) as u8;
    let mut v568: u8 = (v567 as u64 >> 1 as u64)
        as u8;
    let mut v569: u8 = (v568 as u64 ^ v567 as u64) as u8;
    temari_payload_write_sized::<4>(ctx, v541, v547);
    let mut v571: u64 = temari_payload_read_sized::<8>(ctx, v528);
    let mut v572: u64 = p1
        .wrapping_add(6880032 as u64 as u64);
    let mut v573: u64 = v556.wrapping_sub(p1);
    *p0 = v554;
    *v0 = v468;
    *v1 = v556;
    *v2 = v503;
    *v3 = v388;
    *v4 = v456;
    *v5 = v6;
    *v7 = v8;
    *v9 = 182286839 as u64 as u64;
    *v10 = v572;
    *v11 = v325;
    *v12 = v231;
    *v13 = v547;
    *v14 = v571;
    *v16 = v495;
    *v18 = v229;
    let mut v590: u8 = ((v569 as u64) << 2 as u64)
        as u8;
    let mut v591: u8 = (v590 as u64
        & 4 as u64 as u64) as u8;
    let mut v592: u8 = v557;
    let mut v593: u8 = (v591 as u64 | v592 as u64) as u8;
    let mut v594: u8 = (v593 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v595: u64 = v594 as u64;
    let mut v596: u64 = (if v562 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v597: u64 = v556 >> 56 as u64;
    let mut v598: u64 = v597 & 128 as u64 as u64;
    let mut v599: u64 = v561 >> 52 as u64;
    let mut v600: u64 = v599 & 2048 as u64 as u64;
    let mut v601: u64 = v598 | v596;
    let mut v602: u64 = v601 | v600;
    let mut v603: u64 = v602 | v595;
    *v20 = v603;
    *v21 = 2245 as u64 as u64;
    return v573;
}
pub(crate) unsafe fn temari_payload_block_3d5750(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v23: u32 = v10 as u32;
    let mut v24: u32 = (v23 as u64
        ^ 182286839 as u64 as u64) as u32;
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v6
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = (v24 as u64 & v28 as u64) as u32;
    let mut v30: u32 = ((v29 as u64) << 1 as u64)
        as u32;
    let mut v31: u32 = (v30 as u64
        & 2122320938 as u64 as u64) as u32;
    let mut v32: u32 = (v29 as u64).wrapping_sub(v31 as u64) as u32;
    let mut v33: u32 = ((v32 as u64) << 1 as u64)
        as u32;
    let mut v34: u32 = (v33 as u64)
        .wrapping_add(4269804586 as u64 as u64) as u32;
    let mut v35: u32 = (v34 as u64
        ^ 4269804586 as u64 as u64) as u32;
    let mut v36: u32 = ((v35 as u64) << 1 as u64)
        as u32;
    let mut v37: u32 = (v36 as u64
        & 3725384488 as u64 as u64) as u32;
    let mut v38: u32 = (v35 as u64)
        .wrapping_add(1862692244 as u64 as u64) as u32;
    let mut v39: u32 = (v38 as u64).wrapping_sub(v37 as u64) as u32;
    let mut v40: u32 = (v39 as u64 ^ v23 as u64) as u32;
    let mut v41: u32 = (v40 as u64
        & 255 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64
        ^ 158 as u64 as u64) as u32;
    let mut v43: u32 = ((v42 as u64) << 1 as u64)
        as u32;
    let mut v44: u32 = (v43 as u64
        & 336 as u64 as u64) as u32;
    let mut v45: u32 = (v40 as u64
        ^ 1708856419 as u64 as u64) as u32;
    let mut v46: u32 = v18 as u32;
    let mut v47: u32 = (v45 as u64 & v46 as u64) as u32;
    let mut v48: u32 = (v42 as u64)
        .wrapping_add(43871144 as u64 as u64) as u32;
    let mut v49: u32 = (v48 as u64).wrapping_sub(v44 as u64) as u32;
    let mut v50: u32 = ((v47 as u64) << 1 as u64)
        as u32;
    let mut v51: u32 = (v50 as u64
        & 130 as u64 as u64) as u32;
    let mut v52: u32 = (v49 as u64
        ^ 14477841 as u64 as u64) as u32;
    let mut v53: u64 = v15 << 32 as u64;
    let mut v54: u64 = v53
        .wrapping_add(18446742725089820672 as u64 as u64);
    let mut v55: u32 = ((v52 as u64) << 1 as u64)
        as u32;
    let mut v56: u64 = (v54 as i64 >> 29 as u64)
        as u64;
    let mut v57: u64 = v56.wrapping_add(v12);
    let mut v58: u64 = temari_payload_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v10 << 2 as u64;
    let mut v60: u64 = v59 & 17179869180 as u64 as u64;
    let mut v61: u64 = v60 ^ 729147264 as u64 as u64;
    let mut v62: u64 = v61
        .wrapping_add(18446744073488278121 as u64 as u64);
    let mut v63: u64 = v62.wrapping_add(v58);
    let mut v64: u64 = temari_payload_read_sized::<4>(ctx, v63);
    let mut v65: u32 = v64 as u32;
    let mut v66: u32 = (v65 as u64
        ^ 1563178242 as u64 as u64) as u32;
    let mut v67: u32 = (v55 as u64
        & 75696858 as u64 as u64) as u32;
    let mut v68: u32 = (v66 as u64 & v28 as u64) as u32;
    let mut v69: u32 = ((v68 as u64) << 1 as u64)
        as u32;
    let mut v70: u32 = (v69 as u64
        & 238425278 as u64 as u64) as u32;
    let mut v71: u32 = (v68 as u64).wrapping_sub(v70 as u64) as u32;
    let mut v72: u32 = ((v71 as u64) << 1 as u64)
        as u32;
    let mut v73: u32 = (v72 as u64)
        .wrapping_add(238425278 as u64 as u64) as u32;
    let mut v74: u32 = (v73 as u64
        ^ 238425278 as u64 as u64) as u32;
    let mut v75: u32 = (v52 as u64)
        .wrapping_add(1878775149 as u64 as u64) as u32;
    let mut v76: u32 = (v75 as u64).wrapping_sub(v67 as u64) as u32;
    let mut v77: u32 = ((v74 as u64) << 1 as u64)
        as u32;
    let mut v78: u32 = (v77 as u64
        & 3731956420 as u64 as u64) as u32;
    let mut v79: u32 = (v76 as u64
        ^ 1840927785 as u64 as u64) as u32;
    let mut v80: u64 = v79 as u64;
    let mut v81: u32 = (v47 as u64)
        .wrapping_add(193 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64).wrapping_sub(v51 as u64) as u32;
    let mut v83: u32 = (v82 as u64
        & 255 as u64 as u64) as u32;
    let mut v84: u64 = v6
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v85: u64 = temari_payload_read_sized::<4>(ctx, v84);
    let mut v86: u64 = v85 & 31 as u64 as u64;
    let mut v87: u64 = v80 << v86;
    let mut v88: u64 = v6
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v89: u64 = temari_payload_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v89 & 31 as u64 as u64;
    let mut v91: u32 = (v83 as u64
        ^ 193 as u64 as u64) as u32;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = v92 >> v90;
    let mut v94: u32 = (v74 as u64)
        .wrapping_add(1865978210 as u64 as u64) as u32;
    let mut v95: u32 = (v94 as u64).wrapping_sub(v78 as u64) as u32;
    let mut v96: u64 = v6
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v97: u64 = temari_payload_read_sized::<4>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u64 = v97 & 4294967295 as u64 as u64;
    let mut v100: u64 = v87 << 1 as u64;
    let mut v101: u64 = v100 & 236 as u64 as u64;
    let mut v102: u32 = (v95 as u64 ^ v65 as u64) as u32;
    let mut v103: u32 = (v102 as u64
        ^ 840213600 as u64 as u64) as u32;
    let mut v104: u64 = v93 << 1 as u64;
    let mut v105: u64 = v104 & 126 as u64 as u64;
    let mut v106: u32 = (v103 as u64 & v46 as u64) as u32;
    let mut v107: u32 = ((v106 as u64) << 1 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64
        & 2721236920 as u64 as u64) as u32;
    let mut v109: u32 = (v106 as u64)
        .wrapping_add(1360618460 as u64 as u64) as u32;
    let mut v110: u32 = (v109 as u64).wrapping_sub(v108 as u64)
        as u32;
    let mut v111: u32 = (v103 as u64 & v98 as u64) as u32;
    let mut v112: u32 = ((v111 as u64) << 1 as u64)
        as u32;
    let mut v113: u32 = (v112 as u64
        & 3139643682 as u64 as u64) as u32;
    let mut v114: u32 = (v111 as u64)
        .wrapping_add(1569821841 as u64 as u64) as u32;
    let mut v115: u32 = (v114 as u64).wrapping_sub(v113 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64
        ^ 1569821841 as u64 as u64) as u32;
    let mut v117: u64 = v116 as u64;
    let mut v118: u32 = (v110 as u64
        ^ 1360618460 as u64 as u64) as u32;
    let mut v119: u64 = v118 as u64;
    let mut v120: u64 = v117 << v86;
    let mut v121: u64 = v6
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v122: u64 = temari_payload_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v122 & 31 as u64 as u64;
    let mut v124: u64 = v119 >> v123;
    let mut v125: u64 = v87
        .wrapping_add(246 as u64 as u64);
    let mut v126: u64 = v125.wrapping_sub(v101);
    let mut v127: u64 = v120 ^ 937557471 as u64 as u64;
    let mut v128: u64 = v124 ^ 4294376921 as u64 as u64;
    let mut v129: u64 = v128.wrapping_add(v127);
    let mut v130: u64 = v124 & 4294376921 as u64 as u64;
    let mut v131: u64 = v130 << 1 as u64;
    let mut v132: u64 = v129.wrapping_add(v131);
    let mut v133: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v134: u64 = temari_payload_read_sized::<4>(ctx, v133);
    let mut v135: u64 = v120 << 1 as u64;
    let mut v136: u64 = v135 & 1875114942 as u64 as u64;
    let mut v137: u64 = v132.wrapping_add(v136);
    let mut v138: u64 = v137 << 1 as u64;
    let mut v139: u64 = v138
        .wrapping_add(2421033104 as u64 as u64);
    let mut v140: u64 = v139 & 3365043298 as u64 as u64;
    let mut v141: u64 = v6
        .wrapping_add(18446744073709550384 as u64 as u64);
    let mut v142: u64 = temari_payload_read_sized::<8>(ctx, v141);
    let mut v143: u64 = v93
        .wrapping_add(63 as u64 as u64);
    let mut v144: u64 = v143.wrapping_sub(v105);
    let mut v145: u64 = v144 ^ v134;
    let mut v146: u64 = v145 ^ v126;
    let mut v147: u64 = v137
        .wrapping_add(745554553 as u64 as u64);
    let mut v148: u64 = v147.wrapping_sub(v140);
    let mut v149: u64 = v146 & 255 as u64 as u64;
    let mut v150: u64 = v149 ^ 233 as u64 as u64;
    let mut v151: u64 = v6
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v152: u64 = temari_payload_read_sized::<8>(ctx, v151);
    let mut v153: u64 = v6
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v154: u64 = temari_payload_read_sized::<4>(ctx, v153);
    let mut v155: u64 = v154 ^ v152;
    let mut v156: u64 = v155 ^ v148;
    let mut v157: u64 = v156 & 4294967295 as u64 as u64;
    let mut v158: u64 = v157 ^ 1062313628 as u64 as u64;
    let mut v159: u64 = v53
        .wrapping_add(1919850381312 as u64 as u64);
    let mut v160: u64 = v150 << 2 as u64;
    let mut v161: u64 = v160.wrapping_add(v142);
    temari_payload_write_sized::<4>(ctx, v161, v158);
    let mut v163: u64 = (v159 as i64 >> 29 as u64)
        as u64;
    let mut v164: u64 = v163.wrapping_add(v12);
    let mut v165: u64 = temari_payload_read_sized::<8>(ctx, v164);
    let mut v166: u64 = v10 << 1 as u64;
    let mut v167: u64 = v166 & 8589934590 as u64 as u64;
    let mut v168: u64 = v167 ^ 364573672 as u64 as u64;
    let mut v169: u64 = v168
        .wrapping_add(18446744072931771950 as u64 as u64);
    let mut v170: u64 = v169.wrapping_add(v165);
    let mut v171: u64 = temari_payload_read_sized::<2>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = (v172 as u64
        & 65535 as u64 as u64) as u32;
    let mut v174: u32 = ((v172 as u64) << 1 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64
        & 131070 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64)
        .wrapping_add(4294942638 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        & 4294938198 as u64 as u64) as u32;
    let mut v178: u32 = (v173 as u64).wrapping_sub(v177 as u64)
        as u32;
    let mut v179: u32 = ((v178 as u64) << 1 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64)
        .wrapping_add(4294913540 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64
        ^ 4294938198 as u64 as u64) as u32;
    let mut v182: u64 = v181 as u64;
    let mut v183: u32 = (v181 as u64
        & 32482 as u64 as u64) as u32;
    let mut v184: u32 = (v180 as u64
        & 16544 as u64 as u64) as u32;
    let mut v185: u32 = (v183 as u64 ^ v184 as u64) as u32;
    let mut v186: u32 = (v178 as u64)
        .wrapping_add(4294940418 as u64 as u64) as u32;
    let mut v187: u32 = (v181 as u64)
        .wrapping_add(15939 as u64 as u64) as u32;
    let mut v188: u32 = ((v185 as u64) << 1 as u64)
        as u32;
    let mut v189: u32 = (v187 as u64).wrapping_sub(v188 as u64)
        as u32;
    let mut v190: u32 = ((v186 as u64) << 4 as u64)
        as u32;
    let mut v191: u32 = (v190 as u64
        ^ 29360 as u64 as u64) as u32;
    let mut v192: u32 = (v191 as u64
        | 21438 as u64 as u64) as u32;
    let mut v193: u32 = (v192 as u64 ^ v190 as u64) as u32;
    let mut v194: u32 = ((v193 as u64) << 1 as u64)
        as u32;
    let mut v195: u32 = (v194 as u64
        ^ 4294950371 as u64 as u64) as u32;
    let mut v196: u64 = v195 as u64;
    let mut v197: u32 = (v191 as u64)
        .wrapping_add(21429 as u64 as u64) as u32;
    let mut v198: u32 = (v197 as u64).wrapping_add(v195 as u64)
        as u32;
    let mut v199: u32 = ((v24 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        & 364573678 as u64 as u64) as u32;
    let mut v202: u32 = (v189 as u64 ^ v198 as u64) as u32;
    let mut v203: u32 = (v202 as u64 ^ v186 as u64) as u32;
    let mut v204: u32 = (v203 as u64
        & 65535 as u64 as u64) as u32;
    let mut v205: u32 = (v204 as u64
        ^ 10972 as u64 as u64) as u32;
    let mut v206: u32 = ((v205 as u64) << 1 as u64)
        as u32;
    let mut v207: u32 = (v206 as u64
        & 120 as u64 as u64) as u32;
    let mut v208: u32 = (v24 as u64).wrapping_sub(v201 as u64)
        as u32;
    let mut v209: u32 = (v208 as u64)
        .wrapping_add(182286840 as u64 as u64) as u32;
    let mut v210: u64 = v209 as u64;
    let mut v211: u32 = (v205 as u64)
        .wrapping_add(1669988412 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64).wrapping_sub(v207 as u64)
        as u32;
    let mut v213: u64 = v6
        .wrapping_add(18446744073709551408 as u64 as u64);
    let mut v214: u64 = temari_payload_read_sized::<8>(ctx, v213);
    let mut v215: u64 = v6
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v216: u64 = temari_payload_read_sized::<4>(ctx, v215);
    let mut v217: u64 = v216 ^ v214;
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = (v212 as u64 ^ v218 as u64) as u32;
    let mut v220: u32 = (v219 as u64
        ^ 3290266520 as u64 as u64) as u32;
    let mut v221: u64 = v220 as u64;
    let mut v222: u32 = (v209 as u64
        ^ 182286592 as u64 as u64) as u32;
    let mut v223: u8 = ((v222 > 254 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v224: u8 = ((v209 != 182286847 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v225: u8 = ((v224 as u64 & v223 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v226: u64 = (if v225 as i32 != 0 {
        6 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v227: u64 = v226.wrapping_add(v15);
    let mut v228: u64 = v227 & 4294967295 as u64 as u64;
    let mut v229: u64 = v225 as u64;
    let mut v230: u8 = ((v222 < 256 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v231: u32 = v15 as u32;
    let mut v232: u32 = v230 as u32;
    let mut v233: u32 = (v232 as u64).wrapping_add(v231 as u64)
        as u32;
    let mut v234: u64 = v233 as u64;
    let mut v235: u64 = v6
        .wrapping_add(18446744073709549176 as u64 as u64);
    let mut v236: u64 = temari_payload_read_sized::<8>(ctx, v235);
    let mut v237: u64 = v160.wrapping_add(v236);
    temari_payload_write_sized::<4>(ctx, v237, v221);
    let mut v239: u64 = v233 as i32 as u64;
    let mut v240: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v241: u64 = v239 << 2 as u64;
    let mut v242: u64 = v240.wrapping_add(v241);
    let mut v243: u64 = temari_payload_read_sized::<4>(ctx, v242);
    let mut v244: u64 = v243 << 32 as u64;
    let mut v245: u64 = (v244 as i64 >> 32 as u64)
        as u64;
    let mut v246: u64 = p1
        .wrapping_add(4020048 as u64 as u64);
    let mut v247: u64 = v245.wrapping_add(v246);
    let mut v248: u8 = ((v247 < v245) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v249: u64 = (18446744073705531567 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v250: u64 = v249 ^ v245;
    let mut v251: u64 = v247 ^ v245;
    let mut v252: u64 = v251 & v250;
    let mut v253: u8 = ((v247 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v254: u8 = v247 as u8;
    let mut v255: u8 = (v254 as u64 >> 4 as u64)
        as u8;
    let mut v256: u8 = (v255 as u64 ^ v254 as u64) as u8;
    let mut v257: u8 = (v256 as u64 >> 2 as u64)
        as u8;
    let mut v258: u8 = (v257 as u64 ^ v256 as u64) as u8;
    let mut v259: u8 = (v258 as u64 >> 1 as u64)
        as u8;
    let mut v260: u8 = (v259 as u64 ^ v258 as u64) as u8;
    *p0 = v247;
    *v0 = v234;
    *v1 = v246;
    *v2 = v229;
    *v3 = v196;
    *v4 = v182;
    *v5 = v6;
    *v7 = v8;
    *v9 = v210;
    *v11 = v12;
    *v13 = v25;
    *v14 = v228;
    *v16 = v99;
    *v17 = v18;
    *v19 = v150;
    *v20 = v130;
    let mut v277: u8 = ((v260 as u64) << 2 as u64)
        as u8;
    let mut v278: u8 = (v277 as u64
        & 4 as u64 as u64) as u8;
    let mut v279: u8 = v248;
    let mut v280: u8 = (v278 as u64 | v279 as u64) as u8;
    let mut v281: u8 = (v280 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v282: u64 = v281 as u64;
    let mut v283: u64 = (if v253 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v284: u64 = v247 >> 56 as u64;
    let mut v285: u64 = v284 & 128 as u64 as u64;
    let mut v286: u64 = v252 >> 52 as u64;
    let mut v287: u64 = v286 & 2048 as u64 as u64;
    let mut v288: u64 = v285 | v283;
    let mut v289: u64 = v288 | v287;
    let mut v290: u64 = v289 | v282;
    *v21 = v290;
    *v22 = 2245 as u64 as u64;
    let mut v293: u64 = v247.wrapping_sub(p1);
    return v293;
}

