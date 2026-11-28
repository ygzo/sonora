#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_payload_block_423036_state};
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

#[inline]
pub(crate) unsafe fn temari_payload_block_423036_chunk_0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut s: *mut temari_payload_block_423036_state,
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
    let mut v4: u64 = *(*s).v3;
    (*s).v5 = ((*s).p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v6 = ((*s).p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v7 = *(*s).v6;
    (*s).v8 = ((*s).p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v9 = *(*s).v8;
    (*s).v10 = ((*s).p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *(*s).v10;
    (*s).v12 = ((*s).p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v13 = ((*s).p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v14 = ((*s).p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v15 = ((*s).p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v16 = ((*s).p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v17 = ((*s).p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v18 = ((*s).p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v19 = ((*s).p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v20 = ((*s).p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = v11.wrapping_add(9 as u64);
    let mut v22: u64 = temari_payload_read_sized::<1>(ctx, v21);
    let mut v23: u64 = v22 & (255 as u64);
    let mut v24: u64 = v11.wrapping_add(5 as u64);
    let mut v25: u64 = temari_payload_read_sized::<1>(ctx, v24);
    let mut v26: u64 = v25 & (255 as u64);
    let mut v27: u64 = v23 ^ (249 as u64);
    let mut v28: u64 = (*s)
        .v7
        .wrapping_add(18446744073709549448 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v11);
    let mut v30: u64 = v11.wrapping_add(7 as u64);
    let mut v31: u64 = temari_payload_read_sized::<1>(ctx, v30);
    let mut v32: u64 = v31 & (255 as u64);
    let mut v33: u64 = v4 << 32 as u64;
    let mut v34: u64 = v33
        .wrapping_add(18446703726786772992 as u64);
    (*s).v35 = (*s).p1.wrapping_add(6880032 as u64);
    let mut v36: u64 = (v34 as i64 >> 29 as u64)
        as u64;
    let mut v37: u64 = v36.wrapping_add((*s).v35);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = (*s)
        .v7
        .wrapping_add(18446744073709531040 as u64);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    (*s).v41 = (*s)
        .v7
        .wrapping_add(18446744073709551472 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v41, v40);
    let mut v43: u64 = v40.wrapping_add(2 as u64);
    let mut v44: u64 = temari_payload_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v44 & (255 as u64);
    let mut v46: u64 = v32 ^ (2 as u64);
    let mut v47: u64 = v27
        .wrapping_add(18446744072306269158 as u64);
    let mut v48: u64 = v47.wrapping_add(v38);
    let mut v49: u64 = temari_payload_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v33
        .wrapping_add(18446703439023964160 as u64);
    let mut v51: u64 = (v50 as i64 >> 29 as u64)
        as u64;
    let mut v52: u64 = v51.wrapping_add((*s).v35);
    let mut v53: u64 = temari_payload_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v45 ^ (202 as u64);
    let mut v55: u64 = v45 ^ (4258717503 as u64);
    let mut v56: u64 = v26 ^ (143 as u64);
    let mut v57: u64 = v44 & (246 as u64);
    let mut v58: u64 = v57 ^ (38 as u64);
    let mut v59: u64 = v58 << 1 as u64;
    let mut v60: u64 = v59 & (76 as u64);
    let mut v61: u64 = v58
        .wrapping_add(174 as u64);
    let mut v62: u64 = v61.wrapping_sub(v60);
    let mut v63: u64 = v62 & (254 as u64);
    let mut v64: u64 = v63 ^ (43 as u64);
    let mut v65: u64 = v64 << 1 as u64;
    let mut v66: u64 = v65 & (104 as u64);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68.wrapping_add(52u32);
    let mut v70: u32 = v69 & 255u32;
    let mut v71: u32 = v70 ^ 16820246u32;
    let mut v72: u32 = v69 << 1 as u64;
    let mut v73: u32 = v72 & 376u32;
    let mut v74: u32 = v73 ^ 4294967255u32;
    let mut v75: u32 = v71.wrapping_add(1u32);
    let mut v76: u32 = v75.wrapping_add(v74);
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u64 = v46
        .wrapping_add(18446744073574335977 as u64);
    let mut v79: u64 = v78.wrapping_add(v53);
    let mut v80: u64 = temari_payload_read_sized::<1>(ctx, v79);
    let mut v81: u64 = v33
        .wrapping_add(18446702665929850880 as u64);
    let mut v82: u64 = (v81 as i64 >> 29 as u64)
        as u64;
    let mut v83: u64 = v82.wrapping_add((*s).v35);
    let mut v84: u64 = temari_payload_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v54 << 1 as u64;
    let mut v86: u64 = v85 & (490 as u64);
    let mut v87: u64 = v86.wrapping_add(v55);
    let mut v88: u32 = v87 as u32;
    let mut v89: u32 = v88.wrapping_add(2609275u32);
    let mut v90: u32 = v89.wrapping_add(v77);
    let mut v91: u64 = v90 as u64;
    (*s).v92 = (*s)
        .v7
        .wrapping_add(18446744073709551248 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v92, v4);
    let mut v94: u64 = v33
        .wrapping_add(18446703696722001920 as u64);
    let mut v95: u64 = (v94 as i64 >> 29 as u64)
        as u64;
    let mut v96: u64 = v95.wrapping_add((*s).v35);
    let mut v97: u64 = temari_payload_read_sized::<8>(ctx, v96);
    let mut v98: u64 = v97
        .wrapping_add(18446744072695169709 as u64);
    let mut v99: u64 = v98.wrapping_add(v91);
    let mut v100: u64 = temari_payload_read_sized::<1>(ctx, v99);
    let mut v101: u64 = v56
        .wrapping_add(18446744071916867485 as u64);
    let mut v102: u64 = v101.wrapping_add(v84);
    let mut v103: u64 = temari_payload_read_sized::<1>(ctx, v102);
    let mut v104: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    let mut v105: u64 = v104
        .wrapping_add(8 as u64);
    let mut v106: u64 = temari_payload_read_sized::<1>(ctx, v105);
    let mut v107: u64 = v106 & (255 as u64);
    let mut v108: u64 = v107 ^ (229 as u64);
    let mut v109: u64 = v33
        .wrapping_add(18446702859203379200 as u64);
    let mut v110: u64 = (v109 as i64 >> 29 as u64)
        as u64;
    let mut v111: u64 = v110.wrapping_add((*s).v35);
    let mut v112: u64 = temari_payload_read_sized::<8>(ctx, v111);
    let mut v113: u64 = v112
        .wrapping_add(18446744073404976434 as u64);
    let mut v114: u64 = v113.wrapping_add(v108);
    let mut v115: u64 = temari_payload_read_sized::<1>(ctx, v114);
    let mut v116: u64 = v104
        .wrapping_add(13 as u64);
    let mut v117: u64 = temari_payload_read_sized::<1>(ctx, v116);
    let mut v118: u64 = v104
        .wrapping_add(1 as u64);
    let mut v119: u64 = temari_payload_read_sized::<1>(ctx, v118);
    let mut v120: u64 = v112 & (4294967040 as u64);
    let mut v121: u64 = v115 & (32 as u64);
    let mut v122: u64 = v121 | v120;
    let mut v123: u64 = v122 << 1 as u64;
    let mut v124: u64 = v123 & (4294966848 as u64);
    let mut v125: u64 = v124 | v121;
    let mut v126: u64 = v125 ^ (78 as u64);
    let mut v127: u64 = (80 as u64)
        .wrapping_sub(v126);
    let mut v128: u64 = v54.wrapping_add(1 as u64);
    let mut v129: u64 = v100
        .wrapping_add(211 as u64);
    let mut v130: u64 = v128.wrapping_sub(v129);
    let mut v131: u64 = v130 << 1 as u64;
    let mut v132: u64 = v131 | (217 as u64);
    let mut v133: u64 = v45 ^ (53 as u64);
    let mut v134: u64 = v129.wrapping_add(v133);
    let mut v135: u64 = v134.wrapping_add(v132);
    let mut v136: u32 = v135 as u32;
    let mut v137: u32 = v136.wrapping_add(19u32);
    let mut v138: u32 = v137 & 255u32;
    let mut v139: u32 = v138 ^ 249u32;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 206u32;
    let mut v142: u32 = v139.wrapping_sub(v141);
    let mut v143: u32 = v142 << 16 as u64;
    let mut v144: u32 = v143.wrapping_add(2405892096u32);
    let mut v145: u32 = v144 ^ 2405892096u32;
    let mut v146: u64 = v126
        .wrapping_add(116 as u64);
    let mut v147: u64 = v146 & (98 as u64);
    let mut v148: u64 = v22 ^ (62 as u64);
    let mut v149: u64 = v22 ^ (80 as u64);
    let mut v150: u64 = v148.wrapping_add(v149);
    let mut v151: u64 = v150 << 1 as u64;
    let mut v152: u64 = v151 & (250 as u64);
    let mut v153: u64 = v150 ^ (125 as u64);
    let mut v154: u64 = v152.wrapping_add(v153);
    let mut v155: u64 = v154.wrapping_add(v49);
    let mut v156: u64 = v155 << 1 as u64;
    let mut v157: u64 = v156
        .wrapping_add(204 as u64);
    let mut v158: u64 = v157 & (226 as u64);
    let mut v159: u64 = v155.wrapping_sub(v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160.wrapping_add(215u32);
    let mut v162: u32 = v161 & 255u32;
    let mut v163: u32 = v162 ^ 185u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 46u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u32 = v166 << 8 as u64;
    let mut v168: u32 = v167.wrapping_add(4161738496u32);
    let mut v169: u32 = v168 ^ 4161738496u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 1538692096u32;
    let mut v172: u32 = v169.wrapping_add(769346058u32);
    let mut v173: u32 = v172.wrapping_sub(v171);
    let mut v174: u32 = v173 ^ 769346058u32;
    let mut v175: u32 = v145 << 1 as u64;
    let mut v176: u32 = v175 & 1382940672u32;
    let mut v177: u32 = v145.wrapping_add(691476611u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v178 ^ 691476611u32;
    let mut v180: u32 = v179 | v174;
    let mut v181: u32 = v180.wrapping_add(577389313u32);
    let mut v182: u32 = v180 << 1 as u64;
    let mut v183: u32 = v182 & 1154778626u32;
    let mut v184: u32 = v181.wrapping_sub(v183);
    let mut v185: u64 = v119 & (255 as u64);
    let mut v186: u64 = v117 & (255 as u64);
    let mut v187: u64 = v106 ^ (110 as u64);
    let mut v188: u64 = v106 ^ (174 as u64);
    let mut v189: u64 = v187.wrapping_add(v188);
    let mut v190: u64 = v189 << 1 as u64;
    let mut v191: u64 = v190 & (238 as u64);
    let mut v192: u64 = v189 ^ (247 as u64);
    let mut v193: u64 = v191.wrapping_add(v192);
    let mut v194: u8 = v193 as u8;
    let mut v195: u8 = v194.wrapping_add(9u8);
    let mut v196: u8 = v126 as u8;
    let mut v197: u8 = v196.wrapping_add(210u8);
    let mut v198: u8 = v197 & v195;
    let mut v199: u8 = v198 << 1 as u64;
    let mut v200: u8 = v199 & 64u8;
    let mut v201: u8 = ((v198 as i32 == v200 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v202: u64 = v115 & (223 as u64);
    let mut v203: u64 = v202 | v120;
    let mut v204: u64 = v203 ^ (75 as u64);
    let mut v205: u64 = v204 << 1 as u64;
    let mut v206: u64 = v205 & (56 as u64);
    let mut v207: u64 = v204.wrapping_sub(v206);
    let mut v208: u64 = v207
        .wrapping_add(28 as u64);
    let mut v209: u64 = v208 ^ (13 as u64);
    let mut v210: u64 = v208 << 1 as u64;
    let mut v211: u64 = v210 & (32 as u64);
    let mut v212: u64 = v103 ^ v25;
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213 & 255u32;
    let mut v215: u32 = v214 ^ 16u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 236u32;
    let mut v218: u32 = v215.wrapping_add(1131649142u32);
    let mut v219: u32 = v218.wrapping_sub(v217);
    let mut v220: u32 = v219 ^ 1131649142u32;
    let mut v221: u64 = v80
        .wrapping_mul(114 as u64);
    let mut v222: u64 = v221
        .wrapping_add(36 as u64);
    let mut v223: u64 = v222 & (70 as u64);
    let mut v224: u64 = v80
        .wrapping_mul(249 as u64);
    let mut v225: u64 = v224.wrapping_sub(v223);
    let mut v226: u32 = v225 as u32;
    let mut v227: u32 = v226.wrapping_add(181u32);
    let mut v228: u32 = v227 & 255u32;
    let mut v229: u32 = v228 ^ 234u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 106u32;
    let mut v232: u32 = v229.wrapping_sub(v231);
    let mut v233: u32 = v232 << 8 as u64;
    let mut v234: u32 = v233.wrapping_add(3287627008u32);
    let mut v235: u32 = v234 ^ 3287627008u32;
    let mut v236: u32 = v235 << 1 as u64;
    let mut v237: u32 = v236 & 38948864u32;
    let mut v238: u32 = v235.wrapping_add(19474596u32);
    let mut v239: u32 = v238.wrapping_sub(v237);
    let mut v240: u32 = v239 ^ 19474596u32;
    let mut v241: u32 = v240 | v220;
    let mut v242: u32 = v241 << 1 as u64;
    let mut v243: u32 = v242 & 822308204u32;
    let mut v244: u32 = v241.wrapping_add(1484895926u32);
    let mut v245: u32 = v244.wrapping_sub(v243);
    let mut v246: u64 = if v201 as i32 != 0 { v147 } else { v127 };
    let mut v247: u64 = v246.wrapping_add(v193);
    let mut v248: u64 = v247 << 1 as u64;
    let mut v249: u64 = v248
        .wrapping_add(206 as u64);
    let mut v250: u64 = v249 & (146 as u64);
    let mut v251: u64 = v247
        .wrapping_add(48 as u64);
    let mut v252: u64 = v251.wrapping_sub(v250);
    let mut v253: u64 = v209
        .wrapping_add(16 as u64);
    let mut v254: u64 = v253.wrapping_sub(v211);
    let mut v255: u64 = v252 ^ v254;
    let mut v256: u64 = v186 ^ (173 as u64);
    let mut v257: u64 = temari_payload_read_sized::<8>(ctx, (*s).v92);
    let mut v258: u64 = v257 << 32 as u64;
    let mut v259: u64 = v258
        .wrapping_add(18446703675247165440 as u64);
    let mut v260: u64 = (v259 as i64 >> 29 as u64)
        as u64;
    let mut v261: u64 = v260.wrapping_add((*s).v35);
    let mut v262: u64 = temari_payload_read_sized::<8>(ctx, v261);
    let mut v263: u8 = v115 as u8;
    let mut v264: u8 = v263 ^ 126u8;
    let mut v265: u8 = v195 & v264;
    let mut v266: u8 = v265 << 1 as u64;
    let mut v267: u8 = v266 & 110u8;
    let mut v268: u8 = v265.wrapping_sub(v267);
    let mut v269: u8 = v268 << 1 as u64;
    let mut v270: u64 = v185 ^ (20 as u64);
    let mut v271: u64 = v270 << 1 as u64;
    let mut v272: u64 = v271
        .wrapping_add(36 as u64);
    let mut v273: u64 = v272 & (214 as u64);
    let mut v274: u64 = v104
        .wrapping_add(6 as u64);
    let mut v275: u64 = temari_payload_read_sized::<1>(ctx, v274);
    let mut v276: u64 = v275 & (255 as u64);
    let mut v277: u64 = v185 ^ (59 as u64);
    let mut v278: u64 = v256
        .wrapping_add(18446744072052605682 as u64);
    let mut v279: u64 = v278.wrapping_add(v262);
    let mut v280: u64 = temari_payload_read_sized::<1>(ctx, v279);
    let mut v281: u64 = v258
        .wrapping_add(18446702103289135104 as u64);
    let mut v282: u64 = (v281 as i64 >> 29 as u64)
        as u64;
    let mut v283: u64 = v282.wrapping_add((*s).v35);
    let mut v284: u64 = temari_payload_read_sized::<8>(ctx, v283);
    let mut v285: u8 = v269.wrapping_add(238u8);
    let mut v286: u8 = v285 ^ 177u8;
    let mut v287: u8 = v285 << 1 as u64;
    let mut v288: u8 = v287 & 188u8;
    let mut v289: u8 = v288 ^ 156u8;
    let mut v290: u64 = v280 ^ v117;
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = v291 & 255u32;
    let mut v293: u32 = v292 ^ 172u32;
    let mut v294: u32 = v293 << 1 as u64;
    let mut v295: u32 = v294 & 400u32;
    let mut v296: u32 = v293.wrapping_add(670919368u32);
    let mut v297: u32 = v296.wrapping_sub(v295);
    let mut v298: u32 = v184 ^ 577389313u32;
    let mut v299: u32 = v297 ^ 670919368u32;
    let mut v300: u32 = v298 | v299;
    let mut v301: u32 = v300 << 1 as u64;
    let mut v302: u32 = v301 & 1290413730u32;
    let mut v303: u32 = v300.wrapping_add(645206865u32);
    let mut v304: u32 = v303.wrapping_sub(v302);
    let mut v305: u64 = v304 as u64;
    (*s).v306 = (*s)
        .v7
        .wrapping_add(18446744073709551552 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v306, v305);
    let mut v308: u64 = v276 ^ (86 as u64);
    let mut v309: u64 = v258
        .wrapping_add(18446699899970912256 as u64);
    let mut v310: u64 = (v309 as i64 >> 29 as u64)
        as u64;
    let mut v311: u64 = v310.wrapping_add((*s).v35);
    let mut v312: u64 = temari_payload_read_sized::<8>(ctx, v311);
    let mut v313: u8 = v255 as u8;
    let mut v314: u8 = v313 ^ 93u8;
    let mut v315: u8 = v286.wrapping_add(161u8);
    let mut v316: u8 = v315.wrapping_add(v289);
    let mut v317: u8 = v316.wrapping_add(v314);
    let mut v318: u8 = v317 << 1 as u64;
    let mut v319: u8 = v318 & 248u8;
    let mut v320: u8 = v317.wrapping_add(124u8);
    let mut v321: u8 = v320.wrapping_sub(v319);
    let mut v322: u64 = v308
        .wrapping_add(18446744073335979809 as u64);
    let mut v323: u64 = v322.wrapping_add(v312);
    let mut v324: u64 = temari_payload_read_sized::<1>(ctx, v323);
    let mut v325: u64 = v324 << 1 as u64;
    let mut v326: u64 = v325
        .wrapping_add(158 as u64);
    let mut v327: u64 = v326 & (216 as u64);
    let mut v328: u64 = v324.wrapping_sub(v327);
    let mut v329: u64 = v328
        .wrapping_add(187 as u64);
    let mut v330: u8 = v321 ^ 68u8;
    let mut v331: u32 = v330 as u32;
    let mut v332: u32 = v331 << 1 as u64;
    let mut v333: u32 = v332 & 446u32;
    let mut v334: u32 = v331.wrapping_sub(v333);
    let mut v335: u32 = v334 << 8 as u64;
    let mut v336: u32 = v335.wrapping_add(3937394432u32);
    let mut v337: u32 = v336 ^ 3937394432u32;
    let mut v338: u32 = v337 << 1 as u64;
    let mut v339: u32 = v338 & 1449844736u32;
    let mut v340: u32 = v337.wrapping_add(724922377u32);
    let mut v341: u32 = v340.wrapping_sub(v339);
    let mut v342: u64 = v104
        .wrapping_add(11 as u64);
    let mut v343: u64 = temari_payload_read_sized::<1>(ctx, v342);
    let mut v344: u64 = v343 & (255 as u64);
    let mut v345: u64 = v270
        .wrapping_add(253 as u64);
    let mut v346: u64 = v345.wrapping_sub(v273);
    let mut v347: u64 = v277
        .wrapping_add(18446744071832062434 as u64);
    let mut v348: u64 = v347.wrapping_add(v284);
    let mut v349: u64 = temari_payload_read_sized::<1>(ctx, v348);
    let mut v350: u64 = v349 ^ v346;
    let mut v351: u64 = v329 >> 4 as u64;
    let mut v352: u64 = v351 & (15 as u64);
    let mut v353: u32 = v350 as u32;
    let mut v354: u32 = v353 & 255u32;
    let mut v355: u32 = v354 ^ 39u32;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 96u32;
    let mut v358: u32 = v355.wrapping_sub(v357);
    let mut v359: u32 = v358 << 24 as u64;
    let mut v360: u32 = v359.wrapping_add(2952790016u32);
    let mut v361: u32 = v360 ^ 2952790016u32;
    let mut v362: u32 = v361 & 1728053248u32;
    let mut v363: u32 = v359 & 67108864u32;
    let mut v364: u32 = v362 ^ v363;
    let mut v365: u32 = v361.wrapping_add(1662608351u32);
    let mut v366: u32 = v364 << 1 as u64;
    let mut v367: u32 = v365.wrapping_sub(v366);
    let mut v368: u32 = v367 ^ 1662608351u32;
    let mut v369: u32 = v245 ^ 1484895926u32;
    let mut v370: u32 = v368 | v369;
    let mut v371: u32 = v370 << 1 as u64;
    let mut v372: u32 = v371 & 3856236450u32;
    let mut v373: u32 = v370.wrapping_add(1928118225u32);
    let mut v374: u32 = v373.wrapping_sub(v372);
    let mut v375: u64 = v104
        .wrapping_add(3 as u64);
    let mut v376: u64 = temari_payload_read_sized::<1>(ctx, v375);
    let mut v377: u64 = v376 & (255 as u64);
    let mut v378: u64 = v352 ^ v329;
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = v379 & 255u32;
    let mut v381: u32 = v380 ^ 217u32;
    let mut v382: u32 = v381 << 1 as u64;
    let mut v383: u32 = v382 & 136u32;
    let mut v384: u32 = v381.wrapping_sub(v383);
    let mut v385: u32 = v384 << 16 as u64;
    let mut v386: u32 = v385.wrapping_add(3427008512u32);
    let mut v387: u32 = v386 ^ 3427008512u32;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 317325312u32;
    let mut v390: u32 = v387.wrapping_add(158716109u32);
    let mut v391: u32 = v390.wrapping_sub(v389);
    let mut v392: u64 = v344 ^ (125 as u64);
    let mut v393: u64 = v258
        .wrapping_add(18446701025252343808 as u64);
    let mut v394: u64 = (v393 as i64 >> 29 as u64)
        as u64;
    let mut v395: u64 = v394.wrapping_add((*s).v35);
    let mut v396: u64 = temari_payload_read_sized::<8>(ctx, v395);
    let mut v397: u64 = v343 ^ (212 as u64);
    let mut v398: u64 = v392
        .wrapping_add(18446744073505589917 as u64);
    let mut v399: u64 = v398.wrapping_add(v396);
    let mut v400: u64 = temari_payload_read_sized::<1>(ctx, v399);
    let mut v401: u64 = v397
        .wrapping_add(225 as u64);
    let mut v402: u64 = v401.wrapping_add(v400);
    let mut v403: u64 = v402 << 1 as u64;
    let mut v404: u64 = v403 & (226 as u64);
    let mut v405: u64 = v402.wrapping_sub(v404);
    let mut v406: u64 = v377 ^ (68 as u64);
    let mut v407: u32 = v391 ^ 158716109u32;
    let mut v408: u32 = v374 ^ 1928118225u32;
    let mut v409: u32 = v408 | v407;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 1857648050u32;
    let mut v412: u64 = v258
        .wrapping_add(18446704031729451008 as u64);
    let mut v413: u64 = (v412 as i64 >> 29 as u64)
        as u64;
    let mut v414: u64 = v413.wrapping_add((*s).v35);
    let mut v415: u64 = temari_payload_read_sized::<8>(ctx, v414);
    let mut v416: u64 = v406
        .wrapping_add(18446744073270240481 as u64);
    let mut v417: u64 = v416.wrapping_add(v415);
    let mut v418: u64 = temari_payload_read_sized::<1>(ctx, v417);
    let mut v419: u64 = v418
        .wrapping_mul(87 as u64);
    let mut v420: u64 = v418
        .wrapping_mul(46 as u64);
    let mut v421: u64 = v420
        .wrapping_add(44 as u64);
    let mut v422: u64 = v421 & (106 as u64);
    let mut v423: u32 = v405 as u32;
    let mut v424: u32 = v423.wrapping_add(113u32);
    let mut v425: u32 = v424 ^ 147u32;
    let mut v426: u32 = v425.wrapping_add(187u32);
    let mut v427: u32 = v426 << 24 as u64;
    let mut v428: u32 = v426 << 25 as u64;
    let mut v429: u32 = v428.wrapping_add(2315255808u32);
    let mut v430: u32 = v429 & 4127195136u32;
    let mut v431: u32 = v427.wrapping_add(3231728688u32);
    let mut v432: u32 = v431.wrapping_sub(v430);
    let mut v433: u64 = v104
        .wrapping_add(14 as u64);
    let mut v434: u64 = temari_payload_read_sized::<1>(ctx, v433);
    let mut v435: u64 = v434 & (255 as u64);
    let mut v436: u32 = v341 ^ 724922377u32;
    let mut v437: u32 = v432 ^ 2074100784u32;
    let mut v438: u32 = v436 | v437;
    let mut v439: u32 = v438 << 1 as u64;
    let mut v440: u32 = v439 & 3918589944u32;
    let mut v441: u32 = v438.wrapping_add(1959294972u32);
    let mut v442: u32 = v441.wrapping_sub(v440);
    let mut v443: u64 = v435 ^ (30 as u64);
    let mut v444: u64 = v258
        .wrapping_add(18446700716014698496 as u64);
    let mut v445: u64 = (v444 as i64 >> 29 as u64)
        as u64;
    let mut v446: u64 = v445.wrapping_add((*s).v35);
    let mut v447: u64 = temari_payload_read_sized::<8>(ctx, v446);
    let mut v448: u64 = v418
        .wrapping_mul(92 as u64);
    let mut v449: u64 = v418
        .wrapping_mul(56 as u64);
    let mut v450: u64 = v449
        .wrapping_add(48 as u64);
    let mut v451: u64 = v450 & (48 as u64);
    let mut v452: u64 = v448
        .wrapping_add(115 as u64);
    let mut v453: u64 = v452.wrapping_sub(v451);
    let mut v454: u64 = v453 | (36 as u64);
    let mut v455: u64 = v419
        .wrapping_add(75 as u64);
    let mut v456: u64 = v455.wrapping_sub(v422);
    let mut v457: u64 = v454 ^ v456;
    let mut v458: u64 = v447
        .wrapping_add(18446744071983609061 as u64);
    let mut v459: u64 = v458.wrapping_add(v443);
    let mut v460: u64 = temari_payload_read_sized::<1>(ctx, v459);
    let mut v461: u64 = v435 ^ (20 as u64);
    let mut v462: u64 = v461 << 1 as u64;
    let mut v463: u64 = v462
        .wrapping_add(154 as u64);
    let mut v464: u64 = v463 & (148 as u64);
    let mut v465: u64 = v104
        .wrapping_add(4 as u64);
    let mut v466: u64 = temari_payload_read_sized::<1>(ctx, v465);
    let mut v467: u64 = v466 & (255 as u64);
    let mut v468: u64 = v104
        .wrapping_add(10 as u64);
    let mut v469: u64 = temari_payload_read_sized::<1>(ctx, v468);
    let mut v470: u64 = v469 & (255 as u64);
    let mut v471: u64 = v467 ^ (173 as u64);
    let mut v472: u64 = v258
        .wrapping_add(18446703688132067328 as u64);
    let mut v473: u64 = (v472 as i64 >> 29 as u64)
        as u64;
    let mut v474: u64 = v473.wrapping_add((*s).v35);
    let mut v475: u64 = temari_payload_read_sized::<8>(ctx, v474);
    let mut v476: u64 = v475
        .wrapping_add(18446744071579150641 as u64);
    let mut v477: u64 = v476.wrapping_add(v471);
    let mut v478: u64 = temari_payload_read_sized::<1>(ctx, v477);
    let mut v479: u32 = v478 as u32;
    let mut v480: u32 = v479 & 255u32;
    let mut v481: u32 = v457 as u32;
    let mut v482: u32 = v481 & 255u32;
    let mut v483: u32 = v482 ^ 46u32;
    let mut v484: u32 = v483 << 1 as u64;
    let mut v485: u32 = v484 & 82u32;
    let mut v486: u32 = v483.wrapping_add(2049142825u32);
    let mut v487: u32 = v486.wrapping_sub(v485);
    let mut v488: u32 = v442 ^ 1959294972u32;
    let mut v489: u32 = v487 ^ 2049142825u32;
    let mut v490: u32 = v488 | v489;
    let mut v491: u32 = v490 << 1 as u64;
    let mut v492: u32 = v491 & 2798367248u32;
    let mut v493: u32 = v490.wrapping_add(1399183624u32);
    let mut v494: u32 = v493.wrapping_sub(v492);
    let mut v495: u64 = temari_payload_read_sized::<1>(ctx, v104);
    let mut v496: u64 = v495 & (255 as u64);
    let mut v497: u64 = v470 ^ (33 as u64);
    let mut v498: u32 = v480 ^ 61u32;
    let mut v499: u32 = v498 << 1 as u64;
    let mut v500: u32 = v499 & 130u32;
    let mut v501: u32 = v498.wrapping_sub(v500);
    let mut v502: u32 = v501 << 16 as u64;
    let mut v503: u32 = v502.wrapping_add(1564540928u32);
    let mut v504: u32 = v503 ^ 1564540928u32;
    let mut v505: u32 = v504 << 1 as u64;
    let mut v506: u32 = v505 & 1201143808u32;
    let mut v507: u32 = v504.wrapping_add(1674327926u32);
    let mut v508: u32 = v507.wrapping_sub(v506);
    let mut v509: u64 = v258
        .wrapping_add(18446702313742532608 as u64);
    let mut v510: u64 = (v509 as i64 >> 29 as u64)
        as u64;
    let mut v511: u64 = v510.wrapping_add((*s).v35);
    let mut v512: u64 = temari_payload_read_sized::<8>(ctx, v511);
    let mut v513: u32 = v508 ^ 1674327926u32;
    let mut v514: u32 = v494 ^ 1399183624u32;
    let mut v515: u32 = v514 | v513;
    let mut v516: u32 = v515 << 1 as u64;
    let mut v517: u32 = v516 & 4213426360u32;
    let mut v518: u32 = v515.wrapping_add(2106713180u32);
    let mut v519: u32 = v518.wrapping_sub(v517);
    let mut v520: u64 = v497
        .wrapping_add(18446744073404725873 as u64);
    let mut v521: u64 = v520.wrapping_add(v512);
    let mut v522: u64 = temari_payload_read_sized::<1>(ctx, v521);
    let mut v523: u32 = v522 as u32;
    let mut v524: u32 = v523 & 255u32;
    let mut v525: u64 = v496 ^ (229 as u64);
    let mut v526: u64 = v258
        .wrapping_add(18446702876383248384 as u64);
    let mut v527: u64 = (v526 as i64 >> 29 as u64)
        as u64;
    let mut v528: u64 = v527.wrapping_add((*s).v35);
    let mut v529: u64 = temari_payload_read_sized::<8>(ctx, v528);
    let mut v530: u64 = v525
        .wrapping_add(18446744073489530926 as u64);
    let mut v531: u64 = v530.wrapping_add(v529);
    let mut v532: u64 = temari_payload_read_sized::<1>(ctx, v531);
    let mut v533: u64 = v104
        .wrapping_add(12 as u64);
    let mut v534: u64 = temari_payload_read_sized::<1>(ctx, v533);
    let mut v535: u64 = v534 & (255 as u64);
    let mut v536: u64 = v461
        .wrapping_add(23 as u64);
    let mut v537: u64 = v536.wrapping_sub(v464);
    let mut v538: u64 = v460 ^ v537;
    let mut v539: u64 = v538 ^ v434;
    let mut v540: u32 = v539 as u32;
    let mut v541: u32 = v540 & 255u32;
    let mut v542: u32 = v541 ^ 93u32;
    let mut v543: u32 = v542 << 1 as u64;
    let mut v544: u32 = v543 & 108u32;
    let mut v545: u32 = v542.wrapping_sub(v544);
    let mut v546: u32 = v545 << 24 as u64;
    let mut v547: u32 = v546.wrapping_add(905969664u32);
    let mut v548: u32 = v547 ^ 905969664u32;
    let mut v549: u32 = v548 << 1 as u64;
    let mut v550: u32 = v549 & 1644167168u32;
    let mut v551: u32 = v548.wrapping_add(833414340u32);
    let mut v552: u32 = v551.wrapping_sub(v550);
    let mut v553: u32 = v524 ^ 158u32;
    let mut v554: u32 = v553 << 1 as u64;
    let mut v555: u32 = v554 & 20u32;
    let mut v556: u32 = v553.wrapping_sub(v555);
    let mut v557: u32 = v556 << 8 as u64;
    let mut v558: u32 = v557.wrapping_add(1523321344u32);
    let mut v559: u32 = v558 ^ 1523321344u32;
    let mut v560: u32 = v559 << 1 as u64;
    let mut v561: u32 = v560 & 250843648u32;
    let mut v562: u32 = v559.wrapping_add(1199163771u32);
    let mut v563: u32 = v562.wrapping_sub(v561);
    let mut v564: u32 = v563 ^ 1199163771u32;
    let mut v565: u32 = v552 ^ 833414340u32;
    let mut v566: u32 = v564 | v565;
    let mut v567: u32 = v566 << 1 as u64;
    let mut v568: u32 = v567 & 2478129766u32;
    let mut v569: u32 = v566.wrapping_add(1239064883u32);
    let mut v570: u32 = v569.wrapping_sub(v568);
    let mut v571: u64 = v532 << 4 as u64;
    let mut v572: u64 = v571 & (240 as u64);
    let mut v573: u64 = v572 ^ (160 as u64);
    let mut v574: u64 = v573
        .wrapping_mul(251 as u64);
    let mut v575: u64 = v574
        .wrapping_add(115 as u64);
    let mut v576: u64 = v104
        .wrapping_add(15 as u64);
    let mut v577: u64 = temari_payload_read_sized::<1>(ctx, v576);
    let mut v578: u64 = v577 & (255 as u64);
    let mut v579: u64 = v535 ^ (112 as u64);
    let mut v580: u64 = v575 ^ v532;
    let mut v581: u32 = v580 as u32;
    let mut v582: u32 = v581 & 255u32;
    let mut v583: u32 = v582 ^ 23u32;
    let mut v584: u32 = v583 << 1 as u64;
    let mut v585: u32 = v584 & 446u32;
    let mut v586: u32 = v583.wrapping_sub(v585);
    let mut v587: u32 = v586 << 16 as u64;
    let mut v588: u32 = v587.wrapping_add(64946176u32);
    let mut v589: u32 = v588 ^ 64946176u32;
    let mut v590: u32 = v589 << 1 as u64;
    let mut v591: u32 = v590 & 666501120u32;
    let mut v592: u32 = v589.wrapping_add(1407008236u32);
    let mut v593: u32 = v592.wrapping_sub(v591);
    let mut v594: u32 = v593 ^ 1407008236u32;
    let mut v595: u32 = v570 ^ 1239064883u32;
    let mut v596: u32 = v594 | v595;
    let mut v597: u32 = v596 << 1 as u64;
    let mut v598: u32 = v597 & 2694366464u32;
    let mut v599: u32 = v596.wrapping_add(1347183232u32);
    let mut v600: u32 = v599.wrapping_sub(v598);
    let mut v601: u64 = v258
        .wrapping_add(18446700170553851904 as u64);
    let mut v602: u64 = (v601 as i64 >> 29 as u64)
        as u64;
    let mut v603: u64 = v602.wrapping_add((*s).v35);
    let mut v604: u64 = temari_payload_read_sized::<8>(ctx, v603);
    let mut v605: u64 = v578 ^ (205 as u64);
    let mut v606: u64 = v258
        .wrapping_add(18446703254340370432 as u64);
    let mut v607: u64 = (v606 as i64 >> 29 as u64)
        as u64;
    let mut v608: u64 = v607.wrapping_add((*s).v35);
    let mut v609: u64 = temari_payload_read_sized::<8>(ctx, v608);
    let mut v610: u64 = v609
        .wrapping_add(18446744073202246102 as u64);
    let mut v611: u64 = v610.wrapping_add(v605);
    let mut v612: u64 = temari_payload_read_sized::<1>(ctx, v611);
    let mut v613: u64 = v534 ^ (164 as u64);
    let mut v614: u64 = v613
        .wrapping_add(1 as u64);
    let mut v615: u64 = v614 ^ (108 as u64);
    let mut v616: u64 = v604
        .wrapping_add(18446744071983358498 as u64);
    let mut v617: u64 = v616.wrapping_add(v579);
    let mut v618: u64 = temari_payload_read_sized::<1>(ctx, v617);
    let mut v619: u64 = v614 << 1 as u64;
    let mut v620: u64 = v619 & (216 as u64);
    let mut v621: u64 = v620.wrapping_add(v615);
    let mut v622: u64 = v621.wrapping_add(v618);
    let mut v623: u64 = v622 << 1 as u64;
    let mut v624: u64 = v623
        .wrapping_add(122 as u64);
    let mut v625: u64 = v624 & (120 as u64);
    let mut v626: u64 = v622.wrapping_sub(v625);
    let mut v627: u32 = v626 as u32;
    let mut v628: u32 = v627.wrapping_add(185u32);
    let mut v629: u32 = v628 & 255u32;
    let mut v630: u32 = v629 ^ 75u32;
    let mut v631: u32 = v630 << 1 as u64;
    let mut v632: u32 = v631 & 76u32;
    let mut v633: u32 = v630.wrapping_sub(v632);
    let mut v634: u32 = v633 << 24 as u64;
    let mut v635: u32 = v634.wrapping_add(637534208u32);
    let mut v636: u32 = v635 ^ 637534208u32;
    let mut v637: u32 = v633 << 25 as u64;
    let mut v638: u32 = v637.wrapping_add(1275068416u32);
    let mut v639: u32 = v638 & 2952790016u32;
    let mut v640: u32 = v636.wrapping_sub(v639);
    let mut v641: u32 = v640.wrapping_add(1486000400u32);
    let mut v642: u64 = temari_payload_read_sized::<4>(ctx, (*s).v306);
    let mut v643: u32 = v642 as u32;
    let mut v644: u32 = v643 ^ 645206865u32;
    let mut v645: u32 = v641 ^ 1486000400u32;
    let mut v646: u32 = v645 | v644;
    let mut v647: u32 = v646 << 1 as u64;
    let mut v648: u32 = v647 & 1622406540u32;
    let mut v649: u32 = v646.wrapping_add(811203270u32);
    let mut v650: u32 = v649.wrapping_sub(v648);
    let mut v651: u64 = v612 >> 4 as u64;
    let mut v652: u64 = v651 & (15 as u64);
    let mut v653: u64 = v652 ^ v612;
    let mut v654: u32 = v653 as u32;
    let mut v655: u32 = v654 & 255u32;
    let mut v656: u32 = v655 ^ 33u32;
    let mut v657: u32 = v656 << 1 as u64;
    let mut v658: u32 = v657 & 474u32;
    let mut v659: u32 = v656.wrapping_add(123636717u32);
    let mut v660: u32 = v659.wrapping_sub(v658);
    let mut v661: u32 = v600 ^ 1347183232u32;
    let mut v662: u32 = v660 ^ 123636717u32;
    let mut v663: u32 = v661 | v662;
    let mut v664: u32 = v663 << 1 as u64;
    let mut v665: u32 = v664 & 2851983938u32;
    let mut v666: u32 = v663.wrapping_sub(v665);
    let mut v667: u32 = v666.wrapping_add(1425991969u32);
    let mut v668: u64 = v667 as u64;
    (*s).v669 = (*s)
        .v7
        .wrapping_add(18446744073709551536 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v669, v668);
    let mut v671: u32 = v667 ^ v519;
    let mut v672: u32 = v671 ^ v650;
    let mut v673: u32 = v409.wrapping_sub(v411);
    let mut v674: u32 = v673.wrapping_add(928824025u32);
    let mut v675: u32 = v671 ^ v674;
    let mut v676: u64 = v675 as u64;
    (*s).v677 = (*s)
        .v7
        .wrapping_add(18446744073709551544 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v677, v676);
    (*s).v679 = (*s)
        .v7
        .wrapping_add(18446744073709551528 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v679, v676);
    let mut v681: u32 = (v675 as u64 >> 8 as u64)
        as u32;
    let mut v682: u32 = v681 & 255u32;
    let mut v683: u32 = v675 & 255u32;
    let mut v684: u32 = v683 ^ 2127820583u32;
    let mut v685: u32 = v675 << 1 as u64;
    let mut v686: u32 = v685 & 158u32;
    let mut v687: u32 = v686 ^ 144u32;
    let mut v688: u32 = v687.wrapping_add(v684);
    let mut v689: u32 = v688 << 1 as u64;
    let mut v690: u32 = v689.wrapping_add(1912u32);
    let mut v691: u32 = v690 & 4620u32;
    let mut v692: u32 = v691 ^ 3472769023u32;
    let mut v693: u32 = v688.wrapping_add(4188724419u32);
    let mut v694: u32 = v693.wrapping_add(v692);
    let mut v695: u32 = (v672 as u64 >> 24 as u64)
        as u32;
    let mut v696: u64 = v258
        .wrapping_add(18446702438296584192 as u64);
    let mut v697: u64 = (v696 as i64 >> 29 as u64)
        as u64;
    let mut v698: u64 = v697.wrapping_add((*s).v35);
    let mut v699: u64 = temari_payload_read_sized::<8>(ctx, v698);
    let mut v700: u64 = v699
        .wrapping_add(18446744072407133202 as u64);
    let mut v701: u32 = v695 << 2 as u64;
    let mut v702: u32 = v701 ^ 512u32;
    let mut v703: u64 = v702 as u64;
    let mut v704: u64 = v700.wrapping_add(v703);
    let mut v705: u64 = temari_payload_read_sized::<4>(ctx, v704);
    let mut v706: u32 = v705 as u32;
    (*s).v707 = (*s)
        .v7
        .wrapping_add(18446744073709551440 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v707, v699);
    let mut v709: u64 = v705 & (4078330483 as u64);
    let mut v710: u64 = v709 ^ (1039924655 as u64);
    let mut v711: u64 = v710 << 1 as u64;
    let mut v712: u64 = v711 & (3758620708 as u64);
    let mut v713: u64 = v712 ^ (3878675695 as u64);
    let mut v714: u64 = v713.wrapping_add(v710);
    let mut v715: u32 = v714 as u32;
    let mut v716: u32 = v715.wrapping_add(2087456155u32);
    let mut v717: u32 = v682 ^ 192u32;
    let mut v718: u32 = v717 << 1 as u64;
    let mut v719: u32 = v718 & 202u32;
    let mut v720: u32 = v717.wrapping_add(773494117u32);
    let mut v721: u32 = v720.wrapping_sub(v719);
    let mut v722: u32 = v721 ^ 178623505u32;
    let mut v723: u32 = v722 << 1 as u64;
    let mut v724: u32 = v723 & 3672686u32;
    let mut v725: u32 = v722.wrapping_add(140291383u32);
    let mut v726: u32 = v725.wrapping_sub(v724);
    let mut v727: u64 = v726 as u64;
    (*s).v728 = (*s)
        .v7
        .wrapping_add(18446744073709551520 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v728, v727);
    let mut v730: u32 = v682 ^ 184u32;
    let mut v731: u32 = v730 << 1 as u64;
    let mut v732: u32 = v731 & 404u32;
    let mut v733: u32 = v730.wrapping_add(1207275722u32);
    let mut v734: u32 = v733.wrapping_sub(v732);
    let mut v735: u32 = v734 ^ 803543245u32;
    let mut v736: u32 = v735 << 1 as u64;
    let mut v737: u32 = v736 & 9120u32;
    let mut v738: u32 = v735.wrapping_add(42291664u32);
    let mut v739: u32 = v738.wrapping_sub(v737);
    let mut v740: u32 = v683 ^ 167u32;
    let mut v741: u32 = v740 << 1 as u64;
    let mut v742: u32 = v741 & 230u32;
    let mut v743: u32 = v740.wrapping_add(47985779u32);
    let mut v744: u32 = v743.wrapping_sub(v742);
    let mut v745: u32 = v744 ^ 15738993u32;
    let mut v746: u32 = v745 << 1 as u64;
    let mut v747: u32 = v746 & 72881000u32;
    let mut v748: u32 = v745.wrapping_add(380561844u32);
    let mut v749: u32 = v748.wrapping_sub(v747);
    let mut v750: u64 = v258
        .wrapping_add(18446703743966642176 as u64);
    let mut v751: u64 = (v750 as i64 >> 29 as u64)
        as u64;
    let mut v752: u64 = v751.wrapping_add((*s).v35);
    let mut v753: u64 = temari_payload_read_sized::<8>(ctx, v752);
    temari_payload_write_sized::<8>(ctx, (*s).v306, v753);
    let mut v755: u32 = v749 ^ 344126767u32;
    let mut v756: u64 = v755 as u64;
    let mut v757: u64 = v753
        .wrapping_add(18446744072390823650 as u64);
    let mut v758: u64 = v756 << 2 as u64;
    let mut v759: u64 = v757.wrapping_add(v758);
    let mut v760: u64 = temari_payload_read_sized::<4>(ctx, v759);
    let mut v761: u32 = v760 as u32;
    let mut v762: u32 = v694 ^ v761;
    let mut v763: u32 = v762 | 4294967279u32;
    let mut v764: u32 = v706 & 216636812u32;
    let mut v765: u32 = v764 ^ 145332608u32;
    let mut v766: u32 = v765 << 1 as u64;
    let mut v767: u32 = v766 & 268505368u32;
    let mut v768: u32 = v765.wrapping_add(2030102716u32);
    let mut v769: u32 = v768.wrapping_sub(v767);
    let mut v770: u32 = v769 ^ 997247132u32;
    let mut v771: u32 = v770 << 1 as u64;
    let mut v772: u32 = v771 & 1658585352u32;
    let mut v773: u32 = v770.wrapping_add(829292678u32);
    let mut v774: u32 = v773.wrapping_sub(v772);
    let mut v775: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v776: u32 = v775 as u32;
    let mut v777: u32 = v674 ^ v776;
    let mut v778: u32 = v777 ^ v672;
    let mut v779: u64 = v778 as u64;
    let mut v780: u32 = (v778 as u64 >> 8 as u64)
        as u32;
    let mut v781: u32 = v780 & 255u32;
    let mut v782: u32 = v781 ^ 218u32;
    let mut v783: u32 = v782 << 1 as u64;
    let mut v784: u32 = v783 & 206u32;
    let mut v785: u32 = v782.wrapping_add(1857775719u32);
    let mut v786: u32 = v785.wrapping_sub(v784);
    let mut v787: u32 = v786 ^ 746278245u32;
    let mut v788: u32 = v787 << 1 as u64;
    let mut v789: u32 = v788 & 8405960u32;
    let mut v790: u32 = v787.wrapping_add(156643812u32);
    let mut v791: u32 = v790.wrapping_sub(v789);
    let mut v792: u32 = v781 ^ 160u32;
    (*s).v793 = (*s)
        .v7
        .wrapping_add(18446744073709551400 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v793, v779);
    (*s).v795 = (*s)
        .v7
        .wrapping_add(18446744073709551496 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v795, v779);
    let mut v797: u32 = v778 & 255u32;
    let mut v798: u64 = v797 as u64;
    (*s).v799 = (*s)
        .v7
        .wrapping_add(18446744073709551512 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v799, v798);
    let mut v801: u32 = (v778 as u64 >> 7 as u64)
        as u32;
    let mut v802: u32 = v801 & 182u32;
    let mut v803: u32 = v792.wrapping_sub(v802);
    let mut v804: u32 = v803.wrapping_add(14374235u32);
    let mut v805: u32 = v804 ^ 6182867u32;
    let mut v806: u32 = v805 << 1 as u64;
    let mut v807: u32 = v806 & 527268u32;
    let mut v808: u32 = v805.wrapping_add(625890770u32);
    let mut v809: u32 = v808.wrapping_sub(v807);
    let mut v810: u32 = v809 ^ 634083076u32;
    let mut v811: u64 = v810 as u64;
    let mut v812: u64 = v811 << 2 as u64;
    let mut v813: u64 = v812.wrapping_add(v700);
    let mut v814: u64 = temari_payload_read_sized::<4>(ctx, v813);
    let mut v815: u32 = v814 as u32;
    let mut v816: u64 = v258
        .wrapping_add(18446700638705287168 as u64);
    let mut v817: u64 = (v816 as i64 >> 29 as u64)
        as u64;
    let mut v818: u64 = v817.wrapping_add((*s).v35);
    let mut v819: u64 = temari_payload_read_sized::<8>(ctx, v818);
    temari_payload_write_sized::<8>(ctx, (*s).v41, v819);
    let mut v821: u64 = temari_payload_read_sized::<1>(ctx, (*s).v669);
    let mut v822: u64 = v819
        .wrapping_add(18446744072676855669 as u64);
    let mut v823: u64 = v821 << 2 as u64;
    let mut v824: u64 = v823 & (1020 as u64);
    let mut v825: u64 = v824 ^ (104 as u64);
    let mut v826: u64 = v822.wrapping_add(v825);
    let mut v827: u64 = temari_payload_read_sized::<4>(ctx, v826);
    let mut v828: u32 = v827 as u32;
    let mut v829: u32 = v828.wrapping_mul(1281803644u32);
    let mut v830: u32 = v829.wrapping_add(1932752284u32);
    let mut v831: u32 = v830 & 1967757568u32;
    let mut v832: u32 = v828.wrapping_mul(640901822u32);
    let mut v833: u32 = v832.wrapping_sub(v831);
    let mut v834: u32 = v828.wrapping_mul(2467934559u32);
    let mut v835: u32 = v833.wrapping_add(1950254926u32);
    let mut v836: u32 = v835 & 1753347008u32;
    let mut v837: u32 = v836 ^ 3984900929u32;
    let mut v838: u32 = v835 << 1 as u64;
    let mut v839: u32 = v838 & 3506692096u32;
    let mut v840: u32 = v839 ^ 788430847u32;
    let mut v841: u32 = v834.wrapping_add(738841479u32);
    let mut v842: u32 = v841.wrapping_add(v837);
    let mut v843: u32 = v842.wrapping_add(v840);
    let mut v844: u64 = temari_payload_read_sized::<4>(ctx, (*s).v677);
    let mut v845: u64 = v258
        .wrapping_add(18446704203528142848 as u64);
    let mut v846: u64 = (v845 as i64 >> 29 as u64)
        as u64;
    let mut v847: u64 = v846.wrapping_add((*s).v35);
    let mut v848: u64 = temari_payload_read_sized::<8>(ctx, v847);
    let mut v849: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v843 as u64
    } else {
        (v843 as u64)
            << (16 as u64 & 31 as u64)
            | v843 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v850: u64 = v848
        .wrapping_add(18446744071968301753 as u64);
    let mut v851: u64 = v844 >> 14 as u64;
    let mut v852: u64 = v851 & (1020 as u64);
    let mut v853: u64 = v852 ^ (780 as u64);
    let mut v854: u64 = v853.wrapping_add(v850);
    let mut v855: u64 = temari_payload_read_sized::<4>(ctx, v854);
    let mut v856: u32 = v855 as u32;
    let mut v857: u32 = v791 ^ v815;
    let mut v858: u32 = v857 ^ 2724320535u32;
    let mut v859: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v858 as u64
    } else {
        (v858 as u64)
            << (24 as u64 & 31 as u64)
            | v858 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v860: u32 = v716 ^ v774;
    let mut v861: u32 = v860 ^ v695;
    let mut v862: u32 = v861 ^ 3554117702u32;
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
    let mut v864: u32 = v863 ^ v856;
    let mut v865: u32 = v864 ^ v849;
    let mut v866: u32 = v865 ^ v859;
    let mut v867: u64 = v866 as u64;
    (*s).v868 = (*s)
        .v7
        .wrapping_add(18446744073709551424 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v868, v867);
    (*s).v870 = (*s)
        .v7
        .wrapping_add(18446744073709551280 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v870, v867);
    let mut v872: u32 = (v866 as u64 >> 8 as u64)
        as u32;
    let mut v873: u32 = v872 & 255u32;
    let mut v874: u64 = v873 as u64;
    (*s).v875 = (*s)
        .v7
        .wrapping_add(18446744073709551504 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v875, v874);
    let mut v877: u32 = v866 & 255u32;
    let mut v878: u64 = v877 as u64;
    let mut v879: u32 = v866 << 1 as u64;
    let mut v880: u64 = v879 as u64;
    (*s).v881 = (*s)
        .v7
        .wrapping_add(18446744073709551464 as u64);
    temari_payload_write_sized::<4>(ctx, (*s).v881, v878);
    let mut v883: u32 = v877 ^ 23u32;
    (*s).v884 = (*s)
        .v7
        .wrapping_add(18446744073709551456 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v884, v880);
    let mut v886: u32 = v879 & 128u32;
    let mut v887: u32 = v883.wrapping_sub(v886);
    let mut v888: u64 = v887 as u64;
    (*s).v889 = (*s)
        .v7
        .wrapping_add(18446744073709551416 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v889, v888);
    let mut v891: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v892: u64 = v891 >> 22 as u64;
    let mut v893: u64 = v892 & (1020 as u64);
    let mut v894: u64 = v893 ^ (68 as u64);
    let mut v895: u64 = v894.wrapping_add(v850);
    let mut v896: u64 = temari_payload_read_sized::<4>(ctx, v895);
    let mut v897: u32 = v896 as u32;
    let mut v898: u32 = v762 ^ 1234338479u32;
    let mut v899: u32 = 19u32.wrapping_sub(v763);
    let mut v900: u32 = v899 & 16u32;
    let mut v901: u32 = ((v898 as u64) << v900) as u32;
    let mut v902: u32 = v897 ^ 3870966166u32;
    let mut v903: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v902 as u64
    } else {
        (v902 as u64)
            << (8 as u64 & 31 as u64)
            | v902 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v904: u32 = (v672 as u64 >> 14 as u64)
        as u32;
    let mut v905: u32 = v904 & 1020u32;
    let mut v906: u32 = v905 ^ 328u32;
    let mut v907: u64 = v906 as u64;
    let mut v908: u64 = v850.wrapping_add(v907);
    let mut v909: u64 = temari_payload_read_sized::<4>(ctx, v908);
    let mut v910: u32 = v909 as u32;
    let mut v911: u32 = v903 ^ v910;
    let mut v912: u32 = v739 ^ 1788205366u32;
    let mut v913: u64 = v912 as u64;
    let mut v914: u64 = temari_payload_read_sized::<4>(ctx, (*s).v728);
    let mut v915: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    let mut v916: u64 = v915
        .wrapping_add(18446744072407133202 as u64);
    let mut v917: u64 = v913 << 2 as u64;
    let mut v918: u64 = v916.wrapping_add(v917);
    let mut v919: u64 = temari_payload_read_sized::<4>(ctx, v918);
    let mut v920: u64 = v919 ^ v914;
    let mut v921: u32 = v920 as u32;
    let mut v922: u64 = temari_payload_read_sized::<8>(ctx, (*s).v795);
    let mut v923: u32 = v922 as u32;
    let mut v924: u32 = (v923 as u64 >> 24 as u64)
        as u32;
    let mut v925: u32 = v924 ^ 59u32;
    let mut v926: u32 = v925 << 1 as u64;
    let mut v927: u32 = v926.wrapping_add(1558u32);
    let mut v928: u32 = v927 & 3608u32;
    let mut v929: u32 = v928 ^ 3338567679u32;
    let mut v930: u32 = v925.wrapping_add(976663064u32);
    let mut v931: u32 = v930.wrapping_add(v929);
    let mut v932: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v933: u32 = v932 as u32;
    let mut v934: u32 = (v933 as u64 >> 16 as u64)
        as u32;
    let mut v935: u32 = v934 & 255u32;
    let mut v936: u32 = v935 ^ 1073669904u32;
    let mut v937: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v938: u32 = v937 as u32;
    let mut v939: u32 = (v938 as u64 >> 15 as u64)
        as u32;
    let mut v940: u32 = v939 & 380u32;
    let mut v941: u32 = v940 ^ 348u32;
    let mut v942: u32 = v941.wrapping_add(v936);
    let mut v943: u32 = v942 << 1 as u64;
    let mut v944: u32 = v943.wrapping_add(1690u32);
    let mut v945: u32 = v944 & 6446u32;
    let mut v946: u32 = v945 ^ 3472850943u32;
    let mut v947: u32 = v942.wrapping_add(930172901u32);
    let mut v948: u32 = v947.wrapping_add(v946);
    let mut v949: u32 = v901 << 1 as u64;
    let mut v950: u32 = v949 & 4237909228u32;
    let mut v951: u32 = v901.wrapping_add(2118954614u32);
    let mut v952: u32 = v951.wrapping_sub(v950);
    let mut v953: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v954: u64 = v953 >> 8 as u64;
    let mut v955: u64 = v954 & (255 as u64);
    temari_payload_write_sized::<8>(ctx, (*s).v669, v955);
    let mut v957: u64 = temari_payload_read_sized::<4>(ctx, (*s).v799);
    let mut v958: u32 = v952 ^ 2118954614u32;
    let mut v959: u32 = v763.wrapping_add(12u32);
    let mut v960: u32 = v959 & 16u32;
    let mut v961: u32 = ((v958 as u64) << v960) as u32;
    let mut v962: u64 = v957 << 2 as u64;
    let mut v963: u64 = v962 & (17179869180 as u64);
    let mut v964: u64 = v963 ^ (648 as u64);
    let mut v965: u64 = v964.wrapping_add(v850);
    let mut v966: u64 = temari_payload_read_sized::<4>(ctx, v965);
    let mut v967: u32 = v966 as u32;
    let mut v968: u32 = v967 ^ 3870966166u32;
    let mut v969: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v968 as u64
    } else {
        (v968 as u64)
            << (16 as u64 & 31 as u64)
            | v968 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v970: u64 = temari_payload_read_sized::<8>(ctx, (*s).v306);
    (*s).v971 = v970
        .wrapping_add(18446744072390823650 as u64);
    let mut v972: u32 = v924 << 2 as u64;
    let mut v973: u32 = v972 ^ 436u32;
    let mut v974: u64 = v973 as u64;
    let mut v975: u64 = (*s).v971.wrapping_add(v974);
    let mut v976: u64 = temari_payload_read_sized::<4>(ctx, v975);
    let mut v977: u32 = v976 as u32;
    let mut v978: u32 = v935 ^ 172u32;
    let mut v979: u32 = v978 << 1 as u64;
    let mut v980: u32 = v979 & 198u32;
    let mut v981: u32 = v978.wrapping_add(2664054371u32);
    let mut v982: u32 = v981.wrapping_sub(v980);
    let mut v983: u32 = v982 ^ 375273057u32;
    let mut v984: u32 = v983 << 1 as u64;
    let mut v985: u32 = v984 & 268435834u32;
    let mut v986: u32 = v983.wrapping_add(3663983805u32);
    let mut v987: u32 = v986.wrapping_sub(v985);
    let mut v988: u32 = v921 ^ 3306450191u32;
    let mut v989: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v988 as u64
    } else {
        (v988 as u64)
            << (24 as u64 & 31 as u64)
            | v988 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v990: u32 = v911 ^ v989;
    let mut v991: u32 = v990 ^ v969;
    let mut v992: u64 = v991 as u64;
    let mut v993: u32 = v931 ^ v977;
    let mut v994: u32 = v993 ^ 265989285u32;
    let mut v995: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v994 as u64
    } else {
        (v994 as u64)
            << (8 as u64 & 31 as u64)
            | v994 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v996: u64 = temari_payload_read_sized::<8>(ctx, (*s).v41);
    (*s).v997 = v996
        .wrapping_add(18446744072676855669 as u64);
    let mut v998: u32 = (v672 as u64 >> 6 as u64)
        as u32;
    let mut v999: u32 = v998 & 1020u32;
    let mut v1000: u32 = v999 ^ 456u32;
    let mut v1001: u64 = v1000 as u64;
    let mut v1002: u64 = (*s).v997.wrapping_add(v1001);
    let mut v1003: u64 = temari_payload_read_sized::<4>(ctx, v1002);
    let mut v1004: u32 = v1003 as u32;
    let mut v1005: u32 = v1004.wrapping_mul(104030910u32);
    let mut v1006: u32 = v1005.wrapping_add(26852046u32);
    let mut v1007: u32 = v1006 & 96204244u32;
    let mut v1008: u32 = v1004.wrapping_mul(2467934559u32);
    let mut v1009: u32 = (v762 as u64 >> 16 as u64)
        as u32;
    let mut v1010: u32 = v1009 ^ 4093589048u32;
    let mut v1011: u32 = (v762 as u64 >> 15 as u64)
        as u32;
    let mut v1012: u32 = v1011 & 65364u32;
    let mut v1013: u32 = v1012 ^ 37636u32;
    let mut v1014: u32 = v1013.wrapping_add(v1010);
    let mut v1015: u32 = v961 ^ 1155530204u32;
    let mut v1016: u32 = v1014.wrapping_add(v1015);
    let mut v1017: u32 = v961 << 1 as u64;
    let mut v1018: u32 = v1017 & 2311060408u32;
    let mut v1019: u32 = v1016.wrapping_add(v1018);
    let mut v1020: u32 = v987 ^ 1391983851u32;
    let mut v1021: u64 = v1020 as u64;
    let mut v1022: u32 = v1008.wrapping_add(4289386577u32);
    let mut v1023: u32 = v1022.wrapping_sub(v1007);
    let mut v1024: u32 = v1023 ^ 3063743242u32;
    let mut v1025: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1024 as u64
    } else {
        (v1024 as u64)
            << (24 as u64 & 31 as u64)
            | v1024 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1026: u64 = v1021 << 2 as u64;
    let mut v1027: u64 = v1026.wrapping_add((*s).v971);
    let mut v1028: u64 = temari_payload_read_sized::<4>(ctx, v1027);
    let mut v1029: u32 = v1028 as u32;
    let mut v1030: u32 = v1019 << 1 as u64;
    let mut v1031: u32 = v1030.wrapping_add(239142132u32);
    let mut v1032: u32 = v1031 & 1660662796u32;
    let mut v1033: u64 = temari_payload_read_sized::<8>(ctx, (*s).v679);
    let mut v1034: u64 = temari_payload_read_sized::<4>(ctx, (*s).v793);
    let mut v1035: u64 = v1033 >> 22 as u64;
    let mut v1036: u64 = v1035 & (1020 as u64);
    let mut v1037: u64 = v1036 ^ (256 as u64);
    let mut v1038: u64 = v1037.wrapping_add(v850);
    let mut v1039: u64 = temari_payload_read_sized::<4>(ctx, v1038);
    let mut v1040: u32 = v1039 as u32;
    let mut v1041: u32 = v1040 ^ 3870966166u32;
    let mut v1042: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1041 as u64
    } else {
        (v1041 as u64)
            << (8 as u64 & 31 as u64)
            | v1041 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1043: u64 = v1034 >> 14 as u64;
    let mut v1044: u64 = v1043 & (1020 as u64);
    let mut v1045: u64 = v1044 ^ (580 as u64);
    let mut v1046: u64 = v1045.wrapping_add(v850);
    let mut v1047: u64 = temari_payload_read_sized::<4>(ctx, v1046);
    let mut v1048: u32 = v1047 as u32;
    let mut v1049: u32 = v1042 ^ v1048;
    let mut v1050: u32 = v672 & 255u32;
    let mut v1051: u32 = v1050 ^ 2633940658u32;
    let mut v1052: u32 = v672 << 1 as u64;
    let mut v1053: u32 = v1052 & 446u32;
    let mut v1054: u32 = v1053 ^ 154u32;
    let mut v1055: u32 = v1054.wrapping_add(v1051);
    let mut v1056: u64 = temari_payload_read_sized::<8>(ctx, (*s).v669);
    let mut v1057: u64 = v1056 << 2 as u64;
    let mut v1058: u64 = v1057
        & (17179869180 as u64);
    let mut v1059: u64 = v1058 ^ (1016 as u64);
    let mut v1060: u64 = v1059.wrapping_add((*s).v997);
    let mut v1061: u64 = temari_payload_read_sized::<4>(ctx, v1060);
    let mut v1062: u32 = v1061 as u32;
    let mut v1063: u32 = v1062.wrapping_mul(2467934559u32);
    let mut v1064: u32 = v1062.wrapping_mul(640901822u32);
    let mut v1065: u32 = v1064.wrapping_add(4187601614u32);
    let mut v1066: u32 = v1065 & 3956379034u32;
    let mut v1067: u32 = v1050 ^ 123u32;
    let mut v1068: u32 = v1067 << 1 as u64;
    let mut v1069: u32 = v1068 & 368u32;
    let mut v1070: u32 = v1067.wrapping_add(108470968u32);
    let mut v1071: u32 = v1070.wrapping_sub(v1069);
    let mut v1072: u32 = v1071 ^ 136127672u32;
    let mut v1073: u32 = v1072 << 1 as u64;
    let mut v1074: u32 = v1073 & 340003204u32;
    let mut v1075: u32 = v1072.wrapping_add(733363394u32);
    let mut v1076: u32 = v1075.wrapping_sub(v1074);
    let mut v1077: u32 = v1055 << 1 as u64;
    let mut v1078: u32 = v1077.wrapping_add(22616u32);
    let mut v1079: u32 = v1078 & 49950u32;
    let mut v1080: u32 = v1079 ^ 4021813247u32;
    let mut v1081: u32 = v1055.wrapping_add(2849672636u32);
    let mut v1082: u32 = v1081.wrapping_add(v1080);
    let mut v1083: u32 = v1076 ^ 635189890u32;
    let mut v1084: u64 = v1083 as u64;
    let mut v1085: u64 = v1084 << 2 as u64;
    let mut v1086: u64 = (*s).v971.wrapping_add(v1085);
    let mut v1087: u64 = temari_payload_read_sized::<4>(ctx, v1086);
    let mut v1088: u32 = v1087 as u32;
    let mut v1089: u32 = v1019.wrapping_add(4171127936u32);
    let mut v1090: u32 = v1089.wrapping_sub(v1032);
    let mut v1091: u32 = v1063.wrapping_add(1924506676u32);
    let mut v1092: u32 = v1091.wrapping_sub(v1066);
    let mut v1093: u32 = v1092 ^ 3249028909u32;
    let mut v1094: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1093 as u64
    } else {
        (v1093 as u64)
            << (24 as u64 & 31 as u64)
            | v1093 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1095: u32 = v948 ^ v995;
    let mut v1096: u32 = v1095 ^ v1029;
    let mut v1097: u32 = v1096 ^ v1025;
    let mut v1098: u32 = v1097 ^ v1090;
    let mut v1099: u64 = v1098 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v728, v1099);
    let mut v1101: u32 = v1082 ^ v1088;
    let mut v1102: u32 = v1101 ^ 947849766u32;
    let mut v1103: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1102 as u64
    } else {
        (v1102 as u64)
            << (16 as u64 & 31 as u64)
            | v1102 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1104: u32 = v1049 ^ v1103;
    let mut v1105: u32 = v1104 ^ v1094;
    let mut v1106: u64 = v1105 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v669, v1106);
    let mut v1108: u64 = temari_payload_read_sized::<4>(ctx, (*s).v868);
    let mut v1109: u32 = v1108 as u32;
    let mut v1110: u32 = (v1109 as u64 >> 16 as u64)
        as u32;
    let mut v1111: u32 = v1110 & 255u32;
    let mut v1112: u32 = v1111 ^ 182u32;
    let mut v1113: u32 = v1112 << 1 as u64;
    let mut v1114: u32 = v1113 & 160u32;
    let mut v1115: u32 = v1112.wrapping_add(1899009104u32);
    let mut v1116: u32 = v1115.wrapping_sub(v1114);
    let mut v1117: u32 = v1116 ^ 809026645u32;
    let mut v1118: u32 = v1117 << 1 as u64;
    let mut v1119: u32 = v1118 & 3078u32;
    let mut v1120: u32 = v1117.wrapping_sub(v1119);
    let mut v1121: u32 = v1120.wrapping_add(73444867u32);
    let mut v1122: u32 = v1121 ^ 1164508851u32;
    let mut v1123: u32 = v1122 << 1 as u64;
    let mut v1124: u32 = v1123.wrapping_add(961140246u32);
    let mut v1125: u32 = v1124 & 1121689694u32;
    let mut v1126: u32 = v1122.wrapping_add(2115156794u32);
    let mut v1127: u32 = v1126.wrapping_sub(v1125);
    let mut v1128: u32 = v1098 & 255u32;
    let mut v1129: u32 = v1128 ^ 203u32;
    let mut v1130: u32 = v1129 << 1 as u64;
    let mut v1131: u32 = v1130 & 324u32;
    let mut v1132: u32 = v1129.wrapping_add(33154722u32);
    let mut v1133: u32 = v1132.wrapping_sub(v1131);
    let mut v1134: u32 = v1133 ^ 3204802u32;
    let mut v1135: u32 = v1134 << 1 as u64;
    let mut v1136: u32 = v1135 & 42074404u32;
    let mut v1137: u32 = v1134.wrapping_add(188830866u32);
    let mut v1138: u32 = v1137.wrapping_sub(v1136);
    let mut v1139: u32 = v1128 ^ 120u32;
    let mut v1140: u32 = v1139 << 1 as u64;
    let mut v1141: u32 = v1140 & 118u32;
    let mut v1142: u32 = v1139.wrapping_add(1680961851u32);
    let mut v1143: u32 = v1142.wrapping_sub(v1141);
    let mut v1144: u32 = v1143 ^ 741367837u32;
    let mut v1145: u32 = v1144 << 1 as u64;
    let mut v1146: u32 = v1145 & 12376u32;
    let mut v1147: u32 = v1144.wrapping_add(900610092u32);
    let mut v1148: u32 = v1147.wrapping_sub(v1146);
    let mut v1149: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v1150: u32 = v1149 as u32;
    let mut v1151: u32 = (v1150 as u64 >> 8 as u64)
        as u32;
    let mut v1152: u32 = v1151 & 255u32;
    let mut v1153: u32 = v1152 ^ 7u32;
    let mut v1154: u32 = v1153 << 1 as u64;
    let mut v1155: u32 = v1154 & 278u32;
    let mut v1156: u32 = v1153.wrapping_add(2310861451u32);
    let mut v1157: u32 = v1156.wrapping_sub(v1155);
    let mut v1158: u32 = v1157 ^ 1100231367u32;
    let mut v1159: u32 = v1158 << 1 as u64;
    let mut v1160: u32 = v1159 & 1448u32;
    let mut v1161: u32 = v1158.wrapping_add(2495758036u32);
    let mut v1162: u32 = v1161.wrapping_sub(v1160);
    let mut v1163: u32 = v1152 ^ 132u32;
    let mut v1164: u32 = v1163 << 1 as u64;
    let mut v1165: u32 = v1164 & 414u32;
    let mut v1166: u32 = v1163.wrapping_add(719943375u32);
    let mut v1167: u32 = v1166.wrapping_sub(v1165);
    let mut v1168: u32 = v1167 ^ 1525339851u32;
    let mut v1169: u32 = v1168 << 1 as u64;
    let mut v1170: u32 = v1169 & 537264552u32;
    let mut v1171: u32 = v1168.wrapping_add(377689300u32);
    let mut v1172: u32 = v1171.wrapping_sub(v1170);
    let mut v1173: u32 = v1172 ^ 1719710939u32;
    let mut v1174: u64 = v1173 as u64;
    let mut v1175: u64 = temari_payload_read_sized::<8>(ctx, (*s).v707);
    (*s).v1176 = v1175
        .wrapping_add(18446744072407133202 as u64);
    let mut v1177: u64 = v1174 << 2 as u64;
    let mut v1178: u64 = v1177.wrapping_add((*s).v1176);
    let mut v1179: u64 = temari_payload_read_sized::<4>(ctx, v1178);
    let mut v1180: u32 = v1179 as u32;
    let mut v1181: u32 = v1148 ^ 2108631330u32;
    let mut v1182: u64 = v1181 as u64;
    let mut v1183: u64 = v1182 << 2 as u64;
    let mut v1184: u64 = v1183.wrapping_add((*s).v1176);
    let mut v1185: u64 = temari_payload_read_sized::<4>(ctx, v1184);
    let mut v1186: u32 = v1185 as u32;
    temari_payload_write_sized::<4>(ctx, (*s).v795, v992);
    temari_payload_write_sized::<8>(ctx, (*s).v677, v848);
    let mut v1189: u32 = (v991 as u64 >> 6 as u64)
        as u32;
    let mut v1190: u32 = v1189 & 1020u32;
    let mut v1191: u32 = v1190 ^ 208u32;
    let mut v1192: u64 = v1191 as u64;
    let mut v1193: u64 = v850.wrapping_add(v1192);
    let mut v1194: u64 = temari_payload_read_sized::<4>(ctx, v1193);
    let mut v1195: u32 = v1194 as u32;
    let mut v1196: u32 = (v991 as u64 >> 22 as u64)
        as u32;
    let mut v1197: u32 = v1196 & 1020u32;
    let mut v1198: u32 = v1197 ^ 452u32;
    let mut v1199: u64 = v1198 as u64;
    let mut v1200: u64 = v850.wrapping_add(v1199);
    let mut v1201: u64 = temari_payload_read_sized::<4>(ctx, v1200);
    let mut v1202: u32 = v1201 as u32;
    let mut v1203: u32 = v1202 ^ 3870966166u32;
    let mut v1204: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1203 as u64
    } else {
        (v1203 as u64)
            << (8 as u64 & 31 as u64)
            | v1203 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1205: u32 = v1121 ^ 1164508901u32;
    let mut v1206: u64 = v1205 as u64;
    let mut v1207: u64 = v1206 << 2 as u64;
    let mut v1208: u64 = v1207.wrapping_add((*s).v971);
    let mut v1209: u64 = temari_payload_read_sized::<4>(ctx, v1208);
    let mut v1210: u32 = v1209 as u32;
    let mut v1211: u32 = v1162 ^ v1180;
    let mut v1212: u32 = v1211 ^ 3038592965u32;
    let mut v1213: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1212 as u64
    } else {
        (v1212 as u64)
            << (24 as u64 & 31 as u64)
            | v1212 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1214: u32 = v1138 ^ v1186;
    let mut v1215: u32 = v1214 ^ 3816789436u32;
    let mut v1216: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1215 as u64
    } else {
        (v1215 as u64)
            << (16 as u64 & 31 as u64)
            | v1215 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1217: u32 = v1216 ^ v1210;
    let mut v1218: u32 = v1217 ^ v1204;
    let mut v1219: u32 = v1218 ^ v1213;
    let mut v1220: u32 = v1219 ^ v1127;
    let mut v1221: u64 = v1220 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v868, v1221);
    let mut v1223: u32 = (v1220 as u64 >> 8 as u64)
        as u32;
    let mut v1224: u32 = v1223 & 255u32;
    let mut v1225: u32 = v1224 ^ 156u32;
    let mut v1226: u32 = v1225 << 1 as u64;
    let mut v1227: u32 = v1226 & 354u32;
    let mut v1228: u32 = v1225.wrapping_add(496296369u32);
    let mut v1229: u32 = v1228.wrapping_sub(v1227);
    let mut v1230: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v1231: u32 = v1230 as u32;
    let mut v1232: u32 = (v1231 as u64 >> 24 as u64)
        as u32;
    let mut v1233: u32 = v1232 << 2 as u64;
    let mut v1234: u32 = v1233 ^ 644u32;
    let mut v1235: u64 = v1234 as u64;
    let mut v1236: u64 = (*s).v1176.wrapping_add(v1235);
    let mut v1237: u64 = temari_payload_read_sized::<4>(ctx, v1236);
    let mut v1238: u32 = v1237 as u32;
    let mut v1239: u64 = temari_payload_read_sized::<4>(ctx, (*s).v728);
    let mut v1240: u32 = v1239 as u32;
    let mut v1241: u32 = (v1240 as u64 >> 16 as u64)
        as u32;
    let mut v1242: u32 = v1241 & 255u32;
    let mut v1243: u32 = v1242 ^ 223u32;
    let mut v1244: u32 = v1243 << 1 as u64;
    let mut v1245: u32 = v1244 & 130u32;
    let mut v1246: u32 = v1243.wrapping_sub(v1245);
    let mut v1247: u32 = v1246.wrapping_add(10465857u32);
    let mut v1248: u32 = v1247 ^ 1045185u32;
    let mut v1249: u32 = v1246 << 1 as u64;
    let mut v1250: u32 = v1249.wrapping_add(2u32);
    let mut v1251: u32 = v1250 & 16u32;
    let mut v1252: u32 = v1242 ^ 68u32;
    let mut v1253: u32 = v1252 << 1 as u64;
    let mut v1254: u32 = v1253 & 388u32;
    let mut v1255: u32 = v1252.wrapping_add(4232904130u32);
    let mut v1256: u32 = v1255.wrapping_sub(v1254);
    let mut v1257: u64 = temari_payload_read_sized::<4>(ctx, (*s).v881);
    let mut v1258: u32 = v1257 as u32;
    let mut v1259: u32 = v1258 ^ 1593810216u32;
    let mut v1260: u64 = temari_payload_read_sized::<8>(ctx, (*s).v884);
    let mut v1261: u32 = v1260 as u32;
    let mut v1262: u32 = v1261 & 444u32;
    let mut v1263: u32 = v1262 ^ 428u32;
    let mut v1264: u32 = v1263.wrapping_add(v1259);
    let mut v1265: u64 = temari_payload_read_sized::<8>(ctx, (*s).v889);
    let mut v1266: u32 = v1265 as u32;
    let mut v1267: u32 = v1266.wrapping_add(2206994496u32);
    let mut v1268: u32 = v1267 ^ 587258944u32;
    let mut v1269: u32 = v1268 << 1 as u64;
    let mut v1270: u32 = v1269 & 1092197680u32;
    let mut v1271: u32 = v1268.wrapping_add(1636691608u32);
    let mut v1272: u32 = v1271.wrapping_sub(v1270);
    let mut v1273: u32 = v1264 << 1 as u64;
    let mut v1274: u32 = v1273.wrapping_add(602u32);
    let mut v1275: u32 = v1274 & 890u32;
    let mut v1276: u32 = v1275 ^ 3472261119u32;
    let mut v1277: u32 = v1264.wrapping_add(909840107u32);
    let mut v1278: u32 = v1277.wrapping_add(v1276);
    let mut v1279: u32 = v1272 ^ 3238076975u32;
    let mut v1280: u64 = v1279 as u64;
    let mut v1281: u64 = v1280 << 2 as u64;
    let mut v1282: u64 = v1281.wrapping_add((*s).v971);
    let mut v1283: u64 = temari_payload_read_sized::<4>(ctx, v1282);
    let mut v1284: u32 = v1283 as u32;
    let mut v1285: u32 = v1256 ^ 1590578570u32;
    let mut v1286: u32 = v1285 << 1 as u64;
    let mut v1287: u32 = v1286 & 346484u32;
    let mut v1288: u32 = v1285.wrapping_add(269413562u32);
    let mut v1289: u32 = v1288.wrapping_sub(v1287);
    let mut v1290: u32 = v1232 ^ v1238;
    let mut v1291: u32 = v1290 ^ 3925328244u32;
    let mut v1292: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v1291 as u64
    } else {
        (v1291 as u64)
            << (8 as u64 & 31 as u64)
            | v1291 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1293: u32 = v1278 ^ v1284;
    let mut v1294: u32 = v1293 ^ 1792977428u32;
    let mut v1295: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1294 as u64
    } else {
        (v1294 as u64)
            << (16 as u64 & 31 as u64)
            | v1294 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1296: u32 = v1248.wrapping_add(57512968u32);
    let mut v1297: u32 = v1296.wrapping_sub(v1251);
    let mut v1298: u32 = v1195 ^ 3870966166u32;
    let mut v1299: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v1298 as u64
    } else {
        (v1298 as u64)
            << (24 as u64 & 31 as u64)
            | v1298 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1300: u32 = v1289 << 2 as u64;
    let mut v1301: u32 = v1300 ^ 3392237924u32;
    let mut v1302: u64 = v1301 as u64;
    let mut v1303: u64 = (*s).v1176.wrapping_add(v1302);
    let mut v1304: u64 = temari_payload_read_sized::<4>(ctx, v1303);
    let mut v1305: u32 = v1304 as u32;
    let mut v1306: u32 = v1292 ^ v1299;
    let mut v1307: u32 = v1306 ^ v1305;
    let mut v1308: u32 = v1307 ^ v1297;
    let mut v1309: u32 = v1308 ^ v1295;
    let mut v1310: u64 = v1309 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v679, v1310);
    let mut v1312: u32 = v1309 & 255u32;
    let mut v1313: u32 = v1312 ^ 161u32;
    let mut v1314: u32 = v1313 << 1 as u64;
    let mut v1315: u32 = v1314 & 294u32;
    let mut v1316: u32 = v1313.wrapping_add(327413395u32);
    let mut v1317: u32 = v1316.wrapping_sub(v1315);
    let mut v1318: u32 = v1317 ^ 639601171u32;
    let mut v1319: u32 = v1318 << 1 as u64;
    let mut v1320: u32 = v1319 & 555746664u32;
    let mut v1321: u32 = v1318.wrapping_add(445680308u32);
    let mut v1322: u32 = v1321.wrapping_sub(v1320);
    let mut v1323: u32 = v1322 ^ 789376679u32;
    let mut v1324: u64 = v1323 as u64;
    let mut v1325: u64 = v1324 << 2 as u64;
    let mut v1326: u64 = v1325.wrapping_add((*s).v997);
    let mut v1327: u64 = temari_payload_read_sized::<4>(ctx, v1326);
    let mut v1328: u32 = v1327 as u32;
    let mut v1329: u32 = v1328.wrapping_mul(640901822u32);
    let mut v1330: u32 = v1329.wrapping_add(4187601614u32);
    let mut v1331: u32 = v1330 & 2366916082u32;
    let mut v1332: u32 = v1328.wrapping_mul(2467934559u32);
    let mut v1333: u32 = v1224 ^ 136u32;
    let mut v1334: u32 = v1333 << 1 as u64;
    let mut v1335: u32 = v1334 & 396u32;
    let mut v1336: u32 = v1333.wrapping_add(3975785670u32);
    let mut v1337: u32 = v1336.wrapping_sub(v1335);
    let mut v1338: u32 = v1337 ^ 1759350494u32;
    let mut v1339: u32 = v1338 << 1 as u64;
    let mut v1340: u32 = v1339 & 4196456u32;
    let mut v1341: u32 = v1338.wrapping_add(3630339124u32);
    let mut v1342: u32 = v1341.wrapping_sub(v1340);
    let mut v1343: u32 = v1229 ^ 1234232241u32;
    let mut v1344: u32 = v1343 << 1 as u64;
    let mut v1345: u32 = v1344 & 555236u32;
    let mut v1346: u32 = v1343.wrapping_add(35994738u32);
    let mut v1347: u32 = v1346.wrapping_sub(v1345);
    let mut v1348: u32 = v1332.wrapping_add(1129775200u32);
    let mut v1349: u32 = v1348.wrapping_sub(v1331);
    let mut v1350: u32 = v1349 ^ 4073380633u32;
    let mut v1351: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v1350 as u64
    } else {
        (v1350 as u64)
            << (16 as u64 & 31 as u64)
            | v1350 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1352: u64 = v1351 as u64;
    temari_payload_write_sized::<4>(ctx, (*s).v884, v1352);
    let mut v1354: u32 = v1351 & 4252399365u32;
    let mut v1355: u32 = v1351 << 1 as u64;
    let mut v1356: u32 = v1355 & 3255594506u32;
    let mut v1357: u32 = v1347 ^ 1445019289u32;
    let mut v1358: u64 = v1357 as u64;
    let mut v1359: u64 = v1358 << 2 as u64;
    let mut v1360: u64 = v1359.wrapping_add((*s).v1176);
    let mut v1361: u64 = temari_payload_read_sized::<4>(ctx, v1360);
    let mut v1362: u32 = v1361 as u32;
    let mut v1363: u32 = v1342 ^ v1362;
    let mut v1364: u64 = v1363 as u64;
    let mut v1365: u32 = v1354.wrapping_add(3783770047u32);
    let mut v1366: u32 = v1365.wrapping_sub(v1356);
    let mut v1367: u32 = v1351 & 4252399373u32;
    let mut v1368: u32 = v1367 ^ v1366;
    let mut v1369: u32 = v1368 ^ 568441023u32;
    let mut v1370: u32 = v1369 << 1 as u64;
    let mut v1371: u32 = v1370 & 18u32;
    temari_payload_write_sized::<8>(ctx, (*s).v881, v1364);
    let mut v1373: u32 = v1363 ^ 3048306438u32;
    let mut v1374: u32 = v1369.wrapping_add(25u32);
    let mut v1375: u32 = v1374.wrapping_sub(v1371);
    let mut v1376: u32 = v1375 & 31u32;
    let mut v1377: u32 = v1376 ^ 25u32;
    let mut v1378: u32 = (v1373 as u64 >> v1377) as u32;
    let mut v1379: u32 = v1378 << 1 as u64;
    let mut v1380: u32 = v1379 & 4220012774u32;
    let mut v1381: u32 = v1378.wrapping_add(2110006387u32);
    let mut v1382: u32 = v1381.wrapping_sub(v1380);
    let mut v1383: u32 = v1382 ^ 2110006387u32;
    let mut v1384: u32 = v1376 ^ 17u32;
    let mut v1385: u32 = (v1383 as u64 >> v1384) as u32;
    let mut v1386: u64 = v1385 as u64;
    temari_payload_write_sized::<8>(ctx, (*s).v793, v1386);
    let mut v1388: u64 = temari_payload_read_sized::<4>(ctx, (*s).v728);
    let mut v1389: u64 = temari_payload_read_sized::<8>(ctx, (*s).v677);
    (*s).v1390 = v1389
        .wrapping_add(18446744071968301753 as u64);
    let mut v1391: u64 = v1388 >> 6 as u64;
    let mut v1392: u64 = v1391 & (1020 as u64);
    let mut v1393: u64 = v1392 ^ (32 as u64);
    let mut v1394: u64 = v1393.wrapping_add((*s).v1390);
    let mut v1395: u64 = temari_payload_read_sized::<4>(ctx, v1394);
    let mut v1396: u32 = v1395 as u32;
    let mut v1397: u64 = temari_payload_read_sized::<4>(ctx, (*s).v669);
    let mut v1398: u32 = v1397 as u32;
    let mut v1399: u32 = (v1398 as u64 >> 16 as u64)
        as u32;
    let mut v1400: u32 = v1399 & 255u32;
    let mut v1401: u32 = v1400 ^ 1744810889u32;
    let mut v1402: u32 = v1400 << 1 as u64;
    let mut v1403: u32 = v1402 ^ 236u32;
    let mut v1404: u32 = v1403.wrapping_add(v1401);
    let mut v1405: u32 = v1404 << 1 as u64;
    let mut v1406: u32 = v1405.wrapping_add(155872792u32);
    let mut v1407: u32 = v1406 & 419466686u32;
    let mut v1408: u64 = temari_payload_read_sized::<4>(ctx, (*s).v870);
    let mut v1409: u32 = v1408 as u32;
    let mut v1410: u32 = (v1409 as u64 >> 24 as u64)
        as u32;
    let mut v1411: u32 = v1410 << 2 as u64;
    let mut v1412: u32 = v1411 ^ 456u32;
    let mut v1413: u64 = v1412 as u64;
    let mut v1414: u64 = (*s).v1176.wrapping_add(v1413);
    let mut v1415: u64 = temari_payload_read_sized::<4>(ctx, v1414);
    let mut v1416: u32 = v1415 as u32;
    let mut v1417: u32 = v1400 ^ 174u32;
    let mut v1418: u32 = v1417 << 1 as u64;
    let mut v1419: u32 = v1418 & 322u32;
    let mut v1420: u32 = v1417.wrapping_add(1198381473u32);
    let mut v1421: u32 = v1420.wrapping_sub(v1419);
    let mut v1422: u32 = v1410 ^ v1416;
    let mut v1423: u32 = v1422 ^ 3925328295u32;
    (*s).v1424 = (if 8 as u64 & 31 as u64
        == 0 as u64
    {
        v1423 as u64
    } else {
        (v1423 as u64)
            << (8 as u64 & 31 as u64)
            | v1423 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1425: u32 = v1421 ^ 776329329u32;
    let mut v1426: u32 = v1425 << 1 as u64;
    let mut v1427: u32 = v1426 & 303041774u32;
    (*s).v1428 = temari_payload_read_sized::<4>(ctx, (*s).v795);
    let mut v1429: u64 = (*s).v1428 << 2 as u64;
    let mut v1430: u64 = v1429 & (1020 as u64);
    let mut v1431: u64 = v1430 ^ (768 as u64);
    let mut v1432: u64 = v1431.wrapping_add((*s).v1390);
    let mut v1433: u64 = temari_payload_read_sized::<4>(ctx, v1432);
    let mut v1434: u32 = v1433 as u32;
    let mut v1435: u32 = v1434 ^ 3870966166u32;
    (*s).v1436 = (if 16 as u64 & 31 as u64
        == 0 as u64
    {
        v1435 as u64
    } else {
        (v1435 as u64)
            << (16 as u64 & 31 as u64)
            | v1435 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v1437: u32 = v1425.wrapping_add(218769015u32);
    let mut v1438: u32 = v1437.wrapping_sub(v1427);
    let mut v1439: u32 = v1404.wrapping_add(611880427u32);
    (*s).v1440 = v1439.wrapping_sub(v1407);
    let mut v1441: u32 = v1438 ^ 1679959849u32;
    let mut v1442: u64 = v1441 as u64;
    let mut v1443: u32 = v1396 ^ 3870966166u32;
    (*s).v1444 = (if 24 as u64 & 31 as u64
        == 0 as u64
    {
        v1443 as u64
    } else {
        (v1443 as u64)
            << (24 as u64 & 31 as u64)
            | v1443 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    (*s).v1445 = v1442 << 2 as u64;
    return 1 as u32;
}

