#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized};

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
pub(crate) unsafe fn temari_spc_key_setup_2cea23(ctx: *mut super::prefix_context, 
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
    let mut v3: u64 = *v2;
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
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<8>(ctx, v27, v19);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709546816 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v30.wrapping_sub(v32);
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v29, v34);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709547528 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v37.wrapping_sub(v39);
    let mut v41: u64 = v40 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v41);
    let mut v43: u64 = v8
        .wrapping_add(18446744073709547552 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v43, v48);
    let mut v50: u64 = v8
        .wrapping_add(18446744073709546824 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v55);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709550312 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v58.wrapping_sub(v60);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v57, v62);
    let mut v64: u64 = v8
        .wrapping_add(18446744073709540656 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65.wrapping_sub(v67);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v69);
    let mut v71: u64 = v8
        .wrapping_add(18446744073709540664 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v8
        .wrapping_add(18446744073709551312 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u32 = v79 as u32;
    let mut v81: u32 = v80 ^ 50u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 242u32;
    let mut v84: u32 = v81.wrapping_add(795462521u32);
    let mut v85: u32 = v84.wrapping_sub(v83);
    let mut v86: u32 = v17 as u32;
    let mut v87: u32 = v86 ^ 50u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 366u32;
    let mut v90: u32 = v87.wrapping_sub(v89);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v92: u64 = prefix_read_sized::<8>(ctx, v91);
    let mut v93: u32 = v92 as u32;
    let mut v94: u32 = v93 ^ 50u32;
    let mut v95: u32 = v94 << 1 as u64;
    let mut v96: u32 = v95 & 104u32;
    let mut v97: u32 = v94.wrapping_sub(v96);
    let mut v98: u32 = v90 << 16 as u64;
    let mut v99: u32 = v98.wrapping_add(280428544u32);
    let mut v100: u32 = v99 ^ 280428544u32;
    let mut v101: u32 = v99 & 34078720u32;
    let mut v102: u32 = v100 & 2124349440u32;
    let mut v103: u32 = v102 ^ v101;
    let mut v104: u32 = v100.wrapping_add(1553453663u32);
    let mut v105: u32 = v103 << 1 as u64;
    let mut v106: u32 = v104.wrapping_sub(v105);
    let mut v107: u32 = v97 << 8 as u64;
    let mut v108: u32 = v107.wrapping_add(2197304320u32);
    let mut v109: u32 = v108 ^ 2197304320u32;
    let mut v110: u32 = v109 << 1 as u64;
    let mut v111: u32 = v110 & 1178066944u32;
    let mut v112: u32 = v109.wrapping_add(589033634u32);
    let mut v113: u32 = v112.wrapping_sub(v111);
    let mut v114: u32 = v106 ^ 1553453663u32;
    let mut v115: u32 = v113 ^ 589033634u32;
    let mut v116: u32 = v115 | v114;
    let mut v117: u32 = v116 << 1 as u64;
    let mut v118: u32 = v117 & 3177574420u32;
    let mut v119: u32 = v116.wrapping_add(1588787210u32);
    let mut v120: u32 = v119.wrapping_sub(v118);
    let mut v121: u32 = v120 ^ 1588787210u32;
    let mut v122: u32 = v85 ^ 795462521u32;
    let mut v123: u32 = v121 | v122;
    let mut v124: u32 = v123 << 1 as u64;
    let mut v125: u32 = v124 & 1225596u32;
    let mut v126: u32 = v123.wrapping_sub(v125);
    let mut v127: u32 = v126 << 8 as u64;
    let mut v128: u32 = v127.wrapping_add(2304359936u32);
    let mut v129: u32 = v128 ^ 2304359936u32;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 1168837632u32;
    let mut v132: u32 = v129.wrapping_add(584419023u32);
    let mut v133: u32 = v132.wrapping_sub(v131);
    let mut v134: u64 = v8
        .wrapping_add(18446744073709551336 as u64);
    let mut v135: u64 = prefix_read_sized::<8>(ctx, v134);
    let mut v136: u32 = v135 as u32;
    let mut v137: u32 = v136 ^ 50u32;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 48u32;
    let mut v140: u32 = v137.wrapping_sub(v139);
    let mut v141: u64 = v8
        .wrapping_add(18446744073709551360 as u64);
    let mut v142: u64 = prefix_read_sized::<8>(ctx, v141);
    let mut v143: u32 = v142 as u32;
    let mut v144: u32 = v143 ^ 50u32;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 368u32;
    let mut v147: u32 = v144.wrapping_sub(v146);
    let mut v148: u32 = v0 as u32;
    let mut v149: u32 = v148 ^ 50u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 4294967222u32;
    let mut v152: u32 = v149.wrapping_add(1079405275u32);
    let mut v153: u32 = v152.wrapping_sub(v151);
    let mut v154: u32 = v133 ^ 584419023u32;
    let mut v155: u32 = v153 ^ 1079405275u32;
    let mut v156: u32 = v154 | v155;
    let mut v157: u64 = v156 as u64;
    let mut v158: u64 = v8
        .wrapping_add(18446744073709546872 as u64);
    prefix_write_sized::<8>(ctx, v158, v157);
    let mut v160: u32 = v3 as u32;
    let mut v161: u32 = v160 ^ 50u32;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v162 & 58u32;
    let mut v164: u32 = v161.wrapping_add(1723366941u32);
    let mut v165: u32 = v164.wrapping_sub(v163);
    let mut v166: u64 = v21 ^ (50 as u64);
    let mut v167: u64 = v21 << 1 as u64;
    let mut v168: u64 = v167 & (152 as u64);
    let mut v169: u64 = v166.wrapping_sub(v168);
    let mut v170: u32 = v169 as u32;
    let mut v171: u32 = v170.wrapping_add(1737733708u32);
    let mut v172: u32 = v140 << 16 as u64;
    let mut v173: u32 = v172.wrapping_add(521666560u32);
    let mut v174: u32 = v173 ^ 521666560u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 3425435648u32;
    let mut v177: u32 = v174.wrapping_add(1712718320u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v147 << 8 as u64;
    let mut v180: u32 = v179.wrapping_add(2278602752u32);
    let mut v181: u32 = v180 ^ 2278602752u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 23065600u32;
    let mut v184: u32 = v181.wrapping_add(11532962u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v178 ^ 1712718320u32;
    let mut v187: u32 = v185 ^ 11532962u32;
    let mut v188: u32 = v187 | v186;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 2086991432u32;
    let mut v191: u32 = v188.wrapping_add(1043495716u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u32 = v23 as u32;
    let mut v194: u32 = v193 ^ 50u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 6u32;
    let mut v197: u32 = v194.wrapping_sub(v196);
    let mut v198: u32 = v192 ^ 1043495716u32;
    let mut v199: u32 = v165 ^ 1723366941u32;
    let mut v200: u32 = v198 | v199;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 8787812u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v205: u64 = prefix_read_sized::<8>(ctx, v204);
    let mut v206: u32 = v205 as u32;
    let mut v207: u32 = v206 ^ 50u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 202u32;
    let mut v210: u32 = v207.wrapping_sub(v209);
    let mut v211: u32 = v203 << 8 as u64;
    let mut v212: u32 = v211.wrapping_add(3272323584u32);
    let mut v213: u32 = v212 ^ 3272323584u32;
    let mut v214: u32 = v213 << 1 as u64;
    let mut v215: u32 = v214 & 2613870080u32;
    let mut v216: u32 = v213.wrapping_add(1306935138u32);
    let mut v217: u32 = v216.wrapping_sub(v215);
    let mut v218: u32 = v210 << 16 as u64;
    let mut v219: u32 = v218.wrapping_add(157614080u32);
    let mut v220: u32 = v219 ^ 157614080u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 4014997504u32;
    let mut v223: u32 = v220.wrapping_add(2007553281u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u32 = v197 << 8 as u64;
    let mut v226: u32 = v225.wrapping_add(1965425408u32);
    let mut v227: u32 = v226 ^ 1965425408u32;
    let mut v228: u32 = v227 << 1 as u64;
    let mut v229: u32 = v228 & 3314487296u32;
    let mut v230: u32 = v227.wrapping_add(1657243790u32);
    let mut v231: u32 = v230.wrapping_sub(v229);
    let mut v232: u32 = v224 ^ 2007553281u32;
    let mut v233: u32 = v231 ^ 1657243790u32;
    let mut v234: u32 = v232 | v233;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 3833522466u32;
    let mut v237: u32 = v234.wrapping_add(1916761233u32);
    let mut v238: u32 = v237.wrapping_sub(v236);
    let mut v239: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v240: u64 = prefix_read_sized::<8>(ctx, v239);
    let mut v241: u64 = v240 ^ (50 as u64);
    let mut v242: u64 = v240 << 1 as u64;
    let mut v243: u64 = v242 & (136 as u64);
    let mut v244: u64 = v241.wrapping_sub(v243);
    let mut v245: u32 = v244 as u32;
    let mut v246: u32 = v245.wrapping_add(1899806020u32);
    let mut v247: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v248: u64 = prefix_read_sized::<8>(ctx, v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249 ^ 50u32;
    let mut v251: u32 = v250 << 1 as u64;
    let mut v252: u32 = v251 & 196u32;
    let mut v253: u32 = v250.wrapping_add(211670626u32);
    let mut v254: u32 = v253.wrapping_sub(v252);
    let mut v255: u32 = v238 ^ 1916761233u32;
    let mut v256: u32 = v254 ^ 211670626u32;
    let mut v257: u32 = v255 | v256;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 6974748u32;
    let mut v260: u32 = v257.wrapping_sub(v259);
    let mut v261: u64 = v13 & (4294967295 as u64);
    let mut v262: u64 = v261 ^ (50 as u64);
    let mut v263: u64 = v262 << 1 as u64;
    let mut v264: u64 = v263 & (66 as u64);
    let mut v265: u64 = v262.wrapping_sub(v264);
    let mut v266: u32 = v265 as u32;
    let mut v267: u32 = v266.wrapping_add(247426337u32);
    let mut v268: u32 = v260 << 8 as u64;
    let mut v269: u32 = v268.wrapping_add(3040251392u32);
    let mut v270: u32 = v269 ^ 3040251392u32;
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 3907751936u32;
    let mut v273: u32 = v270.wrapping_add(1953876092u32);
    let mut v274: u32 = v273.wrapping_sub(v272);
    let mut v275: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v276: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v277: u32 = v276 as u32;
    let mut v278: u32 = v277 ^ 50u32;
    let mut v279: u32 = v278 << 1 as u64;
    let mut v280: u32 = v279 & 65446u32;
    let mut v281: u32 = v278.wrapping_sub(v280);
    let mut v282: u32 = v281 << 16 as u64;
    let mut v283: u32 = v274 ^ 1953876092u32;
    let mut v284: u32 = v171 ^ 1737733708u32;
    let mut v285: u32 = v283 | v284;
    let mut v286: u64 = v285 as u64;
    let mut v287: u64 = v8
        .wrapping_add(18446744073709549904 as u64);
    prefix_write_sized::<8>(ctx, v287, v286);
    let mut v289: u32 = v15 as u32;
    let mut v290: u32 = v289 ^ 50u32;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 340u32;
    let mut v293: u32 = v290.wrapping_sub(v292);
    let mut v294: u32 = v293 << 8 as u64;
    let mut v295: u32 = v282.wrapping_add(1406337024u32);
    let mut v296: u32 = v295 ^ 1406337024u32;
    let mut v297: u32 = v296 << 1 as u64;
    let mut v298: u32 = v297 & 3404857344u32;
    let mut v299: u32 = v296.wrapping_add(1702434001u32);
    let mut v300: u32 = v299.wrapping_sub(v298);
    let mut v301: u32 = v294.wrapping_add(3391072768u32);
    let mut v302: u32 = v301 ^ 3391072768u32;
    let mut v303: u32 = v302 << 1 as u64;
    let mut v304: u32 = v303 & 1255761920u32;
    let mut v305: u32 = v302.wrapping_add(627881011u32);
    let mut v306: u32 = v305.wrapping_sub(v304);
    let mut v307: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v308: u64 = prefix_read_sized::<8>(ctx, v307);
    let mut v309: u64 = v308
        .wrapping_add(5 as u64);
    let mut v310: u64 = v309 & (4294967295 as u64);
    let mut v311: u32 = v300 ^ 1702434001u32;
    let mut v312: u32 = v306 ^ 627881011u32;
    let mut v313: u32 = v311 | v312;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 346000670u32;
    let mut v316: u32 = v313.wrapping_add(173000335u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v319: u64 = prefix_read_sized::<8>(ctx, v318);
    let mut v320: u32 = v319 as u32;
    let mut v321: u32 = v320 ^ 50u32;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 4294967238u32;
    let mut v324: u32 = v321.wrapping_add(466104035u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u32 = v317 ^ 173000335u32;
    let mut v327: u32 = v325 ^ 466104035u32;
    let mut v328: u32 = v326 | v327;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 4186924u32;
    let mut v331: u32 = v328.wrapping_sub(v330);
    let mut v332: u32 = v331 << 8 as u64;
    let mut v333: u32 = v332.wrapping_add(535926272u32);
    let mut v334: u32 = v333 ^ 535926272u32;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 1982738944u32;
    let mut v337: u32 = v334.wrapping_add(991369487u32);
    let mut v338: u32 = v337.wrapping_sub(v336);
    let mut v339: u32 = v338 ^ 991369487u32;
    let mut v340: u32 = v267 ^ 247426337u32;
    let mut v341: u32 = v339 | v340;
    let mut v342: u64 = v341 as u64;
    let mut v343: u32 = v217 ^ 1306935138u32;
    let mut v344: u32 = v246 ^ 1899806020u32;
    let mut v345: u32 = v343 | v344;
    let mut v346: u64 = v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v347: u64 = prefix_read_sized::<8>(ctx, v346);
    let mut v348: u32 = v347 as u32;
    let mut v349: u32 = v348 ^ 50u32;
    let mut v350: u32 = v349 << 1 as u64;
    let mut v351: u32 = v350 & 65516u32;
    let mut v352: u32 = v349.wrapping_sub(v351);
    let mut v353: u32 = v352 << 16 as u64;
    let mut v354: u32 = v353.wrapping_add(3941990400u32);
    let mut v355: u32 = v354 ^ 3941990400u32;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 711589888u32;
    let mut v358: u32 = v355.wrapping_add(355820891u32);
    let mut v359: u32 = v358.wrapping_sub(v357);
    let mut v360: u32 = v267 << 8 as u64;
    let mut v361: u32 = v360 ^ 3211600128u32;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 3450976768u32;
    let mut v364: u32 = v361.wrapping_add(1725488584u32);
    let mut v365: u32 = v364.wrapping_sub(v363);
    let mut v366: u32 = v359 ^ 355820891u32;
    let mut v367: u32 = v365 ^ 1725488584u32;
    let mut v368: u32 = v366 | v367;
    let mut v369: u32 = v368 << 1 as u64;
    let mut v370: u32 = v369 & 2619827668u32;
    let mut v371: u32 = v368.wrapping_add(1309913834u32);
    let mut v372: u32 = v371.wrapping_sub(v370);
    let mut v373: u64 = v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v374: u64 = prefix_read_sized::<8>(ctx, v373);
    let mut v375: u32 = v374 as u32;
    let mut v376: u32 = v375 ^ 50u32;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 332u32;
    let mut v379: u32 = v376.wrapping_add(1083470758u32);
    let mut v380: u32 = v379.wrapping_sub(v378);
    let mut v381: u32 = v372 ^ 1309913834u32;
    let mut v382: u32 = v380 ^ 1083470758u32;
    let mut v383: u32 = v381 | v382;
    let mut v384: u32 = v383 << 1 as u64;
    let mut v385: u32 = v384 & 4038868u32;
    let mut v386: u32 = v383.wrapping_sub(v385);
    let mut v387: u32 = v386 << 8 as u64;
    let mut v388: u32 = v387.wrapping_add(2664458752u32);
    let mut v389: u32 = v388 ^ 2664458752u32;
    let mut v390: u32 = v389 << 1 as u64;
    let mut v391: u32 = v390 & 861135360u32;
    let mut v392: u32 = v389.wrapping_add(430567724u32);
    let mut v393: u32 = v392.wrapping_sub(v391);
    let mut v394: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v395: u64 = prefix_read_sized::<8>(ctx, v394);
    let mut v396: u64 = v395 & (4294967295 as u64);
    let mut v397: u64 = v396 ^ (50 as u64);
    let mut v398: u64 = v397 << 1 as u64;
    let mut v399: u64 = v398 & (4294967252 as u64);
    let mut v400: u64 = v397.wrapping_sub(v399);
    let mut v401: u32 = v400 as u32;
    let mut v402: u32 = v401.wrapping_add(1416172266u32);
    let mut v403: u32 = v393 ^ 430567724u32;
    let mut v404: u32 = v402 ^ 1416172266u32;
    let mut v405: u32 = v403 | v404;
    let mut v406: u64 = v405 as u64;
    let mut v407: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v408: u64 = prefix_read_sized::<8>(ctx, v407);
    let mut v409: u64 = v408
        .wrapping_add(2079 as u64);
    let mut v410: u64 = prefix_read_sized::<1>(ctx, v409);
    let mut v411: u64 = v410 & (255 as u64);
    let mut v412: u64 = v411 ^ (50 as u64);
    let mut v413: u64 = v412 << 1 as u64;
    let mut v414: u64 = v413 & (362 as u64);
    let mut v415: u64 = v412.wrapping_sub(v414);
    let mut v416: u32 = v415 as u32;
    let mut v417: u32 = v416.wrapping_add(936846517u32);
    let mut v418: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v419: u64 = prefix_read_sized::<8>(ctx, v418);
    let mut v420: u64 = v419
        .wrapping_add(539 as u64);
    let mut v421: u64 = prefix_read_sized::<1>(ctx, v420);
    let mut v422: u32 = v421 as u32;
    let mut v423: u32 = v422 & 255u32;
    let mut v424: u64 = v8
        .wrapping_add(18446744073709551384 as u64);
    let mut v425: u64 = prefix_read_sized::<8>(ctx, v424);
    let mut v426: u64 = v425
        .wrapping_add(4734 as u64);
    let mut v427: u64 = prefix_read_sized::<1>(ctx, v426);
    let mut v428: u32 = v427 as u32;
    let mut v429: u32 = v428 & 255u32;
    let mut v430: u32 = v429 ^ 50u32;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 104u32;
    let mut v433: u32 = v430.wrapping_sub(v432);
    let mut v434: u32 = v433 << 16 as u64;
    let mut v435: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v436: u64 = prefix_read_sized::<8>(ctx, v435);
    let mut v437: u64 = v436
        .wrapping_add(1601 as u64);
    let mut v438: u64 = prefix_read_sized::<1>(ctx, v437);
    let mut v439: u32 = v438 as u32;
    let mut v440: u32 = v439 & 255u32;
    let mut v441: u32 = v423 ^ 50u32;
    let mut v442: u32 = v441 << 1 as u64;
    let mut v443: u32 = v442 & 332u32;
    let mut v444: u32 = v441.wrapping_sub(v443);
    let mut v445: u32 = v444 << 8 as u64;
    let mut v446: u32 = v440 ^ 50u32;
    let mut v447: u32 = v446 << 1 as u64;
    let mut v448: u32 = v447 & 224u32;
    let mut v449: u32 = v446.wrapping_sub(v448);
    let mut v450: u32 = v434.wrapping_add(1681129472u32);
    let mut v451: u32 = v450 ^ 1681129472u32;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 559153152u32;
    let mut v454: u32 = v451.wrapping_add(1353342520u32);
    let mut v455: u32 = v454.wrapping_sub(v453);
    let mut v456: u32 = v445.wrapping_add(4101678592u32);
    let mut v457: u32 = v456 ^ 4101678592u32;
    let mut v458: u32 = v457 << 1 as u64;
    let mut v459: u32 = v458 & 1032614400u32;
    let mut v460: u32 = v457.wrapping_add(1590049043u32);
    let mut v461: u32 = v460.wrapping_sub(v459);
    let mut v462: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v463: u64 = prefix_read_sized::<8>(ctx, v462);
    let mut v464: u64 = v463
        .wrapping_add(683 as u64);
    let mut v465: u64 = prefix_read_sized::<1>(ctx, v464);
    let mut v466: u64 = v465 & (255 as u64);
    let mut v467: u32 = v449 << 16 as u64;
    let mut v468: u32 = v455 ^ 1353342520u32;
    let mut v469: u32 = v461 ^ 1590049043u32;
    let mut v470: u32 = v468 | v469;
    let mut v471: u32 = v470 << 1 as u64;
    let mut v472: u32 = v471 & 576521472u32;
    let mut v473: u32 = v470.wrapping_add(1362002560u32);
    let mut v474: u32 = v473.wrapping_sub(v472);
    let mut v475: u32 = v474 ^ 1362002560u32;
    let mut v476: u32 = v417 ^ 936846517u32;
    let mut v477: u32 = v475 | v476;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 6286768u32;
    let mut v480: u32 = v477.wrapping_sub(v479);
    let mut v481: u32 = v480 << 8 as u64;
    let mut v482: u32 = v481.wrapping_add(2952189952u32);
    let mut v483: u32 = v482 ^ 2952189952u32;
    let mut v484: u32 = v483 << 1 as u64;
    let mut v485: u32 = v484 & 395649024u32;
    let mut v486: u32 = v483.wrapping_add(197824613u32);
    let mut v487: u32 = v486.wrapping_sub(v485);
    let mut v488: u64 = v466 ^ (50 as u64);
    let mut v489: u64 = v488 << 1 as u64;
    let mut v490: u64 = v489 & (104 as u64);
    let mut v491: u64 = v488.wrapping_sub(v490);
    let mut v492: u32 = v491 as u32;
    let mut v493: u32 = v492.wrapping_add(1306593588u32);
    let mut v494: u32 = v487 ^ 197824613u32;
    let mut v495: u32 = v493 ^ 1306593588u32;
    let mut v496: u32 = v494 | v495;
    let mut v497: u64 = v496 as u64;
    let mut v498: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v499: u64 = prefix_read_sized::<8>(ctx, v498);
    let mut v500: u64 = v499
        .wrapping_add(5242 as u64);
    let mut v501: u64 = prefix_read_sized::<1>(ctx, v500);
    let mut v502: u32 = v501 as u32;
    let mut v503: u32 = v502 & 255u32;
    let mut v504: u32 = v467.wrapping_add(2523922432u32);
    let mut v505: u32 = v504 ^ 2523922432u32;
    let mut v506: u32 = v504 << 1 as u64;
    let mut v507: u32 = v506 & 16908288u32;
    let mut v508: u32 = v505.wrapping_add(1082215065u32);
    let mut v509: u32 = v508.wrapping_sub(v507);
    let mut v510: u32 = v417 << 8 as u64;
    let mut v511: u32 = v510 ^ 3609507072u32;
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 6978048u32;
    let mut v514: u32 = v511.wrapping_add(1077231001u32);
    let mut v515: u32 = v514.wrapping_sub(v513);
    let mut v516: u32 = v509 ^ 1082215065u32;
    let mut v517: u32 = v515 ^ 1077231001u32;
    let mut v518: u32 = v516 | v517;
    let mut v519: u32 = v518 << 1 as u64;
    let mut v520: u32 = v519 & 3611091468u32;
    let mut v521: u32 = v518.wrapping_add(1805545734u32);
    let mut v522: u32 = v521.wrapping_sub(v520);
    let mut v523: u32 = v503 ^ 50u32;
    let mut v524: u32 = v523 << 1 as u64;
    let mut v525: u32 = v524 & 180u32;
    let mut v526: u32 = v523.wrapping_add(583296090u32);
    let mut v527: u32 = v526.wrapping_sub(v525);
    let mut v528: u32 = v522 ^ 1805545734u32;
    let mut v529: u32 = v527 ^ 583296090u32;
    let mut v530: u32 = v528 | v529;
    let mut v531: u32 = v530 << 1 as u64;
    let mut v532: u32 = v531 & 16590504u32;
    let mut v533: u32 = v530.wrapping_sub(v532);
    let mut v534: u32 = v533 << 8 as u64;
    let mut v535: u32 = v534.wrapping_add(2123584512u32);
    let mut v536: u32 = v535 ^ 2123584512u32;
    let mut v537: u32 = v536 << 1 as u64;
    let mut v538: u32 = v537 & 73367552u32;
    let mut v539: u32 = v536.wrapping_add(36683811u32);
    let mut v540: u32 = v539.wrapping_sub(v538);
    let mut v541: u64 = v408
        .wrapping_add(5462 as u64);
    let mut v542: u64 = prefix_read_sized::<1>(ctx, v541);
    let mut v543: u32 = v542 as u32;
    let mut v544: u32 = v543 & 255u32;
    let mut v545: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v546: u64 = prefix_read_sized::<8>(ctx, v545);
    let mut v547: u64 = v546
        .wrapping_add(4954 as u64);
    let mut v548: u64 = prefix_read_sized::<1>(ctx, v547);
    let mut v549: u32 = v548 as u32;
    let mut v550: u32 = v549 & 255u32;
    let mut v551: u32 = v544 ^ 50u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 214u32;
    let mut v554: u32 = v551.wrapping_sub(v553);
    let mut v555: u32 = v554 << 16 as u64;
    let mut v556: u32 = v550 ^ 50u32;
    let mut v557: u32 = v556 << 1 as u64;
    let mut v558: u32 = v557 & 242u32;
    let mut v559: u32 = v556.wrapping_add(1522369657u32);
    let mut v560: u32 = v559.wrapping_sub(v558);
    let mut v561: u64 = v408
        .wrapping_add(372 as u64);
    let mut v562: u64 = prefix_read_sized::<1>(ctx, v561);
    let mut v563: u32 = v562 as u32;
    let mut v564: u32 = v563 & 255u32;
    let mut v565: u32 = v540 ^ 36683811u32;
    let mut v566: u32 = v560 ^ 1522369657u32;
    let mut v567: u32 = v565 | v566;
    let mut v568: u64 = v567 as u64;
    let mut v569: u32 = v564 ^ 50u32;
    let mut v570: u32 = v569 << 1 as u64;
    let mut v571: u32 = v570 & 304u32;
    let mut v572: u32 = v569.wrapping_sub(v571);
    let mut v573: u32 = v572 << 8 as u64;
    let mut v574: u32 = v555.wrapping_add(1651179520u32);
    let mut v575: u32 = v574 ^ 1651179520u32;
    let mut v576: u32 = v575 << 1 as u64;
    let mut v577: u32 = v576 & 336592896u32;
    let mut v578: u32 = v575.wrapping_add(1242066956u32);
    let mut v579: u32 = v578.wrapping_sub(v577);
    let mut v580: u32 = v573.wrapping_add(3757217792u32);
    let mut v581: u32 = v580 ^ 3757217792u32;
    let mut v582: u32 = v581 << 1 as u64;
    let mut v583: u32 = v582 & 1803563008u32;
    let mut v584: u32 = v581.wrapping_add(901781623u32);
    let mut v585: u32 = v584.wrapping_sub(v583);
    let mut v586: u64 = v499
        .wrapping_add(228 as u64);
    let mut v587: u64 = prefix_read_sized::<1>(ctx, v586);
    let mut v588: u32 = v587 as u32;
    let mut v589: u32 = v588 & 255u32;
    let mut v590: u32 = v579 ^ 1242066956u32;
    let mut v591: u32 = v585 ^ 901781623u32;
    let mut v592: u32 = v591 | v590;
    let mut v593: u32 = v592 << 1 as u64;
    let mut v594: u32 = v593 & 382284102u32;
    let mut v595: u32 = v592.wrapping_add(191142051u32);
    let mut v596: u32 = v595.wrapping_sub(v594);
    let mut v597: u32 = v589 ^ 50u32;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 60u32;
    let mut v600: u32 = v597.wrapping_add(1353709342u32);
    let mut v601: u32 = v600.wrapping_sub(v599);
    prefix_write_sized::<8>(ctx, v373, v408);
    let mut v603: u64 = v408
        .wrapping_add(175 as u64);
    let mut v604: u64 = prefix_read_sized::<1>(ctx, v603);
    let mut v605: u32 = v604 as u32;
    let mut v606: u32 = v605 & 255u32;
    let mut v607: u32 = v596 ^ 191142051u32;
    let mut v608: u32 = v601 ^ 1353709342u32;
    let mut v609: u32 = v607 | v608;
    let mut v610: u32 = v609 << 1 as u64;
    let mut v611: u32 = v610 & 961494u32;
    let mut v612: u32 = v609.wrapping_sub(v611);
    let mut v613: u32 = v612 << 8 as u64;
    let mut v614: u32 = v613.wrapping_add(2270554880u32);
    let mut v615: u32 = v614 ^ 2270554880u32;
    let mut v616: u32 = v615 << 1 as u64;
    let mut v617: u32 = v616 & 2688557568u32;
    let mut v618: u32 = v615.wrapping_add(1344278995u32);
    let mut v619: u32 = v618.wrapping_sub(v617);
    let mut v620: u32 = v606 ^ 50u32;
    let mut v621: u32 = v620 << 1 as u64;
    let mut v622: u32 = v621 & 132u32;
    let mut v623: u32 = 0u32.wrapping_sub(v622);
    let mut v624: u64 = v623 as u64;
    let mut v625: u32 = v620.wrapping_add(1823011650u32);
    let mut v626: u32 = v625.wrapping_sub(v622);
    let mut v627: u64 = prefix_read_sized::<8>(ctx, v158);
    let mut v628: u64 = v627 << 1 as u64;
    let mut v629: u64 = v628 & (4294967294 as u64);
    let mut v630: u64 = v627
        .wrapping_add(1865356320 as u64);
    let mut v631: u64 = v630 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v158, v631);
    let mut v633: u32 = v619 ^ 1344278995u32;
    let mut v634: u32 = v626 ^ 1823011650u32;
    let mut v635: u32 = v633 | v634;
    let mut v636: u64 = v635 as u64;
    let mut v637: u64 = prefix_read_sized::<4>(ctx, v307);
    let mut v638: u64 = v637 << 32 as u64;
    let mut v639: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v640: u64 = (v638 as i64 >> 30 as u64)
        as u64;
    let mut v641: u64 = v639.wrapping_add(v640);
    let mut v642: u64 = prefix_read_sized::<4>(ctx, v641);
    let mut v643: u64 = v642 << 32 as u64;
    let mut v644: u64 = (v643 as i64 >> 32 as u64)
        as u64;
    let mut v645: u64 = p1
        .wrapping_add(2943523 as u64);
    let mut v646: u64 = v645.wrapping_add(v644);
    let mut v647: u32 = v345 << 1 as u64;
    let mut v648: u64 = v647 as u64;
    let mut v649: u32 = v345.wrapping_add(1534550522u32);
    let mut v650: u64 = v649 as u64;
    let mut v651: u64 = v8
        .wrapping_add(18446744073709540672 as u64);
    prefix_write_sized::<8>(ctx, v651, v650);
    let mut v653: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v654: u64 = v653 << 1 as u64;
    let mut v655: u64 = v654 & (4294967294 as u64);
    let mut v656: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<4>(ctx, v656, v655);
    let mut v658: u32 = v341 << 1 as u64;
    let mut v659: u64 = v658 as u64;
    let mut v660: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<4>(ctx, v660, v659);
    let mut v662: u64 = v8
        .wrapping_add(18446744073709550208 as u64);
    prefix_write_sized::<8>(ctx, v662, v406);
    let mut v664: u32 = v405 << 1 as u64;
    let mut v665: u64 = v664 as u64;
    let mut v666: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<4>(ctx, v666, v665);
    let mut v668: u64 = v8
        .wrapping_add(18446744073709546952 as u64);
    prefix_write_sized::<8>(ctx, v668, v497);
    let mut v670: u32 = v496 << 1 as u64;
    let mut v671: u64 = v670 as u64;
    prefix_write_sized::<4>(ctx, v45, v671);
    let mut v673: u32 = v567 << 1 as u64;
    let mut v674: u64 = v673 as u64;
    prefix_write_sized::<4>(ctx, v52, v674);
    let mut v676: u64 = v8
        .wrapping_add(18446744073709546792 as u64);
    prefix_write_sized::<8>(ctx, v676, v636);
    let mut v678: u32 = v635 << 1 as u64;
    let mut v679: u32 = v678 ^ v635;
    let mut v680: u8 = ((v678 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v681: u8 = v678 as u8;
    let mut v682: u8 = (v681 as u64 >> 4 as u64)
        as u8;
    let mut v683: u8 = v682 ^ v681;
    let mut v684: u8 = (v683 as u64 >> 2 as u64)
        as u8;
    let mut v685: u8 = v684 ^ v683;
    let mut v686: u8 = (v685 as u64 >> 1 as u64)
        as u8;
    let mut v687: u8 = v686 ^ v685;
    let mut v688: u64 = v678 as u64;
    prefix_write_sized::<4>(ctx, v59, v688);
    let mut v690: u64 = p1
        .wrapping_add(2946016 as u64);
    let mut v691: u64 = v646.wrapping_sub(p1);
    *p0 = v688;
    *v1 = v646;
    *v2 = v674;
    *v4 = v644;
    *v5 = v624;
    *v6 = 1118349157 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v629;
    *v12 = v648;
    *v14 = v690;
    *v16 = v310;
    *v18 = v342;
    *v20 = v568;
    *v22 = v497;
    *v24 = v342;
    let mut v708: u32 = (v635 as u64 >> 31 as u64)
        as u32;
    let mut v709: u8 = v687 << 2 as u64;
    let mut v710: u8 = v709 & 4u8;
    let mut v711: u8 = v710 ^ 4u8;
    let mut v712: u32 = v711 as u32;
    let mut v713: u32 = v708 | v712;
    let mut v714: u64 = v713 as u64;
    let mut v715: u64 = (if v680 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v716: u32 = (v678 as u64 >> 24 as u64)
        as u32;
    let mut v717: u32 = v716 & 128u32;
    let mut v718: u64 = v717 as u64;
    let mut v719: u32 = (v679 as u64 >> 20 as u64)
        as u32;
    let mut v720: u32 = v719 & 2048u32;
    let mut v721: u64 = v720 as u64;
    let mut v722: u64 = v715 | v718;
    let mut v723: u64 = v722 | v721;
    let mut v724: u64 = v723 | v714;
    *v25 = v724;
    *v26 = 2245 as u64;
    return v691;
}
pub(crate) unsafe fn temari_spc_key_setup_2cf3e0(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v5 as u32;
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v25.wrapping_add(3176618140u32);
    let mut v28: u32 = v26.wrapping_add(2538296127u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_mul(125400505 as u64);
    let mut v31: u64 = v30 >> 40 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294958528u32);
    let mut v34: u32 = v28.wrapping_add(v33);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v27 ^ 3421353855u32;
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = *v16;
    let mut v39: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v35 << 2 as u64;
    let mut v42: u64 = v41.wrapping_add(v40);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u32 = v36.wrapping_add(1991962598u32);
    let mut v45: u32 = v27 << 1 as u64;
    let mut v46: u32 = v45 & 2547740414u32;
    let mut v47: u32 = v44.wrapping_add(v46);
    let mut v48: u64 = v47 as u64;
    let mut v49: u8 = ((v27 < 256 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u64 = v43 & (4294967295 as u64);
    let mut v51: u32 = v25.wrapping_add(3176617884u32);
    let mut v52: u8 = ((v51 < 4294967040 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = -(v52 as i32) as u64;
    let mut v54: u64 = v38.wrapping_add(v53);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u32 = v26.wrapping_add(2543238757u32);
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v57
        .wrapping_mul(125400505 as u64);
    let mut v59: u64 = v58 >> 40 as u64;
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = v60.wrapping_mul(4294958528u32);
    let mut v62: u32 = v56.wrapping_add(v61);
    let mut v63: u64 = v62 as u64;
    let mut v64: u32 = v38 as u32;
    let mut v65: u32 = v49 as u32;
    let mut v66: u32 = v64.wrapping_add(v65);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v63 << 2 as u64;
    let mut v69: u64 = v68.wrapping_add(v40);
    prefix_write_sized::<4>(ctx, v69, v50);
    let mut v71: u64 = v66 as i32 as u64;
    let mut v72: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v73: u64 = v71 << 2 as u64;
    let mut v74: u64 = v73.wrapping_add(v72);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v75 << 32 as u64;
    let mut v77: u64 = (v76 as i64 >> 32 as u64)
        as u64;
    let mut v78: u64 = v77.wrapping_add(v15);
    let mut v79: u8 = ((v78 < v77) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v80: u64 = v15 ^ v77;
    let mut v81: u64 = v80
        ^ (18446744073709551615 as u64);
    let mut v82: u64 = v78 ^ v77;
    let mut v83: u64 = v82 & v81;
    let mut v84: u8 = ((v78 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u8 = v78 as u8;
    let mut v86: u8 = (v85 as u64 >> 4 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    let mut v88: u8 = (v87 as u64 >> 2 as u64) as u8;
    let mut v89: u8 = v88 ^ v87;
    let mut v90: u8 = (v89 as u64 >> 1 as u64) as u8;
    let mut v91: u8 = v90 ^ v89;
    *p0 = v78;
    *v0 = v67;
    *v1 = v72;
    *v2 = v50;
    *v3 = v37;
    *v4 = v48;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v55;
    *v17 = v18;
    *v19 = v20;
    *v21 = v35;
    *v22 = v63;
    let mut v108: u8 = v91 << 2 as u64;
    let mut v109: u8 = v108 & 4u8;
    let mut v110: u8 = v79;
    let mut v111: u8 = v109 | v110;
    let mut v112: u8 = v111 ^ 4u8;
    let mut v113: u64 = v112 as u64;
    let mut v114: u64 = (if v84 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v115: u64 = v78 >> 56 as u64;
    let mut v116: u64 = v115 & (128 as u64);
    let mut v117: u64 = v83 >> 52 as u64;
    let mut v118: u64 = v117 & (2048 as u64);
    let mut v119: u64 = v116 | v114;
    let mut v120: u64 = v119 | v118;
    let mut v121: u64 = v120 | v113;
    *v23 = v121;
    *v24 = 2245 as u64;
    let mut v124: u64 = v78.wrapping_sub(p1);
    return v124;
}
pub(crate) unsafe fn temari_spc_key_setup_2cf48c(ctx: *mut super::prefix_context, 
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
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = v20
        .wrapping_add(4294967294 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v14 & (3730712640 as u64);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709546872 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_sub(v35);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v39);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709549904 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(1150335628 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v22
        .wrapping_add(1432934547 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709540808 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v16 & (3069101044 as u64);
    let mut v51: u64 = v10
        .wrapping_add(18446744073709540672 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52.wrapping_sub(v50);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v54);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709550208 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(1667633433 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v59);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709546952 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(1826743842 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v64);
    let mut v66: u64 = v24
        .wrapping_add(2022591886 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v10
        .wrapping_add(18446744073709540688 as u64);
    prefix_write_sized::<8>(ctx, v68, v67);
    let mut v70: u64 = v10
        .wrapping_add(18446744073709546792 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v71
        .wrapping_add(931504713 as u64);
    let mut v73: u64 = v72 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v70, v73);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709550528 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v76 & (2300671256 as u64);
    prefix_write_sized::<4>(ctx, v75, v77);
    let mut v79: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & (2865869094 as u64);
    prefix_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & (3335266866 as u64);
    prefix_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (3653487684 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v92 & (4045183772 as u64);
    prefix_write_sized::<4>(ctx, v91, v93);
    let mut v95: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v96 & (1863009426 as u64);
    prefix_write_sized::<4>(ctx, v95, v97);
    let mut v99: u64 = v20 << 32 as u64;
    let mut v100: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v101: u64 = (v99 as i64 >> 30 as u64)
        as u64;
    let mut v102: u64 = v100.wrapping_add(v101);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 << 32 as u64;
    let mut v105: u64 = (v104 as i64 >> 32 as u64)
        as u64;
    let mut v106: u64 = p1
        .wrapping_add(2946188 as u64);
    let mut v107: u64 = v105.wrapping_add(v106);
    let mut v108: u8 = ((v107 < v106) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v109: u64 = (18446744073706605427 as u64)
        .wrapping_sub(p1);
    let mut v110: u64 = v109 ^ v105;
    let mut v111: u64 = v107 ^ v106;
    let mut v112: u64 = v111 & v110;
    let mut v113: u8 = ((v107 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v114: u8 = v107 as u8;
    let mut v115: u8 = (v114 as u64 >> 4 as u64)
        as u8;
    let mut v116: u8 = v115 ^ v114;
    let mut v117: u8 = (v116 as u64 >> 2 as u64)
        as u8;
    let mut v118: u8 = v117 ^ v116;
    let mut v119: u8 = (v118 as u64 >> 1 as u64)
        as u8;
    let mut v120: u8 = v119 ^ v118;
    let mut v121: u64 = v107.wrapping_sub(p1);
    *p0 = v105;
    *v0 = v1;
    *v2 = v107;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v35;
    *v15 = v50;
    *v17 = v18;
    *v19 = v20;
    *v21 = 941335798 as u64;
    *v23 = v67;
    *v25 = v26;
    *v27 = v28;
    let mut v138: u8 = v120 << 2 as u64;
    let mut v139: u8 = v138 & 4u8;
    let mut v140: u8 = v108;
    let mut v141: u8 = v139 | v140;
    let mut v142: u8 = v141 ^ 4u8;
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = (if v113 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v145: u64 = v107 >> 56 as u64;
    let mut v146: u64 = v145 & (128 as u64);
    let mut v147: u64 = v112 >> 52 as u64;
    let mut v148: u64 = v147 & (2048 as u64);
    let mut v149: u64 = v146 | v144;
    let mut v150: u64 = v149 | v148;
    let mut v151: u64 = v150 | v143;
    *v29 = v151;
    *v30 = 2245 as u64;
    return v121;
}
pub(crate) unsafe fn temari_spc_key_setup_2cf590(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: u32 = v5 as u32;
    let mut v7: u32 = v6.wrapping_mul(5621u32);
    let mut v8: u32 = v7.wrapping_add(177381974u32);
    let mut v9: u64 = v8 as u64;
    let mut v10: u64 = v9
        .wrapping_mul(2859588109 as u64);
    let mut v11: u64 = v10 >> 44 as u64;
    let mut v12: u32 = v11 as u32;
    let mut v13: u32 = v12.wrapping_mul(4294961144u32);
    let mut v14: u32 = v13.wrapping_add(v8);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u64 = v17.wrapping_add(v15);
    let mut v19: u64 = prefix_read_sized::<1>(ctx, v18);
    let mut v20: u64 = v19 & (255 as u64);
    let mut v21: u64 = v20 ^ (1270804317 as u64);
    let mut v22: u64 = v19 << 1 as u64;
    let mut v23: u64 = v22 & (222 as u64);
    let mut v24: u64 = v23 ^ (68 as u64);
    let mut v25: u64 = v24.wrapping_add(v21);
    let mut v26: u32 = v25 as u32;
    let mut v27: u32 = v26.wrapping_mul(6419u32);
    let mut v28: u32 = v27.wrapping_add(3156351721u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_mul(125400505 as u64);
    let mut v31: u64 = v30 >> 40 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294958528u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v35 << 2 as u64;
    let mut v41: u64 = v40.wrapping_add(v37);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v44
        .wrapping_add(4643 as u64);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v46 & (255 as u64);
    let mut v48: u64 = v1
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v42 & (255 as u64);
    let mut v51: u64 = v50 ^ (183 as u64);
    let mut v52: u64 = v51 << 1 as u64;
    let mut v53: u64 = v52 & (338 as u64);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55.wrapping_add(947210665u32);
    let mut v57: u32 = v56 ^ 7435176u32;
    let mut v58: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(3581 as u64);
    let mut v61: u64 = prefix_read_sized::<1>(ctx, v60);
    let mut v62: u64 = v17
        .wrapping_add(1108 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u32 = v57 << 1 as u64;
    let mut v68: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(3376 as u64);
    let mut v71: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v72: u64 = v71 & (255 as u64);
    let mut v73: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u32 = v42 as u32;
    let mut v76: u32 = (v75 as u64 >> 8 as u64)
        as u32;
    let mut v77: u32 = v76 & 255u32;
    let mut v78: u32 = v77 ^ 152u32;
    let mut v79: u32 = v67 & 1074289730u32;
    let mut v80: u32 = v78 << 1 as u64;
    let mut v81: u32 = v80 & 352u32;
    let mut v82: u32 = v78.wrapping_add(2129580464u32);
    let mut v83: u32 = v82.wrapping_sub(v81);
    let mut v84: u64 = v17
        .wrapping_add(3012 as u64);
    let mut v85: u64 = prefix_read_sized::<1>(ctx, v84);
    let mut v86: u64 = v85 & (255 as u64);
    let mut v87: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v87, v86);
    let mut v89: u32 = v83 ^ 1051494325u32;
    let mut v90: u32 = v57.wrapping_add(620752417u32);
    let mut v91: u32 = v90.wrapping_sub(v79);
    let mut v92: u32 = v89 << 1 as u64;
    let mut v93: u32 = v92 & 8658804u32;
    let mut v94: u32 = v91 ^ 486266019u32;
    let mut v95: u32 = v89.wrapping_add(628297658u32);
    let mut v96: u32 = v95.wrapping_sub(v93);
    let mut v97: u32 = v94.wrapping_mul(5621u32);
    let mut v98: u32 = v96 ^ 1697733112u32;
    let mut v99: u32 = v94.wrapping_mul(11242u32);
    let mut v100: u32 = (v75 as u64 >> 16 as u64)
        as u32;
    let mut v101: u32 = v100 & 255u32;
    let mut v102: u32 = v101 ^ 24u32;
    let mut v103: u32 = (v75 as u64 >> 15 as u64)
        as u32;
    let mut v104: u32 = v97 ^ 4154948847u32;
    let mut v105: u32 = v103 & 330u32;
    let mut v106: u32 = v98.wrapping_mul(5621u32);
    let mut v107: u32 = v99 & 1867446750u32;
    let mut v108: u32 = v98.wrapping_mul(11242u32);
    let mut v109: u32 = v102.wrapping_sub(v105);
    let mut v110: u32 = v109.wrapping_add(377677221u32);
    let mut v111: u32 = v110 ^ 126543175u32;
    let mut v112: u32 = v104.wrapping_add(172046907u32);
    let mut v113: u32 = v112.wrapping_add(v107);
    let mut v114: u32 = v111 << 1 as u64;
    let mut v115: u32 = v114 & 33557972u32;
    let mut v116: u32 = v106 ^ 935066741u32;
    let mut v117: u32 = v111.wrapping_add(669331178u32);
    let mut v118: u32 = v117.wrapping_sub(v115);
    let mut v119: u32 = v118 ^ 921513727u32;
    let mut v120: u32 = v119.wrapping_mul(5621u32);
    let mut v121: u32 = v108 & 1870133482u32;
    let mut v122: u32 = v120 ^ 4003673983u32;
    let mut v123: u32 = v119.wrapping_mul(11242u32);
    let mut v124: u32 = v123 & 1564897022u32;
    let mut v125: u32 = v121.wrapping_add(3391929013u32);
    let mut v126: u32 = v125.wrapping_add(v116);
    let mut v127: u32 = v122.wrapping_add(323321771u32);
    let mut v128: u32 = v127.wrapping_add(v124);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v129
        .wrapping_mul(2859588109 as u64);
    let mut v131: u64 = v130 >> 44 as u64;
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v132.wrapping_mul(4294961144u32);
    let mut v134: u32 = v133.wrapping_add(v128);
    let mut v135: u64 = v134 as u64;
    let mut v136: u32 = (v75 as u64 >> 24 as u64)
        as u32;
    let mut v137: u32 = v136 ^ 77u32;
    let mut v138: u32 = v137.wrapping_mul(5621u32);
    let mut v139: u64 = v113 as u64;
    let mut v140: u64 = v139
        .wrapping_mul(2859588109 as u64);
    let mut v141: u32 = v138 ^ 4261412607u32;
    let mut v142: u32 = v137.wrapping_mul(11242u32);
    let mut v143: u32 = v142 & 4193790u32;
    let mut v144: u64 = v140 >> 44 as u64;
    let mut v145: u32 = v141.wrapping_add(65583147u32);
    let mut v146: u32 = v145.wrapping_add(v143);
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v147
        .wrapping_mul(2859588109 as u64);
    let mut v149: u64 = v148 >> 44 as u64;
    let mut v150: u32 = v144 as u32;
    let mut v151: u32 = v150.wrapping_mul(4294961144u32);
    let mut v152: u32 = v149 as u32;
    let mut v153: u32 = v152.wrapping_mul(4294961144u32);
    let mut v154: u32 = v153.wrapping_add(v146);
    let mut v155: u64 = v154 as u64;
    let mut v156: u64 = v44
        .wrapping_add(2443 as u64);
    let mut v157: u64 = prefix_read_sized::<1>(ctx, v156);
    let mut v158: u64 = v157 & (255 as u64);
    let mut v159: u64 = v1
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, v159, v158);
    let mut v161: u32 = v151.wrapping_add(v113);
    let mut v162: u64 = v161 as u64;
    let mut v163: u64 = v126 as u64;
    let mut v164: u64 = v163
        .wrapping_mul(2859588109 as u64);
    let mut v165: u64 = v164 >> 44 as u64;
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166.wrapping_mul(4294961144u32);
    let mut v168: u32 = v167.wrapping_add(v126);
    let mut v169: u64 = v168 as u64;
    let mut v170: u64 = v17.wrapping_add(v135);
    let mut v171: u64 = prefix_read_sized::<1>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = v172 & 255u32;
    let mut v174: u64 = v17.wrapping_add(v155);
    let mut v175: u64 = prefix_read_sized::<1>(ctx, v174);
    let mut v176: u32 = v175 as u32;
    let mut v177: u32 = v176 & 255u32;
    let mut v178: u32 = v177 ^ 50u32;
    let mut v179: u32 = v178 << 1 as u64;
    let mut v180: u32 = v179 & 132u32;
    let mut v181: u32 = v178.wrapping_sub(v180);
    let mut v182: u32 = v173 ^ 50u32;
    let mut v183: u32 = v181 << 16 as u64;
    let mut v184: u32 = v182 << 1 as u64;
    let mut v185: u32 = v184 & 292u32;
    let mut v186: u32 = v182.wrapping_sub(v185);
    let mut v187: u64 = v17.wrapping_add(v162);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u64 = v188 & (255 as u64);
    let mut v190: u32 = v186 << 8 as u64;
    let mut v191: u32 = v183.wrapping_add(1564606464u32);
    let mut v192: u32 = v191 ^ 1564606464u32;
    let mut v193: u64 = v189 ^ (50 as u64);
    let mut v194: u32 = v192 << 1 as u64;
    let mut v195: u32 = v194 & 128319488u32;
    let mut v196: u32 = v192.wrapping_add(1137957274u32);
    let mut v197: u32 = v196.wrapping_sub(v195);
    let mut v198: u32 = v190.wrapping_add(1527026176u32);
    let mut v199: u32 = v198 ^ 1527026176u32;
    let mut v200: u32 = v199 << 1 as u64;
    let mut v201: u32 = v200 & 834136064u32;
    let mut v202: u32 = v199.wrapping_add(417068281u32);
    let mut v203: u32 = v202.wrapping_sub(v201);
    let mut v204: u64 = v193 << 1 as u64;
    let mut v205: u32 = v197 ^ 1137957274u32;
    let mut v206: u32 = v203 ^ 417068281u32;
    let mut v207: u32 = v205 | v206;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 3504711374u32;
    let mut v210: u64 = v17.wrapping_add(v169);
    let mut v211: u64 = prefix_read_sized::<1>(ctx, v210);
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 & 255u32;
    let mut v214: u32 = v213 ^ 50u32;
    let mut v215: u32 = v207.wrapping_add(1752355687u32);
    let mut v216: u32 = v215.wrapping_sub(v209);
    let mut v217: u32 = v212 << 1 as u64;
    let mut v218: u32 = v217 & 138u32;
    let mut v219: u64 = v204 & (330 as u64);
    let mut v220: u32 = v214.wrapping_sub(v218);
    let mut v221: u32 = v220.wrapping_add(840593733u32);
    let mut v222: u32 = v216 ^ 1752355687u32;
    let mut v223: u32 = v221 ^ 840593733u32;
    let mut v224: u32 = v222 | v223;
    let mut v225: u32 = v224 << 1 as u64;
    let mut v226: u32 = v225 & 13482178u32;
    let mut v227: u64 = v193.wrapping_sub(v219);
    let mut v228: u32 = v227 as u32;
    let mut v229: u32 = v228.wrapping_add(770552997u32);
    let mut v230: u32 = v224.wrapping_sub(v226);
    let mut v231: u32 = v230 << 8 as u64;
    let mut v232: u32 = v231.wrapping_add(1725718784u32);
    let mut v233: u32 = v232 ^ 1725718784u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 105866752u32;
    let mut v236: u32 = v233.wrapping_add(52933472u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u32 = v6.wrapping_mul(6419u32);
    let mut v239: u32 = v238.wrapping_add(620714108u32);
    let mut v240: u64 = v239 as u64;
    let mut v241: u64 = v240
        .wrapping_mul(125400505 as u64);
    let mut v242: u64 = v17
        .wrapping_add(4620 as u64);
    let mut v243: u64 = prefix_read_sized::<1>(ctx, v242);
    let mut v244: u64 = v241 >> 40 as u64;
    let mut v245: u32 = v244 as u32;
    let mut v246: u32 = v245.wrapping_mul(4294958528u32);
    let mut v247: u32 = v246.wrapping_add(v239);
    let mut v248: u64 = v247 as u64;
    let mut v249: u32 = v237 ^ 52933472u32;
    let mut v250: u32 = v229 ^ 770552997u32;
    let mut v251: u32 = v249 | v250;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u64 = v17
        .wrapping_add(2132 as u64);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u32 = v252 & 2615131752u32;
    let mut v256: u32 = v251.wrapping_add(1307565876u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u64 = v257 as u64;
    let mut v259: u64 = v17
        .wrapping_add(1305 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v262: u64 = prefix_read_sized::<8>(ctx, v261);
    let mut v263: u64 = v262
        .wrapping_add(1988 as u64);
    let mut v264: u64 = prefix_read_sized::<1>(ctx, v263);
    let mut v265: u64 = v264 & (255 as u64);
    let mut v266: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v266, v265);
    let mut v268: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v269: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v270: u64 = v269
        .wrapping_add(2079 as u64);
    let mut v271: u64 = prefix_read_sized::<1>(ctx, v270);
    let mut v272: u64 = v271 & (255 as u64);
    let mut v273: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v273, v272);
    let mut v275: u64 = v1
        .wrapping_add(18446744073709551008 as u64);
    let mut v276: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v277: u64 = v276
        .wrapping_add(2314 as u64);
    let mut v278: u64 = prefix_read_sized::<1>(ctx, v277);
    let mut v279: u64 = v278 & (255 as u64);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<8>(ctx, v280, v279);
    let mut v282: u64 = v17
        .wrapping_add(2587 as u64);
    let mut v283: u64 = prefix_read_sized::<1>(ctx, v282);
    let mut v284: u64 = v283 & (255 as u64);
    let mut v285: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v285, v284);
    let mut v287: u64 = v1
        .wrapping_add(18446744073709551384 as u64);
    let mut v288: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v289: u64 = v288
        .wrapping_add(4734 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u64 = v290 & (255 as u64);
    let mut v292: u64 = v1
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v292, v291);
    let mut v294: u64 = v17
        .wrapping_add(577 as u64);
    let mut v295: u64 = prefix_read_sized::<1>(ctx, v294);
    let mut v296: u64 = v295 & (255 as u64);
    let mut v297: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v297, v296);
    let mut v299: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v300: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v301: u64 = v300
        .wrapping_add(3065 as u64);
    let mut v302: u64 = prefix_read_sized::<1>(ctx, v301);
    let mut v303: u64 = v302 & (255 as u64);
    let mut v304: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<8>(ctx, v304, v303);
    let mut v306: u64 = v17
        .wrapping_add(1070 as u64);
    let mut v307: u64 = prefix_read_sized::<1>(ctx, v306);
    let mut v308: u64 = v59
        .wrapping_add(3892 as u64);
    let mut v309: u64 = prefix_read_sized::<1>(ctx, v308);
    let mut v310: u64 = v309 & (255 as u64);
    let mut v311: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v311, v310);
    let mut v313: u64 = v288
        .wrapping_add(1328 as u64);
    let mut v314: u64 = prefix_read_sized::<1>(ctx, v313);
    let mut v315: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v316: u64 = prefix_read_sized::<8>(ctx, v315);
    let mut v317: u64 = v316
        .wrapping_add(501 as u64);
    let mut v318: u64 = prefix_read_sized::<1>(ctx, v317);
    let mut v319: u64 = v318 & (255 as u64);
    let mut v320: u64 = v1
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v320, v319);
    let mut v322: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v322, v17);
    let mut v324: u64 = v17
        .wrapping_add(979 as u64);
    let mut v325: u64 = prefix_read_sized::<1>(ctx, v324);
    let mut v326: u64 = v44
        .wrapping_add(5705 as u64);
    let mut v327: u64 = prefix_read_sized::<1>(ctx, v326);
    let mut v328: u64 = v59
        .wrapping_add(5993 as u64);
    let mut v329: u64 = prefix_read_sized::<1>(ctx, v328);
    let mut v330: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v331: u64 = v248 << 2 as u64;
    let mut v332: u64 = v330.wrapping_add(v331);
    prefix_write_sized::<4>(ctx, v332, v258);
    let mut v334: u64 = v5 & (4294967295 as u64);
    let mut v335: u8 = ((v334 == (941336053 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v336: u64 = v5.wrapping_add(1 as u64);
    let mut v337: u64 = v336 & (4294967295 as u64);
    let mut v338: u64 = v329 & (255 as u64);
    let mut v339: u64 = v327 & (255 as u64);
    let mut v340: u64 = v325 & (255 as u64);
    let mut v341: u64 = v314 & (255 as u64);
    let mut v342: u64 = v307 & (255 as u64);
    let mut v343: u64 = v260 & (255 as u64);
    let mut v344: u64 = v254 & (255 as u64);
    let mut v345: u64 = v243 & (255 as u64);
    let mut v346: u64 = v61 & (255 as u64);
    let mut v347: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v348: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v349: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v350: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v351: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v352: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v353: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v354: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v355: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v356: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v357: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v358: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v359: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v360: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v361: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v362: u64 = prefix_read_sized::<8>(ctx, v361);
    let mut v363: u32 = v362 as u32;
    let mut v364: u32 = v335 as u32;
    let mut v365: u32 = v363.wrapping_sub(v364);
    let mut v366: u64 = v365 as u64;
    prefix_write_sized::<8>(ctx, v361, v366);
    let mut v368: u32 = v363.wrapping_add(v364);
    let mut v369: u64 = v368 as i32 as u64;
    let mut v370: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v371: u64 = v369 << 2 as u64;
    let mut v372: u64 = v371.wrapping_add(v370);
    let mut v373: u64 = prefix_read_sized::<4>(ctx, v372);
    let mut v374: u64 = v373 << 32 as u64;
    let mut v375: u64 = (v374 as i64 >> 32 as u64)
        as u64;
    let mut v376: u64 = p1
        .wrapping_add(2946448 as u64);
    let mut v377: u64 = v375.wrapping_add(v376);
    let mut v378: u8 = ((v377 < v375) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v379: u64 = (18446744073706605167 as u64)
        .wrapping_sub(p1);
    let mut v380: u64 = v379 ^ v375;
    let mut v381: u64 = v377 ^ v375;
    let mut v382: u64 = v381 & v380;
    let mut v383: u8 = ((v377 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v384: u8 = v377 as u8;
    let mut v385: u8 = (v384 as u64 >> 4 as u64)
        as u8;
    let mut v386: u8 = v385 ^ v384;
    let mut v387: u8 = (v386 as u64 >> 2 as u64)
        as u8;
    let mut v388: u8 = v387 ^ v386;
    let mut v389: u8 = (v388 as u64 >> 1 as u64)
        as u8;
    let mut v390: u8 = v389 ^ v388;
    *p0 = v345;
    *v360 = v366;
    *v359 = v376;
    *v358 = v377;
    *v357 = v344;
    *v356 = v370;
    *v0 = v1;
    *v2 = v3;
    *v355 = v341;
    *v354 = v340;
    *v353 = v342;
    *v352 = v338;
    *v4 = v337;
    *v351 = v346;
    *v350 = v339;
    *v349 = v343;
    let mut v407: u8 = v390 << 2 as u64;
    let mut v408: u8 = v407 & 4u8;
    let mut v409: u8 = v378;
    let mut v410: u8 = v408 | v409;
    let mut v411: u8 = v410 ^ 4u8;
    let mut v412: u64 = v411 as u64;
    let mut v413: u64 = (if v383 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v414: u64 = v377 >> 56 as u64;
    let mut v415: u64 = v414 & (128 as u64);
    let mut v416: u64 = v382 >> 52 as u64;
    let mut v417: u64 = v416 & (2048 as u64);
    let mut v418: u64 = v415 | v413;
    let mut v419: u64 = v418 | v417;
    let mut v420: u64 = v419 | v412;
    *v348 = v420;
    *v347 = 2245 as u64;
    let mut v423: u64 = v377.wrapping_sub(p1);
    return v423;
}
