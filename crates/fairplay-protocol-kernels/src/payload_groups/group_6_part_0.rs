#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_3ddd70_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_3ddd70_chunk_0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3ddd70_state,
) -> u32 {
    (*s).v0 = ((*s).p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v1 = ((*s).p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v2 = ((*s).p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v3 = ((*s).p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v4 = ((*s).p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v5 = ((*s).p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v6 = *(*s).v5;
    (*s).v7 = ((*s).p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v8 = *(*s).v7;
    (*s).v9 = ((*s).p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v10 = ((*s).p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v11 = ((*s).p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v12 = ((*s).p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v13 = ((*s).p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v14 = ((*s).p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v15 = ((*s).p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *(*s).v15;
    (*s).v17 = ((*s).p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v18 = ((*s).p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v19 = ((*s).p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u32 = v16 as u32;
    let mut v21: u64 = v16 & (4294967295 as u64);
    let mut v22: u64 = v16 & (4294967281 as u64);
    let mut v23: u64 = v22 ^ (447634974 as u64);
    let mut v24: u64 = v23 << 1 as u64;
    let mut v25: u64 = v24 & (354780130 as u64);
    let mut v26: u64 = v23
        .wrapping_add(177390065 as u64);
    let mut v27: u64 = v26.wrapping_sub(v25);
    let mut v28: u64 = v27 & (4294967295 as u64);
    let mut v29: u64 = v28 ^ (177390065 as u64);
    (*s).v30 = (*s)
        .v6
        .wrapping_add(18446744073709550296 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v30, v29);
    (*s).v32 = (*s)
        .v6
        .wrapping_add(18446744073709548024 as u64);
    let mut v33: u64 = temari_payload_read_sized::<8>(ctx, (*s).v32);
    let mut v34: u64 = v29.wrapping_add(v33);
    let mut v35: u64 = temari_payload_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 & (255 as u64);
    let mut v37: u64 = v36 ^ (248 as u64);
    let mut v38: u64 = v37 << 1 as u64;
    let mut v39: u64 = v38.wrapping_add(34 as u64);
    let mut v40: u64 = v39 & (128 as u64);
    let mut v41: u64 = v16 & (4294967284 as u64);
    let mut v42: u64 = v41 ^ (447634971 as u64);
    let mut v43: u64 = v42 << 1 as u64;
    let mut v44: u64 = v43 & (2536563456 as u64);
    let mut v45: u64 = v44 ^ (4294967277 as u64);
    let mut v46: u64 = v42
        .wrapping_add(1268281738 as u64);
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = v47 & (4294967286 as u64);
    let mut v49: u64 = v36 ^ (33 as u64);
    let mut v50: u64 = v37.wrapping_add(81 as u64);
    let mut v51: u64 = v50.wrapping_add(v40);
    let mut v52: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549056 as u64);
    let mut v53: u64 = temari_payload_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v49.wrapping_add(v53);
    let mut v55: u64 = temari_payload_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v51 ^ v55;
    let mut v57: u32 = v56 as u32;
    let mut v58: u32 = v57 & 255u32;
    let mut v59: u32 = v58 ^ 135u32;
    let mut v60: u32 = v59 << 1 as u64;
    let mut v61: u32 = v60 & 140u32;
    let mut v62: u32 = v59.wrapping_sub(v61);
    let mut v63: u32 = v62 << 8 as u64;
    let mut v64: u32 = v63.wrapping_add(1355695616u32);
    let mut v65: u32 = v64 ^ 1355695616u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v66 & 235149824u32;
    let mut v68: u32 = v65.wrapping_add(1191316837u32);
    let mut v69: u32 = v68.wrapping_sub(v67);
    let mut v70: u64 = v16 & (4294967291 as u64);
    let mut v71: u64 = v70 ^ (447634964 as u64);
    let mut v72: u64 = v71 << 1 as u64;
    let mut v73: u64 = v72 & (1226251858 as u64);
    let mut v74: u64 = v71
        .wrapping_add(613125929 as u64);
    let mut v75: u64 = v74.wrapping_sub(v73);
    let mut v76: u64 = v75 & (4294967295 as u64);
    let mut v77: u64 = v16 & (4294967286 as u64);
    let mut v78: u64 = v77 ^ (447634969 as u64);
    (*s).v79 = (*s)
        .v6
        .wrapping_add(18446744073709550360 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v79, v78);
    let mut v81: u64 = v33.wrapping_add(v78);
    let mut v82: u64 = temari_payload_read_sized::<1>(ctx, v81);
    let mut v83: u64 = v82 & (255 as u64);
    let mut v84: u64 = v83 ^ (26 as u64);
    let mut v85: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549120 as u64);
    let mut v86: u64 = temari_payload_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v84.wrapping_add(v86);
    let mut v88: u64 = temari_payload_read_sized::<1>(ctx, v87);
    let mut v89: u8 = v88 as u8;
    let mut v90: u8 = (if 7 as u64
        & 7 as u64 == 0 as u64
    {
        v89 as u64
    } else {
        (v89 as u64)
            << (7 as u64 & 7 as u64)
            | v89 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        7 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v91: u8 = v90 ^ 148u8;
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 208u32;
    let mut v95: u32 = v92.wrapping_sub(v94);
    let mut v96: u32 = v95 << 16 as u64;
    let mut v97: u32 = v96.wrapping_add(3697803264u32);
    let mut v98: u32 = v97 ^ 3697803264u32;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 1140719616u32;
    let mut v101: u32 = v98.wrapping_add(570407114u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u64 = v48 ^ (1268281737 as u64);
    (*s).v104 = (*s)
        .v6
        .wrapping_add(18446744073709550872 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v104, v103);
    let mut v106: u64 = v103.wrapping_add(v33);
    let mut v107: u64 = temari_payload_read_sized::<1>(ctx, v106);
    let mut v108: u64 = v107 & (255 as u64);
    let mut v109: u64 = v108 ^ (130 as u64);
    let mut v110: u64 = v109 << 1 as u64;
    let mut v111: u64 = v110
        .wrapping_add(26 as u64);
    let mut v112: u64 = v111 & (54 as u64);
    let mut v113: u64 = v109
        .wrapping_add(168 as u64);
    let mut v114: u64 = v113.wrapping_sub(v112);
    let mut v115: u64 = v114 ^ v107;
    let mut v116: u32 = v115 as u32;
    let mut v117: u32 = v116 & 255u32;
    let mut v118: u32 = v117 ^ 153u32;
    let mut v119: u32 = v118 << 1 as u64;
    let mut v120: u32 = v119 & 184u32;
    let mut v121: u32 = v118.wrapping_add(1132565340u32);
    let mut v122: u32 = v121.wrapping_sub(v120);
    let mut v123: u32 = v102 ^ 570407114u32;
    let mut v124: u32 = v122 ^ 1132565340u32;
    let mut v125: u32 = v124 | v123;
    let mut v126: u32 = v125 << 1 as u64;
    let mut v127: u32 = v126 & 1547923284u32;
    let mut v128: u32 = v125.wrapping_add(1847703466u32);
    let mut v129: u32 = v128.wrapping_sub(v127);
    let mut v130: u64 = v108 ^ (203 as u64);
    let mut v131: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549064 as u64);
    let mut v132: u64 = temari_payload_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v130.wrapping_add(v132);
    let mut v134: u64 = temari_payload_read_sized::<1>(ctx, v133);
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = v135 & 255u32;
    let mut v137: u32 = v136 ^ 117u32;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 214u32;
    let mut v140: u32 = v137.wrapping_add(1855406699u32);
    let mut v141: u32 = v140.wrapping_sub(v139);
    let mut v142: u64 = v76 ^ (613125929 as u64);
    (*s).v143 = (*s)
        .v6
        .wrapping_add(18446744073709550464 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v143, v142);
    let mut v145: u64 = v142.wrapping_add(v33);
    let mut v146: u64 = temari_payload_read_sized::<1>(ctx, v145);
    let mut v147: u64 = v146 & (255 as u64);
    let mut v148: u64 = v147 ^ (232 as u64);
    let mut v149: u64 = v148 << 1 as u64;
    let mut v150: u64 = v149
        .wrapping_add(34 as u64);
    let mut v151: u64 = v150 & (134 as u64);
    let mut v152: u64 = v147 ^ (49 as u64);
    let mut v153: u64 = v148
        .wrapping_add(84 as u64);
    let mut v154: u64 = v153.wrapping_sub(v151);
    let mut v155: u64 = v152.wrapping_add(v53);
    let mut v156: u64 = temari_payload_read_sized::<1>(ctx, v155);
    let mut v157: u64 = v154 ^ v156;
    let mut v158: u64 = v21 ^ (447634960 as u64);
    (*s).v159 = (*s)
        .v6
        .wrapping_add(18446744073709550480 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v159, v158);
    let mut v161: u64 = v33.wrapping_add(v158);
    let mut v162: u64 = temari_payload_read_sized::<1>(ctx, v161);
    let mut v163: u64 = v162 & (255 as u64);
    let mut v164: u64 = v163 ^ (94 as u64);
    let mut v165: u64 = v164 << 1 as u64;
    let mut v166: u64 = v165
        .wrapping_add(34 as u64);
    let mut v167: u64 = v166 & (230 as u64);
    let mut v168: u32 = v157 as u32;
    let mut v169: u32 = v168 & 255u32;
    let mut v170: u32 = v169 ^ 109u32;
    let mut v171: u32 = v170 << 1 as u64;
    let mut v172: u32 = v171 & 188u32;
    let mut v173: u32 = v170.wrapping_sub(v172);
    let mut v174: u64 = v163 ^ (135 as u64);
    let mut v175: u64 = v164
        .wrapping_add(132 as u64);
    let mut v176: u64 = v175.wrapping_sub(v167);
    let mut v177: u64 = v174.wrapping_add(v53);
    let mut v178: u64 = temari_payload_read_sized::<1>(ctx, v177);
    let mut v179: u64 = v176 ^ v178;
    let mut v180: u32 = v173 << 24 as u64;
    let mut v181: u32 = v180.wrapping_add(1577058304u32);
    let mut v182: u32 = v181 ^ 1577058304u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 536870912u32;
    let mut v185: u32 = v182.wrapping_add(271620420u32);
    let mut v186: u32 = v185.wrapping_sub(v184);
    let mut v187: u32 = v179 as u32;
    let mut v188: u32 = v187 & 255u32;
    let mut v189: u32 = v188 ^ 102u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 228u32;
    let mut v192: u32 = v189.wrapping_sub(v191);
    let mut v193: u32 = v192 << 24 as u64;
    let mut v194: u32 = v193.wrapping_add(4060086272u32);
    let mut v195: u32 = v194 ^ 4060086272u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 4127195136u32;
    let mut v198: u32 = v195.wrapping_add(2073923928u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u64 = v16 & (4294967283 as u64);
    let mut v201: u64 = v200 ^ (447634972 as u64);
    let mut v202: u64 = v201 << 1 as u64;
    let mut v203: u64 = v202 & (3935615206 as u64);
    let mut v204: u64 = v203 ^ (4294967279 as u64);
    let mut v205: u64 = v201
        .wrapping_add(1967807612 as u64);
    let mut v206: u64 = v205.wrapping_add(v204);
    let mut v207: u64 = v206 & (4294967295 as u64);
    let mut v208: u64 = v16 & (4294967292 as u64);
    let mut v209: u64 = v208 ^ (447634963 as u64);
    (*s).v210 = (*s)
        .v6
        .wrapping_add(18446744073709550496 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v210, v209);
    let mut v212: u64 = v33.wrapping_add(v209);
    let mut v213: u64 = temari_payload_read_sized::<1>(ctx, v212);
    let mut v214: u64 = v213 & (255 as u64);
    let mut v215: u64 = v214 ^ (36 as u64);
    let mut v216: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549008 as u64);
    let mut v217: u64 = temari_payload_read_sized::<8>(ctx, v216);
    let mut v218: u64 = v215.wrapping_add(v217);
    let mut v219: u64 = temari_payload_read_sized::<1>(ctx, v218);
    let mut v220: u64 = v219 << 1 as u64;
    let mut v221: u64 = (156 as u64)
        .wrapping_sub(v220);
    let mut v222: u64 = v221 | (97 as u64);
    let mut v223: u64 = v222.wrapping_add(v219);
    let mut v224: u64 = v207 ^ (1967807611 as u64);
    (*s).v225 = (*s)
        .v6
        .wrapping_add(18446744073709550312 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v225, v224);
    let mut v227: u64 = v224.wrapping_add(v33);
    let mut v228: u64 = temari_payload_read_sized::<1>(ctx, v227);
    let mut v229: u64 = v228 & (255 as u64);
    let mut v230: u64 = v229 ^ (25 as u64);
    let mut v231: u64 = v230 << 1 as u64;
    let mut v232: u64 = v231
        .wrapping_add(34 as u64);
    let mut v233: u64 = v232 & (214 as u64);
    let mut v234: u32 = v223 as u32;
    let mut v235: u32 = v234.wrapping_add(129u32);
    let mut v236: u32 = v235 & 255u32;
    let mut v237: u32 = v236 ^ 15u32;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 396u32;
    let mut v240: u32 = v237.wrapping_add(1134271174u32);
    let mut v241: u32 = v240.wrapping_sub(v239);
    let mut v242: u32 = v199 ^ 2073923928u32;
    let mut v243: u32 = v241 ^ 1134271174u32;
    let mut v244: u32 = v242 | v243;
    let mut v245: u32 = v244 << 1 as u64;
    let mut v246: u32 = v245 & 893843630u32;
    let mut v247: u32 = v244.wrapping_add(446921815u32);
    let mut v248: u32 = v247.wrapping_sub(v246);
    let mut v249: u64 = v229 ^ (192 as u64);
    let mut v250: u64 = v230
        .wrapping_add(124 as u64);
    let mut v251: u64 = v250.wrapping_sub(v233);
    let mut v252: u64 = v249.wrapping_add(v53);
    let mut v253: u64 = temari_payload_read_sized::<1>(ctx, v252);
    let mut v254: u64 = v251 ^ v253;
    let mut v255: u32 = v254 as u32;
    let mut v256: u32 = v255 & 255u32;
    let mut v257: u32 = v256 ^ 170u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 146u32;
    let mut v260: u32 = v257.wrapping_sub(v259);
    let mut v261: u32 = v260 << 24 as u64;
    let mut v262: u32 = v261.wrapping_add(3372220416u32);
    let mut v263: u32 = v262 ^ 3372220416u32;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u32 = v264 & 1442840576u32;
    let mut v266: u32 = v263.wrapping_add(736226585u32);
    let mut v267: u32 = v266.wrapping_sub(v265);
    let mut v268: u32 = v267 ^ 736226585u32;
    let mut v269: u32 = v69 ^ 1191316837u32;
    let mut v270: u32 = v268 | v269;
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 3549781394u32;
    let mut v273: u32 = v270.wrapping_add(1774890697u32);
    let mut v274: u32 = v273.wrapping_sub(v272);
    let mut v275: u64 = v16 & (4294967280 as u64);
    let mut v276: u64 = v275 ^ (447634975 as u64);
    let mut v277: u64 = v276 << 1 as u64;
    let mut v278: u64 = v277 & (525014496 as u64);
    let mut v279: u64 = v278 ^ (4294967273 as u64);
    let mut v280: u64 = v276
        .wrapping_add(262507260 as u64);
    let mut v281: u64 = v280.wrapping_add(v279);
    let mut v282: u64 = v281 & (4294967284 as u64);
    let mut v283: u64 = v16 & (4294967293 as u64);
    let mut v284: u64 = v283 ^ (447634962 as u64);
    let mut v285: u64 = v284 << 1 as u64;
    let mut v286: u64 = v285 & (845928618 as u64);
    let mut v287: u64 = v284
        .wrapping_add(422964309 as u64);
    let mut v288: u64 = v287.wrapping_sub(v286);
    let mut v289: u64 = v288 & (4294967295 as u64);
    let mut v290: u64 = v16 & (4294967285 as u64);
    let mut v291: u64 = v290 ^ (447634970 as u64);
    (*s).v292 = (*s)
        .v6
        .wrapping_add(18446744073709550472 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v292, v291);
    let mut v294: u64 = v33.wrapping_add(v291);
    let mut v295: u64 = temari_payload_read_sized::<1>(ctx, v294);
    let mut v296: u64 = v295 & (255 as u64);
    let mut v297: u64 = v296 ^ (129 as u64);
    let mut v298: u64 = v297.wrapping_add(v217);
    let mut v299: u64 = temari_payload_read_sized::<1>(ctx, v298);
    let mut v300: u64 = v299 << 1 as u64;
    let mut v301: u64 = (156 as u64)
        .wrapping_sub(v300);
    let mut v302: u64 = v301 | (121 as u64);
    let mut v303: u64 = v302.wrapping_add(v299);
    let mut v304: u32 = v303 as u32;
    let mut v305: u32 = v304.wrapping_add(117u32);
    let mut v306: u32 = v305 & 255u32;
    let mut v307: u32 = v306 ^ 251u32;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 474u32;
    let mut v310: u32 = v307.wrapping_sub(v309);
    let mut v311: u32 = v310 << 8 as u64;
    let mut v312: u32 = v311.wrapping_add(438496512u32);
    let mut v313: u32 = v312 ^ 438496512u32;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 799992320u32;
    let mut v316: u32 = v313.wrapping_add(399996373u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u32 = v317 ^ 399996373u32;
    let mut v319: u32 = v141 ^ v129;
    let mut v320: u32 = v319 ^ 11990465u32;
    let mut v321: u32 = v318 | v320;
    let mut v322: u64 = v282 ^ (262507259 as u64);
    (*s).v323 = (*s)
        .v6
        .wrapping_add(18446744073709550568 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v323, v322);
    let mut v325: u64 = v322.wrapping_add(v33);
    let mut v326: u64 = temari_payload_read_sized::<1>(ctx, v325);
    let mut v327: u64 = v326 & (255 as u64);
    let mut v328: u64 = v327 ^ (94 as u64);
    let mut v329: u64 = v328.wrapping_add(v86);
    let mut v330: u64 = temari_payload_read_sized::<1>(ctx, v329);
    let mut v331: u8 = v330 as u8;
    let mut v332: u32 = v321 << 1 as u64;
    let mut v333: u32 = v332 & 3548210200u32;
    let mut v334: u8 = (if 7 as u64
        & 7 as u64 == 0 as u64
    {
        v331 as u64
    } else {
        (v331 as u64)
            << (7 as u64 & 7 as u64)
            | v331 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        7 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v335: u32 = v321.wrapping_add(1774105100u32);
    let mut v336: u32 = v335.wrapping_sub(v333);
    let mut v337: u32 = v334 as u32;
    let mut v338: u32 = v337 << 1 as u64;
    let mut v339: u32 = v338 & 324u32;
    let mut v340: u32 = v337.wrapping_add(1922857634u32);
    let mut v341: u32 = v340.wrapping_sub(v339);
    let mut v342: u32 = v274 ^ 1774890697u32;
    let mut v343: u32 = v341 ^ 1922857634u32;
    let mut v344: u32 = v342 | v343;
    let mut v345: u32 = v344 << 1 as u64;
    let mut v346: u32 = v345 & 1705401784u32;
    let mut v347: u32 = v344.wrapping_add(852700892u32);
    let mut v348: u32 = v347.wrapping_sub(v346);
    let mut v349: u32 = v20 & 4294967288u32;
    let mut v350: u32 = v349 ^ 447634967u32;
    let mut v351: u32 = v20 | 2130706231u32;
    let mut v352: u32 = v350 & 1543415784u32;
    let mut v353: u32 = v352 ^ v351;
    let mut v354: u32 = v353 << 1 as u64;
    let mut v355: u32 = v354 ^ 33554837u32;
    let mut v356: u32 = v350.wrapping_add(1526638371u32);
    let mut v357: u32 = v356.wrapping_add(v355);
    let mut v358: u64 = v289 ^ (422964309 as u64);
    (*s).v359 = (*s)
        .v6
        .wrapping_add(18446744073709550368 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v359, v358);
    let mut v361: u64 = v358.wrapping_add(v33);
    let mut v362: u64 = temari_payload_read_sized::<1>(ctx, v361);
    let mut v363: u64 = v362 & (255 as u64);
    let mut v364: u64 = v363 ^ (76 as u64);
    let mut v365: u64 = v364 << 1 as u64;
    let mut v366: u64 = v365
        .wrapping_add(34 as u64);
    let mut v367: u64 = v366 & (232 as u64);
    let mut v368: u64 = v363 ^ (149 as u64);
    let mut v369: u64 = v364
        .wrapping_add(133 as u64);
    let mut v370: u64 = v369.wrapping_sub(v367);
    let mut v371: u64 = v368.wrapping_add(v53);
    let mut v372: u64 = temari_payload_read_sized::<1>(ctx, v371);
    let mut v373: u64 = v370 ^ v372;
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = v374 & 255u32;
    let mut v376: u32 = v375 ^ 223u32;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 132u32;
    let mut v379: u32 = v376.wrapping_sub(v378);
    let mut v380: u32 = v379 << 8 as u64;
    let mut v381: u32 = v380.wrapping_add(3482599936u32);
    let mut v382: u32 = v381 ^ 3482599936u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 2135358976u32;
    let mut v385: u32 = v382.wrapping_add(2141421326u32);
    let mut v386: u32 = v385.wrapping_sub(v384);
    let mut v387: u32 = v386 ^ 2141421326u32;
    let mut v388: u32 = v248 ^ 446921815u32;
    let mut v389: u32 = v387 | v388;
    let mut v390: u32 = v357 ^ 1526638370u32;
    let mut v391: u64 = v390 as u64;
    (*s).v392 = (*s)
        .v6
        .wrapping_add(18446744073709550456 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v392, v391);
    let mut v394: u64 = v33.wrapping_add(v391);
    let mut v395: u64 = temari_payload_read_sized::<1>(ctx, v394);
    let mut v396: u64 = v395 & (255 as u64);
    let mut v397: u64 = v396 ^ (241 as u64);
    let mut v398: u64 = v397.wrapping_add(v86);
    let mut v399: u64 = temari_payload_read_sized::<1>(ctx, v398);
    let mut v400: u8 = v399 as u8;
    let mut v401: u32 = v389 << 1 as u64;
    let mut v402: u32 = v401 & 3347144488u32;
    let mut v403: u8 = (if 7 as u64
        & 7 as u64 == 0 as u64
    {
        v400 as u64
    } else {
        (v400 as u64)
            << (7 as u64 & 7 as u64)
            | v400 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        7 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v404: u32 = v389.wrapping_add(1673572244u32);
    let mut v405: u32 = v404.wrapping_sub(v402);
    let mut v406: u8 = v403 ^ 7u8;
    let mut v407: u32 = v406 as u32;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 154u32;
    let mut v410: u32 = v407.wrapping_add(197072717u32);
    let mut v411: u32 = v410.wrapping_sub(v409);
    let mut v412: u32 = v186 ^ 271620420u32;
    let mut v413: u32 = v411 ^ 197072717u32;
    let mut v414: u32 = v413 | v412;
    let mut v415: u32 = v414 << 1 as u64;
    let mut v416: u32 = v415 & 345670642u32;
    let mut v417: u32 = v414.wrapping_add(172835321u32);
    let mut v418: u32 = v417.wrapping_sub(v416);
    let mut v419: u32 = v20 & 4294967287u32;
    let mut v420: u32 = v419 ^ 447634968u32;
    let mut v421: u32 = v420 << 1 as u64;
    let mut v422: u32 = v421 & 1080776302u32;
    let mut v423: u32 = v422 ^ 4294967279u32;
    let mut v424: u32 = v420.wrapping_add(540388160u32);
    let mut v425: u32 = v424.wrapping_add(v423);
    let mut v426: u32 = v425 ^ 540388159u32;
    let mut v427: u64 = v426 as u64;
    (*s).v428 = (*s)
        .v6
        .wrapping_add(18446744073709550512 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v428, v427);
    let mut v430: u64 = v33.wrapping_add(v427);
    let mut v431: u64 = temari_payload_read_sized::<1>(ctx, v430);
    let mut v432: u64 = v431 & (255 as u64);
    let mut v433: u64 = v432 ^ (78 as u64);
    let mut v434: u64 = v433 << 1 as u64;
    let mut v435: u64 = v434
        .wrapping_add(34 as u64);
    let mut v436: u64 = v435 & (176 as u64);
    let mut v437: u64 = v16 & (4294967289 as u64);
    let mut v438: u64 = v437 ^ (447634966 as u64);
    (*s).v439 = (*s)
        .v6
        .wrapping_add(18446744073709550808 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v439, v438);
    let mut v441: u64 = v33.wrapping_add(v438);
    let mut v442: u64 = temari_payload_read_sized::<1>(ctx, v441);
    let mut v443: u64 = v442 & (255 as u64);
    let mut v444: u64 = v443 ^ (127 as u64);
    let mut v445: u64 = v444.wrapping_add(v217);
    let mut v446: u64 = temari_payload_read_sized::<1>(ctx, v445);
    let mut v447: u64 = v446 << 1 as u64;
    let mut v448: u64 = v447
        .wrapping_add(2 as u64);
    let mut v449: u64 = v448 & (4 as u64);
    let mut v450: u64 = v446.wrapping_sub(v449);
    let mut v451: u32 = v450 as u32;
    let mut v452: u32 = v451.wrapping_add(51u32);
    let mut v453: u32 = v452 & 255u32;
    let mut v454: u32 = v453 ^ 228u32;
    let mut v455: u32 = v453 << 1 as u64;
    let mut v456: u32 = v455 & 6u32;
    let mut v457: u32 = v454.wrapping_sub(v456);
    let mut v458: u32 = v457 << 8 as u64;
    let mut v459: u32 = v458.wrapping_add(2988770048u32);
    let mut v460: u32 = v459 ^ 2988770048u32;
    let mut v461: u32 = v460 << 1 as u64;
    let mut v462: u32 = v461 & 1326795776u32;
    let mut v463: u32 = v460.wrapping_add(663398086u32);
    let mut v464: u32 = v463.wrapping_sub(v462);
    let mut v465: u32 = v418 ^ 172835321u32;
    let mut v466: u32 = v464 ^ 663398086u32;
    let mut v467: u32 = v466 | v465;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 523386870u32;
    let mut v470: u32 = v467.wrapping_add(261693435u32);
    let mut v471: u32 = v470.wrapping_sub(v469);
    let mut v472: u64 = v432 ^ (151 as u64);
    let mut v473: u64 = v433
        .wrapping_add(105 as u64);
    let mut v474: u64 = v473.wrapping_sub(v436);
    let mut v475: u64 = v472.wrapping_add(v53);
    let mut v476: u64 = temari_payload_read_sized::<1>(ctx, v475);
    let mut v477: u64 = v474 ^ v476;
    let mut v478: u32 = v477 as u32;
    let mut v479: u32 = v478 & 255u32;
    let mut v480: u32 = v479 ^ 164u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 24u32;
    let mut v483: u32 = v480.wrapping_sub(v482);
    let mut v484: u32 = v483 << 24 as u64;
    let mut v485: u32 = v484.wrapping_add(2348810240u32);
    let mut v486: u32 = v485 ^ 2348810240u32;
    let mut v487: u32 = v485 << 1 as u64;
    let mut v488: u32 = v487 & 1073741824u32;
    let mut v489: u32 = v486.wrapping_add(552389980u32);
    let mut v490: u32 = v489.wrapping_sub(v488);
    let mut v491: u32 = v336 ^ 1774105100u32;
    let mut v492: u32 = v490 ^ 552389980u32;
    let mut v493: u32 = v492 | v491;
    let mut v494: u32 = v493 << 1 as u64;
    let mut v495: u32 = v494 & 418282434u32;
    let mut v496: u32 = v493.wrapping_sub(v495);
    let mut v497: u32 = v496.wrapping_add(209141217u32);
    let mut v498: u64 = v497 as u64;
    let mut v499: u64 = v16 & (4294967282 as u64);
    let mut v500: u64 = v499 ^ (447634973 as u64);
    (*s).v501 = (*s)
        .v6
        .wrapping_add(18446744073709550832 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v501, v500);
    let mut v503: u64 = v33.wrapping_add(v500);
    let mut v504: u64 = temari_payload_read_sized::<1>(ctx, v503);
    let mut v505: u64 = v504 & (255 as u64);
    let mut v506: u64 = v505 ^ (113 as u64);
    let mut v507: u64 = v506.wrapping_add(v217);
    let mut v508: u64 = temari_payload_read_sized::<1>(ctx, v507);
    let mut v509: u64 = v508 << 1 as u64;
    let mut v510: u64 = v509
        .wrapping_add(34 as u64);
    let mut v511: u64 = v510 & (52 as u64);
    let mut v512: u64 = v508.wrapping_sub(v511);
    let mut v513: u32 = v512 as u32;
    let mut v514: u32 = v513.wrapping_add(75u32);
    let mut v515: u32 = v514 & 255u32;
    let mut v516: u32 = v515 ^ 48u32;
    let mut v517: u32 = v516 << 1 as u64;
    let mut v518: u32 = v517 & 470u32;
    let mut v519: u32 = v516.wrapping_sub(v518);
    let mut v520: u32 = v519 << 16 as u64;
    let mut v521: u32 = v520.wrapping_add(283836416u32);
    let mut v522: u32 = v521 ^ 283836416u32;
    let mut v523: u32 = v521 & 16777216u32;
    let mut v524: u32 = v522 & 1863516160u32;
    let mut v525: u32 = v524 ^ v523;
    let mut v526: u32 = v522.wrapping_add(236183573u32);
    let mut v527: u32 = v525 << 1 as u64;
    let mut v528: u32 = v526.wrapping_sub(v527);
    let mut v529: u32 = v348 ^ 852700892u32;
    let mut v530: u32 = v528 ^ 236183573u32;
    let mut v531: u32 = v530 | v529;
    let mut v532: u32 = v531 << 1 as u64;
    let mut v533: u32 = v532 & 65332100u32;
    let mut v534: u32 = v531.wrapping_add(32666050u32);
    let mut v535: u32 = v534.wrapping_sub(v533);
    let mut v536: u64 = v535 as u64;
    let mut v537: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550560 as u64);
    temari_payload_write_sized::<4>(ctx, v537, v536);
    let mut v539: u32 = v20 & 4294967290u32;
    let mut v540: u32 = v539 ^ 447634965u32;
    let mut v541: u32 = v540 << 1 as u64;
    let mut v542: u32 = v541 & 89742532u32;
    let mut v543: u32 = v542 ^ 4294967287u32;
    let mut v544: u32 = v540.wrapping_add(44871271u32);
    let mut v545: u32 = v544.wrapping_add(v543);
    let mut v546: u32 = v545 ^ 44871270u32;
    let mut v547: u64 = v546 as u64;
    (*s).v548 = (*s)
        .v6
        .wrapping_add(18446744073709550784 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v548, v547);
    let mut v550: u64 = v33.wrapping_add(v547);
    let mut v551: u64 = temari_payload_read_sized::<1>(ctx, v550);
    let mut v552: u64 = v551 & (255 as u64);
    let mut v553: u64 = v552 ^ (239 as u64);
    let mut v554: u64 = v553 << 1 as u64;
    let mut v555: u64 = v554
        .wrapping_add(2 as u64);
    let mut v556: u64 = v555 & (26 as u64);
    let mut v557: u64 = v552 ^ (54 as u64);
    let mut v558: u64 = v553
        .wrapping_add(30 as u64);
    let mut v559: u64 = v558.wrapping_sub(v556);
    let mut v560: u64 = v557.wrapping_add(v53);
    let mut v561: u64 = temari_payload_read_sized::<1>(ctx, v560);
    let mut v562: u64 = v559 ^ v561;
    let mut v563: u64 = v16 & (4294967294 as u64);
    let mut v564: u64 = v563 ^ (447634961 as u64);
    let mut v565: u64 = v564 << 1 as u64;
    let mut v566: u64 = v565 & (3733456588 as u64);
    let mut v567: u64 = v564
        .wrapping_add(1866728294 as u64);
    let mut v568: u64 = v567.wrapping_sub(v566);
    let mut v569: u64 = v568 & (4294967295 as u64);
    let mut v570: u32 = v562 as u32;
    let mut v571: u32 = v570 & 255u32;
    let mut v572: u32 = v571 ^ 80u32;
    let mut v573: u32 = v572 << 1 as u64;
    let mut v574: u32 = v573 & 426u32;
    let mut v575: u32 = v572.wrapping_sub(v574);
    let mut v576: u32 = v575 << 16 as u64;
    let mut v577: u32 = v576.wrapping_add(2614427648u32);
    let mut v578: u32 = v577 ^ 2614427648u32;
    let mut v579: u32 = v578 << 1 as u64;
    let mut v580: u32 = v579 & 1695678464u32;
    let mut v581: u32 = v578.wrapping_add(847900687u32);
    let mut v582: u32 = v581.wrapping_sub(v580);
    let mut v583: u64 = v569 ^ (1866728294 as u64);
    (*s).v584 = (*s)
        .v6
        .wrapping_add(18446744073709550752 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v584, v583);
    let mut v586: u64 = v583.wrapping_add(v33);
    let mut v587: u64 = temari_payload_read_sized::<1>(ctx, v586);
    let mut v588: u64 = v587 & (255 as u64);
    let mut v589: u64 = v588 ^ (164 as u64);
    let mut v590: u64 = v589 << 1 as u64;
    let mut v591: u64 = v590
        .wrapping_add(34 as u64);
    let mut v592: u64 = v591 & (38 as u64);
    let mut v593: u32 = v471 ^ 261693435u32;
    let mut v594: u32 = v582 ^ 847900687u32;
    let mut v595: u32 = v594 | v593;
    let mut v596: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550520 as u64);
    let mut v597: u64 = temari_payload_read_sized::<4>(ctx, v596);
    let mut v598: u64 = v597 & (4294967295 as u64);
    (*s).v599 = (*s)
        .v6
        .wrapping_add(18446744073709550816 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v599, v598);
    let mut v601: u32 = v595 << 1 as u64;
    let mut v602: u32 = v601 & 1673602254u32;
    let mut v603: u32 = v595.wrapping_sub(v602);
    let mut v604: u32 = v603.wrapping_add(836801127u32);
    let mut v605: u64 = v604 as u64;
    let mut v606: u64 = v588 ^ (125 as u64);
    let mut v607: u64 = v589
        .wrapping_add(36 as u64);
    let mut v608: u64 = v607.wrapping_sub(v592);
    let mut v609: u64 = v606.wrapping_add(v53);
    let mut v610: u64 = temari_payload_read_sized::<1>(ctx, v609);
    let mut v611: u64 = v608 ^ v610;
    let mut v612: u32 = v611 as u32;
    let mut v613: u32 = v612 & 255u32;
    let mut v614: u32 = v613 ^ 1u32;
    let mut v615: u32 = v614 << 1 as u64;
    let mut v616: u32 = v615 & 30u32;
    let mut v617: u32 = v614.wrapping_sub(v616);
    let mut v618: u32 = v617 << 16 as u64;
    let mut v619: u32 = v618.wrapping_add(370081792u32);
    let mut v620: u32 = v619 ^ 370081792u32;
    let mut v621: u32 = v620 << 1 as u64;
    let mut v622: u32 = v621 & 190447616u32;
    let mut v623: u32 = v620.wrapping_add(95272231u32);
    let mut v624: u32 = v623.wrapping_sub(v622);
    let mut v625: u32 = v624 ^ 95272231u32;
    let mut v626: u32 = v405 ^ 1673572244u32;
    let mut v627: u32 = v625 | v626;
    let mut v628: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550336 as u64);
    let mut v629: u64 = temari_payload_read_sized::<4>(ctx, v628);
    let mut v630: u64 = v629 & (4294967295 as u64);
    (*s).v631 = (*s)
        .v6
        .wrapping_add(18446744073709550712 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v631, v630);
    let mut v633: u32 = v627 << 1 as u64;
    let mut v634: u32 = v633 & 2890927642u32;
    let mut v635: u32 = v627.wrapping_sub(v634);
    let mut v636: u32 = v635.wrapping_add(1445463821u32);
    let mut v637: u64 = v636 as u64;
    let mut v638: u32 = v636 ^ 1445463821u32;
    (*s).v639 = (*s)
        .v6
        .wrapping_add(18446744073709550376 as u64);
    let mut v640: u64 = temari_payload_read_sized::<8>(ctx, (*s).v639);
    let mut v641: u32 = v640 as u32;
    let mut v642: u32 = v638 & v641;
    let mut v643: u32 = v642 << 1 as u64;
    let mut v644: u32 = v643 & 591814076u32;
    let mut v645: u32 = v642.wrapping_sub(v644);
    let mut v646: u32 = v645 << 1 as u64;
    let mut v647: u32 = v646.wrapping_add(591814076u32);
    let mut v648: u32 = v647 ^ 591814076u32;
    let mut v649: u32 = v648 << 1 as u64;
    let mut v650: u32 = v649 & 1746401536u32;
    let mut v651: u32 = v648.wrapping_add(873200768u32);
    let mut v652: u32 = v651.wrapping_sub(v650);
    temari_payload_write_sized::<4>(ctx, v628, v637);
    let mut v654: u32 = v636 ^ v652;
    let mut v655: u32 = v654 ^ 1646525325u32;
    (*s).v656 = (*s)
        .v6
        .wrapping_add(18446744073709551240 as u64);
    let mut v657: u64 = temari_payload_read_sized::<4>(ctx, (*s).v656);
    let mut v658: u32 = v657 as u32;
    let mut v659: u32 = v655 & v658;
    let mut v660: u32 = v659 << 1 as u64;
    let mut v661: u32 = v660 & 3589996600u32;
    let mut v662: u32 = v659.wrapping_add(1794998300u32);
    let mut v663: u32 = v662.wrapping_sub(v661);
    let mut v664: u32 = v604 ^ 836801127u32;
    (*s).v665 = (*s)
        .v6
        .wrapping_add(18446744073709550952 as u64);
    let mut v666: u64 = temari_payload_read_sized::<8>(ctx, (*s).v665);
    let mut v667: u32 = v666 as u32;
    let mut v668: u32 = v664 & v667;
    let mut v669: u32 = v668 << 1 as u64;
    let mut v670: u32 = v669 & 1304437456u32;
    let mut v671: u32 = v668.wrapping_sub(v670);
    (*s).v672 = (*s)
        .v6
        .wrapping_add(18446744073709551336 as u64);
    let mut v673: u64 = temari_payload_read_sized::<4>(ctx, (*s).v672);
    let mut v674: u32 = v673 as u32;
    let mut v675: u32 = v655 & v674;
    let mut v676: u32 = v675 << 1 as u64;
    let mut v677: u32 = v676 & 3237777126u32;
    let mut v678: u32 = v663 ^ 1794998300u32;
    let mut v679: u64 = v678 as u64;
    (*s).v680 = (*s)
        .v6
        .wrapping_add(18446744073709550896 as u64);
    let mut v681: u64 = temari_payload_read_sized::<4>(ctx, (*s).v680);
    let mut v682: u64 = v681 & (31 as u64);
    let mut v683: u64 = v679 >> v682;
    let mut v684: u32 = v675.wrapping_add(1618888563u32);
    let mut v685: u32 = v684.wrapping_sub(v677);
    let mut v686: u64 = v683 << 1 as u64;
    let mut v687: u64 = v686 & (3426091448 as u64);
    let mut v688: u32 = v685 ^ 1618888563u32;
    let mut v689: u64 = v688 as u64;
    (*s).v690 = (*s)
        .v6
        .wrapping_add(18446744073709550544 as u64);
    let mut v691: u64 = temari_payload_read_sized::<4>(ctx, (*s).v690);
    let mut v692: u64 = v691 & (31 as u64);
    let mut v693: u64 = v689 << v692;
    let mut v694: u32 = v693 as u32;
    let mut v695: u64 = v683.wrapping_sub(v687);
    let mut v696: u32 = v695 as u32;
    let mut v697: u32 = v696.wrapping_add(1713045724u32);
    let mut v698: u32 = v694 << 1 as u64;
    let mut v699: u32 = v698 & 453735608u32;
    let mut v700: u32 = v694.wrapping_add(226867804u32);
    let mut v701: u32 = v700.wrapping_sub(v699);
    let mut v702: u32 = v701 ^ 226867804u32;
    let mut v703: u32 = v697 ^ 1713045724u32;
    let mut v704: u32 = v703 | v702;
    let mut v705: u32 = v704 << 1 as u64;
    let mut v706: u32 = v705 & 230358572u32;
    let mut v707: u32 = v704.wrapping_add(115179286u32);
    let mut v708: u32 = v707.wrapping_sub(v706);
    let mut v709: u64 = v708 as u64;
    (*s).v710 = (*s)
        .v6
        .wrapping_add(18446744073709550928 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v710, v709);
    let mut v712: u32 = v671 << 1 as u64;
    let mut v713: u32 = v712.wrapping_add(3451921104u32);
    let mut v714: u32 = v713 ^ 3451921104u32;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 1866388668u32;
    let mut v717: u32 = v714.wrapping_add(933194334u32);
    let mut v718: u32 = v717.wrapping_sub(v716);
    let mut v719: u32 = v497 ^ 209141001u32;
    let mut v720: u32 = v719 & v641;
    let mut v721: u32 = v720 << 1 as u64;
    let mut v722: u32 = v721 & 556642758u32;
    let mut v723: u32 = v720.wrapping_sub(v722);
    temari_payload_write_sized::<4>(ctx, v596, v605);
    let mut v725: u32 = v604 ^ v718;
    let mut v726: u32 = v725 ^ 109049913u32;
    (*s).v727 = (*s)
        .v6
        .wrapping_add(18446744073709550992 as u64);
    let mut v728: u64 = temari_payload_read_sized::<4>(ctx, (*s).v727);
    let mut v729: u32 = v728 as u32;
    let mut v730: u32 = v726 & v729;
    let mut v731: u32 = v730 << 1 as u64;
    let mut v732: u32 = v731 & 3258007360u32;
    let mut v733: u32 = v730.wrapping_add(1629003680u32);
    let mut v734: u32 = v733.wrapping_sub(v732);
    (*s).v735 = (*s)
        .v6
        .wrapping_add(18446744073709550600 as u64);
    let mut v736: u64 = temari_payload_read_sized::<4>(ctx, (*s).v735);
    let mut v737: u32 = v736 as u32;
    let mut v738: u32 = v726 & v737;
    let mut v739: u32 = v738 << 1 as u64;
    let mut v740: u32 = v739 & 3476356070u32;
    let mut v741: u32 = v738.wrapping_add(1738178035u32);
    let mut v742: u32 = v741.wrapping_sub(v740);
    let mut v743: u32 = v734 ^ 1629003680u32;
    let mut v744: u64 = v743 as u64;
    (*s).v745 = (*s)
        .v6
        .wrapping_add(18446744073709550936 as u64);
    let mut v746: u64 = temari_payload_read_sized::<4>(ctx, (*s).v745);
    let mut v747: u64 = v746 & (31 as u64);
    let mut v748: u64 = v744 << v747;
    let mut v749: u32 = v742 ^ 1738178035u32;
    let mut v750: u64 = v749 as u64;
    (*s).v751 = (*s)
        .v6
        .wrapping_add(18446744073709550976 as u64);
    let mut v752: u64 = temari_payload_read_sized::<4>(ctx, (*s).v751);
    let mut v753: u64 = v752 & (31 as u64);
    let mut v754: u64 = v750 >> v753;
    let mut v755: u64 = v748 ^ (2885410571 as u64);
    let mut v756: u64 = v754 ^ (796712927 as u64);
    let mut v757: u64 = v756.wrapping_add(v755);
    let mut v758: u64 = v754 << 1 as u64;
    let mut v759: u64 = v758 & (1593425854 as u64);
    let mut v760: u64 = v757.wrapping_add(v759);
    let mut v761: u64 = v748 << 1 as u64;
    let mut v762: u64 = v761 & (1475853846 as u64);
    let mut v763: u64 = v760.wrapping_add(v762);
    let mut v764: u32 = v763 as u32;
    let mut v765: u32 = v764 << 1 as u64;
    let mut v766: u32 = v765.wrapping_add(151945772u32);
    let mut v767: u32 = v766 & 230358572u32;
    let mut v768: u32 = v764.wrapping_sub(v767);
    let mut v769: u32 = v723 << 1 as u64;
    let mut v770: u32 = v769.wrapping_add(556642758u32);
    let mut v771: u32 = v770 ^ 556642758u32;
    let mut v772: u32 = v771 << 1 as u64;
    let mut v773: u32 = v772 & 1781432836u32;
    let mut v774: u32 = v771.wrapping_add(890716419u32);
    let mut v775: u32 = v774.wrapping_sub(v773);
    let mut v776: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550088 as u64);
    temari_payload_write_sized::<4>(ctx, v776, v498);
    let mut v778: u32 = v497 ^ v775;
    let mut v779: u32 = v778 ^ 962624522u32;
    let mut v780: u32 = v779 & v729;
    let mut v781: u32 = v780 << 1 as u64;
    let mut v782: u32 = v781 & 2110287232u32;
    let mut v783: u32 = v780.wrapping_add(1055143616u32);
    let mut v784: u32 = v783.wrapping_sub(v782);
    let mut v785: u32 = v784 ^ 1055143616u32;
    let mut v786: u64 = v785 as u64;
    let mut v787: u64 = v786 << v692;
    let mut v788: u64 = v787 << 1 as u64;
    let mut v789: u64 = v788 & (1392243450 as u64);
    let mut v790: u64 = v787.wrapping_sub(v789);
    let mut v791: u32 = v790 as u32;
    let mut v792: u32 = v791.wrapping_add(696121725u32);
    let mut v793: u32 = v779 & v737;
    let mut v794: u32 = v793 << 1 as u64;
    let mut v795: u32 = v794 & 2487091788u32;
    let mut v796: u32 = v793.wrapping_add(1243545894u32);
    let mut v797: u32 = v796.wrapping_sub(v795);
    let mut v798: u64 = temari_payload_read_sized::<4>(ctx, v537);
    let mut v799: u32 = v798 as u32;
    let mut v800: u32 = v799 ^ 32666024u32;
    let mut v801: u32 = v800 & v667;
    let mut v802: u32 = v801 << 1 as u64;
    let mut v803: u32 = v802 & 697365656u32;
    let mut v804: u32 = v797 ^ 1243545894u32;
    let mut v805: u64 = v804 as u64;
    let mut v806: u64 = v805 >> v682;
    let mut v807: u32 = v801.wrapping_sub(v803);
    let mut v808: u64 = v806 << 1 as u64;
    let mut v809: u64 = v808 & (1226705904 as u64);
    let mut v810: u64 = v806.wrapping_sub(v809);
    let mut v811: u32 = v810 as u32;
    let mut v812: u32 = v811.wrapping_add(613352952u32);
    let mut v813: u32 = v812 ^ v792;
    let mut v814: u64 = v813 as u64;
    let mut v815: u32 = v807 << 1 as u64;
    let mut v816: u32 = v815.wrapping_add(2844849304u32);
    let mut v817: u32 = v816 ^ 2844849304u32;
    let mut v818: u32 = v817 << 1 as u64;
    let mut v819: u32 = v818 & 537450300u32;
    let mut v820: u32 = v817.wrapping_add(268725151u32);
    let mut v821: u32 = v820.wrapping_sub(v819);
    let mut v822: u32 = v821 ^ v799;
    let mut v823: u32 = v822 ^ 301341239u32;
    let mut v824: u64 = temari_payload_read_sized::<4>(ctx, (*s).v672);
    let mut v825: u32 = v824 as u32;
    let mut v826: u32 = v823 & v825;
    let mut v827: u32 = v826 << 1 as u64;
    let mut v828: u32 = v827 & 59110906u32;
    let mut v829: u32 = v826.wrapping_add(29555453u32);
    let mut v830: u32 = v829.wrapping_sub(v828);
    let mut v831: u32 = v830 ^ 29555453u32;
    let mut v832: u64 = v831 as u64;
    let mut v833: u64 = v832 << v747;
    let mut v834: u32 = v833 as u32;
    let mut v835: u32 = v834 << 1 as u64;
    let mut v836: u32 = v835 & 3598394484u32;
    let mut v837: u32 = v834.wrapping_add(1799197242u32);
    let mut v838: u32 = v837.wrapping_sub(v836);
    let mut v839: u64 = temari_payload_read_sized::<4>(ctx, (*s).v656);
    let mut v840: u32 = v839 as u32;
    let mut v841: u32 = v823 & v840;
    let mut v842: u32 = v841 << 1 as u64;
    let mut v843: u32 = v842 & 154461286u32;
    let mut v844: u32 = v841.wrapping_add(77230643u32);
    let mut v845: u32 = v844.wrapping_sub(v843);
    let mut v846: u32 = v845 ^ 77230643u32;
    let mut v847: u64 = v846 as u64;
    let mut v848: u64 = v847 >> v753;
    let mut v849: u32 = v848 as u32;
    let mut v850: u32 = v849 << 1 as u64;
    let mut v851: u32 = v850 & 1926148198u32;
    let mut v852: u32 = v849.wrapping_add(963074099u32);
    let mut v853: u32 = v852.wrapping_sub(v851);
    let mut v854: u32 = v853 ^ 963074099u32;
    let mut v855: u32 = v838 ^ 1799197242u32;
    let mut v856: u32 = v855 | v854;
    let mut v857: u32 = v856 << 1 as u64;
    let mut v858: u32 = v857 & 230358572u32;
    let mut v859: u32 = v856.wrapping_sub(v858);
    let mut v860: u32 = v859.wrapping_add(115179286u32);
    let mut v861: u64 = v860 as u64;
    (*s).v862 = (*s)
        .v6
        .wrapping_add(18446744073709551384 as u64);
    let mut v863: u64 = temari_payload_read_sized::<8>(ctx, (*s).v862);
    let mut v864: u32 = v863 as u32;
    let mut v865: u32 = v864 ^ 18332137u32;
    (*s).v866 = (*s)
        .v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v867: u64 = temari_payload_read_sized::<4>(ctx, (*s).v866);
    let mut v868: u32 = v867 as u32;
    let mut v869: u32 = v865 ^ v868;
    let mut v870: u32 = v869 ^ v860;
    (*s).v871 = (*s)
        .v6
        .wrapping_add(18446744073709550760 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v871, v861);
    let mut v873: u32 = v870.wrapping_mul(41509755u32);
    let mut v874: u32 = v870.wrapping_mul(83019510u32);
    let mut v875: u32 = v874 & 2677797626u32;
    let mut v876: u32 = v873.wrapping_sub(v875);
    let mut v877: u32 = v876.wrapping_add(1338898813u32);
    (*s).v878 = (*s)
        .v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v879: u64 = temari_payload_read_sized::<8>(ctx, (*s).v878);
    let mut v880: u32 = v879 as u32;
    let mut v881: u32 = v880 ^ 1850990899u32;
    let mut v882: u32 = v877 ^ 1338898813u32;
    let mut v883: u32 = v882 & v881;
    let mut v884: u32 = v883 << 1 as u64;
    let mut v885: u32 = v884 & 1182979482u32;
    let mut v886: u32 = v883.wrapping_sub(v885);
    let mut v887: u32 = (v877 as u64 >> 16 as u64)
        as u32;
    let mut v888: u32 = v887 ^ 2153307978u32;
    let mut v889: u32 = (v877 as u64 >> 15 as u64)
        as u32;
    let mut v890: u32 = v889 & 57072u32;
    let mut v891: u32 = v890 ^ 4294926703u32;
    let mut v892: u32 = v882.wrapping_add(2141679482u32);
    let mut v893: u32 = v892.wrapping_add(v888);
    let mut v894: u32 = v893.wrapping_add(v891);
    let mut v895: u32 = v894 << 1 as u64;
    let mut v896: u32 = v895 & 2589008522u32;
    let mut v897: u32 = v894.wrapping_sub(v896);
    let mut v898: u32 = v886 << 1 as u64;
    let mut v899: u32 = v898.wrapping_add(1182979482u32);
    let mut v900: u32 = v899 ^ 2672798020u32;
    let mut v901: u32 = v877 ^ v880;
    let mut v902: u32 = v901 ^ 564009038u32;
    let mut v903: u32 = v899 << 1 as u64;
    let mut v904: u32 = v903 & 3013278140u32;
    let mut v905: u32 = v904 ^ 2164304180u32;
    let mut v906: u32 = v902.wrapping_add(640844578u32);
    let mut v907: u32 = v906.wrapping_add(v900);
    let mut v908: u32 = v907.wrapping_add(v905);
    let mut v909: u32 = v908 ^ 3992975871u32;
    let mut v910: u32 = v877 ^ 2956068482u32;
    let mut v911: u32 = v909.wrapping_add(v910);
    let mut v912: u32 = v908 << 1 as u64;
    let mut v913: u32 = v912 & 3690984446u32;
    let mut v914: u32 = v911.wrapping_add(v913);
    let mut v915: u32 = v914 << 1 as u64;
    let mut v916: u32 = v915.wrapping_add(603982852u32);
    let mut v917: u32 = v916 & 3701981798u32;
    let mut v918: u32 = v914.wrapping_sub(v917);
    let mut v919: u64 = v918 as u64;
    (*s).v920 = (*s)
        .v6
        .wrapping_add(18446744073709551536 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v920, v919);
    let mut v922: u32 = v768.wrapping_add(728023084u32);
    let mut v923: u64 = v922 as u64;
    let mut v924: u32 = v897.wrapping_add(1294504261u32);
    (*s).v925 = (*s)
        .v6
        .wrapping_add(18446744073709550648 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v925, v923);
    let mut v927: u32 = (v924 as u64 >> 8 as u64)
        as u32;
    let mut v928: u32 = v924 ^ v927;
    let mut v929: u32 = v928 ^ v922;
    let mut v930: u32 = v929 ^ 1270400706u32;
    let mut v931: u32 = v930.wrapping_mul(944604979u32);
    let mut v932: u32 = v931 ^ 2142174715u32;
    let mut v933: u32 = v930.wrapping_mul(1889209958u32);
    let mut v934: u32 = v933 & 4284349430u32;
    let mut v935: u32 = v932.wrapping_add(v934);
    let mut v936: u32 = v935.wrapping_add(2152792581u32);
    let mut v937: u32 = (v936 as u64 >> 16 as u64)
        as u32;
    let mut v938: u32 = v937 ^ 184491997u32;
    let mut v939: u32 = v938.wrapping_add(v935);
    let mut v940: u32 = (v936 as u64 >> 15 as u64)
        as u32;
    let mut v941: u32 = v940 & 16314u32;
    let mut v942: u32 = v939.wrapping_add(v941);
    let mut v943: u32 = v942 << 1 as u64;
    let mut v944: u32 = v943.wrapping_add(3936601168u32);
    let mut v945: u32 = v944 & 2732355232u32;
    let mut v946: u32 = v942.wrapping_sub(v945);
    let mut v947: u32 = v946.wrapping_add(3334478200u32);
    let mut v948: u32 = (v947 as u64 >> 8 as u64)
        as u32;
    let mut v949: u64 = temari_payload_read_sized::<4>(ctx, (*s).v710);
    let mut v950: u32 = v949 as u32;
    let mut v951: u32 = v950 ^ 115179286u32;
    let mut v952: u64 = v951 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v878, v952);
    let mut v954: u32 = v947 ^ v948;
    let mut v955: u32 = v954 ^ 1363106151u32;
    let mut v956: u32 = v955.wrapping_add(v951);
    let mut v957: u32 = v956 ^ 786161653u32;
    let mut v958: u32 = v956 << 1 as u64;
    let mut v959: u32 = v958 & 1572323306u32;
    let mut v960: u32 = v959.wrapping_add(v957);
    let mut v961: u32 = v960.wrapping_mul(3619756859u32);
    let mut v962: u32 = v961.wrapping_add(1744800649u32);
    let mut v963: u32 = (v962 as u64 >> 16 as u64)
        as u32;
    let mut v964: u32 = v963 ^ 2281998980u32;
    let mut v965: u32 = v964.wrapping_add(v961);
    let mut v966: u32 = (v962 as u64 >> 15 as u64)
        as u32;
    let mut v967: u32 = v966 & 60150u32;
    let mut v968: u32 = v965.wrapping_sub(v967);
    (*s).v969 = (*s)
        .v6
        .wrapping_add(18446744073709550640 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v969, v814);
    let mut v971: u32 = v813 ^ 234028165u32;
    let mut v972: u64 = v971 as u64;
    (*s).v973 = (*s)
        .v6
        .wrapping_add(18446744073709550960 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v973, v972);
    let mut v975: u32 = v968.wrapping_add(3757768965u32);
    let mut v976: u32 = (v975 as u64 >> 8 as u64)
        as u32;
    let mut v977: u32 = v976 ^ 4090477587u32;
    let mut v978: u32 = (v975 as u64 >> 7 as u64)
        as u32;
    let mut v979: u32 = v978 & 27228198u32;
    let mut v980: u32 = v971.wrapping_add(3962258674u32);
    let mut v981: u32 = v980.wrapping_add(v968);
    let mut v982: u32 = v981.wrapping_add(v977);
    let mut v983: u32 = v982.wrapping_add(v979);
    let mut v984: u32 = v983 ^ 1863306143u32;
    let mut v985: u32 = v983 << 1 as u64;
    let mut v986: u32 = v985 & 3726612286u32;
    let mut v987: u32 = v986.wrapping_add(v984);
    let mut v988: u32 = v987.wrapping_mul(3240220049u32);
    let mut v989: u32 = v987.wrapping_mul(2185472802u32);
    let mut v990: u32 = v989.wrapping_add(2856763362u32);
    let mut v991: u32 = v990 & 3584675136u32;
    let mut v992: u32 = v988.wrapping_sub(v991);
    let mut v993: u32 = v992.wrapping_add(1073235601u32);
    let mut v994: u32 = (v993 as u64 >> 16 as u64)
        as u32;
    let mut v995: u32 = v994 ^ v993;
    let mut v996: u32 = (v995 as u64 >> 8 as u64)
        as u32;
    let mut v997: u32 = v996 ^ 1872309079u32;
    let mut v998: u32 = v995 ^ 1792314484u32;
    let mut v999: u32 = (v995 as u64 >> 7 as u64)
        as u32;
    let mut v1000: u32 = v999 & 31981494u32;
    let mut v1001: u32 = v1000 ^ 12953872u32;
    let mut v1002: u32 = v998.wrapping_add(2416705573u32);
    let mut v1003: u32 = v1002.wrapping_add(v997);
    let mut v1004: u32 = v1003.wrapping_add(v1001);
    let mut v1005: u32 = v1004 << 1 as u64;
    let mut v1006: u32 = v1005 & 960834880u32;
    let mut v1007: u32 = v1004.wrapping_sub(v1006);
    let mut v1008: u32 = v1007.wrapping_add(480417440u32);
    let mut v1009: u64 = v1008 as u64;
    (*s).v1010 = (*s)
        .v6
        .wrapping_add(18446744073709551424 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v1009);
    let mut v1012: u32 = v1008 ^ 480417440u32;
    (*s).v1013 = (*s)
        .v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v1014: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1013);
    let mut v1015: u32 = v1014 as u32;
    let mut v1016: u32 = v1015 ^ 1889807918u32;
    let mut v1017: u32 = v1012 & v1016;
    let mut v1018: u32 = v1017 << 1 as u64;
    let mut v1019: u32 = v1018 & 2050674830u32;
    let mut v1020: u32 = v1017.wrapping_sub(v1019);
    let mut v1021: u32 = v1012.wrapping_add(v1016);
    let mut v1022: u32 = v1021 ^ 2612780863u32;
    let mut v1023: u32 = v1021 << 1 as u64;
    let mut v1024: u32 = v1023 & 930594430u32;
    let mut v1025: u32 = v1024.wrapping_add(v1022);
    let mut v1026: u32 = v1020 << 1 as u64;
    let mut v1027: u32 = v1026.wrapping_add(4198158478u32);
    let mut v1028: u32 = v1027 ^ 96808816u32;
    let mut v1029: u32 = v1028.wrapping_add(2u32);
    let mut v1030: u32 = v1029 ^ 2138991847u32;
    let mut v1031: u32 = v1025.wrapping_add(v1030);
    let mut v1032: u32 = v1029 << 1 as u64;
    let mut v1033: u32 = v1032 & 4277983692u32;
    let mut v1034: u32 = v1031.wrapping_add(v1033);
    let mut v1035: u32 = v1034 << 1 as u64;
    let mut v1036: u32 = v1035.wrapping_add(160130996u32);
    let mut v1037: u32 = v1036 & 999665678u32;
    (*s).v1038 = (*s)
        .v6
        .wrapping_add(18446744073709551264 as u64);
    let mut v1039: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1038);
    (*s).v1040 = (*s)
        .v6
        .wrapping_add(18446744073709551400 as u64);
    let mut v1041: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1040);
    let mut v1042: u64 = v1041 ^ v1039;
    let mut v1043: u32 = v1042 as u32;
    let mut v1044: u32 = v860 ^ v1043;
    let mut v1045: u32 = v1044 ^ 1988888105u32;
    let mut v1046: u64 = v1045 as u64;
    let mut v1047: u64 = v1046 << 1 as u64;
    let mut v1048: u64 = v1047 & (6408878960 as u64);
    let mut v1049: u64 = v1046
        ^ (8898264022437060024 as u64);
    let mut v1050: u64 = v1048.wrapping_add(v1049);
    let mut v1051: u64 = v1050
        .wrapping_mul(41509755 as u64);
    let mut v1052: u64 = v1051
        .wrapping_add(4901407895194325144 as u64);
    let mut v1053: u64 = v1052 >> 16 as u64;
    let mut v1054: u64 = v1052 >> 15 as u64;
    let mut v1055: u64 = v1054 & (8678 as u64);
    let mut v1056: u64 = v1053.wrapping_sub(v1055);
    let mut v1057: u32 = v1056 as u32;
    let mut v1058: u32 = v1057.wrapping_add(37107u32);
    let mut v1059: u32 = v1058 & 65535u32;
    let mut v1060: u32 = v1059 ^ 3523531410u32;
    let mut v1061: u32 = v1051 as u32;
    let mut v1062: u32 = v1060.wrapping_add(v1061);
    let mut v1063: u32 = v1057 << 1 as u64;
    let mut v1064: u32 = v1063.wrapping_add(74214u32);
    let mut v1065: u32 = v1064 & 97084u32;
    let mut v1066: u32 = v1065 ^ 4294893275u32;
    let mut v1067: u32 = v1062.wrapping_add(v1066);
    let mut v1068: u32 = v1067 << 1 as u64;
    let mut v1069: u32 = v1068.wrapping_add(1957436528u32);
    let mut v1070: u32 = v1069 & 1148372838u32;
    let mut v1071: u32 = v1067.wrapping_sub(v1070);
    let mut v1072: u32 = v1067.wrapping_add(978718264u32);
    let mut v1073: u32 = (v1072 as u64 >> 8 as u64)
        as u32;
    let mut v1074: u32 = (v1072 as u64 >> 7 as u64)
        as u32;
    let mut v1075: u32 = v1074 & 10002010u32;
    let mut v1076: u32 = v1073.wrapping_add(5001005u32);
    let mut v1077: u32 = v1076.wrapping_sub(v1075);
    let mut v1078: u32 = v1077 & 16777215u32;
    let mut v1079: u32 = v1078 ^ 6292574u32;
    let mut v1080: u32 = v1079 << 1 as u64;
    let mut v1081: u32 = v1080 & 26133658u32;
    let mut v1082: u32 = v1079.wrapping_add(113730125u32);
    let mut v1083: u32 = v1082.wrapping_sub(v1081);
    let mut v1084: u32 = v1083 ^ 331817262u32;
    let mut v1085: u32 = v1084 << 1 as u64;
    let mut v1086: u32 = v1085 & 793232402u32;
    let mut v1087: u32 = v1084.wrapping_add(1470358025u32);
    let mut v1088: u32 = v1087.wrapping_sub(v1086);
    let mut v1089: u32 = v1071.wrapping_add(1552904683u32);
    let mut v1090: u64 = v1089 as u64;
    (*s).v1091 = (*s)
        .v6
        .wrapping_add(18446744073709551000 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1091, v1090);
    let mut v1093: u32 = v1089 ^ v1088;
    let mut v1094: u32 = v1093 ^ v922;
    let mut v1095: u32 = v1094 ^ 1718351548u32;
    let mut v1096: u32 = v1095.wrapping_mul(944604979u32);
    let mut v1097: u32 = v1095.wrapping_mul(1889209958u32);
    let mut v1098: u32 = v1097 & 3906509768u32;
    let mut v1099: u32 = v1096.wrapping_sub(v1098);
    (*s).v1100 = v1099.wrapping_add(1953254884u32);
    let mut v1101: u32 = v1096 ^ 2002779866u32;
    let mut v1102: u32 = v1097 & 4005559732u32;
    let mut v1103: u32 = v1101.wrapping_add(v1102);
    let mut v1104: u32 = v1103.wrapping_add(2292187430u32);
    let mut v1105: u32 = (v1104 as u64 >> 16 as u64)
        as u32;
    let mut v1106: u32 = v1105 ^ 2931818415u32;
    let mut v1107: u32 = v1106.wrapping_add(v1103);
    let mut v1108: u32 = (v1104 as u64 >> 15 as u64)
        as u32;
    let mut v1109: u32 = v1108 & 130910u32;
    let mut v1110: u32 = v1107.wrapping_add(v1109);
    let mut v1111: u32 = v1110 << 1 as u64;
    let mut v1112: u32 = v1111.wrapping_add(868221678u32);
    let mut v1113: u32 = v1112 & 883670692u32;
    let mut v1114: u32 = v1110.wrapping_sub(v1113);
    let mut v1115: u32 = v1114.wrapping_add(4097171657u32);
    let mut v1116: u32 = (v1115 as u64 >> 8 as u64)
        as u32;
    let mut v1117: u32 = v1115 ^ v1116;
    let mut v1118: u32 = v1117 ^ 441420429u32;
    let mut v1119: u64 = temari_payload_read_sized::<4>(ctx, (*s).v878);
    let mut v1120: u32 = v1119 as u32;
    let mut v1121: u32 = v1118.wrapping_add(v1120);
    let mut v1122: u32 = v1121 ^ 4155276123u32;
    let mut v1123: u32 = v1121 << 1 as u64;
    let mut v1124: u32 = v1123 & 4015584950u32;
    let mut v1125: u32 = v1124.wrapping_add(v1122);
    let mut v1126: u32 = v1125.wrapping_mul(3619756859u32);
    let mut v1127: u32 = v1125.wrapping_mul(797062774u32);
    let mut v1128: u32 = v1127.wrapping_add(457437710u32);
    let mut v1129: u32 = v1128 & 2105364490u32;
    let mut v1130: u32 = v1126.wrapping_sub(v1129);
    let mut v1131: u32 = v1130.wrapping_add(2355142924u32);
    let mut v1132: u32 = (v1131 as u64 >> 16 as u64)
        as u32;
    let mut v1133: u32 = v1132 ^ 2156477982u32;
    let mut v1134: u32 = (v1131 as u64 >> 15 as u64)
        as u32;
    let mut v1135: u32 = v1134 & 130750u32;
    let mut v1136: u32 = v1135 ^ 4294935491u32;
    let mut v1137: u32 = v1131 ^ 1052682245u32;
    let mut v1138: u32 = v1137.wrapping_add(2138505057u32);
    let mut v1139: u32 = v1138.wrapping_add(v1133);
    let mut v1140: u32 = v1139.wrapping_add(v1136);
    let mut v1141: u32 = v1140 << 1 as u64;
    let mut v1142: u32 = v1141 & 2795117310u32;
    let mut v1143: u32 = v1140.wrapping_sub(v1142);
    let mut v1144: u32 = v1131 << 1 as u64;
    let mut v1145: u32 = v1144 & 246u32;
    let mut v1146: u32 = v1145 ^ 2u32;
    let mut v1147: u32 = v1131 ^ 254u32;
    let mut v1148: u32 = v1146.wrapping_add(v1147);
    let mut v1149: u32 = v1148 << 1 as u64;
    let mut v1150: u32 = v1149.wrapping_add(266u32);
    let mut v1151: u32 = v1150 & 256u32;
    let mut v1152: u32 = v1151.wrapping_add(v1137);
    let mut v1153: u32 = v1152 << 1 as u64;
    let mut v1154: u32 = v1153.wrapping_add(2147483392u32);
    let mut v1155: u32 = v1154 & 1903488520u32;
    let mut v1156: u32 = v1143.wrapping_add(1397558655u32);
    (*s).v1157 = (*s)
        .v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v1158: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1157);
    let mut v1159: u32 = v1158 as u32;
    let mut v1160: u32 = v1159 ^ 605590033u32;
    let mut v1161: u32 = v1156 ^ 2897408640u32;
    let mut v1162: u32 = v1161.wrapping_add(v1160);
    let mut v1163: u32 = v1162 << 1 as u64;
    let mut v1164: u32 = v1163.wrapping_add(2u32);
    let mut v1165: u32 = v1164 & 3688965714u32;
    let mut v1166: u32 = v1162.wrapping_add(1844482858u32);
    let mut v1167: u32 = v1166.wrapping_sub(v1165);
    let mut v1168: u32 = (v1156 as u64 >> 8 as u64)
        as u32;
    let mut v1169: u32 = v1168 ^ 1789686507u32;
    let mut v1170: u32 = (v1156 as u64 >> 7 as u64)
        as u32;
    let mut v1171: u32 = v1170 & 33456076u32;
    let mut v1172: u32 = v1171 ^ 10885640u32;
    let mut v1173: u32 = v1156 ^ 1397558655u32;
    let mut v1174: u32 = v1173.wrapping_add(2499854362u32);
    let mut v1175: u32 = v1174.wrapping_add(v1169);
    let mut v1176: u32 = v1175.wrapping_add(v1172);
    let mut v1177: u64 = temari_payload_read_sized::<4>(ctx, (*s).v866);
    let mut v1178: u32 = v1177 as u32;
    let mut v1179: u32 = v1152.wrapping_add(951744132u32);
    let mut v1180: u32 = v1179.wrapping_sub(v1155);
    let mut v1181: u32 = v1167 ^ 1844482857u32;
    let mut v1182: u32 = v1181 & v1173;
    let mut v1183: u32 = v1182 << 1 as u64;
    let mut v1184: u32 = v1183 & 465013330u32;
    let mut v1185: u32 = v1182.wrapping_sub(v1184);
    let mut v1186: u32 = v1185 << 1 as u64;
    let mut v1187: u32 = v1186.wrapping_add(465013330u32);
    let mut v1188: u32 = v1187 ^ 2795133118u32;
    let mut v1189: u32 = v1156 ^ v1167;
    let mut v1190: u32 = v1189 ^ 1052614230u32;
    let mut v1191: u32 = v1185 << 2 as u64;
    let mut v1192: u32 = v1191.wrapping_add(930026660u32);
    let mut v1193: u32 = v1192 & 2052826584u32;
    let mut v1194: u32 = v1193 ^ 843777152u32;
    let mut v1195: u32 = v1190.wrapping_add(1121070356u32);
    let mut v1196: u32 = v1195.wrapping_add(v1188);
    let mut v1197: u32 = v1196.wrapping_add(v1194);
    let mut v1198: u32 = v1176 ^ 1811677116u32;
    let mut v1199: u64 = temari_payload_read_sized::<8>(ctx, (*s).v973);
    (*s).v1200 = v1199 as u32;
    let mut v1201: u32 = v1176 << 1 as u64;
    let mut v1202: u32 = v1201 & 3623354232u32;
    let mut v1203: u32 = (*s).v1200.wrapping_add(2483290180u32);
    let mut v1204: u32 = v1203.wrapping_add(v1198);
    let mut v1205: u32 = v1204.wrapping_add(v1202);
    let mut v1206: u32 = v1205 << 1 as u64;
    let mut v1207: u32 = v1206 & 2011479050u32;
    let mut v1208: u32 = v1205.wrapping_sub(v1207);
    let mut v1209: u32 = v1034.wrapping_add(43027425u32);
    let mut v1210: u32 = v1209.wrapping_sub(v1037);
    let mut v1211: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1010);
    let mut v1212: u32 = v1211 as u32;
    let mut v1213: u32 = v1208.wrapping_add(1005739525u32);
    let mut v1214: u32 = v1210 ^ v1212;
    let mut v1215: u32 = v1214 ^ 23613095u32;
    let mut v1216: u32 = v1213 ^ 3289227770u32;
    let mut v1217: u32 = v1215.wrapping_add(v1216);
    let mut v1218: u32 = v1217 << 1 as u64;
    let mut v1219: u32 = v1218.wrapping_add(2u32);
    let mut v1220: u32 = v1219 & 3157890384u32;
    let mut v1221: u32 = v1217.wrapping_add(1578945193u32);
    let mut v1222: u32 = v1221.wrapping_sub(v1220);
    let mut v1223: u32 = v1213 ^ 1005739525u32;
    let mut v1224: u32 = v1223.wrapping_mul(2185472802u32);
    let mut v1225: u32 = v1224 & 3993976106u32;
    let mut v1226: u32 = v1223.wrapping_mul(3240220049u32);
    let mut v1227: u32 = v1226.wrapping_sub(v1225);
    let mut v1228: u32 = v1227.wrapping_add(1996988053u32);
    let mut v1229: u32 = (v1228 as u64 >> 16 as u64)
        as u32;
    let mut v1230: u32 = v1229 ^ v1228;
    let mut v1231: u32 = v1222 ^ 1578945192u32;
    let mut v1232: u32 = v1231 & v1223;
    let mut v1233: u32 = v1232 << 1 as u64;
    let mut v1234: u32 = v1233 & 609607546u32;
    let mut v1235: u32 = v1232.wrapping_sub(v1234);
    let mut v1236: u32 = v1235 << 1 as u64;
    let mut v1237: u32 = v1236.wrapping_add(609607546u32);
    let mut v1238: u32 = v1237 ^ 4226687381u32;
    let mut v1239: u32 = v1213 ^ v1222;
    let mut v1240: u32 = v1239 ^ 1710134445u32;
    let mut v1241: u32 = v1235 << 2 as u64;
    let mut v1242: u32 = v1241.wrapping_add(1219215092u32);
    let mut v1243: u32 = v1242 & 3212312028u32;
    let mut v1244: u32 = v1243 ^ 136559828u32;
    let mut v1245: u32 = v1240.wrapping_add(541327633u32);
    let mut v1246: u32 = v1245.wrapping_add(v1238);
    let mut v1247: u32 = v1246.wrapping_add(v1244);
    let mut v1248: u32 = (v1230 as u64 >> 8 as u64)
        as u32;
    let mut v1249: u32 = v1248 ^ 7800809u32;
    let mut v1250: u32 = v1230 ^ 1997007250u32;
    let mut v1251: u32 = v1249 | v1250;
    let mut v1252: u32 = v1249.wrapping_add(v1250);
    let mut v1253: u32 = v1251 ^ 2283798548u32;
    let mut v1254: u32 = v1252 ^ 3095391614u32;
    let mut v1255: u32 = v1254.wrapping_add(v1253);
    let mut v1256: u32 = v1251 << 1 as u64;
    let mut v1257: u32 = v1251 ^ 2142158463u32;
    let mut v1258: u32 = v1255.wrapping_add(v1257);
    let mut v1259: u32 = v1252 << 1 as u64;
    let mut v1260: u32 = v1259 & 1895815932u32;
    let mut v1261: u32 = v1258.wrapping_add(v1260);
    let mut v1262: u32 = v1256 & 4022337494u32;
    let mut v1263: u32 = v1261.wrapping_sub(v1262);
    let mut v1264: u32 = v1256 & 4284316926u32;
    let mut v1265: u32 = v1263.wrapping_add(v1264);
    let mut v1266: u32 = v1265 << 1 as u64;
    let mut v1267: u32 = v1266.wrapping_add(2137171934u32);
    let mut v1268: u32 = v1267 & 3451464144u32;
    let mut v1269: u32 = v1265.wrapping_add(2794318039u32);
    let mut v1270: u32 = v1269.wrapping_sub(v1268);
    (*s).v1271 = (*s)
        .v6
        .wrapping_add(18446744073709550384 as u64);
    let mut v1272: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1271);
    let mut v1273: u32 = v1272 as u32;
    let mut v1274: u32 = v1273 << 1 as u64;
    let mut v1275: u64 = v1274 as u64;
    (*s).v1276 = (*s)
        .v6
        .wrapping_add(18446744073709550912 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1276, v1275);
    let mut v1278: u32 = v1274 & 2608627800u32;
    let mut v1279: u32 = v1273.wrapping_add(1304313900u32);
    let mut v1280: u32 = v1279.wrapping_sub(v1278);
    (*s).v1281 = (*s)
        .v6
        .wrapping_add(18446744073709550696 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1281, v1272);
    let mut v1283: u32 = v1280 ^ v1270;
    let mut v1284: u32 = v1283 ^ 727897284u32;
    let mut v1285: u64 = v1284 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1013, v1285);
    let mut v1287: u64 = v1285 << 1 as u64;
    let mut v1288: u64 = v1287 & (7914520286 as u64);
    (*s).v1289 = (*s)
        .v6
        .wrapping_add(18446744073709550848 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1289, v1288);
    let mut v1291: u32 = v1180 ^ v1178;
    let mut v1292: u32 = v1291 ^ v1131;
    let mut v1293: u32 = v1292 ^ 100982657u32;
    let mut v1294: u64 = v1293 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1010, v1294);
    let mut v1296: u64 = temari_payload_read_sized::<4>(ctx, (*s).v871);
    let mut v1297: u32 = v1296 as u32;
    let mut v1298: u32 = v865 ^ v1297;
    let mut v1299: u32 = v1298 ^ v1293;
    let mut v1300: u32 = v1299.wrapping_mul(41509755u32);
    let mut v1301: u32 = v1300 ^ 2120742012u32;
    let mut v1302: u32 = v1299.wrapping_mul(83019510u32);
    let mut v1303: u32 = v1302 & 4241484024u32;
    let mut v1304: u32 = v1301.wrapping_add(v1303);
    let mut v1305: u32 = v1304.wrapping_add(2174225284u32);
    let mut v1306: u32 = (v1305 as u64 >> 16 as u64)
        as u32;
    let mut v1307: u32 = v1306 ^ 1140974u32;
    let mut v1308: u32 = (v1305 as u64 >> 15 as u64)
        as u32;
    let mut v1309: u32 = v1308 & 77346u32;
    let mut v1310: u32 = v1304.wrapping_add(2173084310u32);
    let mut v1311: u32 = v1310.wrapping_add(v1307);
    let mut v1312: u32 = v1311.wrapping_sub(v1309);
    let mut v1313: u32 = v1312 << 1 as u64;
    let mut v1314: u32 = v1313 & 3258272518u32;
    let mut v1315: u32 = v1312.wrapping_sub(v1314);
    let mut v1316: u32 = v1315.wrapping_add(1629136259u32);
    let mut v1317: u32 = (v1316 as u64 >> 8 as u64)
        as u32;
    let mut v1318: u64 = temari_payload_read_sized::<8>(ctx, (*s).v925);
    let mut v1319: u32 = v1318 as u32;
    let mut v1320: u32 = v1317 ^ v1319;
    let mut v1321: u32 = v1320 ^ v1316;
    let mut v1322: u32 = v1321 ^ 1738981424u32;
    let mut v1323: u32 = v1322.wrapping_mul(944604979u32);
    let mut v1324: u32 = v1323 ^ 2097151979u32;
    let mut v1325: u32 = v1322.wrapping_mul(1889209958u32);
    let mut v1326: u32 = v1325 & 4194303958u32;
    let mut v1327: u32 = v1324.wrapping_add(v1326);
    let mut v1328: u32 = v1327.wrapping_add(2197815317u32);
    let mut v1329: u32 = (v1328 as u64 >> 16 as u64)
        as u32;
    let mut v1330: u32 = v1329 ^ 954071737u32;
    let mut v1331: u32 = v1330.wrapping_add(v1327);
    let mut v1332: u32 = (v1328 as u64 >> 15 as u64)
        as u32;
    let mut v1333: u32 = v1332 & 128370u32;
    let mut v1334: u32 = v1331.wrapping_add(v1333);
    let mut v1335: u32 = v1334 << 1 as u64;
    let mut v1336: u32 = v1335.wrapping_add(2487487160u32);
    let mut v1337: u32 = v1336 & 2694398514u32;
    (*s).v1338 = v1334.wrapping_sub(v1337);
    let mut v1339: u32 = v1247 ^ 4290129917u32;
    let mut v1340: u32 = v1247 << 1 as u64;
    let mut v1341: u32 = v1340 & 4285292538u32;
    let mut v1342: u32 = v1339.wrapping_add(2340459874u32);
    (*s).v1343 = v1342.wrapping_add(v1341);
    let mut v1344: u32 = (*s).v1343 << 1 as u64;
    let mut v1345: u32 = v1344.wrapping_add(3918689602u32);
    (*s).v1346 = v1345 & 3779615836u32;
    let mut v1347: u32 = v1121 ^ 4292856814u32;
    let mut v1348: u32 = v1123 & 4290746332u32;
    let mut v1349: u32 = v1348.wrapping_add(v1347);
    let mut v1350: u32 = v1349.wrapping_mul(3619756859u32);
    let mut v1351: u32 = v1350.wrapping_add(3430671910u32);
    let mut v1352: u32 = (v1351 as u64 >> 16 as u64)
        as u32;
    let mut v1353: u32 = v1352 ^ 2152988737u32;
    let mut v1354: u32 = v1353.wrapping_add(v1350);
    let mut v1355: u32 = (v1351 as u64 >> 15 as u64)
        as u32;
    let mut v1356: u32 = v1355 & 130940u32;
    let mut v1357: u32 = v1354.wrapping_sub(v1356);
    let mut v1358: u32 = v1357.wrapping_add(1277683173u32);
    let mut v1359: u32 = (v1358 as u64 >> 8 as u64)
        as u32;
    let mut v1360: u32 = v1359 ^ 3755449849u32;
    let mut v1361: u32 = (v1358 as u64 >> 7 as u64)
        as u32;
    let mut v1362: u32 = v1361 & 28261362u32;
    let mut v1363: u32 = (*s).v1200.wrapping_add(1817200620u32);
    let mut v1364: u32 = v1363.wrapping_add(v1357);
    let mut v1365: u32 = v1364.wrapping_add(v1360);
    let mut v1366: u32 = v1365.wrapping_add(v1362);
    let mut v1367: u32 = v1366 ^ 3323871223u32;
    let mut v1368: u32 = v1366 << 1 as u64;
    let mut v1369: u32 = v1368 & 2352775150u32;
    let mut v1370: u32 = v1369.wrapping_add(v1367);
    let mut v1371: u32 = v1370.wrapping_mul(3240220049u32);
    let mut v1372: u32 = v1370.wrapping_mul(37989154u32);
    let mut v1373: u32 = v1372.wrapping_add(261915698u32);
    let mut v1374: u32 = v1373 & 226876574u32;
    let mut v1375: u32 = v1371.wrapping_sub(v1374);
    let mut v1376: u32 = v1375.wrapping_add(781267048u32);
    let mut v1377: u32 = (v1376 as u64 >> 16 as u64)
        as u32;
    let mut v1378: u32 = v1377 ^ v1376;
    let mut v1379: u32 = (v1378 as u64 >> 8 as u64)
        as u32;
    let mut v1380: u32 = v1379 ^ 3623566740u32;
    let mut v1381: u32 = v1378 ^ 113436813u32;
    let mut v1382: u32 = (v1378 as u64 >> 7 as u64)
        as u32;
    let mut v1383: u32 = v1382 & 33292024u32;
    let mut v1384: u32 = v1383 ^ 623824u32;
    let mut v1385: u32 = v1381.wrapping_add(671219844u32);
    let mut v1386: u32 = v1385.wrapping_add(v1380);
    let mut v1387: u32 = v1386.wrapping_add(v1384);
    let mut v1388: u32 = v1197 ^ 4261410765u32;
    let mut v1389: u32 = v1387 ^ 2817916799u32;
    let mut v1390: u32 = v1387 << 1 as u64;
    let mut v1391: u32 = v1390 & 1340866302u32;
    let mut v1392: u32 = v1391.wrapping_add(v1389);
    let mut v1393: u32 = v1392.wrapping_add(2046488568u32);
    (*s).v1394 = v1392.wrapping_add(1477050497u32);
    let mut v1395: u32 = v1274 & 301820322u32;
    let mut v1396: u32 = v1273.wrapping_add(150910161u32);
    (*s).v1397 = v1396.wrapping_sub(v1395);
    let mut v1398: u32 = v1197 << 1 as u64;
    let mut v1399: u32 = v1398 & 4227854234u32;
    let mut v1400: u32 = v1392.wrapping_add(1992272895u32);
    let mut v1401: u32 = v1400.wrapping_add(v1393);
    let mut v1402: u32 = v1401.wrapping_add(v1388);
    let mut v1403: u32 = v1393 << 1 as u64;
    let mut v1404: u32 = v1402.wrapping_sub(v1403);
    let mut v1405: u32 = v1404.wrapping_add(v1399);
    let mut v1406: u32 = v1405 << 1 as u64;
    let mut v1407: u32 = v1406.wrapping_add(175544408u32);
    let mut v1408: u32 = v1407 & 1211180066u32;
    let mut v1409: u32 = v1405.wrapping_sub(v1408);
    let mut v1410: u64 = v1409 as u64;
    (*s).v1411 = (*s)
        .v6
        .wrapping_add(18446744073709550624 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1411, v1410);
    let mut v1413: u32 = v1316 | 3677777551u32;
    let mut v1414: u32 = v1413 ^ 2126207734u32;
    let mut v1415: u32 = v1316 ^ 1171469555u32;
    let mut v1416: u32 = v1415.wrapping_add(1u32);
    let mut v1417: u32 = v1416 ^ 752865279u32;
    let mut v1418: u32 = v1416 << 1 as u64;
    let mut v1419: u32 = v1418 & 1505730558u32;
    let mut v1420: u32 = v1413 << 1 as u64;
    let mut v1421: u32 = v1420 & 3177691116u32;
    let mut v1422: u32 = v1421 ^ 66048u32;
    let mut v1423: u32 = v1414.wrapping_add(1953256459u32);
    let mut v1424: u32 = v1423.wrapping_add(v1417);
    let mut v1425: u32 = v1424.wrapping_add(v1419);
    let mut v1426: u32 = v1425.wrapping_add(v1422);
    (*s).v1427 = (*s)
        .v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v1428: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1427);
    let mut v1429: u32 = v1428 as u32;
    let mut v1430: u32 = v1429 ^ 605590033u32;
    let mut v1431: u32 = v1316 ^ 1629136259u32;
    let mut v1432: u32 = v1431.wrapping_add(v1430);
    (*s).v1433 = v1426 | v1431;
    (*s).v1434 = v1432 ^ 4290213375u32;
    let mut v1435: u32 = v1432 << 1 as u64;
    (*s).v1436 = v1435 & 4285459454u32;
    (*s).v1437 = (*s).v1433 ^ 3053488128u32;
    return 1 as u32;
}

