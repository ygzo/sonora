#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2ef0d8_state};

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
#[inline]
unsafe fn _OSSwapInt16(mut _data: u16) -> u16 {
    return ((_data as i32) << 8 as i32
        | _data as i32 >> 8 as i32) as u16;
}
#[inline]
unsafe fn _OSSwapInt32(mut _data: u32) -> u32 {
    _data = _data.swap_bytes() as u32;
    return _data;
}
#[inline]
unsafe fn _OSSwapInt64(mut _data: u64) -> u64 {
    return _data.swap_bytes();
}
pub(crate) unsafe fn temari_spc_key_setup_2ef0d8_chunk_0(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2ef0d8_state,
) -> u32 {
    (*s).v0 = ((*s).p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *(*s).v0;
    (*s).v2 = ((*s).p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *(*s).v2;
    (*s).v4 = ((*s).p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v5 = *(*s).v4;
    (*s).v6 = ((*s).p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v7 = *(*s).v6;
    (*s).v8 = ((*s).p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *(*s).v8;
    (*s).v10 = ((*s).p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *(*s).v10;
    (*s).v12 = ((*s).p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *(*s).v12;
    (*s).v14 = ((*s).p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *(*s).v14;
    (*s).v16 = ((*s).p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *(*s).v16;
    (*s).v18 = ((*s).p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *(*s).v18;
    let mut v20: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549008 as u64);
    let mut v21: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v22: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550864 as u64);
    let mut v23: u64 = prefix_read_sized::<4>(ctx, v22);
    let mut v24: u64 = v21.wrapping_sub(v23);
    let mut v25: u64 = v24 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v20, v25);
    let mut v27: u64 = (*s)
        .v5
        .wrapping_add(18446744073709546376 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550952 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549384 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550896 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550976 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = (*s)
        .v5
        .wrapping_add(18446744073709546384 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    (*s).v50 = (*s)
        .v5
        .wrapping_add(18446744073709550992 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, (*s).v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550760 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    (*s).v57 = (*s)
        .v5
        .wrapping_add(18446744073709550936 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, (*s).v57);
    let mut v59: u64 = v56.wrapping_sub(v58);
    let mut v60: u64 = v59 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v60);
    let mut v62: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549104 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    (*s).v64 = (*s)
        .v5
        .wrapping_add(18446744073709550968 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, (*s).v64);
    let mut v66: u64 = v63.wrapping_sub(v65);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v67);
    let mut v69: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549264 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    (*s).v71 = (*s)
        .v5
        .wrapping_add(18446744073709551000 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, (*s).v71);
    let mut v73: u64 = v70.wrapping_sub(v72);
    let mut v74: u64 = v73 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v74);
    let mut v76: u64 = (*s)
        .v5
        .wrapping_add(18446744073709545432 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    (*s).v78 = (*s)
        .v5
        .wrapping_add(18446744073709550960 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, (*s).v78);
    let mut v80: u64 = v77.wrapping_sub(v79);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v76, v81);
    let mut v83: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549152 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    (*s).v85 = (*s)
        .v5
        .wrapping_add(18446744073709551024 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, (*s).v85);
    let mut v87: u64 = v84.wrapping_sub(v86);
    let mut v88: u64 = v87 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v83, v88);
    let mut v90: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549136 as u64);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v90);
    (*s).v92 = (*s)
        .v5
        .wrapping_add(18446744073709551080 as u64);
    let mut v93: u64 = prefix_read_sized::<4>(ctx, (*s).v92);
    let mut v94: u64 = v91.wrapping_sub(v93);
    let mut v95: u64 = v94 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v90, v95);
    let mut v97: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549280 as u64);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v97);
    (*s).v99 = (*s)
        .v5
        .wrapping_add(18446744073709551016 as u64);
    let mut v100: u64 = prefix_read_sized::<4>(ctx, (*s).v99);
    let mut v101: u64 = v98.wrapping_sub(v100);
    let mut v102: u64 = v101 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v97, v102);
    let mut v104: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550640 as u64);
    let mut v105: u64 = prefix_read_sized::<8>(ctx, v104);
    (*s).v106 = (*s)
        .v5
        .wrapping_add(18446744073709551056 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, (*s).v106);
    let mut v108: u64 = v105.wrapping_sub(v107);
    let mut v109: u64 = v108 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v104, v109);
    let mut v111: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549056 as u64);
    let mut v112: u64 = prefix_read_sized::<8>(ctx, v111);
    (*s).v113 = (*s)
        .v5
        .wrapping_add(18446744073709551088 as u64);
    let mut v114: u64 = prefix_read_sized::<4>(ctx, (*s).v113);
    let mut v115: u64 = v112.wrapping_sub(v114);
    let mut v116: u64 = v115 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v111, v116);
    let mut v118: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549072 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    (*s).v120 = (*s)
        .v5
        .wrapping_add(18446744073709551208 as u64);
    let mut v121: u64 = prefix_read_sized::<4>(ctx, (*s).v120);
    let mut v122: u64 = v119.wrapping_sub(v121);
    let mut v123: u64 = v122 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v118, v123);
    let mut v125: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549080 as u64);
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v125);
    (*s).v127 = (*s)
        .v5
        .wrapping_add(18446744073709551184 as u64);
    let mut v128: u64 = prefix_read_sized::<4>(ctx, (*s).v127);
    let mut v129: u64 = v126.wrapping_sub(v128);
    let mut v130: u64 = v129 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v125, v130);
    let mut v132: u64 = (*s)
        .v5
        .wrapping_add(18446744073709541416 as u64);
    let mut v133: u64 = prefix_read_sized::<8>(ctx, v132);
    (*s).v134 = (*s)
        .v5
        .wrapping_add(18446744073709551064 as u64);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, (*s).v134);
    let mut v136: u64 = v133.wrapping_sub(v135);
    let mut v137: u64 = v136 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v132, v137);
    let mut v139: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549312 as u64);
    let mut v140: u64 = prefix_read_sized::<8>(ctx, v139);
    (*s).v141 = (*s)
        .v5
        .wrapping_add(18446744073709551104 as u64);
    let mut v142: u64 = prefix_read_sized::<4>(ctx, (*s).v141);
    let mut v143: u64 = v140.wrapping_sub(v142);
    let mut v144: u64 = v143 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v139, v144);
    let mut v146: u64 = (*s)
        .v5
        .wrapping_add(18446744073709550928 as u64);
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v146);
    (*s).v148 = (*s)
        .v5
        .wrapping_add(18446744073709551048 as u64);
    let mut v149: u64 = prefix_read_sized::<4>(ctx, (*s).v148);
    let mut v150: u64 = v147.wrapping_sub(v149);
    let mut v151: u64 = v150 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v146, v151);
    let mut v153: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544200 as u64);
    let mut v154: u64 = prefix_read_sized::<8>(ctx, v153);
    (*s).v155 = (*s)
        .v5
        .wrapping_add(18446744073709551040 as u64);
    let mut v156: u64 = prefix_read_sized::<4>(ctx, (*s).v155);
    let mut v157: u64 = v154.wrapping_sub(v156);
    let mut v158: u64 = v157 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v153, v158);
    let mut v160: u64 = (*s)
        .v5
        .wrapping_add(18446744073709548784 as u64);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v160);
    (*s).v162 = (*s)
        .v5
        .wrapping_add(18446744073709551176 as u64);
    let mut v163: u64 = prefix_read_sized::<4>(ctx, (*s).v162);
    let mut v164: u64 = v161.wrapping_sub(v163);
    let mut v165: u64 = v164 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v160, v165);
    let mut v167: u64 = (*s)
        .v5
        .wrapping_add(18446744073709549344 as u64);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v167);
    (*s).v169 = (*s)
        .v5
        .wrapping_add(18446744073709551168 as u64);
    let mut v170: u64 = prefix_read_sized::<4>(ctx, (*s).v169);
    let mut v171: u64 = v168.wrapping_sub(v170);
    let mut v172: u64 = v171 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v167, v172);
    let mut v174: u64 = (*s)
        .v5
        .wrapping_add(18446744073709541464 as u64);
    let mut v175: u64 = prefix_read_sized::<8>(ctx, v174);
    (*s).v176 = (*s)
        .v5
        .wrapping_add(18446744073709550576 as u64);
    let mut v177: u64 = prefix_read_sized::<4>(ctx, (*s).v176);
    let mut v178: u64 = v175.wrapping_sub(v177);
    let mut v179: u64 = v178 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v174, v179);
    let mut v181: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544208 as u64);
    let mut v182: u64 = prefix_read_sized::<8>(ctx, v181);
    (*s).v183 = (*s)
        .v5
        .wrapping_add(18446744073709551232 as u64);
    let mut v184: u64 = prefix_read_sized::<4>(ctx, (*s).v183);
    let mut v185: u64 = v182.wrapping_sub(v184);
    let mut v186: u64 = v185 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v181, v186);
    let mut v188: u64 = (*s)
        .v5
        .wrapping_add(18446744073709544328 as u64);
    let mut v189: u64 = prefix_read_sized::<8>(ctx, v188);
    (*s).v190 = (*s)
        .v5
        .wrapping_add(18446744073709551200 as u64);
    let mut v191: u64 = prefix_read_sized::<4>(ctx, (*s).v190);
    let mut v192: u64 = v189.wrapping_sub(v191);
    let mut v193: u64 = v192 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v188, v193);
    let mut v195: u32 = v11 as u32;
    let mut v196: u32 = v195 ^ 50u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 312u32;
    let mut v199: u32 = v196.wrapping_sub(v198);
    let mut v200: u32 = v15 as u32;
    let mut v201: u32 = v200 ^ 50u32;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 206u32;
    let mut v204: u32 = v201.wrapping_sub(v203);
    let mut v205: u32 = v199 << 16 as u64;
    let mut v206: u32 = v205.wrapping_add(4221304832u32);
    let mut v207: u32 = v206 ^ 4221304832u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 4082499584u32;
    let mut v210: u32 = v207.wrapping_add(2041252012u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u32 = v204 << 8 as u64;
    let mut v213: u32 = v212.wrapping_add(3534972672u32);
    let mut v214: u32 = v213 ^ 3534972672u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 1016615936u32;
    let mut v217: u32 = v214.wrapping_add(508308083u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u32 = v211 ^ 2041252012u32;
    let mut v220: u32 = v218 ^ 508308083u32;
    let mut v221: u32 = v220 | v219;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 1001123568u32;
    let mut v224: u32 = v221.wrapping_add(500561784u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    (*s).v226 = (*s)
        .v5
        .wrapping_add(18446744073709551224 as u64);
    let mut v227: u64 = prefix_read_sized::<8>(ctx, (*s).v226);
    let mut v228: u32 = v227 as u32;
    let mut v229: u32 = v228 ^ 50u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 232u32;
    let mut v232: u32 = v229.wrapping_add(791074164u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u32 = v225 ^ 500561784u32;
    let mut v235: u32 = v233 ^ 791074164u32;
    let mut v236: u32 = v235 | v234;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 3920110u32;
    let mut v239: u32 = v236.wrapping_sub(v238);
    let mut v240: u32 = v239 << 8 as u64;
    let mut v241: u32 = v240.wrapping_add(501774080u32);
    let mut v242: u32 = v241 ^ 501774080u32;
    let mut v243: u32 = v242 << 1 as u64;
    let mut v244: u32 = v243 & 4094557696u32;
    let mut v245: u32 = v242.wrapping_add(2047279083u32);
    let mut v246: u32 = v245.wrapping_sub(v244);
    (*s).v247 = (*s)
        .v5
        .wrapping_add(18446744073709551272 as u64);
    let mut v248: u64 = prefix_read_sized::<8>(ctx, (*s).v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249 ^ 50u32;
    let mut v251: u32 = v250 << 1 as u64;
    let mut v252: u32 = v251 & 148u32;
    let mut v253: u32 = v250.wrapping_add(740410442u32);
    let mut v254: u32 = v253.wrapping_sub(v252);
    let mut v255: u32 = v246 ^ 2047279083u32;
    let mut v256: u32 = v254 ^ 740410442u32;
    let mut v257: u32 = v255 | v256;
    let mut v258: u64 = v257 as u64;
    (*s).v259 = (*s)
        .v5
        .wrapping_add(18446744073709549432 as u64);
    prefix_write_sized::<8>(ctx, (*s).v259, v258);
    (*s).v261 = (*s)
        .v5
        .wrapping_add(18446744073709551072 as u64);
    let mut v262: u64 = prefix_read_sized::<8>(ctx, (*s).v261);
    let mut v263: u32 = v9 as u32;
    let mut v264: u32 = v263 ^ 50u32;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 212u32;
    let mut v267: u32 = v264.wrapping_sub(v266);
    let mut v268: u32 = v267.wrapping_add(890879850u32);
    let mut v269: u32 = v268 ^ 2u32;
    let mut v270: u64 = v269 as u64;
    let mut v271: u32 = v268 ^ 890879848u32;
    let mut v272: u32 = v17 as u32;
    let mut v273: u32 = v272 ^ 50u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 16777204u32;
    let mut v276: u32 = v273.wrapping_sub(v275);
    let mut v277: u32 = v276 << 8 as u64;
    let mut v278: u32 = v277.wrapping_add(992541184u32);
    let mut v279: u32 = v278 ^ 992541184u32;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 3155851776u32;
    let mut v282: u32 = v279.wrapping_add(1577925966u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    let mut v284: u32 = v283 ^ 1577925966u32;
    let mut v285: u32 = v262 as u32;
    let mut v286: u32 = v285 ^ 50u32;
    let mut v287: u32 = v286 << 1 as u64;
    let mut v288: u32 = v287 & 60u32;
    let mut v289: u32 = v286.wrapping_sub(v288);
    let mut v290: u32 = v289 << 16 as u64;
    let mut v291: u32 = v290.wrapping_add(35520512u32);
    let mut v292: u32 = v291 ^ 35520512u32;
    let mut v293: u32 = v292 << 1 as u64;
    let mut v294: u32 = v293 & 2778857472u32;
    let mut v295: u32 = v292.wrapping_add(1389482251u32);
    let mut v296: u32 = v295.wrapping_sub(v294);
    let mut v297: u32 = v296 ^ 1389482251u32;
    let mut v298: u32 = v297 | v284;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 1717054986u32;
    let mut v301: u32 = v298.wrapping_add(858527493u32);
    let mut v302: u32 = v301.wrapping_sub(v300);
    let mut v303: u32 = v302 ^ 858527492u32;
    let mut v304: u32 = v303 | v271;
    let mut v305: u64 = v304 as u64;
    (*s).v306 = ((*s).p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v307 = ((*s).p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v308 = ((*s).p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v309 = ((*s).p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v310 = ((*s).p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v311 = ((*s).p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v312 = ((*s).p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v313: u64 = v270 << 62 as u64;
    let mut v314: u64 = v305 << 30 as u64;
    let mut v315: u64 = v314 | v313;
    let mut v316: u64 = v315 >> 32 as u64;
    let mut v317: u32 = v316 as u32;
    let mut v318: u32 = (if 2 as u64
        & 31 as u64 == 0 as u64
    {
        v317 as u64
    } else {
        (v317 as u64)
            << (2 as u64 & 31 as u64)
            | v317 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        2 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v319: u32 = v318 << 8 as u64;
    let mut v320: u32 = v318 << 9 as u64;
    let mut v321: u32 = v320 & 85121024u32;
    let mut v322: u32 = v319.wrapping_add(42560538u32);
    let mut v323: u32 = v322.wrapping_sub(v321);
    (*s).v324 = (*s)
        .v5
        .wrapping_add(18446744073709551192 as u64);
    let mut v325: u64 = prefix_read_sized::<8>(ctx, (*s).v324);
    let mut v326: u32 = v325 as u32;
    let mut v327: u32 = v326 ^ 50u32;
    let mut v328: u32 = v327 << 1 as u64;
    let mut v329: u32 = v328 & 140u32;
    let mut v330: u32 = v327.wrapping_add(193612102u32);
    let mut v331: u32 = v330.wrapping_sub(v329);
    let mut v332: u32 = v323 ^ 42560538u32;
    let mut v333: u32 = v331 ^ 193612102u32;
    let mut v334: u32 = v332 | v333;
    let mut v335: u64 = v334 as u64;
    (*s).v336 = (*s)
        .v5
        .wrapping_add(18446744073709548744 as u64);
    prefix_write_sized::<8>(ctx, (*s).v336, v335);
    let mut v338: u64 = v3 ^ (50 as u64);
    let mut v339: u64 = v3 << 1 as u64;
    let mut v340: u64 = v339 & (274 as u64);
    let mut v341: u64 = v338.wrapping_sub(v340);
    let mut v342: u32 = v341 as u32;
    let mut v343: u32 = v342 << 8 as u64;
    let mut v344: u32 = v1 as u32;
    let mut v345: u32 = v344 ^ 50u32;
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346 & 6u32;
    let mut v348: u32 = v345.wrapping_sub(v347);
    let mut v349: u32 = v348 << 16 as u64;
    let mut v350: u32 = v349.wrapping_add(3892510720u32);
    let mut v351: u32 = v350 ^ 3892510720u32;
    let mut v352: u32 = v351.wrapping_add(1979750682u32);
    let mut v353: u32 = v343.wrapping_add(1557039360u32);
    let mut v354: u32 = v353 ^ 1557039360u32;
    let mut v355: u32 = v354 << 1 as u64;
    let mut v356: u32 = v355 & 3009945088u32;
    let mut v357: u32 = v354.wrapping_add(1504972687u32);
    let mut v358: u32 = v357.wrapping_sub(v356);
    let mut v359: u32 = v352 ^ 1979750682u32;
    let mut v360: u32 = v358 ^ 1504972687u32;
    let mut v361: u32 = v360 | v359;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 327218072u32;
    let mut v364: u32 = v361.wrapping_add(163609036u32);
    let mut v365: u32 = v364.wrapping_sub(v363);
    let mut v366: u32 = v19 as u32;
    let mut v367: u32 = v366 ^ 50u32;
    let mut v368: u32 = v367 << 1 as u64;
    let mut v369: u32 = v368 & 4294967220u32;
    let mut v370: u32 = v367.wrapping_add(1533032410u32);
    let mut v371: u32 = v370.wrapping_sub(v369);
    let mut v372: u32 = v365 ^ 163609036u32;
    let mut v373: u32 = v371 ^ 1533032410u32;
    let mut v374: u32 = v372 | v373;
    let mut v375: u32 = v374 << 1 as u64;
    let mut v376: u32 = v375 & 16266852u32;
    let mut v377: u32 = v374.wrapping_sub(v376);
    let mut v378: u32 = v377 << 8 as u64;
    let mut v379: u32 = v378.wrapping_add(2082157056u32);
    let mut v380: u32 = v379 ^ 2082157056u32;
    let mut v381: u32 = v380 << 1 as u64;
    let mut v382: u32 = v381 & 3682014208u32;
    let mut v383: u32 = v380.wrapping_add(1841007225u32);
    let mut v384: u32 = v383.wrapping_sub(v382);
    let mut v385: u32 = v13 as u32;
    let mut v386: u32 = v385 ^ 50u32;
    let mut v387: u32 = v386 << 1 as u64;
    let mut v388: u32 = v387 & 4294967266u32;
    let mut v389: u32 = v386.wrapping_add(192608753u32);
    let mut v390: u32 = v389.wrapping_sub(v388);
    let mut v391: u32 = v384 ^ 1841007225u32;
    let mut v392: u32 = v390 ^ 192608753u32;
    let mut v393: u32 = v391 | v392;
    let mut v394: u64 = v393 as u64;
    (*s).v395 = (*s)
        .v5
        .wrapping_add(18446744073709549240 as u64);
    prefix_write_sized::<8>(ctx, (*s).v395, v394);
    let mut v397: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551512 as u64);
    let mut v398: u64 = prefix_read_sized::<8>(ctx, v397);
    let mut v399: u64 = v398
        .wrapping_add(3983 as u64);
    let mut v400: u64 = prefix_read_sized::<1>(ctx, v399);
    let mut v401: u32 = v400 as u32;
    let mut v402: u32 = v401 & 255u32;
    let mut v403: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551008 as u64);
    let mut v404: u64 = prefix_read_sized::<8>(ctx, v403);
    let mut v405: u64 = v404
        .wrapping_add(2314 as u64);
    let mut v406: u64 = prefix_read_sized::<1>(ctx, v405);
    let mut v407: u32 = v406 as u32;
    let mut v408: u32 = v407 & 255u32;
    let mut v409: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551552 as u64);
    (*s).v410 = prefix_read_sized::<8>(ctx, v409);
    let mut v411: u64 = (*s)
        .v410
        .wrapping_add(615 as u64);
    let mut v412: u64 = prefix_read_sized::<1>(ctx, v411);
    let mut v413: u32 = v412 as u32;
    let mut v414: u32 = v413 & 255u32;
    let mut v415: u32 = v414 ^ 50u32;
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 458u32;
    let mut v418: u32 = v415.wrapping_sub(v417);
    let mut v419: u32 = v418 << 16 as u64;
    let mut v420: u32 = v408 ^ 50u32;
    let mut v421: u32 = v420 << 1 as u64;
    let mut v422: u32 = v421 & 380u32;
    let mut v423: u32 = v420.wrapping_sub(v422);
    let mut v424: u32 = v423 << 8 as u64;
    let mut v425: u32 = v419.wrapping_add(266665984u32);
    let mut v426: u32 = v425 ^ 266665984u32;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 190971904u32;
    let mut v429: u32 = v426.wrapping_add(95503540u32);
    let mut v430: u32 = v429.wrapping_sub(v428);
    let mut v431: u32 = v424.wrapping_add(1768930816u32);
    let mut v432: u32 = v431 ^ 1768930816u32;
    let mut v433: u32 = v432 << 1 as u64;
    let mut v434: u32 = v433 & 1315554816u32;
    let mut v435: u32 = v432.wrapping_add(657777586u32);
    let mut v436: u32 = v435.wrapping_sub(v434);
    let mut v437: u32 = v430 ^ 95503540u32;
    let mut v438: u32 = v436 ^ 657777586u32;
    let mut v439: u32 = v437 | v438;
    let mut v440: u32 = v439 << 1 as u64;
    let mut v441: u32 = v440 & 3801654930u32;
    let mut v442: u32 = v439.wrapping_add(1900827465u32);
    let mut v443: u32 = v442.wrapping_sub(v441);
    let mut v444: u32 = v402 ^ 50u32;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 = v445 & 352u32;
    let mut v447: u32 = v444.wrapping_add(350357424u32);
    let mut v448: u32 = v447.wrapping_sub(v446);
    let mut v449: u32 = v443 ^ 1900827465u32;
    let mut v450: u32 = v448 ^ 350357424u32;
    let mut v451: u32 = v449 | v450;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 10948246u32;
    let mut v454: u32 = v451.wrapping_sub(v453);
    let mut v455: u32 = v454 << 8 as u64;
    let mut v456: u64 = v398
        .wrapping_add(3338 as u64);
    let mut v457: u64 = prefix_read_sized::<1>(ctx, v456);
    let mut v458: u32 = v457 as u32;
    let mut v459: u32 = v458 & 255u32;
    let mut v460: u32 = v455.wrapping_add(1401375488u32);
    let mut v461: u32 = v460 ^ 1401375488u32;
    let mut v462: u32 = v461 << 1 as u64;
    let mut v463: u32 = v462 & 1967196672u32;
    let mut v464: u32 = v461.wrapping_add(983598566u32);
    let mut v465: u32 = v464.wrapping_sub(v463);
    let mut v466: u32 = v459 ^ 50u32;
    let mut v467: u32 = v466 << 1 as u64;
    let mut v468: u32 = v467 & 286u32;
    let mut v469: u32 = v466.wrapping_add(1096162191u32);
    let mut v470: u32 = v469.wrapping_sub(v468);
    let mut v471: u32 = v465 ^ 983598566u32;
    let mut v472: u32 = v470 ^ 1096162191u32;
    let mut v473: u32 = v471 | v472;
    let mut v474: u64 = v473 as u64;
    (*s).v475 = (*s)
        .v5
        .wrapping_add(18446744073709548672 as u64);
    prefix_write_sized::<8>(ctx, (*s).v475, v474);
    (*s).v477 = (*s)
        .v5
        .wrapping_add(18446744073709551440 as u64);
    let mut v478: u64 = prefix_read_sized::<8>(ctx, (*s).v477);
    let mut v479: u64 = v478
        .wrapping_add(1419 as u64);
    let mut v480: u64 = prefix_read_sized::<1>(ctx, v479);
    let mut v481: u32 = v480 as u32;
    let mut v482: u32 = v481 & 255u32;
    (*s).v483 = (*s)
        .v5
        .wrapping_add(18446744073709551544 as u64);
    let mut v484: u64 = prefix_read_sized::<8>(ctx, (*s).v483);
    let mut v485: u64 = v484
        .wrapping_add(61 as u64);
    let mut v486: u64 = prefix_read_sized::<1>(ctx, v485);
    let mut v487: u32 = v486 as u32;
    let mut v488: u32 = v487 & 255u32;
    let mut v489: u64 = (*s)
        .v410
        .wrapping_add(3763 as u64);
    let mut v490: u64 = prefix_read_sized::<1>(ctx, v489);
    let mut v491: u32 = v490 as u32;
    let mut v492: u32 = v491 & 255u32;
    let mut v493: u64 = v398
        .wrapping_add(4203 as u64);
    let mut v494: u64 = prefix_read_sized::<1>(ctx, v493);
    let mut v495: u32 = v494 as u32;
    let mut v496: u32 = v495 & 255u32;
    let mut v497: u32 = v496 ^ 50u32;
    let mut v498: u32 = v497 << 1 as u64;
    let mut v499: u32 = v498 & 184u32;
    let mut v500: u32 = v497.wrapping_sub(v499);
    let mut v501: u32 = v500 << 16 as u64;
    let mut v502: u32 = v488 ^ 50u32;
    let mut v503: u32 = v502 << 1 as u64;
    let mut v504: u32 = v503 & 324u32;
    let mut v505: u32 = v502.wrapping_sub(v504);
    let mut v506: u32 = v505 << 8 as u64;
    let mut v507: u32 = v501.wrapping_add(3948675072u32);
    let mut v508: u32 = v507 ^ 3948675072u32;
    let mut v509: u32 = v508.wrapping_add(1040220689u32);
    let mut v510: u32 = v506.wrapping_add(1730847232u32);
    let mut v511: u32 = v510 ^ 1730847232u32;
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 1554581504u32;
    let mut v514: u32 = v511.wrapping_add(1851032681u32);
    let mut v515: u32 = v514.wrapping_sub(v513);
    let mut v516: u32 = v509 ^ 1040220689u32;
    let mut v517: u32 = v515 ^ 1851032681u32;
    let mut v518: u32 = v517 | v516;
    let mut v519: u32 = v518 << 1 as u64;
    let mut v520: u32 = v519 & 771936132u32;
    let mut v521: u32 = v518.wrapping_add(385968066u32);
    let mut v522: u32 = v521.wrapping_sub(v520);
    let mut v523: u32 = v482 ^ 50u32;
    let mut v524: u32 = v523 << 1 as u64;
    let mut v525: u32 = v524 & 478u32;
    let mut v526: u32 = v523.wrapping_add(1304275183u32);
    let mut v527: u32 = v526.wrapping_sub(v525);
    let mut v528: u32 = v522 ^ 385968066u32;
    let mut v529: u32 = v527 ^ 1304275183u32;
    let mut v530: u32 = v528 | v529;
    let mut v531: u32 = v530 << 1 as u64;
    let mut v532: u32 = v531 & 14230876u32;
    let mut v533: u32 = v530.wrapping_sub(v532);
    let mut v534: u32 = v533 << 8 as u64;
    let mut v535: u32 = v534.wrapping_add(3969035776u32);
    let mut v536: u32 = v535 ^ 3969035776u32;
    let mut v537: u32 = v536 << 1 as u64;
    let mut v538: u32 = v537 & 788166656u32;
    let mut v539: u32 = v536.wrapping_add(394083572u32);
    let mut v540: u32 = v539.wrapping_sub(v538);
    let mut v541: u64 = v540 as u64;
    (*s).v542 = (*s)
        .v5
        .wrapping_add(18446744073709550848 as u64);
    prefix_write_sized::<8>(ctx, (*s).v542, v541);
    let mut v544: u32 = v492 ^ 50u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 444u32;
    let mut v547: u32 = v544.wrapping_add(811923934u32);
    let mut v548: u32 = v547.wrapping_sub(v546);
    let mut v549: u64 = v548 as u64;
    prefix_write_sized::<4>(ctx, (*s).v324, v549);
    let mut v551: u64 = (*s)
        .v410
        .wrapping_add(6122 as u64);
    let mut v552: u64 = prefix_read_sized::<1>(ctx, v551);
    let mut v553: u32 = v552 as u32;
    let mut v554: u32 = v553 & 255u32;
    (*s).v555 = (*s)
        .v5
        .wrapping_add(18446744073709551280 as u64);
    let mut v556: u64 = prefix_read_sized::<8>(ctx, (*s).v555);
    let mut v557: u64 = v556
        .wrapping_add(5849 as u64);
    let mut v558: u64 = prefix_read_sized::<1>(ctx, v557);
    let mut v559: u32 = v558 as u32;
    let mut v560: u32 = v559 & 255u32;
    let mut v561: u32 = v560 ^ 50u32;
    let mut v562: u32 = v561 << 1 as u64;
    let mut v563: u32 = v562 & 150u32;
    let mut v564: u32 = v561.wrapping_sub(v563);
    let mut v565: u32 = v564 << 16 as u64;
    let mut v566: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551536 as u64);
    let mut v567: u64 = prefix_read_sized::<8>(ctx, v566);
    let mut v568: u64 = v567
        .wrapping_add(2625 as u64);
    let mut v569: u64 = prefix_read_sized::<1>(ctx, v568);
    let mut v570: u32 = v569 as u32;
    let mut v571: u32 = v570 & 255u32;
    let mut v572: u64 = (*s)
        .v410
        .wrapping_add(1768 as u64);
    let mut v573: u64 = prefix_read_sized::<1>(ctx, v572);
    let mut v574: u64 = v573 & (255 as u64);
    let mut v575: u32 = v571 ^ 50u32;
    let mut v576: u32 = v575 << 1 as u64;
    let mut v577: u32 = v576 & 452u32;
    let mut v578: u32 = v575.wrapping_sub(v577);
    let mut v579: u32 = v578 << 8 as u64;
    let mut v580: u32 = v565.wrapping_add(2756378624u32);
    let mut v581: u32 = v580 ^ 2756378624u32;
    let mut v582: u32 = v581 << 1 as u64;
    let mut v583: u32 = v582 & 1493827584u32;
    let mut v584: u32 = v581.wrapping_add(746916837u32);
    let mut v585: u32 = v584.wrapping_sub(v583);
    let mut v586: u32 = v579.wrapping_add(168616448u32);
    let mut v587: u32 = v586 ^ 168616448u32;
    let mut v588: u32 = v587 << 1 as u64;
    let mut v589: u32 = v588 & 2011321856u32;
    let mut v590: u32 = v587.wrapping_add(1005661173u32);
    let mut v591: u32 = v590.wrapping_sub(v589);
    let mut v592: u32 = v585 ^ 746916837u32;
    let mut v593: u32 = v591 ^ 1005661173u32;
    let mut v594: u32 = v593 | v592;
    let mut v595: u32 = v594 << 1 as u64;
    let mut v596: u32 = v595 & 1914444168u32;
    let mut v597: u32 = v594.wrapping_add(2030963908u32);
    let mut v598: u32 = v597.wrapping_sub(v596);
    let mut v599: u32 = v554 ^ 50u32;
    let mut v600: u32 = v599 << 1 as u64;
    let mut v601: u32 = v600 & 142u32;
    let mut v602: u32 = v599.wrapping_add(1740081991u32);
    let mut v603: u32 = v602.wrapping_sub(v601);
    let mut v604: u32 = v598 ^ 2030963908u32;
    let mut v605: u32 = v603 ^ 1740081991u32;
    let mut v606: u32 = v604 | v605;
    let mut v607: u32 = v606 << 1 as u64;
    let mut v608: u32 = v607 & 1778864u32;
    let mut v609: u32 = v606.wrapping_sub(v608);
    let mut v610: u32 = v609 << 8 as u64;
    (*s).v611 = (*s)
        .v5
        .wrapping_add(18446744073709551528 as u64);
    let mut v612: u64 = prefix_read_sized::<8>(ctx, (*s).v611);
    let mut v613: u64 = v612
        .wrapping_add(5098 as u64);
    let mut v614: u64 = prefix_read_sized::<1>(ctx, v613);
    let mut v615: u32 = v614 as u32;
    let mut v616: u32 = v615 & 255u32;
    let mut v617: u32 = v610.wrapping_add(2375178240u32);
    let mut v618: u32 = v617 ^ 2375178240u32;
    let mut v619: u32 = v618 << 1 as u64;
    let mut v620: u32 = v619 & 4165817344u32;
    let mut v621: u32 = v618.wrapping_add(2082908777u32);
    let mut v622: u32 = v621.wrapping_sub(v620);
    let mut v623: u64 = v574 ^ (50 as u64);
    let mut v624: u64 = v623 << 1 as u64;
    let mut v625: u64 = v624 & (342 as u64);
    let mut v626: u64 = v623.wrapping_sub(v625);
    let mut v627: u32 = v626 as u32;
    let mut v628: u32 = v627.wrapping_add(289559723u32);
    let mut v629: u32 = v622 ^ 2082908777u32;
    let mut v630: u32 = v628 ^ 289559723u32;
    let mut v631: u32 = v629 | v630;
    let mut v632: u64 = v631 as u64;
    (*s).v633 = (*s)
        .v5
        .wrapping_add(18446744073709547104 as u64);
    prefix_write_sized::<8>(ctx, (*s).v633, v632);
    let mut v635: u64 = (*s)
        .v410
        .wrapping_add(812 as u64);
    let mut v636: u64 = prefix_read_sized::<1>(ctx, v635);
    let mut v637: u32 = v636 as u32;
    let mut v638: u32 = v637 & 255u32;
    let mut v639: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551472 as u64);
    (*s).v640 = prefix_read_sized::<8>(ctx, v639);
    let mut v641: u64 = (*s)
        .v640
        .wrapping_add(1123 as u64);
    let mut v642: u64 = prefix_read_sized::<1>(ctx, v641);
    let mut v643: u32 = v642 as u32;
    let mut v644: u32 = v643 & 255u32;
    let mut v645: u32 = v638 ^ 50u32;
    let mut v646: u32 = v645 << 1 as u64;
    let mut v647: u32 = v646 & 102u32;
    let mut v648: u32 = v645.wrapping_sub(v647);
    let mut v649: u32 = v648 << 16 as u64;
    let mut v650: u32 = v644 ^ 50u32;
    let mut v651: u32 = v650 << 1 as u64;
    let mut v652: u32 = v651 & 204u32;
    let mut v653: u32 = v650.wrapping_sub(v652);
    let mut v654: u32 = v653 << 8 as u64;
    let mut v655: u32 = v649.wrapping_add(1144193024u32);
    let mut v656: u32 = v655 ^ 1144193024u32;
    let mut v657: u32 = v656 << 1 as u64;
    let mut v658: u32 = v657 & 1236402176u32;
    let mut v659: u32 = v656.wrapping_add(1691979278u32);
    let mut v660: u32 = v659.wrapping_sub(v658);
    let mut v661: u32 = v654.wrapping_add(1351902720u32);
    let mut v662: u32 = v661 ^ 1351902720u32;
    let mut v663: u32 = v662 << 1 as u64;
    let mut v664: u32 = v663 & 645908480u32;
    let mut v665: u32 = v662.wrapping_add(1396696252u32);
    let mut v666: u32 = v665.wrapping_sub(v664);
    (*s).v667 = (*s)
        .v5
        .wrapping_add(18446744073709551416 as u64);
    let mut v668: u64 = prefix_read_sized::<8>(ctx, (*s).v667);
    let mut v669: u64 = v668
        .wrapping_add(1836 as u64);
    let mut v670: u64 = prefix_read_sized::<1>(ctx, v669);
    let mut v671: u32 = v670 as u32;
    let mut v672: u32 = v671 & 255u32;
    let mut v673: u32 = v660 ^ 1691979278u32;
    let mut v674: u32 = v666 ^ 1396696252u32;
    let mut v675: u32 = v674 | v673;
    let mut v676: u32 = v675 << 1 as u64;
    let mut v677: u32 = v676 & 2128367784u32;
    let mut v678: u32 = v675.wrapping_add(2137925716u32);
    let mut v679: u32 = v678.wrapping_sub(v677);
    let mut v680: u32 = v672 ^ 50u32;
    let mut v681: u32 = v680 << 1 as u64;
    let mut v682: u32 = v681 & 262u32;
    let mut v683: u32 = v680.wrapping_add(1763611523u32);
    let mut v684: u32 = v683.wrapping_sub(v682);
    let mut v685: u32 = v679 ^ 2137925716u32;
    let mut v686: u32 = v684 ^ 1763611523u32;
    let mut v687: u32 = v685 | v686;
    let mut v688: u32 = v687 << 1 as u64;
    let mut v689: u32 = v688 & 10958252u32;
    let mut v690: u32 = v687.wrapping_sub(v689);
    let mut v691: u32 = v690 << 8 as u64;
    let mut v692: u32 = v691.wrapping_add(1402656256u32);
    let mut v693: u32 = v692 ^ 1402656256u32;
    let mut v694: u32 = v693 << 1 as u64;
    let mut v695: u32 = v694 & 1940365312u32;
    let mut v696: u32 = v693.wrapping_add(970182911u32);
    let mut v697: u32 = v696.wrapping_sub(v695);
    let mut v698: u64 = v697 as u64;
    (*s).v699 = (*s)
        .v5
        .wrapping_add(18446744073709550736 as u64);
    prefix_write_sized::<8>(ctx, (*s).v699, v698);
    let mut v701: u32 = v616 ^ 50u32;
    let mut v702: u32 = v701 << 1 as u64;
    let mut v703: u32 = v702 & 78u32;
    let mut v704: u32 = v701.wrapping_add(380884775u32);
    let mut v705: u32 = v704.wrapping_sub(v703);
    let mut v706: u64 = v705 as u64;
    prefix_write_sized::<4>(ctx, (*s).v261, v706);
    let mut v708: u64 = v398
        .wrapping_add(5667 as u64);
    let mut v709: u64 = prefix_read_sized::<1>(ctx, v708);
    let mut v710: u64 = v709 & (255 as u64);
    let mut v711: u64 = v710 ^ (50 as u64);
    let mut v712: u64 = v711 << 1 as u64;
    let mut v713: u64 = v712 & (12 as u64);
    let mut v714: u64 = v711.wrapping_sub(v713);
    let mut v715: u32 = v714 as u32;
    (*s).v716 = v715.wrapping_add(1220225542u32);
    let mut v717: u64 = v398
        .wrapping_add(539 as u64);
    let mut v718: u64 = prefix_read_sized::<1>(ctx, v717);
    let mut v719: u32 = v718 as u32;
    let mut v720: u32 = v719 & 255u32;
    let mut v721: u32 = v720 ^ 50u32;
    let mut v722: u32 = v721 << 1 as u64;
    let mut v723: u32 = v722 & 426u32;
    let mut v724: u32 = v721.wrapping_sub(v723);
    let mut v725: u32 = (((*s).v716 as u64) << 16 as u64)
        as u32;
    let mut v726: u32 = v725 ^ 705036288u32;
    let mut v727: u32 = v726 << 1 as u64;
    let mut v728: u32 = v727 & 230031360u32;
    let mut v729: u32 = v726.wrapping_add(115030618u32);
    let mut v730: u32 = v729.wrapping_sub(v728);
    let mut v731: u32 = v724 << 8 as u64;
    let mut v732: u32 = v731.wrapping_add(2974602496u32);
    let mut v733: u32 = v732 ^ 2974602496u32;
    let mut v734: u32 = v733 << 1 as u64;
    let mut v735: u32 = v734 & 172901888u32;
    let mut v736: u32 = v733.wrapping_add(1160192859u32);
    let mut v737: u32 = v736.wrapping_sub(v735);
    let mut v738: u32 = v730 ^ 115030618u32;
    let mut v739: u32 = v737 ^ 1160192859u32;
    let mut v740: u32 = v739 | v738;
    let mut v741: u32 = v740 << 1 as u64;
    let mut v742: u32 = v741 & 345231814u32;
    let mut v743: u32 = v740.wrapping_add(172615907u32);
    let mut v744: u32 = v743.wrapping_sub(v742);
    let mut v745: u64 = (*s)
        .v410
        .wrapping_add(1654 as u64);
    let mut v746: u64 = prefix_read_sized::<1>(ctx, v745);
    let mut v747: u32 = v746 as u32;
    let mut v748: u32 = v747 & 255u32;
    let mut v749: u32 = v748 ^ 50u32;
    let mut v750: u32 = v749 << 1 as u64;
    let mut v751: u32 = v750 & 34u32;
    let mut v752: u32 = v749.wrapping_add(1146804241u32);
    let mut v753: u32 = v752.wrapping_sub(v751);
    let mut v754: u32 = v744 ^ 172615907u32;
    let mut v755: u32 = v753 ^ 1146804241u32;
    let mut v756: u32 = v754 | v755;
    let mut v757: u32 = v756 << 1 as u64;
    let mut v758: u32 = v757 & 15098622u32;
    let mut v759: u32 = v756.wrapping_sub(v758);
    let mut v760: u32 = v759 << 8 as u64;
    let mut v761: u32 = v760.wrapping_add(4080107264u32);
    let mut v762: u32 = v761 ^ 4080107264u32;
    let mut v763: u32 = v762 << 1 as u64;
    let mut v764: u32 = v763 & 2608869376u32;
    let mut v765: u32 = v762.wrapping_add(1304434778u32);
    let mut v766: u32 = v765.wrapping_sub(v764);
    let mut v767: u64 = (*s)
        .v640
        .wrapping_add(4643 as u64);
    let mut v768: u64 = prefix_read_sized::<1>(ctx, v767);
    let mut v769: u32 = v768 as u32;
    let mut v770: u32 = v769 & 255u32;
    let mut v771: u32 = v770 ^ 50u32;
    let mut v772: u32 = v771 << 1 as u64;
    let mut v773: u32 = v772 & 156u32;
    let mut v774: u32 = v771.wrapping_add(1671937102u32);
    let mut v775: u32 = v774.wrapping_sub(v773);
    let mut v776: u32 = v766 ^ 1304434778u32;
    let mut v777: u32 = v775 ^ 1671937102u32;
    let mut v778: u32 = v776 | v777;
    let mut v779: u64 = v778 as u64;
    (*s).v780 = (*s)
        .v5
        .wrapping_add(18446744073709550448 as u64);
    prefix_write_sized::<8>(ctx, (*s).v780, v779);
    let mut v782: u64 = v556
        .wrapping_add(5887 as u64);
    let mut v783: u64 = prefix_read_sized::<1>(ctx, v782);
    let mut v784: u32 = v783 as u32;
    let mut v785: u32 = v784 & 255u32;
    let mut v786: u32 = v785 ^ 50u32;
    let mut v787: u32 = v786 << 1 as u64;
    let mut v788: u32 = v787 & 98u32;
    let mut v789: u32 = v786.wrapping_sub(v788);
    let mut v790: u64 = v556
        .wrapping_add(5136 as u64);
    let mut v791: u64 = prefix_read_sized::<1>(ctx, v790);
    let mut v792: u32 = v791 as u32;
    let mut v793: u32 = v792 & 255u32;
    let mut v794: u32 = v793 ^ 50u32;
    let mut v795: u32 = v793 << 1 as u64;
    let mut v796: u32 = v795 & 18u32;
    let mut v797: u32 = v794.wrapping_sub(v796);
    let mut v798: u32 = v789 << 16 as u64;
    let mut v799: u32 = v798.wrapping_add(3710976000u32);
    let mut v800: u32 = v799 ^ 3710976000u32;
    let mut v801: u32 = v800 << 1 as u64;
    let mut v802: u32 = v801 & 698220544u32;
    let mut v803: u32 = v800.wrapping_add(1422909208u32);
    let mut v804: u32 = v803.wrapping_sub(v802);
    let mut v805: u32 = v797 << 8 as u64;
    let mut v806: u32 = v805.wrapping_add(1448610048u32);
    let mut v807: u32 = v806 ^ 1448610048u32;
    let mut v808: u32 = v807 << 1 as u64;
    let mut v809: u32 = v808 & 815725056u32;
    let mut v810: u32 = v807.wrapping_add(1481604524u32);
    let mut v811: u32 = v810.wrapping_sub(v809);
    let mut v812: u32 = v804 ^ 1422909208u32;
    let mut v813: u32 = v811 ^ 1481604524u32;
    let mut v814: u32 = v813 | v812;
    let mut v815: u32 = v814 << 1 as u64;
    let mut v816: u32 = v815 & 1383746284u32;
    let mut v817: u32 = v814.wrapping_add(691873142u32);
    let mut v818: u32 = v817.wrapping_sub(v816);
    let mut v819: u64 = v484
        .wrapping_add(2352 as u64);
    let mut v820: u64 = prefix_read_sized::<1>(ctx, v819);
    let mut v821: u32 = v820 as u32;
    let mut v822: u32 = v821 & 255u32;
    let mut v823: u32 = v822 ^ 50u32;
    let mut v824: u32 = v823 << 1 as u64;
    let mut v825: u32 = v824 & 326u32;
    let mut v826: u32 = v823.wrapping_sub(v825);
    let mut v827: u32 = v826.wrapping_add(650301859u32);
    let mut v828: u64 = v827 as u64;
    (*s).v829 = (*s)
        .v5
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, (*s).v829, v828);
    let mut v831: u32 = v818 ^ 691873142u32;
    let mut v832: u32 = v827 ^ 650301859u32;
    let mut v833: u32 = v831 | v832;
    let mut v834: u32 = v833 << 1 as u64;
    let mut v835: u32 = v834 & 12683636u32;
    let mut v836: u32 = v833.wrapping_sub(v835);
    let mut v837: u32 = v836 << 8 as u64;
    let mut v838: u32 = v837.wrapping_add(3770989056u32);
    let mut v839: u32 = v838 ^ 3770989056u32;
    let mut v840: u32 = v839 << 1 as u64;
    let mut v841: u32 = v840 & 3892029440u32;
    let mut v842: u32 = v839.wrapping_add(1946014834u32);
    let mut v843: u32 = v842.wrapping_sub(v841);
    let mut v844: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551328 as u64);
    let mut v845: u64 = prefix_read_sized::<8>(ctx, v844);
    let mut v846: u64 = v845
        .wrapping_add(6107 as u64);
    let mut v847: u64 = prefix_read_sized::<1>(ctx, v846);
    let mut v848: u32 = v847 as u32;
    let mut v849: u32 = v848 & 255u32;
    let mut v850: u32 = v849 ^ 50u32;
    let mut v851: u32 = v850 << 1 as u64;
    let mut v852: u32 = v851 & 196u32;
    let mut v853: u32 = v850.wrapping_add(1548776546u32);
    let mut v854: u32 = v853.wrapping_sub(v852);
    let mut v855: u32 = v843 ^ 1946014834u32;
    let mut v856: u32 = v854 ^ 1548776546u32;
    let mut v857: u32 = v855 | v856;
    let mut v858: u64 = v857 as u64;
    (*s).v859 = (*s)
        .v5
        .wrapping_add(18446744073709548544 as u64);
    prefix_write_sized::<8>(ctx, (*s).v859, v858);
    let mut v861: u64 = v478
        .wrapping_add(1237 as u64);
    let mut v862: u64 = prefix_read_sized::<1>(ctx, v861);
    let mut v863: u32 = v862 as u32;
    let mut v864: u32 = v863 & 255u32;
    let mut v865: u32 = v864 ^ 50u32;
    let mut v866: u32 = v865 << 1 as u64;
    let mut v867: u32 = v866 & 66u32;
    let mut v868: u32 = v865.wrapping_sub(v867);
    (*s).v869 = (*s)
        .v5
        .wrapping_add(18446744073709551496 as u64);
    let mut v870: u64 = prefix_read_sized::<8>(ctx, (*s).v869);
    let mut v871: u64 = v870
        .wrapping_add(5151 as u64);
    let mut v872: u64 = prefix_read_sized::<1>(ctx, v871);
    let mut v873: u32 = v872 as u32;
    let mut v874: u32 = v873 & 255u32;
    let mut v875: u32 = v874 ^ 50u32;
    let mut v876: u32 = v875 << 1 as u64;
    let mut v877: u32 = v876 & 116u32;
    let mut v878: u32 = v875.wrapping_sub(v877);
    let mut v879: u32 = v868 << 16 as u64;
    let mut v880: u32 = v879.wrapping_add(3223388160u32);
    let mut v881: u32 = v880 ^ 3223388160u32;
    let mut v882: u32 = v881 << 1 as u64;
    let mut v883: u32 = v882 & 4059693056u32;
    let mut v884: u32 = v881.wrapping_add(2029908598u32);
    let mut v885: u32 = v884.wrapping_sub(v883);
    let mut v886: u32 = v878 << 8 as u64;
    let mut v887: u32 = v886.wrapping_add(814692864u32);
    let mut v888: u32 = v887 ^ 814692864u32;
    let mut v889: u32 = v888 << 1 as u64;
    let mut v890: u32 = v889 & 448263168u32;
    let mut v891: u32 = v888.wrapping_add(1297873432u32);
    let mut v892: u32 = v891.wrapping_sub(v890);
    let mut v893: u32 = v885 ^ 2029908598u32;
    let mut v894: u32 = v892 ^ 1297873432u32;
    let mut v895: u32 = v894 | v893;
    let mut v896: u32 = v895 << 1 as u64;
    let mut v897: u32 = v896 & 3213509184u32;
    let mut v898: u32 = v895.wrapping_add(1606754592u32);
    let mut v899: u32 = v898.wrapping_sub(v897);
    (*s).v900 = (*s)
        .v5
        .wrapping_add(18446744073709551456 as u64);
    let mut v901: u64 = prefix_read_sized::<8>(ctx, (*s).v900);
    let mut v902: u64 = v901
        .wrapping_add(979 as u64);
    let mut v903: u64 = prefix_read_sized::<1>(ctx, v902);
    let mut v904: u32 = v903 as u32;
    let mut v905: u32 = v904 & 255u32;
    let mut v906: u32 = v905 ^ 50u32;
    let mut v907: u32 = v906 << 1 as u64;
    let mut v908: u32 = v907 & 108u32;
    let mut v909: u32 = v906.wrapping_add(323789622u32);
    let mut v910: u32 = v909.wrapping_sub(v908);
    let mut v911: u32 = v899 ^ 1606754592u32;
    let mut v912: u32 = v910 ^ 323789622u32;
    let mut v913: u32 = v911 | v912;
    let mut v914: u32 = v913 << 1 as u64;
    let mut v915: u32 = v914 & 14778662u32;
    let mut v916: u32 = v913.wrapping_sub(v915);
    let mut v917: u32 = v916 << 8 as u64;
    let mut v918: u32 = v917.wrapping_add(1891668736u32);
    let mut v919: u32 = v918 ^ 1891668736u32;
    let mut v920: u32 = v919 << 1 as u64;
    let mut v921: u32 = v920 & 235375616u32;
    let mut v922: u32 = v919.wrapping_add(117687819u32);
    let mut v923: u32 = v922.wrapping_sub(v921);
    let mut v924: u64 = v398
        .wrapping_add(5371 as u64);
    let mut v925: u64 = prefix_read_sized::<1>(ctx, v924);
    let mut v926: u64 = v925 & (255 as u64);
    let mut v927: u64 = v926 ^ (50 as u64);
    let mut v928: u64 = v927 << 1 as u64;
    let mut v929: u64 = v928 & (278 as u64);
    let mut v930: u64 = v927.wrapping_sub(v929);
    let mut v931: u32 = v930 as u32;
    let mut v932: u32 = v931.wrapping_add(1405892235u32);
    let mut v933: u32 = v923 ^ 117687819u32;
    let mut v934: u32 = v932 ^ 1405892235u32;
    let mut v935: u32 = v933 | v934;
    let mut v936: u64 = v935 as u64;
    (*s).v937 = (*s)
        .v5
        .wrapping_add(18446744073709549064 as u64);
    prefix_write_sized::<8>(ctx, (*s).v937, v936);
    let mut v939: u64 = (*s)
        .v410
        .wrapping_add(4696 as u64);
    let mut v940: u64 = prefix_read_sized::<1>(ctx, v939);
    let mut v941: u32 = v940 as u32;
    let mut v942: u32 = v941 & 255u32;
    let mut v943: u32 = v942 ^ 50u32;
    let mut v944: u32 = v943 << 1 as u64;
    let mut v945: u32 = v944 & 290u32;
    let mut v946: u32 = v943.wrapping_sub(v945);
    let mut v947: u64 = v901
        .wrapping_add(2587 as u64);
    let mut v948: u64 = prefix_read_sized::<1>(ctx, v947);
    let mut v949: u32 = v948 as u32;
    let mut v950: u32 = v949 & 255u32;
    let mut v951: u32 = v950 ^ 50u32;
    let mut v952: u32 = v951 << 1 as u64;
    let mut v953: u32 = v952 & 160u32;
    let mut v954: u32 = v951.wrapping_sub(v953);
    let mut v955: u32 = v954 << 16 as u64;
    let mut v956: u32 = v955.wrapping_add(4182769664u32);
    let mut v957: u32 = v956 ^ 4182769664u32;
    let mut v958: u32 = v957 << 1 as u64;
    let mut v959: u32 = v958 & 508690432u32;
    let mut v960: u32 = v957.wrapping_add(1328093706u32);
    let mut v961: u32 = v960.wrapping_sub(v959);
    let mut v962: u32 = v946 << 8 as u64;
    let mut v963: u32 = v962.wrapping_add(3846869248u32);
    let mut v964: u32 = v963 ^ 3846869248u32;
    let mut v965: u32 = v964 << 1 as u64;
    let mut v966: u32 = v965 & 1393850880u32;
    let mut v967: u32 = v964.wrapping_add(696925449u32);
    let mut v968: u32 = v967.wrapping_sub(v966);
    let mut v969: u32 = v961 ^ 1328093706u32;
    let mut v970: u32 = v968 ^ 696925449u32;
    let mut v971: u32 = v969 | v970;
    let mut v972: u32 = v971 << 1 as u64;
    let mut v973: u32 = v972 & 1522518284u32;
    let mut v974: u32 = v971.wrapping_add(1835000966u32);
    let mut v975: u32 = v974.wrapping_sub(v973);
    let mut v976: u64 = (*s)
        .v640
        .wrapping_add(1199 as u64);
    let mut v977: u64 = prefix_read_sized::<1>(ctx, v976);
    let mut v978: u64 = v977 & (255 as u64);
    let mut v979: u64 = v978 ^ (50 as u64);
    let mut v980: u64 = v979 << 1 as u64;
    let mut v981: u64 = v980 & (354 as u64);
    let mut v982: u64 = v979.wrapping_sub(v981);
    let mut v983: u32 = v982 as u32;
    let mut v984: u32 = v983.wrapping_add(101635505u32);
    let mut v985: u32 = v975 ^ 1835000966u32;
    (*s).v986 = v984 ^ 101635505u32;
    let mut v987: u32 = (v985 as u64 | (*s).v986 as u64) as u32;
    let mut v988: u32 = v987 << 1 as u64;
    let mut v989: u32 = v988 & 16018344u32;
    let mut v990: u32 = v987.wrapping_sub(v989);
    let mut v991: u32 = v990 << 8 as u64;
    let mut v992: u32 = v991.wrapping_add(4197831680u32);
    let mut v993: u32 = v992 ^ 4197831680u32;
    let mut v994: u32 = v993 << 1 as u64;
    let mut v995: u32 = v994 & 4021279232u32;
    let mut v996: u32 = v993.wrapping_add(2010639629u32);
    let mut v997: u32 = v996.wrapping_sub(v995);
    let mut v998: u64 = v398
        .wrapping_add(6069 as u64);
    let mut v999: u64 = prefix_read_sized::<1>(ctx, v998);
    let mut v1000: u32 = v999 as u32;
    let mut v1001: u32 = v1000 & 255u32;
    let mut v1002: u32 = v1001 ^ 50u32;
    let mut v1003: u32 = v1002 << 1 as u64;
    let mut v1004: u32 = v1003 & 238u32;
    let mut v1005: u32 = v1002.wrapping_add(1076760951u32);
    let mut v1006: u32 = v1005.wrapping_sub(v1004);
    let mut v1007: u32 = v997 ^ 2010639629u32;
    let mut v1008: u32 = v1006 ^ 1076760951u32;
    let mut v1009: u32 = v1007 | v1008;
    let mut v1010: u64 = v1009 as u64;
    (*s).v1011 = (*s)
        .v5
        .wrapping_add(18446744073709549528 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1011, v1010);
    let mut v1013: u64 = (*s)
        .v640
        .wrapping_add(1457 as u64);
    let mut v1014: u64 = prefix_read_sized::<1>(ctx, v1013);
    let mut v1015: u64 = v1014 & (255 as u64);
    let mut v1016: u64 = v1015 ^ (50 as u64);
    let mut v1017: u64 = v1014 << 1 as u64;
    let mut v1018: u64 = v1017 & (136 as u64);
    let mut v1019: u64 = v1016.wrapping_sub(v1018);
    let mut v1020: u64 = v484
        .wrapping_add(1821 as u64);
    let mut v1021: u64 = prefix_read_sized::<1>(ctx, v1020);
    let mut v1022: u32 = v1021 as u32;
    let mut v1023: u32 = v1022 & 255u32;
    let mut v1024: u32 = v1023 ^ 50u32;
    let mut v1025: u32 = v1024 << 1 as u64;
    let mut v1026: u32 = v1025 & 92u32;
    let mut v1027: u32 = v1024.wrapping_sub(v1026);
    let mut v1028: u32 = v1019 as u32;
    let mut v1029: u32 = v1028 << 16 as u64;
    let mut v1030: u32 = v1029.wrapping_add(826540032u32);
    let mut v1031: u32 = v1030 ^ 826540032u32;
    let mut v1032: u32 = v1031 << 1 as u64;
    let mut v1033: u32 = v1032 & 961937408u32;
    let mut v1034: u32 = v1031.wrapping_add(1554738696u32);
    let mut v1035: u32 = v1034.wrapping_sub(v1033);
    let mut v1036: u32 = v1027 << 8 as u64;
    let mut v1037: u32 = v1036.wrapping_add(2143825408u32);
    let mut v1038: u32 = v1037 ^ 2143825408u32;
    let mut v1039: u32 = v1038 << 1 as u64;
    let mut v1040: u32 = v1039 & 1953623040u32;
    let mut v1041: u32 = v1038.wrapping_add(976811530u32);
    let mut v1042: u32 = v1041.wrapping_sub(v1040);
    let mut v1043: u32 = v1035 ^ 1554738696u32;
    let mut v1044: u32 = v1042 ^ 976811530u32;
    let mut v1045: u32 = v1044 | v1043;
    let mut v1046: u32 = v1045 << 1 as u64;
    let mut v1047: u32 = v1046 & 379407900u32;
    let mut v1048: u32 = v1045.wrapping_add(189703950u32);
    let mut v1049: u32 = v1048.wrapping_sub(v1047);
    let mut v1050: u64 = v901
        .wrapping_add(3012 as u64);
    let mut v1051: u64 = prefix_read_sized::<1>(ctx, v1050);
    let mut v1052: u32 = v1051 as u32;
    let mut v1053: u32 = v1052 & 255u32;
    let mut v1054: u32 = v1053 ^ 50u32;
    let mut v1055: u32 = v1054 << 1 as u64;
    let mut v1056: u32 = v1055 & 170u32;
    let mut v1057: u32 = v1054.wrapping_add(2025720661u32);
    let mut v1058: u32 = v1057.wrapping_sub(v1056);
    let mut v1059: u32 = v1049 ^ 189703950u32;
    let mut v1060: u32 = v1058 ^ 2025720661u32;
    let mut v1061: u32 = v1059 | v1060;
    let mut v1062: u32 = v1061 << 1 as u64;
    let mut v1063: u32 = v1062 & 6089976u32;
    let mut v1064: u32 = v1061.wrapping_sub(v1063);
    let mut v1065: u32 = v1064 << 8 as u64;
    let mut v1066: u32 = v1065.wrapping_add(2927000576u32);
    let mut v1067: u32 = v1066 ^ 2927000576u32;
    let mut v1068: u32 = v1067 << 1 as u64;
    let mut v1069: u32 = v1068 & 816215040u32;
    let mut v1070: u32 = v1067.wrapping_add(408107630u32);
    let mut v1071: u32 = v1070.wrapping_sub(v1069);
    let mut v1072: u64 = v478
        .wrapping_add(1616 as u64);
    let mut v1073: u64 = prefix_read_sized::<1>(ctx, v1072);
    let mut v1074: u64 = v1073 & (255 as u64);
    let mut v1075: u64 = v1074 ^ (50 as u64);
    let mut v1076: u64 = v1075 << 1 as u64;
    let mut v1077: u64 = v1076 & (306 as u64);
    let mut v1078: u64 = v1075.wrapping_sub(v1077);
    let mut v1079: u32 = v1078 as u32;
    let mut v1080: u32 = v1079.wrapping_add(1967919769u32);
    let mut v1081: u32 = v1071 ^ 408107630u32;
    let mut v1082: u32 = v1080 ^ 1967919769u32;
    let mut v1083: u32 = v1081 | v1082;
    let mut v1084: u64 = v1083 as u64;
    (*s).v1085 = (*s)
        .v5
        .wrapping_add(18446744073709549424 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1085, v1084);
    let mut v1087: u64 = (*s)
        .v410
        .wrapping_add(4711 as u64);
    let mut v1088: u64 = prefix_read_sized::<1>(ctx, v1087);
    let mut v1089: u32 = v1088 as u32;
    let mut v1090: u32 = v1089 & 255u32;
    let mut v1091: u32 = v1090 ^ 50u32;
    let mut v1092: u32 = v1091 << 1 as u64;
    let mut v1093: u32 = v1092 & 500u32;
    let mut v1094: u32 = v1091.wrapping_sub(v1093);
    let mut v1095: u64 = v478
        .wrapping_add(4165 as u64);
    let mut v1096: u64 = prefix_read_sized::<1>(ctx, v1095);
    let mut v1097: u32 = v1096 as u32;
    let mut v1098: u32 = v1097 & 255u32;
    let mut v1099: u32 = v1098 ^ 50u32;
    let mut v1100: u32 = v1099 << 1 as u64;
    let mut v1101: u32 = v1100 & 188u32;
    let mut v1102: u32 = v1099.wrapping_sub(v1101);
    let mut v1103: u32 = v1102 << 8 as u64;
    let mut v1104: u32 = v1103.wrapping_add(743595520u32);
    let mut v1105: u32 = v1104 ^ 743595520u32;
    let mut v1106: u32 = v1105 << 1 as u64;
    let mut v1107: u32 = v1106 & 688595968u32;
    let mut v1108: u32 = v1105.wrapping_add(1418039922u32);
    let mut v1109: u32 = v1108.wrapping_sub(v1107);
    let mut v1110: u64 = v901
        .wrapping_add(1108 as u64);
    let mut v1111: u64 = prefix_read_sized::<1>(ctx, v1110);
    let mut v1112: u32 = v1111 as u32;
    let mut v1113: u32 = v1112 & 255u32;
    let mut v1114: u32 = v1113 ^ 50u32;
    let mut v1115: u32 = v1113 << 1 as u64;
    let mut v1116: u32 = v1115 & 402u32;
    let mut v1117: u32 = v1114.wrapping_add(1828152521u32);
    let mut v1118: u32 = v1117.wrapping_sub(v1116);
    let mut v1119: u32 = v1109 ^ 1418039922u32;
    let mut v1120: u64 = v1119 as u64;
    prefix_write_sized::<4>(ctx, (*s).v247, v1120);
    let mut v1122: u32 = v1118 ^ 1828152521u32;
    let mut v1123: u32 = v1119 | v1122;
    let mut v1124: u32 = v1123 << 1 as u64;
    let mut v1125: u32 = v1124 & 33562u32;
    let mut v1126: u32 = v1123.wrapping_sub(v1125);
    let mut v1127: u32 = v1126 << 16 as u64;
    let mut v1128: u32 = v1127.wrapping_add(1099759616u32);
    let mut v1129: u32 = v1128 ^ 1099759616u32;
    let mut v1130: u32 = v1129 << 1 as u64;
    let mut v1131: u32 = v1130 & 3062497280u32;
    let mut v1132: u32 = v1129.wrapping_add(1531255941u32);
    let mut v1133: u32 = v1132.wrapping_sub(v1131);
    let mut v1134: u32 = v1094 << 8 as u64;
    let mut v1135: u32 = v1134.wrapping_add(1150548480u32);
    let mut v1136: u32 = v1135 ^ 1150548480u32;
    let mut v1137: u32 = v1136 << 1 as u64;
    let mut v1138: u32 = v1137 & 1971375616u32;
    let mut v1139: u32 = v1136.wrapping_add(985687859u32);
    let mut v1140: u32 = v1139.wrapping_sub(v1138);
    let mut v1141: u32 = v1133 ^ 1531255941u32;
    let mut v1142: u32 = v1140 ^ 985687859u32;
    let mut v1143: u32 = v1141 | v1142;
    let mut v1144: u32 = v1143 << 1 as u64;
    let mut v1145: u32 = v1144 & 640074534u32;
    let mut v1146: u32 = v1143.wrapping_add(320037267u32);
    let mut v1147: u32 = v1146.wrapping_sub(v1145);
    let mut v1148: u64 = (*s)
        .v410
        .wrapping_add(4218 as u64);
    let mut v1149: u64 = prefix_read_sized::<1>(ctx, v1148);
    let mut v1150: u64 = v1149 & (255 as u64);
    let mut v1151: u64 = v1150 ^ (50 as u64);
    let mut v1152: u64 = v1151 << 1 as u64;
    let mut v1153: u64 = v1152 & (46 as u64);
    let mut v1154: u64 = v1151.wrapping_sub(v1153);
    let mut v1155: u32 = v1154 as u32;
    let mut v1156: u32 = v1155.wrapping_add(376395799u32);
    let mut v1157: u32 = v1147 ^ 320037267u32;
    let mut v1158: u32 = v1156 ^ 376395799u32;
    let mut v1159: u32 = v1157 | v1158;
    let mut v1160: u64 = v1159 as u64;
    (*s).v1161 = (*s)
        .v5
        .wrapping_add(18446744073709550344 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1161, v1160);
    (*s).v1163 = prefix_read_sized::<8>(ctx, v566);
    let mut v1164: u64 = (*s)
        .v1163
        .wrapping_add(4423 as u64);
    let mut v1165: u64 = prefix_read_sized::<1>(ctx, v1164);
    let mut v1166: u32 = v1165 as u32;
    let mut v1167: u32 = v1166 & 255u32;
    let mut v1168: u32 = v1167 ^ 50u32;
    let mut v1169: u32 = v1168 << 1 as u64;
    let mut v1170: u32 = v1169 & 126u32;
    let mut v1171: u32 = v1168.wrapping_sub(v1170);
    let mut v1172: u32 = v1171 << 16 as u64;
    let mut v1173: u32 = v1172.wrapping_add(339673088u32);
    let mut v1174: u32 = v1173 ^ 339673088u32;
    let mut v1175: u32 = v1174 << 1 as u64;
    let mut v1176: u32 = v1175 & 1472593920u32;
    let mut v1177: u32 = v1174.wrapping_add(1810064233u32);
    let mut v1178: u32 = v1177.wrapping_sub(v1176);
    let mut v1179: u32 = v628 << 8 as u64;
    let mut v1180: u32 = v1179 ^ 1112845056u32;
    let mut v1181: u32 = v1180 << 1 as u64;
    let mut v1182: u32 = v1181 & 1918288896u32;
    let mut v1183: u32 = v1180.wrapping_add(2032886293u32);
    let mut v1184: u32 = v1183.wrapping_sub(v1182);
    let mut v1185: u32 = v1178 ^ 1810064233u32;
    let mut v1186: u32 = v1184 ^ 2032886293u32;
    let mut v1187: u32 = v1185 | v1186;
    let mut v1188: u32 = v1187 << 1 as u64;
    let mut v1189: u32 = v1188 & 1895255826u32;
    let mut v1190: u32 = v1187.wrapping_add(2021369737u32);
    let mut v1191: u32 = v1190.wrapping_sub(v1189);
    let mut v1192: u64 = v398
        .wrapping_add(1017 as u64);
    let mut v1193: u64 = prefix_read_sized::<1>(ctx, v1192);
    let mut v1194: u32 = v1193 as u32;
    let mut v1195: u32 = v1194 & 255u32;
    let mut v1196: u32 = v1195 ^ 50u32;
    let mut v1197: u32 = v1195 << 1 as u64;
    let mut v1198: u32 = v1197 & 386u32;
    let mut v1199: u32 = v1196.wrapping_add(1004095681u32);
    let mut v1200: u32 = v1199.wrapping_sub(v1198);
    let mut v1201: u32 = v1191 ^ 2021369737u32;
    let mut v1202: u32 = v1200 ^ 1004095681u32;
    let mut v1203: u32 = v1201 | v1202;
    let mut v1204: u32 = v1203 << 1 as u64;
    let mut v1205: u32 = v1204 & 4422038u32;
    let mut v1206: u32 = v1203.wrapping_sub(v1205);
    let mut v1207: u32 = v1206 << 8 as u64;
    let mut v1208: u32 = v1207.wrapping_add(2713504512u32);
    let mut v1209: u32 = v1208 ^ 2713504512u32;
    let mut v1210: u32 = v1209 << 1 as u64;
    let mut v1211: u32 = v1210 & 3180835328u32;
    let mut v1212: u32 = v1209.wrapping_add(1590417696u32);
    let mut v1213: u32 = v1212.wrapping_sub(v1211);
    let mut v1214: u64 = prefix_read_sized::<8>(ctx, (*s).v542);
    let mut v1215: u32 = v1214 as u32;
    let mut v1216: u32 = v1215 ^ 394083572u32;
    let mut v1217: u64 = prefix_read_sized::<4>(ctx, (*s).v324);
    let mut v1218: u32 = v1217 as u32;
    let mut v1219: u32 = v1218 ^ 811923934u32;
    let mut v1220: u32 = v1219 | v1216;
    let mut v1221: u64 = v1220 as u64;
    prefix_write_sized::<8>(ctx, (*s).v542, v1221);
    let mut v1223: u32 = v1213 ^ 1590417696u32;
    let mut v1224: u32 = v1223 | v1219;
    let mut v1225: u64 = v1224 as u64;
    (*s).v1226 = (*s)
        .v5
        .wrapping_add(18446744073709541432 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1226, v1225);
    let mut v1228: u64 = prefix_read_sized::<8>(ctx, (*s).v869);
    let mut v1229: u64 = v1228
        .wrapping_add(3945 as u64);
    let mut v1230: u64 = prefix_read_sized::<1>(ctx, v1229);
    let mut v1231: u32 = v1230 as u32;
    let mut v1232: u32 = v1231 & 255u32;
    let mut v1233: u32 = v1232 ^ 50u32;
    let mut v1234: u32 = v1233 << 1 as u64;
    let mut v1235: u32 = v1234 & 120u32;
    let mut v1236: u32 = v1233.wrapping_sub(v1235);
    let mut v1237: u64 = v484
        .wrapping_add(3118 as u64);
    let mut v1238: u64 = prefix_read_sized::<1>(ctx, v1237);
    let mut v1239: u32 = v1238 as u32;
    let mut v1240: u32 = v1239 & 255u32;
    let mut v1241: u32 = v1240 ^ 50u32;
    let mut v1242: u32 = v1241 << 1 as u64;
    let mut v1243: u32 = v1242 & 110u32;
    let mut v1244: u32 = v1241.wrapping_sub(v1243);
    let mut v1245: u32 = v1236 << 16 as u64;
    let mut v1246: u32 = v1245.wrapping_add(842792960u32);
    let mut v1247: u32 = v1246 ^ 842792960u32;
    let mut v1248: u32 = v1247 << 1 as u64;
    let mut v1249: u32 = v1248 & 687210496u32;
    let mut v1250: u32 = v1247.wrapping_add(343608185u32);
    let mut v1251: u32 = v1250.wrapping_sub(v1249);
    let mut v1252: u32 = v1244 << 8 as u64;
    let mut v1253: u32 = v1252.wrapping_add(3585619712u32);
    let mut v1254: u32 = v1253 ^ 3585619712u32;
    let mut v1255: u32 = v1254 << 1 as u64;
    let mut v1256: u32 = v1255 & 67568128u32;
    let mut v1257: u32 = v1254.wrapping_add(1107526018u32);
    let mut v1258: u32 = v1257.wrapping_sub(v1256);
    let mut v1259: u32 = v1251 ^ 343608185u32;
    let mut v1260: u32 = v1258 ^ 1107526018u32;
    let mut v1261: u32 = v1260 | v1259;
    let mut v1262: u32 = v1261 << 1 as u64;
    let mut v1263: u32 = v1262 & 1701437946u32;
    let mut v1264: u32 = v1261.wrapping_add(1924460797u32);
    let mut v1265: u32 = v1264.wrapping_sub(v1263);
    let mut v1266: u64 = (*s)
        .v640
        .wrapping_add(5356 as u64);
    let mut v1267: u64 = prefix_read_sized::<1>(ctx, v1266);
    let mut v1268: u32 = v1267 as u32;
    let mut v1269: u32 = v1268 & 255u32;
    let mut v1270: u32 = v1269 ^ 50u32;
    let mut v1271: u32 = v1270 << 1 as u64;
    let mut v1272: u32 = v1271 & 466u32;
    let mut v1273: u32 = v1270.wrapping_add(1041383913u32);
    let mut v1274: u32 = v1273.wrapping_sub(v1272);
    let mut v1275: u32 = v1265 ^ 1924460797u32;
    let mut v1276: u32 = v1274 ^ 1041383913u32;
    let mut v1277: u32 = v1275 | v1276;
    let mut v1278: u32 = v1277 << 1 as u64;
    let mut v1279: u32 = v1278 & 10895154u32;
    let mut v1280: u32 = v1277.wrapping_sub(v1279);
    let mut v1281: u32 = v1280 << 8 as u64;
    let mut v1282: u32 = v1281.wrapping_add(1394579712u32);
    let mut v1283: u32 = v1282 ^ 1394579712u32;
    let mut v1284: u32 = v1283 << 1 as u64;
    let mut v1285: u32 = v1284 & 1656991232u32;
    let mut v1286: u32 = v1283.wrapping_add(828495803u32);
    let mut v1287: u32 = v1286.wrapping_sub(v1285);
    let mut v1288: u64 = (*s)
        .v1163
        .wrapping_add(3027 as u64);
    let mut v1289: u64 = prefix_read_sized::<1>(ctx, v1288);
    let mut v1290: u32 = v1289 as u32;
    let mut v1291: u32 = v1290 & 255u32;
    let mut v1292: u32 = v1291 ^ 50u32;
    let mut v1293: u32 = v1292 << 1 as u64;
    let mut v1294: u32 = v1293 & 300u32;
    let mut v1295: u32 = v1292.wrapping_sub(v1294);
    (*s).v1296 = v1295.wrapping_add(1606967190u32);
    let mut v1297: u32 = v1287 ^ 828495803u32;
    let mut v1298: u32 = ((*s).v1296 as u64
        ^ (1606967190 as u64)) as u32;
    let mut v1299: u32 = v1297 | v1298;
    let mut v1300: u64 = v1299 as u64;
    (*s).v1301 = (*s)
        .v5
        .wrapping_add(18446744073709542992 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1301, v1300);
    let mut v1303: u64 = (*s)
        .v640
        .wrapping_add(5811 as u64);
    let mut v1304: u64 = prefix_read_sized::<1>(ctx, v1303);
    let mut v1305: u64 = v1304 & (255 as u64);
    let mut v1306: u64 = v1305 ^ (50 as u64);
    let mut v1307: u64 = v1306 << 1 as u64;
    let mut v1308: u64 = v1307 & (380 as u64);
    let mut v1309: u64 = v1306.wrapping_sub(v1308);
    let mut v1310: u32 = v1309 as u32;
    (*s).v1311 = v1310.wrapping_add(174014398u32);
    let mut v1312: u64 = v478
        .wrapping_add(4476 as u64);
    let mut v1313: u64 = prefix_read_sized::<1>(ctx, v1312);
    let mut v1314: u32 = v1313 as u32;
    let mut v1315: u32 = v1314 & 255u32;
    let mut v1316: u32 = v1315 ^ 50u32;
    let mut v1317: u32 = v1315 << 1 as u64;
    let mut v1318: u32 = v1317 & 26u32;
    let mut v1319: u32 = v1316.wrapping_sub(v1318);
    let mut v1320: u32 = (((*s).v1311 as u64)
        << 16 as u64) as u32;
    let mut v1321: u32 = v1320 ^ 1069416448u32;
    let mut v1322: u32 = v1321 << 1 as u64;
    let mut v1323: u32 = v1322 & 3309043712u32;
    let mut v1324: u32 = v1321.wrapping_add(1654552124u32);
    let mut v1325: u32 = v1324.wrapping_sub(v1323);
    let mut v1326: u32 = v1319 << 8 as u64;
    let mut v1327: u32 = v1326.wrapping_add(3598126336u32);
    let mut v1328: u32 = v1327 ^ 3598126336u32;
    let mut v1329: u32 = v1328 << 1 as u64;
    let mut v1330: u32 = v1329 & 19269632u32;
    let mut v1331: u32 = v1328.wrapping_add(1083376643u32);
    let mut v1332: u32 = v1331.wrapping_sub(v1330);
    let mut v1333: u32 = v1325 ^ 1654552124u32;
    let mut v1334: u32 = v1332 ^ 1083376643u32;
    let mut v1335: u32 = v1334 | v1333;
    let mut v1336: u32 = v1335 << 1 as u64;
    let mut v1337: u32 = v1336 & 3842454538u32;
    let mut v1338: u32 = v1335.wrapping_add(1921227269u32);
    let mut v1339: u32 = v1338.wrapping_sub(v1337);
    let mut v1340: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551504 as u64);
    (*s).v1341 = prefix_read_sized::<8>(ctx, v1340);
    let mut v1342: u64 = (*s)
        .v1341
        .wrapping_add(5174 as u64);
    let mut v1343: u64 = prefix_read_sized::<1>(ctx, v1342);
    let mut v1344: u32 = v1343 as u32;
    let mut v1345: u32 = v1344 & 255u32;
    let mut v1346: u32 = v1345 ^ 50u32;
    let mut v1347: u32 = v1346 << 1 as u64;
    let mut v1348: u32 = v1347 & 168u32;
    let mut v1349: u32 = v1346.wrapping_add(28124244u32);
    let mut v1350: u32 = v1349.wrapping_sub(v1348);
    let mut v1351: u32 = v1339 ^ 1921227269u32;
    let mut v1352: u32 = v1350 ^ 28124244u32;
    let mut v1353: u32 = v1351 | v1352;
    let mut v1354: u32 = v1353 << 1 as u64;
    let mut v1355: u32 = v1354 & 13964618u32;
    let mut v1356: u32 = v1353.wrapping_sub(v1355);
    let mut v1357: u32 = v1356 << 8 as u64;
    let mut v1358: u32 = v1357.wrapping_add(3934954752u32);
    let mut v1359: u32 = v1358 ^ 3934954752u32;
    let mut v1360: u32 = v1359 << 1 as u64;
    let mut v1361: u32 = v1360 & 3801652736u32;
    let mut v1362: u32 = v1359.wrapping_add(1900826565u32);
    let mut v1363: u32 = v1362.wrapping_sub(v1361);
    let mut v1364: u64 = (*s)
        .v5
        .wrapping_add(18446744073709551392 as u64);
    let mut v1365: u64 = prefix_read_sized::<8>(ctx, v1364);
    let mut v1366: u64 = v1365
        .wrapping_add(137 as u64);
    let mut v1367: u64 = prefix_read_sized::<1>(ctx, v1366);
    let mut v1368: u64 = v1367 & (255 as u64);
    let mut v1369: u64 = v1368 ^ (50 as u64);
    let mut v1370: u64 = v1369 << 1 as u64;
    let mut v1371: u64 = v1370 & (260 as u64);
    let mut v1372: u64 = v1369.wrapping_sub(v1371);
    let mut v1373: u32 = v1372 as u32;
    let mut v1374: u32 = v1373.wrapping_add(220735618u32);
    let mut v1375: u32 = v1363 ^ 1900826565u32;
    let mut v1376: u32 = v1374 ^ 220735618u32;
    let mut v1377: u32 = v1375 | v1376;
    let mut v1378: u64 = v1377 as u64;
    (*s).v1379 = (*s)
        .v5
        .wrapping_add(18446744073709550496 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1379, v1378);
    let mut v1381: u64 = (*s)
        .v410
        .wrapping_add(4605 as u64);
    let mut v1382: u64 = prefix_read_sized::<1>(ctx, v1381);
    let mut v1383: u32 = v1382 as u32;
    let mut v1384: u32 = v1383 & 255u32;
    let mut v1385: u32 = v1384 ^ 50u32;
    let mut v1386: u32 = v1385 << 1 as u64;
    let mut v1387: u32 = v1386 & 112u32;
    (*s).v1388 = v1385.wrapping_sub(v1387);
    let mut v1389: u64 = v484
        .wrapping_add(1525 as u64);
    let mut v1390: u64 = prefix_read_sized::<1>(ctx, v1389);
    let mut v1391: u32 = v1390 as u32;
    let mut v1392: u32 = v1391 & 255u32;
    let mut v1393: u32 = v1392 ^ 50u32;
    let mut v1394: u32 = v1393 << 1 as u64;
    let mut v1395: u32 = v1394 & 98u32;
    (*s).v1396 = v1393.wrapping_sub(v1395);
    return 1 as u32;
}
