#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_3fce92_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_3fce92_chunk_0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3fce92_state,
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
    let mut v14: u64 = *(*s).v13;
    (*s).v15 = ((*s).p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *(*s).v15;
    (*s).v17 = ((*s).p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v18 = ((*s).p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *(*s).v18;
    (*s).v20 = ((*s).p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v21 = ((*s).p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549856 as u64);
    temari_payload_write_sized::<8>(ctx, v22, v16);
    let mut v24: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550064 as u64);
    temari_payload_write_sized::<8>(ctx, v24, v19);
    (*s).v26 = (*s)
        .v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v28: u64 = v27.wrapping_add(10 as u64);
    let mut v29: u64 = temari_payload_read_sized::<1>(ctx, v28);
    let mut v30: u64 = v29 & (255 as u64);
    let mut v31: u64 = v30 ^ (178 as u64);
    let mut v32: u64 = v14 << 32 as u64;
    let mut v33: u64 = v32
        .wrapping_add(18446701124036591616 as u64);
    (*s).v34 = (*s).p1.wrapping_add(6880032 as u64);
    let mut v35: u64 = (v33 as i64 >> 29 as u64)
        as u64;
    let mut v36: u64 = v35.wrapping_add((*s).v34);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v27.wrapping_add(8 as u64);
    let mut v39: u64 = temari_payload_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v39 & (255 as u64);
    let mut v41: u64 = v40 ^ (94 as u64);
    let mut v42: u64 = v32
        .wrapping_add(18446700123309211648 as u64);
    let mut v43: u64 = (v42 as i64 >> 29 as u64)
        as u64;
    let mut v44: u64 = v43.wrapping_add((*s).v34);
    let mut v45: u64 = temari_payload_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(18446744073200742734 as u64);
    let mut v47: u64 = v46.wrapping_add(v41);
    let mut v48: u64 = temari_payload_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 >> 4 as u64;
    let mut v50: u64 = v49 & (4 as u64);
    let mut v51: u64 = v27.wrapping_add(13 as u64);
    let mut v52: u64 = temari_payload_read_sized::<1>(ctx, v51);
    let mut v53: u64 = v52 & (255 as u64);
    let mut v54: u64 = v37
        .wrapping_add(18446744072220461861 as u64);
    let mut v55: u64 = v54.wrapping_add(v31);
    let mut v56: u64 = temari_payload_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v56 ^ v29;
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = v58 & 255u32;
    let mut v60: u32 = v59 ^ 13u32;
    let mut v61: u32 = v60 << 1 as u64;
    let mut v62: u32 = v61 & 48u32;
    let mut v63: u32 = v60.wrapping_sub(v62);
    let mut v64: u32 = v63 << 8 as u64;
    let mut v65: u32 = v64.wrapping_add(2857441280u32);
    let mut v66: u32 = v65 ^ 2857441280u32;
    let mut v67: u32 = v66 << 1 as u64;
    let mut v68: u32 = v67 & 1592741376u32;
    let mut v69: u32 = v66.wrapping_add(1870112515u32);
    let mut v70: u32 = v69.wrapping_sub(v68);
    let mut v71: u64 = v53 ^ (226 as u64);
    let mut v72: u64 = v50 ^ v48;
    let mut v73: u32 = v72 as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v74 ^ 125u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 56u32;
    let mut v78: u32 = v75.wrapping_sub(v77);
    let mut v79: u32 = v78 << 24 as u64;
    let mut v80: u32 = v79.wrapping_add(469762048u32);
    let mut v81: u32 = v80 ^ 469762048u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 1879048192u32;
    let mut v84: u32 = v81.wrapping_add(946748180u32);
    let mut v85: u32 = v84.wrapping_sub(v83);
    let mut v86: u64 = v27.wrapping_add(3 as u64);
    let mut v87: u64 = temari_payload_read_sized::<1>(ctx, v86);
    let mut v88: u64 = v87 & (255 as u64);
    let mut v89: u64 = v88 ^ (196 as u64);
    let mut v90: u64 = v32
        .wrapping_add(18446702738944294912 as u64);
    let mut v91: u64 = (v90 as i64 >> 29 as u64)
        as u64;
    let mut v92: u64 = v91.wrapping_add((*s).v34);
    let mut v93: u64 = temari_payload_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v93
        .wrapping_add(18446744071578649517 as u64);
    let mut v95: u64 = v94.wrapping_add(v89);
    let mut v96: u64 = temari_payload_read_sized::<1>(ctx, v95);
    (*s).v97 = (*s)
        .v6
        .wrapping_add(18446744073709550472 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v97, v93);
    let mut v99: u32 = v70 ^ 1870112515u32;
    let mut v100: u32 = v85 ^ 946748180u32;
    let mut v101: u32 = v100 | v99;
    let mut v102: u32 = v101 << 1 as u64;
    let mut v103: u32 = v102 & 2612638556u32;
    let mut v104: u32 = v101.wrapping_add(1306319278u32);
    let mut v105: u32 = v104.wrapping_sub(v103);
    (*s).v106 = (*s)
        .v6
        .wrapping_add(18446744073709550496 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v106, v37);
    let mut v108: u64 = v71.wrapping_add(v54);
    let mut v109: u64 = temari_payload_read_sized::<1>(ctx, v108);
    let mut v110: u64 = v109 ^ v52;
    let mut v111: u32 = v110 as u32;
    let mut v112: u32 = v111 & 255u32;
    let mut v113: u32 = v112 ^ 223u32;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 38u32;
    let mut v116: u32 = v113.wrapping_sub(v115);
    let mut v117: u32 = v116 << 16 as u64;
    let mut v118: u32 = v117.wrapping_add(420675584u32);
    let mut v119: u32 = v118 ^ 420675584u32;
    let mut v120: u32 = v119 << 1 as u64;
    let mut v121: u32 = v120 & 136577024u32;
    let mut v122: u32 = v119.wrapping_add(1142073613u32);
    let mut v123: u32 = v122.wrapping_sub(v121);
    let mut v124: u64 = v27
        .wrapping_add(12 as u64);
    let mut v125: u64 = temari_payload_read_sized::<1>(ctx, v124);
    let mut v126: u64 = v125 & (255 as u64);
    let mut v127: u64 = v126 ^ (236 as u64);
    let mut v128: u64 = v27.wrapping_add(1 as u64);
    let mut v129: u64 = temari_payload_read_sized::<1>(ctx, v128);
    let mut v130: u64 = v129 & (255 as u64);
    let mut v131: u64 = v127.wrapping_add(v54);
    let mut v132: u64 = temari_payload_read_sized::<1>(ctx, v131);
    let mut v133: u64 = v132 ^ v125;
    let mut v134: u32 = v133 as u32;
    let mut v135: u32 = v134 & 255u32;
    let mut v136: u32 = v135 ^ 233u32;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 92u32;
    let mut v139: u32 = v136.wrapping_sub(v138);
    let mut v140: u32 = v139 << 24 as u64;
    let mut v141: u32 = v140.wrapping_add(771751936u32);
    let mut v142: u32 = v141 ^ 771751936u32;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 1509949440u32;
    let mut v145: u32 = v142.wrapping_add(768727521u32);
    let mut v146: u32 = v145.wrapping_sub(v144);
    let mut v147: u64 = v130 ^ (239 as u64);
    let mut v148: u32 = v146 ^ 768727521u32;
    let mut v149: u32 = v123 ^ 1142073613u32;
    let mut v150: u32 = v148 | v149;
    let mut v151: u32 = v150 << 1 as u64;
    let mut v152: u32 = v151 & 1540721310u32;
    let mut v153: u32 = v150.wrapping_add(770360655u32);
    let mut v154: u32 = v153.wrapping_sub(v152);
    let mut v155: u64 = v27.wrapping_add(6 as u64);
    let mut v156: u64 = temari_payload_read_sized::<1>(ctx, v155);
    let mut v157: u64 = v156 & (255 as u64);
    let mut v158: u64 = v147.wrapping_add(v46);
    let mut v159: u64 = temari_payload_read_sized::<1>(ctx, v158);
    let mut v160: u64 = (*s)
        .v6
        .wrapping_add(18446744073709531048 as u64);
    let mut v161: u64 = temari_payload_read_sized::<8>(ctx, v160);
    let mut v162: u64 = v161
        .wrapping_add(14 as u64);
    let mut v163: u64 = temari_payload_read_sized::<1>(ctx, v162);
    let mut v164: u64 = v163 & (255 as u64);
    (*s).v165 = (*s)
        .v6
        .wrapping_add(18446744073709551392 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v165, v164);
    let mut v167: u64 = v159 >> 4 as u64;
    let mut v168: u64 = v167 & (4 as u64);
    let mut v169: u64 = v168 ^ v159;
    let mut v170: u64 = v169 & (255 as u64);
    let mut v171: u64 = v169 << 1 as u64;
    let mut v172: u64 = v171 & (190 as u64);
    let mut v173: u64 = v170.wrapping_sub(v172);
    let mut v174: u32 = v173 as u32;
    let mut v175: u32 = v174 << 16 as u64;
    let mut v176: u32 = v175.wrapping_add(459210752u32);
    let mut v177: u32 = v176 ^ 459210752u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 1685585920u32;
    let mut v180: u32 = v177.wrapping_add(842809098u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u32 = v96 as u32;
    let mut v183: u32 = v182.wrapping_add(30u32);
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 306u32;
    let mut v187: u32 = v184.wrapping_add(111211929u32);
    let mut v188: u32 = v187.wrapping_sub(v186);
    let mut v189: u32 = v181 ^ 842809098u32;
    let mut v190: u32 = v188 ^ 111211929u32;
    let mut v191: u32 = v189 | v190;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 1168188206u32;
    let mut v194: u32 = v191.wrapping_add(1657835927u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u64 = v157 ^ (102 as u64);
    let mut v197: u64 = v32
        .wrapping_add(18446702545670766592 as u64);
    let mut v198: u64 = (v197 as i64 >> 29 as u64)
        as u64;
    let mut v199: u64 = v198.wrapping_add((*s).v34);
    let mut v200: u64 = temari_payload_read_sized::<8>(ctx, v199);
    let mut v201: u64 = v164 ^ (52 as u64);
    let mut v202: u64 = v200
        .wrapping_add(18446744072238024218 as u64);
    let mut v203: u64 = v202.wrapping_add(v196);
    let mut v204: u64 = temari_payload_read_sized::<1>(ctx, v203);
    (*s).v205 = (*s)
        .v6
        .wrapping_add(18446744073709550560 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v205, v200);
    let mut v207: u64 = v201.wrapping_add(v94);
    let mut v208: u64 = temari_payload_read_sized::<1>(ctx, v207);
    let mut v209: u64 = v204 << 1 as u64;
    let mut v210: u64 = v209
        .wrapping_add(2 as u64);
    let mut v211: u64 = v210 & (36 as u64);
    let mut v212: u64 = v204.wrapping_sub(v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213.wrapping_add(147u32);
    let mut v215: u32 = v214 & 255u32;
    let mut v216: u32 = v215 ^ 13u32;
    let mut v217: u32 = v215 << 1 as u64;
    let mut v218: u32 = v217 & 452u32;
    let mut v219: u32 = v216.wrapping_sub(v218);
    let mut v220: u32 = v219 << 8 as u64;
    let mut v221: u32 = v220.wrapping_add(639754752u32);
    let mut v222: u32 = v221 ^ 639754752u32;
    let mut v223: u32 = v222 << 1 as u64;
    let mut v224: u32 = v223 & 2019193344u32;
    let mut v225: u32 = v222.wrapping_add(2083338591u32);
    let mut v226: u32 = v225.wrapping_sub(v224);
    let mut v227: u64 = v208 << 1 as u64;
    let mut v228: u64 = v227
        .wrapping_add(60 as u64);
    let mut v229: u64 = v228 & (210 as u64);
    let mut v230: u64 = v208.wrapping_sub(v229);
    let mut v231: u64 = v230
        .wrapping_add(135 as u64);
    let mut v232: u32 = v231 as u32;
    let mut v233: u32 = v232 & 255u32;
    let mut v234: u32 = v233 ^ 183u32;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 108u32;
    let mut v237: u32 = v234.wrapping_sub(v236);
    let mut v238: u32 = v237 << 8 as u64;
    let mut v239: u32 = v238.wrapping_add(182334976u32);
    let mut v240: u32 = v239 ^ 182334976u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 1423459840u32;
    let mut v243: u32 = v240.wrapping_add(1785471855u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u32 = v154 ^ 770360655u32;
    let mut v246: u32 = v244 ^ 1785471855u32;
    let mut v247: u32 = v246 | v245;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 236281088u32;
    let mut v250: u32 = v247.wrapping_add(118140544u32);
    let mut v251: u32 = v250.wrapping_sub(v249);
    let mut v252: u64 = temari_payload_read_sized::<1>(ctx, v161);
    let mut v253: u64 = v252 & (255 as u64);
    (*s).v254 = (*s)
        .v6
        .wrapping_add(18446744073709551280 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v254, v253);
    let mut v256: u64 = v253 ^ (56 as u64);
    let mut v257: u64 = v256.wrapping_add(v46);
    let mut v258: u64 = temari_payload_read_sized::<1>(ctx, v257);
    let mut v259: u64 = v161
        .wrapping_add(11 as u64);
    let mut v260: u64 = temari_payload_read_sized::<1>(ctx, v259);
    let mut v261: u64 = v260 & (255 as u64);
    (*s).v262 = (*s)
        .v6
        .wrapping_add(18446744073709551520 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v262, v261);
    let mut v264: u64 = v261 ^ (67 as u64);
    let mut v265: u64 = v264.wrapping_add(v202);
    let mut v266: u64 = temari_payload_read_sized::<1>(ctx, v265);
    let mut v267: u32 = v266 as u32;
    let mut v268: u32 = v267.wrapping_add(129u32);
    let mut v269: u32 = v268 & 255u32;
    let mut v270: u32 = v268 << 1 as u64;
    let mut v271: u32 = v270 & 184u32;
    let mut v272: u32 = v269.wrapping_add(1536447324u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u32 = v105 ^ 1306319278u32;
    let mut v275: u32 = v273 ^ 1536447324u32;
    let mut v276: u32 = v275 | v274;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 27217326u32;
    let mut v279: u32 = v276.wrapping_add(13608663u32);
    let mut v280: u32 = v279.wrapping_sub(v278);
    let mut v281: u64 = v280 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v26, v281);
    let mut v283: u64 = v258 >> 4 as u64;
    let mut v284: u64 = v283 & (4 as u64);
    let mut v285: u64 = v284 ^ v258;
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = v286 & 255u32;
    let mut v288: u32 = v287 ^ 228u32;
    let mut v289: u32 = v288 << 1 as u64;
    let mut v290: u32 = v289 & 8u32;
    let mut v291: u32 = v288.wrapping_sub(v290);
    let mut v292: u32 = v291 << 24 as u64;
    let mut v293: u32 = v292.wrapping_add(2214592512u32);
    let mut v294: u32 = v293 ^ 2214592512u32;
    let mut v295: u32 = v293 << 1 as u64;
    let mut v296: u32 = v295 & 2684354560u32;
    let mut v297: u32 = v294.wrapping_add(1355503994u32);
    let mut v298: u32 = v297.wrapping_sub(v296);
    let mut v299: u32 = v195 ^ 1657835927u32;
    let mut v300: u32 = v298 ^ 1355503994u32;
    let mut v301: u32 = v300 | v299;
    let mut v302: u32 = v301 << 1 as u64;
    let mut v303: u32 = v302 & 2341519022u32;
    let mut v304: u32 = v301.wrapping_add(1170759511u32);
    let mut v305: u32 = v304.wrapping_sub(v303);
    let mut v306: u64 = v161
        .wrapping_add(2 as u64);
    let mut v307: u64 = temari_payload_read_sized::<1>(ctx, v306);
    let mut v308: u64 = v307 & (255 as u64);
    (*s).v309 = (*s)
        .v6
        .wrapping_add(18446744073709551504 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v309, v308);
    let mut v311: u64 = v308 ^ (112 as u64);
    let mut v312: u64 = temari_payload_read_sized::<8>(ctx, (*s).v106);
    let mut v313: u64 = v312
        .wrapping_add(18446744072220461861 as u64);
    let mut v314: u64 = v313.wrapping_add(v311);
    let mut v315: u64 = temari_payload_read_sized::<1>(ctx, v314);
    let mut v316: u64 = v315 ^ v307;
    let mut v317: u32 = v316 as u32;
    let mut v318: u32 = v317 & 255u32;
    let mut v319: u32 = v318 ^ 92u32;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 460u32;
    let mut v322: u32 = v319.wrapping_sub(v321);
    let mut v323: u32 = v322 << 8 as u64;
    let mut v324: u32 = v323.wrapping_add(1545332224u32);
    let mut v325: u32 = v324 ^ 1545332224u32;
    let mut v326: u32 = v325 << 1 as u64;
    let mut v327: u32 = v326 & 2058016256u32;
    let mut v328: u32 = v325.wrapping_add(2102750143u32);
    let mut v329: u32 = v328.wrapping_sub(v327);
    let mut v330: u32 = v305 ^ 1170759511u32;
    let mut v331: u32 = v329 ^ 2102750143u32;
    let mut v332: u32 = v331 | v330;
    let mut v333: u32 = v332 << 1 as u64;
    let mut v334: u32 = v333 & 1581575592u32;
    let mut v335: u32 = v332.wrapping_add(790787796u32);
    let mut v336: u32 = v335.wrapping_sub(v334);
    let mut v337: u64 = v336 as u64;
    (*s).v338 = (*s)
        .v6
        .wrapping_add(18446744073709551312 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v338, v337);
    let mut v340: u64 = v161
        .wrapping_add(5 as u64);
    let mut v341: u64 = temari_payload_read_sized::<1>(ctx, v340);
    let mut v342: u64 = v341 & (255 as u64);
    (*s).v343 = (*s)
        .v6
        .wrapping_add(18446744073709551360 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v343, v342);
    let mut v345: u64 = v342 ^ (255 as u64);
    let mut v346: u64 = temari_payload_read_sized::<8>(ctx, (*s).v97);
    let mut v347: u64 = v346
        .wrapping_add(18446744071578649517 as u64);
    let mut v348: u64 = v347.wrapping_add(v345);
    let mut v349: u64 = temari_payload_read_sized::<1>(ctx, v348);
    let mut v350: u64 = v349 << 1 as u64;
    let mut v351: u64 = v350
        .wrapping_add(60 as u64);
    let mut v352: u64 = v351 & (204 as u64);
    let mut v353: u64 = v349.wrapping_sub(v352);
    let mut v354: u32 = v353 as u32;
    let mut v355: u32 = v354.wrapping_add(132u32);
    let mut v356: u32 = v355 & 255u32;
    let mut v357: u32 = v356 ^ 158u32;
    let mut v358: u32 = v357 << 1 as u64;
    let mut v359: u32 = v358 & 288u32;
    let mut v360: u32 = v357.wrapping_sub(v359);
    let mut v361: u32 = v360 << 16 as u64;
    let mut v362: u32 = v361.wrapping_add(1905262592u32);
    let mut v363: u32 = v362 ^ 1905262592u32;
    let mut v364: u32 = v363 << 1 as u64;
    let mut v365: u32 = v364 & 1304166400u32;
    let mut v366: u32 = v363.wrapping_add(652134296u32);
    let mut v367: u32 = v366.wrapping_sub(v365);
    let mut v368: u64 = v161
        .wrapping_add(7 as u64);
    let mut v369: u64 = temari_payload_read_sized::<1>(ctx, v368);
    let mut v370: u64 = v369 & (255 as u64);
    (*s).v371 = (*s)
        .v6
        .wrapping_add(18446744073709551400 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v371, v370);
    let mut v373: u64 = v370 ^ (54 as u64);
    (*s).v374 = (*s)
        .v6
        .wrapping_add(18446744073709550264 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v374, v45);
    let mut v376: u64 = v373.wrapping_add(v46);
    let mut v377: u64 = temari_payload_read_sized::<1>(ctx, v376);
    let mut v378: u8 = v377 as u8;
    let mut v379: u8 = (v378 as u64 >> 3 as u64)
        as u8;
    let mut v380: u8 = v379 | 183u8;
    let mut v381: u8 = (v378 as u64 >> 4 as u64)
        as u8;
    let mut v382: u8 = v381 & 4u8;
    let mut v383: u8 = v382 ^ 180u8;
    let mut v384: u8 = v380.wrapping_add(176u8);
    let mut v385: u8 = v384.wrapping_add(v383);
    let mut v386: u8 = v385 ^ v378;
    let mut v387: u8 = v386 ^ 199u8;
    let mut v388: u32 = v387 as u32;
    let mut v389: u32 = v388 << 1 as u64;
    let mut v390: u32 = v389 & 396u32;
    let mut v391: u32 = v388.wrapping_add(1194955206u32);
    let mut v392: u32 = v391.wrapping_sub(v390);
    let mut v393: u32 = v226 ^ 2083338591u32;
    let mut v394: u32 = v392 ^ 1194955206u32;
    let mut v395: u32 = v394 | v393;
    let mut v396: u32 = v395 << 1 as u64;
    let mut v397: u32 = v396 & 670795480u32;
    let mut v398: u32 = v395.wrapping_add(1409139564u32);
    let mut v399: u32 = v398.wrapping_sub(v397);
    let mut v400: u32 = v399 ^ 1409139564u32;
    let mut v401: u32 = v367 ^ 652134296u32;
    let mut v402: u32 = v400 | v401;
    let mut v403: u32 = v402 << 1 as u64;
    let mut v404: u32 = v403 & 1980942010u32;
    let mut v405: u32 = v402.wrapping_add(990471005u32);
    let mut v406: u32 = v405.wrapping_sub(v404);
    let mut v407: u64 = v161
        .wrapping_add(4 as u64);
    let mut v408: u64 = temari_payload_read_sized::<1>(ctx, v407);
    let mut v409: u64 = v408 & (255 as u64);
    (*s).v410 = (*s)
        .v6
        .wrapping_add(18446744073709551456 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v410, v409);
    let mut v412: u64 = v409 ^ (120 as u64);
    let mut v413: u64 = v412.wrapping_add(v46);
    let mut v414: u64 = temari_payload_read_sized::<1>(ctx, v413);
    let mut v415: u64 = v414 >> 4 as u64;
    let mut v416: u64 = v415 & (4 as u64);
    let mut v417: u64 = v416
        .wrapping_mul(3 as u64);
    let mut v418: u64 = v417 ^ (103 as u64);
    let mut v419: u64 = v418
        .wrapping_add(122 as u64);
    let mut v420: u64 = v419 & (125 as u64);
    let mut v421: u64 = v420 ^ v414;
    let mut v422: u32 = v421 as u32;
    let mut v423: u32 = v422 & 255u32;
    let mut v424: u32 = v423 ^ 132u32;
    let mut v425: u32 = v424 << 1 as u64;
    let mut v426: u32 = v425 & 14u32;
    let mut v427: u32 = v424.wrapping_sub(v426);
    let mut v428: u32 = v427 << 24 as u64;
    let mut v429: u32 = v428.wrapping_add(2264924160u32);
    let mut v430: u32 = v429 ^ 2264924160u32;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 1778384896u32;
    let mut v433: u32 = v430.wrapping_add(898301390u32);
    let mut v434: u32 = v433.wrapping_sub(v432);
    let mut v435: u32 = v406 ^ 990471005u32;
    let mut v436: u32 = v434 ^ 898301390u32;
    let mut v437: u32 = v436 | v435;
    let mut v438: u32 = v437 << 1 as u64;
    let mut v439: u32 = v438 & 1730931364u32;
    let mut v440: u32 = v437.wrapping_sub(v439);
    let mut v441: u32 = v440.wrapping_add(865465682u32);
    let mut v442: u64 = v441 as u64;
    (*s).v443 = (*s)
        .v6
        .wrapping_add(18446744073709551536 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v443, v161);
    let mut v445: u64 = v161
        .wrapping_add(15 as u64);
    let mut v446: u64 = temari_payload_read_sized::<1>(ctx, v445);
    let mut v447: u64 = v446 & (255 as u64);
    (*s).v448 = (*s)
        .v6
        .wrapping_add(18446744073709550624 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v448, v447);
    let mut v450: u64 = v447 ^ (96 as u64);
    let mut v451: u64 = v450.wrapping_add(v313);
    let mut v452: u64 = temari_payload_read_sized::<1>(ctx, v451);
    let mut v453: u64 = v452 ^ v446;
    let mut v454: u32 = v453 as u32;
    let mut v455: u32 = v454 & 255u32;
    let mut v456: u32 = v455 ^ 139u32;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 152u32;
    let mut v459: u32 = v456.wrapping_add(184619852u32);
    let mut v460: u32 = v459.wrapping_sub(v458);
    let mut v461: u32 = v251 ^ 118140544u32;
    let mut v462: u32 = v460 ^ 184619852u32;
    let mut v463: u32 = v462 | v461;
    let mut v464: u32 = v463 << 1 as u64;
    let mut v465: u32 = v464 & 639610376u32;
    let mut v466: u32 = v463.wrapping_sub(v465);
    let mut v467: u32 = v466.wrapping_add(319805188u32);
    let mut v468: u64 = v467 as u64;
    let mut v469: u64 = v161
        .wrapping_add(9 as u64);
    let mut v470: u64 = temari_payload_read_sized::<1>(ctx, v469);
    let mut v471: u64 = v470 & (255 as u64);
    (*s).v472 = (*s)
        .v6
        .wrapping_add(18446744073709551384 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v472, v471);
    let mut v474: u64 = v471 ^ (82 as u64);
    let mut v475: u64 = v474.wrapping_add(v347);
    let mut v476: u64 = temari_payload_read_sized::<1>(ctx, v475);
    let mut v477: u64 = v476 << 1 as u64;
    let mut v478: u64 = v477
        .wrapping_add(60 as u64);
    let mut v479: u64 = v478 & (84 as u64);
    let mut v480: u64 = v476.wrapping_sub(v479);
    let mut v481: u32 = v480 as u32;
    let mut v482: u32 = v481.wrapping_add(72u32);
    let mut v483: u32 = v482 & 255u32;
    let mut v484: u32 = v483 ^ 109u32;
    let mut v485: u32 = v484 << 1 as u64;
    let mut v486: u32 = v485 & 186u32;
    let mut v487: u32 = v484.wrapping_sub(v486);
    let mut v488: u32 = v487 << 16 as u64;
    let mut v489: u32 = v488.wrapping_add(1616707584u32);
    let mut v490: u32 = v489 ^ 1616707584u32;
    let mut v491: u32 = v490 << 1 as u64;
    let mut v492: u32 = v491 & 1765933056u32;
    let mut v493: u32 = v490.wrapping_add(883013932u32);
    let mut v494: u32 = v493.wrapping_sub(v492);
    let mut v495: u32 = (v467 as u64 >> 24 as u64)
        as u32;
    let mut v496: u32 = v495 ^ 171965919u32;
    let mut v497: u32 = v496.wrapping_add(1u32);
    let mut v498: u32 = v497 ^ 2550116287u32;
    let mut v499: u32 = v495 ^ 127u32;
    let mut v500: u32 = v497 << 1 as u64;
    let mut v501: u32 = v500 & 75456382u32;
    let mut v502: u32 = v499.wrapping_add(1744851009u32);
    let mut v503: u32 = v502.wrapping_add(v498);
    let mut v504: u32 = v503.wrapping_add(v501);
    let mut v505: u32 = v504 << 1 as u64;
    let mut v506: u32 = v505 & 479360390u32;
    let mut v507: u32 = v504.wrapping_add(239680195u32);
    let mut v508: u32 = v507.wrapping_sub(v506);
    let mut v509: u64 = v32
        .wrapping_add(18446703417549127680 as u64);
    let mut v510: u64 = (v509 as i64 >> 29 as u64)
        as u64;
    let mut v511: u64 = v510.wrapping_add((*s).v34);
    let mut v512: u64 = temari_payload_read_sized::<8>(ctx, v511);
    let mut v513: u64 = v512
        .wrapping_add(18446744071697326481 as u64);
    let mut v514: u32 = v495 << 2 as u64;
    let mut v515: u32 = v514 ^ 324u32;
    let mut v516: u64 = v515 as u64;
    let mut v517: u64 = v513.wrapping_add(v516);
    let mut v518: u64 = temari_payload_read_sized::<4>(ctx, v517);
    let mut v519: u32 = v518 as u32;
    (*s).v520 = (*s)
        .v6
        .wrapping_add(18446744073709551552 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v520, v512);
    let mut v522: u32 = (v467 as u64 >> 16 as u64)
        as u32;
    let mut v523: u32 = v522 & 255u32;
    let mut v524: u32 = v523 ^ 23u32;
    let mut v525: u32 = v524 << 1 as u64;
    let mut v526: u32 = v525 & 354u32;
    let mut v527: u32 = v524.wrapping_add(2008042929u32);
    let mut v528: u32 = v527.wrapping_sub(v526);
    let mut v529: u32 = v528 ^ 118508945u32;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 3774876808u32;
    let mut v532: u32 = v529.wrapping_add(2038924868u32);
    let mut v533: u32 = v532.wrapping_sub(v531);
    let mut v534: u32 = v523 ^ 175u32;
    let mut v535: u32 = v534 << 1 as u64;
    let mut v536: u32 = v535 & 398u32;
    let mut v537: u32 = v534.wrapping_add(3996731335u32);
    let mut v538: u32 = v537.wrapping_sub(v536);
    let mut v539: u32 = v538 ^ 1860780431u32;
    let mut v540: u32 = v539 << 1 as u64;
    let mut v541: u32 = v540 & 27280462u32;
    let mut v542: u32 = v539.wrapping_add(2933760551u32);
    let mut v543: u32 = v542.wrapping_sub(v541);
    let mut v544: u32 = v533 ^ 51936135u32;
    let mut v545: u32 = v544.wrapping_add(1u32);
    let mut v546: u32 = v545 ^ 2007498495u32;
    let mut v547: u32 = v543 ^ 772646036u32;
    let mut v548: u32 = v545 << 1 as u64;
    let mut v549: u32 = v548 & 1867513342u32;
    let mut v550: u32 = v547.wrapping_add(2287468801u32);
    let mut v551: u32 = v550.wrapping_add(v546);
    let mut v552: u32 = v551.wrapping_add(v549);
    let mut v553: u32 = v552 << 1 as u64;
    let mut v554: u32 = v553 & 526440702u32;
    let mut v555: u32 = v523 ^ 7u32;
    let mut v556: u32 = v555 << 1 as u64;
    let mut v557: u32 = v556 & 232u32;
    let mut v558: u32 = v555.wrapping_add(4009767796u32);
    let mut v559: u32 = v558.wrapping_sub(v557);
    let mut v560: u32 = v559 ^ 1224752020u32;
    let mut v561: u32 = v560 << 1 as u64;
    let mut v562: u32 = v561 & 67110022u32;
    let mut v563: u32 = v560.wrapping_add(2462179907u32);
    let mut v564: u32 = v563.wrapping_sub(v562);
    let mut v565: u32 = v552.wrapping_add(263220351u32);
    let mut v566: u32 = v565.wrapping_sub(v554);
    let mut v567: u32 = v564 ^ 885123806u32;
    let mut v568: u64 = v567 as u64;
    let mut v569: u64 = v568 << 2 as u64;
    let mut v570: u64 = v569.wrapping_add(v513);
    let mut v571: u64 = temari_payload_read_sized::<4>(ctx, v570);
    let mut v572: u32 = v571 as u32;
    let mut v573: u64 = temari_payload_read_sized::<4>(ctx, (*s).v26);
    let mut v574: u32 = v573 as u32;
    let mut v575: u32 = v574 ^ 13608663u32;
    let mut v576: u32 = v494 ^ 883013932u32;
    let mut v577: u32 = v576 | v575;
    let mut v578: u32 = v577 << 1 as u64;
    let mut v579: u32 = v578 & 23306138u32;
    let mut v580: u32 = v577.wrapping_sub(v579);
    let mut v581: u32 = v580.wrapping_add(11653069u32);
    let mut v582: u64 = v581 as u64;
    let mut v583: u64 = v32
        .wrapping_add(18446699998755160064 as u64);
    let mut v584: u64 = (v583 as i64 >> 29 as u64)
        as u64;
    let mut v585: u64 = v584.wrapping_add((*s).v34);
    let mut v586: u64 = temari_payload_read_sized::<8>(ctx, v585);
    let mut v587: u64 = v586
        .wrapping_add(18446744072050851757 as u64);
    let mut v588: u64 = v231 << 2 as u64;
    let mut v589: u64 = v588 & (1020 as u64);
    let mut v590: u64 = v589 ^ (736 as u64);
    let mut v591: u64 = v587.wrapping_add(v590);
    let mut v592: u64 = temari_payload_read_sized::<4>(ctx, v591);
    let mut v593: u32 = v592 as u32;
    let mut v594: u32 = v593 ^ 2756522325u32;
    let mut v595: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v594 as u64
    } else {
        (v594 as u64)
            << (8 as u64 & 31 as u64)
            | v594 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v596: u64 = v453 << 2 as u64;
    let mut v597: u64 = v596 & (1020 as u64);
    let mut v598: u64 = v597 ^ (120 as u64);
    let mut v599: u64 = v587.wrapping_add(v598);
    let mut v600: u64 = temari_payload_read_sized::<4>(ctx, v599);
    let mut v601: u32 = v600 as u32;
    let mut v602: u32 = v595 ^ v601;
    let mut v603: u32 = v508 ^ v519;
    let mut v604: u32 = v603 ^ 3819739613u32;
    let mut v605: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v604 as u64
    } else {
        (v604 as u64)
            << (24 as u64 & 31 as u64)
            | v604 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v606: u64 = temari_payload_read_sized::<4>(ctx, (*s).v338);
    let mut v607: u32 = v606 as u32;
    let mut v608: u32 = v602 ^ v607;
    let mut v609: u32 = v608 ^ v605;
    let mut v610: u32 = v566 ^ v572;
    let mut v611: u32 = v610 ^ 3797274465u32;
    let mut v612: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v611 as u64
    } else {
        (v611 as u64)
            << (16 as u64 & 31 as u64)
            | v611 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v613: u32 = v609 ^ v612;
    let mut v614: u64 = v613 as u64;
    let mut v615: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551000 as u64);
    temari_payload_write_sized::<4>(ctx, v615, v582);
    let mut v617: u32 = v581 ^ 1215133341u32;
    (*s).v618 = (*s)
        .v6
        .wrapping_add(18446744073709551376 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v618, v614);
    let mut v620: u32 = v613 ^ 2142852404u32;
    let mut v621: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550960 as u64);
    temari_payload_write_sized::<8>(ctx, v621, v442);
    let mut v623: u32 = v620 ^ v441;
    let mut v624: u64 = v623 as u64;
    (*s).v625 = (*s)
        .v6
        .wrapping_add(18446744073709551464 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v625, v624);
    let mut v627: u32 = v623 ^ v617;
    let mut v628: u64 = v627 as u64;
    (*s).v629 = (*s)
        .v6
        .wrapping_add(18446744073709551256 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v629, v628);
    let mut v631: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550360 as u64);
    temari_payload_write_sized::<8>(ctx, v631, v468);
    let mut v633: u32 = v627 ^ v467;
    let mut v634: u64 = v633 as u64;
    (*s).v635 = (*s)
        .v6
        .wrapping_add(18446744073709550528 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v635, v634);
    let mut v637: u32 = v633 ^ 2626008191u32;
    let mut v638: u64 = v637 as u64;
    let mut v639: u32 = (v637 as u64 >> 16 as u64)
        as u32;
    let mut v640: u32 = v639 & 255u32;
    let mut v641: u32 = v640 ^ 113u32;
    let mut v642: u32 = v641 << 1 as u64;
    let mut v643: u32 = v642 & 36u32;
    let mut v644: u32 = v641.wrapping_add(13986834u32);
    let mut v645: u32 = v644.wrapping_sub(v643);
    let mut v646: u32 = v645 ^ 2153346642u32;
    let mut v647: u32 = v646 << 1 as u64;
    let mut v648: u32 = v647 & 17311922u32;
    let mut v649: u32 = v646.wrapping_add(3045487705u32);
    let mut v650: u32 = v649.wrapping_sub(v648);
    let mut v651: u32 = v650 ^ 889876197u32;
    let mut v652: u64 = v651 as u64;
    (*s).v653 = (*s)
        .v6
        .wrapping_add(18446744073709551080 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v653, v14);
    let mut v655: u64 = v32
        .wrapping_add(18446703331649781760 as u64);
    let mut v656: u64 = (v655 as i64 >> 29 as u64)
        as u64;
    let mut v657: u64 = v656.wrapping_add((*s).v34);
    let mut v658: u64 = temari_payload_read_sized::<8>(ctx, v657);
    temari_payload_write_sized::<8>(ctx, (*s).v26, v658);
    let mut v660: u64 = v658
        .wrapping_add(18446744073422037669 as u64);
    let mut v661: u64 = v652 << 2 as u64;
    let mut v662: u64 = v660.wrapping_add(v661);
    let mut v663: u64 = temari_payload_read_sized::<4>(ctx, v662);
    let mut v664: u32 = v663 as u32;
    let mut v665: u32 = v664 ^ 2894734276u32;
    let mut v666: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v665 as u64
    } else {
        (v665 as u64)
            << (16 as u64 & 31 as u64)
            | v665 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v667: u32 = v613 ^ 2465836661u32;
    let mut v668: u32 = v667 << 1 as u64;
    let mut v669: u32 = v668.wrapping_add(2u32);
    let mut v670: u32 = v669 & 1496681864u32;
    let mut v671: u32 = v667.wrapping_add(748340933u32);
    let mut v672: u32 = v671.wrapping_sub(v670);
    let mut v673: u32 = v667 ^ v666;
    let mut v674: u32 = v673.wrapping_add(1u32);
    let mut v675: u32 = v674 ^ 1593835407u32;
    let mut v676: u32 = v674 << 1 as u64;
    let mut v677: u32 = v676 & 3187670814u32;
    let mut v678: u32 = v666.wrapping_add(2701131889u32);
    let mut v679: u32 = v678.wrapping_add(v675);
    let mut v680: u32 = v679.wrapping_add(v677);
    let mut v681: u32 = v680 << 1 as u64;
    let mut v682: u32 = v681 & 2068130546u32;
    let mut v683: u32 = v680.wrapping_add(1034065273u32);
    let mut v684: u32 = v683.wrapping_sub(v682);
    let mut v685: u32 = v672 ^ v684;
    let mut v686: u32 = v685 ^ v620;
    let mut v687: u64 = v686 as u64;
    (*s).v688 = (*s)
        .v6
        .wrapping_add(18446744073709551512 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v688, v687);
    let mut v690: u32 = v686 ^ 59201283u32;
    let mut v691: u32 = v690.wrapping_add(v666);
    let mut v692: u32 = (v637 as u64 >> 8 as u64)
        as u32;
    let mut v693: u32 = v692 & 255u32;
    let mut v694: u32 = v693 ^ 219u32;
    let mut v695: u32 = v694 << 1 as u64;
    let mut v696: u32 = v695 & 466u32;
    let mut v697: u32 = v694.wrapping_add(183811305u32);
    let mut v698: u32 = v697.wrapping_sub(v696);
    let mut v699: u32 = v698 ^ 41221363u32;
    let mut v700: u32 = v699 << 1 as u64;
    let mut v701: u32 = v700 & 16779876u32;
    let mut v702: u32 = v699.wrapping_add(93336882u32);
    let mut v703: u32 = v702.wrapping_sub(v701);
    let mut v704: u32 = v637 & 255u32;
    let mut v705: u32 = v704 ^ 114u32;
    let mut v706: u32 = v705 << 1 as u64;
    let mut v707: u32 = v706 & 500u32;
    let mut v708: u32 = v705.wrapping_add(280943354u32);
    let mut v709: u32 = v708.wrapping_sub(v707);
    let mut v710: u32 = v709 ^ 4115378u32;
    let mut v711: u32 = v710 << 1 as u64;
    let mut v712: u32 = v711 & 536871904u32;
    let mut v713: u32 = v710.wrapping_add(810348016u32);
    let mut v714: u32 = v713.wrapping_sub(v712);
    (*s).v715 = (*s)
        .v6
        .wrapping_add(18446744073709551032 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v715, v638);
    let mut v717: u32 = (v637 as u64 >> 24 as u64)
        as u32;
    let mut v718: u64 = v32
        .wrapping_add(18446702446886518784 as u64);
    let mut v719: u64 = (v718 as i64 >> 29 as u64)
        as u64;
    let mut v720: u64 = v719.wrapping_add((*s).v34);
    let mut v721: u64 = temari_payload_read_sized::<8>(ctx, v720);
    (*s).v722 = (*s)
        .v6
        .wrapping_add(18446744073709551544 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v722, v721);
    let mut v724: u64 = v721
        .wrapping_add(18446744072288706801 as u64);
    let mut v725: u32 = v717 << 2 as u64;
    let mut v726: u32 = v725 ^ 916u32;
    let mut v727: u64 = v726 as u64;
    let mut v728: u64 = v724.wrapping_add(v727);
    let mut v729: u64 = temari_payload_read_sized::<4>(ctx, v728);
    let mut v730: u32 = v729 as u32;
    let mut v731: u32 = v703 ^ 219182514u32;
    let mut v732: u64 = v731 as u64;
    let mut v733: u64 = v732 << 2 as u64;
    let mut v734: u64 = v733.wrapping_add(v587);
    let mut v735: u64 = temari_payload_read_sized::<4>(ctx, v734);
    let mut v736: u32 = v735 as u32;
    let mut v737: u32 = v736 ^ 2756522325u32;
    let mut v738: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v737 as u64
    } else {
        (v737 as u64)
            << (8 as u64 & 31 as u64)
            | v737 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v739: u32 = v714 ^ 550304946u32;
    let mut v740: u64 = v739 as u64;
    let mut v741: u64 = v740 << 2 as u64;
    let mut v742: u64 = v741.wrapping_add(v587);
    let mut v743: u64 = temari_payload_read_sized::<4>(ctx, v742);
    let mut v744: u32 = v743 as u32;
    let mut v745: u32 = v738 ^ v744;
    let mut v746: u32 = v691 << 1 as u64;
    let mut v747: u32 = v746 & 1421331496u32;
    let mut v748: u32 = v717 ^ v730;
    let mut v749: u32 = v748 ^ 28760341u32;
    let mut v750: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v749 as u64
    } else {
        (v749 as u64)
            << (24 as u64 & 31 as u64)
            | v749 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v751: u32 = v745 ^ v750;
    let mut v752: u32 = v691.wrapping_add(710665748u32);
    let mut v753: u32 = v752.wrapping_sub(v747);
    let mut v754: u32 = v751 ^ v753;
    let mut v755: u64 = v754 as u64;
    (*s).v756 = (*s)
        .v6
        .wrapping_add(18446744073709550896 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v756, v755);
    let mut v758: u32 = v754 ^ 509491039u32;
    let mut v759: u64 = v758 as u64;
    (*s).v760 = (*s)
        .v6
        .wrapping_add(18446744073709551408 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v760, v759);
    let mut v762: u32 = v758 ^ v617;
    let mut v763: u64 = v762 as u64;
    (*s).v764 = (*s)
        .v6
        .wrapping_add(18446744073709551416 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v764, v763);
    let mut v766: u32 = v762 ^ v637;
    let mut v767: u64 = v766 as u64;
    let mut v768: u32 = (v766 as u64 >> 16 as u64)
        as u32;
    let mut v769: u32 = v768 & 255u32;
    let mut v770: u32 = v769 ^ 181u32;
    let mut v771: u32 = v770 << 1 as u64;
    let mut v772: u32 = v771 & 64u32;
    let mut v773: u32 = v770.wrapping_add(1467716640u32);
    let mut v774: u32 = v773.wrapping_sub(v772);
    let mut v775: u32 = v774 ^ 3040498080u32;
    let mut v776: u32 = v775 << 1 as u64;
    let mut v777: u32 = v776 & 75500840u32;
    let mut v778: u32 = v775.wrapping_add(2211196564u32);
    let mut v779: u32 = v778.wrapping_sub(v777);
    let mut v780: u32 = v766 & 255u32;
    let mut v781: u32 = v780 ^ 20u32;
    let mut v782: u32 = v766 << 1 as u64;
    let mut v783: u32 = v782 & 20u32;
    let mut v784: u32 = v781.wrapping_sub(v783);
    let mut v785: u32 = v784.wrapping_add(1692790794u32);
    let mut v786: u32 = v785 ^ 3034962190u32;
    let mut v787: u32 = v786 << 1 as u64;
    let mut v788: u32 = v787 & 2147501006u32;
    let mut v789: u32 = v786.wrapping_add(1729896935u32);
    let mut v790: u32 = v789.wrapping_sub(v788);
    let mut v791: u32 = v780 ^ 226u32;
    let mut v792: u32 = v791 << 1 as u64;
    let mut v793: u32 = v792 & 322u32;
    let mut v794: u32 = v791.wrapping_add(2286369185u32);
    let mut v795: u32 = v794.wrapping_sub(v793);
    let mut v796: u32 = v795 ^ 692525489u32;
    let mut v797: u32 = v796 << 1 as u64;
    let mut v798: u32 = v797 & 6778u32;
    let mut v799: u32 = v796.wrapping_add(3571981629u32);
    let mut v800: u32 = v799.wrapping_sub(v798);
    let mut v801: u32 = (v766 as u64 >> 8 as u64)
        as u32;
    let mut v802: u32 = v801 & 255u32;
    let mut v803: u32 = v802 ^ 65u32;
    let mut v804: u32 = (v766 as u64 >> 7 as u64)
        as u32;
    let mut v805: u32 = v804 & 336u32;
    let mut v806: u32 = v803.wrapping_sub(v805);
    let mut v807: u32 = v806.wrapping_add(1232536744u32);
    let mut v808: u32 = v807 ^ 746029184u32;
    let mut v809: u32 = v807 << 1 as u64;
    let mut v810: u32 = v809 & 3210u32;
    let mut v811: u32 = v780 ^ 186u32;
    let mut v812: u32 = v811 << 1 as u64;
    let mut v813: u32 = v812 & 332u32;
    let mut v814: u32 = v811.wrapping_add(3935607462u32);
    let mut v815: u32 = v814.wrapping_sub(v813);
    let mut v816: u32 = v815 ^ 1794639522u32;
    let mut v817: u32 = v816 << 1 as u64;
    let mut v818: u32 = v817 & 8392882u32;
    let mut v819: u32 = v816.wrapping_add(1263757401u32);
    let mut v820: u32 = v819.wrapping_sub(v818);
    let mut v821: u32 = v790 ^ 3173250548u32;
    let mut v822: u32 = v821.wrapping_add(1u32);
    let mut v823: u32 = v822 ^ 2515520343u32;
    let mut v824: u32 = v820 ^ 3409966148u32;
    (*s).v825 = (*s)
        .v6
        .wrapping_add(18446744073709551208 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v825, v767);
    let mut v827: u32 = v766 ^ 4294967295u32;
    let mut v828: u32 = (v827 as u64 >> 22 as u64)
        as u32;
    let mut v829: u32 = v828 & 1020u32;
    let mut v830: u64 = v829 as u64;
    let mut v831: u64 = v587.wrapping_add(v830);
    let mut v832: u64 = temari_payload_read_sized::<4>(ctx, v831);
    let mut v833: u32 = v832 as u32;
    let mut v834: u32 = v833 ^ 2756522325u32;
    let mut v835: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v834 as u64
    } else {
        (v834 as u64)
            << (24 as u64 & 31 as u64)
            | v834 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v836: u32 = v822 << 1 as u64;
    let mut v837: u32 = v836 & 736073390u32;
    let mut v838: u32 = v824.wrapping_add(1779446953u32);
    let mut v839: u32 = v838.wrapping_add(v823);
    let mut v840: u32 = v839.wrapping_add(v837);
    let mut v841: u32 = v800 ^ 1978154306u32;
    let mut v842: u64 = v841 as u64;
    let mut v843: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    (*s).v844 = v843
        .wrapping_add(18446744071697326481 as u64);
    let mut v845: u64 = v842 << 2 as u64;
    let mut v846: u64 = v845.wrapping_add((*s).v844);
    let mut v847: u64 = temari_payload_read_sized::<4>(ctx, v846);
    let mut v848: u32 = v847 as u32;
    let mut v849: u32 = v835 ^ v848;
    let mut v850: u32 = v808.wrapping_add(408303173u32);
    let mut v851: u32 = v850.wrapping_sub(v810);
    let mut v852: u32 = v851 ^ 2102833730u32;
    let mut v853: u64 = v852 as u64;
    let mut v854: u32 = v840 << 1 as u64;
    let mut v855: u32 = v854 & 863153860u32;
    let mut v856: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v857: u64 = v856
        .wrapping_add(18446744073422037669 as u64);
    let mut v858: u64 = v853 << 2 as u64;
    let mut v859: u64 = v858.wrapping_add(v857);
    let mut v860: u64 = temari_payload_read_sized::<4>(ctx, v859);
    let mut v861: u32 = v860 as u32;
    let mut v862: u32 = v861 ^ 2894734276u32;
    let mut v863: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v862 as u64
    } else {
        (v862 as u64)
            << (8 as u64 & 31 as u64)
            | v862 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v864: u32 = v849 ^ v863;
    let mut v865: u32 = v840.wrapping_add(431576930u32);
    let mut v866: u32 = v865.wrapping_sub(v855);
    let mut v867: u32 = v779 ^ 1636690829u32;
    let mut v868: u64 = v867 as u64;
    let mut v869: u64 = v868 << 2 as u64;
    let mut v870: u64 = v869.wrapping_add(v587);
    let mut v871: u64 = temari_payload_read_sized::<4>(ctx, v870);
    let mut v872: u32 = v871 as u32;
    (*s).v873 = (*s)
        .v6
        .wrapping_add(18446744073709551440 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v873, v586);
    let mut v875: u32 = v872 ^ 2756522325u32;
    let mut v876: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v875 as u64
    } else {
        (v875 as u64)
            << (16 as u64 & 31 as u64)
            | v875 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v877: u32 = v864 ^ v876;
    let mut v878: u32 = v877 ^ v866;
    let mut v879: u32 = v878 ^ v754;
    let mut v880: u64 = v879 as u64;
    let mut v881: u64 = temari_payload_read_sized::<8>(ctx, (*s).v760);
    let mut v882: u64 = temari_payload_read_sized::<4>(ctx, (*s).v625);
    let mut v883: u64 = v882 ^ v881;
    let mut v884: u32 = v883 as u32;
    let mut v885: u64 = v883 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v760, v885);
    (*s).v887 = (*s)
        .v6
        .wrapping_add(18446744073709551104 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v887, v880);
    let mut v889: u32 = v879 ^ v884;
    let mut v890: u64 = v889 as u64;
    (*s).v891 = (*s)
        .v6
        .wrapping_add(18446744073709551272 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v891, v890);
    let mut v893: u32 = v762 ^ 1977802558u32;
    let mut v894: u32 = v889 ^ 548256337u32;
    let mut v895: u32 = v894 ^ v893;
    let mut v896: u64 = v895 as u64;
    (*s).v897 = (*s)
        .v6
        .wrapping_add(18446744073709551328 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v897, v896);
    let mut v899: u32 = v895 ^ v766;
    let mut v900: u32 = (v899 as u64 >> 8 as u64)
        as u32;
    let mut v901: u32 = v900 & 255u32;
    let mut v902: u32 = v901 ^ 122u32;
    let mut v903: u32 = v902 << 1 as u64;
    let mut v904: u32 = v903 & 96u32;
    let mut v905: u32 = v902.wrapping_add(272014640u32);
    let mut v906: u32 = v905.wrapping_sub(v904);
    let mut v907: u32 = v906 ^ 2218200416u32;
    let mut v908: u32 = v907 << 1 as u64;
    let mut v909: u32 = v908 & 537070098u32;
    let mut v910: u32 = v907.wrapping_add(293186825u32);
    let mut v911: u32 = v910.wrapping_sub(v909);
    let mut v912: u32 = v899 ^ 758972456u32;
    let mut v913: u32 = v912 & 255u32;
    let mut v914: u32 = v913 ^ 123u32;
    let mut v915: u32 = v914 << 1 as u64;
    let mut v916: u32 = v915 & 222u32;
    let mut v917: u32 = v914.wrapping_add(2604145775u32);
    let mut v918: u32 = v917.wrapping_sub(v916);
    let mut v919: u32 = v918 ^ 171456518u32;
    let mut v920: u32 = v919 << 1 as u64;
    let mut v921: u32 = v920 & 536889684u32;
    let mut v922: u32 = v919.wrapping_add(3692688554u32);
    let mut v923: u32 = v922.wrapping_sub(v921);
    let mut v924: u32 = v913 ^ 218u32;
    let mut v925: u32 = v924 << 1 as u64;
    let mut v926: u32 = v925 & 334u32;
    let mut v927: u32 = v924.wrapping_add(4206168231u32);
    let mut v928: u32 = v927.wrapping_sub(v926);
    let mut v929: u32 = v928 ^ 2006292901u32;
    let mut v930: u32 = v929 << 1 as u64;
    let mut v931: u32 = v930 & 406927688u32;
    let mut v932: u32 = v929.wrapping_sub(v931);
    let mut v933: u32 = v932.wrapping_add(4264090788u32);
    let mut v934: u32 = v933 ^ 2033692904u32;
    let mut v935: u32 = v933 ^ 1929923912u32;
    let mut v936: u32 = v935.wrapping_add(v934);
    let mut v937: u32 = (v912 as u64 >> 16 as u64)
        as u32;
    let mut v938: u32 = v937 & 255u32;
    let mut v939: u32 = v938 ^ 55u32;
    let mut v940: u32 = v939 << 1 as u64;
    let mut v941: u32 = v940 & 98u32;
    let mut v942: u32 = v939.wrapping_add(3005473329u32);
    let mut v943: u32 = v942.wrapping_sub(v941);
    let mut v944: u32 = v943 ^ 975388209u32;
    let mut v945: u32 = v944 << 1 as u64;
    let mut v946: u32 = v945 & 112598u32;
    let mut v947: u32 = v944.wrapping_add(1983306731u32);
    let mut v948: u32 = v947.wrapping_sub(v946);
    let mut v949: u32 = v938 ^ 135u32;
    let mut v950: u32 = v949 << 1 as u64;
    let mut v951: u32 = v950 & 264u32;
    let mut v952: u32 = v949.wrapping_add(29060u32);
    let mut v953: u32 = v952.wrapping_sub(v951);
    let mut v954: u32 = v953 ^ 5517u32;
    let mut v955: u32 = v954 << 1 as u64;
    let mut v956: u32 = v955 & 31664u32;
    let mut v957: u32 = v954.wrapping_add(300891608u32);
    let mut v958: u32 = v957.wrapping_sub(v956);
    let mut v959: u32 = v958 ^ 300898660u32;
    let mut v960: u64 = v959 as u64;
    let mut v961: u64 = temari_payload_read_sized::<8>(ctx, (*s).v722);
    let mut v962: u64 = v961
        .wrapping_add(18446744072288706801 as u64);
    let mut v963: u64 = v960 << 2 as u64;
    let mut v964: u64 = v963.wrapping_add(v962);
    let mut v965: u64 = temari_payload_read_sized::<4>(ctx, v964);
    let mut v966: u32 = v965 as u32;
    let mut v967: u32 = v911 ^ 2239249753u32;
    let mut v968: u64 = v967 as u64;
    let mut v969: u64 = v968 << 2 as u64;
    let mut v970: u64 = v969.wrapping_add(v857);
    let mut v971: u64 = temari_payload_read_sized::<4>(ctx, v970);
    let mut v972: u32 = v971 as u32;
    let mut v973: u32 = v972 ^ 2894734276u32;
    let mut v974: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v973 as u64
    } else {
        (v973 as u64)
            << (8 as u64 & 31 as u64)
            | v973 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v975: u32 = v923 ^ 1293537442u32;
    let mut v976: u64 = v975 as u64;
    let mut v977: u64 = v976 << 2 as u64;
    let mut v978: u64 = v977.wrapping_add((*s).v844);
    let mut v979: u64 = temari_payload_read_sized::<4>(ctx, v978);
    let mut v980: u32 = v979 as u32;
    let mut v981: u32 = v936 ^ 3610769405u32;
    let mut v982: u32 = v936 << 1 as u64;
    let mut v983: u32 = v982 & 779087866u32;
    let mut v984: u32 = v983.wrapping_add(v981);
    let mut v985: u32 = (v899 as u64 >> 22 as u64)
        as u32;
    let mut v986: u32 = v985 & 1020u32;
    let mut v987: u32 = v986 ^ 688u32;
    let mut v988: u64 = v987 as u64;
    let mut v989: u64 = v587.wrapping_add(v988);
    let mut v990: u64 = temari_payload_read_sized::<4>(ctx, v989);
    let mut v991: u32 = v990 as u32;
    let mut v992: u32 = v991 ^ 2756522325u32;
    let mut v993: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v992 as u64
    } else {
        (v992 as u64)
            << (24 as u64 & 31 as u64)
            | v992 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v994: u32 = v984 << 1 as u64;
    let mut v995: u32 = v994.wrapping_add(1368395784u32);
    let mut v996: u32 = v995 & 4162285106u32;
    let mut v997: u32 = v948 ^ v966;
    let mut v998: u32 = v997 ^ 4269858334u32;
    let mut v999: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v998 as u64
    } else {
        (v998 as u64)
            << (16 as u64 & 31 as u64)
            | v998 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1000: u32 = v984.wrapping_add(2765340445u32);
    let mut v1001: u32 = v1000.wrapping_sub(v996);
    let mut v1002: u32 = v974 ^ v980;
    let mut v1003: u32 = v1002 ^ v993;
    let mut v1004: u32 = v1003 ^ v999;
    let mut v1005: u32 = v1004 ^ v1001;
    let mut v1006: u32 = v1005 ^ v879;
    let mut v1007: u64 = v1006 as u64;
    (*s).v1008 = (*s)
        .v6
        .wrapping_add(18446744073709550800 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1008, v1007);
    let mut v1010: u32 = v1006 ^ 776835311u32;
    let mut v1011: u32 = v1010 ^ v894;
    let mut v1012: u64 = v1011 as u64;
    (*s).v1013 = (*s)
        .v6
        .wrapping_add(18446744073709550992 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1013, v1012);
    let mut v1015: u32 = v1010 ^ v893;
    let mut v1016: u64 = v1015 as u64;
    (*s).v1017 = (*s)
        .v6
        .wrapping_add(18446744073709550792 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1017, v1016);
    let mut v1019: u32 = v899 ^ 603454916u32;
    let mut v1020: u64 = v1019 as u64;
    let mut v1021: u32 = v1015 ^ 3432073955u32;
    let mut v1022: u32 = v1021 ^ v1019;
    let mut v1023: u64 = v1022 as u64;
    (*s).v1024 = (*s)
        .v6
        .wrapping_add(18446744073709550520 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1024, v1020);
    let mut v1026: u32 = (v1022 as u64 >> 24 as u64)
        as u32;
    let mut v1027: u32 = v1026 << 2 as u64;
    let mut v1028: u32 = v1027 ^ 316u32;
    let mut v1029: u64 = v1028 as u64;
    let mut v1030: u64 = (*s).v844.wrapping_add(v1029);
    let mut v1031: u64 = temari_payload_read_sized::<4>(ctx, v1030);
    let mut v1032: u32 = (v1022 as u64 >> 8 as u64)
        as u32;
    let mut v1033: u32 = v1032 & 255u32;
    (*s).v1034 = (*s)
        .v6
        .wrapping_add(18446744073709550976 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1034, v1023);
    let mut v1036: u32 = v1033 ^ 227u32;
    let mut v1037: u32 = v1036 << 1 as u64;
    let mut v1038: u32 = v1037 & 474u32;
    let mut v1039: u32 = v1036.wrapping_add(1955229165u32);
    let mut v1040: u32 = v1039.wrapping_sub(v1038);
    let mut v1041: u32 = v1040 ^ 362309997u32;
    let mut v1042: u32 = v1041 << 1 as u64;
    let mut v1043: u32 = v1042 & 2183399534u32;
    let mut v1044: u32 = v1041.wrapping_add(1362553911u32);
    let mut v1045: u32 = v1044.wrapping_sub(v1043);
    let mut v1046: u32 = v1045 ^ 807725179u32;
    let mut v1047: u64 = v1046 as u64;
    let mut v1048: u64 = v1047 << 2 as u64;
    let mut v1049: u64 = v1048.wrapping_add(v962);
    let mut v1050: u64 = temari_payload_read_sized::<4>(ctx, v1049);
    let mut v1051: u32 = v1050 as u32;
    let mut v1052: u64 = v1050 & (4278190080 as u64);
    let mut v1053: u32 = v1033 ^ 117u32;
    let mut v1054: u32 = v1053 << 1 as u64;
    let mut v1055: u32 = v1054 & 492u32;
    let mut v1056: u32 = v1053.wrapping_add(21664758u32);
    let mut v1057: u32 = v1056.wrapping_sub(v1055);
    let mut v1058: u32 = v1057 ^ 4723620u32;
    let mut v1059: u32 = v1058 << 1 as u64;
    let mut v1060: u32 = v1059 & 275918u32;
    let mut v1061: u32 = v1058.wrapping_add(9919207u32);
    let mut v1062: u32 = v1061.wrapping_sub(v1060);
    let mut v1063: u32 = v1062 ^ v1051;
    let mut v1064: u32 = v1063 ^ 11623980u32;
    let mut v1065: u64 = v1064 as u64;
    let mut v1066: u32 = (v1022 as u64 >> 16 as u64)
        as u32;
    let mut v1067: u32 = v1066 & 255u32;
    let mut v1068: u32 = v1067 ^ 123u32;
    let mut v1069: u32 = v1068 << 1 as u64;
    let mut v1070: u32 = v1069 & 358u32;
    let mut v1071: u32 = v1068.wrapping_add(1074807475u32);
    let mut v1072: u32 = v1071.wrapping_sub(v1070);
    let mut v1073: u32 = v1026 ^ 97u32;
    let mut v1074: u32 = v1026 ^ 171965889u32;
    let mut v1075: u32 = v1074.wrapping_add(1u32);
    let mut v1076: u32 = v1075 ^ 4280247263u32;
    let mut v1077: u32 = v1076.wrapping_add(v1073);
    let mut v1078: u32 = v1075 << 1 as u64;
    let mut v1079: u32 = v1078 & 339658686u32;
    let mut v1080: u32 = v1077.wrapping_add(v1079);
    let mut v1081: u32 = v1080 << 1 as u64;
    let mut v1082: u32 = v1081.wrapping_add(29440066u32);
    let mut v1083: u32 = v1082 & 1018354408u32;
    let mut v1084: u32 = v1080.wrapping_add(1597639061u32);
    let mut v1085: u32 = v1084.wrapping_sub(v1083);
    let mut v1086: u32 = v1031 as u32;
    let mut v1087: u64 = v1065 << 32 as u64;
    let mut v1088: u64 = v1087 | v1052;
    let mut v1089: u64 = v1088 >> 24 as u64;
    let mut v1090: u32 = v1089 as u32;
    let mut v1091: u32 = v1072 ^ 211299755u32;
    let mut v1092: u32 = v1091 << 1 as u64;
    let mut v1093: u32 = v1092 & 419432184u32;
    let mut v1094: u32 = v1091.wrapping_add(751899516u32);
    let mut v1095: u32 = v1094.wrapping_sub(v1093);
    let mut v1096: u32 = v1022 & 255u32;
    let mut v1097: u32 = v1096 ^ 49u32;
    let mut v1098: u32 = v1097 << 1 as u64;
    let mut v1099: u32 = v1098 & 22u32;
    let mut v1100: u32 = v1097.wrapping_add(3116299u32);
    let mut v1101: u32 = v1100.wrapping_sub(v1099);
    let mut v1102: u32 = v1095 ^ 1616477344u32;
    let mut v1103: u64 = v1102 as u64;
    let mut v1104: u64 = v1103 << 2 as u64;
    let mut v1105: u64 = v1104.wrapping_add(v857);
    let mut v1106: u64 = temari_payload_read_sized::<4>(ctx, v1105);
    let mut v1107: u32 = v1106 as u32;
    let mut v1108: u32 = v1107 ^ 2894734276u32;
    let mut v1109: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1108 as u64
    } else {
        (v1108 as u64)
            << (16 as u64 & 31 as u64)
            | v1108 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1110: u32 = v1101 ^ 890922u32;
    let mut v1111: u32 = v1110 << 1 as u64;
    let mut v1112: u32 = v1111 & 4465582u32;
    let mut v1113: u32 = v1110.wrapping_add(834359767u32);
    let mut v1114: u32 = v1113.wrapping_sub(v1112);
    let mut v1115: u32 = v1114 ^ 832128196u32;
    let mut v1116: u64 = v1115 as u64;
    let mut v1117: u64 = v1116 << 2 as u64;
    let mut v1118: u64 = v1117.wrapping_add(v857);
    let mut v1119: u64 = temari_payload_read_sized::<4>(ctx, v1118);
    let mut v1120: u32 = v1119 as u32;
    let mut v1121: u32 = v1085 ^ v1086;
    let mut v1122: u32 = v1121 ^ 3015495274u32;
    let mut v1123: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1122 as u64
    } else {
        (v1122 as u64)
            << (24 as u64 & 31 as u64)
            | v1122 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1124: u32 = v1109 ^ v1120;
    let mut v1125: u32 = v1124 ^ v1123;
    let mut v1126: u32 = v1125 ^ v1090;
    let mut v1127: u32 = v1126 ^ v1006;
    let mut v1128: u32 = v1127 ^ v1011;
    let mut v1129: u32 = v1128 ^ 1u32;
    let mut v1130: u64 = v1129 as u64;
    (*s).v1131 = (*s)
        .v6
        .wrapping_add(18446744073709551336 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1131, v1130);
    let mut v1133: u32 = v1128 ^ 13898309u32;
    let mut v1134: u32 = v1133 ^ v1019;
    let mut v1135: u64 = v1134 as u64;
    let mut v1136: u32 = (v1134 as u64 >> 16 as u64)
        as u32;
    let mut v1137: u32 = v1136 & 255u32;
    let mut v1138: u32 = v1137 ^ 201u32;
    let mut v1139: u32 = v1138 << 1 as u64;
    let mut v1140: u32 = v1139 & 476u32;
    let mut v1141: u32 = v1138.wrapping_add(3130435054u32);
    let mut v1142: u32 = v1141.wrapping_sub(v1140);
    let mut v1143: u32 = v1142 ^ 957494470u32;
    let mut v1144: u32 = v1143 << 1 as u64;
    let mut v1145: u32 = v1144 & 33557496u32;
    let mut v1146: u32 = v1143.wrapping_add(555296252u32);
    let mut v1147: u32 = v1146.wrapping_sub(v1145);
    let mut v1148: u32 = v1147 ^ 2728244451u32;
    let mut v1149: u64 = v1148 as u64;
    let mut v1150: u64 = v1149 << 2 as u64;
    let mut v1151: u64 = v1150.wrapping_add((*s).v844);
    let mut v1152: u64 = temari_payload_read_sized::<4>(ctx, v1151);
    let mut v1153: u32 = v1127 ^ 3168285412u32;
    let mut v1154: u64 = v1153 as u64;
    (*s).v1155 = (*s)
        .v6
        .wrapping_add(18446744073709550680 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1155, v1154);
    let mut v1157: u32 = v1133 ^ v1021;
    let mut v1158: u64 = v1157 as u64;
    (*s).v1159 = (*s)
        .v6
        .wrapping_add(18446744073709551024 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1159, v1158);
    (*s).v1161 = (*s)
        .v6
        .wrapping_add(18446744073709551528 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1161, v1135);
    let mut v1163: u64 = temari_payload_read_sized::<8>(ctx, (*s).v873);
    (*s).v1164 = v1163
        .wrapping_add(18446744072050851757 as u64);
    let mut v1165: u32 = (v1134 as u64 >> 22 as u64)
        as u32;
    let mut v1166: u32 = v1165 & 1020u32;
    let mut v1167: u32 = v1166 ^ 936u32;
    let mut v1168: u64 = v1167 as u64;
    let mut v1169: u64 = (*s).v1164.wrapping_add(v1168);
    let mut v1170: u64 = temari_payload_read_sized::<4>(ctx, v1169);
    let mut v1171: u32 = v1152 as u32;
    let mut v1172: u32 = v1171 & 4294959103u32;
    let mut v1173: u32 = v1172 ^ 256775363u32;
    let mut v1174: u32 = v1173 << 1 as u64;
    let mut v1175: u32 = v1174 & 1954u32;
    let mut v1176: u32 = v1173.wrapping_add(977u32);
    let mut v1177: u32 = v1176.wrapping_sub(v1175);
    let mut v1178: u32 = v1177 ^ 287u32;
    let mut v1179: u32 = v1178.wrapping_add(1046169430u32);
    let mut v1180: u32 = v1178 << 1 as u64;
    let mut v1181: u32 = v1180 & 2092338860u32;
    let mut v1182: u32 = v1179.wrapping_sub(v1181);
    let mut v1183: u32 = v1171 & 8192u32;
    let mut v1184: u32 = v1183 << 1 as u64;
    let mut v1185: u32 = v1184 ^ 16384u32;
    let mut v1186: u32 = v1183.wrapping_add(4294959104u32);
    let mut v1187: u32 = v1186.wrapping_add(v1185);
    let mut v1188: u32 = v1137 ^ 163u32;
    let mut v1189: u32 = v1188 << 1 as u64;
    let mut v1190: u32 = v1189 & 306u32;
    let mut v1191: u32 = v1188.wrapping_add(56985u32);
    let mut v1192: u32 = v1191.wrapping_sub(v1190);
    let mut v1193: u32 = v1192 ^ 1072857u32;
    let mut v1194: u32 = v1193 << 1 as u64;
    let mut v1195: u32 = v1194 & 176u32;
    let mut v1196: u32 = v1193.wrapping_add(435047512u32);
    let mut v1197: u32 = v1196.wrapping_sub(v1195);
    let mut v1198: u32 = v1197 ^ 331428299u32;
    let mut v1199: u32 = v1198.wrapping_add(1u32);
    let mut v1200: u32 = v1199 << 1 as u64;
    let mut v1201: u32 = v1200 & 2137488884u32;
    let mut v1202: u32 = v1137 ^ 136u32;
    let mut v1203: u32 = v1202 << 1 as u64;
    let mut v1204: u32 = v1203 & 260u32;
    let mut v1205: u32 = v1202.wrapping_add(284497794u32);
    let mut v1206: u32 = v1205.wrapping_sub(v1204);
    let mut v1207: u32 = v1206 ^ 1291671242u32;
    let mut v1208: u32 = v1207 << 1 as u64;
    let mut v1209: u32 = v1208 & 2147484766u32;
    let mut v1210: u32 = v1207.wrapping_add(1089897007u32);
    let mut v1211: u32 = v1210.wrapping_sub(v1209);
    let mut v1212: u32 = v1211 ^ 486458175u32;
    let mut v1213: u32 = v1199 ^ 2142486266u32;
    let mut v1214: u32 = v1212.wrapping_add(2152481030u32);
    let mut v1215: u32 = v1214.wrapping_add(v1213);
    let mut v1216: u32 = v1215.wrapping_add(v1201);
    let mut v1217: u32 = v1216 << 1 as u64;
    let mut v1218: u32 = v1217 & 2137499610u32;
    let mut v1219: u32 = v1216 ^ 2142491629u32;
    let mut v1220: u32 = v1218.wrapping_add(v1219);
    let mut v1221: u32 = v1220.wrapping_add(2152475667u32);
    let mut v1222: u32 = v1221 & v1187;
    let mut v1223: u32 = v1222 << 1 as u64;
    let mut v1224: u32 = v1223 & 1492082172u32;
    let mut v1225: u8 = ((v1222 == v1224) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v1226: u32 = v1185 | v1183;
    let mut v1227: u32 = v1226.wrapping_add(1610604223u32);
    let mut v1228: u32 = v1220.wrapping_sub(v1227);
    let mut v1229: u32 = v1228 << 1 as u64;
    let mut v1230: u32 = v1229.wrapping_add(9983396u32);
    let mut v1231: u32 = v1230 & 323057322u32;
    let mut v1232: u32 = v1228.wrapping_add(3924616743u32);
    let mut v1233: u32 = v1232.wrapping_sub(v1231);
    let mut v1234: u32 = v1220.wrapping_add(v1227);
    let mut v1235: u32 = v1234 << 1 as u64;
    let mut v1236: u32 = v1235.wrapping_add(9984680u32);
    let mut v1237: u32 = v1236 & 323057322u32;
    let mut v1238: u32 = v1234.wrapping_add(703391913u32);
    let mut v1239: u32 = v1238.wrapping_sub(v1237);
    let mut v1240: u32 = v1170 as u32;
    let mut v1241: u32 = v1240 ^ 2756522325u32;
    let mut v1242: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1241 as u64
    } else {
        (v1241 as u64)
            << (24 as u64 & 31 as u64)
            | v1241 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1243: u32 = v1134 & 255u32;
    let mut v1244: u32 = v1243 ^ 227u32;
    let mut v1245: u32 = v1244 << 1 as u64;
    let mut v1246: u32 = v1245 & 462u32;
    let mut v1247: u32 = v1244.wrapping_add(3290599u32);
    let mut v1248: u32 = v1247.wrapping_sub(v1246);
    let mut v1249: u32 = v1248 ^ 5814055u32;
    let mut v1250: u32 = v1249 << 1 as u64;
    let mut v1251: u32 = v1250 & 5505762u32;
    let mut v1252: u32 = v1249.wrapping_add(985555313u32);
    let mut v1253: u32 = v1252.wrapping_sub(v1251);
    let mut v1254: u32 = v1253 ^ 987030463u32;
    let mut v1255: u64 = v1254 as u64;
    (*s).v1256 = v1134 ^ 1467929652u32;
    let mut v1257: u32 = if v1225 as i32 != 0 {
        v1239
    } else {
        v1233
    };
    let mut v1258: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1161);
    let mut v1259: u32 = v1258 as u32;
    let mut v1260: u32 = (v1259 as u64 >> 8 as u64)
        as u32;
    let mut v1261: u32 = v1260 & 255u32;
    let mut v1262: u32 = v1261 ^ 136u32;
    let mut v1263: u32 = v1262 << 1 as u64;
    let mut v1264: u32 = v1263 & 490u32;
    let mut v1265: u32 = v1262.wrapping_add(1676432885u32);
    let mut v1266: u32 = v1265.wrapping_sub(v1264);
    let mut v1267: u32 = v1266 ^ 715397075u32;
    let mut v1268: u32 = v1267 << 1 as u64;
    let mut v1269: u32 = v1268 & 2148534884u32;
    let mut v1270: u32 = v1267.wrapping_add(1648006450u32);
    let mut v1271: u32 = v1270.wrapping_sub(v1269);
    let mut v1272: u32 = v1261 ^ 67u32;
    let mut v1273: u32 = v1272 << 1 as u64;
    let mut v1274: u32 = v1273 & 184u32;
    let mut v1275: u32 = v1272.wrapping_add(843875932u32);
    let mut v1276: u32 = v1275.wrapping_sub(v1274);
    let mut v1277: u32 = v1276 ^ 407692376u32;
    let mut v1278: u32 = v1277 << 1 as u64;
    let mut v1279: u32 = v1278 & 335594394u32;
    let mut v1280: u32 = v1277.wrapping_add(176518605u32);
    let mut v1281: u32 = v1280.wrapping_sub(v1279);
    let mut v1282: u32 = v1261 ^ 17u32;
    let mut v1283: u32 = v1282 << 1 as u64;
    let mut v1284: u32 = v1283 & 356u32;
    let mut v1285: u32 = v1282.wrapping_add(653396402u32);
    let mut v1286: u32 = v1285.wrapping_sub(v1284);
    let mut v1287: u32 = v1286 ^ 125307314u32;
    let mut v1288: u32 = v1287 << 1 as u64;
    let mut v1289: u32 = v1288 & 17828358u32;
    let mut v1290: u32 = v1287.wrapping_add(251262211u32);
    let mut v1291: u32 = v1290.wrapping_sub(v1289);
    let mut v1292: u32 = v1271 ^ 558705336u32;
    let mut v1293: u32 = v1292.wrapping_add(1u32);
    let mut v1294: u32 = v1293 ^ 2080338877u32;
    let mut v1295: u32 = v1291 ^ 796128662u32;
    let mut v1296: u32 = v1293 << 1 as u64;
    let mut v1297: u32 = v1296 & 2013194106u32;
    let mut v1298: u32 = v1295.wrapping_add(2214628419u32);
    let mut v1299: u32 = v1298.wrapping_add(v1294);
    let mut v1300: u32 = v1299.wrapping_add(v1297);
    let mut v1301: u32 = v1300 << 1 as u64;
    let mut v1302: u32 = v1301 & 1986899164u32;
    let mut v1303: u32 = v1281 ^ 545593120u32;
    let mut v1304: u64 = v1303 as u64;
    let mut v1305: u32 = v1300.wrapping_add(993449582u32);
    let mut v1306: u32 = v1305.wrapping_sub(v1302);
    let mut v1307: u64 = v1304 << 2 as u64;
    let mut v1308: u64 = v1307.wrapping_add((*s).v844);
    let mut v1309: u64 = temari_payload_read_sized::<4>(ctx, v1308);
    let mut v1310: u32 = v1309 as u32;
    let mut v1311: u64 = v1255 << 2 as u64;
    let mut v1312: u64 = v1311.wrapping_add((*s).v1164);
    let mut v1313: u64 = temari_payload_read_sized::<4>(ctx, v1312);
    let mut v1314: u32 = v1313 as u32;
    let mut v1315: u32 = v1242 ^ v1314;
    let mut v1316: u32 = v1306 ^ v1310;
    let mut v1317: u32 = v1316 ^ 3604182384u32;
    let mut v1318: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1317 as u64
    } else {
        (v1317 as u64)
            << (8 as u64 & 31 as u64)
            | v1317 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1319: u32 = v1315 ^ v1318;
    let mut v1320: u32 = v1182 ^ v1257;
    let mut v1321: u32 = v1320 ^ 3578816784u32;
    let mut v1322: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1321 as u64
    } else {
        (v1321 as u64)
            << (16 as u64 & 31 as u64)
            | v1321 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1323: u32 = v1319 ^ v1322;
    let mut v1324: u32 = v1323 ^ v1153;
    let mut v1325: u64 = v1324 as u64;
    (*s).v1326 = (*s)
        .v6
        .wrapping_add(18446744073709551184 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1326, v1325);
    (*s).v1328 = v1324 ^ 4276204485u32;
    let mut v1329: u32 = (*s).v1328 ^ v1133;
    let mut v1330: u64 = v1329 as u64;
    (*s).v1331 = (*s)
        .v6
        .wrapping_add(18446744073709551200 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1331, v1330);
    (*s).v1333 = v1329 ^ 821463572u32;
    let mut v1334: u32 = (*s).v1333 ^ v1157;
    let mut v1335: u64 = v1334 as u64;
    (*s).v1336 = (*s)
        .v6
        .wrapping_add(18446744073709551264 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1336, v1335);
    let mut v1338: u32 = v1334 ^ 3566020917u32;
    let mut v1339: u64 = v1338 as u64;
    (*s).v1340 = (*s)
        .v6
        .wrapping_add(18446744073709551424 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1340, v1339);
    let mut v1342: u32 = v1338 ^ (*s).v1256;
    let mut v1343: u64 = v1342 as u64;
    let mut v1344: u32 = (v1342 as u64 >> 8 as u64)
        as u32;
    let mut v1345: u32 = v1344 & 255u32;
    let mut v1346: u32 = v1345 ^ 95u32;
    let mut v1347: u32 = v1346 << 1 as u64;
    let mut v1348: u32 = v1347 & 140u32;
    let mut v1349: u32 = v1346.wrapping_add(2515634758u32);
    let mut v1350: u32 = v1349.wrapping_sub(v1348);
    let mut v1351: u64 = temari_payload_read_sized::<8>(ctx, (*s).v688);
    let mut v1352: u32 = v1351 as u32;
    let mut v1353: u32 = v1352 & 24u32;
    let mut v1354: u32 = v1353 ^ 24u32;
    let mut v1355: u32 = v1354 << 1 as u64;
    let mut v1356: u32 = v1355 & 16u32;
    let mut v1357: u32 = v1354.wrapping_sub(v1356);
    let mut v1358: u32 = v1357 << 1 as u64;
    let mut v1359: u32 = v1358.wrapping_add(26u32);
    let mut v1360: u32 = v1359 & 16u32;
    let mut v1361: u32 = v1350 ^ 896632396u32;
    let mut v1362: u32 = v1361 << 1 as u64;
    let mut v1363: u32 = v1362 & 16783682u32;
    let mut v1364: u32 = v1361.wrapping_add(2684124321u32);
    let mut v1365: u32 = v1364.wrapping_sub(v1363);
    let mut v1366: u32 = v1365 ^ 1065119883u32;
    let mut v1367: u64 = v1366 as u64;
    let mut v1368: u64 = v1367 << 2 as u64;
    let mut v1369: u64 = v1368.wrapping_add((*s).v1164);
    let mut v1370: u64 = temari_payload_read_sized::<4>(ctx, v1369);
    let mut v1371: u64 = v1370 & (4294967295 as u64);
    let mut v1372: u64 = v1371 ^ (2756522325 as u64);
    let mut v1373: u32 = v1357 | 4u32;
    let mut v1374: u32 = v1373.wrapping_sub(v1360);
    let mut v1375: u32 = v1374 & 28u32;
    let mut v1376: u32 = v1375 ^ 12u32;
    let mut v1377: u64 = v1376 as u64;
    let mut v1378: u64 = v1372 >> v1377;
    let mut v1379: u64 = v1378 << 1 as u64;
    let mut v1380: u64 = v1379 & (3833576318 as u64);
    let mut v1381: u64 = v1378
        .wrapping_add(1916788159 as u64);
    let mut v1382: u64 = v1381.wrapping_sub(v1380);
    let mut v1383: u64 = v1382 ^ (1916788159 as u64);
    let mut v1384: u32 = v1375 ^ 20u32;
    let mut v1385: u64 = v1384 as u64;
    let mut v1386: u64 = v1383 >> v1385;
    let mut v1387: u32 = v1386 as u32;
    let mut v1388: u32 = (v1342 as u64 >> 24 as u64)
        as u32;
    let mut v1389: u32 = v1388 ^ 171965890u32;
    let mut v1390: u32 = v1389.wrapping_add(1u32);
    let mut v1391: u32 = v1390 ^ 2061301739u32;
    let mut v1392: u32 = v1388 ^ 98u32;
    let mut v1393: u32 = v1370 as u32;
    let mut v1394: u32 = v1393 << 8 as u64;
    let mut v1395: u32 = v1394 ^ 1295078656u32;
    let mut v1396: u32 = v1395 << 1 as u64;
    let mut v1397: u32 = v1396 & 3885619200u32;
    let mut v1398: u32 = v1395.wrapping_add(1942809674u32);
    let mut v1399: u32 = v1398.wrapping_sub(v1397);
    let mut v1400: u32 = v1387 << 1 as u64;
    let mut v1401: u32 = v1400 & 34u32;
    let mut v1402: u32 = v1387.wrapping_sub(v1401);
    let mut v1403: u32 = v1402.wrapping_add(273u32);
    let mut v1404: u32 = v1403 & 255u32;
    let mut v1405: u32 = v1404 ^ 2u32;
    let mut v1406: u32 = v1403 << 1 as u64;
    let mut v1407: u32 = v1406 & 194u32;
    let mut v1408: u32 = v1405.wrapping_sub(v1407);
    let mut v1409: u32 = v1408.wrapping_add(2275703137u32);
    let mut v1410: u32 = v1409 ^ 262426739u32;
    let mut v1411: u32 = v1410 << 1 as u64;
    let mut v1412: u32 = v1411 & 23986u32;
    let mut v1413: u32 = v1410.wrapping_add(1455816409u32);
    let mut v1414: u32 = v1413.wrapping_sub(v1412);
    let mut v1415: u32 = v1399 ^ 1942809674u32;
    let mut v1416: u32 = v1414 ^ 3737507800u32;
    let mut v1417: u32 = v1416 | v1415;
    let mut v1418: u32 = v1417 << 1 as u64;
    let mut v1419: u32 = v1418 & 3721218384u32;
    let mut v1420: u32 = v1417.wrapping_add(1860609192u32);
    (*s).v1421 = v1420.wrapping_sub(v1419);
    let mut v1422: u32 = v1390 << 1 as u64;
    let mut v1423: u32 = v1422 & 339341270u32;
    let mut v1424: u32 = v1392.wrapping_add(2233665557u32);
    let mut v1425: u32 = v1424.wrapping_add(v1391);
    let mut v1426: u32 = v1425.wrapping_add(v1423);
    let mut v1427: u32 = v1426 << 1 as u64;
    let mut v1428: u32 = v1427 & 1192054464u32;
    let mut v1429: u32 = v1426.wrapping_add(1669769056u32);
    (*s).v1430 = v1429.wrapping_sub(v1428);
    let mut v1431: u32 = v1388 << 2 as u64;
    let mut v1432: u32 = v1431 ^ 304u32;
    let mut v1433: u64 = v1432 as u64;
    let mut v1434: u64 = (*s).v844.wrapping_add(v1433);
    let mut v1435: u64 = temari_payload_read_sized::<4>(ctx, v1434);
    (*s).v1436 = v1435 as u32;
    let mut v1437: u32 = v1342 & 255u32;
    let mut v1438: u32 = v1437 ^ 8u32;
    let mut v1439: u32 = v1438 << 1 as u64;
    let mut v1440: u32 = v1439 & 154u32;
    let mut v1441: u32 = v1438.wrapping_add(3342048333u32);
    (*s).v1442 = v1441.wrapping_sub(v1440);
    let mut v1443: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550936 as u64);
    temari_payload_write_sized::<4>(ctx, v1443, v1343);
    let mut v1445: u32 = (v1342 as u64 >> 16 as u64)
        as u32;
    (*s).v1446 = v1445 & 255u32;
    (*s).v1447 = (*s).v1446 ^ 18u32;
    let mut v1448: u32 = (*s).v1447 << 1 as u64;
    (*s).v1449 = v1448 & 52u32;
    return 1 as u32;
}
#[inline]
pub(crate) unsafe fn temari_payload_block_3fce92_chunk_1(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3fce92_state,
) -> u32 {
    let mut v1450: u32 = (*s).v1447.wrapping_add(1556774426u32);
    let mut v1451: u32 = v1450.wrapping_sub((*s).v1449);
    let mut v1452: u32 = v1451 ^ 470445866u32;
    let mut v1453: u32 = v1452 << 1 as u64;
    let mut v1454: u32 = v1453 & 16787052u32;
    let mut v1455: u32 = v1452.wrapping_add(1031935798u32);
    let mut v1456: u32 = v1455.wrapping_sub(v1454);
    let mut v1457: u32 = (*s).v1446 ^ 212u32;
    let mut v1458: u32 = v1457 << 1 as u64;
    let mut v1459: u32 = v1458 & 466u32;
    let mut v1460: u32 = v1457.wrapping_add(2299885033u32);
    let mut v1461: u32 = v1460.wrapping_sub(v1459);
    let mut v1462: u32 = v1461 ^ 156599800u32;
    let mut v1463: u32 = v1462 << 1 as u64;
    let mut v1464: u32 = v1463 & 8449538u32;
    let mut v1465: u32 = v1462.wrapping_add(2915727105u32);
    let mut v1466: u32 = v1465.wrapping_sub(v1464);
    let mut v1467: u32 = v1456 ^ 2004745006u32;
    let mut v1468: u32 = v1467.wrapping_add(1u32);
    let mut v1469: u32 = v1468 ^ 617592438u32;
    let mut v1470: u32 = v1466 ^ 764053342u32;
    let mut v1471: u32 = v1469.wrapping_add(v1470);
    let mut v1472: u32 = v1468 << 1 as u64;
    let mut v1473: u32 = v1472 & 1235184876u32;
    let mut v1474: u32 = v1471.wrapping_add(v1473);
    let mut v1475: u32 = v1474 << 1 as u64;
    let mut v1476: u32 = v1475.wrapping_add(912298772u32);
    let mut v1477: u32 = v1476 & 1156258708u32;
    let mut v1478: u32 = (*s).v1446 ^ 166u32;
    let mut v1479: u32 = v1478 << 1 as u64;
    let mut v1480: u32 = v1479 & 232u32;
    let mut v1481: u32 = v1478.wrapping_add(3594327924u32);
    let mut v1482: u32 = v1481.wrapping_sub(v1480);
    let mut v1483: u32 = v1474.wrapping_add(4255504212u32);
    let mut v1484: u32 = v1483.wrapping_sub(v1477);
    let mut v1485: u32 = v1482 ^ 1444558706u32;
    let mut v1486: u32 = v1485.wrapping_add(4138360832u32);
    let mut v1487: u32 = v1486 ^ 1993441300u32;
    let mut v1488: u64 = v1487 as u64;
    let mut v1489: u64 = v1488 << 2 as u64;
    let mut v1490: u64 = v1489.wrapping_add((*s).v844);
    let mut v1491: u64 = temari_payload_read_sized::<4>(ctx, v1490);
    let mut v1492: u32 = v1491 as u32;
    let mut v1493: u32 = (*s).v1442 ^ 53727077u32;
    let mut v1494: u32 = v1493 << 1 as u64;
    let mut v1495: u32 = v1494 & 2281709570u32;
    let mut v1496: u32 = v1493.wrapping_add(3611930625u32);
    let mut v1497: u32 = v1496.wrapping_sub(v1495);
    let mut v1498: u32 = v1497 ^ 323609588u32;
    let mut v1499: u64 = v1498 as u64;
    let mut v1500: u64 = v1499 << 2 as u64;
    let mut v1501: u64 = v1500.wrapping_add((*s).v1164);
    let mut v1502: u64 = temari_payload_read_sized::<4>(ctx, v1501);
    let mut v1503: u32 = v1502 as u32;
    let mut v1504: u32 = (*s).v1430 ^ (*s).v1436;
    let mut v1505: u32 = v1504 ^ 2388853886u32;
    let mut v1506: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1505 as u64
    } else {
        (v1505 as u64)
            << (24 as u64 & 31 as u64)
            | v1505 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1507: u32 = v1484 ^ v1492;
    let mut v1508: u32 = v1507 ^ 3482332884u32;
    let mut v1509: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1508 as u64
    } else {
        (v1508 as u64)
            << (16 as u64 & 31 as u64)
            | v1508 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1510: u32 = (*s).v1421 ^ v1503;
    let mut v1511: u32 = v1510 ^ v1506;
    let mut v1512: u32 = v1511 ^ v1509;
    let mut v1513: u32 = v1512 ^ (*s).v1328;
    let mut v1514: u64 = v1513 as u64;
    (*s).v1515 = (*s)
        .v6
        .wrapping_add(18446744073709550776 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1515, v1514);
    let mut v1517: u32 = v1513 ^ 2062851808u32;
    let mut v1518: u32 = v1517 ^ (*s).v1333;
    let mut v1519: u64 = v1518 as u64;
    let mut v1520: u32 = v1518 ^ (*s).v1256;
    let mut v1521: u64 = v1520 as u64;
    (*s).v1522 = (*s)
        .v6
        .wrapping_add(18446744073709550912 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1522, v1519);
    let mut v1524: u32 = (v1520 as u64 >> 8 as u64)
        as u32;
    let mut v1525: u32 = v1524 & 255u32;
    let mut v1526: u32 = v1525 ^ 228u32;
    let mut v1527: u32 = v1526 << 1 as u64;
    let mut v1528: u32 = v1527 & 386u32;
    let mut v1529: u32 = v1526.wrapping_add(84432321u32);
    let mut v1530: u32 = v1529.wrapping_sub(v1528);
    let mut v1531: u32 = v1520 & 255u32;
    let mut v1532: u32 = v1531 ^ 4286445951u32;
    let mut v1533: u32 = v1520 << 1 as u64;
    let mut v1534: u32 = v1533 & 82u32;
    let mut v1535: u32 = v1532.wrapping_add(v1534);
    let mut v1536: u32 = v1531 ^ 139u32;
    let mut v1537: u32 = v1536 << 1 as u64;
    let mut v1538: u32 = v1537 & 252u32;
    let mut v1539: u32 = v1536.wrapping_add(83237502u32);
    let mut v1540: u32 = v1539.wrapping_sub(v1538);
    let mut v1541: u32 = v1540 ^ 15159806u32;
    let mut v1542: u32 = v1541 << 1 as u64;
    let mut v1543: u32 = v1542 & 4354u32;
    let mut v1544: u32 = v1541.wrapping_add(1667640449u32);
    let mut v1545: u32 = v1544.wrapping_sub(v1543);
    let mut v1546: u32 = v1545 ^ 2559088748u32;
    let mut v1547: u32 = v1546.wrapping_add(1u32);
    let mut v1548: u32 = v1547 ^ 4287069949u32;
    let mut v1549: u32 = v1548.wrapping_add(v1535);
    let mut v1550: u32 = v1547 << 1 as u64;
    let mut v1551: u32 = v1550 & 4279172602u32;
    let mut v1552: u32 = v1549.wrapping_add(v1551);
    let mut v1553: u32 = v1552 << 1 as u64;
    let mut v1554: u32 = v1553.wrapping_add(32837556u32);
    let mut v1555: u32 = v1554 & 2181507666u32;
    let mut v1556: u32 = v1552.wrapping_add(1107172611u32);
    let mut v1557: u32 = v1556.wrapping_sub(v1555);
    let mut v1558: u32 = v1557 ^ 3204213463u32;
    let mut v1559: u32 = v1558.wrapping_add(v1535);
    let mut v1560: u32 = (v1520 as u64 >> 16 as u64)
        as u32;
    let mut v1561: u32 = v1560 & 255u32;
    let mut v1562: u32 = v1561 ^ 253u32;
    let mut v1563: u32 = v1562 << 1 as u64;
    let mut v1564: u32 = v1563 & 74u32;
    let mut v1565: u32 = v1562.wrapping_add(452985125u32);
    let mut v1566: u32 = v1565.wrapping_sub(v1564);
    let mut v1567: u32 = v1566 ^ 2269251963u32;
    let mut v1568: u32 = v1567 << 1 as u64;
    let mut v1569: u32 = v1568 & 285088982u32;
    let mut v1570: u32 = v1567.wrapping_add(2860453483u32);
    let mut v1571: u32 = v1570.wrapping_sub(v1569);
    let mut v1572: u32 = v1561 ^ 52u32;
    let mut v1573: u32 = v1572 << 1 as u64;
    let mut v1574: u32 = v1573 & 442u32;
    let mut v1575: u32 = v1572.wrapping_add(3414015965u32);
    let mut v1576: u32 = v1575.wrapping_sub(v1574);
    let mut v1577: u32 = v1576 ^ 1803411423u32;
    let mut v1578: u32 = v1577 << 1 as u64;
    let mut v1579: u32 = v1578 & 10432u32;
    let mut v1580: u32 = v1577.wrapping_add(3500020832u32);
    let mut v1581: u32 = v1580.wrapping_sub(v1579);
    let mut v1582: u32 = v1561 ^ 10u32;
    let mut v1583: u32 = v1582 << 1 as u64;
    let mut v1584: u32 = v1583 & 364u32;
    let mut v1585: u32 = v1582.wrapping_add(383015350u32);
    let mut v1586: u32 = v1585.wrapping_sub(v1584);
    let mut v1587: u32 = v1586 ^ 112565662u32;
    let mut v1588: u32 = v1587 << 1 as u64;
    let mut v1589: u32 = v1588 & 4296998u32;
    let mut v1590: u32 = v1587.wrapping_add(1093060755u32);
    let mut v1591: u32 = v1590.wrapping_sub(v1589);
    let mut v1592: u32 = v1571 ^ 1006828536u32;
    let mut v1593: u32 = v1592.wrapping_add(1u32);
    let mut v1594: u32 = v1593 ^ 4292736703u32;
    let mut v1595: u32 = v1591 ^ 1363610657u32;
    let mut v1596: u32 = v1594.wrapping_add(v1595);
    let mut v1597: u32 = v1593 << 1 as u64;
    let mut v1598: u32 = v1597 & 2143022462u32;
    let mut v1599: u32 = v1596.wrapping_add(v1598);
    let mut v1600: u32 = v1599 << 1 as u64;
    let mut v1601: u32 = v1600.wrapping_add(4461186u32);
    let mut v1602: u32 = v1601 & 2094375890u32;
    let mut v1603: u32 = v1581 ^ 1889432808u32;
    let mut v1604: u64 = v1603 as u64;
    let mut v1605: u32 = v1599.wrapping_add(1049418538u32);
    let mut v1606: u32 = v1605.wrapping_sub(v1602);
    let mut v1607: u64 = v1604 << 2 as u64;
    let mut v1608: u64 = v1607.wrapping_add((*s).v844);
    let mut v1609: u64 = temari_payload_read_sized::<4>(ctx, v1608);
    let mut v1610: u32 = v1609 as u32;
    let mut v1611: u32 = v1525 ^ 5u32;
    let mut v1612: u32 = v1611 << 1 as u64;
    let mut v1613: u32 = v1612 & 318u32;
    let mut v1614: u32 = v1611.wrapping_add(1522579359u32);
    let mut v1615: u32 = v1614.wrapping_sub(v1613);
    let mut v1616: u32 = v1615 ^ 467702461u32;
    let mut v1617: u32 = v1616 << 1 as u64;
    let mut v1618: u32 = v1617 & 2147496316u32;
    let mut v1619: u32 = v1616.wrapping_sub(v1618);
    let mut v1620: u32 = v1619.wrapping_add(1985927358u32);
    let mut v1621: u32 = v1620 << 1 as u64;
    let mut v1622: u32 = v1621 ^ 1862138522u32;
    let mut v1623: u32 = v1622 << 1 as u64;
    let mut v1624: u32 = v1623 & 36u32;
    let mut v1625: u32 = v1622.wrapping_sub(v1624);
    let mut v1626: u32 = v1625.wrapping_add(18u32);
    let mut v1627: u32 = v1530 ^ 550146u32;
    let mut v1628: u32 = v1627 << 1 as u64;
    let mut v1629: u32 = v1628 & 25102u32;
    let mut v1630: u32 = v1627.wrapping_add(1756016903u32);
    let mut v1631: u32 = v1630.wrapping_sub(v1629);
    let mut v1632: u32 = v1620 ^ 931069261u32;
    let mut v1633: u32 = v1632.wrapping_add(4123001439u32);
    let mut v1634: u32 = v1633 ^ 2752651907u32;
    let mut v1635: u32 = v1634.wrapping_add(v1632);
    let mut v1636: u32 = v1632 << 1 as u64;
    let mut v1637: u32 = v1636.wrapping_add(3951035582u32);
    let mut v1638: u32 = v1637 & 3084630776u32;
    let mut v1639: u32 = v1635.wrapping_sub(v1638);
    let mut v1640: u32 = v1626 & 190u32;
    let mut v1641: u32 = v1640 ^ 2146946861u32;
    let mut v1642: u32 = v1639.wrapping_add(v1641);
    let mut v1643: u32 = v1625 << 1 as u64;
    let mut v1644: u32 = v1643.wrapping_add(36u32);
    let mut v1645: u32 = v1644 & 124u32;
    let mut v1646: u32 = v1645 ^ 36u32;
    let mut v1647: u32 = v1642.wrapping_add(v1646);
    let mut v1648: u32 = v1647 << 1 as u64;
    let mut v1649: u32 = v1648.wrapping_add(132914300u32);
    let mut v1650: u32 = v1649 & 87855356u32;
    let mut v1651: u32 = v1631 ^ 1839890906u32;
    let mut v1652: u64 = v1651 as u64;
    let mut v1653: u32 = v1647.wrapping_add(3734263484u32);
    let mut v1654: u32 = v1653.wrapping_sub(v1650);
    let mut v1655: u64 = v1652 << 2 as u64;
    let mut v1656: u64 = v1655.wrapping_add((*s).v844);
    let mut v1657: u64 = temari_payload_read_sized::<4>(ctx, v1656);
    let mut v1658: u32 = v1657 as u32;
    let mut v1659: u32 = v1559 << 1 as u64;
    let mut v1660: u32 = v1659.wrapping_add(17042862u32);
    let mut v1661: u32 = v1660 & 1232397562u32;
    let mut v1662: u32 = v1559.wrapping_add(624720212u32);
    let mut v1663: u32 = v1662.wrapping_sub(v1661);
    (*s).v1664 = (*s)
        .v6
        .wrapping_add(18446744073709551088 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1664, v1521);
    let mut v1666: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v1667: u64 = v1666
        .wrapping_add(18446744073422037669 as u64);
    let mut v1668: u32 = (v1520 as u64 >> 22 as u64)
        as u32;
    let mut v1669: u32 = v1668 & 1020u32;
    let mut v1670: u32 = v1669 ^ 168u32;
    let mut v1671: u64 = v1670 as u64;
    let mut v1672: u64 = v1667.wrapping_add(v1671);
    let mut v1673: u64 = temari_payload_read_sized::<4>(ctx, v1672);
    let mut v1674: u32 = v1673 as u32;
    let mut v1675: u32 = v1674 ^ 2894734276u32;
    let mut v1676: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1675 as u64
    } else {
        (v1675 as u64)
            << (24 as u64 & 31 as u64)
            | v1675 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1677: u32 = v1663 ^ 616198900u32;
    let mut v1678: u64 = v1677 as u64;
    let mut v1679: u64 = v1678 << 2 as u64;
    let mut v1680: u64 = v1679.wrapping_add((*s).v1164);
    let mut v1681: u64 = temari_payload_read_sized::<4>(ctx, v1680);
    let mut v1682: u32 = v1681 as u32;
    let mut v1683: u32 = v1606 ^ v1610;
    let mut v1684: u32 = v1683 ^ 3549393655u32;
    let mut v1685: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1684 as u64
    } else {
        (v1684 as u64)
            << (16 as u64 & 31 as u64)
            | v1684 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1686: u32 = v1654 ^ v1658;
    let mut v1687: u32 = v1686 ^ 4017875808u32;
    let mut v1688: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1687 as u64
    } else {
        (v1687 as u64)
            << (8 as u64 & 31 as u64)
            | v1687 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1689: u32 = v1520 ^ 3822800226u32;
    let mut v1690: u32 = v1676 ^ v1682;
    let mut v1691: u32 = v1690 ^ v1685;
    let mut v1692: u32 = v1691 ^ v1688;
    let mut v1693: u32 = v1692 ^ v1517;
    let mut v1694: u32 = v1693 ^ 1183852023u32;
    let mut v1695: u64 = v1694 as u64;
    let mut v1696: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1340);
    let mut v1697: u32 = v1696 as u32;
    let mut v1698: u32 = v1694 ^ v1697;
    let mut v1699: u64 = v1698 as u64;
    let mut v1700: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551176 as u64);
    temari_payload_write_sized::<4>(ctx, v1700, v1699);
    let mut v1702: u32 = v1698 ^ v1689;
    let mut v1703: u64 = v1702 as u64;
    let mut v1704: u32 = (v1702 as u64 >> 8 as u64)
        as u32;
    let mut v1705: u32 = v1704 & 255u32;
    let mut v1706: u32 = v1705 ^ 114u32;
    let mut v1707: u32 = v1706 << 1 as u64;
    let mut v1708: u32 = v1707 & 350u32;
    let mut v1709: u32 = v1706.wrapping_add(948288175u32);
    let mut v1710: u32 = v1709.wrapping_sub(v1708);
    let mut v1711: u32 = v1702 & 255u32;
    (*s).v1712 = (*s)
        .v6
        .wrapping_add(18446744073709551248 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1712, v1703);
    let mut v1714: u32 = v1711 ^ 163u32;
    let mut v1715: u32 = v1714 << 1 as u64;
    let mut v1716: u32 = v1715 & 38u32;
    let mut v1717: u32 = v1714.wrapping_add(931473683u32);
    let mut v1718: u32 = v1717.wrapping_sub(v1716);
    let mut v1719: u32 = v1718 ^ 462235921u32;
    let mut v1720: u32 = v1719 << 1 as u64;
    let mut v1721: u32 = v1720 & 402656144u32;
    let mut v1722: u32 = v1719.wrapping_add(1584444872u32);
    let mut v1723: u32 = v1722.wrapping_sub(v1721);
    let mut v1724: u32 = (v1702 as u64 >> 16 as u64)
        as u32;
    let mut v1725: u32 = v1724 & 255u32;
    let mut v1726: u32 = v1725 ^ 221u32;
    let mut v1727: u32 = v1726 << 1 as u64;
    let mut v1728: u32 = v1727 & 236u32;
    let mut v1729: u32 = v1726.wrapping_sub(v1728);
    let mut v1730: u32 = v1729.wrapping_add(3859844214u32);
    let mut v1731: u32 = v1730 ^ 642811940u32;
    let mut v1732: u32 = v1729 << 1 as u64;
    let mut v1733: u32 = v1732.wrapping_add(236u32);
    let mut v1734: u32 = v1733 & 1062u32;
    let mut v1735: u32 = v1723 ^ 1920513451u32;
    let mut v1736: u64 = v1735 as u64;
    let mut v1737: u32 = (v1702 as u64 >> 22 as u64)
        as u32;
    let mut v1738: u32 = v1737 & 1020u32;
    let mut v1739: u32 = v1738 ^ 500u32;
    let mut v1740: u64 = v1739 as u64;
    let mut v1741: u64 = (*s).v1164.wrapping_add(v1740);
    let mut v1742: u64 = temari_payload_read_sized::<4>(ctx, v1741);
    let mut v1743: u32 = v1742 as u32;
    let mut v1744: u32 = v1743 ^ 2756522325u32;
    let mut v1745: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1744 as u64
    } else {
        (v1744 as u64)
            << (24 as u64 & 31 as u64)
            | v1744 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1746: u64 = v1736 << 2 as u64;
    let mut v1747: u64 = v1746.wrapping_add(v1667);
    let mut v1748: u64 = temari_payload_read_sized::<4>(ctx, v1747);
    let mut v1749: u32 = v1748 as u32;
    let mut v1750: u32 = v1745 ^ v1749;
    let mut v1751: u32 = v1731.wrapping_add(2257359379u32);
    let mut v1752: u32 = v1751.wrapping_sub(v1734);
    let mut v1753: u32 = v1752 ^ 1187813078u32;
    let mut v1754: u64 = v1753 as u64;
    let mut v1755: u64 = v1754 << 2 as u64;
    let mut v1756: u64 = v1755.wrapping_add(v1667);
    let mut v1757: u64 = temari_payload_read_sized::<4>(ctx, v1756);
    let mut v1758: u32 = v1757 as u32;
    let mut v1759: u32 = v1758 ^ 2894734276u32;
    let mut v1760: u32 = v1710 ^ 478644807u32;
    let mut v1761: u32 = v1760 << 1 as u64;
    let mut v1762: u32 = v1761 & 26010u32;
    let mut v1763: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1759 as u64
    } else {
        (v1759 as u64)
            << (16 as u64 & 31 as u64)
            | v1759 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1764: u32 = v1760.wrapping_add(15760077u32);
    let mut v1765: u32 = v1764.wrapping_sub(v1762);
    let mut v1766: u32 = v1750 ^ v1763;
    let mut v1767: u32 = v1765 ^ 619858454u32;
    let mut v1768: u64 = v1767 as u64;
    let mut v1769: u64 = v1768 << 2 as u64;
    let mut v1770: u64 = v1769.wrapping_add((*s).v1164);
    let mut v1771: u64 = temari_payload_read_sized::<4>(ctx, v1770);
    let mut v1772: u32 = v1771 as u32;
    let mut v1773: u32 = v1772 ^ 2756522325u32;
    let mut v1774: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1773 as u64
    } else {
        (v1773 as u64)
            << (8 as u64 & 31 as u64)
            | v1773 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1775: u32 = v1766 ^ v1774;
    (*s).v1776 = (*s)
        .v6
        .wrapping_add(18446744073709550952 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1776, v1695);
    let mut v1778: u32 = v1775 ^ v1694;
    let mut v1779: u64 = v1778 as u64;
    (*s).v1780 = (*s)
        .v6
        .wrapping_add(18446744073709551496 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1780, v1779);
    let mut v1782: u32 = v1694 ^ v1518;
    let mut v1783: u64 = v1782 as u64;
    (*s).v1784 = (*s)
        .v6
        .wrapping_add(18446744073709551240 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1784, v1783);
    let mut v1786: u32 = v1782 ^ 1295710056u32;
    let mut v1787: u64 = v1786 as u64;
    let mut v1788: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551368 as u64);
    temari_payload_write_sized::<4>(ctx, v1788, v1787);
    let mut v1790: u32 = v1786 ^ v1778;
    let mut v1791: u64 = v1790 as u64;
    (*s).v1792 = (*s)
        .v6
        .wrapping_add(18446744073709551352 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1792, v1791);
    let mut v1794: u32 = v1790 ^ 778975504u32;
    let mut v1795: u64 = v1794 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v688, v1795);
    let mut v1797: u32 = v1794 ^ v1689;
    let mut v1798: u64 = v1797 as u64;
    (*s).v1799 = (*s)
        .v6
        .wrapping_add(18446744073709551048 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1799, v1798);
    let mut v1801: u32 = (v1797 as u64 >> 8 as u64)
        as u32;
    let mut v1802: u32 = v1801 & 255u32;
    let mut v1803: u64 = v1802 as u64;
    (*s).v1804 = (*s)
        .v6
        .wrapping_add(18446744073709551216 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1804, v1803);
    (*s).v1806 = (*s)
        .v6
        .wrapping_add(18446744073709551072 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1806, v1803);
    let mut v1808: u32 = v1802 ^ 241u32;
    let mut v1809: u32 = v1808 << 1 as u64;
    let mut v1810: u32 = v1809 & 370u32;
    let mut v1811: u32 = v1808.wrapping_add(530007993u32);
    let mut v1812: u32 = v1811.wrapping_sub(v1810);
    let mut v1813: u64 = v1812 as u64;
    (*s).v1814 = (*s)
        .v6
        .wrapping_add(18446744073709551192 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1814, v1813);
    let mut v1816: u64 = temari_payload_read_sized::<8>(ctx, (*s).v443);
    let mut v1817: u64 = v1816
        .wrapping_add(6 as u64);
    let mut v1818: u64 = temari_payload_read_sized::<1>(ctx, v1817);
    let mut v1819: u64 = v1818 & (255 as u64);
    let mut v1820: u64 = v1819 ^ (84 as u64);
    let mut v1821: u64 = temari_payload_read_sized::<8>(ctx, (*s).v374);
    let mut v1822: u64 = v1821
        .wrapping_add(18446744073200742734 as u64);
    let mut v1823: u64 = v1822.wrapping_add(v1820);
    let mut v1824: u64 = temari_payload_read_sized::<1>(ctx, v1823);
    let mut v1825: u64 = v1824 >> 4 as u64;
    let mut v1826: u64 = v1825 & (4 as u64);
    let mut v1827: u64 = (100 as u64)
        .wrapping_sub(v1826);
    let mut v1828: u64 = v1827 & (68 as u64);
    let mut v1829: u64 = v1827 << 1 as u64;
    let mut v1830: u64 = v1829 & (8 as u64);
    let mut v1831: u64 = v1828
        .wrapping_add(12 as u64);
    let mut v1832: u64 = v1831.wrapping_sub(v1830);
    let mut v1833: u64 = v1832 ^ v1824;
    let mut v1834: u32 = v1833 as u32;
    let mut v1835: u32 = v1834 & 255u32;
    let mut v1836: u32 = v1835 ^ 190u32;
    let mut v1837: u64 = temari_payload_read_sized::<8>(ctx, (*s).v165);
    let mut v1838: u64 = v1837 ^ (63 as u64);
    let mut v1839: u64 = temari_payload_read_sized::<8>(ctx, (*s).v106);
    let mut v1840: u64 = v1839
        .wrapping_add(18446744072220461861 as u64);
    let mut v1841: u64 = v1840.wrapping_add(v1838);
    let mut v1842: u64 = temari_payload_read_sized::<1>(ctx, v1841);
    let mut v1843: u64 = v1842 ^ v1837;
    let mut v1844: u32 = v1843 as u32;
    let mut v1845: u32 = v1844 & 255u32;
    let mut v1846: u32 = v1845 ^ 109u32;
    let mut v1847: u64 = v1816
        .wrapping_add(10 as u64);
    let mut v1848: u64 = temari_payload_read_sized::<1>(ctx, v1847);
    let mut v1849: u64 = v1848 & (255 as u64);
    let mut v1850: u64 = v1849 ^ (45 as u64);
    let mut v1851: u64 = v1850.wrapping_add(v1840);
    let mut v1852: u64 = temari_payload_read_sized::<1>(ctx, v1851);
    let mut v1853: u64 = v1852 ^ v1848;
    let mut v1854: u32 = v1853 as u32;
    let mut v1855: u32 = v1854 & 255u32;
    let mut v1856: u32 = v1855 ^ 133u32;
    let mut v1857: u64 = v1816
        .wrapping_add(1 as u64);
    let mut v1858: u64 = temari_payload_read_sized::<1>(ctx, v1857);
    let mut v1859: u64 = v1858 & (255 as u64);
    let mut v1860: u64 = v1859 ^ (236 as u64);
    let mut v1861: u64 = v1860.wrapping_add(v1822);
    let mut v1862: u64 = temari_payload_read_sized::<1>(ctx, v1861);
    let mut v1863: u64 = v1862 >> 4 as u64;
    let mut v1864: u64 = v1863 & (4 as u64);
    let mut v1865: u64 = v1864 | (105 as u64);
    let mut v1866: u64 = v1865 ^ v1862;
    let mut v1867: u32 = v1866 as u32;
    let mut v1868: u32 = v1867 & 255u32;
    let mut v1869: u32 = v1868 ^ 87u32;
    let mut v1870: u64 = v1816
        .wrapping_add(8 as u64);
    let mut v1871: u64 = temari_payload_read_sized::<1>(ctx, v1870);
    let mut v1872: u64 = v1871 & (255 as u64);
    let mut v1873: u64 = v1872 ^ (44 as u64);
    let mut v1874: u64 = v1873.wrapping_add(v1840);
    let mut v1875: u64 = temari_payload_read_sized::<1>(ctx, v1874);
    let mut v1876: u64 = v1875 ^ v1871;
    let mut v1877: u32 = v1876 as u32;
    let mut v1878: u32 = v1877 & 255u32;
    let mut v1879: u32 = v1878 ^ 195u32;
    let mut v1880: u64 = temari_payload_read_sized::<8>(ctx, (*s).v343);
    let mut v1881: u64 = v1880 ^ (7 as u64);
    let mut v1882: u64 = v1881.wrapping_add(v1840);
    let mut v1883: u64 = temari_payload_read_sized::<1>(ctx, v1882);
    let mut v1884: u64 = v1883 ^ v1880;
    let mut v1885: u32 = v1884 as u32;
    let mut v1886: u32 = v1885 & 255u32;
    let mut v1887: u32 = v1886 ^ 118u32;
    let mut v1888: u64 = temari_payload_read_sized::<8>(ctx, (*s).v448);
    let mut v1889: u64 = v1888 ^ (248 as u64);
    let mut v1890: u64 = v1889.wrapping_add(v1822);
    let mut v1891: u64 = temari_payload_read_sized::<1>(ctx, v1890);
    let mut v1892: u64 = v1891 >> 4 as u64;
    let mut v1893: u64 = v1892 & (4 as u64);
    let mut v1894: u64 = v1893 | (24 as u64);
    let mut v1895: u64 = v1891 & (255 as u64);
    let mut v1896: u64 = v1894 ^ v1895;
    let mut v1897: u64 = v1896 ^ (22 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v343, v1897);
    let mut v1899: u64 = v1816
        .wrapping_add(3 as u64);
    let mut v1900: u64 = temari_payload_read_sized::<1>(ctx, v1899);
    let mut v1901: u64 = v1900 & (255 as u64);
    let mut v1902: u64 = v1901 ^ (210 as u64);
    let mut v1903: u64 = v1902.wrapping_add(v1822);
    let mut v1904: u64 = temari_payload_read_sized::<1>(ctx, v1903);
    let mut v1905: u64 = v1904 >> 4 as u64;
    let mut v1906: u64 = v1905 & (4 as u64);
    let mut v1907: u64 = v1906 ^ (36 as u64);
    let mut v1908: u64 = v1907
        .wrapping_add(56 as u64);
    let mut v1909: u64 = v1904 & (255 as u64);
    let mut v1910: u64 = v1909 ^ v1908;
    let mut v1911: u64 = v1910 ^ (139 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v165, v1911);
    let mut v1913: u64 = v1843 & (255 as u64);
    let mut v1914: u64 = v1913 ^ (98 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v448, v1914);
    let mut v1916: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1804);
    let mut v1917: u32 = v1916 as u32;
    let mut v1918: u32 = v1917 ^ 143u32;
    let mut v1919: u32 = v1918 << 1 as u64;
    let mut v1920: u32 = v1919 & 208u32;
    let mut v1921: u32 = v1918.wrapping_add(734869352u32);
    let mut v1922: u32 = v1921.wrapping_sub(v1920);
    let mut v1923: u32 = v1922 ^ 1507147428u32;
    let mut v1924: u32 = v1923 << 1 as u64;
    let mut v1925: u32 = v1924 & 69216776u32;
    let mut v1926: u32 = v1923.wrapping_add(116749572u32);
    let mut v1927: u32 = v1926.wrapping_sub(v1925);
    let mut v1928: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1806);
    let mut v1929: u32 = v1928 as u32;
    let mut v1930: u32 = v1929 ^ 95u32;
    let mut v1931: u32 = v1930 << 1 as u64;
    let mut v1932: u32 = v1931 & 56u32;
    let mut v1933: u32 = v1930.wrapping_add(590991900u32);
    let mut v1934: u32 = v1933.wrapping_sub(v1932);
    let mut v1935: u32 = v1934 ^ 473029128u32;
    let mut v1936: u32 = v1935 << 1 as u64;
    let mut v1937: u32 = v1936 & 1409287042u32;
    let mut v1938: u32 = v1935.wrapping_add(715285953u32);
    let mut v1939: u32 = v1938.wrapping_sub(v1937);
    let mut v1940: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1814);
    let mut v1941: u32 = v1940 as u32;
    let mut v1942: u32 = v1941 ^ 246891449u32;
    let mut v1943: u32 = v1942 << 1 as u64;
    let mut v1944: u32 = v1943 & 37782156u32;
    let mut v1945: u32 = v1942.wrapping_add(557072710u32);
    let mut v1946: u32 = v1945.wrapping_sub(v1944);
    let mut v1947: u32 = v1927 ^ 2127724823u32;
    let mut v1948: u32 = v1947.wrapping_add(1u32);
    let mut v1949: u32 = v1948 ^ 4276347574u32;
    let mut v1950: u32 = v1946 ^ 806634823u32;
    let mut v1951: u32 = v1949.wrapping_add(v1950);
    let mut v1952: u32 = v1948 << 1 as u64;
    let mut v1953: u32 = v1952 & 4257727852u32;
    let mut v1954: u32 = v1951.wrapping_add(v1953);
    let mut v1955: u32 = v1954 << 1 as u64;
    let mut v1956: u32 = v1955.wrapping_add(37239444u32);
    let mut v1957: u32 = v1956 & 2521398422u32;
    let mut v1958: u32 = v1939 ^ 363490644u32;
    let mut v1959: u64 = v1958 as u64;
    let mut v1960: u32 = v1954.wrapping_add(1279318933u32);
    let mut v1961: u32 = v1960.wrapping_sub(v1957);
    let mut v1962: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v1963: u64 = v1962
        .wrapping_add(18446744071697326481 as u64);
    let mut v1964: u64 = v1959 << 2 as u64;
    let mut v1965: u64 = v1963.wrapping_add(v1964);
    let mut v1966: u64 = temari_payload_read_sized::<4>(ctx, v1965);
    let mut v1967: u32 = v1966 as u32;
    let mut v1968: u64 = v1816
        .wrapping_add(13 as u64);
    let mut v1969: u64 = temari_payload_read_sized::<1>(ctx, v1968);
    let mut v1970: u64 = v1969 & (255 as u64);
    let mut v1971: u64 = v1970 ^ (198 as u64);
    let mut v1972: u64 = temari_payload_read_sized::<8>(ctx, (*s).v205);
    let mut v1973: u64 = v1972
        .wrapping_add(18446744072238024218 as u64);
    let mut v1974: u64 = v1973.wrapping_add(v1971);
    let mut v1975: u64 = temari_payload_read_sized::<1>(ctx, v1974);
    let mut v1976: u64 = v1975 << 1 as u64;
    let mut v1977: u64 = v1976
        .wrapping_add(2 as u64);
    let mut v1978: u64 = v1977 & (68 as u64);
    let mut v1979: u64 = v1975.wrapping_sub(v1978);
    let mut v1980: u32 = v1979 as u32;
    let mut v1981: u32 = v1980.wrapping_add(163u32);
    let mut v1982: u32 = v1981 & 255u32;
    let mut v1983: u32 = v1982 ^ 132u32;
    let mut v1984: u32 = v1983 << 1 as u64;
    let mut v1985: u32 = v1984 & 488u32;
    let mut v1986: u32 = v1983.wrapping_sub(v1985);
    let mut v1987: u32 = v1986 << 16 as u64;
    let mut v1988: u32 = v1987.wrapping_add(3321102336u32);
    let mut v1989: u32 = v1988 ^ 3321102336u32;
    let mut v1990: u32 = v1989 << 1 as u64;
    let mut v1991: u32 = v1990 & 1714552832u32;
    let mut v1992: u32 = v1989.wrapping_add(857324667u32);
    let mut v1993: u32 = v1992.wrapping_sub(v1991);
    let mut v1994: u32 = v1836 << 1 as u64;
    let mut v1995: u32 = v1994 & 466u32;
    let mut v1996: u32 = v1836.wrapping_sub(v1995);
    let mut v1997: u32 = v1996 << 8 as u64;
    let mut v1998: u32 = v1997.wrapping_add(1545201920u32);
    let mut v1999: u32 = v1998 ^ 1545201920u32;
    let mut v2000: u32 = v1999 << 1 as u64;
    let mut v2001: u32 = v2000 & 850141696u32;
    let mut v2002: u32 = v1999.wrapping_add(425071018u32);
    let mut v2003: u32 = v2002.wrapping_sub(v2001);
    let mut v2004: u64 = temari_payload_read_sized::<8>(ctx, (*s).v371);
    let mut v2005: u64 = v2004 ^ (203 as u64);
    let mut v2006: u64 = v2005.wrapping_add(v1973);
    let mut v2007: u64 = temari_payload_read_sized::<1>(ctx, v2006);
    let mut v2008: u64 = v2007 << 1 as u64;
    let mut v2009: u64 = v2008
        .wrapping_add(2 as u64);
    let mut v2010: u64 = v2009 & (26 as u64);
    let mut v2011: u64 = v2007.wrapping_sub(v2010);
    let mut v2012: u32 = v2011 as u32;
    let mut v2013: u32 = v2012.wrapping_add(142u32);
    let mut v2014: u32 = v2013 & 255u32;
    let mut v2015: u32 = v2014 ^ 173u32;
    let mut v2016: u32 = v2015 << 1 as u64;
    let mut v2017: u32 = v2016 & 408u32;
    let mut v2018: u32 = v2015.wrapping_add(108895692u32);
    let mut v2019: u32 = v2018.wrapping_sub(v2017);
    let mut v2020: u32 = v2003 ^ 425071018u32;
    let mut v2021: u32 = v2019 ^ 108895692u32;
    let mut v2022: u32 = v2021 | v2020;
    let mut v2023: u32 = v2022 << 1 as u64;
    let mut v2024: u32 = v2023 & 1629668332u32;
    let mut v2025: u32 = v2022.wrapping_add(814834166u32);
    let mut v2026: u32 = v2025.wrapping_sub(v2024);
    let mut v2027: u32 = v1846 << 1 as u64;
    let mut v2028: u32 = v2027 & 466u32;
    let mut v2029: u32 = v1846.wrapping_sub(v2028);
    let mut v2030: u32 = v2029 << 8 as u64;
    let mut v2031: u32 = v2030.wrapping_add(11725056u32);
    let mut v2032: u32 = v2031 ^ 11725056u32;
    let mut v2033: u32 = v2032 << 1 as u64;
    let mut v2034: u32 = v2033 & 640340480u32;
    let mut v2035: u32 = v2032.wrapping_add(1393912265u32);
    let mut v2036: u32 = v2035.wrapping_sub(v2034);
    let mut v2037: u32 = v1993 ^ 857324667u32;
    let mut v2038: u32 = v2036 ^ 1393912265u32;
    let mut v2039: u32 = v2037 | v2038;
    let mut v2040: u32 = v2039 << 1 as u64;
    let mut v2041: u32 = v2040 & 329602626u32;
    let mut v2042: u32 = v2039.wrapping_add(1238543137u32);
    let mut v2043: u32 = v2042.wrapping_sub(v2041);
    let mut v2044: u32 = v1856 << 1 as u64;
    let mut v2045: u32 = v2044 & 126u32;
    let mut v2046: u32 = v1856.wrapping_sub(v2045);
    let mut v2047: u32 = v2046 << 8 as u64;
    let mut v2048: u32 = v2047.wrapping_add(228343552u32);
    let mut v2049: u32 = v2048 ^ 228343552u32;
    let mut v2050: u32 = v2049 << 1 as u64;
    let mut v2051: u32 = v2050 & 810062848u32;
    let mut v2052: u32 = v2049.wrapping_add(405031572u32);
    let mut v2053: u32 = v2052.wrapping_sub(v2051);
    let mut v2054: u32 = v1869 << 1 as u64;
    let mut v2055: u32 = v2054 & 68u32;
    let mut v2056: u32 = v1869.wrapping_sub(v2055);
    let mut v2057: u32 = v2056 << 16 as u64;
    let mut v2058: u32 = v2057.wrapping_add(4280418304u32);
    let mut v2059: u32 = v2058 ^ 4280418304u32;
    let mut v2060: u32 = v2059 << 1 as u64;
    let mut v2061: u32 = v2060 & 3146645504u32;
    let mut v2062: u32 = v2059.wrapping_add(1573380569u32);
    let mut v2063: u32 = v2062.wrapping_sub(v2061);
    let mut v2064: u64 = temari_payload_read_sized::<8>(ctx, (*s).v309);
    let mut v2065: u64 = v2064 ^ (46 as u64);
    let mut v2066: u64 = temari_payload_read_sized::<8>(ctx, (*s).v97);
    let mut v2067: u64 = v2066
        .wrapping_add(18446744071578649517 as u64);
    let mut v2068: u64 = v2067.wrapping_add(v2065);
    let mut v2069: u64 = temari_payload_read_sized::<1>(ctx, v2068);
    let mut v2070: u64 = v2069 << 1 as u64;
    let mut v2071: u64 = v2070
        .wrapping_add(60 as u64);
    let mut v2072: u64 = v2071 & (226 as u64);
    let mut v2073: u64 = v2069.wrapping_sub(v2072);
    let mut v2074: u32 = v2073 as u32;
    let mut v2075: u32 = v2074.wrapping_add(143u32);
    let mut v2076: u32 = v2075 & 255u32;
    let mut v2077: u32 = v2076 ^ 167u32;
    let mut v2078: u32 = v2077 << 1 as u64;
    let mut v2079: u32 = v2078 & 182u32;
    let mut v2080: u32 = v2077.wrapping_sub(v2079);
    let mut v2081: u32 = v2080 << 8 as u64;
    let mut v2082: u32 = v2081.wrapping_add(1893489408u32);
    let mut v2083: u32 = v2082 ^ 1893489408u32;
    let mut v2084: u32 = v2083 << 1 as u64;
    let mut v2085: u32 = v2084 & 1463008256u32;
    let mut v2086: u32 = v2083.wrapping_add(731504129u32);
    let mut v2087: u32 = v2086.wrapping_sub(v2085);
    let mut v2088: u32 = v2063 ^ 1573380569u32;
    let mut v2089: u32 = v2087 ^ 731504129u32;
    let mut v2090: u32 = v2089 | v2088;
    let mut v2091: u32 = v2090 << 1 as u64;
    let mut v2092: u32 = v2091 & 3382492838u32;
    let mut v2093: u32 = v2090.wrapping_add(1691246419u32);
    let mut v2094: u32 = v2093.wrapping_sub(v2092);
    let mut v2095: u64 = temari_payload_read_sized::<8>(ctx, (*s).v254);
    let mut v2096: u64 = v2095 ^ (131 as u64);
    let mut v2097: u64 = v2096.wrapping_add(v2067);
    let mut v2098: u64 = temari_payload_read_sized::<1>(ctx, v2097);
    let mut v2099: u64 = v2098 << 1 as u64;
    let mut v2100: u64 = v2099
        .wrapping_add(60 as u64);
    let mut v2101: u64 = v2100 & (202 as u64);
    let mut v2102: u64 = v2098.wrapping_sub(v2101);
    let mut v2103: u32 = v2102 as u32;
    let mut v2104: u32 = v2103.wrapping_add(131u32);
    let mut v2105: u32 = v2104 ^ 12u32;
    let mut v2106: u32 = v2104 << 1 as u64;
    let mut v2107: u32 = v2106 & 32u32;
    let mut v2108: u32 = v2105.wrapping_sub(v2107);
    let mut v2109: u32 = v2108 << 24 as u64;
    let mut v2110: u32 = v2109.wrapping_add(2415919104u32);
    let mut v2111: u32 = v2110 ^ 2415919104u32;
    let mut v2112: u32 = v2110 & 1610612736u32;
    let mut v2113: u32 = v2112 ^ v2111;
    let mut v2114: u32 = v2111.wrapping_add(536229162u32);
    let mut v2115: u32 = v2113 << 1 as u64;
    let mut v2116: u32 = v2114.wrapping_sub(v2115);
    let mut v2117: u32 = v2116 ^ 536229162u32;
    let mut v2118: u32 = v2094 ^ 1691246419u32;
    let mut v2119: u32 = v2118 | v2117;
    let mut v2120: u32 = v2119 << 1 as u64;
    let mut v2121: u32 = v2120 & 267559330u32;
    let mut v2122: u32 = v2119.wrapping_add(133779665u32);
    let mut v2123: u32 = v2122.wrapping_sub(v2121);
    let mut v2124: u32 = v1879 << 1 as u64;
    let mut v2125: u32 = v2124 & 116u32;
    let mut v2126: u32 = v1879.wrapping_sub(v2125);
    let mut v2127: u32 = v2126 << 24 as u64;
    let mut v2128: u32 = v2127.wrapping_add(973078528u32);
    let mut v2129: u32 = v2128 ^ 973078528u32;
    let mut v2130: u32 = v2129 << 1 as u64;
    let mut v2131: u32 = v2130 & 2214592512u32;
    let mut v2132: u32 = v2129.wrapping_add(1110220194u32);
    let mut v2133: u32 = v2132.wrapping_sub(v2131);
    let mut v2134: u32 = v2053 ^ 405031572u32;
    let mut v2135: u32 = v2133 ^ 1110220194u32;
    let mut v2136: u32 = v2135 | v2134;
    let mut v2137: u32 = v2136 << 1 as u64;
    let mut v2138: u32 = v2137 & 3667815926u32;
    let mut v2139: u32 = v2136.wrapping_add(1833907963u32);
    let mut v2140: u32 = v2139.wrapping_sub(v2138);
    let mut v2141: u32 = v1887 << 1 as u64;
    let mut v2142: u32 = v2141 & 108u32;
    let mut v2143: u32 = v1887.wrapping_sub(v2142);
    let mut v2144: u32 = v2143 << 16 as u64;
    let mut v2145: u32 = v2144.wrapping_add(3275096064u32);
    let mut v2146: u32 = v2145 ^ 3275096064u32;
    let mut v2147: u32 = v2146 << 1 as u64;
    let mut v2148: u32 = v2147 & 1867644928u32;
    let mut v2149: u32 = v2146.wrapping_add(2007606625u32);
    let mut v2150: u32 = v2149.wrapping_sub(v2148);
    let mut v2151: u64 = temari_payload_read_sized::<8>(ctx, (*s).v443);
    let mut v2152: u64 = v2151
        .wrapping_add(12 as u64);
    let mut v2153: u64 = temari_payload_read_sized::<1>(ctx, v2152);
    let mut v2154: u64 = v2153 & (255 as u64);
    let mut v2155: u64 = v2154 ^ (18 as u64);
    let mut v2156: u64 = v2155.wrapping_add(v1973);
    let mut v2157: u64 = temari_payload_read_sized::<1>(ctx, v2156);
    let mut v2158: u64 = v2157 << 1 as u64;
    let mut v2159: u64 = v2158
        .wrapping_add(2 as u64);
    let mut v2160: u64 = v2159 & (230 as u64);
    let mut v2161: u64 = v2157.wrapping_sub(v2160);
    let mut v2162: u32 = v2026 ^ 814834166u32;
    let mut v2163: u32 = v2150 ^ 2007606625u32;
    let mut v2164: u32 = v2162 | v2163;
    let mut v2165: u32 = v2164 << 1 as u64;
    let mut v2166: u32 = v2165 & 1501661458u32;
    let mut v2167: u32 = v2164.wrapping_add(750830729u32);
    let mut v2168: u32 = v2167.wrapping_sub(v2166);
    let mut v2169: u32 = v2161 as u32;
    let mut v2170: u32 = v2169.wrapping_add(244u32);
    let mut v2171: u32 = v2170 & 255u32;
    let mut v2172: u32 = v2171 ^ 15u32;
    let mut v2173: u32 = v2172 << 1 as u64;
    let mut v2174: u32 = v2173 & 190u32;
    let mut v2175: u32 = v2172.wrapping_sub(v2174);
    let mut v2176: u32 = v2175 << 24 as u64;
    let mut v2177: u32 = v2176.wrapping_add(3741319168u32);
    let mut v2178: u32 = v2177 ^ 3741319168u32;
    let mut v2179: u32 = v2178 << 1 as u64;
    let mut v2180: u32 = v2179 & 1778384896u32;
    let mut v2181: u32 = v2178.wrapping_add(892017866u32);
    let mut v2182: u32 = v2181.wrapping_sub(v2180);
    let mut v2183: u32 = v2043 ^ 1238543137u32;
    let mut v2184: u32 = v2182 ^ 892017866u32;
    let mut v2185: u32 = v2184 | v2183;
    let mut v2186: u32 = v2185 << 1 as u64;
    let mut v2187: u32 = v2186 & 3418351740u32;
    let mut v2188: u32 = v2185.wrapping_add(1709175870u32);
    let mut v2189: u32 = v2188.wrapping_sub(v2187);
    let mut v2190: u64 = temari_payload_read_sized::<8>(ctx, (*s).v410);
    let mut v2191: u64 = v2190 ^ (170 as u64);
    let mut v2192: u64 = v2191.wrapping_add(v2067);
    let mut v2193: u64 = temari_payload_read_sized::<1>(ctx, v2192);
    let mut v2194: u64 = v2193 << 1 as u64;
    let mut v2195: u64 = v2194
        .wrapping_add(60 as u64);
    let mut v2196: u64 = v2195 & (96 as u64);
    let mut v2197: u64 = v2193.wrapping_sub(v2196);
    let mut v2198: u32 = v2197 as u32;
    let mut v2199: u32 = v2198.wrapping_add(78u32);
    let mut v2200: u32 = v2199 & 255u32;
    let mut v2201: u32 = v2200 ^ 190u32;
    let mut v2202: u32 = v2201 << 1 as u64;
    let mut v2203: u32 = v2202 & 122u32;
    let mut v2204: u32 = v2201.wrapping_sub(v2203);
    let mut v2205: u32 = v2204 << 24 as u64;
    let mut v2206: u32 = v2205.wrapping_add(3170893824u32);
    let mut v2207: u32 = v2206 ^ 3170893824u32;
    let mut v2208: u32 = v2207 << 1 as u64;
    let mut v2209: u32 = v2208 & 33554432u32;
    let mut v2210: u32 = v2207.wrapping_add(29681657u32);
    let mut v2211: u32 = v2210.wrapping_sub(v2209);
    let mut v2212: u32 = v2211 ^ 29681657u32;
    let mut v2213: u32 = v2168 ^ 750830729u32;
    let mut v2214: u32 = v2212 | v2213;
    let mut v2215: u32 = v2214 << 1 as u64;
    let mut v2216: u32 = v2215 & 1580854306u32;
    let mut v2217: u32 = v2214.wrapping_sub(v2216);
    let mut v2218: u32 = v2217.wrapping_add(790427153u32);
    let mut v2219: u64 = v2218 as u64;
    let mut v2220: u64 = temari_payload_read_sized::<8>(ctx, (*s).v343);
    let mut v2221: u32 = v2220 as u32;
    let mut v2222: u32 = v2221 << 1 as u64;
    let mut v2223: u32 = v2222 & 252u32;
    let mut v2224: u32 = v2221.wrapping_add(2002655102u32);
    let mut v2225: u32 = v2224.wrapping_sub(v2223);
    let mut v2226: u32 = v2189 ^ 1709175870u32;
    let mut v2227: u32 = v2225 ^ 2002655102u32;
    let mut v2228: u32 = v2226 | v2227;
    let mut v2229: u32 = v2228 << 1 as u64;
    let mut v2230: u32 = v2229 & 4103900056u32;
    let mut v2231: u32 = v2228.wrapping_sub(v2230);
    let mut v2232: u32 = v2231.wrapping_add(2051950028u32);
    let mut v2233: u64 = v2232 as u64;
    let mut v2234: u64 = temari_payload_read_sized::<8>(ctx, (*s).v472);
    let mut v2235: u64 = v2234 ^ (178 as u64);
    let mut v2236: u64 = v2235.wrapping_add(v1973);
    let mut v2237: u64 = temari_payload_read_sized::<1>(ctx, v2236);
    let mut v2238: u64 = v2237 << 1 as u64;
    let mut v2239: u64 = v2238
        .wrapping_add(2 as u64);
    let mut v2240: u64 = v2239 & (98 as u64);
    let mut v2241: u64 = v2237.wrapping_sub(v2240);
    let mut v2242: u32 = v2241 as u32;
    let mut v2243: u32 = v2242.wrapping_add(178u32);
    let mut v2244: u32 = v2243 & 255u32;
    let mut v2245: u32 = v2244 ^ 244u32;
    let mut v2246: u32 = v2245 << 1 as u64;
    let mut v2247: u32 = v2246 & 356u32;
    let mut v2248: u32 = v2245.wrapping_sub(v2247);
    let mut v2249: u32 = v2248 << 16 as u64;
    let mut v2250: u32 = v2249.wrapping_add(514981888u32);
    let mut v2251: u32 = v2250 ^ 514981888u32;
    let mut v2252: u32 = v2251 << 1 as u64;
    let mut v2253: u32 = v2252 & 545259520u32;
    let mut v2254: u32 = v2251.wrapping_add(1346424871u32);
    let mut v2255: u32 = v2254.wrapping_sub(v2253);
    let mut v2256: u32 = v2255 ^ 1346424871u32;
    let mut v2257: u32 = v2140 ^ 1833907963u32;
    let mut v2258: u32 = v2256 | v2257;
    let mut v2259: u32 = v2258 << 1 as u64;
    let mut v2260: u32 = v2259 & 3940468468u32;
    let mut v2261: u32 = v2258.wrapping_add(1970234234u32);
    let mut v2262: u32 = v2261.wrapping_sub(v2260);
    let mut v2263: u64 = temari_payload_read_sized::<8>(ctx, (*s).v165);
    let mut v2264: u32 = v2263 as u32;
    let mut v2265: u32 = v2264 << 1 as u64;
    let mut v2266: u32 = v2265 & 110u32;
    let mut v2267: u32 = v2264.wrapping_add(109387831u32);
    let mut v2268: u32 = v2267.wrapping_sub(v2266);
    let mut v2269: u32 = v2123 ^ 133779665u32;
    let mut v2270: u32 = v2268 ^ 109387831u32;
    let mut v2271: u32 = v2269 | v2270;
    let mut v2272: u32 = v2271 << 1 as u64;
    let mut v2273: u32 = v2272 & 3102514280u32;
    let mut v2274: u32 = v2271.wrapping_sub(v2273);
    let mut v2275: u32 = v2274.wrapping_add(1551257140u32);
    let mut v2276: u64 = v2275 as u64;
    let mut v2277: u64 = temari_payload_read_sized::<8>(ctx, (*s).v262);
    let mut v2278: u64 = v2277 ^ (236 as u64);
    let mut v2279: u64 = v2278.wrapping_add(v2067);
    let mut v2280: u64 = temari_payload_read_sized::<1>(ctx, v2279);
    let mut v2281: u64 = v2280 << 1 as u64;
    let mut v2282: u64 = v2281
        .wrapping_add(60 as u64);
    let mut v2283: u64 = v2282 & (80 as u64);
    let mut v2284: u64 = v2280.wrapping_sub(v2283);
    let mut v2285: u32 = v2284 as u32;
    let mut v2286: u32 = v2285.wrapping_add(70u32);
    let mut v2287: u32 = v2286 & 255u32;
    let mut v2288: u32 = v2287 ^ 109u32;
    let mut v2289: u32 = v2288 << 1 as u64;
    let mut v2290: u32 = v2289 & 220u32;
    let mut v2291: u32 = v2288.wrapping_add(1870508654u32);
    let mut v2292: u32 = v2291.wrapping_sub(v2290);
    let mut v2293: u32 = v2262 ^ 1970234234u32;
    let mut v2294: u32 = v2292 ^ 1870508654u32;
    let mut v2295: u32 = v2293 | v2294;
    let mut v2296: u32 = (v2232 as u64 >> 24 as u64)
        as u32;
    let mut v2297: u32 = v2296 ^ 171965878u32;
    let mut v2298: u32 = v2297.wrapping_add(1u32);
    let mut v2299: u32 = v2298 ^ 2684344763u32;
    let mut v2300: u32 = v2296 ^ 22u32;
    let mut v2301: u32 = v2298 << 1 as u64;
    let mut v2302: u32 = v2301 & 343913334u32;
    let mut v2303: u32 = v2300.wrapping_add(1610622533u32);
    let mut v2304: u32 = v2303.wrapping_add(v2299);
    let mut v2305: u32 = v2304.wrapping_add(v2302);
    let mut v2306: u32 = v2305 << 1 as u64;
    let mut v2307: u32 = v2306 & 1707581272u32;
    let mut v2308: u32 = v2305.wrapping_add(853790636u32);
    let mut v2309: u32 = v2308.wrapping_sub(v2307);
    let mut v2310: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v2311: u64 = v2310
        .wrapping_add(18446744071697326481 as u64);
    let mut v2312: u32 = v2296 << 2 as u64;
    let mut v2313: u32 = v2312 ^ 224u32;
    let mut v2314: u64 = v2313 as u64;
    let mut v2315: u64 = v2311.wrapping_add(v2314);
    let mut v2316: u64 = temari_payload_read_sized::<4>(ctx, v2315);
    let mut v2317: u32 = v2316 as u32;
    let mut v2318: u32 = (v2232 as u64 >> 16 as u64)
        as u32;
    let mut v2319: u32 = v2318 & 255u32;
    let mut v2320: u32 = v2319 ^ 63u32;
    let mut v2321: u32 = v2320 << 1 as u64;
    let mut v2322: u32 = v2321 & 422u32;
    let mut v2323: u32 = v2320.wrapping_add(45399251u32);
    let mut v2324: u32 = v2323.wrapping_sub(v2322);
    let mut v2325: u32 = v2324 ^ 11599450u32;
    let mut v2326: u32 = v2325 << 1 as u64;
    let mut v2327: u32 = v2326 & 67634360u32;
    let mut v2328: u32 = v2325.wrapping_add(639959644u32);
    let mut v2329: u32 = v2328.wrapping_sub(v2327);
    let mut v2330: u32 = v2319 ^ 126u32;
    let mut v2331: u32 = v2330 << 1 as u64;
    let mut v2332: u32 = v2331 & 96u32;
    let mut v2333: u32 = v2330.wrapping_add(44324656u32);
    let mut v2334: u32 = v2333.wrapping_sub(v2332);
    let mut v2335: u32 = v2334 ^ 10928824u32;
    let mut v2336: u32 = v2335 << 1 as u64;
    let mut v2337: u32 = v2336 & 67445958u32;
    let mut v2338: u32 = v2335.wrapping_add(1189343843u32);
    let mut v2339: u32 = v2338.wrapping_sub(v2337);
    let mut v2340: u32 = v2319 ^ 189u32;
    let mut v2341: u32 = v2340 << 1 as u64;
    let mut v2342: u32 = v2341 & 490u32;
    let mut v2343: u32 = v2340.wrapping_add(4115470581u32);
    let mut v2344: u32 = v2343.wrapping_sub(v2342);
    let mut v2345: u32 = v2344 ^ 1395202277u32;
    let mut v2346: u32 = v2345 << 1 as u64;
    let mut v2347: u32 = v2346 & 1279787406u32;
    let mut v2348: u32 = v2345.wrapping_add(916734151u32);
    let mut v2349: u32 = v2348.wrapping_sub(v2347);
    let mut v2350: u32 = v2329 ^ 773766495u32;
    let mut v2351: u32 = v2350.wrapping_add(1u32);
    let mut v2352: u32 = v2351 ^ 3086745081u32;
    let mut v2353: u32 = v2349 ^ 2428518527u32;
    let mut v2354: u32 = v2351 << 1 as u64;
    let mut v2355: u32 = v2354 & 1878522866u32;
    let mut v2356: u32 = v2353.wrapping_add(1208222215u32);
    let mut v2357: u32 = v2356.wrapping_add(v2352);
    let mut v2358: u32 = v2357.wrapping_add(v2355);
    let mut v2359: u32 = v2358 << 1 as u64;
    let mut v2360: u32 = v2359 & 1302977140u32;
    let mut v2361: u32 = v2339 ^ 1155622830u32;
    let mut v2362: u64 = v2361 as u64;
    let mut v2363: u32 = v2358.wrapping_add(1725230394u32);
    let mut v2364: u32 = v2363.wrapping_sub(v2360);
    let mut v2365: u64 = v2362 << 2 as u64;
    let mut v2366: u64 = v2365.wrapping_add(v2311);
    let mut v2367: u64 = temari_payload_read_sized::<4>(ctx, v2366);
    let mut v2368: u32 = v2367 as u32;
    let mut v2369: u64 = temari_payload_read_sized::<8>(ctx, (*s).v873);
    let mut v2370: u64 = temari_payload_read_sized::<8>(ctx, (*s).v448);
    let mut v2371: u64 = v2369
        .wrapping_add(18446744072050851757 as u64);
    let mut v2372: u64 = v2370 << 2 as u64;
    let mut v2373: u64 = v2372.wrapping_add(v2371);
    let mut v2374: u64 = temari_payload_read_sized::<4>(ctx, v2373);
    let mut v2375: u32 = v2374 as u32;
    let mut v2376: u32 = v2375 ^ 2756522325u32;
    let mut v2377: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2376 as u64
    } else {
        (v2376 as u64)
            << (8 as u64 & 31 as u64)
            | v2376 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2378: u64 = v1896 << 2 as u64;
    let mut v2379: u64 = v2378 ^ (796 as u64);
    let mut v2380: u64 = v2371.wrapping_add(v2379);
    let mut v2381: u64 = temari_payload_read_sized::<4>(ctx, v2380);
    let mut v2382: u32 = v2381 as u32;
    let mut v2383: u32 = v2377 ^ v2382;
    let mut v2384: u32 = v2295 << 1 as u64;
    let mut v2385: u32 = v2384 & 2586480504u32;
    let mut v2386: u32 = v2309 ^ v2317;
    let mut v2387: u32 = v2386 ^ 3741740210u32;
    let mut v2388: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2387 as u64
    } else {
        (v2387 as u64)
            << (24 as u64 & 31 as u64)
            | v2387 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2389: u32 = v2295.wrapping_sub(v2385);
    let mut v2390: u32 = v2389.wrapping_add(1293240252u32);
    let mut v2391: u64 = v2390 as u64;
    let mut v2392: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550848 as u64);
    temari_payload_write_sized::<4>(ctx, v2392, v2391);
    let mut v2394: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550600 as u64);
    temari_payload_write_sized::<4>(ctx, v2394, v2276);
    let mut v2396: u32 = v2364 ^ v2368;
    let mut v2397: u32 = v2396 ^ 2335264292u32;
    let mut v2398: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2397 as u64
    } else {
        (v2397 as u64)
            << (16 as u64 & 31 as u64)
            | v2397 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2399: u32 = v2383 ^ v2388;
    let mut v2400: u32 = v2399 ^ v2398;
    let mut v2401: u32 = v2400 ^ v2275;
    let mut v2402: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550488 as u64);
    temari_payload_write_sized::<4>(ctx, v2402, v2219);
    let mut v2404: u32 = v2401 ^ v2218;
    let mut v2405: u64 = v2404 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v165, v2405);
    let mut v2407: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550864 as u64);
    temari_payload_write_sized::<4>(ctx, v2407, v2233);
    let mut v2409: u32 = v2390 ^ v2232;
    let mut v2410: u32 = v2409 ^ v2404;
    let mut v2411: u32 = v2410 ^ 3716750415u32;
    let mut v2412: u64 = v2411 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v443, v2412);
    let mut v2414: u32 = (v2411 as u64 >> 8 as u64)
        as u32;
    let mut v2415: u32 = v2414 & 255u32;
    let mut v2416: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1799);
    let mut v2417: u32 = v2416 as u32;
    let mut v2418: u32 = v2417 & 255u32;
    let mut v2419: u32 = v2418 ^ 183u32;
    let mut v2420: u32 = v2419 << 1 as u64;
    let mut v2421: u32 = v2420 & 328u32;
    let mut v2422: u32 = v2419.wrapping_add(12529316u32);
    let mut v2423: u32 = v2422.wrapping_sub(v2421);
    let mut v2424: u32 = v2423 ^ 35858145u32;
    let mut v2425: u32 = v2424 << 1 as u64;
    let mut v2426: u32 = v2425 & 17827578u32;
    let mut v2427: u32 = v2424.wrapping_add(31982461u32);
    let mut v2428: u32 = v2427.wrapping_sub(v2426);
    let mut v2429: u64 = v2416 >> 22 as u64;
    let mut v2430: u64 = v2429 & (1020 as u64);
    let mut v2431: u64 = v2430 ^ (888 as u64);
    let mut v2432: u64 = v2431.wrapping_add(v2371);
    let mut v2433: u64 = temari_payload_read_sized::<4>(ctx, v2432);
    let mut v2434: u32 = v2433 as u32;
    let mut v2435: u32 = v2434 ^ 2756522325u32;
    let mut v2436: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2435 as u64
    } else {
        (v2435 as u64)
            << (24 as u64 & 31 as u64)
            | v2435 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2437: u32 = (v2417 as u64 >> 16 as u64)
        as u32;
    let mut v2438: u32 = v2437 & 255u32;
    let mut v2439: u32 = v2438 ^ 32u32;
    let mut v2440: u32 = v2439 << 1 as u64;
    let mut v2441: u32 = v2440 & 322u32;
    let mut v2442: u32 = v2439.wrapping_add(4080300961u32);
    let mut v2443: u32 = v2442.wrapping_sub(v2441);
    let mut v2444: u32 = v2428 ^ 57936776u32;
    let mut v2445: u64 = v2444 as u64;
    let mut v2446: u64 = v2445 << 2 as u64;
    let mut v2447: u64 = v2446.wrapping_add(v2371);
    let mut v2448: u64 = temari_payload_read_sized::<4>(ctx, v2447);
    let mut v2449: u32 = v2448 as u32;
    let mut v2450: u32 = v2443 ^ 1628500787u32;
    let mut v2451: u32 = v2450 << 1 as u64;
    let mut v2452: u32 = v2451 & 541592860u32;
    let mut v2453: u32 = v2450.wrapping_add(4059833998u32);
    let mut v2454: u32 = v2453.wrapping_sub(v2452);
    let mut v2455: u32 = v2454 ^ 1675142801u32;
    let mut v2456: u64 = v2455 as u64;
    let mut v2457: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v2458: u64 = v2457
        .wrapping_add(18446744073422037669 as u64);
    let mut v2459: u64 = v2456 << 2 as u64;
    let mut v2460: u64 = v2458.wrapping_add(v2459);
    let mut v2461: u64 = temari_payload_read_sized::<4>(ctx, v2460);
    let mut v2462: u32 = v2461 as u32;
    let mut v2463: u32 = v2462 ^ 2894734276u32;
    let mut v2464: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2463 as u64
    } else {
        (v2463 as u64)
            << (16 as u64 & 31 as u64)
            | v2463 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2465: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1780);
    let mut v2466: u32 = v2465 as u32;
    let mut v2467: u32 = v1961 ^ v1967;
    let mut v2468: u32 = v2467 ^ 2797673813u32;
    let mut v2469: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2468 as u64
    } else {
        (v2468 as u64)
            << (8 as u64 & 31 as u64)
            | v2468 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2470: u32 = v2469 ^ v2449;
    let mut v2471: u32 = v2470 ^ v2436;
    let mut v2472: u32 = v2471 ^ v2466;
    let mut v2473: u32 = v2472 ^ v2464;
    let mut v2474: u64 = v2473 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v371, v2474);
    let mut v2476: u64 = temari_payload_read_sized::<4>(ctx, (*s).v688);
    let mut v2477: u32 = v2476 as u32;
    let mut v2478: u32 = v2473 ^ v2477;
    let mut v2479: u64 = v2478 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v343, v2479);
    let mut v2481: u32 = v2478 ^ 3677334255u32;
    let mut v2482: u32 = v2481.wrapping_add(3463178461u32);
    let mut v2483: u32 = v2482 ^ 4287627255u32;
    let mut v2484: u64 = temari_payload_read_sized::<4>(ctx, v1700);
    let mut v2485: u32 = v2484 as u32;
    let mut v2486: u32 = v2485 ^ 2091247212u32;
    let mut v2487: u64 = v2486 as u64;
    (*s).v2488 = (*s)
        .v6
        .wrapping_add(18446744073709550928 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2488, v2487);
    let mut v2490: u32 = v2483.wrapping_add(v2486);
    let mut v2491: u32 = v2482 << 1 as u64;
    let mut v2492: u32 = v2491 & 4280287214u32;
    let mut v2493: u32 = v2490.wrapping_add(v2492);
    let mut v2494: u32 = v2493 << 1 as u64;
    let mut v2495: u32 = v2494.wrapping_add(14680082u32);
    let mut v2496: u32 = v2495 & 1123402546u32;
    let mut v2497: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1784);
    let mut v2498: u32 = v2497 as u32;
    let mut v2499: u32 = v2498 ^ 2299360006u32;
    let mut v2500: u32 = v2499 << 1 as u64;
    let mut v2501: u32 = v2500.wrapping_add(225740638u32);
    let mut v2502: u32 = v2501 & 230023720u32;
    let mut v2503: u32 = v2499.wrapping_add(1167406275u32);
    let mut v2504: u32 = v2503.wrapping_sub(v2502);
    let mut v2505: u64 = v2504 as u64;
    let mut v2506: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550176 as u64);
    temari_payload_write_sized::<4>(ctx, v2506, v2505);
    let mut v2508: u64 = temari_payload_read_sized::<4>(ctx, (*s).v891);
    let mut v2509: u32 = v2508 as u32;
    let mut v2510: u32 = v2509 ^ 567681658u32;
    let mut v2511: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1326);
    let mut v2512: u32 = v2511 as u32;
    let mut v2513: u32 = v2512 ^ 1040051300u32;
    let mut v2514: u32 = v2513.wrapping_add(v2510);
    let mut v2515: u32 = v2514 ^ 1006596047u32;
    let mut v2516: u32 = v2514 << 1 as u64;
    let mut v2517: u32 = v2516 & 2013192094u32;
    let mut v2518: u32 = v2517.wrapping_add(v2515);
    let mut v2519: u32 = v2518 << 1 as u64;
    let mut v2520: u32 = v2519.wrapping_add(20936788u32);
    let mut v2521: u32 = v2520 & 27923898u32;
    let mut v2522: u32 = v2518.wrapping_sub(v2521);
    let mut v2523: u64 = v2522 as u64;
    (*s).v2524 = (*s)
        .v6
        .wrapping_add(18446744073709550784 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2524, v2523);
    let mut v2526: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1712);
    let mut v2527: u64 = v2526 & (4294967295 as u64);
    let mut v2528: u64 = v2527 ^ (636163526 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v472, v2528);
    let mut v2530: u64 = temari_payload_read_sized::<4>(ctx, (*s).v887);
    let mut v2531: u64 = v2526 ^ v2530;
    let mut v2532: u32 = v2531 as u32;
    let mut v2533: u32 = v2532 ^ 3086770405u32;
    let mut v2534: u32 = v2533 << 1 as u64;
    let mut v2535: u32 = v2534.wrapping_add(2626109756u32);
    let mut v2536: u32 = v2535 & 4191264306u32;
    let mut v2537: u32 = v2533.wrapping_sub(v2536);
    let mut v2538: u32 = v2537.wrapping_add(3408687031u32);
    let mut v2539: u64 = v2538 as u64;
    let mut v2540: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1331);
    let mut v2541: u32 = v2540 as u32;
    let mut v2542: u32 = v2541 ^ 2794150625u32;
    let mut v2543: u64 = temari_payload_read_sized::<4>(ctx, (*s).v625);
    let mut v2544: u32 = v2543 as u32;
    let mut v2545: u32 = v2544 ^ 3559895832u32;
    let mut v2546: u32 = v2545.wrapping_add(v2542);
    let mut v2547: u32 = v2546 << 1 as u64;
    let mut v2548: u32 = v2547 & 3377663510u32;
    let mut v2549: u32 = v2546.wrapping_sub(v2548);
    let mut v2550: u64 = v2549 as u64;
    (*s).v2551 = (*s)
        .v6
        .wrapping_add(18446744073709550872 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2551, v2550);
    let mut v2553: u64 = temari_payload_read_sized::<4>(ctx, (*s).v629);
    let mut v2554: u32 = v2553 as u32;
    let mut v2555: u32 = v2554 ^ 3791876307u32;
    let mut v2556: u64 = v2555 as u64;
    (*s).v2557 = (*s)
        .v6
        .wrapping_add(18446744073709550768 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2557, v2556);
    let mut v2559: u32 = v2541 ^ 1500816670u32;
    let mut v2560: u32 = v2559.wrapping_add(1u32);
    let mut v2561: u32 = v2560.wrapping_add(v2555);
    let mut v2562: u32 = v2561 ^ 2696764910u32;
    let mut v2563: u32 = v2561 << 1 as u64;
    let mut v2564: u32 = v2563 & 1098562524u32;
    let mut v2565: u32 = v2564.wrapping_add(v2562);
    let mut v2566: u64 = temari_payload_read_sized::<8>(ctx, (*s).v653);
    let mut v2567: u64 = v2566 << 32 as u64;
    let mut v2568: u64 = v2567
        .wrapping_add(18446703769736445952 as u64);
    let mut v2569: u64 = (v2568 as i64 >> 29 as u64)
        as u64;
    let mut v2570: u64 = v2569.wrapping_add((*s).v34);
    let mut v2571: u64 = temari_payload_read_sized::<4>(ctx, v2570);
    let mut v2572: u64 = v2571
        .wrapping_add(2942367421 as u64);
    let mut v2573: u64 = v2572 & (4294967295 as u64);
    (*s).v2574 = (*s)
        .v6
        .wrapping_add(18446744073709551232 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2574, v2573);
    let mut v2576: u32 = v2415 ^ 128u32;
    let mut v2577: u64 = temari_payload_read_sized::<8>(ctx, (*s).v443);
    let mut v2578: u32 = v2577 as u32;
    let mut v2579: u32 = (v2578 as u64 >> 7 as u64)
        as u32;
    let mut v2580: u32 = v2579 & 86u32;
    let mut v2581: u32 = v2576.wrapping_sub(v2580);
    let mut v2582: u32 = v2581.wrapping_add(104747u32);
    let mut v2583: u32 = v2582 ^ 37546u32;
    let mut v2584: u32 = v2583 << 1 as u64;
    let mut v2585: u32 = v2584 & 137066u32;
    let mut v2586: u32 = v2583.wrapping_add(982895541u32);
    let mut v2587: u32 = v2586.wrapping_sub(v2585);
    let mut v2588: u32 = v2587 ^ 982827012u32;
    let mut v2589: u64 = v2588 as u64;
    let mut v2590: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v2591: u64 = v2590
        .wrapping_add(18446744071697326481 as u64);
    let mut v2592: u64 = v2589 << 2 as u64;
    let mut v2593: u64 = v2592.wrapping_add(v2591);
    let mut v2594: u64 = temari_payload_read_sized::<4>(ctx, v2593);
    let mut v2595: u32 = v2565 << 1 as u64;
    let mut v2596: u32 = v2595.wrapping_add(807894846u32);
    let mut v2597: u32 = v2596 & 2639004588u32;
    let mut v2598: u32 = v2565.wrapping_sub(v2597);
    let mut v2599: u64 = temari_payload_read_sized::<4>(ctx, (*s).v688);
    let mut v2600: u64 = v2599 ^ v2484;
    let mut v2601: u32 = v2600 as u32;
    let mut v2602: u64 = v2600 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v688, v2602);
    let mut v2604: u32 = v2601 ^ 127311959u32;
    let mut v2605: u64 = v2604 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1784, v2605);
    let mut v2607: u64 = temari_payload_read_sized::<8>(ctx, (*s).v343);
    let mut v2608: u32 = v2607 as u32;
    let mut v2609: u32 = v2604 ^ v2608;
    let mut v2610: u64 = v2609 as u64;
    (*s).v2611 = (*s)
        .v6
        .wrapping_add(18446744073709550968 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2611, v2610);
    let mut v2613: u32 = v2609 ^ 1317986069u32;
    let mut v2614: u64 = v2613 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1804, v2614);
    let mut v2616: u32 = v2493.wrapping_add(569041314u32);
    let mut v2617: u32 = v2616.wrapping_sub(v2496);
    let mut v2618: u64 = v2617 as u64;
    (*s).v2619 = (*s)
        .v6
        .wrapping_add(18446744073709550240 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2619, v2618);
    let mut v2621: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2524);
    let mut v2622: u32 = v2621 as u32;
    let mut v2623: u32 = v2622.wrapping_add(3346319111u32);
    let mut v2624: u64 = v2623 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2524, v2624);
    let mut v2626: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1024);
    let mut v2627: u32 = v2626 as u32;
    let mut v2628: u32 = v2613 ^ v2627;
    let mut v2629: u64 = v2628 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1024, v2629);
    let mut v2631: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2551);
    let mut v2632: u32 = v2631 as u32;
    let mut v2633: u32 = v2632.wrapping_add(1688831755u32);
    let mut v2634: u64 = v2633 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2551, v2634);
    let mut v2636: u32 = v2598.wrapping_add(3870933365u32);
    let mut v2637: u64 = v2636 as u64;
    (*s).v2638 = (*s)
        .v6
        .wrapping_add(18446744073709550144 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v2638, v2637);
    let mut v2640: u64 = temari_payload_read_sized::<4>(ctx, v2506);
    let mut v2641: u32 = v2640 as u32;
    let mut v2642: u32 = v2623 ^ v2641;
    let mut v2643: u64 = v2642 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v262, v2643);
    let mut v2645: u32 = v2628 ^ 166259702u32;
    let mut v2646: u32 = v2633 ^ 1442311789u32;
    let mut v2647: u64 = v2646 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v309, v2647);
    let mut v2649: u32 = v2645 ^ v2617;
    let mut v2650: u64 = v2649 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v254, v2650);
    let mut v2652: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550104 as u64);
    temari_payload_write_sized::<4>(ctx, v2652, v2539);
    let mut v2654: u32 = v2636 ^ v2538;
    let mut v2655: u64 = v2654 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v410, v2655);
    let mut v2657: u32 = v2646 ^ v2645;
    let mut v2658: u64 = v2657 as u64;
    (*s).v2659 = (*s)
        .v6
        .wrapping_add(18446744073709551056 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2659, v2658);
    let mut v2661: u32 = (v2578 as u64 >> 24 as u64)
        as u32;
    let mut v2662: u32 = v2661 ^ 3755470778u32;
    let mut v2663: u32 = (v2578 as u64 >> 23 as u64)
        as u32;
    let mut v2664: u32 = v2663 & 442u32;
    let mut v2665: u32 = v2664 ^ 138u32;
    let mut v2666: u32 = v2665.wrapping_add(v2662);
    let mut v2667: u32 = v2415 ^ 77u32;
    let mut v2668: u32 = v2667 << 1 as u64;
    let mut v2669: u32 = v2668 & 182u32;
    let mut v2670: u32 = v2667.wrapping_add(161398107u32);
    let mut v2671: u32 = v2670.wrapping_sub(v2669);
    let mut v2672: u32 = v2671 ^ 84327451u32;
    let mut v2673: u32 = v2672 << 1 as u64;
    let mut v2674: u32 = v2673 & 3816u32;
    let mut v2675: u32 = v2672.wrapping_add(1644285812u32);
    let mut v2676: u32 = v2675.wrapping_sub(v2674);
    let mut v2677: u32 = v2676 ^ 1688613703u32;
    let mut v2678: u32 = v2677.wrapping_add(1u32);
    let mut v2679: u32 = v2678 << 1 as u64;
    let mut v2680: u32 = v2679 & 1811939164u32;
    let mut v2681: u32 = v2415 ^ 38u32;
    let mut v2682: u32 = v2681 << 1 as u64;
    let mut v2683: u32 = v2682 & 374u32;
    let mut v2684: u32 = v2681.wrapping_add(3930562491u32);
    let mut v2685: u32 = v2684.wrapping_sub(v2683);
    let mut v2686: u32 = v2685 ^ 1254536634u32;
    let mut v2687: u32 = v2686 << 1 as u64;
    let mut v2688: u32 = v2687 & 1090673186u32;
    let mut v2689: u32 = v2686.wrapping_add(4038536465u32);
    let mut v2690: u32 = v2689.wrapping_sub(v2688);
    let mut v2691: u32 = v2690 ^ 1345718184u32;
    let mut v2692: u32 = v2678 ^ 4127195054u32;
    let mut v2693: u32 = v2692.wrapping_add(v2691);
    let mut v2694: u32 = v2693.wrapping_add(v2680);
    let mut v2695: u32 = v2694 << 1 as u64;
    let mut v2696: u32 = v2695.wrapping_add(335544484u32);
    let mut v2697: u32 = v2696 & 1402126222u32;
    let mut v2698: u32 = v2694.wrapping_add(868835353u32);
    let mut v2699: u32 = v2698.wrapping_sub(v2697);
    let mut v2700: u32 = v2594 as u32;
    let mut v2701: u32 = v2699 ^ v2700;
    let mut v2702: u32 = v2701 ^ 3291282649u32;
    let mut v2703: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2702 as u64
    } else {
        (v2702 as u64)
            << (8 as u64 & 31 as u64)
            | v2702 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2704: u32 = v2666 << 1 as u64;
    let mut v2705: u32 = v2704.wrapping_add(6u32);
    let mut v2706: u32 = v2705 & 4u32;
    let mut v2707: u32 = v2706 ^ 4u32;
    let mut v2708: u32 = v2707.wrapping_add(v2666);
    let mut v2709: u32 = v2708 << 1 as u64;
    let mut v2710: u32 = v2709.wrapping_add(1078992962u32);
    let mut v2711: u32 = v2710 & 4131762494u32;
    let mut v2712: u32 = v2708.wrapping_add(2605377728u32);
    let mut v2713: u32 = v2712.wrapping_sub(v2711);
    let mut v2714: u32 = v2713 ^ 1897735485u32;
    let mut v2715: u32 = v2714.wrapping_add(1u32);
    let mut v2716: u32 = v2715 ^ 1040032502u32;
    let mut v2717: u32 = v2716.wrapping_add(v2666);
    let mut v2718: u32 = v2715 << 1 as u64;
    let mut v2719: u32 = v2718 & 2080065004u32;
    let mut v2720: u32 = v2717.wrapping_add(v2719);
    let mut v2721: u32 = v2720 << 1 as u64;
    let mut v2722: u32 = v2721.wrapping_add(3293895258u32);
    let mut v2723: u32 = v2722 & 3080933632u32;
    let mut v2724: u32 = v2720.wrapping_add(1039930797u32);
    let mut v2725: u32 = v2724.wrapping_sub(v2723);
    let mut v2726: u32 = v2661 << 2 as u64;
    let mut v2727: u32 = v2726 ^ 292u32;
    let mut v2728: u64 = v2727 as u64;
    let mut v2729: u64 = v2591.wrapping_add(v2728);
    let mut v2730: u64 = temari_payload_read_sized::<4>(ctx, v2729);
    let mut v2731: u32 = v2730 as u32;
    let mut v2732: u64 = temari_payload_read_sized::<8>(ctx, (*s).v443);
    let mut v2733: u32 = v2732 as u32;
    let mut v2734: u32 = v2733 & 255u32;
    let mut v2735: u32 = v2734 ^ 58u32;
    let mut v2736: u32 = v2733 << 1 as u64;
    let mut v2737: u32 = v2736 & 386u32;
    let mut v2738: u32 = (v2733 as u64 >> 16 as u64)
        as u32;
    let mut v2739: u32 = v2738 & 255u32;
    let mut v2740: u32 = v2739 ^ 23u32;
    let mut v2741: u32 = v2740 << 1 as u64;
    let mut v2742: u32 = v2741 & 306u32;
    let mut v2743: u32 = v2740.wrapping_add(3996330137u32);
    let mut v2744: u32 = v2743.wrapping_sub(v2742);
    let mut v2745: u32 = v2744 ^ 1719345555u32;
    let mut v2746: u32 = v2745 << 1 as u64;
    let mut v2747: u32 = v2746 & 269490390u32;
    let mut v2748: u32 = v2745.wrapping_add(4271869035u32);
    let mut v2749: u32 = v2748.wrapping_sub(v2747);
    let mut v2750: u32 = v2739 ^ 191u32;
    let mut v2751: u32 = v2750 << 1 as u64;
    let mut v2752: u32 = v2751 & 212u32;
    let mut v2753: u32 = v2750.wrapping_add(600148074u32);
    let mut v2754: u32 = v2753.wrapping_sub(v2752);
    let mut v2755: u32 = v2754 ^ 155572237u32;
    let mut v2756: u32 = v2755 << 1 as u64;
    let mut v2757: u32 = v2756 & 1358998696u32;
    let mut v2758: u32 = v2755.wrapping_add(2041706068u32);
    let mut v2759: u32 = v2758.wrapping_sub(v2757);
    let mut v2760: u32 = v2759 ^ 1395762776u32;
    let mut v2761: u64 = v2760 as u64;
    let mut v2762: u64 = temari_payload_read_sized::<8>(ctx, (*s).v722);
    (*s).v2763 = v2762
        .wrapping_add(18446744072288706801 as u64);
    let mut v2764: u64 = v2761 << 2 as u64;
    let mut v2765: u64 = v2764.wrapping_add((*s).v2763);
    let mut v2766: u64 = temari_payload_read_sized::<4>(ctx, v2765);
    let mut v2767: u32 = v2766 as u32;
    let mut v2768: u32 = v2735.wrapping_sub(v2737);
    let mut v2769: u32 = v2768.wrapping_add(199245249u32);
    let mut v2770: u32 = v2769 ^ 132181320u32;
    let mut v2771: u32 = v2770 << 1 as u64;
    let mut v2772: u32 = v2771 & 402759784u32;
    let mut v2773: u32 = v2770.wrapping_add(1276506164u32);
    let mut v2774: u32 = v2773.wrapping_sub(v2772);
    let mut v2775: u32 = v2774 ^ 1075126295u32;
    let mut v2776: u64 = v2775 as u64;
    let mut v2777: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    (*s).v2778 = v2777
        .wrapping_add(18446744073422037669 as u64);
    let mut v2779: u64 = v2776 << 2 as u64;
    let mut v2780: u64 = v2779.wrapping_add((*s).v2778);
    let mut v2781: u64 = temari_payload_read_sized::<4>(ctx, v2780);
    let mut v2782: u32 = v2781 as u32;
    let mut v2783: u32 = v2749 ^ v2767;
    let mut v2784: u32 = v2783 ^ 2002869330u32;
    let mut v2785: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v2784 as u64
    } else {
        (v2784 as u64)
            << (16 as u64 & 31 as u64)
            | v2784 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2786: u32 = v2725 ^ v2731;
    let mut v2787: u32 = v2786 ^ 3056864158u32;
    let mut v2788: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2787 as u64
    } else {
        (v2787 as u64)
            << (24 as u64 & 31 as u64)
            | v2787 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2789: u32 = v2703 ^ v2788;
    let mut v2790: u32 = v2789 ^ v2782;
    let mut v2791: u32 = v2790 ^ v2785;
    let mut v2792: u32 = v2791 ^ v2401;
    (*s).v2793 = v2792 ^ 428276472u32;
    let mut v2794: u64 = temari_payload_read_sized::<4>(ctx, v2392);
    let mut v2795: u32 = v2794 as u32;
    let mut v2796: u32 = (*s).v2793 ^ v2795;
    (*s).v2797 = v2796 ^ 1521165353u32;
    (*s).v2798 = (*s).v2797 ^ v2410;
    let mut v2799: u32 = (*s).v2798 ^ 1781766590u32;
    let mut v2800: u32 = (v2799 as u64 >> 8 as u64)
        as u32;
    let mut v2801: u32 = v2800 & 255u32;
    let mut v2802: u32 = v2801 ^ 245u32;
    let mut v2803: u32 = v2802 << 1 as u64;
    let mut v2804: u32 = v2803 & 400u32;
    let mut v2805: u32 = v2802.wrapping_add(2104285640u32);
    let mut v2806: u32 = v2805.wrapping_sub(v2804);
    let mut v2807: u32 = v2799 & 255u32;
    let mut v2808: u32 = v2807 ^ 101u32;
    let mut v2809: u32 = v2808 << 1 as u64;
    let mut v2810: u32 = v2809 & 440u32;
    let mut v2811: u32 = v2808.wrapping_add(256910300u32);
    let mut v2812: u32 = v2811.wrapping_sub(v2810);
    let mut v2813: u32 = v2812 ^ 104873878u32;
    let mut v2814: u32 = v2813 << 1 as u64;
    let mut v2815: u32 = v2814 & 35660672u32;
    let mut v2816: u32 = v2813.wrapping_add(1194381760u32);
    (*s).v2817 = v2816.wrapping_sub(v2815);
    let mut v2818: u32 = v2807 ^ 10u32;
    let mut v2819: u32 = v2818 << 1 as u64;
    let mut v2820: u32 = v2819 & 332u32;
    let mut v2821: u32 = v2818.wrapping_add(4068857766u32);
    let mut v2822: u32 = v2821.wrapping_sub(v2820);
    let mut v2823: u32 = v2822 ^ 1662337958u32;
    let mut v2824: u32 = v2823 << 1 as u64;
    let mut v2825: u32 = v2824 & 11924u32;
    let mut v2826: u32 = v2823.wrapping_add(169875274u32);
    let mut v2827: u32 = v2826.wrapping_sub(v2825);
    let mut v2828: u32 = (v2799 as u64 >> 16 as u64)
        as u32;
    let mut v2829: u32 = v2828 & 255u32;
    let mut v2830: u32 = v2829 ^ 24u32;
    let mut v2831: u32 = v2830 << 1 as u64;
    let mut v2832: u32 = v2831 & 288u32;
    let mut v2833: u32 = v2830.wrapping_add(196752u32);
    let mut v2834: u32 = v2833.wrapping_sub(v2832);
    let mut v2835: u32 = v2834 ^ 117264u32;
    let mut v2836: u32 = v2835 << 1 as u64;
    let mut v2837: u32 = v2836 & 28520u32;
    let mut v2838: u32 = v2835.wrapping_add(17053620u32);
    let mut v2839: u32 = v2838.wrapping_sub(v2837);
    let mut v2840: u32 = v2806 ^ 1026872712u32;
    let mut v2841: u32 = v2840 << 1 as u64;
    let mut v2842: u32 = v2841 & 2103068u32;
    let mut v2843: u32 = v2840.wrapping_add(1007938446u32);
    let mut v2844: u32 = v2843.wrapping_sub(v2842);
    let mut v2845: u32 = ((*s).v2798 as u64 >> 22 as u64)
        as u32;
    let mut v2846: u32 = v2845 & 1020u32;
    let mut v2847: u32 = v2846 ^ 32u32;
    let mut v2848: u64 = v2847 as u64;
    let mut v2849: u64 = (*s).v2778.wrapping_add(v2848);
    let mut v2850: u64 = temari_payload_read_sized::<4>(ctx, v2849);
    let mut v2851: u32 = v2850 as u32;
    let mut v2852: u32 = v2851 ^ 2894734276u32;
    let mut v2853: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v2852 as u64
    } else {
        (v2852 as u64)
            << (24 as u64 & 31 as u64)
            | v2852 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2854: u32 = v2827 << 2 as u64;
    let mut v2855: u32 = v2854 ^ 1858211740u32;
    let mut v2856: u64 = v2855 as u64;
    let mut v2857: u64 = (*s).v2763.wrapping_add(v2856);
    let mut v2858: u64 = temari_payload_read_sized::<4>(ctx, v2857);
    let mut v2859: u32 = v2858 as u32;
    let mut v2860: u32 = v2853 ^ v2859;
    let mut v2861: u32 = v2844 ^ 2085349360u32;
    let mut v2862: u64 = v2861 as u64;
    let mut v2863: u64 = v2862 << 2 as u64;
    let mut v2864: u64 = v2863.wrapping_add((*s).v2778);
    let mut v2865: u64 = temari_payload_read_sized::<4>(ctx, v2864);
    let mut v2866: u32 = v2865 as u32;
    let mut v2867: u32 = v2866 ^ 2894734276u32;
    let mut v2868: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v2867 as u64
    } else {
        (v2867 as u64)
            << (8 as u64 & 31 as u64)
            | v2867 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v2869 = v2860 ^ v2868;
    let mut v2870: u32 = v2839 ^ 17235246u32;
    let mut v2871: u64 = v2870 as u64;
    let mut v2872: u64 = temari_payload_read_sized::<8>(ctx, (*s).v873);
    (*s).v2873 = v2872
        .wrapping_add(18446744072050851757 as u64);
    let mut v2874: u64 = v2871 << 2 as u64;
    let mut v2875: u64 = v2874.wrapping_add((*s).v2873);
    let mut v2876: u64 = temari_payload_read_sized::<4>(ctx, v2875);
    let mut v2877: u32 = v2876 as u32;
    (*s).v2878 = v2877 ^ 2756522325u32;
    return 2 as u32;
}
#[inline]
pub(crate) unsafe fn temari_payload_block_3fce92_chunk_2(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3fce92_state,
) -> u32 {
    let mut v2879: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        (*s).v2878 as u64
    } else {
        ((*s).v2878 as u64)
            << (16 as u64 & 31 as u64)
            | (*s).v2878 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v2880: u32 = (*s).v2869 ^ v2879;
    let mut v2881: u32 = v2880 ^ (*s).v2817;
    let mut v2882: u64 = temari_payload_read_sized::<4>(ctx, (*s).v165);
    let mut v2883: u32 = v2882 as u32;
    let mut v2884: u32 = v2881 ^ v2883;
    let mut v2885: u32 = v2884 ^ (*s).v2797;
    let mut v2886: u32 = v2885 ^ 588628991u32;
    let mut v2887: u64 = v2886 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v448, v2887);
    let mut v2889: u32 = v2885 | 4294966271u32;
    let mut v2890: u32 = v2889.wrapping_add(1489712245u32);
    let mut v2891: u32 = v2890 ^ 2282322674u32;
    let mut v2892: u32 = v2891 << 1 as u64;
    let mut v2893: u32 = v2892 & 562039040u32;
    let mut v2894: u32 = v2891.wrapping_sub(v2893);
    let mut v2895: u32 = v2894.wrapping_add(3218417049u32);
    let mut v2896: u32 = v2895 ^ 1863806751u32;
    let mut v2897: u32 = (*s).v2798 ^ 3187140373u32;
    let mut v2898: u32 = v2896 & v2897;
    let mut v2899: u32 = v2898 << 1 as u64;
    let mut v2900: u32 = v2899 & 1632740136u32;
    let mut v2901: u32 = v2898.wrapping_sub(v2900);
    let mut v2902: u8 = ((v2898 == v2900) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v2903: u32 = v2895 ^ 2431160544u32;
    let mut v2904: u32 = v2903.wrapping_add(v2897);
    let mut v2905: u32 = v2904.wrapping_add(1u32);
    let mut v2906: u32 = v2904 << 1 as u64;
    let mut v2907: u32 = v2906.wrapping_add(2u32);
    let mut v2908: u32 = v2907 & 3382365804u32;
    let mut v2909: u32 = v2905.wrapping_sub(v2908);
    let mut v2910: u32 = v2901 << 2 as u64;
    let mut v2911: u32 = v2910.wrapping_add(3265480272u32);
    let mut v2912: u32 = v2911 & 3569086452u32;
    let mut v2913: u32 = v2912 ^ 3231925840u32;
    let mut v2914: u32 = (*s).v2798 ^ v2895;
    let mut v2915: u32 = v2914 ^ 3537930250u32;
    let mut v2916: u32 = v2901 << 1 as u64;
    let mut v2917: u32 = v2916.wrapping_add(1632740136u32);
    let mut v2918: u32 = v2917 ^ 2332841171u32;
    let mut v2919: u32 = v2918.wrapping_add(v2915);
    let mut v2920: u32 = v2919.wrapping_add(v2913);
    let mut v2921: u32 = v2920.wrapping_add(362940421u32);
    let mut v2922: u32 = v2920 << 1 as u64;
    let mut v2923: u32 = v2922.wrapping_add(725880842u32);
    let mut v2924: u32 = v2923 & 3382365804u32;
    let mut v2925: u32 = v2921.wrapping_sub(v2924);
    let mut v2926: u32 = v2886 & 4294966271u32;
    let mut v2927: u32 = v2926 ^ 3542395559u32;
    let mut v2928: u32 = v2927 << 1 as u64;
    let mut v2929: u32 = v2928 & 2262963380u32;
    let mut v2930: u32 = v2927.wrapping_add(1131482714u32);
    let mut v2931: u32 = v2930.wrapping_sub(v2929);
    let mut v2932: u32 = v2931 ^ 185926298u32;
    let mut v2933: u32 = v2932 << 1 as u64;
    let mut v2934: u32 = v2933 & 212631742u32;
    let mut v2935: u32 = v2932.wrapping_add(106315871u32);
    let mut v2936: u32 = v2935.wrapping_sub(v2934);
    let mut v2937: u32 = if v2902 as i32 != 0 {
        v2925
    } else {
        v2909
    };
    let mut v2938: u32 = v2937.wrapping_add(1691182902u32);
    let mut v2939: u32 = v2938 ^ v2936;
    let mut v2940: u32 = (v2939 as u64 >> 8 as u64)
        as u32;
    let mut v2941: u32 = v2940 & 255u32;
    let mut v2942: u32 = v2941 ^ 153u32;
    let mut v2943: u32 = v2942 << 1 as u64;
    let mut v2944: u32 = v2943 & 348u32;
    let mut v2945: u32 = v2942.wrapping_add(238032814u32);
    let mut v2946: u32 = v2945.wrapping_sub(v2944);
    let mut v2947: u32 = v2946 ^ 387339959u32;
    let mut v2948: u32 = v2947 << 1 as u64;
    let mut v2949: u32 = v2948 & 574660928u32;
    let mut v2950: u32 = v2947.wrapping_add(329830560u32);
    let mut v2951: u32 = v2950.wrapping_sub(v2949);
    let mut v2952: u32 = v2951 ^ 177115436u32;
    let mut v2953: u64 = v2952 as u64;
    let mut v2954: u64 = v2953 << 2 as u64;
    let mut v2955: u64 = v2954.wrapping_add((*s).v2763);
    let mut v2956: u64 = temari_payload_read_sized::<4>(ctx, v2955);
    let mut v2957: u32 = v2956 as u32;
    let mut v2958: u64 = v2956 & (4278190080 as u64);
    let mut v2959: u32 = v2941 ^ 47u32;
    let mut v2960: u32 = v2959 << 1 as u64;
    let mut v2961: u32 = v2960 & 76u32;
    let mut v2962: u32 = v2959.wrapping_add(78664486u32);
    let mut v2963: u32 = v2962.wrapping_sub(v2961);
    let mut v2964: u32 = v2963 ^ 2158572334u32;
    let mut v2965: u32 = v2964 << 1 as u64;
    let mut v2966: u32 = v2965 & 171088u32;
    let mut v2967: u32 = v2964.wrapping_add(14798376u32);
    let mut v2968: u32 = v2967.wrapping_sub(v2966);
    let mut v2969: u32 = v2968 ^ v2957;
    let mut v2970: u32 = v2969 ^ 14428864u32;
    let mut v2971: u64 = v2970 as u64;
    let mut v2972: u32 = v2939 & 255u32;
    let mut v2973: u32 = v2972 ^ 87u32;
    let mut v2974: u32 = v2973 << 1 as u64;
    let mut v2975: u32 = v2974 & 84u32;
    let mut v2976: u32 = v2973.wrapping_add(99215146u32);
    let mut v2977: u32 = v2976.wrapping_sub(v2975);
    let mut v2978: u32 = v2977 ^ 66627378u32;
    let mut v2979: u32 = v2978 << 1 as u64;
    let mut v2980: u32 = v2979 & 203488348u32;
    let mut v2981: u32 = v2978.wrapping_add(402456110u32);
    let mut v2982: u32 = v2981.wrapping_sub(v2980);
    let mut v2983: u32 = (v2939 as u64 >> 16 as u64)
        as u32;
    let mut v2984: u32 = v2983 & 255u32;
    let mut v2985: u32 = v2984 ^ 155u32;
    let mut v2986: u32 = v2985 << 1 as u64;
    let mut v2987: u32 = v2986 & 26u32;
    let mut v2988: u32 = v2985.wrapping_add(13837u32);
    let mut v2989: u32 = v2988.wrapping_sub(v2987);
    let mut v2990: u32 = v2989 ^ 14u32;
    let mut v2991: u32 = v2990 << 1 as u64;
    let mut v2992: u32 = v2991 & 16524u32;
    let mut v2993: u32 = v2990.wrapping_add(510140486u32);
    let mut v2994: u32 = v2993.wrapping_sub(v2992);
    let mut v2995: u32 = (v2939 as u64 >> 23 as u64)
        as u32;
    let mut v2996: u32 = v2995 & 342u32;
    let mut v2997: u32 = v2996 ^ 18u32;
    let mut v2998: u32 = (v2939 as u64 >> 24 as u64)
        as u32;
    let mut v2999: u32 = v2998 ^ 4021157542u32;
    let mut v3000: u32 = v2997.wrapping_add(v2999);
    let mut v3001: u32 = v3000 << 1 as u64;
    let mut v3002: u32 = v3000 << 2 as u64;
    let mut v3003: u32 = v3002.wrapping_add(84u32);
    let mut v3004: u32 = v3003 & 196u32;
    let mut v3005: u32 = v3001.wrapping_sub(v3004);
    let mut v3006: u32 = v3005 << 1 as u64;
    let mut v3007: u32 = v3006.wrapping_add(26u32);
    let mut v3008: u32 = v3007 & 16u32;
    let mut v3009: u32 = v3005.wrapping_add(269u32);
    let mut v3010: u32 = v3009 & 280u32;
    let mut v3011: u32 = v3010 ^ 2149622037u32;
    let mut v3012: u32 = v3000.wrapping_add(2419155148u32);
    let mut v3013: u32 = v3012.wrapping_sub(v3008);
    let mut v3014: u32 = v3013.wrapping_add(v3011);
    let mut v3015: u32 = v3014 << 1 as u64;
    let mut v3016: u32 = v3015 & 2434813180u32;
    let mut v3017: u64 = v2971 << 32 as u64;
    let mut v3018: u64 = v3017 | v2958;
    let mut v3019: u64 = v3018 >> 24 as u64;
    let mut v3020: u32 = v3019 as u32;
    let mut v3021: u32 = v2994 ^ 510137991u32;
    let mut v3022: u64 = v3021 as u64;
    let mut v3023: u64 = v3022 << 2 as u64;
    let mut v3024: u64 = v3023.wrapping_add((*s).v2778);
    let mut v3025: u64 = temari_payload_read_sized::<4>(ctx, v3024);
    let mut v3026: u32 = v3025 as u32;
    let mut v3027: u32 = v3026 ^ 2894734276u32;
    let mut v3028: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3027 as u64
    } else {
        (v3027 as u64)
            << (16 as u64 & 31 as u64)
            | v3027 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3029: u32 = v2982 ^ 300793534u32;
    let mut v3030: u64 = v3029 as u64;
    let mut v3031: u64 = v3030 << 2 as u64;
    let mut v3032: u64 = v3031.wrapping_add((*s).v2873);
    let mut v3033: u64 = temari_payload_read_sized::<4>(ctx, v3032);
    let mut v3034: u32 = v3033 as u32;
    let mut v3035: u32 = v3014.wrapping_add(1217406590u32);
    let mut v3036: u32 = v3035.wrapping_sub(v3016);
    let mut v3037: u32 = v3036 ^ 1217406535u32;
    let mut v3038: u64 = v3037 as u64;
    let mut v3039: u64 = v3038 << 2 as u64;
    let mut v3040: u64 = v3039.wrapping_add((*s).v2778);
    let mut v3041: u64 = temari_payload_read_sized::<4>(ctx, v3040);
    let mut v3042: u32 = v3041 as u32;
    let mut v3043: u32 = v3042 ^ 2894734276u32;
    let mut v3044: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3043 as u64
    } else {
        (v3043 as u64)
            << (24 as u64 & 31 as u64)
            | v3043 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3045: u32 = v3028 ^ v3034;
    let mut v3046: u32 = v3045 ^ v3044;
    let mut v3047: u32 = v3046 ^ v3020;
    let mut v3048: u32 = v3047 ^ (*s).v2793;
    let mut v3049: u32 = v3048 ^ v2881;
    let mut v3050: u32 = v3049 ^ 1u32;
    let mut v3051: u64 = v3050 as u64;
    let mut v3052: u32 = v2884 ^ v3050;
    let mut v3053: u32 = v3052 ^ 3935543305u32;
    let mut v3054: u64 = v3053 as u64;
    let mut v3055: u32 = v3053 ^ v2886;
    let mut v3056: u32 = v3055 ^ v2939;
    let mut v3057: u64 = v3056 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v165, v3057);
    let mut v3059: u32 = v3056 ^ 3352060393u32;
    let mut v3060: u64 = v3059 as u64;
    let mut v3061: u32 = (v3059 as u64 >> 8 as u64)
        as u32;
    let mut v3062: u32 = v3061 & 255u32;
    let mut v3063: u32 = v3062 ^ 81u32;
    let mut v3064: u32 = v3063 << 1 as u64;
    let mut v3065: u32 = v3064 & 104u32;
    let mut v3066: u32 = v3063.wrapping_add(7522356u32);
    let mut v3067: u32 = v3066.wrapping_sub(v3065);
    let mut v3068: u32 = v3059 & 255u32;
    let mut v3069: u32 = v3068 ^ 103u32;
    let mut v3070: u32 = v3069 << 1 as u64;
    let mut v3071: u32 = v3070 & 90u32;
    let mut v3072: u32 = v3069.wrapping_add(2748206381u32);
    let mut v3073: u32 = v3072.wrapping_sub(v3071);
    let mut v3074: u32 = v3073 ^ 667315733u32;
    let mut v3075: u32 = v3074 << 1 as u64;
    let mut v3076: u32 = v3075 & 1049882u32;
    let mut v3077: u32 = v3074.wrapping_add(3382352525u32);
    let mut v3078: u32 = v3077.wrapping_sub(v3076);
    let mut v3079: u32 = v3068 ^ 45u32;
    let mut v3080: u32 = v3079 << 1 as u64;
    let mut v3081: u32 = v3080 & 34u32;
    let mut v3082: u32 = v3079.wrapping_add(465329681u32);
    let mut v3083: u32 = v3082.wrapping_sub(v3081);
    let mut v3084: u32 = v3083 ^ 159211009u32;
    let mut v3085: u32 = v3084 << 1 as u64;
    let mut v3086: u32 = v3085 & 620888754u32;
    let mut v3087: u32 = v3084.wrapping_add(448385369u32);
    let mut v3088: u32 = v3087.wrapping_sub(v3086);
    let mut v3089: u32 = (v3059 as u64 >> 24 as u64)
        as u32;
    let mut v3090: u32 = v3089 << 2 as u64;
    let mut v3091: u32 = v3090 ^ 376u32;
    let mut v3092: u64 = v3091 as u64;
    let mut v3093: u64 = (*s).v2763.wrapping_add(v3092);
    let mut v3094: u64 = temari_payload_read_sized::<4>(ctx, v3093);
    let mut v3095: u32 = v3094 as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v1806, v3060);
    let mut v3097: u32 = (v3059 as u64 >> 16 as u64)
        as u32;
    let mut v3098: u32 = v3097 & 255u32;
    let mut v3099: u32 = v3098 ^ 251u32;
    let mut v3100: u32 = v3099 << 1 as u64;
    let mut v3101: u32 = v3100 & 82u32;
    let mut v3102: u32 = v3099.wrapping_add(166977833u32);
    let mut v3103: u32 = v3102.wrapping_sub(v3101);
    let mut v3104: u32 = v3103 ^ 9564566u32;
    let mut v3105: u32 = v3104 << 1 as u64;
    let mut v3106: u32 = v3105 & 4201802u32;
    let mut v3107: u32 = v3104.wrapping_add(12340901u32);
    let mut v3108: u32 = v3107.wrapping_sub(v3106);
    let mut v3109: u32 = v3068 ^ 85u32;
    let mut v3110: u32 = v3109 << 1 as u64;
    let mut v3111: u32 = v3110 & 388u32;
    let mut v3112: u32 = v3109.wrapping_add(1972301762u32);
    let mut v3113: u32 = v3112.wrapping_sub(v3111);
    let mut v3114: u32 = v3113 ^ 899949536u32;
    let mut v3115: u32 = v3114 << 1 as u64;
    let mut v3116: u32 = v3115 & 31824u32;
    let mut v3117: u32 = v3114.wrapping_add(118767144u32);
    let mut v3118: u32 = v3117.wrapping_sub(v3116);
    let mut v3119: u32 = v3078 ^ 1202537629u32;
    let mut v3120: u32 = v3119.wrapping_add(1u32);
    let mut v3121: u32 = v3120 ^ 3955211071u32;
    let mut v3122: u32 = v3118 ^ 1195307696u32;
    let mut v3123: u32 = v3121.wrapping_add(v3122);
    let mut v3124: u32 = v3120 << 1 as u64;
    let mut v3125: u32 = v3124 & 1467971198u32;
    let mut v3126: u32 = v3123.wrapping_add(v3125);
    let mut v3127: u32 = v3126 << 1 as u64;
    let mut v3128: u32 = v3127.wrapping_add(679512450u32);
    let mut v3129: u32 = v3128 & 1162060590u32;
    let mut v3130: u32 = v3062 ^ 241u32;
    let mut v3131: u32 = v3130 << 1 as u64;
    let mut v3132: u32 = v3131 & 376u32;
    let mut v3133: u32 = v3130.wrapping_add(425916u32);
    let mut v3134: u32 = v3133.wrapping_sub(v3132);
    let mut v3135: u32 = v3134 ^ 158556u32;
    let mut v3136: u32 = v3135 << 1 as u64;
    let mut v3137: u32 = v3136 & 900820u32;
    let mut v3138: u32 = v3135.wrapping_add(106880874u32);
    let mut v3139: u32 = v3138.wrapping_sub(v3137);
    let mut v3140: u32 = v3062 ^ 196u32;
    let mut v3141: u32 = (v3059 as u64 >> 7 as u64)
        as u32;
    let mut v3142: u32 = v3141 & 114u32;
    let mut v3143: u32 = v3140.wrapping_sub(v3142);
    let mut v3144: u32 = v3143.wrapping_add(3878885689u32);
    let mut v3145: u32 = v3144 ^ 1862293880u32;
    let mut v3146: u32 = v3145 << 1 as u64;
    let mut v3147: u32 = v3146 & 2364196u32;
    let mut v3148: u32 = v3145.wrapping_add(3621403026u32);
    let mut v3149: u32 = v3148.wrapping_sub(v3147);
    let mut v3150: u32 = v3139 ^ 207959653u32;
    let mut v3151: u32 = v3150.wrapping_add(1u32);
    let mut v3152: u32 = v3151 ^ 1458699447u32;
    let mut v3153: u32 = v3149 ^ 1609136553u32;
    let mut v3154: u32 = v3151 << 1 as u64;
    let mut v3155: u32 = v3154 & 769915246u32;
    let mut v3156: u32 = v3153.wrapping_add(2836267849u32);
    let mut v3157: u32 = v3156.wrapping_add(v3152);
    let mut v3158: u32 = v3157.wrapping_add(v3155);
    let mut v3159: u32 = v3158 << 1 as u64;
    let mut v3160: u32 = v3159 & 1511952298u32;
    let mut v3161: u32 = v3067 ^ 3381372u32;
    let mut v3162: u32 = v3161 << 1 as u64;
    let mut v3163: u32 = v3162 & 8634u32;
    let mut v3164: u32 = v3161.wrapping_add(1956131037u32);
    let mut v3165: u32 = v3164.wrapping_sub(v3163);
    let mut v3166: u32 = v3158.wrapping_add(755976149u32);
    let mut v3167: u32 = v3166.wrapping_sub(v3160);
    let mut v3168: u32 = v3165 ^ 1960403028u32;
    let mut v3169: u64 = v3168 as u64;
    let mut v3170: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v3171: u64 = v3170
        .wrapping_add(18446744071697326481 as u64);
    let mut v3172: u64 = v3169 << 2 as u64;
    let mut v3173: u64 = v3172.wrapping_add(v3171);
    let mut v3174: u64 = temari_payload_read_sized::<4>(ctx, v3173);
    let mut v3175: u32 = v3174 as u32;
    let mut v3176: u32 = v3088 ^ 142135717u32;
    let mut v3177: u64 = v3176 as u64;
    let mut v3178: u32 = v3108 ^ 165568058u32;
    let mut v3179: u64 = v3178 as u64;
    let mut v3180: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v3181: u64 = v3180
        .wrapping_add(18446744073422037669 as u64);
    let mut v3182: u64 = v3179 << 2 as u64;
    let mut v3183: u64 = v3182.wrapping_add(v3181);
    let mut v3184: u64 = temari_payload_read_sized::<4>(ctx, v3183);
    let mut v3185: u32 = v3184 as u32;
    let mut v3186: u32 = v3185 ^ 2894734276u32;
    let mut v3187: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3186 as u64
    } else {
        (v3186 as u64)
            << (16 as u64 & 31 as u64)
            | v3186 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3188: u64 = v3177 << 2 as u64;
    let mut v3189: u64 = v3188.wrapping_add(v3171);
    let mut v3190: u64 = temari_payload_read_sized::<4>(ctx, v3189);
    let mut v3191: u32 = v3190 as u32;
    let mut v3192: u32 = v3089 ^ v3095;
    let mut v3193: u32 = v3192 ^ 28760494u32;
    let mut v3194: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3193 as u64
    } else {
        (v3193 as u64)
            << (24 as u64 & 31 as u64)
            | v3193 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3195: u32 = v3126.wrapping_add(920786520u32);
    let mut v3196: u32 = v3195.wrapping_sub(v3129);
    let mut v3197: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550664 as u64);
    temari_payload_write_sized::<4>(ctx, v3197, v3051);
    let mut v3199: u32 = v3167 ^ v3175;
    let mut v3200: u32 = v3199 ^ 3236619467u32;
    let mut v3201: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3200 as u64
    } else {
        (v3200 as u64)
            << (8 as u64 & 31 as u64)
            | v3200 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3202: u32 = v3187 ^ v3191;
    let mut v3203: u32 = v3202 ^ v3194;
    let mut v3204: u32 = v3203 ^ v3196;
    let mut v3205: u32 = v3204 ^ v3201;
    let mut v3206: u32 = v3205 ^ v3050;
    let mut v3207: u64 = temari_payload_read_sized::<8>(ctx, (*s).v165);
    let mut v3208: u32 = v3207 as u32;
    let mut v3209: u32 = v3208 ^ 3684947466u32;
    let mut v3210: u64 = v3209 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v165, v3210);
    let mut v3212: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550888 as u64);
    temari_payload_write_sized::<4>(ctx, v3212, v3054);
    let mut v3214: u32 = v2884 ^ v3205;
    let mut v3215: u32 = v3214 ^ 3393698167u32;
    let mut v3216: u32 = v3055 ^ 3360847336u32;
    let mut v3217: u64 = v3216 as u64;
    let mut v3218: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550944 as u64);
    temari_payload_write_sized::<8>(ctx, v3218, v3217);
    let mut v3220: u32 = v3215 ^ v3216;
    let mut v3221: u32 = v3220 ^ v3209;
    let mut v3222: u32 = v3221 & 255u32;
    let mut v3223: u32 = (v3221 as u64 >> 8 as u64)
        as u32;
    let mut v3224: u32 = v3223 & 255u32;
    let mut v3225: u32 = (v3221 as u64 >> 24 as u64)
        as u32;
    let mut v3226: u32 = v3225 ^ 171965928u32;
    let mut v3227: u32 = v3226.wrapping_add(1u32);
    let mut v3228: u32 = v3227 ^ 4249873819u32;
    let mut v3229: u32 = v3225 ^ 72u32;
    let mut v3230: u32 = v3228.wrapping_add(v3229);
    let mut v3231: u32 = v3224 ^ 222u32;
    let mut v3232: u32 = v3231 << 1 as u64;
    let mut v3233: u32 = v3232 & 482u32;
    let mut v3234: u32 = v3231.wrapping_add(3161649649u32);
    let mut v3235: u32 = v3234.wrapping_sub(v3233);
    let mut v3236: u32 = (v3221 as u64 >> 16 as u64)
        as u32;
    let mut v3237: u32 = v3236 & 255u32;
    let mut v3238: u32 = v3237 ^ 121u32;
    let mut v3239: u32 = v3238 << 1 as u64;
    let mut v3240: u32 = v3239 & 284u32;
    let mut v3241: u32 = v3238.wrapping_add(9453710u32);
    let mut v3242: u32 = v3241.wrapping_sub(v3240);
    let mut v3243: u32 = v3242 ^ 1073325u32;
    let mut v3244: u32 = v3243 << 1 as u64;
    let mut v3245: u32 = v3244 & 46560u32;
    let mut v3246: u32 = v3243.wrapping_add(1092999920u32);
    let mut v3247: u32 = v3246.wrapping_sub(v3245);
    let mut v3248: u32 = v3237 ^ 75u32;
    let mut v3249: u32 = v3248 << 1 as u64;
    let mut v3250: u32 = v3249 & 16u32;
    let mut v3251: u32 = v3248.wrapping_add(3820315656u32);
    let mut v3252: u32 = v3251.wrapping_sub(v3250);
    let mut v3253: u32 = v3252 ^ 1404118489u32;
    let mut v3254: u32 = v3253 << 1 as u64;
    let mut v3255: u32 = v3254 & 525740u32;
    let mut v3256: u32 = v3253.wrapping_add(3462206166u32);
    let mut v3257: u32 = v3256.wrapping_sub(v3255);
    let mut v3258: u32 = v3257 ^ 2119783386u32;
    let mut v3259: u64 = v3258 as u64;
    let mut v3260: u64 = temari_payload_read_sized::<8>(ctx, (*s).v722);
    let mut v3261: u64 = v3260
        .wrapping_add(18446744072288706801 as u64);
    let mut v3262: u64 = v3259 << 2 as u64;
    let mut v3263: u64 = v3262.wrapping_add(v3261);
    let mut v3264: u64 = temari_payload_read_sized::<4>(ctx, v3263);
    let mut v3265: u32 = v3264 as u32;
    let mut v3266: u32 = v3235 ^ 2021127993u32;
    let mut v3267: u32 = v3266 << 1 as u64;
    let mut v3268: u32 = v3267 & 134225976u32;
    let mut v3269: u32 = v3266.wrapping_add(2350534684u32);
    let mut v3270: u32 = v3269.wrapping_sub(v3268);
    let mut v3271: u32 = v3227 << 1 as u64;
    let mut v3272: u32 = v3271 & 270523190u32;
    let mut v3273: u32 = v3230.wrapping_add(v3272);
    let mut v3274: u32 = v3273 << 1 as u64;
    let mut v3275: u32 = v3274.wrapping_add(90186954u32);
    let mut v3276: u32 = v3275 & 287105294u32;
    let mut v3277: u32 = v3273.wrapping_add(1262387948u32);
    let mut v3278: u32 = v3277.wrapping_sub(v3276);
    let mut v3279: u32 = v3225 << 2 as u64;
    let mut v3280: u32 = v3279 ^ 408u32;
    let mut v3281: u64 = v3280 as u64;
    let mut v3282: u64 = v3171.wrapping_add(v3281);
    let mut v3283: u64 = temari_payload_read_sized::<4>(ctx, v3282);
    let mut v3284: u32 = v3283 as u32;
    let mut v3285: u32 = v3222 ^ 184u32;
    let mut v3286: u32 = v3285 << 1 as u64;
    let mut v3287: u32 = v3286 & 338u32;
    let mut v3288: u32 = v3285.wrapping_add(1591198633u32);
    let mut v3289: u32 = v3288.wrapping_sub(v3287);
    let mut v3290: u32 = v3289 ^ 517983107u32;
    let mut v3291: u32 = v3290 << 1 as u64;
    let mut v3292: u32 = v3291 & 1064540u32;
    let mut v3293: u32 = v3290.wrapping_add(505978670u32);
    let mut v3294: u32 = v3293.wrapping_sub(v3292);
    let mut v3295: u32 = v3222 ^ 114u32;
    let mut v3296: u32 = v3295 << 1 as u64;
    let mut v3297: u32 = v3296 & 220u32;
    let mut v3298: u32 = v3295.wrapping_add(3359385198u32);
    let mut v3299: u32 = v3298.wrapping_sub(v3297);
    let mut v3300: u32 = v3299 ^ 1757165255u32;
    let mut v3301: u32 = v3300 << 1 as u64;
    let mut v3302: u32 = v3301 & 10118u32;
    let mut v3303: u32 = v3300.wrapping_add(2556976067u32);
    let mut v3304: u32 = v3303.wrapping_sub(v3302);
    let mut v3305: u32 = v3270 ^ 1210013251u32;
    let mut v3306: u64 = v3305 as u64;
    let mut v3307: u64 = v3306 << 2 as u64;
    let mut v3308: u64 = v3307.wrapping_add(v3181);
    let mut v3309: u64 = temari_payload_read_sized::<4>(ctx, v3308);
    let mut v3310: u32 = v3309 as u32;
    let mut v3311: u32 = v3310 ^ 2894734276u32;
    let mut v3312: u32 = v3304 ^ 954747782u32;
    let mut v3313: u64 = v3312 as u64;
    let mut v3314: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3311 as u64
    } else {
        (v3311 as u64)
            << (8 as u64 & 31 as u64)
            | v3311 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3315: u64 = v3313 << 2 as u64;
    let mut v3316: u64 = v3315.wrapping_add(v3261);
    let mut v3317: u64 = temari_payload_read_sized::<4>(ctx, v3316);
    let mut v3318: u32 = v3317 as u32;
    let mut v3319: u32 = v3278 ^ v3284;
    let mut v3320: u32 = v3319 ^ 2775307161u32;
    let mut v3321: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3320 as u64
    } else {
        (v3320 as u64)
            << (24 as u64 & 31 as u64)
            | v3320 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3322: u32 = v3247 ^ v3265;
    let mut v3323: u32 = v3322 ^ 1074996172u32;
    let mut v3324: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3323 as u64
    } else {
        (v3323 as u64)
            << (16 as u64 & 31 as u64)
            | v3323 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3325: u32 = v3314 ^ v3318;
    let mut v3326: u32 = v3325 ^ v3206;
    let mut v3327: u32 = v3326 ^ v3294;
    let mut v3328: u32 = v3327 ^ v3321;
    let mut v3329: u32 = v3328 ^ v3324;
    let mut v3330: u32 = v3329 ^ 3562621794u32;
    let mut v3331: u64 = v3330 as u64;
    let mut v3332: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550880 as u64);
    temari_payload_write_sized::<4>(ctx, v3332, v3331);
    let mut v3334: u32 = v3330 ^ v3215;
    let mut v3335: u64 = v3334 as u64;
    let mut v3336: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551064 as u64);
    temari_payload_write_sized::<4>(ctx, v3336, v3335);
    let mut v3338: u32 = v3334 ^ 1582630661u32;
    let mut v3339: u64 = v3338 as u64;
    (*s).v3340 = (*s)
        .v6
        .wrapping_add(18446744073709551016 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3340, v3339);
    let mut v3342: u64 = temari_payload_read_sized::<8>(ctx, (*s).v165);
    let mut v3343: u32 = v3342 as u32;
    let mut v3344: u32 = v3338 ^ v3343;
    let mut v3345: u32 = v3344 ^ 4054663721u32;
    let mut v3346: u32 = v3345 & 255u32;
    let mut v3347: u32 = v3346 ^ 164u32;
    let mut v3348: u32 = (v3345 as u64 >> 8 as u64)
        as u32;
    let mut v3349: u32 = v3348 & 255u32;
    let mut v3350: u32 = v3345 << 1 as u64;
    let mut v3351: u32 = v3350 & 150u32;
    let mut v3352: u64 = temari_payload_read_sized::<8>(ctx, (*s).v873);
    let mut v3353: u64 = v3352
        .wrapping_add(18446744072050851757 as u64);
    let mut v3354: u32 = (v3344 as u64 >> 22 as u64)
        as u32;
    let mut v3355: u32 = v3354 & 1020u32;
    let mut v3356: u32 = v3355 ^ 268u32;
    let mut v3357: u64 = v3356 as u64;
    let mut v3358: u64 = v3353.wrapping_add(v3357);
    let mut v3359: u64 = temari_payload_read_sized::<4>(ctx, v3358);
    let mut v3360: u32 = v3359 as u32;
    let mut v3361: u32 = v3349 ^ 126u32;
    let mut v3362: u32 = v3361 << 1 as u64;
    let mut v3363: u32 = v3362 & 434u32;
    let mut v3364: u32 = v3361.wrapping_add(3003865u32);
    let mut v3365: u32 = v3364.wrapping_sub(v3363);
    let mut v3366: u32 = (v3345 as u64 >> 16 as u64)
        as u32;
    let mut v3367: u32 = v3366 & 255u32;
    let mut v3368: u32 = v3367 ^ 137u32;
    let mut v3369: u32 = v3368 << 1 as u64;
    let mut v3370: u32 = v3369 & 288u32;
    let mut v3371: u32 = v3368.wrapping_add(4162885264u32);
    let mut v3372: u32 = v3371.wrapping_sub(v3370);
    let mut v3373: u32 = v3372 ^ 1069154946u32;
    let mut v3374: u32 = v3373 << 1 as u64;
    let mut v3375: u32 = v3374 & 134293732u32;
    let mut v3376: u32 = v3373.wrapping_add(2487604338u32);
    let mut v3377: u32 = v3376.wrapping_sub(v3375);
    let mut v3378: u32 = v3367 ^ 6u32;
    let mut v3379: u32 = v3378 << 1 as u64;
    let mut v3380: u32 = v3379 & 234u32;
    let mut v3381: u32 = v3378.wrapping_add(54087541u32);
    let mut v3382: u32 = v3381.wrapping_sub(v3380);
    let mut v3383: u32 = v3382 ^ 28396156u32;
    let mut v3384: u32 = v3383 << 1 as u64;
    let mut v3385: u32 = v3384 & 84980588u32;
    let mut v3386: u32 = v3383.wrapping_add(1523374518u32);
    let mut v3387: u32 = v3386.wrapping_sub(v3385);
    let mut v3388: u32 = v3387 ^ 1480907822u32;
    let mut v3389: u64 = v3388 as u64;
    let mut v3390: u64 = temari_payload_read_sized::<8>(ctx, (*s).v722);
    let mut v3391: u64 = v3390
        .wrapping_add(18446744072288706801 as u64);
    let mut v3392: u64 = v3389 << 2 as u64;
    let mut v3393: u64 = v3392.wrapping_add(v3391);
    let mut v3394: u64 = temari_payload_read_sized::<4>(ctx, v3393);
    let mut v3395: u32 = v3394 as u32;
    let mut v3396: u32 = v3349 ^ 151u32;
    let mut v3397: u32 = v3396 << 1 as u64;
    let mut v3398: u32 = v3397 & 30u32;
    let mut v3399: u32 = v3396.wrapping_add(3496038159u32);
    let mut v3400: u32 = v3399.wrapping_sub(v3398);
    let mut v3401: u32 = v3400 ^ 1358109702u32;
    let mut v3402: u32 = v3401 << 1 as u64;
    let mut v3403: u32 = v3402 & 2149060u32;
    let mut v3404: u32 = v3401.wrapping_add(3090769250u32);
    let mut v3405: u32 = v3404.wrapping_sub(v3403);
    let mut v3406: u32 = v3349 ^ 7u32;
    let mut v3407: u32 = v3406 << 1 as u64;
    let mut v3408: u32 = v3407 & 364u32;
    let mut v3409: u32 = v3406.wrapping_add(989588918u32);
    let mut v3410: u32 = v3409.wrapping_sub(v3408);
    let mut v3411: u32 = v3410 ^ 312172991u32;
    let mut v3412: u32 = v3411 << 1 as u64;
    let mut v3413: u32 = v3412 & 276828454u32;
    let mut v3414: u32 = v3411.wrapping_add(525211795u32);
    let mut v3415: u32 = v3414.wrapping_sub(v3413);
    let mut v3416: u32 = v3405 ^ 848612321u32;
    let mut v3417: u32 = v3416.wrapping_add(1u32);
    let mut v3418: u32 = v3417 ^ 3866599419u32;
    let mut v3419: u32 = v3415 ^ 925799456u32;
    let mut v3420: u32 = v3418.wrapping_add(v3419);
    let mut v3421: u32 = v3417 << 1 as u64;
    let mut v3422: u32 = v3421 & 1290747894u32;
    let mut v3423: u32 = v3420.wrapping_add(v3422);
    let mut v3424: u32 = v3423 << 1 as u64;
    let mut v3425: u32 = v3424.wrapping_add(856735754u32);
    let mut v3426: u32 = v3425 & 1215090650u32;
    let mut v3427: u32 = v3365 ^ 586233u32;
    let mut v3428: u32 = v3427 << 1 as u64;
    let mut v3429: u32 = v3428 & 4196872u32;
    let mut v3430: u32 = v3427.wrapping_add(975738116u32);
    let mut v3431: u32 = v3430.wrapping_sub(v3429);
    let mut v3432: u32 = v3423.wrapping_add(1035913202u32);
    let mut v3433: u32 = v3432.wrapping_sub(v3426);
    let mut v3434: u32 = v3431 ^ 973976009u32;
    let mut v3435: u64 = v3434 as u64;
    let mut v3436: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v3437: u64 = v3436
        .wrapping_add(18446744071697326481 as u64);
    let mut v3438: u64 = v3435 << 2 as u64;
    let mut v3439: u64 = v3437.wrapping_add(v3438);
    let mut v3440: u64 = temari_payload_read_sized::<4>(ctx, v3439);
    let mut v3441: u32 = v3440 as u32;
    let mut v3442: u32 = v3347.wrapping_sub(v3351);
    let mut v3443: u32 = v3442.wrapping_add(950141259u32);
    let mut v3444: u32 = v3443 ^ 417484875u32;
    let mut v3445: u32 = v3444 << 1 as u64;
    let mut v3446: u32 = v3445 & 1082283766u32;
    let mut v3447: u32 = v3444.wrapping_add(543501179u32);
    let mut v3448: u32 = v3447.wrapping_sub(v3446);
    let mut v3449: u32 = v3346 ^ 237u32;
    let mut v3450: u32 = v3449 << 1 as u64;
    let mut v3451: u32 = v3450 & 288u32;
    let mut v3452: u32 = v3449.wrapping_add(1981230736u32);
    let mut v3453: u32 = v3452.wrapping_sub(v3451);
    let mut v3454: u32 = v3453 ^ 1020604096u32;
    let mut v3455: u32 = v3454 << 1 as u64;
    let mut v3456: u32 = v3455 & 2491680328u32;
    let mut v3457: u32 = v3454.wrapping_add(2120896292u32);
    let mut v3458: u32 = v3457.wrapping_sub(v3456);
    let mut v3459: u32 = v3458 ^ 883445619u32;
    let mut v3460: u64 = v3459 as u64;
    let mut v3461: u32 = v3360 ^ 2756522325u32;
    let mut v3462: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3461 as u64
    } else {
        (v3461 as u64)
            << (24 as u64 & 31 as u64)
            | v3461 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3463: u64 = v3460 << 2 as u64;
    let mut v3464: u64 = v3463.wrapping_add(v3391);
    let mut v3465: u64 = temari_payload_read_sized::<4>(ctx, v3464);
    let mut v3466: u32 = v3465 as u32;
    let mut v3467: u32 = v3462 ^ v3466;
    let mut v3468: u32 = v3377 ^ v3395;
    let mut v3469: u32 = v3468 ^ 1382652302u32;
    let mut v3470: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3469 as u64
    } else {
        (v3469 as u64)
            << (16 as u64 & 31 as u64)
            | v3469 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3471: u32 = v3433 ^ v3441;
    let mut v3472: u32 = v3471 ^ 3386098931u32;
    let mut v3473: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3472 as u64
    } else {
        (v3472 as u64)
            << (8 as u64 & 31 as u64)
            | v3472 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3474: u32 = v3467 ^ v3448;
    let mut v3475: u32 = v3474 ^ v3470;
    let mut v3476: u32 = v3475 ^ v3473;
    let mut v3477: u32 = v3476 ^ v3329;
    let mut v3478: u32 = v3344 ^ 4234886558u32;
    let mut v3479: u64 = v3478 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1814, v3479);
    let mut v3481: u32 = v3477 ^ 2195353965u32;
    let mut v3482: u64 = v3481 as u64;
    let mut v3483: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551224 as u64);
    temari_payload_write_sized::<4>(ctx, v3483, v3482);
    let mut v3485: u64 = temari_payload_read_sized::<4>(ctx, v3336);
    let mut v3486: u32 = v3485 as u32;
    let mut v3487: u32 = v3481 ^ v3486;
    let mut v3488: u64 = v3487 as u64;
    let mut v3489: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3340);
    let mut v3490: u32 = v3489 as u32;
    let mut v3491: u32 = v3220 ^ v3490;
    let mut v3492: u32 = v3491 ^ 1475760627u32;
    let mut v3493: u64 = v3492 as u64;
    temari_payload_write_sized::<4>(ctx, v3336, v3488);
    let mut v3495: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551040 as u64);
    temari_payload_write_sized::<4>(ctx, v3495, v3493);
    let mut v3497: u32 = v3487 ^ v3492;
    let mut v3498: u64 = v3497 as u64;
    let mut v3499: u64 = (*s)
        .v6
        .wrapping_add(18446744073709551008 as u64);
    temari_payload_write_sized::<4>(ctx, v3499, v3498);
    let mut v3501: u32 = v3497 ^ 3782640785u32;
    let mut v3502: u64 = v3501 as u64;
    let mut v3503: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550920 as u64);
    temari_payload_write_sized::<4>(ctx, v3503, v3502);
    let mut v3505: u32 = v3501 ^ v3478;
    let mut v3506: u32 = (v3505 as u64 >> 8 as u64)
        as u32;
    let mut v3507: u32 = v3506 & 255u32;
    let mut v3508: u32 = v3507 ^ 151u32;
    let mut v3509: u32 = v3508 << 1 as u64;
    let mut v3510: u32 = v3509 & 480u32;
    let mut v3511: u32 = v3508.wrapping_add(4083689456u32);
    let mut v3512: u32 = v3511.wrapping_sub(v3510);
    let mut v3513: u32 = (v3505 as u64 >> 22 as u64)
        as u32;
    let mut v3514: u32 = v3513 & 1020u32;
    let mut v3515: u32 = v3514 ^ 784u32;
    let mut v3516: u64 = v3515 as u64;
    let mut v3517: u64 = v3353.wrapping_add(v3516);
    let mut v3518: u64 = temari_payload_read_sized::<4>(ctx, v3517);
    let mut v3519: u32 = v3512 ^ 2120786161u32;
    let mut v3520: u32 = v3519 << 1 as u64;
    let mut v3521: u32 = v3520 & 167772708u32;
    let mut v3522: u32 = v3519.wrapping_add(121438482u32);
    let mut v3523: u32 = v3522.wrapping_sub(v3521);
    let mut v3524: u32 = v3523 << 2 as u64;
    let mut v3525: u32 = v3524 ^ 687217000u32;
    let mut v3526: u64 = v3525 as u64;
    let mut v3527: u64 = v3391.wrapping_add(v3526);
    let mut v3528: u64 = temari_payload_read_sized::<4>(ctx, v3527);
    let mut v3529: u32 = v3528 as u32;
    let mut v3530: u64 = v3528 & (4278190080 as u64);
    let mut v3531: u32 = v3507 ^ 54u32;
    let mut v3532: u32 = v3531 << 1 as u64;
    let mut v3533: u32 = v3532 & 290u32;
    let mut v3534: u32 = v3531.wrapping_add(292326545u32);
    let mut v3535: u32 = v3534.wrapping_sub(v3533);
    let mut v3536: u32 = v3535 ^ 66759925u32;
    let mut v3537: u32 = v3536 << 1 as u64;
    let mut v3538: u32 = v3537 & 264040u32;
    let mut v3539: u32 = v3536.wrapping_add(6446004u32);
    let mut v3540: u32 = v3539.wrapping_sub(v3538);
    let mut v3541: u32 = v3540 ^ v3529;
    let mut v3542: u32 = v3541 ^ 13697019u32;
    let mut v3543: u64 = v3542 as u64;
    let mut v3544: u32 = v3518 as u32;
    let mut v3545: u32 = v3544 ^ 2756522325u32;
    let mut v3546: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3545 as u64
    } else {
        (v3545 as u64)
            << (24 as u64 & 31 as u64)
            | v3545 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3547: u32 = v3477 ^ v3546;
    let mut v3548: u32 = v3547 & 3050996138u32;
    let mut v3549: u32 = v3548 ^ 2710700296u32;
    let mut v3550: u32 = v3549 << 1 as u64;
    let mut v3551: u32 = v3550 & 2162688u32;
    let mut v3552: u32 = v3549.wrapping_add(1410052u32);
    let mut v3553: u32 = v3552.wrapping_sub(v3551);
    let mut v3554: u32 = v3547 & 1243971157u32;
    let mut v3555: u32 = v3554 ^ 35731013u32;
    let mut v3556: u32 = v3555 << 1 as u64;
    let mut v3557: u32 = v3556 & 340282410u32;
    let mut v3558: u32 = v3555.wrapping_add(993798047u32);
    let mut v3559: u32 = v3558.wrapping_sub(v3557);
    let mut v3560: u32 = v3559 ^ 411895575u32;
    let mut v3561: u32 = v3560 << 1 as u64;
    let mut v3562: u32 = v3561 & 629734588u32;
    let mut v3563: u32 = v3560.wrapping_add(314867294u32);
    let mut v3564: u32 = v3563.wrapping_sub(v3562);
    let mut v3565: u32 = (v3505 as u64 >> 16 as u64)
        as u32;
    let mut v3566: u32 = v3565 & 255u32;
    let mut v3567: u32 = v3505 << 1 as u64;
    let mut v3568: u32 = v3505 & 255u32;
    let mut v3569: u64 = v3543 << 32 as u64;
    let mut v3570: u64 = v3569 | v3530;
    let mut v3571: u64 = v3570 >> 24 as u64;
    let mut v3572: u32 = v3571 as u32;
    let mut v3573: u32 = v3553 ^ 298022u32;
    let mut v3574: u32 = v3573 << 1 as u64;
    let mut v3575: u32 = v3574 & 199688528u32;
    let mut v3576: u32 = v3573.wrapping_add(99860712u32);
    let mut v3577: u32 = v3576.wrapping_sub(v3575);
    let mut v3578: u32 = v3564 ^ 1934912710u32;
    let mut v3579: u32 = v3577 ^ 99633632u32;
    let mut v3580: u32 = v3579 | v3578;
    let mut v3581: u32 = v3580 << 1 as u64;
    let mut v3582: u32 = v3581 & 752157904u32;
    let mut v3583: u32 = v3580.wrapping_add(376078952u32);
    let mut v3584: u32 = v3583.wrapping_sub(v3582);
    let mut v3585: u32 = v3568 ^ 192u32;
    let mut v3586: u32 = v3567 & 18u32;
    let mut v3587: u32 = v3585.wrapping_sub(v3586);
    let mut v3588: u32 = v3587.wrapping_add(66998537u32);
    let mut v3589: u32 = v3588 ^ 3496457u32;
    let mut v3590: u32 = v3589 << 1 as u64;
    let mut v3591: u32 = v3590 & 51519386u32;
    let mut v3592: u32 = v3589.wrapping_add(364752845u32);
    let mut v3593: u32 = v3592.wrapping_sub(v3591);
    let mut v3594: u32 = v3566 ^ 23u32;
    let mut v3595: u32 = v3594 << 1 as u64;
    let mut v3596: u32 = v3595 & 454u32;
    let mut v3597: u32 = v3594.wrapping_add(66481891u32);
    let mut v3598: u32 = v3597.wrapping_sub(v3596);
    let mut v3599: u32 = v3598 ^ 32794595u32;
    let mut v3600: u32 = v3599 << 1 as u64;
    let mut v3601: u32 = v3600 & 263640u32;
    let mut v3602: u32 = v3599.wrapping_add(16168684u32);
    let mut v3603: u32 = v3602.wrapping_sub(v3601);
    let mut v3604: u32 = v3603 ^ 49594331u32;
    let mut v3605: u64 = v3604 as u64;
    let mut v3606: u64 = v3605 << 2 as u64;
    let mut v3607: u64 = v3606.wrapping_add(v3353);
    let mut v3608: u64 = temari_payload_read_sized::<4>(ctx, v3607);
    let mut v3609: u32 = v3608 as u32;
    let mut v3610: u32 = v3609 ^ 2756522325u32;
    let mut v3611: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3610 as u64
    } else {
        (v3610 as u64)
            << (16 as u64 & 31 as u64)
            | v3610 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3612: u32 = v3593 ^ 376873990u32;
    let mut v3613: u64 = v3612 as u64;
    let mut v3614: u64 = v3613 << 2 as u64;
    let mut v3615: u64 = v3614.wrapping_add(v3353);
    let mut v3616: u64 = temari_payload_read_sized::<4>(ctx, v3615);
    let mut v3617: u32 = v3616 as u32;
    let mut v3618: u32 = v3611 ^ v3617;
    let mut v3619: u32 = v3618 ^ v3584;
    let mut v3620: u32 = v3619 ^ v3572;
    let mut v3621: u32 = v3620 ^ 1u32;
    let mut v3622: u64 = v3621 as u64;
    (*s).v3623 = (*s)
        .v6
        .wrapping_add(18446744073709551168 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3623, v3622);
    let mut v3625: u32 = v3505 ^ 186683004u32;
    let mut v3626: u64 = v3625 as u64;
    let mut v3627: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550744 as u64);
    temari_payload_write_sized::<4>(ctx, v3627, v3626);
    let mut v3629: u32 = v3620 ^ 1313808480u32;
    let mut v3630: u64 = v3629 as u64;
    let mut v3631: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550856 as u64);
    temari_payload_write_sized::<4>(ctx, v3631, v3630);
    let mut v3633: u32 = v3487 ^ v3629;
    let mut v3634: u32 = v3633 ^ 2948898709u32;
    let mut v3635: u64 = temari_payload_read_sized::<4>(ctx, v3499);
    let mut v3636: u32 = v3635 as u32;
    let mut v3637: u32 = v3634 ^ v3636;
    let mut v3638: u64 = v3637 as u64;
    temari_payload_write_sized::<4>(ctx, v3499, v3638);
    let mut v3640: u32 = v3637 ^ v3625;
    let mut v3641: u32 = v3640 ^ 789716544u32;
    let mut v3642: u32 = (v3641 as u64 >> 24 as u64)
        as u32;
    let mut v3643: u32 = v3642 << 2 as u64;
    let mut v3644: u32 = v3643 ^ 432u32;
    let mut v3645: u64 = v3644 as u64;
    let mut v3646: u64 = v3391.wrapping_add(v3645);
    let mut v3647: u64 = temari_payload_read_sized::<4>(ctx, v3646);
    let mut v3648: u32 = v3640 ^ 1057772605u32;
    let mut v3649: u64 = v3647 & (16 as u64);
    let mut v3650: u64 = v3649 ^ (1064756605 as u64);
    let mut v3651: u64 = v3647 << 1 as u64;
    let mut v3652: u64 = v3651 & (32 as u64);
    let mut v3653: u64 = v3652.wrapping_add(v3650);
    let mut v3654: u32 = v3653 as u32;
    let mut v3655: u32 = v3654.wrapping_add(4024164232u32);
    let mut v3656: u32 = v3642 ^ 1600256912u32;
    let mut v3657: u32 = v3654.wrapping_add(3230210691u32);
    let mut v3658: u32 = v3656 & v3657;
    let mut v3659: u32 = v3658 & 1600248672u32;
    let mut v3660: u32 = v3657 & 16826880u32;
    let mut v3661: u32 = v3659 ^ v3660;
    let mut v3662: u32 = v3661 << 1 as u64;
    let mut v3663: u8 = ((v3658 == v3662) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v3664: u32 = 1858710146u32.wrapping_sub(v3654);
    let mut v3665: u32 = v3647 as u32;
    let mut v3666: u32 = (v3641 as u64 >> 8 as u64)
        as u32;
    let mut v3667: u32 = v3666 & 255u32;
    let mut v3668: u32 = v3641 & 255u32;
    let mut v3669: u32 = if v3663 as i32 != 0 {
        v3655
    } else {
        v3664
    };
    let mut v3670: u32 = v3667 ^ 145u32;
    let mut v3671: u32 = v3670 << 1 as u64;
    let mut v3672: u32 = v3671 & 376u32;
    let mut v3673: u32 = v3670.wrapping_add(1858873020u32);
    let mut v3674: u32 = v3673.wrapping_sub(v3672);
    let mut v3675: u32 = v3642 ^ 1600256916u32;
    let mut v3676: u32 = v3669.wrapping_add(v3675);
    let mut v3677: u32 = v3676 << 1 as u64;
    let mut v3678: u32 = v3677.wrapping_add(2707060214u32);
    let mut v3679: u32 = v3678 & 2263116816u32;
    let mut v3680: u32 = v3665 & 4294967279u32;
    let mut v3681: u32 = v3680 ^ 624142536u32;
    let mut v3682: u32 = v3681 << 1 as u64;
    let mut v3683: u32 = v3682 & 210510466u32;
    let mut v3684: u32 = v3681.wrapping_add(105255233u32);
    let mut v3685: u32 = v3684.wrapping_sub(v3683);
    let mut v3686: u32 = v3685 ^ 39262532u32;
    let mut v3687: u32 = v3686 << 1 as u64;
    let mut v3688: u32 = v3687 & 661527226u32;
    let mut v3689: u32 = v3686.wrapping_add(330763613u32);
    let mut v3690: u32 = v3689.wrapping_sub(v3688);
    let mut v3691: u32 = (v3641 as u64 >> 16 as u64)
        as u32;
    let mut v3692: u32 = v3691 & 255u32;
    let mut v3693: u32 = v3692 ^ 241u32;
    let mut v3694: u32 = v3693 << 1 as u64;
    let mut v3695: u32 = v3694 & 326u32;
    let mut v3696: u32 = v3693.wrapping_add(1815947171u32);
    let mut v3697: u32 = v3696.wrapping_sub(v3695);
    let mut v3698: u32 = v3697 ^ 779888547u32;
    let mut v3699: u32 = v3698 << 1 as u64;
    let mut v3700: u32 = v3699 & 67112808u32;
    let mut v3701: u32 = v3698.wrapping_add(447645620u32);
    let mut v3702: u32 = v3701.wrapping_sub(v3700);
    let mut v3703: u32 = v3668 ^ 188u32;
    let mut v3704: u32 = v3703 << 1 as u64;
    let mut v3705: u32 = v3704 & 436u32;
    let mut v3706: u32 = v3703.wrapping_add(3225678298u32);
    let mut v3707: u32 = v3706.wrapping_sub(v3705);
    let mut v3708: u32 = v3692 ^ 2u32;
    let mut v3709: u32 = v3708 << 1 as u64;
    let mut v3710: u32 = v3709 & 212u32;
    let mut v3711: u32 = v3708.wrapping_add(3692411498u32);
    let mut v3712: u32 = v3711.wrapping_sub(v3710);
    let mut v3713: u32 = v3712 ^ 1558565418u32;
    let mut v3714: u32 = v3713 << 1 as u64;
    let mut v3715: u32 = v3714 & 22168u32;
    let mut v3716: u32 = v3713.wrapping_add(1124679500u32);
    let mut v3717: u32 = v3716.wrapping_sub(v3715);
    let mut v3718: u32 = v3692 ^ 215u32;
    let mut v3719: u32 = v3718 << 1 as u64;
    let mut v3720: u32 = v3719 & 114u32;
    let mut v3721: u32 = v3718.wrapping_add(178597177u32);
    let mut v3722: u32 = v3721.wrapping_sub(v3720);
    let mut v3723: u32 = v3722 ^ 279323705u32;
    let mut v3724: u32 = v3723 << 1 as u64;
    let mut v3725: u32 = v3724 & 67372102u32;
    let mut v3726: u32 = v3723.wrapping_add(111804963u32);
    let mut v3727: u32 = v3726.wrapping_sub(v3725);
    let mut v3728: u32 = v3702 ^ 1389394566u32;
    let mut v3729: u32 = v3728.wrapping_add(1u32);
    let mut v3730: u32 = v3729 ^ 4234146045u32;
    let mut v3731: u32 = v3727 ^ 480840599u32;
    let mut v3732: u32 = v3730.wrapping_add(v3731);
    let mut v3733: u32 = v3729 << 1 as u64;
    let mut v3734: u32 = v3733 & 2025841146u32;
    let mut v3735: u32 = v3732.wrapping_add(v3734);
    let mut v3736: u32 = v3735 << 1 as u64;
    let mut v3737: u32 = v3736.wrapping_add(121642502u32);
    let mut v3738: u32 = v3737 & 2121504824u32;
    let mut v3739: u32 = v3717 ^ 3287897923u32;
    let mut v3740: u64 = v3739 as u64;
    let mut v3741: u32 = v3735.wrapping_add(2195315487u32);
    let mut v3742: u32 = v3741.wrapping_sub(v3738);
    let mut v3743: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v3744: u64 = v3743
        .wrapping_add(18446744071697326481 as u64);
    let mut v3745: u64 = v3740 << 2 as u64;
    let mut v3746: u64 = v3745.wrapping_add(v3744);
    let mut v3747: u64 = temari_payload_read_sized::<4>(ctx, v3746);
    let mut v3748: u32 = v3747 as u32;
    let mut v3749: u32 = v3707 ^ 1261413404u32;
    let mut v3750: u32 = v3749 << 1 as u64;
    let mut v3751: u32 = v3750 & 314586920u32;
    let mut v3752: u32 = v3749.wrapping_add(3185621908u32);
    let mut v3753: u32 = v3752.wrapping_sub(v3751);
    let mut v3754: u32 = v3667 ^ 34u32;
    let mut v3755: u32 = v3754 << 1 as u64;
    let mut v3756: u32 = v3755 & 244u32;
    let mut v3757: u32 = v3754.wrapping_add(35889786u32);
    let mut v3758: u32 = v3757.wrapping_sub(v3756);
    let mut v3759: u32 = v3758 ^ 70232638u32;
    let mut v3760: u32 = v3759 << 1 as u64;
    let mut v3761: u32 = v3760 & 68157526u32;
    let mut v3762: u32 = v3759.wrapping_add(1390145579u32);
    let mut v3763: u32 = v3762.wrapping_sub(v3761);
    let mut v3764: u32 = v3667 ^ 69u32;
    let mut v3765: u32 = v3764 << 1 as u64;
    let mut v3766: u32 = v3765 & 374u32;
    let mut v3767: u32 = v3764.wrapping_add(1576379u32);
    let mut v3768: u32 = v3767.wrapping_sub(v3766);
    let mut v3769: u32 = v3768 ^ 546217u32;
    let mut v3770: u32 = v3769 << 1 as u64;
    let mut v3771: u32 = v3770 & 2135076u32;
    let mut v3772: u32 = v3769.wrapping_add(1672735250u32);
    let mut v3773: u32 = v3772.wrapping_sub(v3771);
    let mut v3774: u32 = v3674 ^ 183282361u32;
    let mut v3775: u32 = v3774 << 1 as u64;
    let mut v3776: u32 = v3775 & 3355447594u32;
    let mut v3777: u32 = v3774.wrapping_add(2006870165u32);
    let mut v3778: u32 = v3777.wrapping_sub(v3776);
    let mut v3779: u32 = v3763 ^ 1592263936u32;
    let mut v3780: u32 = v3779.wrapping_add(1u32);
    let mut v3781: u32 = v3780 ^ 1683935463u32;
    let mut v3782: u32 = v3778 ^ 331277548u32;
    let mut v3783: u32 = v3780 << 1 as u64;
    let mut v3784: u32 = v3783 & 1220387278u32;
    let mut v3785: u32 = v3782.wrapping_add(2611031833u32);
    let mut v3786: u32 = v3785.wrapping_add(v3781);
    let mut v3787: u32 = v3786.wrapping_add(v3784);
    let mut v3788: u32 = v3787 << 1 as u64;
    let mut v3789: u32 = v3788 & 1665962542u32;
    let mut v3790: u32 = v3773 ^ 1671672454u32;
    let mut v3791: u64 = v3790 as u64;
    let mut v3792: u32 = v3787.wrapping_add(832981271u32);
    let mut v3793: u32 = v3792.wrapping_sub(v3789);
    let mut v3794: u64 = v3791 << 2 as u64;
    let mut v3795: u64 = v3794.wrapping_add(v3744);
    let mut v3796: u64 = temari_payload_read_sized::<4>(ctx, v3795);
    let mut v3797: u32 = v3796 as u32;
    let mut v3798: u32 = v3753 ^ 915205633u32;
    let mut v3799: u64 = v3798 as u64;
    let mut v3800: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v3801: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3623);
    let mut v3802: u64 = v3800
        .wrapping_add(18446744073422037669 as u64);
    let mut v3803: u64 = v3799 << 2 as u64;
    let mut v3804: u64 = v3802.wrapping_add(v3803);
    let mut v3805: u64 = temari_payload_read_sized::<4>(ctx, v3804);
    let mut v3806: u64 = v3805 ^ v3801;
    let mut v3807: u32 = v3806 as u32;
    let mut v3808: u32 = v3676.wrapping_add(337604867u32);
    let mut v3809: u32 = v3808.wrapping_sub(v3679);
    let mut v3810: u32 = v3690 ^ v3809;
    let mut v3811: u32 = v3810 ^ 791722384u32;
    let mut v3812: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v3811 as u64
    } else {
        (v3811 as u64)
            << (24 as u64 & 31 as u64)
            | v3811 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3813: u32 = v3812 ^ v3807;
    let mut v3814: u32 = v3793 ^ v3797;
    let mut v3815: u32 = v3814 ^ 3695438345u32;
    let mut v3816: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v3815 as u64
    } else {
        (v3815 as u64)
            << (8 as u64 & 31 as u64)
            | v3815 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3817: u32 = v3813 ^ v3816;
    let mut v3818: u32 = v3742 ^ v3748;
    let mut v3819: u32 = v3818 ^ 2463919874u32;
    let mut v3820: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v3819 as u64
    } else {
        (v3819 as u64)
            << (16 as u64 & 31 as u64)
            | v3819 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v3821: u32 = v3817 ^ v3820;
    let mut v3822: u64 = v3821 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3623, v3822);
    let mut v3824: u64 = temari_payload_read_sized::<8>(ctx, v3218);
    let mut v3825: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2659);
    let mut v3826: u64 = v3825 ^ v3824;
    let mut v3827: u32 = v3826 as u32;
    let mut v3828: u64 = v3826 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, v3218, v3828);
    let mut v3830: u32 = v3827 ^ 1460631615u32;
    let mut v3831: u32 = v3830.wrapping_add(1u32);
    let mut v3832: u32 = v3831 ^ 4227848182u32;
    let mut v3833: u32 = v3831 << 1 as u64;
    let mut v3834: u32 = v3833 & 4160729068u32;
    let mut v3835: u32 = v3834.wrapping_add(v3832);
    let mut v3836: u64 = temari_payload_read_sized::<8>(ctx, (*s).v448);
    let mut v3837: u64 = temari_payload_read_sized::<4>(ctx, (*s).v254);
    let mut v3838: u64 = v3837 ^ v3836;
    let mut v3839: u32 = v3838 as u32;
    let mut v3840: u32 = v3839 ^ 420988039u32;
    let mut v3841: u32 = v3835.wrapping_add(v3840);
    let mut v3842: u32 = v3841 << 1 as u64;
    let mut v3843: u32 = v3842.wrapping_add(134238228u32);
    let mut v3844: u32 = v3843 & 3628711162u32;
    let mut v3845: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2574);
    let mut v3846: u32 = v3845 as u32;
    let mut v3847: u32 = v3846 << 1 as u64;
    let mut v3848: u32 = v3847 & 645786108u32;
    let mut v3849: u32 = v3841.wrapping_add(1881474695u32);
    let mut v3850: u32 = v3849.wrapping_sub(v3844);
    let mut v3851: u64 = v3850 as u64;
    (*s).v3852 = (*s)
        .v6
        .wrapping_add(18446744073709550760 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3852, v3851);
    let mut v3854: u64 = temari_payload_read_sized::<8>(ctx, (*s).v443);
    let mut v3855: u64 = temari_payload_read_sized::<8>(ctx, (*s).v262);
    let mut v3856: u64 = v3855 ^ v3854;
    let mut v3857: u32 = v3856 as u32;
    let mut v3858: u32 = v3857 ^ 1987146838u32;
    let mut v3859: u64 = v3858 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v443, v3859);
    let mut v3861: u32 = v3846.wrapping_add(322893054u32);
    let mut v3862: u32 = v3861.wrapping_sub(v3848);
    let mut v3863: u32 = v3862 ^ v3850;
    let mut v3864: u32 = v3863 ^ 2132421251u32;
    let mut v3865: u32 = v3864.wrapping_add(v3858);
    let mut v3866: u32 = v3865 ^ 2514747065u32;
    let mut v3867: u32 = v3865 << 1 as u64;
    let mut v3868: u32 = v3867 & 734526834u32;
    let mut v3869: u32 = v3868.wrapping_add(v3866);
    let mut v3870: u64 = v3869 as u64;
    let mut v3871: u32 = v3821 ^ 25518637u32;
    let mut v3872: u64 = temari_payload_read_sized::<4>(ctx, v3499);
    let mut v3873: u32 = v3872 as u32;
    let mut v3874: u32 = v3871 ^ v3634;
    let mut v3875: u64 = v3874 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v448, v3875);
    let mut v3877: u32 = v3874 ^ v3873;
    let mut v3878: u32 = v3877 ^ v3648;
    let mut v3879: u32 = v3878 ^ 948034981u32;
    let mut v3880: u64 = v3879 as u64;
    (*s).v3881 = (*s)
        .v6
        .wrapping_add(18446744073709550696 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3881, v3880);
    let mut v3883: u32 = v3877 ^ 682805643u32;
    let mut v3884: u64 = v3883 as u64;
    (*s).v3885 = (*s)
        .v6
        .wrapping_add(18446744073709550576 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3885, v3884);
    let mut v3887: u32 = v3878 ^ 2166786756u32;
    let mut v3888: u64 = v3887 as u64;
    (*s).v3889 = (*s)
        .v6
        .wrapping_add(18446744073709550840 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3889, v3888);
    let mut v3891: u64 = temari_payload_read_sized::<4>(ctx, (*s).v410);
    let mut v3892: u32 = v3891 as u32;
    let mut v3893: u32 = v3887 ^ v3892;
    let mut v3894: u32 = v3893 ^ 2382753054u32;
    let mut v3895: u64 = v3894 as u64;
    let mut v3896: u32 = v3883 ^ v3892;
    let mut v3897: u32 = v3896 ^ 1465891446u32;
    let mut v3898: u32 = v3871 ^ v3892;
    let mut v3899: u32 = v3898 ^ 3844101360u32;
    let mut v3900: u64 = v3899 as u64;
    let mut v3901: u32 = v3866 & 1u32;
    let mut v3902: u8 = ((v3901 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v3903: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550296 as u64);
    temari_payload_write_sized::<4>(ctx, v3903, v3895);
    let mut v3905: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550480 as u64);
    temari_payload_write_sized::<4>(ctx, v3905, v3900);
    let mut v3907: u64 = v3897 as u64;
    let mut v3908: u32 = if v3902 as i32 != 0 {
        v3899
    } else {
        v3894
    };
    let mut v3909: u64 = v3908 as u64;
    (*s).v3910 = (*s)
        .v6
        .wrapping_add(18446744073709550712 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3910, v3909);
    let mut v3912: u32 = v3874 ^ v3892;
    let mut v3913: u32 = v3912 ^ 971599702u32;
    let mut v3914: u64 = v3913 as u64;
    let mut v3915: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550312 as u64);
    temari_payload_write_sized::<4>(ctx, v3915, v3914);
    let mut v3917: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550704 as u64);
    temari_payload_write_sized::<4>(ctx, v3917, v3907);
    let mut v3919: u32 = if v3902 as i32 != 0 {
        v3897
    } else {
        v3913
    };
    let mut v3920: u64 = v3919 as u64;
    (*s).v3921 = (*s)
        .v6
        .wrapping_add(18446744073709550616 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3921, v3920);
    let mut v3923: u64 = temari_payload_read_sized::<4>(ctx, (*s).v338);
    let mut v3924: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1159);
    let mut v3925: u64 = v3924 ^ v3923;
    let mut v3926: u32 = v3925 as u32;
    let mut v3927: u32 = v3926 ^ 3016745303u32;
    let mut v3928: u32 = v3927 << 1 as u64;
    let mut v3929: u32 = v3928.wrapping_add(1041434980u32);
    let mut v3930: u32 = v3929 & 821374696u32;
    let mut v3931: u32 = v3927.wrapping_sub(v3930);
    let mut v3932: u32 = v3931.wrapping_add(3078888486u32);
    let mut v3933: u64 = v3932 as u64;
    let mut v3934: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2524);
    let mut v3935: u32 = v3934 as u32;
    let mut v3936: u32 = v3932 ^ v3935;
    let mut v3937: u64 = v3936 as u64;
    let mut v3938: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550072 as u64);
    temari_payload_write_sized::<8>(ctx, v3938, v3933);
    (*s).v3940 = (*s)
        .v6
        .wrapping_add(18446744073709550688 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3940, v3937);
    let mut v3942: u32 = v3936 ^ v3873;
    let mut v3943: u32 = v3942 ^ 3926981926u32;
    let mut v3944: u64 = v3943 as u64;
    let mut v3945: u32 = v3936 ^ v3648;
    let mut v3946: u32 = v3945 ^ 3705337258u32;
    let mut v3947: u64 = v3946 as u64;
    temari_payload_write_sized::<4>(ctx, v3499, v3944);
    let mut v3949: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550656 as u64);
    temari_payload_write_sized::<4>(ctx, v3949, v3947);
    let mut v3951: u32 = if v3902 as i32 != 0 {
        v3946
    } else {
        v3943
    };
    let mut v3952: u64 = v3951 as u64;
    (*s).v3953 = (*s)
        .v6
        .wrapping_add(18446744073709550816 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3953, v3952);
    let mut v3955: u32 = v3936 ^ v3634;
    let mut v3956: u32 = v3955 ^ 1893587499u32;
    let mut v3957: u64 = v3956 as u64;
    let mut v3958: u64 = temari_payload_read_sized::<4>(ctx, v3631);
    let mut v3959: u32 = v3958 as u32;
    let mut v3960: u32 = v3936 ^ v3959;
    let mut v3961: u32 = v3960 ^ 1821279005u32;
    let mut v3962: u64 = v3961 as u64;
    temari_payload_write_sized::<4>(ctx, v3631, v3962);
    let mut v3964: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550464 as u64);
    temari_payload_write_sized::<4>(ctx, v3964, v3957);
    let mut v3966: u32 = if v3902 as i32 != 0 {
        v3956
    } else {
        v3961
    };
    let mut v3967: u64 = v3966 as u64;
    (*s).v3968 = (*s)
        .v6
        .wrapping_add(18446744073709550544 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3968, v3967);
    let mut v3970: u64 = temari_payload_read_sized::<8>(ctx, (*s).v343);
    let mut v3971: u64 = v3970 & (4294967295 as u64);
    let mut v3972: u64 = v3971 ^ (2818113751 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v343, v3972);
    let mut v3974: u64 = temari_payload_read_sized::<4>(ctx, (*s).v625);
    let mut v3975: u64 = v3970 ^ v3974;
    let mut v3976: u32 = v3975 as u32;
    let mut v3977: u32 = v3976 ^ 251664887u32;
    let mut v3978: u32 = v3977 << 1 as u64;
    let mut v3979: u32 = v3978.wrapping_add(474097470u32);
    let mut v3980: u32 = v3979 & 4178732912u32;
    let mut v3981: u32 = v3977.wrapping_sub(v3980);
    let mut v3982: u32 = v3981.wrapping_add(2326415191u32);
    let mut v3983: u64 = v3982 as u64;
    (*s).v3984 = (*s)
        .v6
        .wrapping_add(18446744073709550728 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3984, v3983);
    let mut v3986: u32 = v3982 ^ v3932;
    let mut v3987: u64 = v3986 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v165, v3987);
    let mut v3989: u64 = temari_payload_read_sized::<4>(ctx, v3627);
    let mut v3990: u32 = v3989 as u32;
    let mut v3991: u32 = v3986 ^ v3990;
    let mut v3992: u32 = v3991 ^ 902936606u32;
    let mut v3993: u64 = v3992 as u64;
    let mut v3994: u64 = temari_payload_read_sized::<4>(ctx, v3483);
    let mut v3995: u32 = v3994 as u32;
    let mut v3996: u32 = v3986 ^ v3995;
    let mut v3997: u32 = v3996 ^ 451072889u32;
    let mut v3998: u64 = v3997 as u64;
    temari_payload_write_sized::<4>(ctx, v3627, v3993);
    temari_payload_write_sized::<4>(ctx, v3483, v3998);
    let mut v4001: u32 = if v3902 as i32 != 0 {
        v3997
    } else {
        v3992
    };
    let mut v4002: u64 = v4001 as u64;
    (*s).v4003 = (*s)
        .v6
        .wrapping_add(18446744073709550720 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4003, v4002);
    let mut v4005: u64 = temari_payload_read_sized::<4>(ctx, v3336);
    let mut v4006: u32 = v4005 as u32;
    let mut v4007: u32 = v3986 ^ v4006;
    let mut v4008: u32 = v4007 ^ 2407539212u32;
    let mut v4009: u64 = v4008 as u64;
    let mut v4010: u64 = temari_payload_read_sized::<4>(ctx, v3503);
    let mut v4011: u32 = v4010 as u32;
    let mut v4012: u32 = v3986 ^ v4011;
    let mut v4013: u32 = v4012 ^ 1202472755u32;
    let mut v4014: u64 = v4013 as u64;
    (*s).v4015 = (*s)
        .v6
        .wrapping_add(18446744073709550824 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4015, v3870);
    temari_payload_write_sized::<4>(ctx, v3336, v4009);
    temari_payload_write_sized::<4>(ctx, v3503, v4014);
    let mut v4019: u32 = if v3902 as i32 != 0 {
        v4013
    } else {
        v4008
    };
    let mut v4020: u64 = v4019 as u64;
    (*s).v4021 = (*s)
        .v6
        .wrapping_add(18446744073709550672 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4021, v4020);
    let mut v4023: u64 = temari_payload_read_sized::<8>(ctx, (*s).v618);
    let mut v4024: u32 = v4023 as u32;
    let mut v4025: u32 = v4024 ^ 971600820u32;
    let mut v4026: u64 = temari_payload_read_sized::<4>(ctx, (*s).v371);
    let mut v4027: u32 = v4026 as u32;
    let mut v4028: u32 = v4027 ^ 1076903141u32;
    let mut v4029: u32 = v4025.wrapping_add(1u32);
    let mut v4030: u32 = v4029.wrapping_add(v4028);
    let mut v4031: u32 = v4030 ^ 2113370615u32;
    let mut v4032: u32 = v4030 << 1 as u64;
    let mut v4033: u32 = v4032 & 4226741230u32;
    let mut v4034: u32 = v4033.wrapping_add(v4031);
    let mut v4035: u32 = v4034 << 1 as u64;
    let mut v4036: u32 = v4035.wrapping_add(1804687670u32);
    let mut v4037: u32 = v4036 & 1727682400u32;
    let mut v4038: u32 = v4034.wrapping_sub(v4037);
    let mut v4039: u32 = v4038.wrapping_add(1766185035u32);
    let mut v4040: u64 = v4039 as u64;
    let mut v4041: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549976 as u64);
    temari_payload_write_sized::<8>(ctx, v4041, v4040);
    let mut v4043: u32 = v4039 ^ v3935;
    let mut v4044: u64 = v4043 as u64;
    (*s).v4045 = (*s)
        .v6
        .wrapping_add(18446744073709550736 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v4045, v4044);
    let mut v4047: u64 = temari_payload_read_sized::<4>(ctx, v3332);
    let mut v4048: u32 = v4047 as u32;
    let mut v4049: u32 = v4043 ^ v4048;
    let mut v4050: u32 = v4049 ^ 1407717349u32;
    let mut v4051: u64 = v4050 as u64;
    let mut v4052: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1814);
    let mut v4053: u32 = v4052 as u32;
    let mut v4054: u32 = v4043 ^ v4053;
    let mut v4055: u32 = v4054 ^ 1515245736u32;
    let mut v4056: u64 = v4055 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1814, v4056);
    temari_payload_write_sized::<4>(ctx, v3332, v4051);
    let mut v4059: u32 = if v3902 as i32 != 0 {
        v4050
    } else {
        v4055
    };
    let mut v4060: u64 = v4059 as u64;
    let mut v4061: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550640 as u64);
    temari_payload_write_sized::<4>(ctx, v4061, v4060);
    let mut v4063: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v4064: u32 = v4063 as u32;
    let mut v4065: u32 = v4064 ^ 2756385723u32;
    let mut v4066: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1712);
    let mut v4067: u32 = v4066 as u32;
    let mut v4068: u32 = v4067 ^ 6147160u32;
    let mut v4069: u32 = v4068.wrapping_add(v4065);
    let mut v4070: u32 = v4069 ^ 4147117823u32;
    let mut v4071: u32 = v4069 << 1 as u64;
    let mut v4072: u32 = v4071 & 3999268350u32;
    let mut v4073: u32 = v4072.wrapping_add(v4070);
    let mut v4074: u64 = temari_payload_read_sized::<4>(ctx, (*s).v629);
    let mut v4075: u64 = v4074 ^ v3855;
    let mut v4076: u64 = v3974 ^ v3855;
    let mut v4077: u64 = v4023 ^ v3855;
    let mut v4078: u64 = v4077 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v618, v4078);
    let mut v4080: u64 = temari_payload_read_sized::<4>(ctx, (*s).v715);
    let mut v4081: u64 = v4080 ^ v3855;
    let mut v4082: u64 = v4081 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v262, v4082);
    let mut v4084: u64 = temari_payload_read_sized::<8>(ctx, (*s).v760);
    let mut v4085: u32 = v4084 as u32;
    let mut v4086: u32 = v4085 ^ 2461410217u32;
    let mut v4087: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1780);
    let mut v4088: u64 = temari_payload_read_sized::<8>(ctx, (*s).v635);
    let mut v4089: u32 = v4088 as u32;
    let mut v4090: u32 = v4089 ^ 786722436u32;
    let mut v4091: u32 = v4090.wrapping_add(3397988471u32);
    let mut v4092: u32 = v4091 ^ 2146926397u32;
    let mut v4093: u32 = v4091 << 1 as u64;
    let mut v4094: u32 = v4093 & 4293852794u32;
    let mut v4095: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2611);
    let mut v4096: u32 = v4095 as u32;
    let mut v4097: u32 = v4096 ^ 2136919566u32;
    let mut v4098: u32 = v4097.wrapping_add(2148040899u32);
    let mut v4099: u32 = v4098.wrapping_add(v4092);
    let mut v4100: u32 = v4099.wrapping_add(v4094);
    let mut v4101: u32 = v4100 << 1 as u64;
    let mut v4102: u32 = v4101 & 975266966u32;
    let mut v4103: u32 = v4100.wrapping_sub(v4102);
    let mut v4104: u32 = v4073 << 1 as u64;
    let mut v4105: u32 = v4104.wrapping_add(2868692872u32);
    let mut v4106: u32 = v4105 & 4221718962u32;
    let mut v4107: u32 = v4073.wrapping_sub(v4106);
    let mut v4108: u64 = v4107 as u64;
    (*s).v4109 = (*s)
        .v6
        .wrapping_add(18446744073709550752 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4109, v4108);
    let mut v4111: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1792);
    let mut v4112: u32 = v4111 as u32;
    let mut v4113: u32 = v4112 ^ 2440508554u32;
    let mut v4114: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2557);
    let mut v4115: u32 = v4114 as u32;
    let mut v4116: u32 = v4113.wrapping_add(v4115);
    let mut v4117: u32 = v4116 ^ 2612444991u32;
    let mut v4118: u32 = v4116 << 1 as u64;
    let mut v4119: u32 = v4118 & 929922686u32;
    let mut v4120: u32 = v4119.wrapping_add(v4117);
    let mut v4121: u32 = v4120 << 1 as u64;
    let mut v4122: u32 = v4121.wrapping_add(184608380u32);
    let mut v4123: u32 = v4122 & 4030655580u32;
    let mut v4124: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1017);
    let mut v4125: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2488);
    let mut v4126: u32 = v4103.wrapping_add(487633483u32);
    let mut v4127: u64 = v4126 as u64;
    (*s).v4128 = (*s)
        .v6
        .wrapping_add(18446744073709550224 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4128, v4127);
    let mut v4130: u32 = v4126 ^ 487633483u32;
    let mut v4131: u64 = v4130 as u64;
    let mut v4132: u32 = v4130 | v4086;
    let mut v4133: u32 = v4132 << 1 as u64;
    let mut v4134: u32 = v4133 & 2678546u32;
    let mut v4135: u32 = v4132.wrapping_add(1339273u32);
    let mut v4136: u32 = v4135.wrapping_sub(v4134);
    let mut v4137: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549968 as u64);
    temari_payload_write_sized::<8>(ctx, v4137, v4131);
    let mut v4139: u32 = v4130 & v4086;
    let mut v4140: u32 = v4139 << 1 as u64;
    let mut v4141: u32 = v4140 & 4241724916u32;
    let mut v4142: u32 = v4139.wrapping_add(2120862458u32);
    let mut v4143: u32 = v4142.wrapping_sub(v4141);
    let mut v4144: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2638);
    let mut v4145: u32 = v4144 as u32;
    let mut v4146: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1784);
    let mut v4147: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1336);
    let mut v4148: u64 = v4147 ^ v4146;
    let mut v4149: u32 = v4148 as u32;
    let mut v4150: u32 = v4149 ^ 396149990u32;
    let mut v4151: u64 = v4150 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1784, v4151);
    let mut v4153: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2551);
    let mut v4154: u32 = v4153 as u32;
    let mut v4155: u32 = v4154 ^ 1787417947u32;
    let mut v4156: u64 = v4155 as u64;
    let mut v4157: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550016 as u64);
    temari_payload_write_sized::<8>(ctx, v4157, v4156);
    let mut v4159: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1155);
    let mut v4160: u64 = temari_payload_read_sized::<4>(ctx, (*s).v309);
    let mut v4161: u64 = temari_payload_read_sized::<8>(ctx, (*s).v106);
    let mut v4162: u64 = v4161
        .wrapping_add(18446744072220461861 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v106, v4162);
    let mut v4164: u64 = temari_payload_read_sized::<8>(ctx, (*s).v374);
    let mut v4165: u64 = v4164
        .wrapping_add(18446744073200742734 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v374, v4165);
    let mut v4167: u64 = temari_payload_read_sized::<8>(ctx, (*s).v97);
    let mut v4168: u64 = v4167
        .wrapping_add(18446744071578649517 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v97, v4168);
    let mut v4170: u64 = temari_payload_read_sized::<8>(ctx, (*s).v205);
    let mut v4171: u64 = v4170
        .wrapping_add(18446744072238024218 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v205, v4171);
    let mut v4173: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4109);
    let mut v4174: u64 = v4173
        .wrapping_add(3545205917 as u64);
    let mut v4175: u64 = v4174 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4109, v4175);
    let mut v4177: u32 = v4120.wrapping_add(2107631980u32);
    let mut v4178: u32 = v4177.wrapping_sub(v4123);
    let mut v4179: u64 = v4178 as u64;
    (*s).v4180 = (*s)
        .v6
        .wrapping_add(18446744073709550096 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v4180, v4179);
    let mut v4182: u64 = v4075 & (4294967295 as u64);
    let mut v4183: u64 = v4182 ^ (2853088570 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v629, v4183);
    let mut v4185: u64 = v4076 & (4294967295 as u64);
    let mut v4186: u64 = v4185 ^ (2619502321 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v625, v4186);
    let mut v4188: u64 = temari_payload_read_sized::<8>(ctx, (*s).v618);
    let mut v4189: u64 = v4188 & (4294967295 as u64);
    let mut v4190: u64 = v4189 ^ (1910812253 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v618, v4190);
    let mut v4192: u64 = temari_payload_read_sized::<8>(ctx, (*s).v262);
    let mut v4193: u64 = v4192 & (4294967295 as u64);
    let mut v4194: u64 = v4193 ^ (4201383698 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v635, v4194);
    let mut v4196: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v4197: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1024);
    let mut v4198: u64 = v4197 ^ v4196;
    let mut v4199: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2619);
    let mut v4200: u64 = v4198 ^ v4199;
    let mut v4201: u64 = v4200 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v897, v4201);
    let mut v4203: u32 = v4143 ^ v4145;
    let mut v4204: u32 = v4203 ^ v4136;
    let mut v4205: u32 = v4204 ^ 975022571u32;
    let mut v4206: u64 = v4205 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1712, v4206);
    let mut v4208: u64 = temari_payload_read_sized::<4>(ctx, (*s).v891);
    let mut v4209: u64 = temari_payload_read_sized::<4>(ctx, (*s).v254);
    let mut v4210: u64 = v4209 ^ v4208;
    let mut v4211: u64 = v4210 & (4294967295 as u64);
    let mut v4212: u64 = v4211 ^ (1657951281 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v891, v4212);
    let mut v4214: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1784);
    let mut v4215: u32 = v4214 as u32;
    let mut v4216: u32 = v4150 << 1 as u64;
    let mut v4217: u32 = v4216.wrapping_add(962763294u32);
    let mut v4218: u32 = v4217 & 2064311018u32;
    let mut v4219: u32 = v4215.wrapping_sub(v4218);
    (*s).v4220 = v4219.wrapping_add(2587278980u32);
    (*s).v4221 = (*s).v4220 as u64;
    let mut v4222: u32 = v4218.wrapping_sub(v4150);
    let mut v4223: u32 = v4222.wrapping_add(29966715u32);
    let mut v4224: u64 = v4160 ^ v4159;
    let mut v4225: u32 = v4224 as u32;
    let mut v4226: u32 = v4225 & 16777216u32;
    let mut v4227: u32 = v4226 & v4223;
    let mut v4228: u8 = ((v4227 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4229: u32 = v4124 as u32;
    let mut v4230: u32 = v4229 ^ 2869253505u32;
    let mut v4231: u32 = v4155 & v4230;
    let mut v4232: u32 = v4231 << 1 as u64;
    let mut v4233: u32 = v4232 & 731183890u32;
    let mut v4234: u32 = v4231.wrapping_sub(v4233);
    let mut v4235: u32 = v4234 << 1 as u64;
    let mut v4236: u32 = v4235.wrapping_add(731183890u32);
    let mut v4237: u32 = v4236 ^ 3563783404u32;
    let mut v4238: u32 = v4237.wrapping_add(2u32);
    let mut v4239: u32 = v4238 << 1 as u64;
    let mut v4240: u32 = v4239 & 4261388284u32;
    let mut v4241: u32 = v4238 ^ 2130694143u32;
    let mut v4242: u32 = v4155.wrapping_add(v4230);
    let mut v4243: u32 = v4242 << 1 as u64;
    let mut v4244: u32 = v4243 & 2398845654u32;
    let mut v4245: u32 = v4242 ^ 3346906475u32;
    let mut v4246: u32 = v4244.wrapping_add(v4245);
    let mut v4247: u32 = v4246.wrapping_add(v4241);
    let mut v4248: u32 = v4247.wrapping_add(v4240);
    let mut v4249: u32 = v4248 << 1 as u64;
    let mut v4250: u32 = v4249.wrapping_add(1929700652u32);
    let mut v4251: u32 = v4250 & 1757203688u32;
    let mut v4252: u32 = v4248.wrapping_add(3990935818u32);
    (*s).v4253 = v4252.wrapping_sub(v4251);
    let mut v4254: u32 = v4225 & 4278190079u32;
    let mut v4255: u32 = v4254 ^ 1444338939u32;
    let mut v4256: u32 = v4255 << 1 as u64;
    let mut v4257: u32 = v4256 & 2696111028u32;
    let mut v4258: u32 = v4255.wrapping_add(3512316378u32);
    let mut v4259: u32 = v4258.wrapping_sub(v4257);
    let mut v4260: u32 = v4259 ^ 56176842u32;
    let mut v4261: u32 = v4260 << 1 as u64;
    let mut v4262: u32 = v4261 & 604395316u32;
    let mut v4263: u32 = v4226 | 1188928957u32;
    let mut v4264: u32 = v4230.wrapping_add(1935795217u32);
    let mut v4265: u32 = v4264 << 1 as u64;
    let mut v4266: u32 = v4265 & 3908819954u32;
    let mut v4267: u32 = v4264 ^ 4101893625u32;
    let mut v4268: u32 = v4125 as u32;
    let mut v4269: u32 = v4267.wrapping_add(v4268);
    let mut v4270: u32 = v4269.wrapping_add(v4266);
    let mut v4271: u32 = v4270 << 1 as u64;
    let mut v4272: u32 = v4271.wrapping_add(386147342u32);
    let mut v4273: u32 = v4272 & 3900512630u32;
    let mut v4274: u32 = v4270.wrapping_add(2143329986u32);
    let mut v4275: u32 = v4274.wrapping_sub(v4273);
    let mut v4276: u32 = v4087 as u32;
    let mut v4277: u32 = v4276 ^ 2864664347u32;
    let mut v4278: u32 = v4086.wrapping_add(1u32);
    let mut v4279: u32 = v4278.wrapping_add(v4277);
    let mut v4280: u32 = v4279 << 1 as u64;
    let mut v4281: u32 = v4280 & 4294392814u32;
    let mut v4282: u32 = v4279 ^ 4294680055u32;
    let mut v4283: u32 = v4281.wrapping_add(v4282);
    let mut v4284: u32 = v4283 << 1 as u64;
    let mut v4285: u32 = v4284.wrapping_add(1429595278u32);
    let mut v4286: u32 = v4285 & 3589805644u32;
    let mut v4287: u32 = v4283.wrapping_sub(v4286);
    (*s).v4288 = v4287.wrapping_add(2509700461u32);
    let mut v4289: u32 = 1188928957u32.wrapping_sub(v4226);
    let mut v4290: u32 = if v4228 as i32 != 0 {
        v4263
    } else {
        v4289
    };
    let mut v4291: u32 = (*s).v4220 ^ v4275;
    let mut v4292: u64 = v4291 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v760, v4292);
    let mut v4294: u32 = v4291 ^ (*s).v4288;
    let mut v4295: u64 = v4294 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v715, v4295);
    let mut v4297: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1792);
    let mut v4298: u64 = temari_payload_read_sized::<4>(ctx, (*s).v410);
    (*s).v4299 = v4298 ^ v4297;
    let mut v4300: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1780);
    let mut v4301: u64 = v4300 ^ v4298;
    let mut v4302: u64 = v4301 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1780, v4302);
    let mut v4304: u64 = temari_payload_read_sized::<4>(ctx, (*s).v688);
    (*s).v4305 = v4304 ^ v4298;
    (*s).v4306 = temari_payload_read_sized::<4>(ctx, (*s).v1799);
    let mut v4307: u64 = (*s).v4306 ^ v4298;
    let mut v4308: u64 = v4307 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v410, v4308);
    let mut v4310: u32 = v4260.wrapping_add(302197658u32);
    let mut v4311: u32 = v4310.wrapping_sub(v4262);
    let mut v4312: u32 = (*s).v4220 ^ 1032155509u32;
    let mut v4313: u64 = v4312 as u64;
    let mut v4314: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549944 as u64);
    temari_payload_write_sized::<8>(ctx, v4314, v4313);
    let mut v4316: u32 = v4290.wrapping_add(3106038339u32);
    let mut v4317: u32 = v4316.wrapping_add(v4312);
    let mut v4318: u32 = v4317 << 1 as u64;
    let mut v4319: u32 = v4318 & 752328762u32;
    let mut v4320: u32 = v4317.wrapping_add(376164381u32);
    let mut v4321: u32 = v4320.wrapping_sub(v4319);
    let mut v4322: u32 = v4321 ^ v4311;
    let mut v4323: u64 = v4322 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1799, v4323);
    let mut v4325: u64 = temari_payload_read_sized::<8>(ctx, v3938);
    let mut v4326: u32 = v4325 as u32;
    (*s).v4327 = v4326 ^ 410687348u32;
    return 3 as u32;
}
#[inline]
pub(crate) unsafe fn temari_payload_block_3fce92_chunk_3(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_3fce92_state,
) -> u32 {
    let mut v4328: u64 = (*s).v4327 as u64;
    let mut v4329: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1515);
    let mut v4330: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3984);
    let mut v4331: u64 = v4330 ^ v4329;
    let mut v4332: u32 = v4331 as u32;
    let mut v4333: u32 = v4332 ^ 853796332u32;
    let mut v4334: u32 = v4333.wrapping_add((*s).v4327);
    let mut v4335: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549880 as u64);
    temari_payload_write_sized::<8>(ctx, v4335, v4328);
    let mut v4337: u32 = v4333 & (*s).v4327;
    let mut v4338: u32 = v4337 << 1 as u64;
    let mut v4339: u32 = v4338 & 800871576u32;
    let mut v4340: u32 = v4337.wrapping_sub(v4339);
    let mut v4341: u32 = v4334 ^ 4287351391u32;
    let mut v4342: u32 = v4334 << 1 as u64;
    let mut v4343: u32 = v4342 & 4279735486u32;
    let mut v4344: u32 = v4343.wrapping_add(v4341);
    let mut v4345: u32 = v4340 << 1 as u64;
    let mut v4346: u32 = v4345.wrapping_add(800871576u32);
    let mut v4347: u32 = v4346 ^ 3494095718u32;
    let mut v4348: u32 = v4347.wrapping_add(2u32);
    let mut v4349: u32 = v4348 ^ 1530353519u32;
    let mut v4350: u32 = v4344.wrapping_add(v4349);
    let mut v4351: u32 = v4348 << 1 as u64;
    let mut v4352: u32 = v4351 & 3060707036u32;
    let mut v4353: u32 = v4350.wrapping_add(v4352);
    let mut v4354: u32 = v4353 << 1 as u64;
    let mut v4355: u32 = v4354.wrapping_add(1249492068u32);
    let mut v4356: u32 = v4355 & 2456859880u32;
    let mut v4357: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1024);
    let mut v4358: u32 = v4357 as u32;
    let mut v4359: u32 = (*s).v4253 ^ v4358;
    let mut v4360: u64 = temari_payload_read_sized::<8>(ctx, (*s).v897);
    let mut v4361: u32 = v4360 as u32;
    let mut v4362: u32 = v4361 ^ 3072441049u32;
    let mut v4363: u32 = v4359.wrapping_add(188728369u32);
    let mut v4364: u32 = v4363.wrapping_add(v4362);
    let mut v4365: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2574);
    let mut v4366: u32 = v4365 as u32;
    let mut v4367: u32 = v4366.wrapping_add(758082718u32);
    let mut v4368: u32 = v4364 ^ v4367;
    let mut v4369: u32 = v4368 ^ 638625966u32;
    let mut v4370: u32 = v4369.wrapping_add(1495057133u32);
    let mut v4371: u32 = v4370 ^ 4088328191u32;
    let mut v4372: u64 = temari_payload_read_sized::<8>(ctx, (*s).v262);
    let mut v4373: u32 = v4372 as u32;
    let mut v4374: u32 = v4373 ^ 1267850957u32;
    let mut v4375: u32 = v4371.wrapping_add(v4374);
    let mut v4376: u32 = v4370 << 1 as u64;
    let mut v4377: u32 = v4375.wrapping_add(v4376);
    let mut v4378: u32 = v4375 & 1u32;
    let mut v4379: u32 = 3131649206u32.wrapping_sub(v4378);
    let mut v4380: u64 = v4379 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1515, v4380);
    let mut v4382: u32 = v4377 & 2u32;
    let mut v4383: u32 = v4382 ^ 2u32;
    let mut v4384: u32 = v4383 << 1 as u64;
    let mut v4385: u32 = v4384 ^ 4294967295u32;
    let mut v4386: u32 = v4383.wrapping_add(v4385);
    let mut v4387: u64 = v4386 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1155, v4387);
    let mut v4389: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4128);
    let mut v4390: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2638);
    let mut v4391: u64 = v4390 ^ v4389;
    let mut v4392: u64 = temari_payload_read_sized::<4>(ctx, (*s).v764);
    let mut v4393: u64 = v4392 ^ v4391;
    let mut v4394: u64 = temari_payload_read_sized::<8>(ctx, (*s).v825);
    let mut v4395: u64 = v4394 ^ v4391;
    let mut v4396: u64 = temari_payload_read_sized::<4>(ctx, (*s).v756);
    let mut v4397: u64 = v4396 ^ v4391;
    let mut v4398: u32 = v4397 as u32;
    let mut v4399: u64 = temari_payload_read_sized::<4>(ctx, (*s).v254);
    let mut v4400: u64 = temari_payload_read_sized::<4>(ctx, (*s).v887);
    let mut v4401: u64 = v4400 ^ v4399;
    let mut v4402: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549920 as u64);
    temari_payload_write_sized::<8>(ctx, v4402, (*s).v4221);
    let mut v4404: u64 = temari_payload_read_sized::<4>(ctx, (*s).v309);
    let mut v4405: u32 = v4404 as u32;
    let mut v4406: u32 = (*s).v4220 ^ v4405;
    let mut v4407: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1161);
    let mut v4408: u32 = v4407 as u32;
    let mut v4409: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1131);
    let mut v4410: u32 = v4409 as u32;
    let mut v4411: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1159);
    let mut v4412: u32 = v4411 as u32;
    let mut v4413: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1664);
    let mut v4414: u64 = temari_payload_read_sized::<4>(ctx, (*s).v165);
    let mut v4415: u64 = v4414 ^ v4413;
    let mut v4416: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1522);
    let mut v4417: u64 = v4416 ^ v4414;
    let mut v4418: u64 = v4417 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v165, v4418);
    let mut v4420: u64 = temari_payload_read_sized::<4>(ctx, (*s).v760);
    let mut v4421: u64 = v4420 ^ (*s).v4306;
    let mut v4422: u32 = v4359 ^ 1913716922u32;
    let mut v4423: u64 = v4422 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v760, v4423);
    let mut v4425: u64 = temari_payload_read_sized::<4>(ctx, (*s).v472);
    let mut v4426: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3940);
    let mut v4427: u64 = v4426 ^ v4425;
    let mut v4428: u64 = v4427 & (4294967295 as u64);
    let mut v4429: u64 = v4428 ^ (1857688116 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v472, v4429);
    let mut v4431: u32 = v4353.wrapping_add(4000659622u32);
    let mut v4432: u32 = v4431.wrapping_sub(v4356);
    let mut v4433: u64 = temari_payload_read_sized::<4>(ctx, (*s).v371);
    let mut v4434: u64 = temari_payload_read_sized::<4>(ctx, (*s).v715);
    let mut v4435: u64 = v4434 ^ v4433;
    let mut v4436: u64 = v4435 & (4294967295 as u64);
    let mut v4437: u64 = v4436 ^ (4024277045 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v371, v4437);
    let mut v4439: u64 = (*s).v4299
        & (4294967295 as u64);
    let mut v4440: u64 = v4439 ^ (3169441842 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1792, v4440);
    let mut v4442: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1780);
    let mut v4443: u64 = v4442 & (4294967295 as u64);
    let mut v4444: u64 = v4443 ^ (2027838556 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1780, v4444);
    let mut v4446: u64 = temari_payload_read_sized::<8>(ctx, (*s).v343);
    let mut v4447: u64 = v4446 ^ v4434;
    let mut v4448: u64 = v4447 & (4294967295 as u64);
    let mut v4449: u64 = v4448 ^ (751104279 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v343, v4449);
    let mut v4451: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1804);
    let mut v4452: u64 = v4451 ^ v4434;
    let mut v4453: u64 = v4452 & (4294967295 as u64);
    let mut v4454: u64 = v4453 ^ (1640122932 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1804, v4454);
    let mut v4456: u32 = v4406 ^ v4408;
    let mut v4457: u32 = v4456 ^ 2153890306u32;
    let mut v4458: u64 = v4457 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1161, v4458);
    let mut v4460: u32 = v4432 ^ 1021123267u32;
    let mut v4461: u64 = v4460 as u64;
    let mut v4462: u64 = (*s).v4305
        & (4294967295 as u64);
    let mut v4463: u64 = v4462 ^ (1434471521 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v688, v4463);
    let mut v4465: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4180);
    let mut v4466: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4109);
    let mut v4467: u64 = v4466 ^ v4465;
    let mut v4468: u64 = v4467 & (4294967295 as u64);
    let mut v4469: u64 = temari_payload_read_sized::<4>(ctx, (*s).v338);
    temari_payload_write_sized::<4>(ctx, (*s).v1017, v4468);
    let mut v4471: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3984);
    let mut v4472: u64 = v4469 ^ v4471;
    let mut v4473: u64 = v4472 ^ v4467;
    let mut v4474: u64 = v4473 & (4294967295 as u64);
    let mut v4475: u64 = v4474 ^ (2107070777 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v338, v4475);
    let mut v4477: u64 = v4393 & (4294967295 as u64);
    let mut v4478: u64 = v4477 ^ (1922871532 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v764, v4478);
    let mut v4480: u64 = v4395 & (4294967295 as u64);
    let mut v4481: u64 = v4480 ^ (2611230546 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v825, v4481);
    let mut v4483: u32 = v4398 ^ 1525564536u32;
    let mut v4484: u64 = v4483 as u64;
    let mut v4485: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2611);
    let mut v4486: u64 = v4421 ^ v4485;
    let mut v4487: u32 = v4486 as u32;
    let mut v4488: u32 = (*s).v4288 ^ v4487;
    let mut v4489: u64 = v4488 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1784, v4489);
    let mut v4491: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2619);
    let mut v4492: u64 = v4491 ^ v4485;
    let mut v4493: u32 = v4492 as u32;
    let mut v4494: u32 = v4493 ^ 3124002759u32;
    let mut v4495: u64 = v4494 as u64;
    let mut v4496: u64 = v4401 & (4294967295 as u64);
    let mut v4497: u64 = v4496 ^ (190457097 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v254, v4497);
    let mut v4499: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1013);
    let mut v4500: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2659);
    let mut v4501: u64 = v4500 ^ v4499;
    let mut v4502: u32 = v4501 as u32;
    let mut v4503: u32 = v4502 ^ 2285238064u32;
    let mut v4504: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1008);
    let mut v4505: u64 = v4504 ^ v4500;
    let mut v4506: u32 = v4505 as u32;
    let mut v4507: u32 = v4506 ^ 1352790256u32;
    let mut v4508: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1034);
    let mut v4509: u64 = v4508 ^ v4500;
    let mut v4510: u32 = v4509 as u32;
    let mut v4511: u32 = v4510 ^ 1589222151u32;
    let mut v4512: u32 = v4406 ^ v4410;
    let mut v4513: u32 = v4512 ^ 3376538157u32;
    let mut v4514: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1799);
    let mut v4515: u32 = v4514 as u32;
    let mut v4516: u32 = v4515 ^ 3437512784u32;
    let mut v4517: u32 = v4406 ^ v4412;
    let mut v4518: u32 = v4517 ^ 1382801844u32;
    let mut v4519: u64 = v4518 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v309, v4519);
    let mut v4521: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1336);
    let mut v4522: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4045);
    let mut v4523: u64 = v4522 ^ v4521;
    let mut v4524: u64 = v4523 & (4294967295 as u64);
    let mut v4525: u64 = v4524 ^ (160267896 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1336, v4525);
    let mut v4527: u64 = v4415 & (4294967295 as u64);
    let mut v4528: u64 = v4527 ^ (3729074292 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1664, v4528);
    let mut v4530: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1340);
    let mut v4531: u64 = temari_payload_read_sized::<4>(ctx, (*s).v165);
    let mut v4532: u64 = v4531 ^ v4530;
    let mut v4533: u32 = v4532 as u32;
    let mut v4534: u32 = v4533 ^ 258773351u32;
    let mut v4535: u64 = v4534 as u64;
    let mut v4536: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1776);
    let mut v4537: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3940);
    let mut v4538: u64 = v4537 ^ v4536;
    let mut v4539: u32 = v4538 as u32;
    let mut v4540: u32 = v4539 ^ 2644342730u32;
    let mut v4541: u64 = v4540 as u64;
    let mut v4542: u64 = v4531 & (4294967295 as u64);
    let mut v4543: u64 = v4542 ^ (2774059883 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v165, v4543);
    let mut v4545: u64 = temari_payload_read_sized::<4>(ctx, (*s).v410);
    let mut v4546: u64 = v4545 & (4294967295 as u64);
    let mut v4547: u64 = v4546 ^ (4001352470 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v410, v4547);
    let mut v4549: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1784);
    let mut v4550: u32 = v4549 as u32;
    let mut v4551: u32 = v4550 ^ 928306912u32;
    let mut v4552: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1515);
    let mut v4553: u64 = v4552 & (4294967295 as u64);
    let mut v4554: u8 = ((v4553
        == (3131649206 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v4555: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1161);
    let mut v4556: u32 = v4555 as u32;
    let mut v4557: u64 = temari_payload_read_sized::<4>(ctx, (*s).v309);
    let mut v4558: u32 = v4557 as u32;
    let mut v4559: u64 = if v4554 as i32 != 0 {
        v4557
    } else {
        v4555
    };
    let mut v4560: u64 = v4559 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2488, v4560);
    let mut v4562: u32 = if v4554 as i32 != 0 {
        v4513
    } else {
        v4558
    };
    let mut v4563: u64 = v4562 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v309, v4563);
    let mut v4565: u32 = if v4554 as i32 != 0 {
        v4516
    } else {
        v4513
    };
    let mut v4566: u64 = v4565 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1131, v4566);
    let mut v4568: u32 = if v4554 as i32 != 0 {
        v4556
    } else {
        v4516
    };
    let mut v4569: u64 = v4568 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1799, v4569);
    let mut v4571: u64 = temari_payload_read_sized::<8>(ctx, (*s).v760);
    let mut v4572: u32 = v4571 as u32;
    let mut v4573: u32 = if v4554 as i32 != 0 {
        v4503
    } else {
        v4572
    };
    let mut v4574: u64 = v4573 as u64;
    let mut v4575: u32 = if v4554 as i32 != 0 {
        v4507
    } else {
        v4503
    };
    let mut v4576: u64 = v4575 as u64;
    let mut v4577: u32 = if v4554 as i32 != 0 {
        v4572
    } else {
        v4511
    };
    let mut v4578: u64 = v4577 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v760, v4578);
    let mut v4580: u32 = if v4554 as i32 != 0 {
        v4511
    } else {
        v4507
    };
    let mut v4581: u64 = v4580 as u64;
    let mut v4582: u64 = temari_payload_read_sized::<8>(ctx, (*s).v343);
    let mut v4583: u64 = temari_payload_read_sized::<4>(ctx, (*s).v371);
    let mut v4584: u32 = v4583 as u32;
    let mut v4585: u32 = v4582 as u32;
    let mut v4586: u32 = if v4554 as i32 != 0 {
        v4584
    } else {
        v4585
    };
    let mut v4587: u64 = v4586 as u64;
    let mut v4588: u32 = if v4554 as i32 != 0 {
        v4551
    } else {
        v4584
    };
    let mut v4589: u64 = v4588 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v371, v4589);
    let mut v4591: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1804);
    let mut v4592: u32 = v4591 as u32;
    let mut v4593: u64 = if v4554 as i32 != 0 {
        v4582
    } else {
        v4591
    };
    let mut v4594: u64 = v4593 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v343, v4594);
    let mut v4596: u32 = if v4554 as i32 != 0 {
        v4592
    } else {
        v4551
    };
    let mut v4597: u64 = v4596 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1784, v4597);
    let mut v4599: u64 = temari_payload_read_sized::<4>(ctx, (*s).v629);
    let mut v4600: u64 = temari_payload_read_sized::<4>(ctx, (*s).v625);
    let mut v4601: u64 = if v4554 as i32 != 0 {
        v4600
    } else {
        v4599
    };
    let mut v4602: u64 = v4601 & (4294967295 as u64);
    let mut v4603: u64 = temari_payload_read_sized::<8>(ctx, (*s).v618);
    let mut v4604: u64 = if v4554 as i32 != 0 {
        v4603
    } else {
        v4600
    };
    let mut v4605: u64 = v4604 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v625, v4605);
    let mut v4607: u64 = temari_payload_read_sized::<4>(ctx, (*s).v635);
    let mut v4608: u64 = if v4554 as i32 != 0 {
        v4607
    } else {
        v4603
    };
    let mut v4609: u64 = v4608 & (4294967295 as u64);
    let mut v4610: u64 = temari_payload_read_sized::<8>(ctx, (*s).v825);
    let mut v4611: u64 = temari_payload_read_sized::<4>(ctx, (*s).v764);
    let mut v4612: u64 = if v4554 as i32 != 0 {
        v4611
    } else {
        v4610
    };
    let mut v4613: u64 = v4612 & (4294967295 as u64);
    let mut v4614: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1712);
    let mut v4615: u32 = v4614 as u32;
    let mut v4616: u64 = if v4554 as i32 != 0 {
        v4614
    } else {
        v4611
    };
    let mut v4617: u64 = v4616 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v764, v4617);
    temari_payload_write_sized::<4>(ctx, (*s).v887, v4484);
    let mut v4620: u32 = if v4554 as i32 != 0 {
        v4483
    } else {
        v4615
    };
    let mut v4621: u64 = v4620 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1712, v4621);
    let mut v4623: u64 = temari_payload_read_sized::<4>(ctx, (*s).v891);
    let mut v4624: u64 = temari_payload_read_sized::<4>(ctx, (*s).v254);
    let mut v4625: u32 = v4624 as u32;
    let mut v4626: u64 = if v4554 as i32 != 0 {
        v4624
    } else {
        v4623
    };
    let mut v4627: u64 = v4626 & (4294967295 as u64);
    let mut v4628: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550512 as u64);
    temari_payload_write_sized::<4>(ctx, v4628, v4627);
    let mut v4630: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550552 as u64);
    temari_payload_write_sized::<4>(ctx, v4630, v4495);
    let mut v4632: u32 = if v4554 as i32 != 0 {
        v4494
    } else {
        v4625
    };
    let mut v4633: u64 = v4632 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v254, v4633);
    let mut v4635: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1664);
    temari_payload_write_sized::<4>(ctx, (*s).v1340, v4535);
    let mut v4637: u32 = v4635 as u32;
    let mut v4638: u32 = if v4554 as i32 != 0 {
        v4534
    } else {
        v4637
    };
    let mut v4639: u64 = v4638 as u64;
    let mut v4640: u64 = temari_payload_read_sized::<4>(ctx, (*s).v165);
    temari_payload_write_sized::<8>(ctx, (*s).v1522, v4461);
    let mut v4642: u32 = v4640 as u32;
    let mut v4643: u32 = if v4554 as i32 != 0 {
        v4460
    } else {
        v4642
    };
    let mut v4644: u64 = v4643 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1776, v4541);
    let mut v4646: u64 = temari_payload_read_sized::<4>(ctx, (*s).v472);
    let mut v4647: u32 = v4646 as u32;
    let mut v4648: u32 = if v4554 as i32 != 0 {
        v4647
    } else {
        v4540
    };
    let mut v4649: u64 = v4648 as u64;
    let mut v4650: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550368 as u64);
    temari_payload_write_sized::<4>(ctx, v4650, v4649);
    let mut v4652: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1780);
    let mut v4653: u64 = temari_payload_read_sized::<4>(ctx, (*s).v410);
    let mut v4654: u64 = if v4554 as i32 != 0 {
        v4653
    } else {
        v4652
    };
    let mut v4655: u64 = temari_payload_read_sized::<4>(ctx, (*s).v688);
    let mut v4656: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1792);
    let mut v4657: u64 = if v4554 as i32 != 0 {
        v4656
    } else {
        v4655
    };
    let mut v4658: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1155);
    let mut v4659: u64 = v4658 & (4294967295 as u64);
    let mut v4660: u8 = ((v4659
        == (4294967295 as u64)) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v4661: u64 = if v4660 as i32 != 0 {
        v4654
    } else {
        v4657
    };
    let mut v4662: u64 = v4661 & (4294967295 as u64);
    let mut v4663: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550448 as u64);
    temari_payload_write_sized::<4>(ctx, v4663, v4662);
    let mut v4665: u64 = if v4660 as i32 != 0 {
        v4657
    } else {
        v4654
    };
    let mut v4666: u64 = v4665 & (4294967295 as u64);
    let mut v4667: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550208 as u64);
    temari_payload_write_sized::<4>(ctx, v4667, v4666);
    let mut v4669: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550328 as u64);
    temari_payload_write_sized::<4>(ctx, v4669, v4602);
    temari_payload_write_sized::<8>(ctx, (*s).v618, v4609);
    let mut v4672: u64 = if v4660 as i32 != 0 {
        v4608
    } else {
        v4601
    };
    let mut v4673: u64 = v4672 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1008, v4673);
    let mut v4675: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550336 as u64);
    temari_payload_write_sized::<4>(ctx, v4675, v4613);
    let mut v4677: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1712);
    let mut v4678: u64 = if v4660 as i32 != 0 {
        v4677
    } else {
        v4612
    };
    let mut v4679: u64 = v4678 & (4294967295 as u64);
    let mut v4680: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550184 as u64);
    temari_payload_write_sized::<4>(ctx, v4680, v4679);
    temari_payload_write_sized::<4>(ctx, (*s).v1013, v4576);
    let mut v4683: u64 = temari_payload_read_sized::<4>(ctx, (*s).v760);
    let mut v4684: u32 = v4683 as u32;
    let mut v4685: u32 = if v4660 as i32 != 0 {
        v4684
    } else {
        v4575
    };
    let mut v4686: u64 = v4685 as u64;
    let mut v4687: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550648 as u64);
    temari_payload_write_sized::<4>(ctx, v4687, v4686);
    temari_payload_write_sized::<4>(ctx, (*s).v1034, v4581);
    temari_payload_write_sized::<4>(ctx, (*s).v756, v4574);
    let mut v4691: u32 = if v4660 as i32 != 0 {
        v4573
    } else {
        v4580
    };
    let mut v4692: u64 = v4691 as u64;
    let mut v4693: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550376 as u64);
    temari_payload_write_sized::<8>(ctx, v4693, v4692);
    let mut v4695: u64 = temari_payload_read_sized::<4>(ctx, (*s).v309);
    let mut v4696: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1799);
    let mut v4697: u64 = if v4660 as i32 != 0 {
        v4696
    } else {
        v4695
    };
    let mut v4698: u64 = v4697 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v2557, v4698);
    let mut v4700: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2488);
    let mut v4701: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1131);
    let mut v4702: u64 = if v4660 as i32 != 0 {
        v4701
    } else {
        v4700
    };
    let mut v4703: u64 = v4702 & (4294967295 as u64);
    let mut v4704: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550272 as u64);
    temari_payload_write_sized::<4>(ctx, v4704, v4703);
    let mut v4706: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550304 as u64);
    temari_payload_write_sized::<4>(ctx, v4706, v4639);
    temari_payload_write_sized::<4>(ctx, (*s).v2611, v4644);
    let mut v4709: u32 = if v4660 as i32 != 0 {
        v4643
    } else {
        v4638
    };
    let mut v4710: u64 = v4709 as u64;
    let mut v4711: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550592 as u64);
    temari_payload_write_sized::<4>(ctx, v4711, v4710);
    let mut v4713: u64 = temari_payload_read_sized::<4>(ctx, (*s).v371);
    let mut v4714: u64 = temari_payload_read_sized::<4>(ctx, (*s).v343);
    let mut v4715: u64 = if v4660 as i32 != 0 {
        v4714
    } else {
        v4713
    };
    let mut v4716: u32 = v4715 as u32;
    let mut v4717: u64 = v4715 & (4294967295 as u64);
    let mut v4718: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550456 as u64);
    temari_payload_write_sized::<4>(ctx, v4718, v4587);
    let mut v4720: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1784);
    let mut v4721: u32 = v4720 as u32;
    let mut v4722: u32 = if v4660 as i32 != 0 {
        v4721
    } else {
        v4586
    };
    let mut v4723: u64 = v4722 as u64;
    let mut v4724: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550832 as u64);
    temari_payload_write_sized::<4>(ctx, v4724, v4723);
    let mut v4726: u64 = temari_payload_read_sized::<8>(ctx, (*s).v3881);
    let mut v4727: u64 = v4726 & (4294967295 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1161, v4727);
    let mut v4729: u32 = v4726 as u32;
    let mut v4730: u32 = v4729 & 255u32;
    let mut v4731: u32 = (v4729 as u64 >> 8 as u64)
        as u32;
    let mut v4732: u32 = v4731 & 255u32;
    let mut v4733: u64 = temari_payload_read_sized::<8>(ctx, (*s).v873);
    let mut v4734: u64 = v4733
        .wrapping_add(18446744072050851757 as u64);
    let mut v4735: u64 = v4726 >> 22 as u64;
    let mut v4736: u64 = v4735 & (1020 as u64);
    let mut v4737: u64 = v4736 ^ (480 as u64);
    let mut v4738: u64 = v4734.wrapping_add(v4737);
    let mut v4739: u64 = temari_payload_read_sized::<4>(ctx, v4738);
    let mut v4740: u32 = v4739 as u32;
    let mut v4741: u32 = v4740 ^ 2756522325u32;
    let mut v4742: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2574);
    let mut v4743: u64 = v4742 << 1 as u64;
    let mut v4744: u64 = v4743 & (3544656022 as u64);
    let mut v4745: u64 = v4743 & (39131422 as u64);
    let mut v4746: u64 = v4742
        .wrapping_add(1772328011 as u64);
    let mut v4747: u64 = v4746.wrapping_sub(v4744);
    let mut v4748: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3852);
    let mut v4749: u64 = v4742
        .wrapping_add(19565711 as u64);
    let mut v4750: u64 = v4749.wrapping_sub(v4745);
    let mut v4751: u64 = v4748 ^ v4747;
    let mut v4752: u64 = v4751 ^ (92752438 as u64);
    let mut v4753: u64 = temari_payload_read_sized::<8>(ctx, (*s).v443);
    let mut v4754: u64 = v4753
        .wrapping_add(1 as u64);
    let mut v4755: u64 = v4754.wrapping_add(v4752);
    let mut v4756: u64 = v4755 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v1159, v4756);
    let mut v4758: u64 = v4748 ^ v4750;
    let mut v4759: u64 = v4758 ^ (1829655282 as u64);
    let mut v4760: u64 = v4754.wrapping_add(v4759);
    let mut v4761: u64 = v4760 & (4294967295 as u64);
    let mut v4762: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550120 as u64);
    temari_payload_write_sized::<8>(ctx, v4762, v4761);
    let mut v4764: u64 = temari_payload_read_sized::<8>(ctx, (*s).v4015);
    let mut v4765: u32 = v4764 as u32;
    let mut v4766: u32 = v4765 << 1 as u64;
    let mut v4767: u32 = v4766.wrapping_add(2255587434u32);
    let mut v4768: u32 = v4767 & 3694328278u32;
    let mut v4769: u32 = v4765.wrapping_sub(v4768);
    let mut v4770: u64 = v4769 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v262, v4770);
    let mut v4772: u32 = v4769 & 2u32;
    let mut v4773: u32 = v4772 ^ 2u32;
    let mut v4774: u32 = v4772 | 3617452021u32;
    let mut v4775: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4003);
    let mut v4776: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4021);
    let mut v4777: u64 = v4776 ^ v4775;
    let mut v4778: u32 = v4777 as u32;
    let mut v4779: u32 = v4773 << 1 as u64;
    let mut v4780: u32 = v4779.wrapping_add(v4774);
    let mut v4781: u64 = v4780 as u64;
    let mut v4782: u32 = v4780.wrapping_add(677515272u32);
    let mut v4783: u32 = (v4782 as i32 >> 31 as u64)
        as u32;
    let mut v4784: u32 = v4783 << 1 as u64;
    let mut v4785: u32 = v4784 & 2303853926u32;
    let mut v4786: u32 = v4783.wrapping_add(1151926963u32);
    let mut v4787: u32 = v4786.wrapping_sub(v4785);
    let mut v4788: u32 = v4787 ^ 1151926963u32;
    let mut v4789: u32 = v4788 & v4778;
    let mut v4790: u64 = v4789 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v2574, v4790);
    let mut v4792: u32 = v4732 ^ 232u32;
    let mut v4793: u32 = v4792 << 1 as u64;
    let mut v4794: u32 = v4793 & 52u32;
    let mut v4795: u32 = v4792.wrapping_add(536091418u32);
    let mut v4796: u32 = v4795.wrapping_sub(v4794);
    let mut v4797: u32 = v4796 ^ 267459330u32;
    let mut v4798: u32 = v4797 << 1 as u64;
    let mut v4799: u32 = v4798 & 537401684u32;
    let mut v4800: u32 = v4797.wrapping_add(1047854250u32);
    let mut v4801: u32 = v4800.wrapping_sub(v4799);
    let mut v4802: u32 = v4801 ^ 779222018u32;
    let mut v4803: u64 = v4802 as u64;
    let mut v4804: u64 = temari_payload_read_sized::<8>(ctx, (*s).v26);
    let mut v4805: u64 = v4804
        .wrapping_add(18446744073422037669 as u64);
    let mut v4806: u64 = v4803 << 2 as u64;
    let mut v4807: u64 = v4805.wrapping_add(v4806);
    let mut v4808: u64 = temari_payload_read_sized::<4>(ctx, v4807);
    let mut v4809: u32 = v4808 as u32;
    let mut v4810: u32 = v4809 ^ 2894734276u32;
    let mut v4811: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1161);
    let mut v4812: u32 = v4811 as u32;
    let mut v4813: u32 = (v4812 as u64 >> 16 as u64)
        as u32;
    let mut v4814: u32 = v4813 & 255u32;
    let mut v4815: u32 = v4814 ^ 129u32;
    let mut v4816: u32 = v4815 << 1 as u64;
    let mut v4817: u32 = v4816 & 114u32;
    let mut v4818: u32 = v4815.wrapping_add(1868379449u32);
    let mut v4819: u32 = v4818.wrapping_sub(v4817);
    let mut v4820: u32 = v4819 ^ 1046385705u32;
    let mut v4821: u32 = v4820 << 1 as u64;
    let mut v4822: u32 = v4821 & 34016826u32;
    let mut v4823: u32 = v4820.wrapping_add(697009949u32);
    let mut v4824: u32 = v4823.wrapping_sub(v4822);
    let mut v4825: u32 = v4814 ^ 198u32;
    let mut v4826: u32 = v4825 << 1 as u64;
    let mut v4827: u32 = v4826 & 396u32;
    let mut v4828: u32 = v4825.wrapping_add(2169529542u32);
    let mut v4829: u32 = v4828.wrapping_sub(v4827);
    let mut v4830: u32 = v4829 ^ 1104634954u32;
    let mut v4831: u32 = v4830 << 1 as u64;
    let mut v4832: u32 = v4831 & 2164524956u32;
    let mut v4833: u32 = v4830.wrapping_add(3553276878u32);
    let mut v4834: u32 = v4833.wrapping_sub(v4832);
    let mut v4835: u32 = v4834 ^ 323859408u32;
    let mut v4836: u64 = v4835 as u64;
    let mut v4837: u64 = temari_payload_read_sized::<8>(ctx, (*s).v722);
    let mut v4838: u64 = v4837
        .wrapping_add(18446744072288706801 as u64);
    let mut v4839: u64 = v4836 << 2 as u64;
    let mut v4840: u64 = v4838.wrapping_add(v4839);
    let mut v4841: u64 = temari_payload_read_sized::<4>(ctx, v4840);
    let mut v4842: u32 = v4841 as u32;
    let mut v4843: u32 = v4730 ^ 103u32;
    let mut v4844: u32 = v4843 << 1 as u64;
    let mut v4845: u32 = v4844 & 124u32;
    let mut v4846: u32 = v4843.wrapping_add(87917118u32);
    let mut v4847: u32 = v4846.wrapping_sub(v4845);
    let mut v4848: u32 = v4847 ^ 3901756u32;
    let mut v4849: u32 = v4848 << 1 as u64;
    let mut v4850: u32 = v4849 & 167773166u32;
    let mut v4851: u32 = v4848.wrapping_add(1871245815u32);
    let mut v4852: u32 = v4851.wrapping_sub(v4850);
    let mut v4853: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v4810 as u64
    } else {
        (v4810 as u64)
            << (8 as u64 & 31 as u64)
            | v4810 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4854: u32 = v4852 ^ 1787755160u32;
    let mut v4855: u64 = v4854 as u64;
    let mut v4856: u64 = temari_payload_read_sized::<8>(ctx, (*s).v520);
    let mut v4857: u64 = v4855 << 2 as u64;
    let mut v4858: u64 = v4857
        .wrapping_add(18446744071697326481 as u64);
    let mut v4859: u64 = v4858.wrapping_add(v4856);
    let mut v4860: u64 = temari_payload_read_sized::<4>(ctx, v4859);
    let mut v4861: u32 = v4860 as u32;
    let mut v4862: u32 = v4853 ^ v4861;
    let mut v4863: u32 = v4730 ^ 35u32;
    let mut v4864: u32 = v4863 << 1 as u64;
    let mut v4865: u32 = v4864 & 208u32;
    let mut v4866: u32 = v4863.wrapping_add(10058600u32);
    let mut v4867: u32 = v4866.wrapping_sub(v4865);
    let mut v4868: u32 = v4867 ^ 35404668u32;
    let mut v4869: u32 = v4868 << 1 as u64;
    let mut v4870: u32 = v4869 & 659926u32;
    let mut v4871: u32 = v4868.wrapping_add(1830234347u32);
    let mut v4872: u32 = v4871.wrapping_sub(v4870);
    let mut v4873: u32 = v4730 ^ 181u32;
    let mut v4874: u32 = v4873 << 1 as u64;
    let mut v4875: u32 = v4874 & 466u32;
    let mut v4876: u32 = v4873.wrapping_add(58849513u32);
    let mut v4877: u32 = v4876.wrapping_sub(v4875);
    let mut v4878: u32 = v4877 ^ 294777521u32;
    let mut v4879: u32 = v4878 << 1 as u64;
    let mut v4880: u32 = v4879 & 69212498u32;
    let mut v4881: u32 = v4878.wrapping_add(1849269417u32);
    let mut v4882: u32 = v4881.wrapping_sub(v4880);
    let mut v4883: u32 = v4872 ^ 1705874776u32;
    let mut v4884: u32 = v4883.wrapping_add(1u32);
    let mut v4885: u32 = v4884 ^ 1011285354u32;
    let mut v4886: u32 = v4882 ^ 2083100256u32;
    let mut v4887: u32 = v4885.wrapping_add(v4886);
    let mut v4888: u32 = v4884 << 1 as u64;
    let mut v4889: u32 = v4888 & 2022570708u32;
    let mut v4890: u32 = v4887.wrapping_add(v4889);
    let mut v4891: u32 = v4890 << 1 as u64;
    let mut v4892: u32 = v4891.wrapping_add(2272396588u32);
    let mut v4893: u32 = v4892 & 2614606660u32;
    let mut v4894: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v4741 as u64
    } else {
        (v4741 as u64)
            << (24 as u64 & 31 as u64)
            | v4741 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4895: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3623);
    let mut v4896: u32 = v4895 as u32;
    let mut v4897: u32 = v4824 ^ v4842;
    let mut v4898: u32 = v4897 ^ 2034171688u32;
    let mut v4899: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v4898 as u64
    } else {
        (v4898 as u64)
            << (16 as u64 & 31 as u64)
            | v4898 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v4900: u32 = v4890.wrapping_add(296017976u32);
    let mut v4901: u32 = v4900.wrapping_sub(v4893);
    let mut v4902: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3953);
    let mut v4903: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3968);
    let mut v4904: u32 = v4894 ^ v4901;
    let mut v4905: u32 = v4904 ^ v4896;
    let mut v4906: u32 = v4905 ^ v4899;
    let mut v4907: u32 = v4906 ^ v4862;
    let mut v4908: u32 = v4907 ^ 304631459u32;
    let mut v4909: u64 = v4908 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v1804, v4909);
    let mut v4911: u64 = temari_payload_read_sized::<4>(ctx, (*s).v448);
    let mut v4912: u32 = v4911 as u32;
    let mut v4913: u32 = v4908 ^ v4912;
    let mut v4914: u32 = v4913 ^ 576131243u32;
    let mut v4915: u64 = v4914 as u64;
    let mut v4916: u64 = temari_payload_read_sized::<4>(ctx, (*s).v1806);
    let mut v4917: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2659);
    let mut v4918: u64 = v4917 ^ v4916;
    let mut v4919: u64 = v4918 & (4294967295 as u64);
    let mut v4920: u64 = v4919 ^ (3484774696 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v1806, v4920);
    let mut v4922: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3340);
    let mut v4923: u64 = temari_payload_read_sized::<4>(ctx, (*s).v4045);
    let mut v4924: u64 = v4923 ^ v4922;
    let mut v4925: u64 = v4924 & (4294967295 as u64);
    let mut v4926: u64 = v4925 ^ (3896137609 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v3340, v4926);
    let mut v4928: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3885);
    let mut v4929: u64 = temari_payload_read_sized::<4>(ctx, (*s).v715);
    let mut v4930: u64 = v4929 ^ v4928;
    let mut v4931: u32 = v4930 as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v448, v4915);
    let mut v4933: u32 = v4914 ^ v4931;
    let mut v4934: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3889);
    let mut v4935: u32 = v4934 as u32;
    let mut v4936: u32 = v4933 ^ v4935;
    let mut v4937: u32 = v4936 ^ 1760604066u32;
    let mut v4938: u64 = v4937 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3889, v4938);
    let mut v4940: u32 = v4933 ^ 1863259476u32;
    let mut v4941: u64 = v4940 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v3885, v4941);
    temari_payload_write_sized::<4>(ctx, (*s).v3881, v4781);
    let mut v4944: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3921);
    let mut v4945: u8 = ((v4780
        == 3617452023 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v4946: u32 = v4784 & 356204840u32;
    let mut v4947: u32 = 0u32.wrapping_sub(v4946);
    let mut v4948: u32 = v4783.wrapping_add(178102420u32);
    let mut v4949: u32 = v4948.wrapping_sub(v4946);
    let mut v4950: u32 = v4949 ^ 178102420u32;
    let mut v4951: u32 = v4902 as u32;
    let mut v4952: u32 = v4951 ^ 253310731u32;
    let mut v4953: u32 = v4903 as u32;
    let mut v4954: u32 = v4953 ^ 4041656564u32;
    let mut v4955: u32 = v4952.wrapping_add(1u32);
    let mut v4956: u32 = v4955.wrapping_add(v4954);
    let mut v4957: u32 = v4956 << 1 as u64;
    let mut v4958: u32 = v4957 & 4205006734u32;
    let mut v4959: u32 = v4956 ^ 4249987015u32;
    let mut v4960: u32 = v4959.wrapping_add(44980281u32);
    let mut v4961: u32 = v4960.wrapping_add(v4958);
    let mut v4962: u32 = v4961 & v4950;
    let mut v4963: u32 = v4953 ^ 253310731u32;
    let mut v4964: u32 = v4962 ^ 327122941u32;
    let mut v4965: u32 = v4964.wrapping_add(v4963);
    let mut v4966: u64 = v4947 as u64;
    let mut v4967: u64 = v4783 as u64;
    let mut v4968: u64 = v4862 as u64;
    let mut v4969: u64 = v4843 as u64;
    let mut v4970: u64 = v4774 as u64;
    let mut v4971: u64 = v4773 as u64;
    let mut v4972: u64 = temari_payload_read_sized::<4>(ctx, (*s).v3910);
    let mut v4973: u64 = if v4945 as i32 != 0 {
        v4972
    } else {
        v4944
    };
    let mut v4974: u64 = v4973 & (4294967295 as u64);
    let mut v4975: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549864 as u64);
    temari_payload_write_sized::<4>(ctx, v4975, v4974);
    let mut v4977: u32 = v4962 << 1 as u64;
    let mut v4978: u32 = v4977 & 654245882u32;
    let mut v4979: u32 = v4965.wrapping_add(v4978);
    let mut v4980: u64 = v4979 as u64;
    let mut v4981: u32 = v4979.wrapping_add(93956521u32);
    let mut v4982: u64 = v4981 as u64;
    let mut v4983: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550248 as u64);
    temari_payload_write_sized::<4>(ctx, v4983, v4982);
    let mut v4985: u64 = temari_payload_read_sized::<4>(ctx, v4663);
    let mut v4986: u32 = v4985 as u32;
    let mut v4987: u32 = v4986 ^ 1691986073u32;
    let mut v4988: u32 = v4987.wrapping_add(1606358862u32);
    let mut v4989: u32 = v4988 ^ 3757954027u32;
    let mut v4990: u32 = v4716 ^ 1934994887u32;
    let mut v4991: u32 = v4988 << 1 as u64;
    let mut v4992: u32 = v4991 & 3220940758u32;
    let mut v4993: u32 = v4990.wrapping_add(537013269u32);
    let mut v4994: u32 = v4993.wrapping_add(v4989);
    let mut v4995: u32 = v4994.wrapping_add(v4992);
    let mut v4996: u64 = temari_payload_read_sized::<4>(ctx, v4704);
    let mut v4997: u32 = v4996 as u32;
    let mut v4998: u32 = v4997 ^ 1379680259u32;
    let mut v4999: u64 = v4998 as u64;
    let mut v5000: u32 = v4998 << 1 as u64;
    let mut v5001: u32 = v5000.wrapping_add(991913030u32);
    let mut v5002: u32 = v5001 & 970000462u32;
    let mut v5003: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549928 as u64);
    temari_payload_write_sized::<8>(ctx, v5003, v4999);
    let mut v5005: u32 = v4998.wrapping_add(980956746u32);
    let mut v5006: u32 = v5005.wrapping_sub(v5002);
    let mut v5007: u64 = temari_payload_read_sized::<4>(ctx, v4687);
    let mut v5008: u64 = temari_payload_read_sized::<4>(ctx, (*s).v2557);
    let mut v5009: u64 = v5008 ^ v5007;
    let mut v5010: u32 = v5009 as u32;
    let mut v5011: u32 = v5006 ^ v5010;
    let mut v5012: u32 = v4995 ^ 2075312095u32;
    temari_payload_write_sized::<4>(ctx, (*s).v3852, v4717);
    let mut v5014: u32 = v4716 ^ 2359972408u32;
    let mut v5015: u32 = v4995 << 1 as u64;
    let mut v5016: u32 = v5015 & 4150624190u32;
    let mut v5017: u32 = v5014.wrapping_add(2584656912u32);
    let mut v5018: u32 = v5017.wrapping_add(v5012);
    let mut v5019: u32 = v5018.wrapping_add(v5016);
    let mut v5020: u32 = v5019 ^ 1073205229u32;
    let mut v5021: u32 = v5019 << 1 as u64;
    let mut v5022: u32 = v5021 & 2146410458u32;
    let mut v5023: u32 = v5022.wrapping_add(v5020);
    let mut v5024: u64 = temari_payload_read_sized::<4>(ctx, v4724);
    let mut v5025: u32 = v5024 as u32;
    let mut v5026: u32 = v5025 ^ 1934994887u32;
    let mut v5027: u32 = v5026 << 1 as u64;
    let mut v5028: u32 = v5027.wrapping_add(1322573736u32);
    let mut v5029: u32 = v5028 & 1583239928u32;
    let mut v5030: u32 = v5026.wrapping_add(2526648656u32);
    let mut v5031: u32 = v5030.wrapping_sub(v5029);
    let mut v5032: u32 = v5031 ^ 1364210893u32;
    let mut v5033: u64 = temari_payload_read_sized::<4>(ctx, v4667);
    let mut v5034: u32 = v5033 as u32;
    let mut v5035: u32 = v5034 ^ 3761233288u32;
    let mut v5036: u32 = v5032.wrapping_add(v5035);
    let mut v5037: u32 = v5036 << 1 as u64;
    let mut v5038: u32 = v5037.wrapping_add(2u32);
    let mut v5039: u32 = v5038 & 199544660u32;
    let mut v5040: u32 = v5011 << 1 as u64;
    let mut v5041: u32 = v5040 ^ 4111975458u32;
    let mut v5042: u32 = v5041 << 1 as u64;
    let mut v5043: u32 = v5042 & 1972969696u32;
    let mut v5044: u32 = v5041.wrapping_add(986484848u32);
    let mut v5045: u32 = v5044.wrapping_sub(v5043);
    let mut v5046: u32 = v5023 << 1 as u64;
    let mut v5047: u32 = v5046.wrapping_add(2148556838u32);
    let mut v5048: u32 = v5047 ^ 3036376794u32;
    let mut v5049: u32 = v5047 << 1 as u64;
    let mut v5050: u32 = v5049 & 1777786292u32;
    let mut v5051: u32 = v5050.wrapping_add(v5048);
    let mut v5052: u32 = v5051 << 1 as u64;
    let mut v5053: u32 = v5052.wrapping_add(3141450090u32);
    let mut v5054: u32 = v5053 & 4068191752u32;
    let mut v5055: u32 = v5051.wrapping_sub(v5054);
    let mut v5056: u32 = v5036.wrapping_add(99772331u32);
    let mut v5057: u32 = v5056.wrapping_sub(v5039);
    let mut v5058: u32 = v5057 ^ 1210803188u32;
    let mut v5059: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1008);
    let mut v5060: u32 = v5059 as u32;
    let mut v5061: u32 = v5060 ^ 1308763680u32;
    let mut v5062: u64 = v5061 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v1008, v5062);
    let mut v5064: u32 = v5058.wrapping_add(v5061);
    let mut v5065: u32 = v5064 ^ 4256160767u32;
    let mut v5066: u32 = v5064 << 1 as u64;
    let mut v5067: u32 = v5066 & 4217354238u32;
    let mut v5068: u32 = v5065.wrapping_add(38806529u32);
    let mut v5069: u32 = v5068.wrapping_add(v5067);
    let mut v5070: u32 = (v5069 as u64 >> 1 as u64)
        as u32;
    let mut v5071: u32 = v5070 ^ 2037873615u32;
    let mut v5072: u32 = v5069 & 4075747230u32;
    let mut v5073: u32 = v5071.wrapping_add(v5072);
    let mut v5074: u32 = v5045 ^ 972552126u32;
    let mut v5075: u32 = v5074 << 1 as u64;
    let mut v5076: u32 = v5075.wrapping_add(398388194u32);
    let mut v5077: u32 = v5076 & 3726567538u32;
    let mut v5078: u32 = v5074.wrapping_sub(v5077);
    let mut v5079: u32 = v5078.wrapping_add(2062477866u32);
    let mut v5080: u64 = v5079 as u64;
    let mut v5081: u32 = v5073 << 1 as u64;
    let mut v5082: u32 = v5081.wrapping_add(1779228838u32);
    let mut v5083: u32 = v5082 & 4155385118u32;
    let mut v5084: u32 = v5073.wrapping_sub(v5083);
    let mut v5085: u64 = (*s)
        .v6
        .wrapping_add(18446744073709535104 as u64);
    let mut v5086: u64 = temari_payload_read_sized::<8>(ctx, v5085);
    let mut v5087: u64 = v5086
        .wrapping_add(8 as u64);
    let mut v5088: u64 = temari_payload_read_sized::<8>(ctx, v5087);
    let mut v5089: u64 = v5088 << 3 as u64;
    let mut v5090: u64 = v5089 & (8 as u64);
    let mut v5091: u64 = v5090.wrapping_add(v5086);
    let mut v5092: u64 = temari_payload_read_sized::<8>(ctx, v5091);
    let mut v5093: u64 = v5092 << 3 as u64;
    let mut v5094: u64 = v5093 & (8 as u64);
    let mut v5095: u64 = v5094.wrapping_add(v5086);
    let mut v5096: u64 = temari_payload_read_sized::<8>(ctx, v5095);
    temari_payload_write_sized::<8>(ctx, (*s).v1161, v5086);
    let mut v5098: u64 = v5096 << 3 as u64;
    let mut v5099: u64 = v5098 & (8 as u64);
    let mut v5100: u64 = v5099.wrapping_add(v5086);
    let mut v5101: u64 = temari_payload_read_sized::<4>(ctx, v5100);
    let mut v5102: u32 = v5101 as u32;
    let mut v5103: u32 = v5102 & 1u32;
    let mut v5104: u32 = v5102 << 1 as u64;
    let mut v5105: u32 = v5104 & 2u32;
    let mut v5106: u32 = v5105.wrapping_sub(v5103);
    let mut v5107: u32 = v5106.wrapping_add(692377818u32);
    let mut v5108: u32 = v5107 ^ 3753051690u32;
    let mut v5109: u32 = v5106 << 1 as u64;
    let mut v5110: u32 = v5109.wrapping_add(1384755636u32);
    let mut v5111: u32 = v5110 & 3991911906u32;
    let mut v5112: u32 = v5111 ^ 1082765730u32;
    let mut v5113: u32 = v5108.wrapping_add(533449486u32);
    let mut v5114: u32 = v5113.wrapping_add(v5112);
    let mut v5115: u64 = v5114 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v443, v5115);
    let mut v5117: u64 = temari_payload_read_sized::<8>(ctx, (*s).v653);
    let mut v5118: u64 = v5117 << 32 as u64;
    let mut v5119: u64 = (*s)
        .p1
        .wrapping_add(29520 as u64);
    let mut v5120: u64 = (v5118 as i64 >> 30 as u64)
        as u64;
    let mut v5121: u64 = v5119.wrapping_add(v5120);
    let mut v5122: u64 = temari_payload_read_sized::<4>(ctx, v5121);
    let mut v5123: u64 = v5122 << 32 as u64;
    let mut v5124: u64 = (v5123 as i64 >> 32 as u64)
        as u64;
    let mut v5125: u64 = (*s)
        .p1
        .wrapping_add(4181650 as u64);
    let mut v5126: u64 = v5125.wrapping_add(v5124);
    let mut v5127: u64 = v5117
        .wrapping_add(4294967294 as u64);
    let mut v5128: u64 = v5127 & (4294967295 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v722, v5128);
    let mut v5130: u64 = temari_payload_read_sized::<8>(ctx, (*s).v873);
    let mut v5131: u64 = v5130
        .wrapping_add(18446744072050851757 as u64);
    let mut v5132: u64 = (*s)
        .v6
        .wrapping_add(18446744073709549848 as u64);
    temari_payload_write_sized::<8>(ctx, v5132, v5131);
    let mut v5134: u64 = temari_payload_read_sized::<8>(ctx, (*s).v262);
    let mut v5135: u64 = v5134
        .wrapping_add(1892932350 as u64);
    let mut v5136: u64 = v5135 & (4294967295 as u64);
    let mut v5137: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550568 as u64);
    temari_payload_write_sized::<8>(ctx, v5137, v5136);
    let mut v5139: u32 = v4979 << 1 as u64;
    let mut v5140: u32 = v5139.wrapping_add(3640721414u32);
    let mut v5141: u64 = v5140 as u64;
    let mut v5142: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550808 as u64);
    temari_payload_write_sized::<4>(ctx, v5142, v5141);
    let mut v5144: u32 = v5055.wrapping_add(1457337273u32);
    let mut v5145: u64 = v5144 as u64;
    let mut v5146: u32 = v5084.wrapping_add(819823330u32);
    let mut v5147: u64 = v5146 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v26, v5147);
    let mut v5149: u32 = v5146 ^ 3927844113u32;
    let mut v5150: u64 = v5149 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v520, v5150);
    temari_payload_write_sized::<8>(ctx, (*s).v873, v5145);
    let mut v5153: u32 = v5144 ^ 1065505764u32;
    let mut v5154: u64 = v5153 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v653, v5080);
    let mut v5156: u32 = v5079 ^ 1962444784u32;
    let mut v5157: u64 = v5156 as u64;
    let mut v5158: u64 = temari_payload_read_sized::<8>(ctx, (*s).v1159);
    let mut v5159: u64 = v5158 << 1 as u64;
    let mut v5160: u64 = v5159 & (4294967294 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v3623, v5160);
    let mut v5162: u64 = temari_payload_read_sized::<8>(ctx, (*s).v2574);
    let mut v5163: u32 = v5162 as u32;
    let mut v5164: u32 = v5163 << 1 as u64;
    let mut v5165: u32 = v5164 ^ v5163;
    let mut v5166: u8 = ((v5164 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v5167: u8 = v5164 as u8;
    let mut v5168: u8 = (v5167 as u64 >> 4 as u64)
        as u8;
    let mut v5169: u8 = v5168 ^ v5167;
    let mut v5170: u8 = (v5169 as u64 >> 2 as u64)
        as u8;
    let mut v5171: u8 = v5170 ^ v5169;
    let mut v5172: u8 = (v5171 as u64 >> 1 as u64)
        as u8;
    let mut v5173: u8 = v5172 ^ v5171;
    let mut v5174: u64 = v5164 as u64;
    let mut v5175: u64 = (*s)
        .v6
        .wrapping_add(18446744073709550344 as u64);
    temari_payload_write_sized::<4>(ctx, v5175, v5174);
    let mut v5177: u64 = (*s)
        .v6
        .wrapping_add(18446744073709545624 as u64);
    let mut v5178: u64 = temari_payload_read_sized::<8>(ctx, v5177);
    temari_payload_write_sized::<8>(ctx, (*s).v262, v5178);
    *(*s).p0 = v5126;
    *(*s).v0 = v5117;
    *(*s).v1 = 1133251973574228168 as u64;
    *(*s).v2 = v4980;
    *(*s).v3 = v5147;
    *(*s).v4 = 549811389 as u64;
    *(*s).v5 = (*s).v6;
    *(*s).v7 = (*s).v8;
    *(*s).v9 = v4968;
    *(*s).v10 = v4967;
    *(*s).v11 = v4969;
    *(*s).v12 = v4970;
    *(*s).v13 = v4971;
    *(*s).v15 = v5157;
    *(*s).v17 = v5154;
    *(*s).v18 = v4966;
    let mut v5196: u64 = v5162 >> 31 as u64;
    let mut v5197: u64 = v5196 & (1 as u64);
    let mut v5198: u8 = v5173 << 2 as u64;
    let mut v5199: u8 = v5198 & 4u8;
    let mut v5200: u8 = v5199 ^ 4u8;
    let mut v5201: u64 = v5200 as u64;
    let mut v5202: u64 = (if v5166 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v5203: u32 = (v5164 as u64 >> 24 as u64)
        as u32;
    let mut v5204: u32 = v5203 & 128u32;
    let mut v5205: u64 = v5204 as u64;
    let mut v5206: u32 = (v5165 as u64 >> 20 as u64)
        as u32;
    let mut v5207: u32 = v5206 & 2048u32;
    let mut v5208: u64 = v5207 as u64;
    let mut v5209: u64 = v5202 | v5197;
    let mut v5210: u64 = v5209 | v5205;
    let mut v5211: u64 = v5210 | v5208;
    let mut v5212: u64 = v5211 | v5201;
    *(*s).v20 = v5212;
    *(*s).v21 = 2245 as u64;
    let mut v5215: u64 = v5126.wrapping_sub((*s).p1);
    (*s).result = v5215;
    return 0xffffffff as u32;
}
pub(crate) unsafe fn temari_payload_block_3fce92(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_payload_block_3fce92_state = temari_payload_block_3fce92_state {
        p0: ::core::ptr::null_mut::<u64>(),
        p1: 0,
        p2: 0,
        p3: 0,
        p4: 0,
        p5: 0,
        p6: 0,
        result: 0,
        v0: ::core::ptr::null_mut::<u64>(),
        v1: ::core::ptr::null_mut::<u64>(),
        v2: ::core::ptr::null_mut::<u64>(),
        v3: ::core::ptr::null_mut::<u64>(),
        v4: ::core::ptr::null_mut::<u64>(),
        v5: ::core::ptr::null_mut::<u64>(),
        v6: 0,
        v7: ::core::ptr::null_mut::<u64>(),
        v8: 0,
        v9: ::core::ptr::null_mut::<u64>(),
        v10: ::core::ptr::null_mut::<u64>(),
        v11: ::core::ptr::null_mut::<u64>(),
        v12: ::core::ptr::null_mut::<u64>(),
        v13: ::core::ptr::null_mut::<u64>(),
        v15: ::core::ptr::null_mut::<u64>(),
        v17: ::core::ptr::null_mut::<u64>(),
        v18: ::core::ptr::null_mut::<u64>(),
        v20: ::core::ptr::null_mut::<u64>(),
        v21: ::core::ptr::null_mut::<u64>(),
        v26: 0,
        v34: 0,
        v97: 0,
        v106: 0,
        v165: 0,
        v205: 0,
        v254: 0,
        v262: 0,
        v309: 0,
        v338: 0,
        v343: 0,
        v371: 0,
        v374: 0,
        v410: 0,
        v443: 0,
        v448: 0,
        v472: 0,
        v520: 0,
        v618: 0,
        v625: 0,
        v629: 0,
        v635: 0,
        v653: 0,
        v688: 0,
        v715: 0,
        v722: 0,
        v756: 0,
        v760: 0,
        v764: 0,
        v825: 0,
        v844: 0,
        v873: 0,
        v887: 0,
        v891: 0,
        v897: 0,
        v1008: 0,
        v1013: 0,
        v1017: 0,
        v1024: 0,
        v1034: 0,
        v1131: 0,
        v1155: 0,
        v1159: 0,
        v1161: 0,
        v1164: 0,
        v1256: 0,
        v1326: 0,
        v1328: 0,
        v1331: 0,
        v1333: 0,
        v1336: 0,
        v1340: 0,
        v1421: 0,
        v1430: 0,
        v1436: 0,
        v1442: 0,
        v1446: 0,
        v1447: 0,
        v1449: 0,
        v1515: 0,
        v1522: 0,
        v1664: 0,
        v1712: 0,
        v1776: 0,
        v1780: 0,
        v1784: 0,
        v1792: 0,
        v1799: 0,
        v1804: 0,
        v1806: 0,
        v1814: 0,
        v2488: 0,
        v2524: 0,
        v2551: 0,
        v2557: 0,
        v2574: 0,
        v2611: 0,
        v2619: 0,
        v2638: 0,
        v2659: 0,
        v2763: 0,
        v2778: 0,
        v2793: 0,
        v2797: 0,
        v2798: 0,
        v2817: 0,
        v2869: 0,
        v2873: 0,
        v2878: 0,
        v3340: 0,
        v3623: 0,
        v3852: 0,
        v3881: 0,
        v3885: 0,
        v3889: 0,
        v3910: 0,
        v3921: 0,
        v3940: 0,
        v3953: 0,
        v3968: 0,
        v3984: 0,
        v4003: 0,
        v4015: 0,
        v4021: 0,
        v4045: 0,
        v4109: 0,
        v4128: 0,
        v4180: 0,
        v4220: 0,
        v4221: 0,
        v4253: 0,
        v4288: 0,
        v4299: 0,
        v4305: 0,
        v4306: 0,
        v4327: 0,
    };
    s.p0 = p0;
    s.p1 = p1;
    s.p2 = p2;
    s.p3 = p3;
    s.p4 = p4;
    s.p5 = p5;
    s.p6 = p6;
    let mut pc: u32 = 0 as u32;
    while pc != 0xffffffff as u32 {
        match pc {
            0 => {
                pc = temari_payload_block_3fce92_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_payload_block_3fce92_chunk_1(ctx, &raw mut s);
            }
            2 => {
                pc = temari_payload_block_3fce92_chunk_2(ctx, &raw mut s);
            }
            3 => {
                pc = temari_payload_block_3fce92_chunk_3(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}

