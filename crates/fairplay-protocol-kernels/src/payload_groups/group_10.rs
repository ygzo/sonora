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

pub(crate) unsafe fn temari_payload_block_406f30(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v23: u64 = temari_payload_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v23.wrapping_add(8 as u64 as u64);
    let mut v25: u64 = temari_payload_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25
        ^ 12080808863958804391 as u64 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v28: u64 = v26
        .wrapping_mul(9790516842526322222 as u64 as u64);
    let mut v29: u64 = v28
        & 11719176592340111972 as u64 as u64;
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30
        .wrapping_add(5859588296170055986 as u64 as u64);
    let mut v32: u64 = v0 ^ v31;
    let mut v33: u64 = v32
        ^ 553076901126401479 as u64 as u64;
    let mut v34: u64 = v33.wrapping_add(1 as u64 as u64);
    let mut v35: u64 = v34
        ^ 18300940016427660138 as u64 as u64;
    let mut v36: u64 = v34 << 1 as u64;
    let mut v37: u64 = v36
        & 18155135959145768660 as u64 as u64;
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u64 = v38
        .wrapping_add(145804057281891478 as u64 as u64);
    let mut v40: u64 = v39 >> 32 as u64;
    let mut v41: u64 = v40
        ^ 5803451765655668042 as u64 as u64;
    let mut v42: u64 = v40 << 1 as u64;
    let mut v43: u64 = v42 & 8488613226 as u64 as u64;
    let mut v44: u64 = v41.wrapping_add(v38);
    let mut v45: u64 = v44.wrapping_sub(v43);
    let mut v46: u64 = v45
        .wrapping_add(12789096365335775052 as u64 as u64);
    let mut v47: u64 = v46 >> 16 as u64;
    let mut v48: u64 = v46 >> 15 as u64;
    let mut v49: u64 = v47
        ^ 5368090651009203 as u64 as u64;
    let mut v50: u64 = v48
        & 522817766407832 as u64 as u64;
    let mut v51: u64 = v49.wrapping_add(v45);
    let mut v52: u64 = v51.wrapping_sub(v50);
    let mut v53: u64 = v52
        .wrapping_add(12783728274684765849 as u64 as u64);
    let mut v54: u64 = v53 >> 8 as u64;
    let mut v55: u64 = v53 >> 7 as u64;
    let mut v56: u64 = v54
        ^ 12594457800509229264 as u64 as u64;
    let mut v57: u64 = v56.wrapping_add(v52);
    let mut v58: u64 = v55
        & 31242312256319070 as u64 as u64;
    let mut v59: u64 = v57.wrapping_sub(v58);
    let mut v60: u64 = v59
        .wrapping_add(1931188990544959929 as u64 as u64);
    let mut v61: u32 = v60 as u32;
    let mut v62: u32 = ((v61 as u64) << 3 as u64)
        as u32;
    let mut v63: u32 = (v62 as u64)
        .wrapping_add(553656448 as u64 as u64) as u32;
    let mut v64: u64 = v60 << 2 as u64;
    let mut v65: u64 = v64.wrapping_add(v13);
    let mut v66: u32 = v65 as u32;
    let mut v67: u32 = (v63 as u64
        & 3985975136 as u64 as u64) as u32;
    let mut v68: u32 = (v66 as u64)
        .wrapping_add(2269815794 as u64 as u64) as u32;
    let mut v69: u32 = (v68 as u64).wrapping_sub(v67 as u64) as u32;
    let mut v70: u32 = v13 as u32;
    let mut v71: u32 = (v70 as u64)
        .wrapping_add(2378370240 as u64 as u64) as u32;
    let mut v72: u32 = (v69 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v73: u32 = (v72 as u64 ^ v71 as u64) as u32;
    let mut v74: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v75: u32 = (v74 as u64
        & 25189504 as u64 as u64) as u32;
    let mut v76: u32 = v59 as u32;
    let mut v77: u32 = (v76 as u64)
        .wrapping_add(1404296649 as u64 as u64) as u32;
    let mut v78: u32 = (v73 as u64)
        .wrapping_add(3234393925 as u64 as u64) as u32;
    let mut v79: u32 = (v78 as u64).wrapping_sub(v75 as u64) as u32;
    let mut v80: u64 = v60 << 1 as u64;
    let mut v81: u64 = v80
        .wrapping_add(670928392 as u64 as u64);
    let mut v82: u64 = v81 & 1851893950 as u64 as u64;
    let mut v83: u32 = (v79 as u64
        ^ 2883103061 as u64 as u64) as u32;
    let mut v84: u64 = v60.wrapping_sub(v82);
    let mut v85: u32 = v84 as u32;
    let mut v86: u32 = (v85 as u64)
        .wrapping_add(3408894819 as u64 as u64) as u32;
    let mut v87: u32 = ((v86 as u64) << 2 as u64)
        as u32;
    let mut v88: u32 = (v87 as u64
        ^ 3703787900 as u64 as u64) as u32;
    let mut v89: u32 = ((v83 as u64) << 1 as u64)
        as u32;
    let mut v90: u32 = ((v88 as u64) << 1 as u64)
        as u32;
    let mut v91: u32 = (v90 as u64
        & 4294465448 as u64 as u64) as u32;
    let mut v92: u32 = (v89 as u64
        & 3014353440 as u64 as u64) as u32;
    let mut v93: u32 = (v70 as u64)
        .wrapping_add(4294716374 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64).wrapping_add(v88 as u64) as u32;
    let mut v95: u32 = (v94 as u64).wrapping_sub(v91 as u64) as u32;
    let mut v96: u32 = (v95 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v97: u32 = (v70 as u64)
        .wrapping_add(2374052432 as u64 as u64) as u32;
    let mut v98: u32 = (v96 as u64 ^ v97 as u64) as u32;
    let mut v99: u64 = v80
        .wrapping_add(9194593037386978288 as u64 as u64);
    let mut v100: u32 = ((v98 as u64) << 1 as u64)
        as u32;
    let mut v101: u64 = v99
        & 4963715466024781526 as u64 as u64;
    let mut v102: u64 = v60.wrapping_sub(v101);
    let mut v103: u64 = v102
        .wrapping_add(11690840270133267811 as u64 as u64);
    let mut v104: u32 = (v83 as u64)
        .wrapping_add(3656757559 as u64 as u64) as u32;
    let mut v105: u32 = (v104 as u64).wrapping_sub(v92 as u64)
        as u32;
    let mut v106: u32 = v103 as u32;
    let mut v107: u32 = ((v106 as u64) << 2 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64
        ^ 3171552684 as u64 as u64) as u32;
    let mut v109: u32 = ((v108 as u64) << 1 as u64)
        as u32;
    let mut v110: u32 = (v100 as u64
        & 528768256 as u64 as u64) as u32;
    let mut v111: u32 = (v109 as u64
        & 2050680152 as u64 as u64) as u32;
    let mut v112: u32 = (v108 as u64)
        .wrapping_add(1025340078 as u64 as u64) as u32;
    let mut v113: u32 = (v112 as u64).wrapping_sub(v111 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v115: u32 = (v70 as u64)
        .wrapping_add(2848138240 as u64 as u64) as u32;
    let mut v116: u32 = (v114 as u64 ^ v115 as u64) as u32;
    let mut v117: u32 = ((v116 as u64) << 1 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        & 1216351616 as u64 as u64) as u32;
    let mut v119: u32 = (v98 as u64)
        .wrapping_add(1339174572 as u64 as u64) as u32;
    let mut v120: u32 = (v119 as u64).wrapping_sub(v110 as u64)
        as u32;
    let mut v121: u64 = v31 ^ v103;
    let mut v122: u64 = v121
        ^ 8295671160717322841 as u64 as u64;
    let mut v123: u64 = v122
        .wrapping_add(1 as u64 as u64);
    let mut v124: u64 = v123
        ^ 8970844727091822463 as u64 as u64;
    let mut v125: u64 = v123 << 1 as u64;
    let mut v126: u64 = v125
        & 17941689454183644926 as u64 as u64;
    let mut v127: u64 = v126.wrapping_add(v124);
    let mut v128: u64 = v127
        .wrapping_add(9475899346617729153 as u64 as u64);
    let mut v129: u32 = (v116 as u64)
        .wrapping_add(1683806148 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64).wrapping_sub(v118 as u64)
        as u32;
    let mut v131: u64 = v128 >> 32 as u64;
    let mut v132: u64 = v131 << 1 as u64;
    let mut v133: u32 = (v77 as u64 ^ v105 as u64) as u32;
    let mut v134: u32 = (v133 as u64
        ^ 2581920119 as u64 as u64) as u32;
    let mut v135: u64 = v132 & 8052765022 as u64 as u64;
    let mut v136: u64 = v131
        ^ 4620429476893968208 as u64 as u64;
    let mut v137: u32 = ((v134 as u64) << 1 as u64)
        as u32;
    let mut v138: u64 = v136.wrapping_add(v127);
    let mut v139: u64 = v138.wrapping_sub(v135);
    let mut v140: u64 = v139
        .wrapping_add(4855469869723760945 as u64 as u64);
    let mut v141: u32 = (v120 as u64
        ^ 765099813 as u64 as u64) as u32;
    let mut v142: u64 = v140 >> 16 as u64;
    let mut v143: u64 = v140 >> 15 as u64;
    let mut v144: u64 = v142
        ^ 5584516335979126785 as u64 as u64;
    let mut v145: u64 = v144.wrapping_add(v139);
    let mut v146: u64 = v143
        & 457353873997820 as u64 as u64;
    let mut v147: u64 = v145.wrapping_sub(v146);
    let mut v148: u64 = v147
        .wrapping_add(17717697607454185776 as u64 as u64);
    let mut v149: u32 = (v137 as u64
        & 4219805960 as u64 as u64) as u32;
    let mut v150: u64 = v148 >> 8 as u64;
    let mut v151: u64 = v148 >> 7 as u64;
    let mut v152: u64 = v150
        ^ 4620810527467389121 as u64 as u64;
    let mut v153: u64 = v152.wrapping_add(v147);
    let mut v154: u32 = ((v141 as u64) << 1 as u64)
        as u32;
    let mut v155: u32 = (v130 as u64
        ^ 3835466220 as u64 as u64) as u32;
    let mut v156: u64 = v151
        & 125866169995853436 as u64 as u64;
    let mut v157: u64 = v153.wrapping_sub(v156);
    let mut v158: u64 = v157 << 1 as u64;
    let mut v159: u64 = v158
        .wrapping_add(7747030086264041694 as u64 as u64);
    let mut v160: u64 = v159
        & 9088629715907072700 as u64 as u64;
    let mut v161: u32 = v17 as u32;
    let mut v162: u64 = v157
        .wrapping_add(17641201937940333005 as u64 as u64);
    let mut v163: u64 = v162.wrapping_sub(v160);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = ((v164 as u64) << 2 as u64)
        as u32;
    let mut v166: u32 = (v154 as u64
        & 3996556704 as u64 as u64) as u32;
    let mut v167: u32 = (v165 as u64
        ^ 1600562552 as u64 as u64) as u32;
    let mut v168: u32 = ((v167 as u64) << 1 as u64)
        as u32;
    let mut v169: u32 = (v168 as u64
        & 2401463520 as u64 as u64) as u32;
    let mut v170: u32 = (v70 as u64)
        .wrapping_add(2109902980 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64).wrapping_add(v134 as u64)
        as u32;
    let mut v172: u32 = (v171 as u64).wrapping_sub(v149 as u64)
        as u32;
    let mut v173: u32 = (v167 as u64)
        .wrapping_add(1200731760 as u64 as u64) as u32;
    let mut v174: u32 = (v173 as u64).wrapping_sub(v169 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v176: u32 = (v172 as u64 ^ v161 as u64) as u32;
    let mut v177: u32 = (v175 as u64
        ^ 21039120 as u64 as u64) as u32;
    let mut v178: u32 = ((v177 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 1367605536 as u64 as u64) as u32;
    let mut v180: u32 = ((v155 as u64) << 1 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64
        & 2077042176 as u64 as u64) as u32;
    let mut v182: u32 = (v177 as u64)
        .wrapping_add(4174041524 as u64 as u64) as u32;
    let mut v183: u32 = (v182 as u64).wrapping_sub(v179 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64
        ^ 3129658550 as u64 as u64) as u32;
    let mut v185: u32 = (v141 as u64)
        .wrapping_add(2000375542 as u64 as u64) as u32;
    let mut v186: u32 = (v185 as u64).wrapping_sub(v166 as u64)
        as u32;
    let mut v187: u64 = v186 as u64;
    let mut v188: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v188, v187);
    let mut v190: u32 = ((v184 as u64) << 1 as u64)
        as u32;
    let mut v191: u32 = (v190 as u64
        & 3339833220 as u64 as u64) as u32;
    let mut v192: u32 = (v184 as u64)
        .wrapping_add(1669916623 as u64 as u64) as u32;
    let mut v193: u32 = (v192 as u64).wrapping_sub(v191 as u64)
        as u32;
    let mut v194: u64 = v163
        ^ 4544314857953536350 as u64 as u64;
    let mut v195: u32 = (v176 as u64 ^ v193 as u64) as u32;
    let mut v196: u32 = (v195 as u64 ^ v164 as u64) as u32;
    let mut v197: u64 = v196 as u64;
    let mut v198: u32 = v194 as u32;
    let mut v199: u32 = ((v198 as u64) << 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64)
        .wrapping_add(3753739752 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        & 2658313072 as u64 as u64) as u32;
    let mut v202: u32 = (v198 as u64).wrapping_sub(v201 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64)
        .wrapping_add(1058542764 as u64 as u64) as u32;
    let mut v204: u32 = ((v203 as u64) << 2 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64
        ^ 1021658848 as u64 as u64) as u32;
    let mut v206: u32 = ((v205 as u64) << 1 as u64)
        as u32;
    let mut v207: u32 = (v206 as u64
        & 3570822976 as u64 as u64) as u32;
    let mut v208: u32 = (v70 as u64)
        .wrapping_add(3932895136 as u64 as u64) as u32;
    let mut v209: u32 = (v208 as u64).wrapping_add(v205 as u64)
        as u32;
    let mut v210: u32 = (v209 as u64).wrapping_sub(v207 as u64)
        as u32;
    let mut v211: u64 = v194 << 1 as u64;
    let mut v212: u64 = v211
        .wrapping_add(3455058033271049168 as u64 as u64);
    let mut v213: u64 = v212
        & 3897510058392577600 as u64 as u64;
    let mut v214: u32 = (v210 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v215: u64 = v194.wrapping_sub(v213);
    let mut v216: u64 = v215
        .wrapping_add(12899656082686589192 as u64 as u64);
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = ((v217 as u64) << 2 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64
        ^ 369151104 as u64 as u64) as u32;
    let mut v220: u32 = ((v219 as u64) << 1 as u64)
        as u32;
    let mut v221: u32 = (v220 as u64
        & 3472204136 as u64 as u64) as u32;
    let mut v222: u32 = (v219 as u64)
        .wrapping_add(1736102068 as u64 as u64) as u32;
    let mut v223: u32 = (v222 as u64).wrapping_sub(v221 as u64)
        as u32;
    let mut v224: u32 = (v70 as u64)
        .wrapping_add(2218789056 as u64 as u64) as u32;
    let mut v225: u32 = (v214 as u64 ^ v224 as u64) as u32;
    let mut v226: u32 = ((v225 as u64) << 1 as u64)
        as u32;
    let mut v227: u32 = (v226 as u64
        & 1300514944 as u64 as u64) as u32;
    let mut v228: u32 = (v223 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v229: u32 = (v228 as u64
        ^ 591594128 as u64 as u64) as u32;
    let mut v230: u32 = (v225 as u64)
        .wrapping_add(3875202406 as u64 as u64) as u32;
    let mut v231: u32 = (v230 as u64).wrapping_sub(v227 as u64)
        as u32;
    let mut v232: u32 = ((v229 as u64) << 1 as u64)
        as u32;
    let mut v233: u32 = (v232 as u64
        & 1401161984 as u64 as u64) as u32;
    let mut v234: u32 = (v231 as u64
        ^ 3271290698 as u64 as u64) as u32;
    let mut v235: u32 = (v229 as u64)
        .wrapping_add(1775682690 as u64 as u64) as u32;
    let mut v236: u32 = (v235 as u64).wrapping_sub(v233 as u64)
        as u32;
    let mut v237: u32 = ((v234 as u64) << 1 as u64)
        as u32;
    let mut v238: u32 = (v237 as u64
        & 3566084728 as u64 as u64) as u32;
    let mut v239: u64 = v31 ^ v216;
    let mut v240: u64 = v239
        ^ 5357646234754521618 as u64 as u64;
    let mut v241: u64 = v240
        .wrapping_add(1 as u64 as u64);
    let mut v242: u64 = v241
        ^ 1071152886163952380 as u64 as u64;
    let mut v243: u64 = v241 << 1 as u64;
    let mut v244: u64 = v243
        & 2142305772327904760 as u64 as u64;
    let mut v245: u64 = v244.wrapping_add(v242);
    let mut v246: u64 = v245
        .wrapping_add(17375591187545599236 as u64 as u64);
    let mut v247: u64 = v246 >> 32 as u64;
    let mut v248: u64 = v246 >> 31 as u64;
    let mut v249: u64 = v247
        ^ 4774981368675476515 as u64 as u64;
    let mut v250: u64 = v249.wrapping_add(v245);
    let mut v251: u32 = (v236 as u64
        ^ 701449866 as u64 as u64) as u32;
    let mut v252: u32 = ((v251 as u64) << 1 as u64)
        as u32;
    let mut v253: u32 = (v252 as u64
        & 3197113136 as u64 as u64) as u32;
    let mut v254: u32 = (v251 as u64)
        .wrapping_add(1598556602 as u64 as u64) as u32;
    let mut v255: u32 = (v254 as u64).wrapping_sub(v253 as u64)
        as u32;
    let mut v256: u64 = v248 & 4261066680 as u64 as u64;
    let mut v257: u64 = v250.wrapping_sub(v256);
    let mut v258: u64 = v257
        .wrapping_add(12600609818870122721 as u64 as u64);
    let mut v259: u64 = v258 >> 16 as u64;
    let mut v260: u64 = v258 >> 15 as u64;
    let mut v261: u64 = v259
        ^ 10412322819617607760 as u64 as u64;
    let mut v262: u64 = v261.wrapping_add(v257);
    let mut v263: u32 = (v70 as u64)
        .wrapping_add(3932623167 as u64 as u64) as u32;
    let mut v264: u32 = (v263 as u64).wrapping_add(v234 as u64)
        as u32;
    let mut v265: u32 = (v264 as u64).wrapping_sub(v238 as u64)
        as u32;
    let mut v266: u64 = v260
        & 561987679379294 as u64 as u64;
    let mut v267: u64 = v262.wrapping_sub(v266);
    let mut v268: u32 = (v255 as u64 ^ v217 as u64) as u32;
    let mut v269: u64 = v268 as u64;
    let mut v270: u64 = v267
        .wrapping_add(2188286999252514961 as u64 as u64);
    let mut v271: u64 = v270 >> 8 as u64;
    let mut v272: u64 = v270 >> 7 as u64;
    let mut v273: u64 = v271
        ^ 9525311744621412352 as u64 as u64;
    let mut v274: u64 = v273.wrapping_add(v267);
    let mut v275: u64 = v272
        & 116696524846006270 as u64 as u64;
    let mut v276: u64 = v274.wrapping_sub(v275);
    let mut v277: u64 = v276
        .wrapping_add(1441869304597181896 as u64 as u64);
    let mut v278: u64 = v277 << 2 as u64;
    let mut v279: u64 = v277 << 3 as u64;
    let mut v280: u64 = v279
        .wrapping_add(400168520 as u64 as u64);
    let mut v281: u64 = v280 & 307384112 as u64 as u64;
    let mut v282: u64 = v278
        .wrapping_add(622211775 as u64 as u64);
    let mut v283: u64 = v282.wrapping_sub(v281);
    let mut v284: u64 = v13
        .wrapping_add(2713912848 as u64 as u64);
    let mut v285: u64 = v283 & 2948804304 as u64 as u64;
    let mut v286: u64 = v284 & 4294967295 as u64 as u64;
    let mut v287: u64 = v285 ^ v286;
    let mut v288: u64 = v287 << 1 as u64;
    let mut v289: u64 = v288 & 1526877216 as u64 as u64;
    let mut v290: u64 = v287.wrapping_sub(v289);
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = (v291 as u64)
        .wrapping_add(4255737621 as u64 as u64) as u32;
    let mut v293: u32 = (v292 as u64
        ^ 1571637009 as u64 as u64) as u32;
    let mut v294: u32 = ((v293 as u64) << 1 as u64)
        as u32;
    let mut v295: u32 = (v294 as u64
        & 746758792 as u64 as u64) as u32;
    let mut v296: u32 = v276 as u32;
    let mut v297: u32 = (v296 as u64)
        .wrapping_add(134822033 as u64 as u64) as u32;
    let mut v298: u32 = (v293 as u64)
        .wrapping_add(374427975 as u64 as u64) as u32;
    let mut v299: u32 = (v298 as u64).wrapping_sub(v295 as u64)
        as u32;
    let mut v300: u32 = (v297 as u64 ^ v299 as u64) as u32;
    let mut v301: u32 = (v300 as u64
        ^ 513233347 as u64 as u64) as u32;
    let mut v302: u32 = ((v301 as u64) << 1 as u64)
        as u32;
    let mut v303: u32 = (v302 as u64
        & 2981932456 as u64 as u64) as u32;
    let mut v304: u32 = v277 as u32;
    let mut v305: u32 = ((v304 as u64) << 1 as u64)
        as u32;
    let mut v306: u32 = (v305 as u64)
        .wrapping_add(766774138 as u64 as u64) as u32;
    let mut v307: u32 = (v301 as u64)
        .wrapping_add(1490966228 as u64 as u64) as u32;
    let mut v308: u32 = (v307 as u64).wrapping_sub(v303 as u64)
        as u32;
    let mut v309: u32 = (v306 as u64
        & 666757712 as u64 as u64) as u32;
    let mut v310: u32 = (v304 as u64).wrapping_sub(v309 as u64)
        as u32;
    let mut v311: u32 = (v310 as u64)
        .wrapping_add(3401120485 as u64 as u64) as u32;
    let mut v312: u32 = ((v311 as u64) << 2 as u64)
        as u32;
    let mut v313: u32 = (v312 as u64
        ^ 1333515424 as u64 as u64) as u32;
    let mut v314: u32 = ((v313 as u64) << 1 as u64)
        as u32;
    let mut v315: u32 = (v314 as u64
        & 2363083384 as u64 as u64) as u32;
    let mut v316: u32 = (v70 as u64)
        .wrapping_add(3329025342 as u64 as u64) as u32;
    let mut v317: u32 = (v316 as u64).wrapping_add(v313 as u64)
        as u32;
    let mut v318: u32 = (v317 as u64).wrapping_sub(v315 as u64)
        as u32;
    let mut v319: u32 = (v318 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v320: u32 = (v319 as u64
        ^ 92472512 as u64 as u64) as u32;
    let mut v321: u32 = ((v320 as u64) << 1 as u64)
        as u32;
    let mut v322: u32 = (v321 as u64
        & 1325421952 as u64 as u64) as u32;
    let mut v323: u32 = (v320 as u64)
        .wrapping_add(4153949158 as u64 as u64) as u32;
    let mut v324: u32 = (v323 as u64).wrapping_sub(v322 as u64)
        as u32;
    let mut v325: u32 = (v324 as u64
        ^ 4141857554 as u64 as u64) as u32;
    let mut v326: u32 = ((v325 as u64) << 1 as u64)
        as u32;
    let mut v327: u32 = (v326 as u64
        & 3164461672 as u64 as u64) as u32;
    let mut v328: u64 = v277 << 1 as u64;
    let mut v329: u64 = v328
        .wrapping_add(4344014007048442210 as u64 as u64);
    let mut v330: u64 = v329
        & 12536675563935926762 as u64 as u64;
    let mut v331: u64 = v277.wrapping_sub(v330);
    let mut v332: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v333: u64 = temari_payload_read_sized::<4>(ctx, v332);
    let mut v334: u64 = temari_payload_read_sized::<4>(ctx, v188);
    let mut v335: u64 = v334 ^ v333;
    let mut v336: u32 = v335 as u32;
    let mut v337: u32 = (v70 as u64)
        .wrapping_add(3729714493 as u64 as u64) as u32;
    let mut v338: u32 = (v337 as u64).wrapping_add(v325 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64).wrapping_sub(v327 as u64)
        as u32;
    let mut v340: u64 = v331
        .wrapping_add(8440344785492184486 as u64 as u64);
    let mut v341: u32 = v340 as u32;
    let mut v342: u32 = ((v341 as u64) << 2 as u64)
        as u32;
    let mut v343: u32 = (v342 as u64
        ^ 2842760148 as u64 as u64) as u32;
    let mut v344: u32 = ((v343 as u64) << 1 as u64)
        as u32;
    let mut v345: u32 = (v344 as u64
        & 2032261800 as u64 as u64) as u32;
    let mut v346: u32 = (v343 as u64)
        .wrapping_add(1016130903 as u64 as u64) as u32;
    let mut v347: u32 = (v346 as u64).wrapping_sub(v345 as u64)
        as u32;
    let mut v348: u32 = (v347 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v349: u32 = (v265 as u64 ^ v336 as u64) as u32;
    let mut v350: u32 = (v349 as u64 ^ v339 as u64) as u32;
    let mut v351: u32 = (v350 as u64 ^ v86 as u64) as u32;
    let mut v352: u32 = (v351 as u64 ^ v203 as u64) as u32;
    let mut v353: u32 = (v352 as u64 ^ v311 as u64) as u32;
    let mut v354: u64 = v353 as u64;
    let mut v355: u32 = (v348 as u64
        ^ 796987024 as u64 as u64) as u32;
    let mut v356: u32 = ((v355 as u64) << 1 as u64)
        as u32;
    let mut v357: u32 = (v356 as u64
        & 402801024 as u64 as u64) as u32;
    let mut v358: u32 = (v355 as u64)
        .wrapping_add(1276453348 as u64 as u64) as u32;
    let mut v359: u32 = (v358 as u64).wrapping_sub(v357 as u64)
        as u32;
    let mut v360: u32 = (v359 as u64
        ^ 488489508 as u64 as u64) as u32;
    let mut v361: u32 = ((v360 as u64) << 1 as u64)
        as u32;
    let mut v362: u32 = (v361 as u64
        & 4236902944 as u64 as u64) as u32;
    let mut v363: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v364: u64 = temari_payload_read_sized::<4>(ctx, v363);
    let mut v365: u64 = v103 ^ v364;
    let mut v366: u32 = v365 as u32;
    let mut v367: u32 = (v70 as u64)
        .wrapping_add(3186004739 as u64 as u64) as u32;
    let mut v368: u32 = (v367 as u64).wrapping_add(v155 as u64)
        as u32;
    let mut v369: u32 = (v368 as u64).wrapping_sub(v181 as u64)
        as u32;
    let mut v370: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v371: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v372: u64 = temari_payload_read_sized::<8>(ctx, v371);
    let mut v373: u32 = (v70 as u64)
        .wrapping_add(4268032309 as u64 as u64) as u32;
    let mut v374: u32 = (v373 as u64).wrapping_add(v360 as u64)
        as u32;
    let mut v375: u32 = (v374 as u64).wrapping_sub(v362 as u64)
        as u32;
    let mut v376: u64 = v372 << 32 as u64;
    let mut v377: u64 = v372
        .wrapping_add(12 as u64 as u64);
    let mut v378: u64 = v377 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v371, v378);
    let mut v380: u32 = (v196 as u64 ^ v308 as u64) as u32;
    let mut v381: u32 = (v380 as u64
        ^ 1439546243 as u64 as u64) as u32;
    let mut v382: u64 = v381 as u64;
    let mut v383: u32 = (v369 as u64 ^ v366 as u64) as u32;
    let mut v384: u32 = (v383 as u64 ^ v375 as u64) as u32;
    let mut v385: u32 = (v384 as u64 ^ v268 as u64) as u32;
    let mut v386: u32 = (v385 as u64 ^ v341 as u64) as u32;
    let mut v387: u32 = (v386 as u64
        ^ 3460722322 as u64 as u64) as u32;
    let mut v388: u64 = v387 as u64;
    temari_payload_write_sized::<4>(ctx, v363, v388);
    let mut v390: u64 = (v376 as i64 >> 30 as u64)
        as u64;
    let mut v391: u64 = v390.wrapping_add(v370);
    let mut v392: u64 = temari_payload_read_sized::<4>(ctx, v391);
    let mut v393: u64 = v392 << 32 as u64;
    let mut v394: u64 = (v393 as i64 >> 32 as u64)
        as u64;
    let mut v395: u64 = p1
        .wrapping_add(4222768 as u64 as u64);
    let mut v396: u64 = v394.wrapping_add(v395);
    let mut v397: u32 = (v353 as u64
        ^ 1615468410 as u64 as u64) as u32;
    let mut v398: u8 = ((v353 == 1615468410 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v399: u8 = v397 as u8;
    let mut v400: u8 = (v399 as u64 >> 4 as u64)
        as u8;
    let mut v401: u8 = (v400 as u64 ^ v399 as u64) as u8;
    let mut v402: u8 = (v401 as u64 >> 2 as u64)
        as u8;
    let mut v403: u8 = (v402 as u64 ^ v401 as u64) as u8;
    let mut v404: u8 = (v403 as u64 >> 1 as u64)
        as u8;
    let mut v405: u8 = (v404 as u64 ^ v403 as u64) as u8;
    let mut v406: u64 = v397 as u64;
    temari_payload_write_sized::<4>(ctx, v332, v406);
    let mut v408: u64 = v396.wrapping_sub(p1);
    *p0 = v340;
    *v1 = v388;
    *v2 = v396;
    *v3 = v395;
    *v4 = v277;
    *v5 = v406;
    *v6 = v7;
    *v8 = v9;
    *v10 = v13;
    *v11 = v354;
    *v12 = v13;
    *v14 = v370;
    *v15 = v103;
    *v16 = v382;
    *v18 = v269;
    *v19 = v197;
    let mut v425: u8 = ((v405 as u64) << 2 as u64)
        as u8;
    let mut v426: u8 = (v425 as u64
        & 4 as u64 as u64) as u8;
    let mut v427: u8 = (v426 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v428: u64 = v427 as u64;
    let mut v429: u64 = (if v398 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v430: u32 = (v353 as u64 >> 24 as u64)
        as u32;
    let mut v431: u32 = (v430 as u64
        & 128 as u64 as u64) as u32;
    let mut v432: u64 = v431 as u64;
    let mut v433: u64 = v429 | v432;
    let mut v434: u64 = v433 | v428;
    *v20 = v434;
    *v21 = 2245 as u64 as u64;
    return v408;
}
pub(crate) unsafe fn temari_payload_block_40775f(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v7
        .wrapping_add(18446744073709551256 as u64 as u64);
    let mut v24: u64 = temari_payload_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v7
        .wrapping_add(18446744073709550656 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<4>(ctx, v25);
    let mut v27: u64 = v24.wrapping_sub(v26);
    let mut v28: u64 = v27 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v23, v28);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709550192 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v33 ^ v31;
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v32, v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709550832 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v7
        .wrapping_add(18446744073709551016 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v40 ^ v38;
    let mut v42: u64 = v7
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v43: u64 = temari_payload_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v41 ^ v43;
    let mut v45: u64 = v7
        .wrapping_add(18446744073709551384 as u64 as u64);
    let mut v46: u64 = temari_payload_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44 ^ v46;
    let mut v48: u64 = v7
        .wrapping_add(18446744073709550680 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v47 ^ v49;
    let mut v51: u64 = v7
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v7
        .wrapping_add(18446744073709550792 as u64 as u64);
    let mut v54: u64 = temari_payload_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v54 ^ v52;
    let mut v56: u32 = v55 as u32;
    let mut v57: u64 = v55 & 4294967295 as u64 as u64;
    let mut v58: u64 = v7
        .wrapping_add(18446744073709550456 as u64 as u64);
    let mut v59: u64 = temari_payload_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709550968 as u64 as u64);
    let mut v61: u64 = temari_payload_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v61 ^ v59;
    let mut v63: u64 = v7
        .wrapping_add(18446744073709550688 as u64 as u64);
    let mut v64: u64 = temari_payload_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v62 ^ v64;
    let mut v66: u64 = v7
        .wrapping_add(18446744073709550664 as u64 as u64);
    let mut v67: u64 = temari_payload_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65 ^ v67;
    let mut v69: u64 = v68 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v58, v69);
    let mut v71: u64 = v7
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v72: u64 = temari_payload_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v7
        .wrapping_add(18446744073709550888 as u64 as u64);
    let mut v74: u64 = temari_payload_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v7
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v79: u64 = temari_payload_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v7
        .wrapping_add(18446744073709550800 as u64 as u64);
    let mut v81: u64 = temari_payload_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v7
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v86: u64 = temari_payload_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709550216 as u64 as u64);
    let mut v88: u64 = temari_payload_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88.wrapping_sub(v86);
    let mut v90: u64 = v89 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v87, v90);
    let mut v92: u64 = v7
        .wrapping_add(18446744073709551008 as u64 as u64);
    let mut v93: u64 = temari_payload_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v7
        .wrapping_add(18446744073709550864 as u64 as u64);
    let mut v95: u64 = temari_payload_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v93.wrapping_sub(v95);
    let mut v97: u64 = v96 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v92, v97);
    let mut v99: u64 = v7
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v100: u64 = temari_payload_read_sized::<8>(ctx, v99);
    let mut v101: u64 = v7
        .wrapping_add(18446744073709550952 as u64 as u64);
    let mut v102: u64 = temari_payload_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v100.wrapping_sub(v102);
    let mut v104: u64 = v103 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v99, v104);
    let mut v106: u64 = v7
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v107: u64 = temari_payload_read_sized::<8>(ctx, v106);
    let mut v108: u64 = v7
        .wrapping_add(18446744073709550896 as u64 as u64);
    let mut v109: u64 = temari_payload_read_sized::<4>(ctx, v108);
    let mut v110: u64 = v107.wrapping_sub(v109);
    let mut v111: u64 = v7
        .wrapping_add(18446744073709550352 as u64 as u64);
    let mut v112: u64 = temari_payload_read_sized::<4>(ctx, v111);
    let mut v113: u64 = v110 ^ v112;
    let mut v114: u64 = v113 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v111, v114);
    let mut v116: u64 = v7
        .wrapping_add(18446744073709551208 as u64 as u64);
    let mut v117: u64 = temari_payload_read_sized::<8>(ctx, v116);
    let mut v118: u64 = v7
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v119: u64 = temari_payload_read_sized::<4>(ctx, v118);
    let mut v120: u64 = v117.wrapping_sub(v119);
    let mut v121: u64 = v120 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v116, v121);
    let mut v123: u64 = v7
        .wrapping_add(18446744073709550960 as u64 as u64);
    let mut v124: u64 = temari_payload_read_sized::<4>(ctx, v123);
    let mut v125: u64 = v7
        .wrapping_add(18446744073709550320 as u64 as u64);
    let mut v126: u64 = temari_payload_read_sized::<4>(ctx, v125);
    let mut v127: u64 = v126.wrapping_sub(v124);
    let mut v128: u64 = v127 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v125, v128);
    let mut v130: u64 = v7
        .wrapping_add(18446744073709550768 as u64 as u64);
    let mut v131: u64 = temari_payload_read_sized::<8>(ctx, v130);
    let mut v132: u64 = v7
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v133: u64 = temari_payload_read_sized::<4>(ctx, v132);
    let mut v134: u64 = v131.wrapping_sub(v133);
    let mut v135: u64 = v134 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v130, v135);
    let mut v137: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v138: u64 = temari_payload_read_sized::<8>(ctx, v137);
    let mut v139: u64 = v7
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v140: u64 = temari_payload_read_sized::<4>(ctx, v139);
    let mut v141: u64 = v138.wrapping_sub(v140);
    let mut v142: u64 = v141 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v137, v142);
    let mut v144: u64 = v7
        .wrapping_add(18446744073709550592 as u64 as u64);
    let mut v145: u64 = temari_payload_read_sized::<4>(ctx, v144);
    let mut v146: u64 = v7
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v147: u64 = temari_payload_read_sized::<4>(ctx, v146);
    let mut v148: u64 = v147 ^ v145;
    let mut v149: u64 = v7
        .wrapping_add(18446744073709550824 as u64 as u64);
    let mut v150: u64 = temari_payload_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v148 ^ v150;
    let mut v152: u64 = v151 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v144, v152);
    let mut v154: u64 = v4
        .wrapping_add(11039358452684550734 as u64 as u64);
    let mut v155: u64 = v154 >> 24 as u64;
    let mut v156: u64 = v154 >> 23 as u64;
    let mut v157: u64 = v155
        ^ 8646721609121118207 as u64 as u64;
    let mut v158: u64 = v157.wrapping_add(v4);
    let mut v159: u64 = v156
        & 1080162742270 as u64 as u64;
    let mut v160: u64 = v158.wrapping_add(v159);
    let mut v161: u64 = v160
        .wrapping_add(2392636843563432527 as u64 as u64);
    let mut v162: u64 = v161 >> 13 as u64;
    let mut v163: u64 = v161 >> 12 as u64;
    let mut v164: u64 = v162
        ^ 14062617087815352866 as u64 as u64;
    let mut v165: u64 = v163
        & 4249096925412282 as u64 as u64;
    let mut v166: u64 = v164.wrapping_add(v160);
    let mut v167: u64 = v166.wrapping_sub(v165);
    let mut v168: u64 = v167
        .wrapping_add(6776763829457631277 as u64 as u64);
    let mut v169: u64 = v168 >> 5 as u64;
    let mut v170: u64 = v168 >> 4 as u64;
    let mut v171: u64 = v169
        ^ 18439313020072405987 as u64 as u64;
    let mut v172: u64 = v171.wrapping_add(v167);
    let mut v173: u64 = v170
        & 1138059397332555718 as u64 as u64;
    let mut v174: u64 = v172.wrapping_add(v173);
    let mut v175: u64 = v174
        .wrapping_add(14347179705025007116 as u64 as u64);
    let mut v176: u64 = v174
        .wrapping_add(914019238644600298 as u64 as u64);
    let mut v177: u32 = v175 as u32;
    let mut v178: u32 = ((v177 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64)
        .wrapping_add(240843900 as u64 as u64) as u32;
    let mut v180: u32 = (v179 as u64
        & 436963748 as u64 as u64) as u32;
    let mut v181: u32 = (v178 as u64)
        .wrapping_add(3998940284 as u64 as u64) as u32;
    let mut v182: u32 = (v181 as u64
        & 2247724616 as u64 as u64) as u32;
    let mut v183: u32 = (v177 as u64)
        .wrapping_add(975848802 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64).wrapping_sub(v182 as u64)
        as u32;
    let mut v185: u64 = v184 as u64;
    let mut v186: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v186, v185);
    let mut v188: u64 = v176 >> 29 as u64;
    let mut v189: u64 = v188
        ^ 901357122527167117 as u64 as u64;
    let mut v190: u64 = v189.wrapping_add(v175);
    let mut v191: u32 = (v177 as u64).wrapping_sub(v180 as u64)
        as u32;
    let mut v192: u32 = ((v191 as u64) << 2 as u64)
        as u32;
    let mut v193: u32 = (v192 as u64)
        .wrapping_add(281873472 as u64 as u64) as u32;
    let mut v194: u32 = (v193 as u64
        ^ 873927496 as u64 as u64) as u32;
    let mut v195: u32 = ((v194 as u64) << 1 as u64)
        as u32;
    let mut v196: u32 = (v195 as u64
        & 3164223568 as u64 as u64) as u32;
    let mut v197: u32 = (v194 as u64)
        .wrapping_add(1582111785 as u64 as u64) as u32;
    let mut v198: u32 = (v197 as u64).wrapping_sub(v196 as u64)
        as u32;
    let mut v199: u32 = (v198 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64
        ^ 2898470416 as u64 as u64) as u32;
    let mut v201: u32 = ((v200 as u64) << 1 as u64)
        as u32;
    let mut v202: u32 = (v201 as u64
        & 402784256 as u64 as u64) as u32;
    let mut v203: u32 = (v200 as u64)
        .wrapping_add(2350731311 as u64 as u64) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_sub(v202 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64
        ^ 235891213 as u64 as u64) as u32;
    let mut v206: u32 = ((v205 as u64) << 1 as u64)
        as u32;
    let mut v207: u32 = (v206 as u64
        & 566779360 as u64 as u64) as u32;
    let mut v208: u32 = (v205 as u64)
        .wrapping_add(283438845 as u64 as u64) as u32;
    let mut v209: u32 = (v208 as u64).wrapping_sub(v207 as u64)
        as u32;
    let mut v210: u64 = v209 as u64;
    let mut v211: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v211, v210);
    let mut v213: u64 = v188 << 1 as u64;
    let mut v214: u64 = v213 & 8589933284 as u64 as u64;
    let mut v215: u64 = v190.wrapping_sub(v214);
    let mut v216: u64 = v215
        .wrapping_add(4112226484801977681 as u64 as u64);
    let mut v217: u64 = v216 >> 9 as u64;
    let mut v218: u64 = v216 >> 8 as u64;
    let mut v219: u64 = v217
        ^ 33933402777321972 as u64 as u64;
    let mut v220: u64 = v219.wrapping_add(v215);
    let mut v221: u64 = v218
        & 4190788483283990 as u64 as u64;
    let mut v222: u64 = v220.wrapping_sub(v221);
    let mut v223: u64 = v222
        .wrapping_add(4078293082024655709 as u64 as u64);
    let mut v224: u64 = v223 >> 4 as u64;
    let mut v225: u64 = v223 >> 3 as u64;
    let mut v226: u64 = v224
        ^ 17726132360547336183 as u64 as u64;
    let mut v227: u64 = v225
        & 864619582889263086 as u64 as u64;
    let mut v228: u64 = v222
        .wrapping_add(7087599474493260326 as u64 as u64);
    let mut v229: u64 = v228.wrapping_add(v226);
    let mut v230: u64 = v229.wrapping_add(v227);
    let mut v231: u64 = v230 << 1 as u64;
    let mut v232: u64 = v231
        .wrapping_add(34296659814609536 as u64 as u64);
    let mut v233: u64 = v232
        & 122001205968354564 as u64 as u64;
    let mut v234: u64 = v230.wrapping_sub(v233);
    let mut v235: u64 = v234
        .wrapping_add(16219049997387339714 as u64 as u64);
    let mut v236: u32 = v235 as u32;
    let mut v237: u32 = ((v236 as u64) << 2 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, v30, v235);
    let mut v239: u32 = (v237 as u64
        ^ 2681436680 as u64 as u64) as u32;
    let mut v240: u32 = ((v239 as u64) << 1 as u64)
        as u32;
    let mut v241: u32 = (v240 as u64
        & 4197904888 as u64 as u64) as u32;
    let mut v242: u32 = (v239 as u64)
        .wrapping_add(2098952447 as u64 as u64) as u32;
    let mut v243: u32 = (v242 as u64).wrapping_sub(v241 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v245: u32 = (v244 as u64
        ^ 75632192 as u64 as u64) as u32;
    let mut v246: u32 = ((v245 as u64) << 1 as u64)
        as u32;
    let mut v247: u32 = (v246 as u64
        & 176440576 as u64 as u64) as u32;
    let mut v248: u32 = (v245 as u64)
        .wrapping_add(1162015630 as u64 as u64) as u32;
    let mut v249: u32 = (v248 as u64).wrapping_sub(v247 as u64)
        as u32;
    let mut v250: u32 = (v249 as u64
        ^ 231372040 as u64 as u64) as u32;
    let mut v251: u32 = ((v250 as u64) << 1 as u64)
        as u32;
    let mut v252: u32 = (v251 as u64
        & 3021072392 as u64 as u64) as u32;
    let mut v253: u32 = (v250 as u64)
        .wrapping_add(1510536237 as u64 as u64) as u32;
    let mut v254: u32 = (v253 as u64).wrapping_sub(v252 as u64)
        as u32;
    let mut v255: u64 = v254 as u64;
    temari_payload_write_sized::<4>(ctx, v106, v255);
    let mut v257: u64 = v235 >> 29 as u64;
    let mut v258: u64 = v257
        ^ 5042146729565277505 as u64 as u64;
    let mut v259: u64 = v257 << 1 as u64;
    let mut v260: u64 = v259 & 34355019612 as u64 as u64;
    let mut v261: u64 = v260 ^ 30563001692 as u64 as u64;
    let mut v262: u64 = v235
        ^ 17428691267894506654 as u64 as u64;
    let mut v263: u64 = v262
        .wrapping_add(13404597346044739666 as u64 as u64);
    let mut v264: u64 = v263.wrapping_add(v258);
    let mut v265: u64 = v264.wrapping_add(v261);
    let mut v266: u64 = v265
        ^ 6850238364106073838 as u64 as u64;
    let mut v267: u64 = v265 << 1 as u64;
    let mut v268: u64 = v267
        & 13700476728212147676 as u64 as u64;
    let mut v269: u64 = v268.wrapping_add(v266);
    let mut v270: u64 = v269
        .wrapping_add(11596505709603477778 as u64 as u64);
    let mut v271: u64 = v270 >> 9 as u64;
    let mut v272: u64 = v270 >> 8 as u64;
    let mut v273: u64 = v271
        ^ 17996101342135179250 as u64 as u64;
    let mut v274: u64 = v272
        & 35463259344318436 as u64 as u64;
    let mut v275: u64 = v273.wrapping_add(v269);
    let mut v276: u64 = v275.wrapping_add(v274);
    let mut v277: u64 = v276
        .wrapping_add(12047148441177850144 as u64 as u64);
    let mut v278: u64 = v277 >> 6 as u64;
    let mut v279: u64 = v277 >> 5 as u64;
    let mut v280: u64 = v278
        ^ 1063412496680879136 as u64 as u64;
    let mut v281: u64 = v279
        & 179018015851935678 as u64 as u64;
    let mut v282: u64 = v276
        .wrapping_add(10983735944496971008 as u64 as u64);
    let mut v283: u64 = v282.wrapping_add(v280);
    let mut v284: u64 = v283.wrapping_sub(v281);
    let mut v285: u64 = v284 << 1 as u64;
    let mut v286: u64 = v285
        & 116744109996919114 as u64 as u64;
    let mut v287: u64 = v284.wrapping_sub(v286);
    let mut v288: u64 = v287
        .wrapping_add(58372054998459557 as u64 as u64);
    let mut v289: u32 = v288 as u32;
    let mut v290: u32 = ((v289 as u64) << 2 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64
        ^ 2348323476 as u64 as u64) as u32;
    let mut v292: u32 = ((v291 as u64) << 1 as u64)
        as u32;
    let mut v293: u32 = (v292 as u64
        & 1272695128 as u64 as u64) as u32;
    let mut v294: u32 = (v291 as u64)
        .wrapping_add(636347564 as u64 as u64) as u32;
    let mut v295: u32 = (v294 as u64).wrapping_sub(v293 as u64)
        as u32;
    let mut v296: u32 = (v295 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v297: u32 = v13 as u32;
    let mut v298: u32 = (v297 as u64)
        .wrapping_add(2755800592 as u64 as u64) as u32;
    let mut v299: u32 = (v296 as u64 ^ v298 as u64) as u32;
    let mut v300: u32 = ((v299 as u64) << 1 as u64)
        as u32;
    let mut v301: u32 = (v300 as u64
        & 1325549984 as u64 as u64) as u32;
    let mut v302: u32 = (v299 as u64)
        .wrapping_add(3886134744 as u64 as u64) as u32;
    let mut v303: u32 = (v302 as u64).wrapping_sub(v301 as u64)
        as u32;
    let mut v304: u32 = (v303 as u64
        ^ 1731295226 as u64 as u64) as u32;
    let mut v305: u32 = ((v304 as u64) << 1 as u64)
        as u32;
    let mut v306: u32 = (v305 as u64
        & 1179920292 as u64 as u64) as u32;
    let mut v307: u32 = (v304 as u64)
        .wrapping_add(589960150 as u64 as u64) as u32;
    let mut v308: u32 = (v307 as u64).wrapping_sub(v306 as u64)
        as u32;
    let mut v309: u32 = (v308 as u64 ^ v289 as u64) as u32;
    let mut v310: u64 = v309 as u64;
    temari_payload_write_sized::<4>(ctx, v85, v310);
    let mut v312: u64 = v288
        ^ 58372054998459557 as u64 as u64;
    let mut v313: u64 = v312
        .wrapping_add(15353462936030210587 as u64 as u64);
    let mut v314: u64 = v313
        ^ 9185055085195902807 as u64 as u64;
    let mut v315: u64 = v313 << 1 as u64;
    let mut v316: u64 = v315
        & 18370110170391805614 as u64 as u64;
    let mut v317: u64 = v316.wrapping_add(v314);
    let mut v318: u64 = v317
        .wrapping_add(9261688988513648809 as u64 as u64);
    let mut v319: u64 = v318 >> 25 as u64;
    let mut v320: u64 = v318 >> 24 as u64;
    let mut v321: u64 = v319
        ^ 2462062179973665124 as u64 as u64;
    let mut v322: u64 = v320
        & 1081652141366 as u64 as u64;
    let mut v323: u64 = v321.wrapping_add(v317);
    let mut v324: u64 = v323.wrapping_sub(v322);
    let mut v325: u64 = v324
        .wrapping_add(6799626808539983685 as u64 as u64);
    let mut v326: u64 = v325 >> 14 as u64;
    let mut v327: u64 = v325 >> 13 as u64;
    let mut v328: u64 = v326
        ^ 9207851323200877535 as u64 as u64;
    let mut v329: u64 = v328.wrapping_add(v324);
    let mut v330: u64 = v327
        & 483770083796926 as u64 as u64;
    let mut v331: u64 = v329.wrapping_add(v330);
    let mut v332: u64 = v331
        .wrapping_add(16038519559048657766 as u64 as u64);
    let mut v333: u64 = v332 >> 8 as u64;
    let mut v334: u64 = v332 >> 7 as u64;
    let mut v335: u64 = v333
        ^ 72624143075328 as u64 as u64;
    let mut v336: u64 = v334
        & 143969939789705214 as u64 as u64;
    let mut v337: u64 = v331
        .wrapping_add(16038446934905582438 as u64 as u64);
    let mut v338: u64 = v337.wrapping_add(v335);
    let mut v339: u64 = v338.wrapping_sub(v336);
    let mut v340: u64 = v339 << 1 as u64;
    let mut v341: u64 = v340
        & 16423487806717084242 as u64 as u64;
    let mut v342: u64 = v339.wrapping_sub(v341);
    let mut v343: u64 = v342
        .wrapping_add(8211743903358542121 as u64 as u64);
    let mut v344: u32 = v343 as u32;
    let mut v345: u32 = ((v344 as u64) << 2 as u64)
        as u32;
    let mut v346: u32 = (v345 as u64
        ^ 682198180 as u64 as u64) as u32;
    let mut v347: u32 = ((v346 as u64) << 1 as u64)
        as u32;
    let mut v348: u32 = (v347 as u64
        & 583828176 as u64 as u64) as u32;
    let mut v349: u32 = (v297 as u64)
        .wrapping_add(2439397736 as u64 as u64) as u32;
    let mut v350: u32 = (v349 as u64).wrapping_add(v346 as u64)
        as u32;
    let mut v351: u32 = (v350 as u64).wrapping_sub(v348 as u64)
        as u32;
    let mut v352: u32 = (v351 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v353: u64 = v352 as u64;
    let mut v354: u64 = v13
        .wrapping_add(18446744072111588432 as u64 as u64);
    let mut v355: u64 = v354 ^ v353;
    let mut v356: u64 = v355 << 1 as u64;
    let mut v357: u64 = v356 & 252051872 as u64 as u64;
    let mut v358: u64 = v355
        .wrapping_add(6821328715232510204 as u64 as u64);
    let mut v359: u64 = v358.wrapping_sub(v357);
    let mut v360: u64 = v359
        ^ 4083127485053158877 as u64 as u64;
    let mut v361: u64 = v360 << 1 as u64;
    let mut v362: u64 = v361 & 2433167746 as u64 as u64;
    let mut v363: u64 = v13
        .wrapping_add(18446744072779700419 as u64 as u64);
    let mut v364: u64 = v363.wrapping_add(v360);
    let mut v365: u64 = v364.wrapping_sub(v362);
    let mut v366: u64 = v365 ^ v343;
    temari_payload_write_sized::<8>(ctx, v42, v366);
    let mut v368: u64 = v343
        ^ 8211743903358542121 as u64 as u64;
    let mut v369: u64 = v368
        .wrapping_add(11333962794774213284 as u64 as u64);
    let mut v370: u64 = v369
        ^ 17653969682769083807 as u64 as u64;
    let mut v371: u64 = v369 << 1 as u64;
    let mut v372: u64 = v371
        & 16861195291828615998 as u64 as u64;
    let mut v373: u64 = v372.wrapping_add(v370);
    let mut v374: u64 = v373
        .wrapping_add(792774390940467809 as u64 as u64);
    let mut v375: u64 = v374 >> 31 as u64;
    let mut v376: u64 = v375
        ^ 13825728611811588826 as u64 as u64;
    let mut v377: u64 = v375 << 1 as u64;
    let mut v378: u64 = v377 & 14360769972 as u64 as u64;
    let mut v379: u64 = v376.wrapping_add(v373);
    let mut v380: u64 = v379.wrapping_add(v378);
    let mut v381: u64 = v380
        .wrapping_add(5413789852838430599 as u64 as u64);
    let mut v382: u64 = v381 >> 13 as u64;
    let mut v383: u64 = v381 >> 12 as u64;
    let mut v384: u64 = v382
        ^ 13802969681372294894 as u64 as u64;
    let mut v385: u64 = v383
        & 3377246590819804 as u64 as u64;
    let mut v386: u64 = v384.wrapping_add(v380);
    let mut v387: u64 = v386.wrapping_add(v385);
    let mut v388: u64 = v387
        .wrapping_add(10057564245175687321 as u64 as u64);
    let mut v389: u64 = v388
        & 12101135292072718318 as u64 as u64;
    let mut v390: u64 = v388 >> 1 as u64;
    let mut v391: u64 = v390
        ^ 6050567646036359159 as u64 as u64;
    let mut v392: u64 = v389.wrapping_add(v387);
    let mut v393: u64 = v392.wrapping_add(v391);
    let mut v394: u32 = v393 as u32;
    let mut v395: u32 = ((v394 as u64) << 1 as u64)
        as u32;
    let mut v396: u32 = (v395 as u64)
        .wrapping_add(399229252 as u64 as u64) as u32;
    let mut v397: u32 = (v396 as u64
        & 569380516 as u64 as u64) as u32;
    let mut v398: u32 = (v394 as u64)
        .wrapping_add(1558046708 as u64 as u64) as u32;
    let mut v399: u32 = (v398 as u64).wrapping_sub(v397 as u64)
        as u32;
    let mut v400: u64 = v399 as u64;
    temari_payload_write_sized::<4>(ctx, v51, v400);
    let mut v402: u32 = (v396 as u64
        & 403888104 as u64 as u64) as u32;
    let mut v403: u32 = (v394 as u64).wrapping_sub(v402 as u64)
        as u32;
    let mut v404: u32 = ((v403 as u64) << 2 as u64)
        as u32;
    let mut v405: u32 = (v404 as u64)
        .wrapping_add(1606234712 as u64 as u64) as u32;
    let mut v406: u32 = (v405 as u64
        ^ 807776208 as u64 as u64) as u32;
    let mut v407: u32 = ((v406 as u64) << 1 as u64)
        as u32;
    let mut v408: u32 = (v407 as u64
        & 1074694496 as u64 as u64) as u32;
    let mut v409: u32 = (v406 as u64)
        .wrapping_add(537347248 as u64 as u64) as u32;
    let mut v410: u32 = (v409 as u64).wrapping_sub(v408 as u64)
        as u32;
    let mut v411: u32 = (v410 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v412: u32 = (v411 as u64
        ^ 2340497616 as u64 as u64) as u32;
    let mut v413: u32 = ((v412 as u64) << 1 as u64)
        as u32;
    let mut v414: u32 = (v413 as u64
        & 42096000 as u64 as u64) as u32;
    let mut v415: u32 = (v412 as u64)
        .wrapping_add(23198414 as u64 as u64) as u32;
    let mut v416: u32 = (v415 as u64).wrapping_sub(v414 as u64)
        as u32;
    let mut v417: u64 = v7
        .wrapping_add(18446744073709551056 as u64 as u64);
    let mut v418: u64 = temari_payload_read_sized::<4>(ctx, v417);
    let mut v419: u64 = v418 >> 1 as u64;
    let mut v420: u64 = v419 & 2147483647 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v108, v420);
    let mut v422: u64 = v50 & 4294967295 as u64 as u64;
    let mut v423: u64 = v422 ^ 1647296241 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v37, v423);
    let mut v425: u32 = (v416 as u64
        ^ 6422212 as u64 as u64) as u32;
    let mut v426: u64 = v425 as u64;
    temari_payload_write_sized::<8>(ctx, v39, v426);
    let mut v428: u32 = ((v425 as u64) << 1 as u64)
        as u32;
    let mut v429: u32 = (v428 as u64
        & 976726324 as u64 as u64) as u32;
    let mut v430: u64 = v429 as u64;
    temari_payload_write_sized::<4>(ctx, v60, v430);
    let mut v432: u64 = v393
        .wrapping_add(16166796694423502214 as u64 as u64);
    let mut v433: u64 = v432 >> 24 as u64;
    let mut v434: u64 = v433
        ^ 18432382965248861311 as u64 as u64;
    let mut v435: u64 = v434.wrapping_add(v393);
    let mut v436: u64 = v432 >> 23 as u64;
    let mut v437: u64 = v436
        & 1424842639614 as u64 as u64;
    let mut v438: u64 = v435.wrapping_add(v437);
    let mut v439: u64 = v438
        .wrapping_add(16181157802884192519 as u64 as u64);
    let mut v440: u64 = v439 >> 12 as u64;
    let mut v441: u64 = v440
        ^ 6184002832601930958 as u64 as u64;
    let mut v442: u64 = v441.wrapping_add(v438);
    let mut v443: u64 = v439 >> 11 as u64;
    let mut v444: u64 = v443
        & 1121088444479900 as u64 as u64;
    let mut v445: u64 = v442.wrapping_add(v444);
    let mut v446: u64 = v445
        .wrapping_add(9997154970282261561 as u64 as u64);
    let mut v447: u64 = v446 >> 3 as u64;
    let mut v448: u64 = v447
        ^ 9297699439610143745 as u64 as u64;
    let mut v449: u64 = v446 >> 2 as u64;
    let mut v450: u64 = v449
        & 4463031212916652028 as u64 as u64;
    let mut v451: u64 = v445
        .wrapping_add(699455530672117816 as u64 as u64);
    let mut v452: u64 = v451.wrapping_add(v448);
    let mut v453: u64 = v452.wrapping_sub(v450);
    let mut v454: u64 = v453 << 1 as u64;
    let mut v455: u64 = v454
        & 1187545439098693304 as u64 as u64;
    let mut v456: u64 = v453.wrapping_sub(v455);
    let mut v457: u64 = v456
        .wrapping_add(593772719549346652 as u64 as u64);
    let mut v458: u64 = v457
        ^ 593772719347156759 as u64 as u64;
    let mut v459: u64 = v457
        ^ 593772719549346652 as u64 as u64;
    let mut v460: u8 = ((v453 == v455) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v461: u64 = if v460 as i32 != 0 {
        737201076 as u64
    } else {
        v458
    };
    let mut v462: u64 = v461 & v459;
    let mut v463: u64 = v462 << 1 as u64;
    let mut v464: u64 = v463
        & 1548356816364515406 as u64 as u64;
    let mut v465: u64 = v462.wrapping_sub(v464);
    let mut v466: u64 = v465 << 2 as u64;
    let mut v467: u64 = v466
        .wrapping_add(3096713632729030812 as u64 as u64);
    let mut v468: u64 = v467
        ^ 3096713632729030812 as u64 as u64;
    let mut v469: u64 = v468 << 1 as u64;
    let mut v470: u64 = v469 & 3567987456 as u64 as u64;
    let mut v471: u64 = v468
        .wrapping_add(1783993728 as u64 as u64);
    let mut v472: u64 = v471.wrapping_sub(v470);
    let mut v473: u64 = v472 ^ v457;
    temari_payload_write_sized::<8>(ctx, v139, v473);
    let mut v475: u64 = v459
        .wrapping_add(7880539878329850707 as u64 as u64);
    let mut v476: u64 = v475
        ^ 12520002494101126911 as u64 as u64;
    let mut v477: u64 = v475 << 1 as u64;
    let mut v478: u64 = v477
        & 6593260914492702206 as u64 as u64;
    let mut v479: u64 = v478.wrapping_add(v476);
    let mut v480: u64 = v479
        .wrapping_add(5926741579608424705 as u64 as u64);
    let mut v481: u64 = v480 >> 29 as u64;
    let mut v482: u64 = v480 >> 28 as u64;
    let mut v483: u64 = v481
        ^ 17301225963989861384 as u64 as u64;
    let mut v484: u64 = v482 & 58439038958 as u64 as u64;
    let mut v485: u64 = v483.wrapping_add(v479);
    let mut v486: u64 = v485.wrapping_sub(v484);
    let mut v487: u64 = v486
        .wrapping_add(7072259689328114937 as u64 as u64);
    let mut v488: u64 = v487 >> 12 as u64;
    let mut v489: u64 = v487 >> 11 as u64;
    let mut v490: u64 = v488
        ^ 369810621934735392 as u64 as u64;
    let mut v491: u64 = v490.wrapping_add(v486);
    let mut v492: u64 = v489
        & 7976294274031550 as u64 as u64;
    let mut v493: u64 = v491.wrapping_sub(v492);
    let mut v494: u64 = v493
        .wrapping_add(6702449067393379545 as u64 as u64);
    let mut v495: u64 = v494 >> 2 as u64;
    let mut v496: u64 = v494 >> 1 as u64;
    let mut v497: u64 = v495
        ^ 13829837505134002042 as u64 as u64;
    let mut v498: u64 = v496
        & 9212930936558452468 as u64 as u64;
    let mut v499: u64 = v493
        .wrapping_add(7437862593304602114 as u64 as u64);
    let mut v500: u64 = v499.wrapping_add(v497);
    let mut v501: u64 = v500.wrapping_add(v498);
    let mut v502: u64 = v501 << 1 as u64;
    let mut v503: u64 = v502
        .wrapping_add(7762986085328654010 as u64 as u64);
    let mut v504: u64 = v503
        & 13270767876111013350 as u64 as u64;
    let mut v505: u64 = v501.wrapping_sub(v504);
    let mut v506: u64 = v505
        .wrapping_add(10516876980719833680 as u64 as u64);
    let mut v507: u32 = v506 as u32;
    let mut v508: u32 = ((v507 as u64) << 2 as u64)
        as u32;
    let mut v509: u32 = (v508 as u64
        ^ 3230018508 as u64 as u64) as u32;
    let mut v510: u32 = ((v509 as u64) << 1 as u64)
        as u32;
    let mut v511: u32 = (v510 as u64
        & 2779652464 as u64 as u64) as u32;
    let mut v512: u32 = (v297 as u64)
        .wrapping_add(3537309882 as u64 as u64) as u32;
    let mut v513: u32 = (v512 as u64).wrapping_add(v509 as u64)
        as u32;
    let mut v514: u32 = (v513 as u64).wrapping_sub(v511 as u64)
        as u32;
    let mut v515: u32 = (v514 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v516: u64 = v515 as u64;
    let mut v517: u64 = v13
        .wrapping_add(18446744072204002496 as u64 as u64);
    let mut v518: u64 = v517 ^ v516;
    let mut v519: u64 = v518 << 1 as u64;
    let mut v520: u64 = v519 & 1116084480 as u64 as u64;
    let mut v521: u64 = v518
        .wrapping_add(6435263391146941603 as u64 as u64);
    let mut v522: u64 = v521.wrapping_sub(v520);
    let mut v523: u64 = v522
        ^ 2053269749816821939 as u64 as u64;
    let mut v524: u64 = v523.wrapping_add(v13);
    let mut v525: u64 = v523 << 1 as u64;
    let mut v526: u64 = v525 & 3644968608 as u64 as u64;
    let mut v527: u64 = v524.wrapping_sub(v526);
    temari_payload_write_sized::<8>(ctx, v123, v527);
    let mut v529: u64 = v506 >> 29 as u64;
    let mut v530: u64 = v506 >> 28 as u64;
    let mut v531: u64 = v529
        ^ 6480327864669556419 as u64 as u64;
    let mut v532: u64 = v530 & 27242004468 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v132, v506);
    let mut v534: u64 = v506
        ^ 2255676860130752454 as u64 as u64;
    let mut v535: u64 = v532 ^ 1419534960 as u64 as u64;
    let mut v536: u64 = v534
        .wrapping_add(11966416211821985798 as u64 as u64);
    let mut v537: u64 = v536.wrapping_add(v531);
    let mut v538: u64 = v537.wrapping_add(v535);
    let mut v539: u64 = v538
        ^ 18012655756623903611 as u64 as u64;
    let mut v540: u64 = v538 << 1 as u64;
    let mut v541: u64 = v540
        & 17578567439538255606 as u64 as u64;
    let mut v542: u64 = v541.wrapping_add(v539);
    let mut v543: u64 = v542
        .wrapping_add(434088317085648005 as u64 as u64);
    let mut v544: u64 = v543 >> 8 as u64;
    let mut v545: u64 = v543 >> 7 as u64;
    let mut v546: u64 = v544
        ^ 216192306234020386 as u64 as u64;
    let mut v547: u64 = v545
        & 144076139835382714 as u64 as u64;
    let mut v548: u64 = v546.wrapping_add(v542);
    let mut v549: u64 = v548.wrapping_sub(v547);
    let mut v550: u64 = v549
        .wrapping_add(217896010851627619 as u64 as u64);
    let mut v551: u64 = v550
        & 4034380823674965968 as u64 as u64;
    let mut v552: u64 = v550 >> 1 as u64;
    let mut v553: u64 = v552
        ^ 16429553661872068631 as u64 as u64;
    let mut v554: u64 = v549
        .wrapping_add(2235086422689110604 as u64 as u64);
    let mut v555: u64 = v554.wrapping_sub(v551);
    let mut v556: u64 = v555.wrapping_add(v553);
    let mut v557: u64 = v556 << 1 as u64;
    let mut v558: u64 = v557
        & 796544016253143008 as u64 as u64;
    let mut v559: u64 = v556.wrapping_sub(v558);
    let mut v560: u64 = v559
        .wrapping_add(398272008126571504 as u64 as u64);
    let mut v561: u32 = v560 as u32;
    let mut v562: u32 = ((v561 as u64) << 2 as u64)
        as u32;
    let mut v563: u32 = (v562 as u64
        ^ 24547264 as u64 as u64) as u32;
    let mut v564: u32 = ((v563 as u64) << 1 as u64)
        as u32;
    let mut v565: u32 = (v564 as u64
        & 2589580432 as u64 as u64) as u32;
    let mut v566: u32 = (v563 as u64)
        .wrapping_add(1294790216 as u64 as u64) as u32;
    let mut v567: u32 = (v566 as u64).wrapping_sub(v565 as u64)
        as u32;
    let mut v568: u32 = (v567 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v569: u32 = (v568 as u64
        ^ 658647616 as u64 as u64) as u32;
    let mut v570: u64 = v569 as u64;
    let mut v571: u32 = ((v569 as u64) << 1 as u64)
        as u32;
    let mut v572: u32 = (v571 as u64
        & 1317277824 as u64 as u64) as u32;
    let mut v573: u64 = v572 as u64;
    let mut v574: u64 = v570
        .wrapping_add(3386080936462446 as u64 as u64);
    let mut v575: u64 = v574.wrapping_sub(v573);
    let mut v576: u64 = v575
        ^ 1202571098639456 as u64 as u64;
    let mut v577: u64 = v576 << 1 as u64;
    let mut v578: u64 = v577 & 3687303460 as u64 as u64;
    let mut v579: u64 = v576
        .wrapping_add(1843651731 as u64 as u64);
    let mut v580: u64 = v579.wrapping_sub(v578);
    let mut v581: u64 = v7
        .wrapping_add(18446744073709550088 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v581, v580);
    temari_payload_write_sized::<8>(ctx, v118, v560);
    let mut v584: u64 = v560
        ^ 9578561167751960370 as u64 as u64;
    let mut v585: u64 = v560 >> 25 as u64;
    let mut v586: u64 = v585
        ^ 18764636827652863 as u64 as u64;
    let mut v587: u64 = v560 >> 24 as u64;
    let mut v588: u64 = v587 & 927226035190 as u64 as u64;
    let mut v589: u64 = v588
        ^ 18446743503000952329 as u64 as u64;
    let mut v590: u64 = v584
        .wrapping_add(18427979722127130109 as u64 as u64);
    let mut v591: u64 = v590.wrapping_add(v586);
    let mut v592: u64 = v591.wrapping_add(v589);
    let mut v593: u64 = v592
        ^ 9223103755950480671 as u64 as u64;
    let mut v594: u64 = v592 << 1 as u64;
    let mut v595: u64 = v594
        & 18446207511900961342 as u64 as u64;
    let mut v596: u64 = v595.wrapping_add(v593);
    let mut v597: u64 = v596
        .wrapping_add(9223640317759070945 as u64 as u64);
    let mut v598: u64 = v597 >> 15 as u64;
    let mut v599: u64 = v598
        ^ 13670675554171149732 as u64 as u64;
    let mut v600: u64 = v599.wrapping_add(v596);
    let mut v601: u64 = v597 >> 14 as u64;
    let mut v602: u64 = v601
        & 1123670482860872 as u64 as u64;
    let mut v603: u64 = v600.wrapping_add(v602);
    let mut v604: u64 = v603
        .wrapping_add(13999708837297472829 as u64 as u64);
    let mut v605: u64 = v604 >> 7 as u64;
    let mut v606: u64 = v605
        ^ 9040694639484320607 as u64 as u64;
    let mut v607: u64 = v606.wrapping_add(v603);
    let mut v608: u64 = v604 >> 6 as u64;
    let mut v609: u64 = v608
        & 211105957562513086 as u64 as u64;
    let mut v610: u64 = v607.wrapping_add(v609);
    let mut v611: u64 = v610
        .wrapping_add(12945886 as u64 as u64);
    let mut v612: u64 = v611 & 134217727 as u64 as u64;
    let mut v613: u64 = v610
        .wrapping_add(4959014197813152222 as u64 as u64);
    let mut v614: u128 = v613 as u128;
    let mut v615: u128 = v612 as u128;
    let mut v616: u128 = v615
        << ((0 as u64 as u128) << 64 as i32
            | 64 as u128);
    let mut v617: u128 = v616 | v614;
    let mut v618: u128 = v617
        >> ((0 as u64 as u128) << 64 as i32
            | 27 as u128);
    let mut v619: u64 = v618 as u64;
    let mut v620: u64 = v13
        .wrapping_add(2428864990 as u64 as u64);
    let mut v621: u64 = v620.wrapping_add(v610);
    let mut v622: u64 = v621 & 2884684724 as u64 as u64;
    let mut v623: u64 = if 39 as u64
        & 63 as u64 == 0 as u64
    {
        v622
    } else {
        v622 << (39 as u64 & 63 as u64)
            | v622
                >> (64 as u64)
                    .wrapping_sub(
                        39 as u64 & 63 as u64,
                    )
    };
    let mut v624: u64 = v623 ^ v619;
    let mut v625: u64 = v7
        .wrapping_add(18446744073709551080 as u64 as u64);
    let mut v626: u64 = temari_payload_read_sized::<4>(ctx, v625);
    let mut v627: u32 = v626 as u32;
    let mut v628: u64 = v7
        .wrapping_add(18446744073709550280 as u64 as u64);
    let mut v629: u64 = temari_payload_read_sized::<8>(ctx, v628);
    let mut v630: u64 = v7
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v631: u64 = temari_payload_read_sized::<4>(ctx, v630);
    let mut v632: u64 = v626 ^ v631;
    let mut v633: u64 = v632 ^ v629;
    let mut v634: u32 = v633 as u32;
    let mut v635: u32 = v624 as u32;
    let mut v636: u32 = ((v635 as u64) << 27 as u64)
        as u32;
    let mut v637: u32 = (v636 as u64
        ^ 939524096 as u64 as u64) as u32;
    let mut v638: u32 = ((v637 as u64) << 1 as u64)
        as u32;
    let mut v639: u32 = (v638 as u64
        & 3489660928 as u64 as u64) as u32;
    let mut v640: u32 = (v637 as u64)
        .wrapping_add(1856181519 as u64 as u64) as u32;
    let mut v641: u32 = (v640 as u64).wrapping_sub(v639 as u64)
        as u32;
    let mut v642: u64 = v624 >> 37 as u64;
    let mut v643: u32 = (v641 as u64
        ^ 1856181519 as u64 as u64) as u32;
    let mut v644: u32 = v642 as u32;
    let mut v645: u32 = (v643 as u64 | v644 as u64) as u32;
    let mut v646: u32 = (v645 as u64
        ^ 32538713 as u64 as u64) as u32;
    let mut v647: u64 = v646 as u64;
    let mut v648: u32 = ((v634 as u64) << 2 as u64)
        as u32;
    let mut v649: u32 = (v648 as u64
        ^ 3882509196 as u64 as u64) as u32;
    let mut v650: u32 = ((v649 as u64) << 1 as u64)
        as u32;
    let mut v651: u32 = (v650 as u64
        & 1864052832 as u64 as u64) as u32;
    let mut v652: u32 = (v649 as u64)
        .wrapping_add(932026419 as u64 as u64) as u32;
    let mut v653: u32 = (v652 as u64).wrapping_sub(v651 as u64)
        as u32;
    let mut v654: u32 = (v653 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v655: u32 = (v654 as u64
        ^ 33688064 as u64 as u64) as u32;
    let mut v656: u32 = ((v655 as u64) << 1 as u64)
        as u32;
    let mut v657: u32 = (v656 as u64
        & 25562240 as u64 as u64) as u32;
    let mut v658: u32 = (v655 as u64)
        .wrapping_add(12818251 as u64 as u64) as u32;
    let mut v659: u32 = (v658 as u64).wrapping_sub(v657 as u64)
        as u32;
    let mut v660: u32 = (v659 as u64
        ^ 21206859 as u64 as u64) as u32;
    let mut v661: u32 = ((v660 as u64) << 1 as u64)
        as u32;
    let mut v662: u32 = (v661 as u64
        & 1334750624 as u64 as u64) as u32;
    let mut v663: u32 = (v660 as u64).wrapping_sub(v662 as u64)
        as u32;
    let mut v664: u32 = (v663 as u64)
        .wrapping_add(667375350 as u64 as u64) as u32;
    let mut v665: u64 = v664 as u64;
    let mut v666: u32 = v629 as u32;
    let mut v667: u32 = ((v666 as u64) << 2 as u64)
        as u32;
    let mut v668: u32 = (v667 as u64
        ^ 723006776 as u64 as u64) as u32;
    let mut v669: u32 = ((v668 as u64) << 1 as u64)
        as u32;
    let mut v670: u32 = (v669 as u64
        & 575070688 as u64 as u64) as u32;
    let mut v671: u32 = (v668 as u64)
        .wrapping_add(287535347 as u64 as u64) as u32;
    let mut v672: u32 = (v671 as u64).wrapping_sub(v670 as u64)
        as u32;
    let mut v673: u32 = (v672 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v674: u32 = (v673 as u64
        ^ 671154368 as u64 as u64) as u32;
    let mut v675: u32 = ((v674 as u64) << 1 as u64)
        as u32;
    let mut v676: u32 = (v675 as u64
        & 1442859040 as u64 as u64) as u32;
    let mut v677: u32 = (v674 as u64)
        .wrapping_add(725153042 as u64 as u64) as u32;
    let mut v678: u32 = (v677 as u64).wrapping_sub(v676 as u64)
        as u32;
    let mut v679: u32 = (v678 as u64
        ^ 171496450 as u64 as u64) as u32;
    let mut v680: u32 = ((v679 as u64) << 1 as u64)
        as u32;
    let mut v681: u32 = (v680 as u64
        & 3196613536 as u64 as u64) as u32;
    let mut v682: u32 = (v679 as u64)
        .wrapping_add(1600403933 as u64 as u64) as u32;
    let mut v683: u32 = (v682 as u64).wrapping_sub(v681 as u64)
        as u32;
    let mut v684: u32 = ((v56 as u64) << 2 as u64)
        as u32;
    let mut v685: u32 = (v684 as u64
        ^ 634163400 as u64 as u64) as u32;
    let mut v686: u32 = ((v685 as u64) << 1 as u64)
        as u32;
    let mut v687: u32 = (v686 as u64
        & 2141717032 as u64 as u64) as u32;
    let mut v688: u32 = (v685 as u64)
        .wrapping_add(1070858518 as u64 as u64) as u32;
    let mut v689: u32 = (v688 as u64).wrapping_sub(v687 as u64)
        as u32;
    let mut v690: u32 = (v689 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v691: u32 = (v690 as u64
        ^ 2923569792 as u64 as u64) as u32;
    let mut v692: u32 = ((v691 as u64) << 1 as u64)
        as u32;
    let mut v693: u32 = (v692 as u64
        & 251939200 as u64 as u64) as u32;
    let mut v694: u32 = (v691 as u64)
        .wrapping_add(1469461728 as u64 as u64) as u32;
    let mut v695: u32 = (v694 as u64).wrapping_sub(v693 as u64)
        as u32;
    let mut v696: u32 = (v695 as u64
        ^ 2533651832 as u64 as u64) as u32;
    let mut v697: u32 = ((v696 as u64) << 1 as u64)
        as u32;
    let mut v698: u32 = (v697 as u64
        & 1396123152 as u64 as u64) as u32;
    let mut v699: u32 = (v696 as u64)
        .wrapping_add(698061613 as u64 as u64) as u32;
    let mut v700: u32 = (v699 as u64).wrapping_sub(v698 as u64)
        as u32;
    let mut v701: u64 = v7
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v702: u64 = temari_payload_read_sized::<4>(ctx, v701);
    let mut v703: u64 = v702 & 4294967295 as u64 as u64;
    let mut v704: u64 = v7
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v705: u64 = temari_payload_read_sized::<8>(ctx, v704);
    let mut v706: u64 = v705 ^ v702;
    let mut v707: u64 = v706 & 4294967295 as u64 as u64;
    let mut v708: u64 = v7
        .wrapping_add(18446744073709550616 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v708, v707);
    let mut v710: u64 = v706 ^ v55;
    let mut v711: u32 = v710 as u32;
    let mut v712: u32 = ((v711 as u64) << 2 as u64)
        as u32;
    let mut v713: u32 = (v712 as u64
        ^ 71385836 as u64 as u64) as u32;
    let mut v714: u32 = ((v713 as u64) << 1 as u64)
        as u32;
    let mut v715: u32 = (v714 as u64
        & 2763258800 as u64 as u64) as u32;
    let mut v716: u32 = (v713 as u64)
        .wrapping_add(1381629401 as u64 as u64) as u32;
    let mut v717: u32 = (v716 as u64).wrapping_sub(v715 as u64)
        as u32;
    let mut v718: u32 = (v717 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v719: u32 = (v718 as u64
        ^ 2852204224 as u64 as u64) as u32;
    let mut v720: u32 = ((v719 as u64) << 1 as u64)
        as u32;
    let mut v721: u32 = (v720 as u64
        & 1376147488 as u64 as u64) as u32;
    let mut v722: u32 = (v719 as u64)
        .wrapping_add(690433299 as u64 as u64) as u32;
    let mut v723: u32 = (v722 as u64).wrapping_sub(v721 as u64)
        as u32;
    let mut v724: u32 = (v723 as u64
        ^ 426192640 as u64 as u64) as u32;
    let mut v725: u32 = ((v724 as u64) << 1 as u64)
        as u32;
    let mut v726: u32 = (v725 as u64
        & 3719244036 as u64 as u64) as u32;
    let mut v727: u32 = (v724 as u64)
        .wrapping_add(4007105674 as u64 as u64) as u32;
    let mut v728: u32 = (v727 as u64).wrapping_sub(v726 as u64)
        as u32;
    let mut v729: u64 = v7
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v730: u64 = temari_payload_read_sized::<8>(ctx, v729);
    let mut v731: u64 = temari_payload_read_sized::<4>(ctx, v417);
    let mut v732: u64 = temari_payload_read_sized::<4>(ctx, v108);
    let mut v733: u64 = v7
        .wrapping_add(18446744073709550704 as u64 as u64);
    let mut v734: u64 = temari_payload_read_sized::<4>(ctx, v733);
    let mut v735: u64 = v7
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v736: u64 = temari_payload_read_sized::<4>(ctx, v735);
    let mut v737: u64 = v7
        .wrapping_add(18446744073709551224 as u64 as u64);
    let mut v738: u64 = temari_payload_read_sized::<4>(ctx, v737);
    let mut v739: u64 = v7
        .wrapping_add(18446744073709550672 as u64 as u64);
    let mut v740: u64 = temari_payload_read_sized::<4>(ctx, v739);
    let mut v741: u64 = v7
        .wrapping_add(18446744073709550744 as u64 as u64);
    let mut v742: u64 = temari_payload_read_sized::<4>(ctx, v741);
    let mut v743: u64 = temari_payload_read_sized::<4>(ctx, v186);
    let mut v744: u64 = temari_payload_read_sized::<4>(ctx, v211);
    let mut v745: u32 = v744 as u32;
    let mut v746: u64 = v730 ^ v18;
    let mut v747: u64 = v746 ^ v731;
    let mut v748: u64 = v747 ^ v732;
    let mut v749: u64 = v748 ^ v734;
    let mut v750: u64 = v749 ^ v736;
    let mut v751: u64 = v750 ^ v738;
    let mut v752: u64 = v751 ^ v740;
    let mut v753: u64 = v752 ^ v742;
    let mut v754: u64 = v753 ^ v743;
    let mut v755: u64 = v754 ^ v629;
    let mut v756: u64 = v755 ^ v626;
    let mut v757: u64 = v756 ^ v633;
    let mut v758: u32 = v757 as u32;
    let mut v759: u32 = (v683 as u64 ^ v758 as u64) as u32;
    let mut v760: u32 = (v759 as u64 ^ v745 as u64) as u32;
    let mut v761: u32 = (v760 as u64 ^ v664 as u64) as u32;
    let mut v762: u64 = v761 as u64;
    temari_payload_write_sized::<8>(ctx, v729, v762);
    let mut v764: u64 = temari_payload_read_sized::<4>(ctx, v137);
    let mut v765: u32 = (v700 as u64 ^ v56 as u64) as u32;
    let mut v766: u32 = (v765 as u64
        ^ 1426147731 as u64 as u64) as u32;
    let mut v767: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v768: u64 = temari_payload_read_sized::<4>(ctx, v767);
    let mut v769: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v770: u64 = temari_payload_read_sized::<4>(ctx, v106);
    let mut v771: u32 = v770 as u32;
    let mut v772: u64 = temari_payload_read_sized::<4>(ctx, v51);
    let mut v773: u32 = v772 as u32;
    let mut v774: u64 = v764 ^ v768;
    let mut v775: u64 = v774 ^ v769;
    let mut v776: u64 = v775 ^ v55;
    let mut v777: u64 = v776 ^ v702;
    let mut v778: u32 = v777 as u32;
    let mut v779: u32 = (v728 as u64 ^ v778 as u64) as u32;
    let mut v780: u32 = (v779 as u64 ^ v771 as u64) as u32;
    let mut v781: u32 = (v780 as u64 ^ v773 as u64) as u32;
    let mut v782: u32 = (v781 as u64 ^ v766 as u64) as u32;
    let mut v783: u64 = v782 as u64;
    temari_payload_write_sized::<4>(ctx, v735, v783);
    let mut v785: u64 = temari_payload_read_sized::<8>(ctx, v146);
    let mut v786: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v787: u64 = temari_payload_read_sized::<8>(ctx, v786);
    let mut v788: u64 = v787 ^ v785;
    let mut v789: u64 = v788 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v51, v57);
    temari_payload_write_sized::<8>(ctx, v63, v789);
    let mut v792: u64 = v788 ^ v55;
    let mut v793: u32 = v792 as u32;
    let mut v794: u32 = ((v793 as u64) << 2 as u64)
        as u32;
    let mut v795: u32 = (v794 as u64
        ^ 1736146904 as u64 as u64) as u32;
    let mut v796: u32 = ((v795 as u64) << 1 as u64)
        as u32;
    let mut v797: u32 = (v796 as u64
        & 1953203216 as u64 as u64) as u32;
    let mut v798: u32 = (v795 as u64)
        .wrapping_add(976601609 as u64 as u64) as u32;
    let mut v799: u32 = (v798 as u64).wrapping_sub(v797 as u64)
        as u32;
    let mut v800: u32 = (v799 as u64
        & 2948804304 as u64 as u64) as u32;
    let mut v801: u32 = (v800 as u64
        ^ 536940224 as u64 as u64) as u32;
    let mut v802: u32 = ((v801 as u64) << 1 as u64)
        as u32;
    let mut v803: u32 = (v802 as u64
        & 67257600 as u64 as u64) as u32;
    let mut v804: u32 = (v801 as u64)
        .wrapping_add(36791173 as u64 as u64) as u32;
    let mut v805: u32 = (v804 as u64).wrapping_sub(v803 as u64)
        as u32;
    let mut v806: u32 = (v805 as u64
        ^ 3276357 as u64 as u64) as u32;
    let mut v807: u32 = ((v806 as u64) << 1 as u64)
        as u32;
    let mut v808: u32 = (v807 as u64
        & 1930823168 as u64 as u64) as u32;
    let mut v809: u32 = (v806 as u64)
        .wrapping_add(967508749 as u64 as u64) as u32;
    let mut v810: u32 = (v809 as u64).wrapping_sub(v808 as u64)
        as u32;
    let mut v811: u64 = temari_payload_read_sized::<8>(ctx, v99);
    let mut v812: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v813: u64 = temari_payload_read_sized::<4>(ctx, v812);
    let mut v814: u64 = temari_payload_read_sized::<4>(ctx, v85);
    let mut v815: u64 = v811 ^ v813;
    let mut v816: u64 = v815 ^ v814;
    let mut v817: u64 = v816 ^ v55;
    let mut v818: u64 = v817 ^ v785;
    let mut v819: u32 = v818 as u32;
    let mut v820: u32 = (v810 as u64 ^ v819 as u64) as u32;
    let mut v821: u32 = (v820 as u64 ^ v766 as u64) as u32;
    let mut v822: u64 = v821 as u64;
    temari_payload_write_sized::<8>(ctx, v99, v822);
    let mut v824: u64 = v7
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v825: u64 = temari_payload_read_sized::<8>(ctx, v824);
    let mut v826: u64 = v825
        .wrapping_add(8 as u64 as u64);
    let mut v827: u64 = temari_payload_read_sized::<4>(ctx, v826);
    let mut v828: u64 = v827 << 3 as u64;
    let mut v829: u64 = v828 & 8 as u64 as u64;
    let mut v830: u64 = v829 ^ 8 as u64 as u64;
    let mut v831: u64 = v830.wrapping_add(v825);
    let mut v832: u64 = temari_payload_read_sized::<4>(ctx, v831);
    let mut v833: u64 = v832 << 3 as u64;
    let mut v834: u64 = v833 & 8 as u64 as u64;
    let mut v835: u64 = v834 ^ 8 as u64 as u64;
    let mut v836: u64 = v835.wrapping_add(v825);
    let mut v837: u64 = temari_payload_read_sized::<8>(ctx, v836);
    temari_payload_write_sized::<8>(ctx, v30, v825);
    let mut v839: u64 = v837 << 3 as u64;
    let mut v840: u64 = v839 & 8 as u64 as u64;
    let mut v841: u64 = v840.wrapping_add(v825);
    let mut v842: u64 = temari_payload_read_sized::<4>(ctx, v841);
    let mut v843: u32 = v842 as u32;
    let mut v844: u32 = (v843 as u64
        & 1 as u64 as u64) as u32;
    let mut v845: u32 = ((v843 as u64) << 1 as u64)
        as u32;
    let mut v846: u32 = (v845 as u64
        & 2 as u64 as u64) as u32;
    let mut v847: u32 = (v844 as u64).wrapping_sub(v846 as u64)
        as u32;
    let mut v848: u32 = (v847 as u64)
        .wrapping_add(1397415805 as u64 as u64) as u32;
    let mut v849: u32 = (v848 as u64
        ^ 754401922 as u64 as u64) as u32;
    let mut v850: u32 = ((v848 as u64) << 1 as u64)
        as u32;
    let mut v851: u32 = (v850 as u64
        & 4286266366 as u64 as u64) as u32;
    let mut v852: u32 = (v851 as u64
        ^ 2786147066 as u64 as u64) as u32;
    let mut v853: u32 = (v849 as u64)
        .wrapping_add(2366213797 as u64 as u64) as u32;
    let mut v854: u32 = (v853 as u64).wrapping_add(v852 as u64)
        as u32;
    let mut v855: u64 = v854 as u64;
    temari_payload_write_sized::<4>(ctx, v812, v855);
    let mut v857: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v858: u64 = temari_payload_read_sized::<8>(ctx, v857);
    let mut v859: u64 = v858 << 32 as u64;
    let mut v860: u64 = (v859 as i64 >> 30 as u64)
        as u64;
    let mut v861: u64 = v860.wrapping_add(v15);
    let mut v862: u64 = temari_payload_read_sized::<4>(ctx, v861);
    let mut v863: u64 = v862 << 32 as u64;
    let mut v864: u64 = (v863 as i64 >> 32 as u64)
        as u64;
    let mut v865: u64 = p1
        .wrapping_add(4224863 as u64 as u64);
    let mut v866: u64 = v865.wrapping_add(v864);
    let mut v867: u64 = v858
        .wrapping_add(4294967289 as u64 as u64);
    let mut v868: u64 = v867 & 4294967295 as u64 as u64;
    let mut v869: u64 = temari_payload_read_sized::<8>(ctx, v123);
    let mut v870: u64 = v869
        .wrapping_add(18446744073384552316 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v123, v870);
    let mut v872: u64 = v705 & 4294967295 as u64 as u64;
    let mut v873: u64 = v872 ^ 1872344351 as u64 as u64;
    let mut v874: u64 = v787 & 4294967295 as u64 as u64;
    let mut v875: u64 = v874 ^ 3698270447 as u64 as u64;
    let mut v876: u32 = (v627 as u64
        ^ 1527051023 as u64 as u64) as u32;
    let mut v877: u8 = ((v627 == 1527051023 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v878: u8 = v876 as u8;
    let mut v879: u8 = (v878 as u64 >> 4 as u64)
        as u8;
    let mut v880: u8 = (v879 as u64 ^ v878 as u64) as u8;
    let mut v881: u8 = (v880 as u64 >> 2 as u64)
        as u8;
    let mut v882: u8 = (v881 as u64 ^ v880 as u64) as u8;
    let mut v883: u8 = (v882 as u64 >> 1 as u64)
        as u8;
    let mut v884: u8 = (v883 as u64 ^ v882 as u64) as u8;
    let mut v885: u64 = v876 as u64;
    temari_payload_write_sized::<8>(ctx, v85, v647);
    let mut v887: u32 = ((v646 as u64) << 1 as u64)
        as u32;
    let mut v888: u64 = v887 as u64;
    temari_payload_write_sized::<4>(ctx, v630, v888);
    *p0 = v866;
    *v0 = 1346030322 as u64 as u64;
    *v1 = v888;
    *v2 = v858;
    *v3 = 4294967296 as u64 as u64;
    *v5 = v868;
    *v6 = v7;
    *v8 = v9;
    *v10 = v57;
    *v11 = v703;
    *v12 = 4294967296 as u64 as u64;
    *v14 = v875;
    *v16 = v885;
    *v17 = v873;
    *v19 = 7942801920625358562 as u64 as u64;
    *v20 = v665;
    let mut v906: u8 = ((v884 as u64) << 2 as u64)
        as u8;
    let mut v907: u8 = (v906 as u64
        & 4 as u64 as u64) as u8;
    let mut v908: u8 = (v907 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v909: u64 = v908 as u64;
    let mut v910: u64 = (if v877 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v911: u64 = v626 >> 24 as u64;
    let mut v912: u64 = v911 & 128 as u64 as u64;
    let mut v913: u64 = v910 | v912;
    let mut v914: u64 = v913 | v909;
    *v21 = v914;
    *v22 = 2245 as u64 as u64;
    let mut v917: u64 = v866.wrapping_sub(p1);
    return v917;
}
pub(crate) unsafe fn temari_payload_block_408860(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v26, v20);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v6);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v16);
    let mut v32: u64 = v1 & 4294967295 as u64 as u64;
    let mut v33: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u8 = ((v37 < 214379684 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v40: u64 = v38 as u64;
    temari_payload_write_sized::<4>(ctx, v39, v40);
    let mut v42: u32 = v1 as u32;
    let mut v43: u8 = ((v42 < 1346030322 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v44: u64 = if v43 as i32 != 0 {
        v14
    } else {
        0 as u64
    };
    let mut v45: u64 = v44.wrapping_add(v32);
    let mut v46: u64 = v8
        .wrapping_add(18446744073709551368 as u64 as u64);
    let mut v47: u64 = temari_payload_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v45 << 3 as u64;
    let mut v49: u64 = v48
        .wrapping_add(18446744062941309040 as u64 as u64);
    let mut v50: u64 = v47.wrapping_add(v49);
    let mut v51: u64 = temari_payload_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        ^ 12080808863958804391 as u64 as u64;
    let mut v53: u64 = v52
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v54: u64 = v52
        .wrapping_mul(567144805671546414 as u64 as u64);
    let mut v55: u64 = v54
        & 4684755221212598798 as u64 as u64;
    let mut v56: u64 = v53.wrapping_sub(v55);
    let mut v57: u64 = v56
        .wrapping_add(2342377610606299399 as u64 as u64);
    let mut v58: u64 = v22 ^ v57;
    let mut v59: u64 = v58
        ^ 5708298885413025078 as u64 as u64;
    let mut v60: u64 = v45
        .wrapping_add(18446744072363521294 as u64 as u64);
    let mut v61: u64 = v60.wrapping_add(v59);
    let mut v62: u64 = v61
        ^ 9079089704216272764 as u64 as u64;
    let mut v63: u64 = v61 << 1 as u64;
    let mut v64: u64 = v63
        & 18158179408432545528 as u64 as u64;
    let mut v65: u64 = v64.wrapping_add(v62);
    let mut v66: u64 = v65
        .wrapping_add(9367654369493278852 as u64 as u64);
    let mut v67: u64 = v66 >> 32 as u64;
    let mut v68: u64 = v67
        ^ 9954046716967718981 as u64 as u64;
    let mut v69: u64 = v67 << 1 as u64;
    let mut v70: u64 = v69 & 7969038196 as u64 as u64;
    let mut v71: u64 = v68.wrapping_add(v65);
    let mut v72: u64 = v71.wrapping_sub(v70);
    let mut v73: u64 = v72
        .wrapping_add(17860351726235111487 as u64 as u64);
    let mut v74: u64 = v73 >> 16 as u64;
    let mut v75: u64 = v73 >> 15 as u64;
    let mut v76: u64 = v74
        ^ 11530065037561479268 as u64 as u64;
    let mut v77: u64 = v76.wrapping_add(v72);
    let mut v78: u64 = v75
        & 551816827666230 as u64 as u64;
    let mut v79: u64 = v77.wrapping_sub(v78);
    let mut v80: u64 = v79
        .wrapping_add(6330286688673632219 as u64 as u64);
    let mut v81: u64 = v80 >> 8 as u64;
    let mut v82: u64 = v80 >> 7 as u64;
    let mut v83: u64 = v81
        ^ 17474415156116586752 as u64 as u64;
    let mut v84: u64 = v83.wrapping_add(v79);
    let mut v85: u64 = v82
        & 71160390199803390 as u64 as u64;
    let mut v86: u64 = v84.wrapping_sub(v85);
    let mut v87: u64 = v86 << 1 as u64;
    let mut v88: u64 = v87
        .wrapping_add(14605231212533194166 as u64 as u64);
    let mut v89: u64 = v88
        & 11969698761737754014 as u64 as u64;
    let mut v90: u64 = v86
        .wrapping_add(13287464987135474090 as u64 as u64);
    let mut v91: u64 = v90.wrapping_sub(v89);
    let mut v92: u64 = v91 >> 1 as u64;
    let mut v93: u64 = v92 & 1531110442 as u64 as u64;
    let mut v94: u64 = v93 ^ 1077978144 as u64 as u64;
    let mut v95: u64 = v94 << 1 as u64;
    let mut v96: u64 = v95 & 109330516 as u64 as u64;
    let mut v97: u64 = v94.wrapping_sub(v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = (v98 as u64)
        .wrapping_add(56239023 as u64 as u64) as u32;
    let mut v100: u32 = (v99 as u64
        ^ 57827759 as u64 as u64) as u32;
    let mut v101: u64 = v91
        ^ 5984849380868877007 as u64 as u64;
    let mut v102: u32 = v101 as u32;
    let mut v103: u32 = ((v102 as u64) << 1 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64)
        .wrapping_add(532514280 as u64 as u64) as u32;
    let mut v105: u32 = ((v100 as u64) << 1 as u64)
        as u32;
    let mut v106: u32 = (v104 as u64
        & 1069728142 as u64 as u64) as u32;
    let mut v107: u32 = (v102 as u64).wrapping_sub(v106 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64)
        .wrapping_add(264250299 as u64 as u64) as u32;
    let mut v109: u32 = (v105 as u64
        & 1741966460 as u64 as u64) as u32;
    let mut v110: u32 = (v108 as u64 >> 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64
        ^ 436346882 as u64 as u64) as u32;
    let mut v113: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v114: u64 = v101 << 1 as u64;
    let mut v115: u64 = v114
        .wrapping_add(3455058033271049168 as u64 as u64);
    let mut v116: u64 = v115
        & 12681183672035516200 as u64 as u64;
    let mut v117: u32 = (v113 as u64
        & 2248493140 as u64 as u64) as u32;
    let mut v118: u64 = v101.wrapping_sub(v116);
    let mut v119: u64 = v118
        .wrapping_add(17291492889508058492 as u64 as u64);
    let mut v120: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v120, v119);
    let mut v122: u64 = v119 >> 1 as u64;
    let mut v123: u32 = (v100 as u64)
        .wrapping_add(872032062 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64).wrapping_sub(v109 as u64)
        as u32;
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v126, v125);
    let mut v128: u64 = v122 & 1531110442 as u64 as u64;
    let mut v129: u64 = v128 ^ 268615688 as u64 as u64;
    let mut v130: u64 = v129 << 1 as u64;
    let mut v131: u64 = v130 & 646201344 as u64 as u64;
    let mut v132: u64 = v129
        .wrapping_add(872032405 as u64 as u64);
    let mut v133: u64 = v132.wrapping_sub(v131);
    let mut v134: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v134, v133);
    let mut v136: u32 = (v112 as u64)
        .wrapping_add(1201841326 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64).wrapping_sub(v117 as u64)
        as u32;
    let mut v138: u64 = v57 ^ v119;
    let mut v139: u64 = v138
        ^ 8610744673063978643 as u64 as u64;
    let mut v140: u64 = v60.wrapping_add(v139);
    let mut v141: u64 = v140
        ^ 18157913318559408107 as u64 as u64;
    let mut v142: u64 = v140 << 1 as u64;
    let mut v143: u64 = v142
        & 17869082563409264598 as u64 as u64;
    let mut v144: u64 = v143.wrapping_add(v141);
    let mut v145: u64 = v144
        .wrapping_add(288830755150143509 as u64 as u64);
    let mut v146: u64 = v145 >> 32 as u64;
    let mut v147: u64 = v146 << 1 as u64;
    let mut v148: u64 = v147 & 7427823614 as u64 as u64;
    let mut v149: u32 = (v137 as u64
        ^ 913974719 as u64 as u64) as u32;
    let mut v150: u32 = ((v149 as u64) << 1 as u64)
        as u32;
    let mut v151: u32 = (v150 as u64
        & 4064551246 as u64 as u64) as u32;
    let mut v152: u64 = v146
        ^ 13874060567978849280 as u64 as u64;
    let mut v153: u64 = v152.wrapping_add(v144);
    let mut v154: u64 = v153.wrapping_sub(v148);
    let mut v155: u64 = v154
        .wrapping_add(4861514260880845845 as u64 as u64);
    let mut v156: u64 = v155 >> 16 as u64;
    let mut v157: u64 = v155 >> 15 as u64;
    let mut v158: u64 = v156
        ^ 13898961673102050930 as u64 as u64;
    let mut v159: u64 = v158.wrapping_add(v154);
    let mut v160: u64 = v157
        & 545353740284698 as u64 as u64;
    let mut v161: u64 = v159.wrapping_sub(v160);
    let mut v162: u64 = v161
        .wrapping_add(9409296661488346531 as u64 as u64);
    let mut v163: u64 = v162 >> 8 as u64;
    let mut v164: u64 = v162 >> 7 as u64;
    let mut v165: u64 = v163
        ^ 3499314640094046529 as u64 as u64;
    let mut v166: u64 = v165.wrapping_add(v161);
    let mut v167: u64 = v164
        & 63014935528844668 as u64 as u64;
    let mut v168: u64 = v166.wrapping_sub(v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = (438009269 as u64 as u64)
        .wrapping_sub(v169 as u64) as u32;
    let mut v171: u64 = v168
        .wrapping_add(6609140973833097546 as u64 as u64);
    let mut v172: u32 = (v169 as u64)
        .wrapping_add(103218274 as u64 as u64) as u32;
    let mut v173: u32 = (v172 as u64
        & 2037483434 as u64 as u64) as u32;
    let mut v174: u32 = (v172 as u64 >> 1 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64).wrapping_sub(v173 as u64)
        as u32;
    let mut v176: u32 = (v175 as u64)
        .wrapping_add(2092483541 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v178: u32 = (v177 as u64
        ^ 21028904 as u64 as u64) as u32;
    let mut v179: u32 = ((v178 as u64) << 1 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64
        & 2491416580 as u64 as u64) as u32;
    let mut v181: u32 = (v178 as u64)
        .wrapping_add(1783892306 as u64 as u64) as u32;
    let mut v182: u32 = (v181 as u64).wrapping_sub(v180 as u64)
        as u32;
    let mut v183: u32 = (v182 as u64
        ^ 3939772734 as u64 as u64) as u32;
    let mut v184: u32 = ((v183 as u64) << 1 as u64)
        as u32;
    let mut v185: u32 = (v184 as u64
        & 3607169196 as u64 as u64) as u32;
    let mut v186: u32 = (v183 as u64)
        .wrapping_add(1803918935 as u64 as u64) as u32;
    let mut v187: u32 = (v186 as u64).wrapping_sub(v185 as u64)
        as u32;
    let mut v188: u64 = v171 << 1 as u64;
    let mut v189: u64 = v188
        .wrapping_add(208755736 as u64 as u64);
    let mut v190: u64 = v189 & 3093544476 as u64 as u64;
    let mut v191: u64 = v171.wrapping_sub(v190);
    let mut v192: u32 = v191 as u32;
    let mut v193: u32 = (v192 as u64)
        .wrapping_add(3798633754 as u64 as u64) as u32;
    let mut v194: u32 = (v193 as u64 >> 1 as u64)
        as u32;
    let mut v195: u32 = (v194 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v196: u32 = (v195 as u64
        ^ 1359119402 as u64 as u64) as u32;
    let mut v197: u32 = ((v196 as u64) << 1 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64
        & 646234112 as u64 as u64) as u32;
    let mut v199: u32 = (v196 as u64)
        .wrapping_add(334456833 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64).wrapping_sub(v198 as u64)
        as u32;
    let mut v201: u32 = (v200 as u64
        ^ 1358260265 as u64 as u64) as u32;
    let mut v202: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        & 500418640 as u64 as u64) as u32;
    let mut v204: u32 = (v201 as u64)
        .wrapping_add(2397700013 as u64 as u64) as u32;
    let mut v205: u32 = (v204 as u64).wrapping_sub(v203 as u64)
        as u32;
    let mut v206: u64 = v188
        .wrapping_add(2056740128393454080 as u64 as u64);
    let mut v207: u64 = v206
        & 7497554586421812180 as u64 as u64;
    let mut v208: u64 = v171.wrapping_sub(v207);
    let mut v209: u32 = (v170 as u64
        & 919855746 as u64 as u64) as u32;
    let mut v210: u32 = (v170 as u64 >> 1 as u64)
        as u32;
    let mut v211: u32 = (v210 as u64).wrapping_sub(v209 as u64)
        as u32;
    let mut v212: u32 = (v211 as u64)
        .wrapping_add(1533669697 as u64 as u64) as u32;
    let mut v213: u32 = (v212 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v214: u32 = (v213 as u64
        ^ 50520066 as u64 as u64) as u32;
    let mut v215: u32 = ((v214 as u64) << 1 as u64)
        as u32;
    let mut v216: u32 = (v215 as u64
        & 2751498260 as u64 as u64) as u32;
    let mut v217: u32 = (v214 as u64)
        .wrapping_add(1924423630 as u64 as u64) as u32;
    let mut v218: u32 = (v217 as u64).wrapping_sub(v216 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64
        ^ 4072693710 as u64 as u64) as u32;
    let mut v220: u32 = ((v219 as u64) << 1 as u64)
        as u32;
    let mut v221: u32 = (v220 as u64
        & 1521352772 as u64 as u64) as u32;
    let mut v222: u32 = (v219 as u64)
        .wrapping_add(769589411 as u64 as u64) as u32;
    let mut v223: u32 = (v222 as u64).wrapping_sub(v221 as u64)
        as u32;
    let mut v224: u64 = v208
        .wrapping_add(14000519394262408938 as u64 as u64);
    let mut v225: u64 = v57 ^ v224;
    let mut v226: u64 = v225
        ^ 1479319300201686253 as u64 as u64;
    let mut v227: u32 = v224 as u32;
    let mut v228: u32 = (v223 as u64 ^ v227 as u64) as u32;
    let mut v229: u64 = v228 as u64;
    let mut v230: u64 = v60.wrapping_add(v226);
    let mut v231: u64 = v230
        ^ 9187271770438630523 as u64 as u64;
    let mut v232: u64 = v230 << 1 as u64;
    let mut v233: u64 = v232
        & 18374543540877261046 as u64 as u64;
    let mut v234: u64 = v233.wrapping_add(v231);
    let mut v235: u64 = v234
        .wrapping_add(9259472303270921093 as u64 as u64);
    let mut v236: u64 = v235 >> 32 as u64;
    let mut v237: u64 = v236 << 1 as u64;
    let mut v238: u64 = v237 & 6693054358 as u64 as u64;
    let mut v239: u32 = (v172 as u64 ^ v187 as u64) as u32;
    let mut v240: u32 = (v239 as u64
        ^ 2990906899 as u64 as u64) as u32;
    let mut v241: u32 = ((v240 as u64) << 1 as u64)
        as u32;
    let mut v242: u32 = (v241 as u64
        & 2691066180 as u64 as u64) as u32;
    let mut v243: u32 = (v240 as u64)
        .wrapping_add(1345533090 as u64 as u64) as u32;
    let mut v244: u32 = (v243 as u64).wrapping_sub(v242 as u64)
        as u32;
    let mut v245: u64 = v236
        ^ 13836187873147620404 as u64 as u64;
    let mut v246: u64 = v245.wrapping_add(v234);
    let mut v247: u64 = v246.wrapping_sub(v238);
    let mut v248: u64 = v247
        .wrapping_add(13870028503832852305 as u64 as u64);
    let mut v249: u64 = v248 >> 16 as u64;
    let mut v250: u64 = v248 >> 15 as u64;
    let mut v251: u64 = v249
        ^ 649818008546576451 as u64 as u64;
    let mut v252: u64 = v251.wrapping_add(v247);
    let mut v253: u64 = v250
        & 215425356656504 as u64 as u64;
    let mut v254: u64 = v252.wrapping_sub(v253);
    let mut v255: u64 = v254
        .wrapping_add(13220210495286275854 as u64 as u64);
    let mut v256: u64 = v255 >> 8 as u64;
    let mut v257: u64 = v255 >> 7 as u64;
    let mut v258: u64 = v256
        ^ 2000011684642952 as u64 as u64;
    let mut v259: u64 = v258.wrapping_add(v254);
    let mut v260: u64 = v257
        & 140115164706569966 as u64 as u64;
    let mut v261: u64 = v259.wrapping_sub(v260);
    let mut v262: u64 = v261
        .wrapping_add(14046673965487157764 as u64 as u64);
    let mut v263: u32 = v261 as u32;
    let mut v264: u32 = (v263 as u64)
        .wrapping_add(3647696518 as u64 as u64) as u32;
    let mut v265: u32 = (v264 as u64
        & 745977132 as u64 as u64) as u32;
    let mut v266: u32 = (v264 as u64 >> 1 as u64)
        as u32;
    let mut v267: u32 = (v266 as u64).wrapping_sub(v265 as u64)
        as u32;
    let mut v268: u32 = (v267 as u64)
        .wrapping_add(1446730390 as u64 as u64) as u32;
    let mut v269: u32 = (v268 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v270: u32 = (v269 as u64
        ^ 1346502658 as u64 as u64) as u32;
    let mut v271: u32 = ((v270 as u64) << 1 as u64)
        as u32;
    let mut v272: u32 = (v271 as u64
        & 2483027968 as u64 as u64) as u32;
    let mut v273: u32 = (v270 as u64)
        .wrapping_add(3389591681 as u64 as u64) as u32;
    let mut v274: u32 = (v273 as u64).wrapping_sub(v272 as u64)
        as u32;
    let mut v275: u32 = (v274 as u64
        ^ 3389589520 as u64 as u64) as u32;
    let mut v276: u32 = ((v275 as u64) << 1 as u64)
        as u32;
    let mut v277: u32 = (v276 as u64
        & 2919520624 as u64 as u64) as u32;
    let mut v278: u32 = (v275 as u64)
        .wrapping_add(3618057720 as u64 as u64) as u32;
    let mut v279: u32 = (v278 as u64).wrapping_sub(v277 as u64)
        as u32;
    let mut v280: u64 = temari_payload_read_sized::<4>(ctx, v126);
    let mut v281: u64 = v280 ^ v18;
    let mut v282: u64 = v281 ^ v91;
    let mut v283: u32 = v282 as u32;
    let mut v284: u32 = v262 as u32;
    let mut v285: u32 = ((v284 as u64) << 1 as u64)
        as u32;
    let mut v286: u32 = (v285 as u64)
        .wrapping_add(1768324844 as u64 as u64) as u32;
    let mut v287: u32 = (v286 as u64
        & 1931437326 as u64 as u64) as u32;
    let mut v288: u32 = (v284 as u64).wrapping_sub(v287 as u64)
        as u32;
    let mut v289: u32 = (v288 as u64)
        .wrapping_add(3997364733 as u64 as u64) as u32;
    let mut v290: u32 = (v289 as u64 >> 1 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v292: u32 = (v291 as u64
        ^ 1392681992 as u64 as u64) as u32;
    let mut v293: u32 = ((v292 as u64) << 1 as u64)
        as u32;
    let mut v294: u32 = (v293 as u64
        & 2961195028 as u64 as u64) as u32;
    let mut v295: u32 = (v292 as u64)
        .wrapping_add(1556097358 as u64 as u64) as u32;
    let mut v296: u32 = (v295 as u64).wrapping_sub(v294 as u64)
        as u32;
    let mut v297: u32 = (v296 as u64
        ^ 3575644609 as u64 as u64) as u32;
    let mut v298: u32 = ((v297 as u64) << 1 as u64)
        as u32;
    let mut v299: u32 = (v298 as u64
        & 474388812 as u64 as u64) as u32;
    let mut v300: u32 = (v297 as u64)
        .wrapping_add(2384678822 as u64 as u64) as u32;
    let mut v301: u32 = (v300 as u64).wrapping_sub(v299 as u64)
        as u32;
    let mut v302: u64 = v262 << 1 as u64;
    let mut v303: u64 = v302
        .wrapping_add(1798131069499999444 as u64 as u64);
    let mut v304: u64 = v303
        & 16099382555531475042 as u64 as u64;
    let mut v305: u64 = v262.wrapping_sub(v304);
    let mut v306: u32 = (v264 as u64 ^ v279 as u64) as u32;
    let mut v307: u32 = (v306 as u64
        ^ 3588715881 as u64 as u64) as u32;
    let mut v308: u32 = ((v307 as u64) << 1 as u64)
        as u32;
    let mut v309: u32 = (v308 as u64
        & 1630090720 as u64 as u64) as u32;
    let mut v310: u64 = temari_payload_read_sized::<4>(ctx, v26);
    let mut v311: u32 = v310 as u32;
    let mut v312: u32 = (v149 as u64)
        .wrapping_add(4179759783 as u64 as u64) as u32;
    let mut v313: u32 = (v312 as u64).wrapping_sub(v151 as u64)
        as u32;
    let mut v314: u64 = temari_payload_read_sized::<8>(ctx, v134);
    let mut v315: u64 = v314 & 4294967295 as u64 as u64;
    let mut v316: u64 = v315 ^ 580857028 as u64 as u64;
    let mut v317: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v318: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v319: u64 = v316 << 1 as u64;
    let mut v320: u64 = v319 & 3486779444 as u64 as u64;
    let mut v321: u32 = (v307 as u64)
        .wrapping_add(815045360 as u64 as u64) as u32;
    let mut v322: u32 = (v321 as u64).wrapping_sub(v309 as u64)
        as u32;
    let mut v323: u64 = v305
        .wrapping_add(18172128849370513051 as u64 as u64);
    let mut v324: u32 = (v313 as u64 ^ v311 as u64) as u32;
    let mut v325: u32 = (v324 as u64 ^ v205 as u64) as u32;
    let mut v326: u32 = (v325 as u64 ^ v301 as u64) as u32;
    let mut v327: u32 = (v326 as u64 ^ v108 as u64) as u32;
    let mut v328: u32 = (v327 as u64 ^ v193 as u64) as u32;
    let mut v329: u32 = (v328 as u64 ^ v289 as u64) as u32;
    let mut v330: u32 = (v329 as u64
        ^ 4187325014 as u64 as u64) as u32;
    let mut v331: u64 = v330 as u64;
    let mut v332: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v333: u64 = v332
        .wrapping_add(1 as u64 as u64);
    let mut v334: u64 = v333 & 4294967295 as u64 as u64;
    let mut v335: u32 = (v244 as u64 ^ v283 as u64) as u32;
    let mut v336: u32 = (v335 as u64 ^ v322 as u64) as u32;
    let mut v337: u32 = (v336 as u64
        ^ 3583009185 as u64 as u64) as u32;
    let mut v338: u64 = v337 as u64;
    let mut v339: u64 = temari_payload_read_sized::<4>(ctx, v39);
    let mut v340: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v341: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v342: u64 = v316
        .wrapping_add(1743390490 as u64 as u64);
    let mut v343: u64 = v342.wrapping_sub(v320);
    let mut v344: u32 = v332 as u32;
    let mut v345: u32 = (v344 as u64)
        .wrapping_add(3163316659 as u64 as u64) as u32;
    let mut v346: u8 = ((v345 < 214379684 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v347: u64 = v346 as u64;
    let mut v348: u64 = v339 & 255 as u64 as u64;
    let mut v349: u8 = ((v348 == v347) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v350: u32 = v340 as u32;
    let mut v351: u8 = ((v345 < v350) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v352: u64 = v351 as u64;
    let mut v353: u64 = if v349 as i32 != 0 { v352 } else { v339 };
    let mut v354: u64 = v353 & 255 as u64 as u64;
    let mut v355: u32 = v323 as u32;
    let mut v356: u32 = (v355 as u64 >> 1 as u64)
        as u32;
    let mut v357: u64 = v354.wrapping_add(v341);
    let mut v358: u64 = v353 << 1 as u64;
    let mut v359: u64 = v358 & 510 as u64 as u64;
    let mut v360: u64 = v359 ^ 2 as u64 as u64;
    let mut v361: u64 = v360.wrapping_add(v341);
    let mut v362: u64 = v361 & 4294967295 as u64 as u64;
    let mut v363: u32 = (v356 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v364: u32 = (v363 as u64
        ^ 16819210 as u64 as u64) as u32;
    let mut v365: u32 = ((v364 as u64) << 1 as u64)
        as u32;
    let mut v366: u32 = (v365 as u64
        & 33884180 as u64 as u64) as u32;
    let mut v367: u32 = (v364 as u64)
        .wrapping_add(2234748638 as u64 as u64) as u32;
    let mut v368: u32 = (v367 as u64).wrapping_sub(v366 as u64)
        as u32;
    let mut v369: u64 = temari_payload_read_sized::<4>(ctx, v120);
    let mut v370: u32 = (v368 as u64
        ^ 360679390 as u64 as u64) as u32;
    let mut v371: u32 = ((v370 as u64) << 1 as u64)
        as u32;
    let mut v372: u32 = (v371 as u64
        & 1882451044 as u64 as u64) as u32;
    let mut v373: u32 = (0 as u64 as u64)
        .wrapping_sub(v372 as u64) as u32;
    let mut v374: u64 = v373 as u64;
    let mut v375: u32 = (v370 as u64)
        .wrapping_add(949614131 as u64 as u64) as u32;
    let mut v376: u32 = (v375 as u64).wrapping_sub(v372 as u64)
        as u32;
    let mut v377: u64 = v343 ^ v317;
    let mut v378: u64 = v377 ^ v369;
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = (v228 as u64 ^ v379 as u64) as u32;
    let mut v381: u32 = (v376 as u64 ^ v355 as u64) as u32;
    let mut v382: u64 = v381 as u64;
    let mut v383: u32 = (v380 as u64 ^ v381 as u64) as u32;
    let mut v384: u64 = v357 << 32 as u64;
    let mut v385: u64 = (v384 as i64 >> 30 as u64)
        as u64;
    let mut v386: u64 = v385.wrapping_add(v318);
    let mut v387: u64 = temari_payload_read_sized::<4>(ctx, v386);
    let mut v388: u64 = v387 << 32 as u64;
    let mut v389: u64 = (v388 as i64 >> 32 as u64)
        as u64;
    let mut v390: u64 = p1
        .wrapping_add(4229216 as u64 as u64);
    let mut v391: u64 = v389.wrapping_add(v390);
    let mut v392: u32 = (v383 as u64
        ^ 1464763068 as u64 as u64) as u32;
    let mut v393: u8 = ((v383 == 1464763068 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v394: u8 = v392 as u8;
    let mut v395: u8 = (v394 as u64 >> 4 as u64)
        as u8;
    let mut v396: u8 = (v395 as u64 ^ v394 as u64) as u8;
    let mut v397: u8 = (v396 as u64 >> 2 as u64)
        as u8;
    let mut v398: u8 = (v397 as u64 ^ v396 as u64) as u8;
    let mut v399: u8 = (v398 as u64 >> 1 as u64)
        as u8;
    let mut v400: u8 = (v399 as u64 ^ v398 as u64) as u8;
    let mut v401: u64 = v392 as u64;
    *p0 = v391;
    *v0 = v334;
    *v2 = v390;
    *v3 = v382;
    *v4 = v374;
    *v5 = v362;
    *v7 = v8;
    *v9 = v10;
    *v11 = v331;
    *v12 = v318;
    *v13 = 4294967296 as u64 as u64;
    *v15 = v401;
    *v17 = v338;
    *v19 = v331;
    *v21 = v323;
    *v23 = v229;
    let mut v418: u8 = ((v400 as u64) << 2 as u64)
        as u8;
    let mut v419: u8 = (v418 as u64
        & 4 as u64 as u64) as u8;
    let mut v420: u8 = (v419 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v421: u64 = v420 as u64;
    let mut v422: u64 = (if v393 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v423: u32 = (v383 as u64 >> 24 as u64)
        as u32;
    let mut v424: u32 = (v423 as u64
        & 128 as u64 as u64) as u32;
    let mut v425: u64 = v424 as u64;
    let mut v426: u64 = v422 | v425;
    let mut v427: u64 = v426 | v421;
    *v24 = v427;
    *v25 = 2245 as u64 as u64;
    let mut v430: u64 = v391.wrapping_sub(p1);
    return v430;
}
pub(crate) unsafe fn temari_payload_block_409068(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551016 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709550968 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v7.wrapping_add(1 as u64 as u64);
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = v31
        .wrapping_add(2635846843 as u64 as u64);
    let mut v39: u64 = v38.wrapping_sub(v33);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551248 as u64 as u64);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709550992 as u64 as u64);
    let mut v43: u64 = temari_payload_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709550960 as u64 as u64);
    let mut v45: u64 = temari_payload_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45 ^ v43;
    temari_payload_write_sized::<8>(ctx, v44, v46);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709550088 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709550976 as u64 as u64);
    let mut v51: u64 = temari_payload_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v41 ^ v39;
    let mut v53: u64 = v52 ^ v49;
    let mut v54: u64 = v53 ^ v51;
    let mut v55: u64 = v54 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v48, v55);
    let mut v57: u64 = v9
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v58: u64 = temari_payload_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 & 3165053718 as u64 as u64;
    let mut v60: u64 = v9
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v61: u64 = temari_payload_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v63: u64 = temari_payload_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v9
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v65: u64 = temari_payload_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v65 ^ v63;
    let mut v67: u64 = v66 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v62, v67);
    let mut v69: u64 = v9
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v70: u64 = temari_payload_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v9
        .wrapping_add(18446744073709550936 as u64 as u64);
    let mut v72: u64 = temari_payload_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 ^ v70;
    let mut v74: u64 = v73 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v69, v74);
    let mut v76: u64 = v61.wrapping_sub(v59);
    let mut v77: u64 = v76
        .wrapping_add(1582526859 as u64 as u64);
    let mut v78: u64 = v77 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v60, v78);
    let mut v80: u64 = v9
        .wrapping_add(18446744073709545624 as u64 as u64);
    let mut v81: u64 = temari_payload_read_sized::<8>(ctx, v80);
    let mut v82: u64 = v9
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v82, v81);
    let mut v84: u64 = v7 << 32 as u64;
    let mut v85: u64 = (v84 as i64 >> 30 as u64)
        as u64;
    let mut v86: u64 = v15.wrapping_add(v85);
    let mut v87: u64 = temari_payload_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 << 32 as u64;
    let mut v89: u64 = (v88 as i64 >> 32 as u64)
        as u64;
    let mut v90: u64 = p1
        .wrapping_add(4231272 as u64 as u64);
    let mut v91: u64 = v90.wrapping_add(v89);
    let mut v92: u32 = v1 as u32;
    let mut v93: u64 = v1 & 4294967295 as u64 as u64;
    let mut v94: u64 = v93
        .wrapping_add(18446744072363521294 as u64 as u64);
    let mut v95: u32 = (v92 as u64)
        .wrapping_add(2948936975 as u64 as u64) as u32;
    let mut v96: u8 = ((v92 > 1346030320 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v97: u64 = (1346030320 as u64 as u64)
        .wrapping_sub(v1);
    let mut v98: u64 = v97 & v1;
    let mut v99: u8 = ((v95 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v100: u8 = v95 as u8;
    let mut v101: u8 = (v100 as u64 >> 4 as u64)
        as u8;
    let mut v102: u8 = (v101 as u64 ^ v100 as u64) as u8;
    let mut v103: u8 = (v102 as u64 >> 2 as u64)
        as u8;
    let mut v104: u8 = (v103 as u64 ^ v102 as u64) as u8;
    let mut v105: u8 = (v104 as u64 >> 1 as u64)
        as u8;
    let mut v106: u8 = (v105 as u64 ^ v104 as u64) as u8;
    let mut v107: u64 = v95 as u64;
    let mut v108: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v108, v107);
    let mut v110: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v110, v19);
    let mut v112: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v112, v23);
    let mut v114: u64 = v21 & 4294967295 as u64 as u64;
    let mut v115: u64 = v91.wrapping_sub(p1);
    *p0 = v91;
    *v0 = v107;
    *v2 = v89;
    *v3 = v94;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v114;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v132: u8 = ((v106 as u64) << 2 as u64)
        as u8;
    let mut v133: u8 = (v132 as u64
        & 4 as u64 as u64) as u8;
    let mut v134: u8 = v96;
    let mut v135: u8 = (v133 as u64 | v134 as u64) as u8;
    let mut v136: u8 = (v135 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = (if v99 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v139: u32 = (v95 as u64 >> 24 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64
        & 128 as u64 as u64) as u32;
    let mut v141: u64 = v140 as u64;
    let mut v142: u64 = v98 >> 20 as u64;
    let mut v143: u64 = v142 & 2048 as u64 as u64;
    let mut v144: u64 = v143 | v138;
    let mut v145: u64 = v144 | v141;
    let mut v146: u64 = v145 | v137;
    *v28 = v146;
    *v29 = 2245 as u64 as u64;
    return v115;
}
pub(crate) unsafe fn temari_payload_block_409140(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v2;
    let mut v20: u8 = ((v19
        > 18446744072363521293 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v21: u64 = *v15;
    let mut v22: u64 = *v12;
    let mut v23: u64 = (if v20 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v24: u64 = v23.wrapping_add(v19);
    let mut v25: u64 = v6
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v26: u64 = temari_payload_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v24 << 3 as u64;
    let mut v28: u64 = v27.wrapping_add(v26);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29
        ^ 12080808863958804391 as u64 as u64;
    let mut v31: u64 = v30
        .wrapping_mul(14118630458117936919 as u64 as u64);
    let mut v32: u64 = v30
        .wrapping_mul(9790516842526322222 as u64 as u64);
    let mut v33: u64 = v32
        & 15887883277390801378 as u64 as u64;
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34
        .wrapping_add(7943941638695400689 as u64 as u64);
    let mut v36: u64 = v21 ^ v35;
    let mut v37: u64 = v36
        ^ 110535302087887040 as u64 as u64;
    let mut v38: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v38, v23);
    let mut v40: u64 = v24.wrapping_add(v37);
    let mut v41: u64 = v40
        ^ 8827046061156523863 as u64 as u64;
    let mut v42: u64 = v40 << 1 as u64;
    let mut v43: u64 = v42
        & 17654092122313047726 as u64 as u64;
    let mut v44: u64 = v43.wrapping_add(v41);
    let mut v45: u64 = v44
        .wrapping_add(9619698012553027753 as u64 as u64);
    let mut v46: u64 = v45 >> 32 as u64;
    let mut v47: u64 = v46
        ^ 288380194457131030 as u64 as u64;
    let mut v48: u64 = v46 << 1 as u64;
    let mut v49: u64 = v48 & 6077534162 as u64 as u64;
    let mut v50: u64 = v47.wrapping_add(v44);
    let mut v51: u64 = v50.wrapping_sub(v49);
    let mut v52: u64 = v51
        .wrapping_add(9331317818095896723 as u64 as u64);
    let mut v53: u64 = v52 >> 16 as u64;
    let mut v54: u64 = v52 >> 15 as u64;
    let mut v55: u64 = v53
        ^ 12296036797977302466 as u64 as u64;
    let mut v56: u64 = v55.wrapping_add(v51);
    let mut v57: u64 = v54
        & 395119255409786 as u64 as u64;
    let mut v58: u64 = v56.wrapping_sub(v57);
    let mut v59: u64 = v58
        .wrapping_add(15482025093828145873 as u64 as u64);
    let mut v60: u64 = v59 >> 8 as u64;
    let mut v61: u64 = v59 >> 7 as u64;
    let mut v62: u64 = v60
        ^ 14141330885358584832 as u64 as u64;
    let mut v63: u64 = v62.wrapping_add(v58);
    let mut v64: u64 = v61
        & 108030280226437118 as u64 as u64;
    let mut v65: u64 = v63.wrapping_sub(v64);
    let mut v66: u64 = v65 << 1 as u64;
    let mut v67: u64 = v66
        .wrapping_add(2681388416939122082 as u64 as u64);
    let mut v68: u64 = v67
        & 17283593778461882368 as u64 as u64;
    let mut v69: u64 = v65
        .wrapping_add(9982491097700502225 as u64 as u64);
    let mut v70: u64 = v69.wrapping_sub(v68);
    let mut v71: u64 = v70 ^ v22;
    let mut v72: u32 = v71 as u32;
    let mut v73: u64 = v70 >> 1 as u64;
    let mut v74: u64 = v73 & 1531110442 as u64 as u64;
    let mut v75: u64 = v74 ^ 440557600 as u64 as u64;
    let mut v76: u64 = v75 << 1 as u64;
    let mut v77: u64 = v76 & 814057552 as u64 as u64;
    let mut v78: u64 = v75.wrapping_sub(v77);
    let mut v79: u32 = v78 as u32;
    let mut v80: u32 = (v79 as u64)
        .wrapping_add(2565789229 as u64 as u64) as u32;
    let mut v81: u64 = v70
        ^ 8641796889230941184 as u64 as u64;
    let mut v82: u32 = (v80 as u64
        ^ 2311997005 as u64 as u64) as u32;
    let mut v83: u32 = ((v82 as u64) << 1 as u64)
        as u32;
    let mut v84: u64 = v81 << 1 as u64;
    let mut v85: u64 = v84
        .wrapping_add(3455058033271049168 as u64 as u64);
    let mut v86: u64 = v85
        & 2520487838329253492 as u64 as u64;
    let mut v87: u64 = v81.wrapping_sub(v86);
    let mut v88: u64 = v87
        .wrapping_add(12211144972654927138 as u64 as u64);
    let mut v89: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v89, v88);
    let mut v91: u32 = (v83 as u64
        & 3740614436 as u64 as u64) as u32;
    let mut v92: u64 = v88 >> 1 as u64;
    let mut v93: u64 = v92 & 1531110442 as u64 as u64;
    let mut v94: u64 = v93 ^ 33563658 as u64 as u64;
    let mut v95: u64 = v35 ^ v88;
    let mut v96: u64 = v95
        ^ 9170390962025325515 as u64 as u64;
    let mut v97: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v97, v19);
    let mut v99: u64 = v24.wrapping_add(v96);
    let mut v100: u64 = v99
        ^ 17849394213221793663 as u64 as u64;
    let mut v101: u64 = v99 << 1 as u64;
    let mut v102: u64 = v101
        & 17252044352734035710 as u64 as u64;
    let mut v103: u64 = v102.wrapping_add(v100);
    let mut v104: u64 = v103
        .wrapping_add(597349860487757953 as u64 as u64);
    let mut v105: u64 = v104 >> 32 as u64;
    let mut v106: u64 = v104 >> 31 as u64;
    let mut v107: u64 = v105
        ^ 9660825083900466720 as u64 as u64;
    let mut v108: u64 = v107.wrapping_add(v103);
    let mut v109: u64 = v94 << 1 as u64;
    let mut v110: u64 = v109 & 3019999232 as u64 as u64;
    let mut v111: u64 = v106 & 4191933374 as u64 as u64;
    let mut v112: u64 = v108.wrapping_sub(v111);
    let mut v113: u32 = (v82 as u64)
        .wrapping_add(1870307222 as u64 as u64) as u32;
    let mut v114: u32 = (v113 as u64).wrapping_sub(v91 as u64)
        as u32;
    let mut v115: u64 = v112
        .wrapping_add(9383268850296842849 as u64 as u64);
    let mut v116: u64 = v115 >> 16 as u64;
    let mut v117: u64 = v115 >> 15 as u64;
    let mut v118: u64 = v116
        ^ 10380868094058332224 as u64 as u64;
    let mut v119: u64 = v118.wrapping_add(v112);
    let mut v120: u64 = v117
        & 421044014743422 as u64 as u64;
    let mut v121: u64 = v119.wrapping_sub(v120);
    let mut v122: u64 = v121
        .wrapping_add(17449144829948062241 as u64 as u64);
    let mut v123: u64 = v122 >> 8 as u64;
    let mut v124: u64 = v122 >> 7 as u64;
    let mut v125: u64 = v123
        ^ 649645073824366592 as u64 as u64;
    let mut v126: u64 = v124
        & 141861733109825534 as u64 as u64;
    let mut v127: u64 = v94.wrapping_sub(v110);
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = (v128 as u64)
        .wrapping_add(3727804244 as u64 as u64) as u32;
    let mut v130: u64 = v121
        .wrapping_add(16799499756123695649 as u64 as u64);
    let mut v131: u64 = v130.wrapping_add(v125);
    let mut v132: u64 = v131.wrapping_sub(v126);
    let mut v133: u64 = v132 << 1 as u64;
    let mut v134: u64 = v133
        & 15331441589553759238 as u64 as u64;
    let mut v135: u64 = v132.wrapping_sub(v134);
    let mut v136: u64 = v135
        .wrapping_add(7665720794776879619 as u64 as u64);
    let mut v137: u32 = v136 as u32;
    let mut v138: u32 = (v137 as u64 >> 1 as u64)
        as u32;
    let mut v139: u32 = (v129 as u64
        ^ 2593276752 as u64 as u64) as u32;
    let mut v140: u32 = (v138 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v141: u32 = (v140 as u64
        ^ 1514283048 as u64 as u64) as u32;
    let mut v142: u32 = ((v141 as u64) << 1 as u64)
        as u32;
    let mut v143: u32 = (v142 as u64
        & 2189772816 as u64 as u64) as u32;
    let mut v144: u32 = (v141 as u64)
        .wrapping_add(3243753245 as u64 as u64) as u32;
    let mut v145: u32 = (v144 as u64).wrapping_sub(v143 as u64)
        as u32;
    let mut v146: u32 = (v145 as u64
        ^ 3251814168 as u64 as u64) as u32;
    let mut v147: u32 = ((v146 as u64) << 1 as u64)
        as u32;
    let mut v148: u32 = (v147 as u64
        & 2232760764 as u64 as u64) as u32;
    let mut v149: u32 = (v146 as u64)
        .wrapping_add(1118478046 as u64 as u64) as u32;
    let mut v150: u32 = (v149 as u64).wrapping_sub(v148 as u64)
        as u32;
    let mut v151: u64 = v136 << 1 as u64;
    let mut v152: u64 = v151
        ^ 15331441589553759238 as u64 as u64;
    let mut v153: u64 = v152 << 1 as u64;
    let mut v154: u32 = ((v139 as u64) << 1 as u64)
        as u32;
    let mut v155: u64 = v153
        & 7358528570978518768 as u64 as u64;
    let mut v156: u64 = v152.wrapping_sub(v155);
    let mut v157: u64 = v156
        .wrapping_add(3679264285489259384 as u64 as u64);
    let mut v158: u64 = v157
        & 10950901053490300392 as u64 as u64;
    let mut v159: u64 = v158
        ^ 7849637412385995959 as u64 as u64;
    let mut v160: u64 = v157 << 1 as u64;
    let mut v161: u64 = v160
        & 3440909517107760016 as u64 as u64;
    let mut v162: u64 = v161
        ^ 2738347699936428688 as u64 as u64;
    let mut v163: u64 = v136
        ^ 11645931833930973431 as u64 as u64;
    let mut v164: u64 = v159.wrapping_add(v163);
    let mut v165: u64 = v164.wrapping_add(v162);
    let mut v166: u64 = v165 << 1 as u64;
    let mut v167: u64 = v166
        .wrapping_add(14192496628433986 as u64 as u64);
    let mut v168: u32 = (v154 as u64
        & 16037916 as u64 as u64) as u32;
    let mut v169: u64 = v167
        & 3947561215928786218 as u64 as u64;
    let mut v170: u64 = v165
        .wrapping_add(11204248893133385910 as u64 as u64);
    let mut v171: u64 = v170.wrapping_sub(v169);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = (v172 as u64 >> 1 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 1224777770 as u64 as u64) as u32;
    let mut v176: u32 = (v139 as u64)
        .wrapping_add(8019471 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64).wrapping_sub(v168 as u64)
        as u32;
    let mut v178: u64 = v177 as u64;
    let mut v179: u64 = v6
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v179, v178);
    let mut v181: u32 = ((v175 as u64) << 1 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        & 838959184 as u64 as u64) as u32;
    let mut v183: u32 = (v175 as u64)
        .wrapping_add(429445756 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64).wrapping_sub(v182 as u64)
        as u32;
    let mut v185: u32 = (v184 as u64
        ^ 26797052 as u64 as u64) as u32;
    let mut v186: u32 = ((v185 as u64) << 1 as u64)
        as u32;
    let mut v187: u32 = (v186 as u64
        & 33900304 as u64 as u64) as u32;
    let mut v188: u32 = (v185 as u64)
        .wrapping_add(18000781 as u64 as u64) as u32;
    let mut v189: u32 = (v188 as u64).wrapping_sub(v187 as u64)
        as u32;
    let mut v190: u32 = (v189 as u64 ^ v172 as u64) as u32;
    let mut v191: u64 = v190 as u64;
    let mut v192: u64 = v171
        ^ 1973780607964393109 as u64 as u64;
    let mut v193: u64 = v192 << 1 as u64;
    let mut v194: u64 = v193
        .wrapping_add(1727529016635524584 as u64 as u64);
    let mut v195: u64 = v194
        & 6137548406925491028 as u64 as u64;
    let mut v196: u64 = v192.wrapping_sub(v195);
    let mut v197: u64 = v196
        .wrapping_add(17767596767062671518 as u64 as u64);
    let mut v198: u32 = v197 as u32;
    let mut v199: u32 = (v198 as u64 >> 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        ^ 289571880 as u64 as u64) as u32;
    let mut v202: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        & 3019948116 as u64 as u64) as u32;
    let mut v204: u64 = v35 ^ v197;
    let mut v205: u64 = v204
        ^ 4947473802534111579 as u64 as u64;
    let mut v206: u64 = temari_payload_read_sized::<8>(ctx, v38);
    let mut v207: u32 = (v201 as u64)
        .wrapping_add(4206129466 as u64 as u64) as u32;
    let mut v208: u32 = (v207 as u64).wrapping_sub(v203 as u64)
        as u32;
    let mut v209: u64 = v206.wrapping_add(v19);
    let mut v210: u64 = v209.wrapping_add(v205);
    let mut v211: u64 = v210
        ^ 17248353219144318939 as u64 as u64;
    let mut v212: u32 = (v208 as u64
        ^ 3923275795 as u64 as u64) as u32;
    let mut v213: u64 = v210 << 1 as u64;
    let mut v214: u64 = v213
        & 16049962364579086262 as u64 as u64;
    let mut v215: u64 = v214.wrapping_add(v211);
    let mut v216: u64 = v215
        .wrapping_add(1198390854565232677 as u64 as u64);
    let mut v217: u64 = v216 >> 32 as u64;
    let mut v218: u64 = v216 >> 31 as u64;
    let mut v219: u64 = v217
        ^ 9254059412904366082 as u64 as u64;
    let mut v220: u64 = v219.wrapping_add(v215);
    let mut v221: u32 = ((v212 as u64) << 1 as u64)
        as u32;
    let mut v222: u32 = (v221 as u64
        & 3897182666 as u64 as u64) as u32;
    let mut v223: u64 = v218 & 4143144954 as u64 as u64;
    let mut v224: u64 = v220.wrapping_sub(v223);
    let mut v225: u64 = v224
        .wrapping_add(10391075515370418211 as u64 as u64);
    let mut v226: u64 = v225 >> 16 as u64;
    let mut v227: u64 = v226
        ^ 909727400311965704 as u64 as u64;
    let mut v228: u64 = v227.wrapping_add(v224);
    let mut v229: u64 = v226 << 1 as u64;
    let mut v230: u64 = v229
        & 562398787170286 as u64 as u64;
    let mut v231: u64 = v228.wrapping_sub(v230);
    let mut v232: u32 = (v212 as u64)
        .wrapping_add(4104469733 as u64 as u64) as u32;
    let mut v233: u32 = (v232 as u64).wrapping_sub(v222 as u64)
        as u32;
    let mut v234: u64 = v231
        .wrapping_add(9481348115058452507 as u64 as u64);
    let mut v235: u64 = v234 >> 8 as u64;
    let mut v236: u64 = v234 >> 7 as u64;
    let mut v237: u64 = v235
        ^ 1441152065444782227 as u64 as u64;
    let mut v238: u64 = v237.wrapping_add(v231);
    let mut v239: u64 = v236
        & 144114818703408856 as u64 as u64;
    let mut v240: u64 = v238.wrapping_sub(v239);
    let mut v241: u32 = (v233 as u64 ^ v198 as u64) as u32;
    let mut v242: u64 = v241 as u64;
    let mut v243: u64 = v240
        .wrapping_add(12596587586513252570 as u64 as u64);
    let mut v244: u32 = v240 as u32;
    let mut v245: u32 = (v244 as u64)
        .wrapping_add(1438173064 as u64 as u64) as u32;
    let mut v246: u32 = (v245 as u64
        & 1923965690 as u64 as u64) as u32;
    let mut v247: u32 = (v245 as u64 >> 1 as u64)
        as u32;
    let mut v248: u32 = (v247 as u64).wrapping_sub(v246 as u64)
        as u32;
    let mut v249: u32 = (v248 as u64)
        .wrapping_add(961982845 as u64 as u64) as u32;
    let mut v250: u32 = (v249 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v251: u32 = (v250 as u64
        ^ 1208001568 as u64 as u64) as u32;
    let mut v252: u32 = ((v251 as u64) << 1 as u64)
        as u32;
    let mut v253: u32 = (v252 as u64
        & 2214660096 as u64 as u64) as u32;
    let mut v254: u32 = (v251 as u64)
        .wrapping_add(1653642576 as u64 as u64) as u32;
    let mut v255: u32 = (v254 as u64).wrapping_sub(v253 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64
        ^ 597067157 as u64 as u64) as u32;
    let mut v257: u32 = ((v256 as u64) << 1 as u64)
        as u32;
    let mut v258: u32 = (v257 as u64
        & 1446592658 as u64 as u64) as u32;
    let mut v259: u64 = v243 << 1 as u64;
    let mut v260: u64 = v259
        .wrapping_add(314553156 as u64 as u64);
    let mut v261: u64 = v260 & 776808952 as u64 as u64;
    let mut v262: u64 = v243.wrapping_sub(v261);
    let mut v263: u32 = v262 as u32;
    let mut v264: u32 = (v263 as u64)
        .wrapping_add(1082551966 as u64 as u64) as u32;
    let mut v265: u32 = (v256 as u64)
        .wrapping_add(2870780249 as u64 as u64) as u32;
    let mut v266: u32 = (v265 as u64).wrapping_sub(v258 as u64)
        as u32;
    let mut v267: u32 = (v264 as u64 >> 1 as u64)
        as u32;
    let mut v268: u32 = (v267 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v269: u32 = (v268 as u64
        ^ 1128285226 as u64 as u64) as u32;
    let mut v270: u32 = ((v269 as u64) << 1 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64
        & 8718420 as u64 as u64) as u32;
    let mut v272: u32 = (v245 as u64 ^ v266 as u64) as u32;
    let mut v273: u32 = (v272 as u64
        ^ 3143153044 as u64 as u64) as u32;
    let mut v274: u32 = (v269 as u64)
        .wrapping_add(5672623 as u64 as u64) as u32;
    let mut v275: u32 = (v274 as u64).wrapping_sub(v271 as u64)
        as u32;
    let mut v276: u32 = (v275 as u64
        ^ 1281919214 as u64 as u64) as u32;
    let mut v277: u32 = ((v273 as u64) << 1 as u64)
        as u32;
    let mut v278: u32 = ((v276 as u64) << 1 as u64)
        as u32;
    let mut v279: u32 = (v278 as u64
        & 3168145446 as u64 as u64) as u32;
    let mut v280: u32 = (v277 as u64
        & 3063200696 as u64 as u64) as u32;
    let mut v281: u32 = (v276 as u64)
        .wrapping_add(3731556371 as u64 as u64) as u32;
    let mut v282: u32 = (v281 as u64).wrapping_sub(v279 as u64)
        as u32;
    let mut v283: u32 = (v282 as u64 ^ v264 as u64) as u32;
    let mut v284: u64 = v283 as u64;
    let mut v285: u64 = v259
        .wrapping_add(12789019033181436204 as u64 as u64);
    let mut v286: u64 = v285
        & 16099382555531475042 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v38, v243);
    let mut v288: u64 = v243.wrapping_sub(v286);
    let mut v289: u64 = v288
        .wrapping_add(14444200794356455623 as u64 as u64);
    let mut v290: u32 = (v273 as u64)
        .wrapping_add(1531600348 as u64 as u64) as u32;
    let mut v291: u32 = (v290 as u64).wrapping_sub(v280 as u64)
        as u32;
    let mut v292: u32 = (v114 as u64 ^ v72 as u64) as u32;
    let mut v293: u32 = (v292 as u64 ^ v150 as u64) as u32;
    let mut v294: u32 = (v293 as u64 ^ v291 as u64) as u32;
    let mut v295: u32 = (v294 as u64 ^ v137 as u64) as u32;
    let mut v296: u32 = (v295 as u64
        ^ 3453138682 as u64 as u64) as u32;
    let mut v297: u64 = v296 as u64;
    let mut v298: u64 = v6
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v299: u64 = temari_payload_read_sized::<4>(ctx, v298);
    let mut v300: u32 = v299 as u32;
    let mut v301: u32 = v289 as u32;
    let mut v302: u32 = (v301 as u64 >> 1 as u64)
        as u32;
    let mut v303: u32 = (v302 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v304: u32 = (v303 as u64
        ^ 1111498754 as u64 as u64) as u32;
    let mut v305: u32 = ((v304 as u64) << 1 as u64)
        as u32;
    let mut v306: u32 = (v305 as u64
        & 2457927700 as u64 as u64) as u32;
    let mut v307: u32 = (v304 as u64)
        .wrapping_add(1238729694 as u64 as u64) as u32;
    let mut v308: u32 = (v307 as u64).wrapping_sub(v306 as u64)
        as u32;
    let mut v309: u32 = (v308 as u64
        ^ 433428958 as u64 as u64) as u32;
    let mut v310: u32 = ((v309 as u64) << 1 as u64)
        as u32;
    let mut v311: u32 = (v310 as u64
        & 630811484 as u64 as u64) as u32;
    let mut v312: u32 = (v309 as u64)
        .wrapping_add(2464986542 as u64 as u64) as u32;
    let mut v313: u32 = (v312 as u64).wrapping_sub(v311 as u64)
        as u32;
    let mut v314: u32 = v81 as u32;
    let mut v315: u32 = ((v314 as u64) << 1 as u64)
        as u32;
    let mut v316: u32 = (v315 as u64)
        .wrapping_add(3753739752 as u64 as u64) as u32;
    let mut v317: u32 = (v316 as u64
        & 3884215196 as u64 as u64) as u32;
    let mut v318: u32 = (v314 as u64).wrapping_sub(v317 as u64)
        as u32;
    let mut v319: u32 = (v318 as u64)
        .wrapping_add(1671493826 as u64 as u64) as u32;
    let mut v320: u32 = (v319 as u64 >> 1 as u64)
        as u32;
    let mut v321: u32 = (v320 as u64
        & 1531110442 as u64 as u64) as u32;
    let mut v322: u32 = (v321 as u64
        ^ 1224868872 as u64 as u64) as u32;
    let mut v323: u32 = ((v322 as u64) << 1 as u64)
        as u32;
    let mut v324: u32 = (v323 as u64
        & 2214692948 as u64 as u64) as u32;
    let mut v325: u32 = (v322 as u64)
        .wrapping_add(3255420927 as u64 as u64) as u32;
    let mut v326: u32 = (v325 as u64).wrapping_sub(v324 as u64)
        as u32;
    let mut v327: u32 = (v326 as u64
        ^ 3527131989 as u64 as u64) as u32;
    let mut v328: u32 = ((v327 as u64) << 1 as u64)
        as u32;
    let mut v329: u32 = (v328 as u64
        & 3765830228 as u64 as u64) as u32;
    let mut v330: u32 = (v327 as u64)
        .wrapping_add(1891303723 as u64 as u64) as u32;
    let mut v331: u32 = (v330 as u64).wrapping_sub(v329 as u64)
        as u32;
    let mut v332: u8 = ((v300 > 1 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v333: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v334: u64 = temari_payload_read_sized::<8>(ctx, v333);
    let mut v335: u64 = temari_payload_read_sized::<4>(ctx, v89);
    let mut v336: u64 = v335 ^ v334;
    let mut v337: u64 = temari_payload_read_sized::<4>(ctx, v179);
    let mut v338: u64 = v336 ^ v337;
    let mut v339: u32 = v338 as u32;
    let mut v340: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v341: u64 = temari_payload_read_sized::<8>(ctx, v340);
    let mut v342: u32 = v341 as u32;
    let mut v343: u32 = (if v332 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v344: u32 = (v342 as u64).wrapping_sub(v343 as u64)
        as u32;
    let mut v345: u64 = v344 as u64;
    temari_payload_write_sized::<8>(ctx, v340, v345);
    let mut v347: u64 = v6
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v348: u64 = temari_payload_read_sized::<4>(ctx, v347);
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = (v331 as u64 ^ v349 as u64) as u32;
    let mut v351: u32 = (v350 as u64 ^ v319 as u64) as u32;
    let mut v352: u32 = (v351 as u64 ^ v190 as u64) as u32;
    let mut v353: u32 = (v352 as u64 ^ v283 as u64) as u32;
    let mut v354: u32 = (v313 as u64 ^ v339 as u64) as u32;
    let mut v355: u32 = (v354 as u64 ^ v241 as u64) as u32;
    let mut v356: u32 = (v355 as u64 ^ v301 as u64) as u32;
    let mut v357: u32 = (v356 as u64
        ^ 3658956520 as u64 as u64) as u32;
    let mut v358: u64 = v357 as u64;
    temari_payload_write_sized::<8>(ctx, v333, v358);
    let mut v360: u32 = (v353 as u64
        ^ 1835924083 as u64 as u64) as u32;
    let mut v361: u64 = v360 as u64;
    temari_payload_write_sized::<8>(ctx, v347, v361);
    let mut v363: u8 = ((v300 < 2 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v364: u64 = v353 as u64;
    let mut v365: u64 = v343 as u64;
    let mut v366: u32 = v363 as u32;
    let mut v367: u32 = (v342 as u64).wrapping_add(v366 as u64)
        as u32;
    let mut v368: u64 = v367 as u64;
    let mut v369: u64 = v367 as i32 as u64;
    let mut v370: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v371: u64 = v369 << 2 as u64;
    let mut v372: u64 = v370.wrapping_add(v371);
    let mut v373: u64 = temari_payload_read_sized::<4>(ctx, v372);
    let mut v374: u64 = v373 << 32 as u64;
    let mut v375: u64 = (v374 as i64 >> 32 as u64)
        as u64;
    let mut v376: u64 = p1
        .wrapping_add(4231488 as u64 as u64);
    let mut v377: u64 = v375.wrapping_add(v376);
    let mut v378: u64 = temari_payload_read_sized::<8>(ctx, v97);
    let mut v379: u64 = v378
        .wrapping_add(1 as u64 as u64);
    let mut v380: u32 = (v300 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v381: u8 = ((v300 == 4294967295 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v382: u32 = (v300 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v383: u32 = (v380 as u64 & v382 as u64) as u32;
    let mut v384: u8 = ((v380 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v385: u8 = v380 as u8;
    let mut v386: u8 = (v385 as u64 >> 4 as u64)
        as u8;
    let mut v387: u8 = (v386 as u64 ^ v385 as u64) as u8;
    let mut v388: u8 = (v387 as u64 >> 2 as u64)
        as u8;
    let mut v389: u8 = (v388 as u64 ^ v387 as u64) as u8;
    let mut v390: u8 = (v389 as u64 >> 1 as u64)
        as u8;
    let mut v391: u8 = (v390 as u64 ^ v389 as u64) as u8;
    let mut v392: u64 = v380 as u64;
    temari_payload_write_sized::<4>(ctx, v298, v392);
    *p0 = v377;
    *v0 = v191;
    *v1 = v376;
    *v2 = v379;
    *v3 = v365;
    *v4 = v358;
    *v5 = v6;
    *v7 = v8;
    *v9 = v284;
    *v10 = v364;
    *v11 = v297;
    *v12 = v297;
    *v13 = 4294967296 as u64 as u64;
    *v14 = v242;
    *v15 = v289;
    *v16 = v368;
    let mut v410: u8 = ((v391 as u64) << 2 as u64)
        as u8;
    let mut v411: u8 = (v410 as u64
        & 4 as u64 as u64) as u8;
    let mut v412: u8 = v381;
    let mut v413: u8 = (v411 as u64 | v412 as u64) as u8;
    let mut v414: u8 = (v413 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v415: u64 = v414 as u64;
    let mut v416: u64 = (if v384 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v417: u32 = (v380 as u64 >> 24 as u64)
        as u32;
    let mut v418: u32 = (v417 as u64
        & 128 as u64 as u64) as u32;
    let mut v419: u64 = v418 as u64;
    let mut v420: u32 = (v383 as u64 >> 20 as u64)
        as u32;
    let mut v421: u32 = (v420 as u64
        & 2048 as u64 as u64) as u32;
    let mut v422: u64 = v421 as u64;
    let mut v423: u64 = v416 | v419;
    let mut v424: u64 = v423 | v422;
    let mut v425: u64 = v424 | v415;
    *v17 = v425;
    *v18 = 2245 as u64 as u64;
    let mut v428: u64 = v377.wrapping_sub(p1);
    return v428;
}

