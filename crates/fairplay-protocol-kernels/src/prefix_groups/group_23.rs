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

pub type int8_t = i8;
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
pub(crate) unsafe fn temari_spc_key_setup_2c84c9(ctx: *mut super::prefix_context, 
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
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v21: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v22: u64 = v21
        .wrapping_add(5227 as u64);
    let mut v23: u64 = prefix_read_sized::<1>(ctx, v22);
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24 & 255u32;
    let mut v26: u32 = v25 ^ 50u32;
    let mut v27: u32 = v26 << 1 as u64;
    let mut v28: u32 = v27 & 478u32;
    let mut v29: u32 = v26.wrapping_sub(v28);
    let mut v30: u32 = v29 << 16 as u64;
    let mut v31: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(1457 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35 & 255u32;
    let mut v37: u64 = v21
        .wrapping_add(1290 as u64);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39 & 255u32;
    let mut v41: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(1601 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45 & 255u32;
    let mut v47: u64 = v42.wrapping_add(61 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(5098 as u64);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u32 = v53 as u32;
    let mut v55: u32 = v54 & 255u32;
    let mut v56: u64 = v42
        .wrapping_add(2663 as u64);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u64 = v57 & (255 as u64);
    let mut v59: u32 = v36 ^ 50u32;
    let mut v60: u32 = v59 << 1 as u64;
    let mut v61: u32 = v60 & 226u32;
    let mut v62: u32 = v59.wrapping_sub(v61);
    let mut v63: u32 = v62.wrapping_add(546805361u32);
    let mut v64: u64 = v63 as u64;
    let mut v65: u64 = v6
        .wrapping_add(18446744073709550520 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v58 ^ (50 as u64);
    let mut v68: u64 = v67 << 1 as u64;
    let mut v69: u64 = v68 & (118 as u64);
    let mut v70: u64 = v67.wrapping_sub(v69);
    let mut v71: u32 = v46 ^ 50u32;
    let mut v72: u32 = v71 << 1 as u64;
    let mut v73: u32 = v72 & 38u32;
    let mut v74: u32 = v71.wrapping_sub(v73);
    let mut v75: u32 = v74.wrapping_add(307603219u32);
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u32 = v55 ^ 50u32;
    let mut v80: u32 = v55 << 1 as u64;
    let mut v81: u32 = v80 & 410u32;
    let mut v82: u32 = v79.wrapping_sub(v81);
    let mut v83: u32 = v82 << 8 as u64;
    let mut v84: u32 = v30.wrapping_add(3706650624u32);
    let mut v85: u32 = v84 ^ 3706650624u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 1555169280u32;
    let mut v88: u32 = v85.wrapping_add(777640881u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v83.wrapping_add(3414084864u32);
    let mut v91: u32 = v90 ^ 3414084864u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 401768448u32;
    let mut v94: u32 = v91.wrapping_add(1274626270u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u32 = v89 ^ 777640881u32;
    let mut v97: u32 = v95 ^ 1274626270u32;
    let mut v98: u32 = v97 | v96;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 251918204u32;
    let mut v101: u32 = v98.wrapping_add(1199700926u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u32 = v40 ^ 50u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104 & 350u32;
    let mut v106: u32 = v103.wrapping_add(1530275759u32);
    let mut v107: u32 = v106.wrapping_sub(v105);
    let mut v108: u32 = v102 ^ 1199700926u32;
    let mut v109: u32 = v107 ^ 1530275759u32;
    let mut v110: u32 = v108 | v109;
    let mut v111: u32 = v110 << 1 as u64;
    let mut v112: u32 = v111 & 12399928u32;
    let mut v113: u32 = v110.wrapping_sub(v112);
    let mut v114: u32 = v113 << 8 as u64;
    let mut v115: u32 = v114.wrapping_add(1587190784u32);
    let mut v116: u32 = v115 ^ 1587190784u32;
    let mut v117: u32 = v116 << 1 as u64;
    let mut v118: u32 = v117 & 2933594624u32;
    let mut v119: u32 = v116.wrapping_add(1466797452u32);
    let mut v120: u32 = v119.wrapping_sub(v118);
    let mut v121: u32 = v63 << 16 as u64;
    let mut v122: u32 = v121 ^ 2523987968u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 1448083456u32;
    let mut v125: u32 = v122.wrapping_add(1797789963u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u32 = v70 as u32;
    let mut v128: u32 = v127.wrapping_add(804775995u32);
    let mut v129: u32 = v128 << 8 as u64;
    let mut v130: u32 = v129 ^ 4159191808u32;
    let mut v131: u32 = v130 << 1 as u64;
    let mut v132: u32 = v131 & 1952126976u32;
    let mut v133: u32 = v130.wrapping_add(976063581u32);
    let mut v134: u32 = v133.wrapping_sub(v132);
    let mut v135: u32 = v126 ^ 1797789963u32;
    let mut v136: u32 = v134 ^ 976063581u32;
    let mut v137: u32 = v136 | v135;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 1622139388u32;
    let mut v140: u32 = v137.wrapping_add(811069694u32);
    let mut v141: u32 = v140.wrapping_sub(v139);
    let mut v142: u32 = v141 ^ 811069694u32;
    let mut v143: u32 = v75 ^ 307603219u32;
    let mut v144: u32 = v142 | v143;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 13105604u32;
    let mut v147: u32 = v144.wrapping_sub(v146);
    let mut v148: u32 = v147 << 8 as u64;
    let mut v149: u64 = v49 ^ (50 as u64);
    let mut v150: u64 = v149 << 1 as u64;
    let mut v151: u64 = v150 & (324 as u64);
    let mut v152: u64 = v149.wrapping_sub(v151);
    let mut v153: u32 = v152 as u32;
    let mut v154: u32 = v153.wrapping_add(684059810u32);
    let mut v155: u32 = v120 ^ 1466797452u32;
    let mut v156: u32 = v154 ^ 684059810u32;
    let mut v157: u32 = v155 | v156;
    let mut v158: u64 = v157 as u64;
    let mut v159: u64 = v6
        .wrapping_add(18446744073709549896 as u64);
    prefix_write_sized::<8>(ctx, v159, v158);
    let mut v161: u32 = v148.wrapping_add(3825000960u32);
    let mut v162: u32 = v161 ^ 3825000960u32;
    let mut v163: u32 = v162 << 1 as u64;
    let mut v164: u32 = v163 & 2757860352u32;
    let mut v165: u32 = v162.wrapping_add(1378930263u32);
    let mut v166: u32 = v165.wrapping_sub(v164);
    let mut v167: u64 = v32
        .wrapping_add(1199 as u64);
    let mut v168: u64 = prefix_read_sized::<1>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169 & 255u32;
    let mut v171: u64 = v21
        .wrapping_add(4218 as u64);
    let mut v172: u64 = prefix_read_sized::<1>(ctx, v171);
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173 & 255u32;
    let mut v175: u32 = v170 ^ 50u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 344u32;
    let mut v178: u32 = v175.wrapping_sub(v177);
    let mut v179: u32 = v178 << 16 as u64;
    let mut v180: u32 = v174 ^ 50u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 208u32;
    let mut v183: u32 = v180.wrapping_sub(v182);
    let mut v184: u32 = v183 << 8 as u64;
    let mut v185: u64 = v6
        .wrapping_add(18446744073709551384 as u64);
    let mut v186: u64 = prefix_read_sized::<8>(ctx, v185);
    let mut v187: u64 = v186
        .wrapping_add(1032 as u64);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u32 = v188 as u32;
    let mut v190: u32 = v189 & 255u32;
    let mut v191: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v193: u64 = v192
        .wrapping_add(5265 as u64);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 & 255u32;
    let mut v197: u32 = v190 ^ 50u32;
    let mut v198: u32 = v190 << 1 as u64;
    let mut v199: u32 = v198 & 266u32;
    let mut v200: u32 = v197.wrapping_add(1335078789u32);
    let mut v201: u32 = v200.wrapping_sub(v199);
    let mut v202: u64 = v201 as u64;
    let mut v203: u64 = v6
        .wrapping_add(18446744073709550456 as u64);
    prefix_write_sized::<8>(ctx, v203, v202);
    let mut v205: u32 = v196 ^ 50u32;
    let mut v206: u32 = v196 << 1 as u64;
    let mut v207: u32 = v206 & 258u32;
    let mut v208: u32 = v205.wrapping_sub(v207);
    let mut v209: u32 = v208.wrapping_add(275152769u32);
    let mut v210: u32 = v179.wrapping_add(1387003904u32);
    let mut v211: u32 = v210 ^ 1387003904u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 851574784u32;
    let mut v214: u32 = v211.wrapping_add(1499570611u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v184.wrapping_add(2708760576u32);
    let mut v217: u32 = v216 ^ 2708760576u32;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 1461499904u32;
    let mut v220: u32 = v217.wrapping_add(1804491942u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u64 = v42
        .wrapping_add(3452 as u64);
    let mut v223: u64 = prefix_read_sized::<1>(ctx, v222);
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224 & 255u32;
    let mut v226: u32 = v215 ^ 1499570611u32;
    let mut v227: u32 = v221 ^ 1804491942u32;
    let mut v228: u32 = v227 | v226;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 205488046u32;
    let mut v231: u32 = v228.wrapping_add(1176485847u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u32 = v225 ^ 50u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 252u32;
    let mut v236: u32 = v233.wrapping_add(850725502u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u32 = v232 ^ 1176485847u32;
    let mut v239: u32 = v237 ^ 850725502u32;
    let mut v240: u32 = v238 | v239;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 9026550u32;
    let mut v243: u32 = v240.wrapping_sub(v242);
    let mut v244: u64 = v192
        .wrapping_add(448 as u64);
    let mut v245: u64 = prefix_read_sized::<1>(ctx, v244);
    let mut v246: u32 = v245 as u32;
    let mut v247: u32 = v246 & 255u32;
    let mut v248: u32 = v247 ^ 50u32;
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249 & 436u32;
    let mut v251: u32 = v248.wrapping_sub(v250);
    let mut v252: u32 = v209 << 16 as u64;
    let mut v253: u32 = v252 ^ 2139160576u32;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 2939682816u32;
    let mut v256: u32 = v253.wrapping_add(1469848459u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u32 = v251 << 8 as u64;
    let mut v259: u32 = v258.wrapping_add(1567742464u32);
    let mut v260: u32 = v259 ^ 1567742464u32;
    let mut v261: u32 = v260 << 1 as u64;
    let mut v262: u32 = v261 & 1925198848u32;
    let mut v263: u32 = v260.wrapping_add(962599498u32);
    let mut v264: u32 = v263.wrapping_sub(v262);
    let mut v265: u32 = v257 ^ 1469848459u32;
    let mut v266: u32 = v264 ^ 962599498u32;
    let mut v267: u32 = v266 | v265;
    let mut v268: u32 = v267 << 1 as u64;
    let mut v269: u32 = v268 & 966572066u32;
    let mut v270: u32 = v267.wrapping_add(483286033u32);
    let mut v271: u32 = v270.wrapping_sub(v269);
    let mut v272: u64 = v42
        .wrapping_add(941 as u64);
    let mut v273: u64 = prefix_read_sized::<1>(ctx, v272);
    let mut v274: u32 = v273 as u32;
    let mut v275: u32 = v274 & 255u32;
    let mut v276: u32 = v243 << 8 as u64;
    let mut v277: u32 = v271 ^ 483286033u32;
    let mut v278: u32 = v209 ^ 275152769u32;
    let mut v279: u32 = v277 | v278;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 7709810u32;
    let mut v282: u32 = v279.wrapping_sub(v281);
    let mut v283: u32 = v282 << 8 as u64;
    let mut v284: u32 = v283.wrapping_add(3134339328u32);
    let mut v285: u32 = v284 ^ 3134339328u32;
    let mut v286: u32 = v285 << 1 as u64;
    let mut v287: u32 = v286 & 517977600u32;
    let mut v288: u32 = v285.wrapping_add(258988822u32);
    let mut v289: u32 = v288.wrapping_sub(v287);
    let mut v290: u32 = v275 ^ 50u32;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 192u32;
    let mut v293: u32 = v290.wrapping_add(2122933088u32);
    let mut v294: u32 = v293.wrapping_sub(v292);
    let mut v295: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v296: u64 = prefix_read_sized::<8>(ctx, v295);
    let mut v297: u64 = v296
        .wrapping_add(1616 as u64);
    let mut v298: u64 = prefix_read_sized::<1>(ctx, v297);
    let mut v299: u32 = v298 as u32;
    let mut v300: u32 = v299 & 255u32;
    let mut v301: u32 = v166 ^ 1378930263u32;
    let mut v302: u32 = v294 ^ 2122933088u32;
    let mut v303: u32 = v301 | v302;
    let mut v304: u64 = v303 as u64;
    let mut v305: u64 = v6
        .wrapping_add(18446744073709542920 as u64);
    prefix_write_sized::<8>(ctx, v305, v304);
    let mut v307: u32 = v300 ^ 50u32;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 70u32;
    let mut v310: u32 = v307.wrapping_sub(v309);
    let mut v311: u32 = v310.wrapping_add(1934590755u32);
    let mut v312: u64 = v311 as u64;
    let mut v313: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v313, v312);
    let mut v315: u32 = v289 ^ 258988822u32;
    let mut v316: u32 = v311 ^ 1934590755u32;
    let mut v317: u32 = v315 | v316;
    let mut v318: u64 = v317 as u64;
    let mut v319: u64 = v6
        .wrapping_add(18446744073709549944 as u64);
    prefix_write_sized::<8>(ctx, v319, v318);
    let mut v321: u32 = v276.wrapping_add(1155398400u32);
    let mut v322: u32 = v321 ^ 1155398400u32;
    let mut v323: u32 = v322 << 1 as u64;
    let mut v324: u32 = v323 & 42880512u32;
    let mut v325: u32 = v322.wrapping_add(21440356u32);
    let mut v326: u32 = v325.wrapping_sub(v324);
    let mut v327: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v328: u64 = v327
        .wrapping_add(1252 as u64);
    let mut v329: u64 = prefix_read_sized::<1>(ctx, v328);
    let mut v330: u32 = v329 as u32;
    let mut v331: u32 = v330 & 255u32;
    let mut v332: u32 = v331 ^ 50u32;
    let mut v333: u32 = v332 << 1 as u64;
    let mut v334: u32 = v333 & 100u32;
    let mut v335: u32 = v332.wrapping_add(505771058u32);
    let mut v336: u32 = v335.wrapping_sub(v334);
    let mut v337: u64 = v336 as u64;
    let mut v338: u64 = v6
        .wrapping_add(18446744073709550296 as u64);
    prefix_write_sized::<8>(ctx, v338, v337);
    let mut v340: u64 = v42
        .wrapping_add(1525 as u64);
    let mut v341: u64 = prefix_read_sized::<1>(ctx, v340);
    let mut v342: u32 = v341 as u32;
    let mut v343: u32 = v342 & 255u32;
    let mut v344: u32 = v343 ^ 50u32;
    let mut v345: u32 = v344 << 1 as u64;
    let mut v346: u32 = v345 & 268u32;
    let mut v347: u32 = v344.wrapping_sub(v346);
    let mut v348: u32 = v128 << 16 as u64;
    let mut v349: u32 = v348 ^ 3896180736u32;
    let mut v350: u32 = v349 << 1 as u64;
    let mut v351: u32 = v350 & 1781530624u32;
    let mut v352: u32 = v349.wrapping_add(890792907u32);
    let mut v353: u32 = v352.wrapping_sub(v351);
    let mut v354: u32 = v347 << 8 as u64;
    let mut v355: u32 = v354.wrapping_add(2254734848u32);
    let mut v356: u32 = v355 ^ 2254734848u32;
    let mut v357: u32 = v356 << 1 as u64;
    let mut v358: u32 = v357 & 155877888u32;
    let mut v359: u32 = v356.wrapping_add(77939141u32);
    let mut v360: u32 = v359.wrapping_sub(v358);
    let mut v361: u32 = v353 ^ 890792907u32;
    let mut v362: u32 = v360 ^ 77939141u32;
    let mut v363: u32 = v362 | v361;
    let mut v364: u32 = v363 << 1 as u64;
    let mut v365: u32 = v364 & 1185265858u32;
    let mut v366: u32 = v363.wrapping_add(592632929u32);
    let mut v367: u32 = v366.wrapping_sub(v365);
    let mut v368: u64 = v32
        .wrapping_add(5045 as u64);
    let mut v369: u64 = prefix_read_sized::<1>(ctx, v368);
    let mut v370: u32 = v369 as u32;
    let mut v371: u32 = v370 & 255u32;
    let mut v372: u32 = v371 ^ 50u32;
    let mut v373: u32 = v372 << 1 as u64;
    let mut v374: u32 = v373 & 14u32;
    let mut v375: u32 = v372.wrapping_sub(v374);
    let mut v376: u64 = v42
        .wrapping_add(2352 as u64);
    let mut v377: u64 = prefix_read_sized::<1>(ctx, v376);
    let mut v378: u32 = v377 as u32;
    let mut v379: u32 = v378 & 255u32;
    let mut v380: u32 = v379 ^ 50u32;
    let mut v381: u32 = v380 << 1 as u64;
    let mut v382: u32 = v381 & 240u32;
    let mut v383: u32 = v380.wrapping_add(81411192u32);
    let mut v384: u32 = v383.wrapping_sub(v382);
    let mut v385: u32 = v367 ^ 592632929u32;
    let mut v386: u32 = v384 ^ 81411192u32;
    let mut v387: u32 = v385 | v386;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 3911964u32;
    let mut v390: u32 = v387.wrapping_sub(v389);
    let mut v391: u64 = v32
        .wrapping_add(99 as u64);
    let mut v392: u64 = prefix_read_sized::<1>(ctx, v391);
    let mut v393: u32 = v392 as u32;
    let mut v394: u32 = v393 & 255u32;
    let mut v395: u32 = v394 ^ 50u32;
    let mut v396: u32 = v395 << 1 as u64;
    let mut v397: u32 = v396 & 162u32;
    let mut v398: u32 = v395.wrapping_sub(v397);
    let mut v399: u32 = v375 << 16 as u64;
    let mut v400: u32 = v399.wrapping_add(1074200576u32);
    let mut v401: u32 = v400 ^ 1074200576u32;
    let mut v402: u32 = v401 << 1 as u64;
    let mut v403: u32 = v402 & 2323906560u32;
    let mut v404: u32 = v401.wrapping_add(1161992824u32);
    let mut v405: u32 = v404.wrapping_sub(v403);
    let mut v406: u32 = v398 << 8 as u64;
    let mut v407: u32 = v406.wrapping_add(2439139584u32);
    let mut v408: u32 = v407 ^ 2439139584u32;
    let mut v409: u32 = v408 << 1 as u64;
    let mut v410: u32 = v409 & 844308480u32;
    let mut v411: u32 = v408.wrapping_add(1495896091u32);
    let mut v412: u32 = v411.wrapping_sub(v410);
    let mut v413: u32 = v405 ^ 1161992824u32;
    let mut v414: u32 = v412 ^ 1495896091u32;
    let mut v415: u32 = v414 | v413;
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 3370953350u32;
    let mut v418: u32 = v415.wrapping_add(1685476675u32);
    let mut v419: u32 = v418.wrapping_sub(v417);
    let mut v420: u64 = v21
        .wrapping_add(1768 as u64);
    let mut v421: u64 = prefix_read_sized::<1>(ctx, v420);
    let mut v422: u32 = v421 as u32;
    let mut v423: u32 = v422 & 255u32;
    let mut v424: u32 = v423 ^ 50u32;
    let mut v425: u32 = v424 << 1 as u64;
    let mut v426: u32 = v425 & 320u32;
    let mut v427: u32 = v424.wrapping_add(962212000u32);
    let mut v428: u32 = v427.wrapping_sub(v426);
    let mut v429: u32 = v419 ^ 1685476675u32;
    let mut v430: u32 = v428 ^ 962212000u32;
    let mut v431: u32 = v429 | v430;
    let mut v432: u32 = v431 << 1 as u64;
    let mut v433: u32 = v432 & 1072792u32;
    let mut v434: u32 = v431.wrapping_sub(v433);
    let mut v435: u32 = v390 << 8 as u64;
    let mut v436: u32 = v435.wrapping_add(2648215040u32);
    let mut v437: u32 = v436 ^ 2648215040u32;
    let mut v438: u32 = v437 << 1 as u64;
    let mut v439: u32 = v438 & 3658835456u32;
    let mut v440: u32 = v437.wrapping_add(1829417842u32);
    let mut v441: u32 = v440.wrapping_sub(v439);
    let mut v442: u32 = v434 << 8 as u64;
    let mut v443: u32 = v442.wrapping_add(137317376u32);
    let mut v444: u32 = v443 ^ 137317376u32;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 = v445 & 1580314624u32;
    let mut v447: u32 = v444.wrapping_add(790157463u32);
    let mut v448: u32 = v447.wrapping_sub(v446);
    let mut v449: u64 = v21
        .wrapping_add(2716 as u64);
    let mut v450: u64 = prefix_read_sized::<1>(ctx, v449);
    let mut v451: u32 = v450 as u32;
    let mut v452: u32 = v451 & 255u32;
    let mut v453: u32 = v452 ^ 50u32;
    let mut v454: u32 = v453 << 1 as u64;
    let mut v455: u32 = v454 & 48u32;
    let mut v456: u32 = v453.wrapping_add(1074164248u32);
    let mut v457: u32 = v456.wrapping_sub(v455);
    let mut v458: u32 = v448 ^ 790157463u32;
    let mut v459: u32 = v457 ^ 1074164248u32;
    let mut v460: u32 = v458 | v459;
    let mut v461: u64 = v460 as u64;
    let mut v462: u64 = v6
        .wrapping_add(18446744073709549976 as u64);
    prefix_write_sized::<8>(ctx, v462, v461);
    let mut v464: u64 = v42
        .wrapping_add(668 as u64);
    let mut v465: u64 = prefix_read_sized::<1>(ctx, v464);
    let mut v466: u32 = v465 as u32;
    let mut v467: u32 = v466 & 255u32;
    let mut v468: u32 = v467 ^ 50u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 406u32;
    let mut v471: u32 = v468.wrapping_sub(v470);
    let mut v472: u64 = v21
        .wrapping_add(812 as u64);
    let mut v473: u64 = prefix_read_sized::<1>(ctx, v472);
    let mut v474: u32 = v473 as u32;
    let mut v475: u32 = v474 & 255u32;
    let mut v476: u32 = v475 ^ 50u32;
    let mut v477: u32 = v476 << 1 as u64;
    let mut v478: u32 = v477 & 62u32;
    let mut v479: u32 = v476.wrapping_sub(v478);
    let mut v480: u32 = v471 << 16 as u64;
    let mut v481: u32 = v480.wrapping_add(1271595008u32);
    let mut v482: u32 = v481 ^ 1271595008u32;
    let mut v483: u32 = v482 << 1 as u64;
    let mut v484: u32 = v483 & 976486400u32;
    let mut v485: u32 = v482.wrapping_add(488259334u32);
    let mut v486: u32 = v485.wrapping_sub(v484);
    let mut v487: u32 = v479 << 8 as u64;
    let mut v488: u32 = v487.wrapping_add(3708165888u32);
    let mut v489: u32 = v488 ^ 3708165888u32;
    let mut v490: u32 = v489 << 1 as u64;
    let mut v491: u32 = v490 & 2105519616u32;
    let mut v492: u32 = v489.wrapping_add(2126501827u32);
    let mut v493: u32 = v492.wrapping_sub(v491);
    let mut v494: u32 = v486 ^ 488259334u32;
    let mut v495: u32 = v493 ^ 2126501827u32;
    let mut v496: u32 = v495 | v494;
    let mut v497: u32 = v496 << 1 as u64;
    let mut v498: u32 = v497 & 737058816u32;
    let mut v499: u32 = v496.wrapping_add(368529408u32);
    let mut v500: u32 = v499.wrapping_sub(v498);
    let mut v501: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v502: u64 = prefix_read_sized::<8>(ctx, v501);
    let mut v503: u64 = v502
        .wrapping_add(3740 as u64);
    let mut v504: u64 = prefix_read_sized::<1>(ctx, v503);
    let mut v505: u32 = v504 as u32;
    let mut v506: u32 = v505 & 255u32;
    let mut v507: u32 = v506 ^ 50u32;
    let mut v508: u32 = v507 << 1 as u64;
    let mut v509: u32 = v508 & 188u32;
    let mut v510: u32 = v507.wrapping_add(1674438750u32);
    let mut v511: u32 = v510.wrapping_sub(v509);
    let mut v512: u32 = v511 ^ 1674438750u32;
    let mut v513: u32 = v500 | v512;
    let mut v514: u32 = v513 ^ 368529408u32;
    let mut v515: u32 = v514 << 1 as u64;
    let mut v516: u32 = v515 & 12688252u32;
    let mut v517: u32 = v514.wrapping_sub(v516);
    let mut v518: u32 = v517 << 8 as u64;
    let mut v519: u32 = v518.wrapping_add(3771579904u32);
    let mut v520: u32 = v519 ^ 3771579904u32;
    let mut v521: u32 = v520 << 1 as u64;
    let mut v522: u32 = v521 & 2635495936u32;
    let mut v523: u32 = v520.wrapping_add(1317748199u32);
    let mut v524: u32 = v523.wrapping_sub(v522);
    let mut v525: u64 = v42
        .wrapping_add(850 as u64);
    let mut v526: u64 = prefix_read_sized::<1>(ctx, v525);
    let mut v527: u32 = v526 as u32;
    let mut v528: u32 = v527 & 255u32;
    let mut v529: u32 = v528 ^ 50u32;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 72u32;
    let mut v532: u32 = v529.wrapping_add(1228137252u32);
    let mut v533: u32 = v532.wrapping_sub(v531);
    let mut v534: u32 = v524 ^ 1317748199u32;
    let mut v535: u32 = v533 ^ 1228137252u32;
    let mut v536: u32 = v534 | v535;
    let mut v537: u64 = v536 as u64;
    let mut v538: u64 = v6
        .wrapping_add(18446744073709549912 as u64);
    prefix_write_sized::<8>(ctx, v538, v537);
    let mut v540: u32 = v326 ^ 21440356u32;
    let mut v541: u64 = prefix_read_sized::<8>(ctx, v203);
    let mut v542: u32 = v541 as u32;
    let mut v543: u32 = v542 ^ 1335078789u32;
    let mut v544: u32 = v543 | v540;
    let mut v545: u64 = v544 as u64;
    prefix_write_sized::<8>(ctx, v203, v545);
    let mut v547: u64 = v42
        .wrapping_add(5318 as u64);
    let mut v548: u64 = prefix_read_sized::<1>(ctx, v547);
    let mut v549: u32 = v548 as u32;
    let mut v550: u32 = v549 & 255u32;
    let mut v551: u32 = v550 ^ 50u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 502u32;
    let mut v554: u32 = v551.wrapping_add(343744251u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v557: u64 = prefix_read_sized::<8>(ctx, v556);
    let mut v558: u64 = v557
        .wrapping_add(1563 as u64);
    let mut v559: u64 = prefix_read_sized::<1>(ctx, v558);
    let mut v560: u32 = v559 as u32;
    let mut v561: u32 = v560 & 255u32;
    let mut v562: u32 = v561 ^ 50u32;
    let mut v563: u32 = v562 << 1 as u64;
    let mut v564: u32 = v563 & 376u32;
    let mut v565: u32 = v562.wrapping_sub(v564);
    let mut v566: u64 = v42
        .wrapping_add(1821 as u64);
    let mut v567: u64 = prefix_read_sized::<1>(ctx, v566);
    let mut v568: u32 = v567 as u32;
    let mut v569: u32 = v568 & 255u32;
    let mut v570: u32 = v569 ^ 50u32;
    let mut v571: u32 = v570 << 1 as u64;
    let mut v572: u32 = v571 & 148u32;
    let mut v573: u32 = v570.wrapping_sub(v572);
    let mut v574: u32 = v573.wrapping_add(1158177610u32);
    let mut v575: u32 = v565 << 16 as u64;
    let mut v576: u32 = v575.wrapping_add(45875200u32);
    let mut v577: u32 = v576 ^ 45875200u32;
    let mut v578: u32 = v577 << 1 as u64;
    let mut v579: u32 = v578 & 1928986624u32;
    let mut v580: u32 = v577.wrapping_add(2038238502u32);
    let mut v581: u32 = v580.wrapping_sub(v579);
    let mut v582: u32 = v574 << 8 as u64;
    let mut v583: u32 = v582 ^ 140724736u32;
    let mut v584: u32 = v583 << 1 as u64;
    let mut v585: u32 = v584 & 732669440u32;
    let mut v586: u32 = v583.wrapping_add(1440076775u32);
    let mut v587: u32 = v586.wrapping_sub(v585);
    let mut v588: u32 = v581 ^ 2038238502u32;
    let mut v589: u32 = v587 ^ 1440076775u32;
    let mut v590: u32 = v589 | v588;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 602886224u32;
    let mut v593: u32 = v590.wrapping_add(1375184936u32);
    let mut v594: u32 = v593.wrapping_sub(v592);
    let mut v595: u32 = v594 ^ 1375184936u32;
    let mut v596: u32 = v555 ^ 343744251u32;
    let mut v597: u32 = v595 | v596;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 14991008u32;
    let mut v600: u32 = v597.wrapping_sub(v599);
    let mut v601: u32 = v600 << 8 as u64;
    let mut v602: u32 = v601.wrapping_add(1918849024u32);
    let mut v603: u32 = v602 ^ 1918849024u32;
    let mut v604: u32 = v603 << 1 as u64;
    let mut v605: u32 = v604 & 310378496u32;
    let mut v606: u32 = v603.wrapping_add(155189365u32);
    let mut v607: u32 = v606.wrapping_sub(v605);
    let mut v608: u64 = v42
        .wrapping_add(3141 as u64);
    let mut v609: u64 = prefix_read_sized::<1>(ctx, v608);
    let mut v610: u64 = v609 & (255 as u64);
    let mut v611: u64 = v610 ^ (50 as u64);
    let mut v612: u64 = v611 << 1 as u64;
    let mut v613: u64 = v612 & (352 as u64);
    let mut v614: u64 = v611.wrapping_sub(v613);
    let mut v615: u32 = v614 as u32;
    let mut v616: u32 = v615.wrapping_add(1274249392u32);
    let mut v617: u32 = v607 ^ 155189365u32;
    let mut v618: u32 = v616 ^ 1274249392u32;
    let mut v619: u32 = v617 | v618;
    let mut v620: u64 = v619 as u64;
    let mut v621: u32 = v441 ^ 1829417842u32;
    let mut v622: u64 = prefix_read_sized::<8>(ctx, v338);
    let mut v623: u32 = v622 as u32;
    let mut v624: u32 = v623 ^ 505771058u32;
    let mut v625: u32 = v621 | v624;
    let mut v626: u64 = v625 as u64;
    prefix_write_sized::<8>(ctx, v338, v626);
    let mut v628: u64 = v42
        .wrapping_add(5022 as u64);
    let mut v629: u64 = prefix_read_sized::<1>(ctx, v628);
    let mut v630: u32 = v629 as u32;
    let mut v631: u32 = v630 & 255u32;
    let mut v632: u32 = v631 ^ 50u32;
    let mut v633: u32 = v632 << 1 as u64;
    let mut v634: u32 = v633 & 374u32;
    let mut v635: u32 = v632.wrapping_sub(v634);
    let mut v636: u32 = v154 << 16 as u64;
    let mut v637: u32 = v636 ^ 3970039808u32;
    let mut v638: u32 = v637 << 1 as u64;
    let mut v639: u32 = v638 & 1239810048u32;
    let mut v640: u32 = v637.wrapping_add(619944972u32);
    let mut v641: u32 = v640.wrapping_sub(v639);
    let mut v642: u32 = v635 << 8 as u64;
    let mut v643: u32 = v642.wrapping_add(1641986816u32);
    let mut v644: u32 = v643 ^ 1641986816u32;
    let mut v645: u32 = v644 << 1 as u64;
    let mut v646: u32 = v645 & 2139788288u32;
    let mut v647: u32 = v644.wrapping_add(1069894330u32);
    let mut v648: u32 = v647.wrapping_sub(v646);
    let mut v649: u32 = v641 ^ 619944972u32;
    let mut v650: u32 = v648 ^ 1069894330u32;
    let mut v651: u32 = v650 | v649;
    let mut v652: u32 = v651 << 1 as u64;
    let mut v653: u32 = v652 & 295025660u32;
    let mut v654: u32 = v651.wrapping_add(147512830u32);
    let mut v655: u32 = v654.wrapping_sub(v653);
    let mut v656: u64 = v557
        .wrapping_add(759 as u64);
    let mut v657: u64 = prefix_read_sized::<1>(ctx, v656);
    let mut v658: u32 = v657 as u32;
    let mut v659: u32 = v658 & 255u32;
    let mut v660: u32 = v659 ^ 50u32;
    let mut v661: u32 = v660 << 1 as u64;
    let mut v662: u32 = v661 & 306u32;
    let mut v663: u32 = v660.wrapping_add(116669593u32);
    let mut v664: u32 = v663.wrapping_sub(v662);
    let mut v665: u32 = v655 ^ 147512830u32;
    let mut v666: u32 = v664 ^ 116669593u32;
    let mut v667: u32 = v665 | v666;
    let mut v668: u32 = v667 << 1 as u64;
    let mut v669: u32 = v668 & 15315910u32;
    let mut v670: u32 = v667.wrapping_sub(v669);
    let mut v671: u32 = v670 << 8 as u64;
    let mut v672: u32 = v671.wrapping_add(1960436480u32);
    let mut v673: u32 = v672 ^ 1960436480u32;
    let mut v674: u32 = v673 << 1 as u64;
    let mut v675: u32 = v674 & 3048248320u32;
    let mut v676: u32 = v673.wrapping_add(1524124404u32);
    let mut v677: u32 = v676.wrapping_sub(v675);
    let mut v678: u64 = v42
        .wrapping_add(5553 as u64);
    let mut v679: u64 = prefix_read_sized::<1>(ctx, v678);
    let mut v680: u64 = v679 & (255 as u64);
    let mut v681: u64 = v680 ^ (50 as u64);
    let mut v682: u64 = v680 << 1 as u64;
    let mut v683: u64 = v682 & (402 as u64);
    let mut v684: u64 = v681.wrapping_sub(v683);
    let mut v685: u32 = v684 as u32;
    let mut v686: u32 = v685.wrapping_add(1221321161u32);
    let mut v687: u32 = v677 ^ 1524124404u32;
    let mut v688: u32 = v686 ^ 1221321161u32;
    let mut v689: u32 = v687 | v688;
    let mut v690: u64 = v689 as u64;
    let mut v691: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v692: u64 = v691
        .wrapping_add(5705 as u64);
    let mut v693: u64 = prefix_read_sized::<1>(ctx, v692);
    let mut v694: u32 = v693 as u32;
    let mut v695: u32 = v694 & 255u32;
    let mut v696: u32 = v695 ^ 50u32;
    let mut v697: u32 = v696 << 1 as u64;
    let mut v698: u32 = v697 & 270u32;
    let mut v699: u32 = v696.wrapping_sub(v698);
    let mut v700: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v701: u32 = v700 as u32;
    let mut v702: u32 = v701 << 16 as u64;
    let mut v703: u32 = v702 ^ 2803040256u32;
    let mut v704: u32 = v703 << 1 as u64;
    let mut v705: u32 = v704 & 2443182080u32;
    let mut v706: u32 = v703.wrapping_add(1221646715u32);
    let mut v707: u32 = v706.wrapping_sub(v705);
    let mut v708: u32 = v699 << 8 as u64;
    let mut v709: u32 = v708.wrapping_add(791512832u32);
    let mut v710: u32 = v709 ^ 791512832u32;
    let mut v711: u32 = v710 << 1 as u64;
    let mut v712: u32 = v711 & 423169024u32;
    let mut v713: u32 = v710.wrapping_add(211584587u32);
    let mut v714: u32 = v713.wrapping_sub(v712);
    let mut v715: u32 = v707 ^ 1221646715u32;
    let mut v716: u32 = v714 ^ 211584587u32;
    let mut v717: u32 = v716 | v715;
    let mut v718: u32 = v717 << 1 as u64;
    let mut v719: u32 = v718 & 1306194280u32;
    let mut v720: u32 = v717.wrapping_add(653097140u32);
    let mut v721: u32 = v720.wrapping_sub(v719);
    let mut v722: u64 = v42
        .wrapping_add(190 as u64);
    let mut v723: u64 = prefix_read_sized::<1>(ctx, v722);
    let mut v724: u64 = v723 & (255 as u64);
    let mut v725: u64 = v724 ^ (50 as u64);
    let mut v726: u64 = v725 << 1 as u64;
    let mut v727: u64 = v726 & (120 as u64);
    let mut v728: u64 = v725.wrapping_sub(v727);
    let mut v729: u32 = v728 as u32;
    let mut v730: u32 = v729.wrapping_add(883141180u32);
    let mut v731: u32 = v721 ^ 653097140u32;
    let mut v732: u32 = v574 ^ 1158177610u32;
    let mut v733: u32 = v731 | v732;
    let mut v734: u32 = v733 << 1 as u64;
    let mut v735: u32 = v734 & 597860u32;
    let mut v736: u32 = v733.wrapping_sub(v735);
    let mut v737: u32 = v736 << 8 as u64;
    let mut v738: u32 = v737.wrapping_add(76526080u32);
    let mut v739: u32 = v738 ^ 76526080u32;
    let mut v740: u32 = v739 << 1 as u64;
    let mut v741: u32 = v740 & 4244644864u32;
    let mut v742: u32 = v739.wrapping_add(2122322471u32);
    let mut v743: u32 = v742.wrapping_sub(v741);
    let mut v744: u32 = v743 ^ 2122322471u32;
    let mut v745: u32 = v730 ^ 883141180u32;
    let mut v746: u32 = v744 | v745;
    let mut v747: u64 = v746 as u64;
    let mut v748: u64 = v21
        .wrapping_add(6122 as u64);
    let mut v749: u64 = prefix_read_sized::<1>(ctx, v748);
    let mut v750: u32 = v749 as u32;
    let mut v751: u32 = v750 & 255u32;
    let mut v752: u32 = v751 ^ 50u32;
    let mut v753: u32 = v752 << 1 as u64;
    let mut v754: u32 = v753 & 248u32;
    let mut v755: u32 = v752.wrapping_sub(v754);
    let mut v756: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v757: u64 = v756
        .wrapping_add(486 as u64);
    let mut v758: u64 = prefix_read_sized::<1>(ctx, v757);
    let mut v759: u32 = v758 as u32;
    let mut v760: u32 = v759 & 255u32;
    let mut v761: u32 = v760 ^ 50u32;
    let mut v762: u32 = v761 << 1 as u64;
    let mut v763: u32 = v762 & 278u32;
    let mut v764: u32 = v761.wrapping_sub(v763);
    let mut v765: u32 = v755 << 16 as u64;
    let mut v766: u32 = v765.wrapping_add(2273050624u32);
    let mut v767: u32 = v766 ^ 2273050624u32;
    let mut v768: u32 = v767 << 1 as u64;
    let mut v769: u32 = v768 & 389152768u32;
    let mut v770: u32 = v767.wrapping_add(194588871u32);
    let mut v771: u32 = v770.wrapping_sub(v769);
    let mut v772: u32 = v764 << 8 as u64;
    let mut v773: u32 = v772.wrapping_add(2355006208u32);
    let mut v774: u32 = v773 ^ 2355006208u32;
    let mut v775: u32 = v774 << 1 as u64;
    let mut v776: u32 = v775 & 1622649856u32;
    let mut v777: u32 = v774.wrapping_add(1885066779u32);
    let mut v778: u32 = v777.wrapping_sub(v776);
    let mut v779: u32 = v771 ^ 194588871u32;
    let mut v780: u32 = v778 ^ 1885066779u32;
    let mut v781: u32 = v780 | v779;
    let mut v782: u32 = v781 << 1 as u64;
    let mut v783: u32 = v782 & 2201608070u32;
    let mut v784: u32 = v781.wrapping_add(1100804035u32);
    let mut v785: u32 = v784.wrapping_sub(v783);
    let mut v786: u64 = v42
        .wrapping_add(357 as u64);
    let mut v787: u64 = prefix_read_sized::<1>(ctx, v786);
    let mut v788: u32 = v787 as u32;
    let mut v789: u32 = v788 & 255u32;
    let mut v790: u32 = v789 ^ 50u32;
    let mut v791: u32 = v790 << 1 as u64;
    let mut v792: u32 = v791 & 260u32;
    let mut v793: u32 = v790.wrapping_add(2111756674u32);
    let mut v794: u32 = v793.wrapping_sub(v792);
    let mut v795: u32 = v785 ^ 1100804035u32;
    let mut v796: u32 = v794 ^ 2111756674u32;
    let mut v797: u32 = v795 | v796;
    let mut v798: u32 = v797 << 1 as u64;
    let mut v799: u32 = v798 & 3825230u32;
    let mut v800: u32 = v797.wrapping_sub(v799);
    let mut v801: u32 = v800 << 8 as u64;
    let mut v802: u32 = v801.wrapping_add(2637113088u32);
    let mut v803: u32 = v802 ^ 2637113088u32;
    let mut v804: u32 = v803 << 1 as u64;
    let mut v805: u32 = v804 & 911727104u32;
    let mut v806: u32 = v803.wrapping_add(455863633u32);
    let mut v807: u32 = v806.wrapping_sub(v805);
    let mut v808: u64 = v42
        .wrapping_add(6016 as u64);
    let mut v809: u64 = prefix_read_sized::<1>(ctx, v808);
    let mut v810: u32 = v809 as u32;
    let mut v811: u32 = v810 & 255u32;
    let mut v812: u32 = v811 ^ 50u32;
    let mut v813: u32 = v812 << 1 as u64;
    let mut v814: u32 = v813 & 474u32;
    let mut v815: u32 = v812.wrapping_sub(v814);
    let mut v816: u64 = v691
        .wrapping_add(2261 as u64);
    let mut v817: u64 = prefix_read_sized::<1>(ctx, v816);
    let mut v818: u32 = v817 as u32;
    let mut v819: u32 = v818 & 255u32;
    let mut v820: u32 = v819 ^ 50u32;
    let mut v821: u32 = v820 << 1 as u64;
    let mut v822: u32 = v821 & 210u32;
    let mut v823: u32 = v820.wrapping_add(1212322921u32);
    let mut v824: u32 = v823.wrapping_sub(v822);
    let mut v825: u32 = v807 ^ 455863633u32;
    let mut v826: u32 = v824 ^ 1212322921u32;
    let mut v827: u32 = v825 | v826;
    let mut v828: u64 = v827 as u64;
    let mut v829: u64 = v502
        .wrapping_add(3634 as u64);
    let mut v830: u64 = prefix_read_sized::<1>(ctx, v829);
    let mut v831: u32 = v830 as u32;
    let mut v832: u32 = v831 & 255u32;
    let mut v833: u32 = v832 ^ 50u32;
    let mut v834: u32 = v832 << 1 as u64;
    let mut v835: u32 = v834 & 272u32;
    let mut v836: u32 = v833.wrapping_sub(v835);
    let mut v837: u32 = v815 << 16 as u64;
    let mut v838: u32 = v837.wrapping_add(1508704256u32);
    let mut v839: u32 = v838 ^ 1508704256u32;
    let mut v840: u32 = v839 << 1 as u64;
    let mut v841: u32 = v840 & 750518272u32;
    let mut v842: u32 = v839.wrapping_add(375267842u32);
    let mut v843: u32 = v842.wrapping_sub(v841);
    let mut v844: u32 = v836 << 8 as u64;
    let mut v845: u32 = v844.wrapping_add(3140454400u32);
    let mut v846: u32 = v845 ^ 3140454400u32;
    let mut v847: u32 = v846 << 1 as u64;
    let mut v848: u32 = v847 & 434505216u32;
    let mut v849: u32 = v846.wrapping_add(217252759u32);
    let mut v850: u32 = v849.wrapping_sub(v848);
    let mut v851: u32 = v843 ^ 375267842u32;
    let mut v852: u32 = v850 ^ 217252759u32;
    let mut v853: u32 = v852 | v851;
    let mut v854: u32 = v853 << 1 as u64;
    let mut v855: u32 = v854 & 1567338492u32;
    let mut v856: u32 = v853.wrapping_add(783669246u32);
    let mut v857: u32 = v856.wrapping_sub(v855);
    let mut v858: u64 = v21
        .wrapping_add(5500 as u64);
    let mut v859: u64 = prefix_read_sized::<1>(ctx, v858);
    let mut v860: u32 = v859 as u32;
    let mut v861: u32 = v860 & 255u32;
    let mut v862: u32 = v861 ^ 50u32;
    let mut v863: u32 = v862 << 1 as u64;
    let mut v864: u32 = v863 & 310u32;
    let mut v865: u32 = v862.wrapping_add(474791579u32);
    let mut v866: u32 = v865.wrapping_sub(v864);
    let mut v867: u32 = v857 ^ 783669246u32;
    let mut v868: u32 = v866 ^ 474791579u32;
    let mut v869: u32 = v867 | v868;
    let mut v870: u32 = v869 << 1 as u64;
    let mut v871: u32 = v870 & 11236364u32;
    let mut v872: u32 = v869.wrapping_sub(v871);
    let mut v873: u64 = v42
        .wrapping_add(3118 as u64);
    let mut v874: u64 = prefix_read_sized::<1>(ctx, v873);
    let mut v875: u32 = v874 as u32;
    let mut v876: u32 = v875 & 255u32;
    let mut v877: u32 = v876 ^ 50u32;
    let mut v878: u32 = v877 << 1 as u64;
    let mut v879: u32 = v878 & 470u32;
    let mut v880: u32 = v877.wrapping_sub(v879);
    let mut v881: u64 = v691
        .wrapping_add(2936 as u64);
    let mut v882: u64 = prefix_read_sized::<1>(ctx, v881);
    let mut v883: u32 = v882 as u32;
    let mut v884: u32 = v883 & 255u32;
    let mut v885: u32 = v884 ^ 50u32;
    let mut v886: u32 = v885 << 1 as u64;
    let mut v887: u32 = v886 & 216u32;
    let mut v888: u32 = v885.wrapping_sub(v887);
    let mut v889: u32 = v880 << 16 as u64;
    let mut v890: u32 = v889.wrapping_add(1860894720u32);
    let mut v891: u32 = v890 ^ 1860894720u32;
    let mut v892: u32 = v891 << 1 as u64;
    let mut v893: u32 = v892 & 1031667712u32;
    let mut v894: u32 = v891.wrapping_add(1589627209u32);
    let mut v895: u32 = v894.wrapping_sub(v893);
    let mut v896: u32 = v888 << 8 as u64;
    let mut v897: u32 = v896.wrapping_add(2125818880u32);
    let mut v898: u32 = v897 ^ 2125818880u32;
    let mut v899: u32 = v898 << 1 as u64;
    let mut v900: u32 = v899 & 413875200u32;
    let mut v901: u32 = v898.wrapping_add(1280679586u32);
    let mut v902: u32 = v901.wrapping_sub(v900);
    let mut v903: u32 = v895 ^ 1589627209u32;
    let mut v904: u32 = v902 ^ 1280679586u32;
    let mut v905: u32 = v904 | v903;
    let mut v906: u32 = v905 << 1 as u64;
    let mut v907: u32 = v906 & 1976332024u32;
    let mut v908: u32 = v905.wrapping_add(988166012u32);
    let mut v909: u32 = v908.wrapping_sub(v907);
    let mut v910: u64 = v756
        .wrapping_add(3725 as u64);
    let mut v911: u64 = prefix_read_sized::<1>(ctx, v910);
    let mut v912: u32 = v911 as u32;
    let mut v913: u32 = v912 & 255u32;
    let mut v914: u32 = v913 ^ 50u32;
    let mut v915: u32 = v914 << 1 as u64;
    let mut v916: u32 = v915 & 466u32;
    let mut v917: u32 = v914.wrapping_add(1721133545u32);
    let mut v918: u32 = v917.wrapping_sub(v916);
    let mut v919: u32 = v909 ^ 988166012u32;
    let mut v920: u32 = v918 ^ 1721133545u32;
    let mut v921: u32 = v919 | v920;
    let mut v922: u32 = v921 << 1 as u64;
    let mut v923: u32 = v922 & 10692844u32;
    let mut v924: u32 = v921.wrapping_sub(v923);
    let mut v925: u32 = v924 << 8 as u64;
    let mut v926: u32 = v925.wrapping_add(3516167680u32);
    let mut v927: u32 = v926 ^ 3516167680u32;
    let mut v928: u32 = v927 << 1 as u64;
    let mut v929: u32 = v928 & 3664578048u32;
    let mut v930: u32 = v927.wrapping_add(1832289165u32);
    let mut v931: u32 = v930.wrapping_sub(v929);
    let mut v932: u32 = v872 << 8 as u64;
    let mut v933: u32 = v932.wrapping_add(3585738240u32);
    let mut v934: u32 = v933 ^ 3585738240u32;
    let mut v935: u32 = v934 << 1 as u64;
    let mut v936: u32 = v935 & 500097024u32;
    let mut v937: u32 = v934.wrapping_add(250048743u32);
    let mut v938: u32 = v937.wrapping_sub(v936);
    let mut v939: u32 = v931 ^ 1832289165u32;
    let mut v940: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v941: u32 = v940 as u32;
    let mut v942: u32 = v941 ^ 546805361u32;
    let mut v943: u32 = v939 | v942;
    let mut v944: u64 = v943 as u64;
    let mut v945: u64 = prefix_read_sized::<8>(ctx, v501);
    let mut v946: u64 = v945
        .wrapping_add(3027 as u64);
    let mut v947: u64 = prefix_read_sized::<1>(ctx, v946);
    let mut v948: u32 = v947 as u32;
    let mut v949: u32 = v948 & 255u32;
    let mut v950: u32 = v949 ^ 50u32;
    let mut v951: u32 = v950 << 1 as u64;
    let mut v952: u32 = v951 & 178u32;
    let mut v953: u32 = v950.wrapping_add(1041867865u32);
    let mut v954: u32 = v953.wrapping_sub(v952);
    let mut v955: u32 = v938 ^ 250048743u32;
    let mut v956: u32 = v954 ^ 1041867865u32;
    let mut v957: u32 = v955 | v956;
    let mut v958: u64 = v957 as u64;
    let mut v959: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v959, v42);
    let mut v961: u64 = v42
        .wrapping_add(1510 as u64);
    let mut v962: u64 = prefix_read_sized::<1>(ctx, v961);
    let mut v963: u32 = v962 as u32;
    let mut v964: u32 = v963 & 255u32;
    let mut v965: u32 = v964 ^ 50u32;
    let mut v966: u32 = v964 << 1 as u64;
    let mut v967: u32 = v966 & 264u32;
    let mut v968: u32 = v965.wrapping_add(1751642500u32);
    let mut v969: u32 = v968.wrapping_sub(v967);
    let mut v970: u64 = v21
        .wrapping_add(3763 as u64);
    let mut v971: u64 = prefix_read_sized::<1>(ctx, v970);
    let mut v972: u32 = v971 as u32;
    let mut v973: u32 = v972 & 255u32;
    let mut v974: u32 = v973 ^ 50u32;
    let mut v975: u32 = v974 << 1 as u64;
    let mut v976: u32 = v975 & 356u32;
    let mut v977: u32 = v974.wrapping_sub(v976);
    let mut v978: u32 = v977 << 16 as u64;
    let mut v979: u32 = v978.wrapping_add(2394030080u32);
    let mut v980: u32 = v979 ^ 2394030080u32;
    let mut v981: u32 = v980 << 1 as u64;
    let mut v982: u32 = v981 & 785121280u32;
    let mut v983: u32 = v980.wrapping_add(1466347760u32);
    let mut v984: u32 = v983.wrapping_sub(v982);
    let mut v985: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v986: u32 = v985 as u32;
    let mut v987: u32 = v986 << 8 as u64;
    let mut v988: u32 = v987 ^ 1333994240u32;
    let mut v989: u32 = v988 << 1 as u64;
    let mut v990: u32 = v989 & 4143583232u32;
    let mut v991: u32 = v988.wrapping_add(2071791748u32);
    let mut v992: u32 = v991.wrapping_sub(v990);
    let mut v993: u32 = v984 ^ 1466347760u32;
    let mut v994: u64 = v993 as u64;
    let mut v995: u32 = v992 ^ 2071791748u32;
    let mut v996: u32 = v993 | v995;
    let mut v997: u32 = v996 << 1 as u64;
    let mut v998: u32 = v997 & 1782925656u32;
    let mut v999: u32 = v996.wrapping_add(891462828u32);
    let mut v1000: u32 = v999.wrapping_sub(v998);
    let mut v1001: u32 = v1000 ^ 891462828u32;
    let mut v1002: u32 = v969 ^ 1751642500u32;
    let mut v1003: u32 = v1001 | v1002;
    let mut v1004: u32 = v1003 << 1 as u64;
    let mut v1005: u32 = v1004 & 3213534u32;
    let mut v1006: u32 = v1003.wrapping_sub(v1005);
    let mut v1007: u32 = v1006 << 8 as u64;
    let mut v1008: u32 = v1007.wrapping_add(411332352u32);
    let mut v1009: u32 = v1008 ^ 411332352u32;
    let mut v1010: u32 = v1009 << 1 as u64;
    let mut v1011: u32 = v1010 & 4273112064u32;
    let mut v1012: u32 = v1009.wrapping_add(2136556272u32);
    let mut v1013: u32 = v1012.wrapping_sub(v1011);
    let mut v1014: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v1015: u64 = v1014
        .wrapping_add(797 as u64);
    let mut v1016: u64 = prefix_read_sized::<1>(ctx, v1015);
    let mut v1017: u32 = v1016 as u32;
    let mut v1018: u32 = v1017 & 255u32;
    let mut v1019: u32 = v1018 ^ 50u32;
    let mut v1020: u32 = v1019 << 1 as u64;
    let mut v1021: u32 = v1020 & 296u32;
    let mut v1022: u32 = v1019.wrapping_add(1239751572u32);
    let mut v1023: u32 = v1022.wrapping_sub(v1021);
    let mut v1024: u32 = v1013 ^ 2136556272u32;
    let mut v1025: u32 = v1023 ^ 1239751572u32;
    let mut v1026: u32 = v1024 | v1025;
    let mut v1027: u64 = v1026 as u64;
    let mut v1028: u64 = v16 << 32 as u64;
    let mut v1029: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1030: u64 = (v1028 as i64 >> 30 as u64)
        as u64;
    let mut v1031: u64 = v1029.wrapping_add(v1030);
    let mut v1032: u64 = prefix_read_sized::<4>(ctx, v1031);
    let mut v1033: u64 = v1032 << 32 as u64;
    let mut v1034: u64 = (v1033 as i64 >> 32 as u64)
        as u64;
    let mut v1035: u64 = p1
        .wrapping_add(2917577 as u64);
    let mut v1036: u64 = v1035.wrapping_add(v1034);
    let mut v1037: u64 = v16
        .wrapping_add(1 as u64);
    let mut v1038: u64 = v1037 & (4294967295 as u64);
    let mut v1039: u64 = v6
        .wrapping_add(18446744073709547800 as u64);
    let mut v1040: u64 = prefix_read_sized::<8>(ctx, v1039);
    let mut v1041: u64 = v1040
        .wrapping_add(1921565544 as u64);
    let mut v1042: u64 = v1041 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v1039, v1042);
    let mut v1044: u64 = v6
        .wrapping_add(18446744073709551328 as u64);
    let mut v1045: u64 = prefix_read_sized::<4>(ctx, v1044);
    let mut v1046: u64 = v1045 & (3843131088 as u64);
    prefix_write_sized::<4>(ctx, v1044, v1046);
    let mut v1048: u64 = prefix_read_sized::<8>(ctx, v159);
    let mut v1049: u32 = v1048 as u32;
    let mut v1050: u32 = v1049 << 1 as u64;
    let mut v1051: u32 = v1050 ^ v1049;
    let mut v1052: u8 = ((v1050 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1053: u8 = v1050 as u8;
    let mut v1054: u8 = (v1053 as u64 >> 4 as u64)
        as u8;
    let mut v1055: u8 = v1054 ^ v1053;
    let mut v1056: u8 = (v1055 as u64 >> 2 as u64)
        as u8;
    let mut v1057: u8 = v1056 ^ v1055;
    let mut v1058: u8 = (v1057 as u64 >> 1 as u64)
        as u8;
    let mut v1059: u8 = v1058 ^ v1057;
    let mut v1060: u64 = v1050 as u64;
    let mut v1061: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<4>(ctx, v1061, v1060);
    let mut v1063: u64 = prefix_read_sized::<8>(ctx, v305);
    let mut v1064: u64 = v1063 << 1 as u64;
    let mut v1065: u64 = v1064 & (4294967294 as u64);
    let mut v1066: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<4>(ctx, v1066, v1065);
    let mut v1068: u64 = prefix_read_sized::<8>(ctx, v319);
    let mut v1069: u64 = v1068 << 1 as u64;
    let mut v1070: u64 = v1069 & (4294967294 as u64);
    let mut v1071: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<4>(ctx, v1071, v1070);
    let mut v1073: u64 = prefix_read_sized::<8>(ctx, v462);
    let mut v1074: u64 = v1073 << 1 as u64;
    let mut v1075: u64 = v1074 & (4294967294 as u64);
    let mut v1076: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<4>(ctx, v1076, v1075);
    let mut v1078: u64 = prefix_read_sized::<8>(ctx, v538);
    let mut v1079: u64 = v1078 << 1 as u64;
    let mut v1080: u64 = v1079 & (4294967294 as u64);
    let mut v1081: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<4>(ctx, v1081, v1080);
    let mut v1083: u64 = prefix_read_sized::<8>(ctx, v203);
    let mut v1084: u64 = v1083 << 1 as u64;
    let mut v1085: u64 = v1084 & (4294967294 as u64);
    let mut v1086: u64 = v6
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<4>(ctx, v1086, v1085);
    let mut v1088: u64 = v6
        .wrapping_add(18446744073709547792 as u64);
    prefix_write_sized::<8>(ctx, v1088, v620);
    let mut v1090: u32 = v619 << 1 as u64;
    let mut v1091: u64 = v1090 as u64;
    let mut v1092: u64 = v6
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<4>(ctx, v1092, v1091);
    let mut v1094: u64 = prefix_read_sized::<8>(ctx, v338);
    let mut v1095: u64 = v1094 << 1 as u64;
    let mut v1096: u64 = v1095 & (4294967294 as u64);
    let mut v1097: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<4>(ctx, v1097, v1096);
    let mut v1099: u64 = v6
        .wrapping_add(18446744073709540592 as u64);
    prefix_write_sized::<8>(ctx, v1099, v690);
    let mut v1101: u32 = v689 << 1 as u64;
    let mut v1102: u64 = v1101 as u64;
    let mut v1103: u64 = v6
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<4>(ctx, v1103, v1102);
    let mut v1105: u64 = v6
        .wrapping_add(18446744073709547216 as u64);
    prefix_write_sized::<8>(ctx, v1105, v747);
    let mut v1107: u32 = v746 << 1 as u64;
    let mut v1108: u64 = v1107 as u64;
    let mut v1109: u64 = v6
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<4>(ctx, v1109, v1108);
    let mut v1111: u64 = v6
        .wrapping_add(18446744073709547824 as u64);
    prefix_write_sized::<8>(ctx, v1111, v828);
    let mut v1113: u32 = v827 << 1 as u64;
    let mut v1114: u64 = v1113 as u64;
    let mut v1115: u64 = v6
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<4>(ctx, v1115, v1114);
    prefix_write_sized::<8>(ctx, v65, v944);
    let mut v1118: u32 = v943 << 1 as u64;
    let mut v1119: u64 = v1118 as u64;
    let mut v1120: u64 = v6
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<4>(ctx, v1120, v1119);
    let mut v1122: u64 = v6
        .wrapping_add(18446744073709540608 as u64);
    prefix_write_sized::<8>(ctx, v1122, v958);
    let mut v1124: u32 = v957 << 1 as u64;
    let mut v1125: u64 = v1124 as u64;
    let mut v1126: u64 = v6
        .wrapping_add(18446744073709550624 as u64);
    prefix_write_sized::<4>(ctx, v1126, v1125);
    let mut v1128: u64 = v6
        .wrapping_add(18446744073709547808 as u64);
    prefix_write_sized::<8>(ctx, v1128, v1027);
    let mut v1130: u32 = v1026 << 1 as u64;
    let mut v1131: u64 = v1130 as u64;
    let mut v1132: u64 = v6
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<4>(ctx, v1132, v1131);
    let mut v1134: u64 = v1036.wrapping_sub(p1);
    *p0 = v1131;
    *v0 = v944;
    *v1 = v1036;
    *v2 = v1027;
    *v3 = v958;
    *v4 = v828;
    *v5 = v6;
    *v7 = v8;
    *v9 = v691;
    *v10 = v994;
    *v11 = v690;
    *v12 = v747;
    *v13 = 1582362874 as u64;
    *v14 = v620;
    *v15 = v16;
    *v17 = v1038;
    let mut v1151: u64 = v1048 >> 31 as u64;
    let mut v1152: u64 = v1151 & (1 as u64);
    let mut v1153: u8 = v1059 << 2 as u64;
    let mut v1154: u8 = v1153 & 4u8;
    let mut v1155: u8 = v1154 ^ 4u8;
    let mut v1156: u64 = v1155 as u64;
    let mut v1157: u64 = (if v1052 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1158: u32 = (v1050 as u64 >> 24 as u64)
        as u32;
    let mut v1159: u32 = v1158 & 128u32;
    let mut v1160: u64 = v1159 as u64;
    let mut v1161: u32 = (v1051 as u64 >> 20 as u64)
        as u32;
    let mut v1162: u32 = v1161 & 2048u32;
    let mut v1163: u64 = v1162 as u64;
    let mut v1164: u64 = v1157 | v1152;
    let mut v1165: u64 = v1164 | v1160;
    let mut v1166: u64 = v1165 | v1163;
    let mut v1167: u64 = v1166 | v1156;
    *v18 = v1167;
    *v19 = 2245 as u64;
    return v1134;
}
pub(crate) unsafe fn temari_spc_key_setup_2c94d0(ctx: *mut super::prefix_context, 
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
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = v8
        .wrapping_add(1446 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u64 = v34 ^ v6;
    let mut v36: u8 = v35 as u8;
    let mut v37: u8 = v36 ^ 102u8;
    let mut v38: u8 = ((v36 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v40: u8 = v39 ^ v37;
    let mut v41: u8 = (v40 as u64 >> 2 as u64) as u8;
    let mut v42: u8 = v41 ^ v40;
    let mut v43: u8 = (v42 as u64 >> 1 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u64 = v6
        & (18446744073709551360 as u64);
    let mut v46: u64 = v37 as u64;
    let mut v47: u64 = v45 | v46;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v47;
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
    *v27 = v28;
    *v29 = v30;
    let mut v64: u8 = v44 << 2 as u64;
    let mut v65: u8 = v64 & 4u8;
    let mut v66: u8 = v65 ^ 4u8;
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = (if v38 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v69: u64 = v35 & (128 as u64);
    let mut v70: u64 = v68 | v69;
    let mut v71: u64 = v70 | v67;
    *v31 = v71;
    *v32 = 2245 as u64;
    return 2921689 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c94d9(ctx: *mut super::prefix_context, 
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
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    let mut v24: u64 = prefix_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v24
        .wrapping_add(1601 as u64);
    let mut v26: u64 = prefix_read_sized::<1>(ctx, v25);
    let mut v27: u64 = v6
        .wrapping_add(4529 as u64);
    let mut v28: u64 = prefix_read_sized::<1>(ctx, v27);
    let mut v29: u64 = v6
        .wrapping_add(2898 as u64);
    let mut v30: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v6
        .wrapping_add(4567 as u64);
    let mut v32: u64 = prefix_read_sized::<1>(ctx, v31);
    let mut v33: u64 = v32 & (255 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v0.wrapping_add(592 as u64);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709551384 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39
        .wrapping_add(4734 as u64);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v41 & (255 as u64);
    let mut v43: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v43, v42);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(4711 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(448 as u64);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v55 & (255 as u64);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u32 = v4 as u32;
    let mut v60: u32 = v59 & 255u32;
    let mut v61: u32 = v60 ^ 96u32;
    let mut v62: u32 = v61 << 1 as u64;
    let mut v63: u32 = v62 & 104u32;
    let mut v64: u32 = v61.wrapping_add(1307565876u32);
    let mut v65: u32 = v64.wrapping_sub(v63);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v68
        .wrapping_add(2974 as u64);
    let mut v70: u64 = prefix_read_sized::<1>(ctx, v69);
    let mut v71: u64 = v70 & (255 as u64);
    let mut v72: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u64 = v6
        .wrapping_add(5591 as u64);
    let mut v75: u64 = prefix_read_sized::<1>(ctx, v74);
    let mut v76: u64 = v75 & (255 as u64);
    let mut v77: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u64 = v2 << 2 as u64;
    let mut v80: u64 = v8.wrapping_add(v79);
    prefix_write_sized::<4>(ctx, v80, v66);
    let mut v82: u64 = v18 & (4294967295 as u64);
    let mut v83: u8 = ((v82 == (1582363129 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u64 = v18.wrapping_add(1 as u64);
    let mut v85: u64 = v84 & (4294967295 as u64);
    let mut v86: u64 = v37 & (255 as u64);
    let mut v87: u64 = v30 & (255 as u64);
    let mut v88: u64 = v28 & (255 as u64);
    let mut v89: u64 = v26 & (255 as u64);
    let mut v90: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v91: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v92: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v93: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v94: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v95: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v96: u64 = (if v83 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v97: u64 = v96.wrapping_add(v22);
    let mut v98: u64 = v97 & (4294967295 as u64);
    let mut v99: u64 = v83 as u64;
    let mut v100: u64 = v22.wrapping_add(v99);
    let mut v101: u64 = v100 << 32 as u64;
    let mut v102: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v103: u64 = (v101 as i64 >> 30 as u64)
        as u64;
    let mut v104: u64 = v102.wrapping_add(v103);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v105 << 32 as u64;
    let mut v107: u64 = (v106 as i64 >> 32 as u64)
        as u64;
    let mut v108: u64 = p1
        .wrapping_add(2921902 as u64);
    let mut v109: u64 = v107.wrapping_add(v108);
    let mut v110: u8 = ((v109 < v107) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v111: u64 = (18446744073706629713 as u64)
        .wrapping_sub(p1);
    let mut v112: u64 = v111 ^ v107;
    let mut v113: u64 = v109 ^ v107;
    let mut v114: u64 = v113 & v112;
    let mut v115: u8 = ((v109 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v116: u8 = v109 as u8;
    let mut v117: u8 = (v116 as u64 >> 4 as u64)
        as u8;
    let mut v118: u8 = v117 ^ v116;
    let mut v119: u8 = (v118 as u64 >> 2 as u64)
        as u8;
    let mut v120: u8 = v119 ^ v118;
    let mut v121: u8 = (v120 as u64 >> 1 as u64)
        as u8;
    let mut v122: u8 = v121 ^ v120;
    *p0 = v109;
    *v1 = v2;
    *v95 = v98;
    *v3 = v86;
    *v5 = v6;
    *v7 = v108;
    *v9 = v10;
    *v11 = v12;
    *v94 = v87;
    *v93 = v89;
    *v13 = v14;
    *v15 = v16;
    *v17 = v85;
    *v19 = v20;
    *v92 = v88;
    *v21 = v98;
    let mut v139: u8 = v122 << 2 as u64;
    let mut v140: u8 = v139 & 4u8;
    let mut v141: u8 = v110;
    let mut v142: u8 = v140 | v141;
    let mut v143: u8 = v142 ^ 4u8;
    let mut v144: u64 = v143 as u64;
    let mut v145: u64 = (if v115 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v146: u64 = v109 >> 56 as u64;
    let mut v147: u64 = v146 & (128 as u64);
    let mut v148: u64 = v114 >> 52 as u64;
    let mut v149: u64 = v148 & (2048 as u64);
    let mut v150: u64 = v147 | v145;
    let mut v151: u64 = v150 | v149;
    let mut v152: u64 = v151 | v144;
    *v91 = v152;
    *v90 = 2245 as u64;
    let mut v155: u64 = v109.wrapping_sub(p1);
    return v155;
}
pub(crate) unsafe fn temari_spc_key_setup_2c95ae(ctx: *mut super::prefix_context, 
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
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
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: u32 = v11 as u32;
    let mut v19: u32 = v18.wrapping_mul(5621u32);
    let mut v20: u32 = v19.wrapping_add(441749122u32);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v21
        .wrapping_mul(2859588109 as u64);
    let mut v23: u64 = v22 >> 44 as u64;
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24.wrapping_mul(4294961144u32);
    let mut v26: u32 = v25.wrapping_add(v20);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29.wrapping_add(v27);
    let mut v31: u64 = prefix_read_sized::<1>(ctx, v30);
    let mut v32: u64 = v31 & (255 as u64);
    let mut v33: u64 = v32 ^ (1051844303 as u64);
    let mut v34: u64 = v31 << 1 as u64;
    let mut v35: u64 = v34 & (506 as u64);
    let mut v36: u64 = v35 ^ (96 as u64);
    let mut v37: u64 = v36.wrapping_add(v33);
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(5621u32);
    let mut v40: u32 = v39.wrapping_add(1758670493u32);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v41
        .wrapping_mul(2859588109 as u64);
    let mut v43: u64 = v42 >> 44 as u64;
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44.wrapping_mul(4294961144u32);
    let mut v46: u32 = v45.wrapping_add(v40);
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v29.wrapping_add(v47);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u32 = v18.wrapping_mul(6419u32);
    let mut v51: u32 = v50.wrapping_add(446582832u32);
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v52
        .wrapping_mul(125400505 as u64);
    let mut v54: u64 = v53 >> 40 as u64;
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55.wrapping_mul(4294958528u32);
    let mut v57: u32 = v56.wrapping_add(v51);
    let mut v58: u64 = v57 as u64;
    let mut v59: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v58 << 2 as u64;
    let mut v62: u64 = v61.wrapping_add(v60);
    prefix_write_sized::<4>(ctx, v62, 1307565876 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v65: u64 = v61.wrapping_add(v64);
    let mut v66: u64 = prefix_read_sized::<1>(ctx, v65);
    let mut v67: u64 = v49 & (1 as u64);
    let mut v68: u8 = v67 as u8;
    let mut v69: u64 = v67 << 1 as u64;
    let mut v70: u8 = v69 as u8;
    let mut v71: u8 = v68.wrapping_sub(v70);
    let mut v72: u8 = (v71 as u64 >> 4 as u64) as u8;
    let mut v73: u8 = v72 ^ v71;
    let mut v74: u8 = (v73 as u64 >> 2 as u64) as u8;
    let mut v75: u8 = v74 ^ v73;
    let mut v76: u8 = (v75 as u64 >> 1 as u64) as u8;
    let mut v77: u8 = v76 ^ v75;
    let mut v78: u64 = v66 & (255 as u64);
    let mut v79: u64 = v49 & (255 as u64);
    let mut v80: u64 = v79 ^ (50 as u64);
    let mut v81: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v82: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v83: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v84: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v85: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v86: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v87: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v88: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v78;
    *v88 = v58;
    *v87 = v69;
    *v86 = v80;
    *v85 = v67;
    *v84 = v60;
    *v0 = v1;
    *v2 = v3;
    *v83 = v79;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    let mut v105: u8 = v77 << 2 as u64;
    let mut v106: u8 = v105 & 4u8;
    let mut v107: u8 = v106 ^ 4u8;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = v67 << 6 as u64;
    let mut v110: u64 = v109 | v108;
    let mut v111: u8 = v71 & 128u8;
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = v110 | v112;
    let mut v114: u64 = v113 | v67;
    let mut v115: u64 = v114 ^ (64 as u64);
    *v82 = v115;
    *v81 = 2245 as u64;
    let mut v118: u8 = ((v67 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v119: u64 = (if v118 as i32 != 0 {
        2922112 as u64
    } else {
        2922082 as u64
    }) as u64;
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9662(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922114 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9680(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922114 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9682(ctx: *mut super::prefix_context, 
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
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
    let mut v27: u32 = v0 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 96u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v2 << 2 as u64;
    let mut v36: u64 = v6.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v4 & (4294967042 as u64);
    let mut v43: u8 = v42 as u8;
    let mut v44: u64 = v42 << 1 as u64;
    let mut v45: u8 = v44 as u8;
    let mut v46: u8 = v43.wrapping_sub(v45);
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = ((v43 as i32 == v45 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u8 = (((v43 as i32) < v45 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u64 = v44 & (4294966788 as u64);
    let mut v56: u64 = v41 & (255 as u64);
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v56;
    *v1 = v2;
    *v60 = v42;
    *v3 = v4;
    *v59 = v55;
    *v5 = v6;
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
    let mut v77: u8 = v52 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v54;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v53 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u8 = v46 & 128u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v83 | v85;
    let mut v87: u64 = v86 | v82;
    *v58 = v87;
    *v57 = 2245 as u64;
    let mut v90: u64 = (if v53 as i32 != 0 {
        2922192 as u64
    } else {
        2922168 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2c96b8(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922194 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c96d0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922194 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c96d2(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 96u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v2 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v14 & (4 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: u64 = v34 as u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v47;
    *v1 = v2;
    *v51 = v48;
    *v3 = v4;
    *v5 = v6;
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
    *v27 = v28;
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2922256 as u64
    } else {
        2922237 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2c96fd(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922258 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9710(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922258 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9712(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 96u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v2 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v14 & (8 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: u64 = v34 as u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v47;
    *v1 = v2;
    *v51 = v48;
    *v3 = v4;
    *v5 = v6;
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
    *v27 = v28;
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2922320 as u64
    } else {
        2922301 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2c973d(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(3570 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922322 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9750(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922322 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9752(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 96u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v2 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v4 & (16 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: u64 = v34 as u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v47;
    *v1 = v2;
    *v51 = v48;
    *v3 = v4;
    *v5 = v6;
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
    *v27 = v28;
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2922384 as u64
    } else {
        2922364 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2c977c(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(3039 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922386 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9790(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922386 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9792(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 96u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v2 << 2 as u64;
    let mut v38: u64 = v8.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v4
        & (18446744073709551392 as u64);
    let mut v45: u8 = v44 as u8;
    let mut v46: u64 = v4 << 1 as u64;
    let mut v47: u64 = v46 & (4294966848 as u64);
    let mut v48: u8 = v47 as u8;
    let mut v49: u8 = v45.wrapping_sub(v48);
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 | v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = ((v45 as i32 == v48 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = (((v45 as i32) < v48 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = v43 & (255 as u64);
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v58;
    *v1 = v2;
    *v61 = v47;
    *v3 = v44;
    *v5 = v6;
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
    *v27 = v28;
    let mut v78: u8 = v55 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v57;
    let mut v81: u8 = v79 | v80;
    let mut v82: u8 = v81 ^ 4u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u8 = v49 & 128u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v84 | v86;
    let mut v88: u64 = v87 | v83;
    *v60 = v88;
    *v59 = 2245 as u64;
    let mut v91: u64 = (if v56 as i32 != 0 {
        2922464 as u64
    } else {
        2922437 as u64
    }) as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2c97c5(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(2508 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922466 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c97e0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922466 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c97e2(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 96u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v2 << 2 as u64;
    let mut v38: u64 = v6.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v12 & (64 as u64);
    let mut v45: u64 = (0 as u64)
        .wrapping_sub(v44);
    let mut v46: u64 = v45 & (192 as u64);
    let mut v47: u64 = v46 | (35 as u64);
    let mut v48: u8 = v47 as u8;
    let mut v49: u8 = v48.wrapping_add(221u8);
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 | v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (((v48 as i8 as i32)
        < 35 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = ((v49 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = (34 as u64)
        .wrapping_sub(v47);
    let mut v59: u64 = v58 & v46;
    let mut v60: u64 = v12 & (4294967040 as u64);
    let mut v61: u64 = v47 | v60;
    let mut v62: u64 = v43 & (255 as u64);
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v66: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v62;
    *v1 = v2;
    *v66 = v61;
    *v65 = v28;
    *v3 = v4;
    *v5 = v6;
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
    let mut v83: u8 = v55 << 2 as u64;
    let mut v84: u8 = v83 & 4u8;
    let mut v85: u8 = v84 ^ 4u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = (if v56 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v59 << 4 as u64;
    let mut v90: u64 = v89 & (2048 as u64);
    let mut v91: u64 = v87 | v88;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v86;
    *v64 = v93;
    *v63 = 2245 as u64;
    let mut v96: u64 = (if v57 as i32 != 0 {
        2922560 as u64
    } else {
        2922530 as u64
    }) as u64;
    return v96;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9822(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(1977 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 102u8;
    let mut v39: u8 = ((v37 as i32
        == 102 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2922562 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9840(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 84u8;
    let mut v5: u8 = ((v3 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2922562 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c9842(ctx: *mut super::prefix_context, 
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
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
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: u32 = v0 as u32;
    let mut v22: u32 = v21 & 255u32;
    let mut v23: u32 = v22 ^ 96u32;
    let mut v24: u32 = v23 << 1 as u64;
    let mut v25: u32 = v24 & 104u32;
    let mut v26: u32 = v23.wrapping_add(1307565876u32);
    let mut v27: u32 = v26.wrapping_sub(v25);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v2 << 2 as u64;
    let mut v30: u64 = v6.wrapping_add(v29);
    prefix_write_sized::<4>(ctx, v30, v28);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(1836 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v4
        .wrapping_add(5318 as u64);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39
        .wrapping_add(4218 as u64);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v4.wrapping_add(941 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v43 & (255 as u64);
    let mut v45: u64 = v8
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v33
        .wrapping_add(3065 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(3581 as u64);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v55 & (255 as u64);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v60.wrapping_add(v29);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(797 as u64);
    let mut v66: u64 = prefix_read_sized::<1>(ctx, v65);
    let mut v67: u64 = v66 & (255 as u64);
    let mut v68: u64 = v8
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<8>(ctx, v68, v67);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v71
        .wrapping_add(2367 as u64);
    let mut v73: u64 = prefix_read_sized::<1>(ctx, v72);
    let mut v74: u64 = v73 & (255 as u64);
    let mut v75: u64 = v8
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<8>(ctx, v75, v74);
    let mut v77: u8 = v12 as u8;
    let mut v78: u8 = (v77 as u64 >> 4 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    let mut v80: u8 = (v79 as u64 >> 2 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 1 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = ((v77 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u64 = v62 & (255 as u64);
    let mut v86: u64 = v41 & (255 as u64);
    let mut v87: u64 = v37 & (255 as u64);
    let mut v88: u64 = v35 & (255 as u64);
    let mut v89: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v90: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v91: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v92: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v93: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v94: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v95: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v71;
    *v1 = v2;
    *v95 = v74;
    *v3 = v85;
    *v94 = v33;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v93 = v87;
    *v92 = v88;
    *v15 = v16;
    *v91 = v86;
    *v17 = v18;
    *v19 = v20;
    let mut v112: u8 = v83 << 2 as u64;
    let mut v113: u8 = v112 & 4u8;
    let mut v114: u8 = v113 ^ 4u8;
    let mut v115: u64 = v114 as u64;
    let mut v116: u64 = (if v84 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v117: u64 = v12 & (128 as u64);
    let mut v118: u64 = v116 | v117;
    let mut v119: u64 = v118 | v115;
    *v90 = v119;
    *v89 = 2245 as u64;
    let mut v122: u8 = (((v77 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v123: u64 = (if v122 as i32 != 0 {
        2921680 as u64
    } else {
        2922728 as u64
    }) as u64;
    return v123;
}
pub(crate) unsafe fn temari_spc_key_setup_2c98e8(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 84u8;
    let mut v6: u8 = ((v4 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v5 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v7 ^ v5;
    let mut v9: u8 = (v8 as u64 >> 2 as u64) as u8;
    let mut v10: u8 = v9 ^ v8;
    let mut v11: u8 = (v10 as u64 >> 1 as u64) as u8;
    let mut v12: u8 = v11 ^ v10;
    let mut v13: u64 = v1
        & (18446744073709551360 as u64);
    let mut v14: u64 = v5 as u64;
    let mut v15: u64 = v13 | v14;
    *v0 = v15;
    let mut v17: u8 = v12 << 2 as u64;
    let mut v18: u8 = v17 & 4u8;
    let mut v19: u8 = v18 ^ 4u8;
    let mut v20: u64 = v19 as u64;
    let mut v21: u64 = (if v6 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v22: u64 = v1 & (128 as u64);
    let mut v23: u64 = v21 | v22;
    let mut v24: u64 = v23 | v20;
    *v2 = v24;
    *v3 = 2245 as u64;
    return 2921689 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c98f1(ctx: *mut super::prefix_context, 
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
    let mut v4: u64 = *v3;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v9
        .wrapping_add(18446744073709551416 as u64);
    prefix_write_sized::<8>(ctx, v28, v6);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709547800 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709551328 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u32 = v17 as u32;
    let mut v38: u32 = v37 ^ 50u32;
    let mut v39: u32 = v38 << 1 as u64;
    let mut v40: u32 = v39 & 204u32;
    let mut v41: u32 = v38.wrapping_sub(v40);
    let mut v42: u64 = v19 & (4294967295 as u64);
    let mut v43: u64 = v42 ^ (50 as u64);
    let mut v44: u64 = v43 << 1 as u64;
    let mut v45: u64 = v44 & (14 as u64);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = v47.wrapping_add(902765319u32);
    let mut v49: u32 = v22 as u32;
    let mut v50: u32 = v49 ^ 50u32;
    let mut v51: u32 = v50 << 1 as u64;
    let mut v52: u32 = v51 & 74u32;
    let mut v53: u32 = v50.wrapping_sub(v52);
    let mut v54: u32 = v41 << 16 as u64;
    let mut v55: u32 = v54.wrapping_add(3999662080u32);
    let mut v56: u32 = v55 ^ 3999662080u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 3295543296u32;
    let mut v59: u32 = v56.wrapping_add(1647813405u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v53 << 8 as u64;
    let mut v62: u32 = v61.wrapping_add(2513708288u32);
    let mut v63: u32 = v62 ^ 2513708288u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 3297488384u32;
    let mut v66: u32 = v63.wrapping_add(1648744381u32);
    let mut v67: u32 = v66.wrapping_sub(v65);
    let mut v68: u32 = v60 ^ 1647813405u32;
    let mut v69: u32 = v67 ^ 1648744381u32;
    let mut v70: u32 = v69 | v68;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 3135997876u32;
    let mut v73: u32 = v70.wrapping_add(1567998938u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u64 = v9
        .wrapping_add(18446744073709551360 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v76 & (4294967295 as u64);
    let mut v78: u64 = v77 ^ (50 as u64);
    let mut v79: u64 = v78 << 1 as u64;
    let mut v80: u64 = v79 & (4294967272 as u64);
    let mut v81: u64 = v78.wrapping_sub(v80);
    let mut v82: u32 = v81 as u32;
    let mut v83: u32 = v82.wrapping_add(1895432948u32);
    let mut v84: u32 = v74 ^ 1567998938u32;
    let mut v85: u32 = v83 ^ 1895432948u32;
    let mut v86: u32 = v84 | v85;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 8604820u32;
    let mut v89: u32 = v86.wrapping_sub(v88);
    let mut v90: u64 = v9
        .wrapping_add(18446744073709551408 as u64);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v90);
    let mut v92: u64 = v91 & (4294967295 as u64);
    let mut v93: u64 = v92 ^ (50 as u64);
    let mut v94: u64 = v93 << 1 as u64;
    let mut v95: u64 = v94 & (112 as u64);
    let mut v96: u64 = v93.wrapping_sub(v95);
    let mut v97: u32 = v96 as u32;
    let mut v98: u32 = v97.wrapping_add(965319224u32);
    let mut v99: u64 = v9
        .wrapping_add(18446744073709551376 as u64);
    let mut v100: u64 = prefix_read_sized::<8>(ctx, v99);
    let mut v101: u32 = v100 as u32;
    let mut v102: u32 = v101 ^ 50u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 22u32;
    let mut v105: u32 = v102.wrapping_sub(v104);
    let mut v106: u64 = v9
        .wrapping_add(18446744073709551368 as u64);
    let mut v107: u64 = prefix_read_sized::<8>(ctx, v106);
    let mut v108: u32 = v107 as u32;
    let mut v109: u32 = v108 ^ 50u32;
    let mut v110: u32 = v109 << 1 as u64;
    let mut v111: u32 = v110 & 166u32;
    let mut v112: u32 = v109.wrapping_sub(v111);
    let mut v113: u32 = v112 << 16 as u64;
    let mut v114: u32 = v113.wrapping_add(3193110528u32);
    let mut v115: u32 = v114 ^ 3193110528u32;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 3609985024u32;
    let mut v118: u32 = v115.wrapping_sub(v117);
    let mut v119: u32 = v118.wrapping_add(1804994059u32);
    let mut v120: u32 = v105 << 8 as u64;
    let mut v121: u32 = v120.wrapping_add(1646529280u32);
    let mut v122: u32 = v121 ^ 1646529280u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 2500290048u32;
    let mut v125: u32 = v122.wrapping_add(1250145036u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u64 = v9
        .wrapping_add(18446744073709551424 as u64);
    let mut v128: u64 = prefix_read_sized::<8>(ctx, v127);
    let mut v129: u64 = v128 & (4294967295 as u64);
    let mut v130: u64 = v129 ^ (50 as u64);
    let mut v131: u64 = v130 << 1 as u64;
    let mut v132: u64 = v131 & (4294967188 as u64);
    let mut v133: u64 = v130.wrapping_sub(v132);
    let mut v134: u32 = v133 as u32;
    let mut v135: u32 = v134.wrapping_add(1534927306u32);
    let mut v136: u32 = v119 & 1048576u32;
    let mut v137: u32 = v136 ^ 1056820u32;
    let mut v138: u32 = v137.wrapping_add(868174u32);
    let mut v139: u32 = v138 & 1048576u32;
    let mut v140: u32 = v139 | v98;
    let mut v141: u32 = v140 ^ 965319224u32;
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 = v142 & 4196590170u32;
    let mut v144: u32 = v141.wrapping_add(2098295085u32);
    let mut v145: u32 = v144.wrapping_sub(v143);
    let mut v146: u32 = v119 & 15663104u32;
    let mut v147: u32 = v146 ^ 10878977u32;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 12713984u32;
    let mut v150: u32 = v147.wrapping_add(6379212u32);
    let mut v151: u32 = v150.wrapping_sub(v149);
    let mut v152: u32 = v151 ^ 4282061u32;
    let mut v153: u32 = v126 ^ 1250145036u32;
    let mut v154: u32 = v152 | v153;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 2259098506u32;
    let mut v157: u32 = v154.wrapping_add(1129549253u32);
    let mut v158: u32 = v157.wrapping_sub(v156);
    let mut v159: u32 = v158 ^ 1129549253u32;
    let mut v160: u32 = v145 ^ 2098295085u32;
    let mut v161: u32 = v159 | v160;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v162 & 13725968u32;
    let mut v164: u32 = v161.wrapping_sub(v163);
    let mut v165: u32 = v164 << 8 as u64;
    let mut v166: u32 = v165.wrapping_add(1756923904u32);
    let mut v167: u32 = v166 ^ 1756923904u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 4189331968u32;
    let mut v170: u32 = v167.wrapping_add(2094666050u32);
    let mut v171: u32 = v170.wrapping_sub(v169);
    let mut v172: u32 = v171 ^ 2094666050u32;
    let mut v173: u32 = v135 ^ 1534927306u32;
    let mut v174: u32 = v172 | v173;
    let mut v175: u32 = v89 << 8 as u64;
    let mut v176: u32 = v175.wrapping_add(1101416960u32);
    let mut v177: u32 = v176 ^ 1101416960u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 1926972928u32;
    let mut v180: u32 = v177.wrapping_add(963486481u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u64 = v24 & (4294967295 as u64);
    let mut v183: u64 = v182 ^ (50 as u64);
    let mut v184: u64 = v183 << 1 as u64;
    let mut v185: u64 = v184 & (4294967188 as u64);
    let mut v186: u64 = v183.wrapping_sub(v185);
    let mut v187: u32 = v186 as u32;
    let mut v188: u32 = v187.wrapping_add(1464722378u32);
    let mut v189: u32 = v15 as u32;
    let mut v190: u32 = v189 ^ 50u32;
    let mut v191: u32 = v189 << 1 as u64;
    let mut v192: u32 = v191 & 280u32;
    let mut v193: u32 = v190.wrapping_sub(v192);
    let mut v194: u32 = v193.wrapping_add(2062724492u32);
    let mut v195: u32 = v13 as u32;
    let mut v196: u32 = v195 ^ 50u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 116u32;
    let mut v199: u32 = v196.wrapping_sub(v198);
    let mut v200: u32 = v181 ^ 963486481u32;
    let mut v201: u32 = v48 ^ 902765319u32;
    let mut v202: u32 = v200 | v201;
    let mut v203: u64 = v202 as u64;
    let mut v204: u32 = v194 << 16 as u64;
    let mut v205: u32 = v204 ^ 2911633408u32;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 17956864u32;
    let mut v208: u32 = v205.wrapping_add(9023903u32);
    let mut v209: u32 = v208.wrapping_sub(v207);
    let mut v210: u32 = v199 << 8 as u64;
    let mut v211: u32 = v210.wrapping_add(3301390848u32);
    let mut v212: u32 = v211 ^ 3301390848u32;
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u32 = v213 & 3347255296u32;
    let mut v215: u32 = v212.wrapping_add(1673627903u32);
    let mut v216: u32 = v215.wrapping_sub(v214);
    let mut v217: u32 = v209 ^ 9023903u32;
    let mut v218: u32 = v216 ^ 1673627903u32;
    let mut v219: u32 = v218 | v217;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 2137823282u32;
    let mut v222: u32 = v219.wrapping_add(1068911641u32);
    let mut v223: u32 = v222.wrapping_sub(v221);
    let mut v224: u32 = v223 ^ 1068911641u32;
    let mut v225: u32 = v194 ^ 2062724492u32;
    let mut v226: u32 = v224 | v225;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 4727016u32;
    let mut v229: u32 = v226.wrapping_sub(v228);
    let mut v230: u32 = v229 << 8 as u64;
    let mut v231: u32 = v230.wrapping_add(2752541696u32);
    let mut v232: u32 = v231 ^ 2752541696u32;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 3487858176u32;
    let mut v235: u32 = v232.wrapping_add(1743929223u32);
    let mut v236: u32 = v235.wrapping_sub(v234);
    let mut v237: u64 = v9
        .wrapping_add(18446744073709551400 as u64);
    let mut v238: u64 = prefix_read_sized::<8>(ctx, v237);
    let mut v239: u32 = v238 as u32;
    let mut v240: u32 = v239 ^ 50u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 4u32;
    let mut v243: u32 = v240.wrapping_sub(v242);
    let mut v244: u32 = v4 as u32;
    let mut v245: u32 = v244 ^ 50u32;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 65526u32;
    let mut v248: u32 = v245.wrapping_sub(v247);
    let mut v249: u32 = v248 << 16 as u64;
    let mut v250: u32 = v249.wrapping_add(4042981376u32);
    let mut v251: u32 = v250 ^ 4042981376u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 952893440u32;
    let mut v254: u32 = v251.wrapping_add(476498904u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u32 = v243 << 8 as u64;
    let mut v257: u32 = v256.wrapping_add(2928214528u32);
    let mut v258: u32 = v257 ^ 2928214528u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 569653248u32;
    let mut v261: u32 = v258.wrapping_add(284826812u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v255 ^ 476498904u32;
    let mut v264: u32 = v262 ^ 284826812u32;
    let mut v265: u32 = v264 | v263;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 1020893208u32;
    let mut v268: u32 = v265.wrapping_add(510446604u32);
    let mut v269: u32 = v268.wrapping_sub(v267);
    let mut v270: u64 = v2.wrapping_add(1 as u64);
    let mut v271: u64 = v270 & (4294967295 as u64);
    let mut v272: u64 = v9
        .wrapping_add(18446744073709549896 as u64);
    let mut v273: u64 = prefix_read_sized::<8>(ctx, v272);
    let mut v274: u64 = v273
        .wrapping_add(549251277 as u64);
    let mut v275: u64 = v274 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v272, v275);
    let mut v277: u64 = v9
        .wrapping_add(18446744073709542920 as u64);
    let mut v278: u64 = prefix_read_sized::<8>(ctx, v277);
    let mut v279: u64 = v278
        .wrapping_add(280308734 as u64);
    let mut v280: u64 = v279 & (4294967295 as u64);
    let mut v281: u64 = v9
        .wrapping_add(18446744073709549944 as u64);
    let mut v282: u64 = prefix_read_sized::<8>(ctx, v281);
    let mut v283: u64 = v282
        .wrapping_add(600310839 as u64);
    let mut v284: u64 = v283 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v281, v284);
    let mut v286: u64 = v9
        .wrapping_add(18446744073709549976 as u64);
    let mut v287: u64 = prefix_read_sized::<8>(ctx, v286);
    let mut v288: u64 = v287
        .wrapping_add(1883853582 as u64);
    let mut v289: u64 = v288 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v286, v289);
    let mut v291: u64 = v9
        .wrapping_add(18446744073709549912 as u64);
    let mut v292: u64 = prefix_read_sized::<8>(ctx, v291);
    let mut v293: u64 = v292
        .wrapping_add(1908117775 as u64);
    let mut v294: u64 = v293 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v291, v294);
    let mut v296: u64 = v9
        .wrapping_add(18446744073709550456 as u64);
    let mut v297: u64 = prefix_read_sized::<8>(ctx, v296);
    let mut v298: u64 = v297
        .wrapping_add(904618600 as u64);
    let mut v299: u64 = v298 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v296, v299);
    let mut v301: u64 = v9
        .wrapping_add(18446744073709547792 as u64);
    let mut v302: u64 = prefix_read_sized::<8>(ctx, v301);
    let mut v303: u64 = v302
        .wrapping_add(184122963 as u64);
    let mut v304: u64 = v303 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v301, v304);
    let mut v306: u64 = v9
        .wrapping_add(18446744073709550296 as u64);
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v306);
    let mut v308: u64 = v307
        .wrapping_add(1349090538 as u64);
    let mut v309: u64 = v308 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v306, v309);
    let mut v311: u64 = v9
        .wrapping_add(18446744073709540592 as u64);
    let mut v312: u64 = prefix_read_sized::<8>(ctx, v311);
    let mut v313: u64 = v312
        .wrapping_add(1326745 as u64);
    let mut v314: u64 = v313 & (4294967295 as u64);
    let mut v315: u64 = v9
        .wrapping_add(18446744073709547216 as u64);
    let mut v316: u64 = prefix_read_sized::<8>(ctx, v315);
    let mut v317: u64 = v316
        .wrapping_add(316364111 as u64);
    let mut v318: u64 = v317 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v315, v318);
    let mut v320: u64 = v9
        .wrapping_add(18446744073709547824 as u64);
    let mut v321: u64 = prefix_read_sized::<8>(ctx, v320);
    let mut v322: u64 = v321
        .wrapping_add(1076010275 as u64);
    let mut v323: u64 = v322 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v320, v323);
    let mut v325: u64 = v9
        .wrapping_add(18446744073709550520 as u64);
    let mut v326: u64 = prefix_read_sized::<8>(ctx, v325);
    let mut v327: u64 = v326
        .wrapping_add(1922314937 as u64);
    let mut v328: u64 = v327 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v325, v328);
    let mut v330: u64 = v9
        .wrapping_add(18446744073709540608 as u64);
    let mut v331: u64 = prefix_read_sized::<8>(ctx, v330);
    let mut v332: u64 = v331
        .wrapping_add(570640896 as u64);
    let mut v333: u64 = v332 & (4294967295 as u64);
    let mut v334: u64 = v9
        .wrapping_add(18446744073709547808 as u64);
    let mut v335: u64 = prefix_read_sized::<8>(ctx, v334);
    let mut v336: u64 = v335
        .wrapping_add(1088262299 as u64);
    let mut v337: u64 = v336 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v334, v337);
    let mut v339: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v340: u64 = prefix_read_sized::<4>(ctx, v339);
    let mut v341: u64 = v340 & (1098502554 as u64);
    prefix_write_sized::<4>(ctx, v339, v341);
    let mut v343: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v344: u64 = prefix_read_sized::<4>(ctx, v343);
    let mut v345: u64 = v344 & (560617468 as u64);
    prefix_write_sized::<4>(ctx, v343, v345);
    let mut v347: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v348: u64 = prefix_read_sized::<4>(ctx, v347);
    let mut v349: u64 = v348 & (1200621678 as u64);
    prefix_write_sized::<4>(ctx, v347, v349);
    let mut v351: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v352: u64 = prefix_read_sized::<4>(ctx, v351);
    let mut v353: u64 = v352 & (3767707164 as u64);
    prefix_write_sized::<4>(ctx, v351, v353);
    let mut v355: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v356: u64 = prefix_read_sized::<4>(ctx, v355);
    let mut v357: u64 = v356 & (3816235550 as u64);
    prefix_write_sized::<4>(ctx, v355, v357);
    let mut v359: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v360: u64 = prefix_read_sized::<4>(ctx, v359);
    let mut v361: u64 = v360 & (1809237200 as u64);
    prefix_write_sized::<4>(ctx, v359, v361);
    let mut v363: u64 = v9
        .wrapping_add(18446744073709551312 as u64);
    let mut v364: u64 = prefix_read_sized::<4>(ctx, v363);
    let mut v365: u64 = v364 & (368245926 as u64);
    prefix_write_sized::<4>(ctx, v363, v365);
    let mut v367: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v368: u64 = prefix_read_sized::<4>(ctx, v367);
    let mut v369: u64 = v368 & (2698181076 as u64);
    prefix_write_sized::<4>(ctx, v367, v369);
    let mut v371: u64 = v9
        .wrapping_add(18446744073709551216 as u64);
    let mut v372: u64 = prefix_read_sized::<4>(ctx, v371);
    let mut v373: u64 = v372 & (2653490 as u64);
    prefix_write_sized::<4>(ctx, v371, v373);
    let mut v375: u64 = v9
        .wrapping_add(18446744073709551240 as u64);
    let mut v376: u64 = prefix_read_sized::<4>(ctx, v375);
    let mut v377: u64 = v376 & (632728222 as u64);
    prefix_write_sized::<4>(ctx, v375, v377);
    let mut v379: u64 = v9
        .wrapping_add(18446744073709551336 as u64);
    let mut v380: u64 = prefix_read_sized::<4>(ctx, v379);
    let mut v381: u64 = v380 & (2152020550 as u64);
    prefix_write_sized::<4>(ctx, v379, v381);
    let mut v383: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v384: u64 = prefix_read_sized::<4>(ctx, v383);
    let mut v385: u64 = v384 & (3844629874 as u64);
    prefix_write_sized::<4>(ctx, v383, v385);
    let mut v387: u64 = v9
        .wrapping_add(18446744073709550624 as u64);
    let mut v388: u64 = prefix_read_sized::<4>(ctx, v387);
    let mut v389: u64 = v388 & (1141281792 as u64);
    prefix_write_sized::<4>(ctx, v387, v389);
    let mut v391: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    let mut v392: u64 = prefix_read_sized::<4>(ctx, v391);
    let mut v393: u64 = v392 & (2176524598 as u64);
    prefix_write_sized::<4>(ctx, v391, v393);
    let mut v395: u32 = v236 ^ 1743929223u32;
    let mut v396: u32 = v188 ^ 1464722378u32;
    let mut v397: u32 = v395 | v396;
    let mut v398: u64 = v397 as u64;
    let mut v399: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v400: u64 = prefix_read_sized::<8>(ctx, v399);
    let mut v401: u32 = v400 as u32;
    let mut v402: u32 = v401 ^ 50u32;
    let mut v403: u32 = v402 << 1 as u64;
    let mut v404: u32 = v403 & 164u32;
    let mut v405: u32 = v402.wrapping_add(228387666u32);
    let mut v406: u32 = v405.wrapping_sub(v404);
    let mut v407: u32 = v174 << 1 as u64;
    let mut v408: u64 = v407 as u64;
    let mut v409: u32 = v174.wrapping_add(417800058u32);
    let mut v410: u64 = v409 as u64;
    let mut v411: u32 = v269 ^ 510446604u32;
    let mut v412: u32 = v406 ^ 228387666u32;
    let mut v413: u32 = v412 | v411;
    let mut v414: u32 = v413 << 1 as u64;
    let mut v415: u32 = v414 & 1536468u32;
    let mut v416: u32 = v413.wrapping_sub(v415);
    let mut v417: u32 = v416 << 8 as u64;
    let mut v418: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v419: u64 = prefix_read_sized::<8>(ctx, v418);
    let mut v420: u32 = v419 as u32;
    let mut v421: u32 = v420 ^ 50u32;
    let mut v422: u32 = v421 << 1 as u64;
    let mut v423: u32 = v422 & 65506u32;
    let mut v424: u32 = v421.wrapping_sub(v423);
    let mut v425: u32 = v424 << 16 as u64;
    let mut v426: u32 = v417.wrapping_add(196667904u32);
    let mut v427: u32 = v426 ^ 196667904u32;
    let mut v428: u32 = v427 << 1 as u64;
    let mut v429: u32 = v428 & 2025235968u32;
    let mut v430: u32 = v427.wrapping_add(1012618191u32);
    let mut v431: u32 = v430.wrapping_sub(v429);
    let mut v432: u32 = v425.wrapping_add(4243652608u32);
    let mut v433: u32 = v432 ^ 4243652608u32;
    let mut v434: u32 = v433 << 1 as u64;
    let mut v435: u32 = v434 & 3281780736u32;
    let mut v436: u32 = v433.wrapping_add(1640937580u32);
    let mut v437: u32 = v436.wrapping_sub(v435);
    let mut v438: u32 = v98 << 8 as u64;
    let mut v439: u32 = v438 ^ 2308585472u32;
    let mut v440: u32 = v439 << 1 as u64;
    let mut v441: u32 = v440 & 3689075712u32;
    let mut v442: u32 = v439.wrapping_add(1844538031u32);
    let mut v443: u32 = v442.wrapping_sub(v441);
    let mut v444: u64 = v9
        .wrapping_add(18446744073709547520 as u64);
    prefix_write_sized::<8>(ctx, v444, v203);
    let mut v446: u32 = v202 << 1 as u64;
    let mut v447: u64 = v446 as u64;
    prefix_write_sized::<4>(ctx, v418, v447);
    let mut v449: u32 = v437 ^ 1640937580u32;
    let mut v450: u32 = v443 ^ 1844538031u32;
    let mut v451: u32 = v449 | v450;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 761260310u32;
    let mut v454: u32 = v451.wrapping_add(380630155u32);
    let mut v455: u32 = v454.wrapping_sub(v453);
    let mut v456: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v457: u64 = prefix_read_sized::<8>(ctx, v456);
    let mut v458: u32 = v457 as u32;
    let mut v459: u32 = v458 ^ 50u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 336u32;
    let mut v462: u32 = v459.wrapping_add(393020072u32);
    let mut v463: u32 = v462.wrapping_sub(v461);
    let mut v464: u64 = v9
        .wrapping_add(18446744073709548120 as u64);
    prefix_write_sized::<8>(ctx, v464, v398);
    let mut v466: u32 = v397 << 1 as u64;
    let mut v467: u64 = v466 as u64;
    prefix_write_sized::<4>(ctx, v456, v467);
    let mut v469: u32 = v431 ^ 1012618191u32;
    let mut v470: u32 = v463 ^ 393020072u32;
    let mut v471: u32 = v469 | v470;
    let mut v472: u64 = v471 as u64;
    let mut v473: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v474: u64 = prefix_read_sized::<8>(ctx, v473);
    let mut v475: u32 = v474 as u32;
    let mut v476: u32 = v475 ^ 50u32;
    let mut v477: u64 = v476 as u64;
    let mut v478: u32 = v475 << 1 as u64;
    let mut v479: u32 = v478 & 256u32;
    let mut v480: u32 = v476.wrapping_add(814049920u32);
    let mut v481: u32 = v480.wrapping_sub(v479);
    let mut v482: u64 = v9
        .wrapping_add(18446744073709550120 as u64);
    prefix_write_sized::<8>(ctx, v482, v472);
    let mut v484: u32 = v471 << 1 as u64;
    let mut v485: u64 = v484 as u64;
    prefix_write_sized::<4>(ctx, v473, v485);
    let mut v487: u32 = v455 ^ 380630155u32;
    let mut v488: u32 = v481 ^ 814049920u32;
    let mut v489: u32 = v487 | v488;
    let mut v490: u32 = v489 << 1 as u64;
    let mut v491: u32 = v490 & 1907748u32;
    let mut v492: u32 = v489.wrapping_sub(v491);
    let mut v493: u32 = v492 << 8 as u64;
    let mut v494: u32 = v493.wrapping_add(244191744u32);
    let mut v495: u32 = v494 ^ 244191744u32;
    let mut v496: u32 = v495 << 1 as u64;
    let mut v497: u32 = v496 & 3389930496u32;
    let mut v498: u32 = v495.wrapping_add(1694965350u32);
    let mut v499: u32 = v498.wrapping_sub(v497);
    let mut v500: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v501: u64 = prefix_read_sized::<8>(ctx, v500);
    let mut v502: u32 = v501 as u32;
    let mut v503: u32 = v502 ^ 50u32;
    let mut v504: u32 = v503 << 1 as u64;
    let mut v505: u32 = v504 & 160u32;
    let mut v506: u32 = v503.wrapping_add(167801168u32);
    let mut v507: u32 = v506.wrapping_sub(v505);
    let mut v508: u32 = v499 ^ 1694965350u32;
    let mut v509: u32 = v507 ^ 167801168u32;
    let mut v510: u32 = v508 | v509;
    let mut v511: u64 = v510 as u64;
    let mut v512: u64 = v9
        .wrapping_add(18446744073709546784 as u64);
    prefix_write_sized::<8>(ctx, v512, v511);
    let mut v514: u32 = v510 << 1 as u64;
    let mut v515: u64 = v514 as u64;
    prefix_write_sized::<4>(ctx, v399, v515);
    let mut v517: u64 = v2 << 32 as u64;
    let mut v518: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v519: u64 = (v517 as i64 >> 30 as u64)
        as u64;
    let mut v520: u64 = v519.wrapping_add(v518);
    let mut v521: u64 = prefix_read_sized::<4>(ctx, v520);
    let mut v522: u64 = v521 << 32 as u64;
    let mut v523: u64 = (v522 as i64 >> 32 as u64)
        as u64;
    let mut v524: u64 = p1
        .wrapping_add(2922737 as u64);
    let mut v525: u64 = v523.wrapping_add(v524);
    let mut v526: u8 = ((v525 < v524) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v527: u64 = (18446744073706628878 as u64)
        .wrapping_sub(p1);
    let mut v528: u64 = v527 ^ v523;
    let mut v529: u64 = v525 ^ v524;
    let mut v530: u64 = v529 & v528;
    let mut v531: u8 = ((v525 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v532: u8 = v525 as u8;
    let mut v533: u8 = (v532 as u64 >> 4 as u64)
        as u8;
    let mut v534: u8 = v533 ^ v532;
    let mut v535: u8 = (v534 as u64 >> 2 as u64)
        as u8;
    let mut v536: u8 = v535 ^ v534;
    let mut v537: u8 = (v536 as u64 >> 1 as u64)
        as u8;
    let mut v538: u8 = v537 ^ v536;
    let mut v539: u64 = p1
        .wrapping_add(2924608 as u64);
    let mut v540: u64 = v525.wrapping_sub(p1);
    *p0 = 1055531034 as u64;
    *v0 = v477;
    *v1 = v525;
    *v3 = v511;
    *v5 = v539;
    *v7 = v271;
    *v8 = v9;
    *v10 = v11;
    *v12 = v408;
    *v14 = 2859588109 as u64;
    *v16 = v518;
    *v18 = v280;
    *v20 = v410;
    *v21 = v333;
    *v23 = v314;
    *v25 = v398;
    let mut v557: u8 = v538 << 2 as u64;
    let mut v558: u8 = v557 & 4u8;
    let mut v559: u8 = v526;
    let mut v560: u8 = v558 | v559;
    let mut v561: u8 = v560 ^ 4u8;
    let mut v562: u64 = v561 as u64;
    let mut v563: u64 = (if v531 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v564: u64 = v525 >> 56 as u64;
    let mut v565: u64 = v564 & (128 as u64);
    let mut v566: u64 = v530 >> 52 as u64;
    let mut v567: u64 = v566 & (2048 as u64);
    let mut v568: u64 = v565 | v563;
    let mut v569: u64 = v568 | v567;
    let mut v570: u64 = v569 | v562;
    *v26 = v570;
    *v27 = 2245 as u64;
    return v540;
}
pub(crate) unsafe fn temari_spc_key_setup_2ca040(ctx: *mut super::prefix_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u64 = *v3;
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
    let mut v24: u64 = *v23;
    let mut v25: u32 = v0 as u32;
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v26.wrapping_add(2040901840u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v25.wrapping_mul(5621u32);
    let mut v36: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v34 << 2 as u64;
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u32 = v35.wrapping_add(2510650588u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v12.wrapping_mul(v42);
    let mut v44: u64 = v43 >> 44 as u64;
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_mul(4294961144u32);
    let mut v47: u32 = v46.wrapping_add(v41);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50.wrapping_add(v48);
    let mut v52: u64 = v40 & (255 as u64);
    let mut v53: u64 = v52 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v51, v53);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (1055531289 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v0.wrapping_add(1 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v4 & (4294967295 as u64);
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u64 = (if v56 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v66: u64 = v65.wrapping_add(v4);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v56 as u64;
    let mut v69: u64 = v4.wrapping_add(v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v14.wrapping_add(v71);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = v75.wrapping_add(v2);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = v2 ^ v75;
    let mut v79: u64 = v78
        ^ (18446744073709551615 as u64);
    let mut v80: u64 = v76 ^ v75;
    let mut v81: u64 = v80 & v79;
    let mut v82: u8 = ((v76 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v83: u8 = v76 as u8;
    let mut v84: u8 = (v83 as u64 >> 4 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    let mut v86: u8 = (v85 as u64 >> 2 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    let mut v88: u8 = (v87 as u64 >> 1 as u64) as u8;
    let mut v89: u8 = v88 ^ v87;
    *p0 = v58;
    *v64 = v59;
    *v63 = v76;
    *v62 = v50;
    *v1 = v2;
    *v3 = v67;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v106: u8 = v89 << 2 as u64;
    let mut v107: u8 = v106 & 4u8;
    let mut v108: u8 = v77;
    let mut v109: u8 = v107 | v108;
    let mut v110: u8 = v109 ^ 4u8;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = (if v82 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v113: u64 = v76 >> 56 as u64;
    let mut v114: u64 = v113 & (128 as u64);
    let mut v115: u64 = v81 >> 52 as u64;
    let mut v116: u64 = v115 & (2048 as u64);
    let mut v117: u64 = v114 | v112;
    let mut v118: u64 = v117 | v116;
    let mut v119: u64 = v118 | v111;
    *v61 = v119;
    *v60 = 2245 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_key_setup_2ca0bb(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = v7
        .wrapping_add(18446744073709549896 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v15.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v7
        .wrapping_add(18446744073709542920 as u64);
    prefix_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709549944 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v43);
    let mut v45: u64 = v7
        .wrapping_add(18446744073709549976 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v46.wrapping_sub(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v50);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709549912 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v53.wrapping_sub(v55);
    let mut v57: u64 = v56 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v52, v57);
    let mut v59: u64 = v7
        .wrapping_add(18446744073709550456 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v60.wrapping_sub(v62);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v59, v64);
    let mut v66: u64 = v7
        .wrapping_add(18446744073709547792 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v7
        .wrapping_add(18446744073709551312 as u64);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v67.wrapping_sub(v69);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v66, v71);
    let mut v73: u64 = v7
        .wrapping_add(18446744073709550296 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v74.wrapping_sub(v76);
    let mut v78: u64 = v77 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v78);
    let mut v80: u64 = v7
        .wrapping_add(18446744073709551216 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v21.wrapping_sub(v81);
    let mut v83: u64 = v82 & (4294967295 as u64);
    let mut v84: u64 = v7
        .wrapping_add(18446744073709540592 as u64);
    prefix_write_sized::<8>(ctx, v84, v83);
    let mut v86: u64 = v7
        .wrapping_add(18446744073709547216 as u64);
    let mut v87: u64 = prefix_read_sized::<8>(ctx, v86);
    let mut v88: u64 = v7
        .wrapping_add(18446744073709551240 as u64);
    let mut v89: u64 = prefix_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v87.wrapping_sub(v89);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v86, v91);
    let mut v93: u64 = v7
        .wrapping_add(18446744073709547824 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v7
        .wrapping_add(18446744073709551336 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v94.wrapping_sub(v96);
    let mut v98: u64 = v97 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v93, v98);
    let mut v100: u64 = v7
        .wrapping_add(18446744073709550520 as u64);
    let mut v101: u64 = prefix_read_sized::<8>(ctx, v100);
    let mut v102: u64 = v7
        .wrapping_add(18446744073709551264 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v101.wrapping_sub(v103);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v100, v105);
    let mut v107: u64 = v7
        .wrapping_add(18446744073709550624 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v19.wrapping_sub(v108);
    let mut v110: u64 = v109 & (4294967295 as u64);
    let mut v111: u64 = v7
        .wrapping_add(18446744073709540608 as u64);
    prefix_write_sized::<8>(ctx, v111, v110);
    let mut v113: u64 = v7
        .wrapping_add(18446744073709547808 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v116: u64 = prefix_read_sized::<4>(ctx, v115);
    let mut v117: u64 = v114.wrapping_sub(v116);
    let mut v118: u64 = v117 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v113, v118);
    let mut v120: u64 = v11 & (835600116 as u64);
    let mut v121: u64 = v17.wrapping_sub(v120);
    let mut v122: u64 = v121 & (4294967295 as u64);
    let mut v123: u64 = v7
        .wrapping_add(18446744073709534464 as u64);
    prefix_write_sized::<8>(ctx, v123, v122);
    let mut v125: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v125);
    let mut v127: u64 = v126
        .wrapping_add(1525 as u64);
    let mut v128: u64 = prefix_read_sized::<1>(ctx, v127);
    let mut v129: u32 = v128 as u32;
    let mut v130: u32 = v129 & 255u32;
    let mut v131: u64 = v126
        .wrapping_add(3118 as u64);
    let mut v132: u64 = prefix_read_sized::<1>(ctx, v131);
    let mut v133: u64 = v132 & (255 as u64);
    let mut v134: u64 = v133 ^ (50 as u64);
    let mut v135: u64 = v134 << 1 as u64;
    let mut v136: u64 = v135 & (14 as u64);
    let mut v137: u64 = v134.wrapping_sub(v136);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138.wrapping_add(506675463u32);
    let mut v140: u32 = v130 ^ 50u32;
    let mut v141: u32 = v140 << 1 as u64;
    let mut v142: u32 = v141 & 122u32;
    let mut v143: u32 = v140.wrapping_add(796598077u32);
    let mut v144: u32 = v143.wrapping_sub(v142);
    let mut v145: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v146: u64 = prefix_read_sized::<8>(ctx, v145);
    let mut v147: u64 = v146
        .wrapping_add(5978 as u64);
    let mut v148: u64 = prefix_read_sized::<1>(ctx, v147);
    let mut v149: u32 = v148 as u32;
    let mut v150: u32 = v149 & 255u32;
    let mut v151: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v152: u64 = prefix_read_sized::<8>(ctx, v151);
    let mut v153: u64 = v152
        .wrapping_add(5591 as u64);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v153);
    let mut v155: u32 = v154 as u32;
    let mut v156: u32 = v155 & 255u32;
    let mut v157: u32 = v150 ^ 50u32;
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 86u32;
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u32 = v160 << 16 as u64;
    let mut v162: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v163: u64 = prefix_read_sized::<8>(ctx, v162);
    let mut v164: u64 = v163
        .wrapping_add(2147 as u64);
    let mut v165: u64 = prefix_read_sized::<1>(ctx, v164);
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 & 255u32;
    let mut v168: u32 = v156 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 426u32;
    let mut v171: u32 = v168.wrapping_sub(v170);
    let mut v172: u32 = v171 << 8 as u64;
    let mut v173: u32 = v167 ^ 50u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174 & 64u32;
    let mut v176: u32 = v173.wrapping_sub(v175);
    let mut v177: u32 = v176 << 16 as u64;
    let mut v178: u32 = v177.wrapping_add(354418688u32);
    let mut v179: u32 = v178 ^ 354418688u32;
    let mut v180: u32 = v179 << 1 as u64;
    let mut v181: u32 = v180 & 1979580416u32;
    let mut v182: u32 = v179.wrapping_add(989815766u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u32 = v172.wrapping_add(2284508416u32);
    let mut v185: u32 = v184 ^ 2284508416u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 1172011520u32;
    let mut v188: u32 = v185.wrapping_add(1659747749u32);
    let mut v189: u32 = v188.wrapping_sub(v187);
    let mut v190: u32 = v183 ^ 989815766u32;
    let mut v191: u32 = v189 ^ 1659747749u32;
    let mut v192: u32 = v190 | v191;
    let mut v193: u32 = v192 << 1 as u64;
    let mut v194: u32 = v193 & 1561142764u32;
    let mut v195: u32 = v192.wrapping_add(780571382u32);
    let mut v196: u32 = v195.wrapping_sub(v194);
    let mut v197: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v198: u64 = prefix_read_sized::<8>(ctx, v197);
    let mut v199: u64 = v198
        .wrapping_add(3414 as u64);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v199);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201 & 255u32;
    let mut v203: u32 = v196 ^ 780571382u32;
    let mut v204: u32 = v144 ^ 796598077u32;
    let mut v205: u32 = v203 | v204;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 9419172u32;
    let mut v208: u32 = v205.wrapping_sub(v207);
    let mut v209: u32 = v208 << 8 as u64;
    let mut v210: u64 = v146
        .wrapping_add(5887 as u64);
    let mut v211: u64 = prefix_read_sized::<1>(ctx, v210);
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 & 255u32;
    let mut v214: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v215: u64 = prefix_read_sized::<8>(ctx, v214);
    let mut v216: u64 = v215
        .wrapping_add(3194 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = v218 & 255u32;
    let mut v220: u32 = v202 ^ 50u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 412u32;
    let mut v223: u32 = v220.wrapping_sub(v222);
    let mut v224: u32 = v223 << 8 as u64;
    let mut v225: u32 = v161.wrapping_add(1546321920u32);
    let mut v226: u32 = v225 ^ 1546321920u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 647102464u32;
    let mut v229: u32 = v226.wrapping_add(1397298230u32);
    let mut v230: u32 = v229.wrapping_sub(v228);
    let mut v231: u32 = v224.wrapping_add(4204449280u32);
    let mut v232: u32 = v231 ^ 4204449280u32;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 1430919168u32;
    let mut v235: u32 = v232.wrapping_add(1789201585u32);
    let mut v236: u32 = v235.wrapping_sub(v234);
    let mut v237: u32 = v230 ^ 1397298230u32;
    let mut v238: u32 = v236 ^ 1789201585u32;
    let mut v239: u32 = v238 | v237;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 460777992u32;
    let mut v242: u32 = v239.wrapping_add(1304130820u32);
    let mut v243: u32 = v242.wrapping_sub(v241);
    let mut v244: u32 = v219 ^ 50u32;
    let mut v245: u32 = v244 << 1 as u64;
    let mut v246: u32 = v245 & 464u32;
    let mut v247: u32 = v244.wrapping_add(2135380712u32);
    let mut v248: u32 = v247.wrapping_sub(v246);
    let mut v249: u32 = v243 ^ 1304130820u32;
    let mut v250: u32 = v248 ^ 2135380712u32;
    let mut v251: u32 = v249 | v250;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 13448662u32;
    let mut v254: u32 = v251.wrapping_sub(v253);
    let mut v255: u32 = v254 << 8 as u64;
    let mut v256: u32 = v255.wrapping_add(1721428736u32);
    let mut v257: u32 = v256 ^ 1721428736u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 2616763904u32;
    let mut v260: u32 = v257.wrapping_add(1308382008u32);
    let mut v261: u32 = v260.wrapping_sub(v259);
    let mut v262: u32 = v213 ^ 50u32;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 464u32;
    let mut v265: u32 = v262.wrapping_add(499731944u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u32 = v261 ^ 1308382008u32;
    let mut v268: u32 = v266 ^ 499731944u32;
    let mut v269: u32 = v267 | v268;
    let mut v270: u64 = v269 as u64;
    let mut v271: u64 = v7
        .wrapping_add(18446744073709542952 as u64);
    prefix_write_sized::<8>(ctx, v271, v270);
    let mut v273: u32 = v209.wrapping_add(1205654016u32);
    let mut v274: u32 = v273 ^ 1205654016u32;
    let mut v275: u32 = v274 << 1 as u64;
    let mut v276: u32 = v275 & 2042995712u32;
    let mut v277: u32 = v274.wrapping_add(1021498020u32);
    let mut v278: u32 = v277.wrapping_sub(v276);
    let mut v279: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v280: u64 = prefix_read_sized::<8>(ctx, v279);
    let mut v281: u64 = v280
        .wrapping_add(5538 as u64);
    let mut v282: u64 = prefix_read_sized::<1>(ctx, v281);
    let mut v283: u32 = v282 as u32;
    let mut v284: u32 = v283 & 255u32;
    let mut v285: u64 = v163
        .wrapping_add(1988 as u64);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v285);
    let mut v287: u32 = v286 as u32;
    let mut v288: u32 = v287 & 255u32;
    let mut v289: u32 = v284 ^ 50u32;
    let mut v290: u32 = v289 << 1 as u64;
    let mut v291: u32 = v290 & 232u32;
    let mut v292: u32 = v289.wrapping_add(702956916u32);
    let mut v293: u32 = v292.wrapping_sub(v291);
    let mut v294: u64 = v198
        .wrapping_add(1290 as u64);
    let mut v295: u64 = prefix_read_sized::<1>(ctx, v294);
    let mut v296: u32 = v295 as u32;
    let mut v297: u32 = v296 & 255u32;
    let mut v298: u32 = v278 ^ 1021498020u32;
    let mut v299: u32 = v139 ^ 506675463u32;
    let mut v300: u32 = v298 | v299;
    let mut v301: u64 = v300 as u64;
    let mut v302: u64 = v7
        .wrapping_add(18446744073709542928 as u64);
    prefix_write_sized::<8>(ctx, v302, v301);
    let mut v304: u32 = v288 ^ 50u32;
    let mut v305: u32 = v304 << 1 as u64;
    let mut v306: u32 = v305 & 364u32;
    let mut v307: u32 = v304.wrapping_sub(v306);
    let mut v308: u32 = v307 << 16 as u64;
    let mut v309: u32 = v297 ^ 50u32;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 294u32;
    let mut v312: u32 = v309.wrapping_sub(v311);
    let mut v313: u32 = v312 << 8 as u64;
    let mut v314: u32 = v308.wrapping_add(3384147968u32);
    let mut v315: u32 = v314 ^ 3384147968u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316 & 1110048768u32;
    let mut v318: u32 = v315.wrapping_add(1628787619u32);
    let mut v319: u32 = v318.wrapping_sub(v317);
    let mut v320: u32 = v313.wrapping_add(792040192u32);
    let mut v321: u32 = v320 ^ 792040192u32;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 43066880u32;
    let mut v324: u32 = v321.wrapping_add(1095275454u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u32 = v319 ^ 1628787619u32;
    let mut v327: u32 = v325 ^ 1095275454u32;
    let mut v328: u32 = v327 | v326;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 1312058638u32;
    let mut v331: u32 = v328.wrapping_add(1729771143u32);
    let mut v332: u32 = v331.wrapping_sub(v330);
    let mut v333: u64 = v163
        .wrapping_add(243 as u64);
    let mut v334: u64 = prefix_read_sized::<1>(ctx, v333);
    let mut v335: u64 = v334 & (255 as u64);
    let mut v336: u64 = v146
        .wrapping_add(759 as u64);
    let mut v337: u64 = prefix_read_sized::<1>(ctx, v336);
    let mut v338: u64 = v337 & (255 as u64);
    let mut v339: u32 = v332 ^ 1729771143u32;
    let mut v340: u32 = v293 ^ 702956916u32;
    let mut v341: u32 = v339 | v340;
    let mut v342: u32 = v341 << 1 as u64;
    let mut v343: u32 = v342 & 1515884u32;
    let mut v344: u32 = v341.wrapping_sub(v343);
    let mut v345: u32 = v344 << 8 as u64;
    let mut v346: u32 = v345.wrapping_add(2341516800u32);
    let mut v347: u32 = v346 ^ 2341516800u32;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 479276032u32;
    let mut v350: u32 = v347.wrapping_add(239638191u32);
    let mut v351: u32 = v350.wrapping_sub(v349);
    let mut v352: u64 = v338 ^ (50 as u64);
    let mut v353: u64 = v352 << 1 as u64;
    let mut v354: u64 = v353 & (124 as u64);
    let mut v355: u64 = v352.wrapping_sub(v354);
    let mut v356: u32 = v355 as u32;
    let mut v357: u32 = v356.wrapping_add(1280683582u32);
    let mut v358: u64 = v163
        .wrapping_add(5060 as u64);
    let mut v359: u64 = prefix_read_sized::<1>(ctx, v358);
    let mut v360: u32 = v359 as u32;
    let mut v361: u32 = v360 & 255u32;
    let mut v362: u32 = v361 ^ 50u32;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 & 112u32;
    let mut v365: u32 = v362.wrapping_sub(v364);
    let mut v366: u32 = v365 << 8 as u64;
    let mut v367: u32 = v357 << 16 as u64;
    let mut v368: u32 = v367 ^ 2923298816u32;
    let mut v369: u32 = v368 << 1 as u64;
    let mut v370: u32 = v369 & 1332871168u32;
    let mut v371: u32 = v368.wrapping_add(1740236078u32);
    let mut v372: u32 = v371.wrapping_sub(v370);
    let mut v373: u32 = v366.wrapping_add(1564227584u32);
    let mut v374: u32 = v373 ^ 1564227584u32;
    let mut v375: u32 = v374 << 1 as u64;
    let mut v376: u32 = v375 & 534573568u32;
    let mut v377: u32 = v374.wrapping_add(267286946u32);
    let mut v378: u32 = v377.wrapping_sub(v376);
    let mut v379: u32 = v372 ^ 1740236078u32;
    let mut v380: u32 = v378 ^ 267286946u32;
    let mut v381: u32 = v380 | v379;
    let mut v382: u32 = v381 << 1 as u64;
    let mut v383: u32 = v382 & 242997022u32;
    let mut v384: u32 = v381.wrapping_add(1195240335u32);
    let mut v385: u32 = v384.wrapping_sub(v383);
    let mut v386: u64 = v163
        .wrapping_add(2481 as u64);
    let mut v387: u64 = prefix_read_sized::<1>(ctx, v386);
    let mut v388: u32 = v387 as u32;
    let mut v389: u32 = v388 & 255u32;
    let mut v390: u64 = v163
        .wrapping_add(5007 as u64);
    let mut v391: u64 = prefix_read_sized::<1>(ctx, v390);
    let mut v392: u32 = v391 as u32;
    let mut v393: u32 = v392 & 255u32;
    let mut v394: u64 = v215
        .wrapping_add(5356 as u64);
    let mut v395: u64 = prefix_read_sized::<1>(ctx, v394);
    let mut v396: u64 = v395 & (255 as u64);
    let mut v397: u64 = v396 ^ (50 as u64);
    let mut v398: u64 = v397 << 1 as u64;
    let mut v399: u64 = v398 & (378 as u64);
    let mut v400: u64 = v397.wrapping_sub(v399);
    let mut v401: u32 = v400 as u32;
    let mut v402: u32 = v401.wrapping_add(223428797u32);
    let mut v403: u32 = v389 ^ 50u32;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 464u32;
    let mut v406: u32 = v403.wrapping_add(439169512u32);
    let mut v407: u32 = v406.wrapping_sub(v405);
    let mut v408: u32 = v351 ^ 239638191u32;
    let mut v409: u32 = v407 ^ 439169512u32;
    let mut v410: u32 = v408 | v409;
    let mut v411: u64 = v410 as u64;
    let mut v412: u64 = v7
        .wrapping_add(18446744073709542936 as u64);
    prefix_write_sized::<8>(ctx, v412, v411);
    let mut v414: u64 = v163
        .wrapping_add(46 as u64);
    let mut v415: u64 = prefix_read_sized::<1>(ctx, v414);
    let mut v416: u32 = v415 as u32;
    let mut v417: u32 = v416 & 255u32;
    let mut v418: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v419: u64 = prefix_read_sized::<8>(ctx, v418);
    let mut v420: u64 = v419
        .wrapping_add(5265 as u64);
    let mut v421: u64 = prefix_read_sized::<1>(ctx, v420);
    let mut v422: u32 = v421 as u32;
    let mut v423: u32 = v422 & 255u32;
    let mut v424: u32 = v423 ^ 50u32;
    let mut v425: u32 = v424 << 1 as u64;
    let mut v426: u32 = v425 & 90u32;
    let mut v427: u32 = v424.wrapping_sub(v426);
    let mut v428: u32 = v427 << 24 as u64;
    let mut v429: u32 = v393 ^ 50u32;
    let mut v430: u32 = v429 << 1 as u64;
    let mut v431: u32 = v430 & 440u32;
    let mut v432: u32 = v429.wrapping_add(1385745372u32);
    let mut v433: u32 = v432.wrapping_sub(v431);
    let mut v434: u64 = v163
        .wrapping_add(2754 as u64);
    let mut v435: u64 = prefix_read_sized::<1>(ctx, v434);
    let mut v436: u32 = v435 as u32;
    let mut v437: u32 = v436 & 255u32;
    let mut v438: u32 = v385 ^ 1195240335u32;
    let mut v439: u32 = v433 ^ 1385745372u32;
    let mut v440: u32 = v438 | v439;
    let mut v441: u32 = v440 << 1 as u64;
    let mut v442: u32 = v441 & 11004974u32;
    let mut v443: u32 = v440.wrapping_sub(v442);
    let mut v444: u32 = v443 << 8 as u64;
    let mut v445: u32 = v417 ^ 50u32;
    let mut v446: u32 = v417 << 1 as u64;
    let mut v447: u32 = v446 & 392u32;
    let mut v448: u32 = v445.wrapping_sub(v447);
    let mut v449: u32 = v448 << 16 as u64;
    let mut v450: u32 = v437 ^ 50u32;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 276u32;
    let mut v453: u32 = v450.wrapping_sub(v452);
    let mut v454: u32 = v453 << 8 as u64;
    let mut v455: u32 = v444.wrapping_add(3556120320u32);
    let mut v456: u32 = v455 ^ 3556120320u32;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 1951418368u32;
    let mut v459: u32 = v456.wrapping_add(975709435u32);
    let mut v460: u32 = v459.wrapping_sub(v458);
    let mut v461: u32 = v428.wrapping_add(754974720u32);
    let mut v462: u32 = v461 ^ 754974720u32;
    let mut v463: u32 = v462 << 1 as u64;
    let mut v464: u32 = v463 & 2315255808u32;
    let mut v465: u32 = v462.wrapping_add(1160379538u32);
    let mut v466: u32 = v465.wrapping_sub(v464);
    let mut v467: u32 = v449.wrapping_add(2848194560u32);
    let mut v468: u32 = v467 ^ 2848194560u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 130809856u32;
    let mut v471: u32 = v468.wrapping_add(65447525u32);
    let mut v472: u32 = v471.wrapping_sub(v470);
    let mut v473: u32 = v454.wrapping_add(2448787968u32);
    let mut v474: u32 = v473 ^ 2448787968u32;
    let mut v475: u32 = v474 << 1 as u64;
    let mut v476: u32 = v475 & 625867264u32;
    let mut v477: u32 = v474.wrapping_add(1386675660u32);
    let mut v478: u32 = v477.wrapping_sub(v476);
    let mut v479: u32 = v472 ^ 65447525u32;
    let mut v480: u32 = v478 ^ 1386675660u32;
    let mut v481: u32 = v480 | v479;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 1892915896u32;
    let mut v484: u32 = v481.wrapping_add(946457948u32);
    let mut v485: u32 = v484.wrapping_sub(v483);
    let mut v486: u32 = v466 ^ 1160379538u32;
    let mut v487: u32 = v485 ^ 946457948u32;
    let mut v488: u32 = v487 | v486;
    let mut v489: u32 = v488 << 1 as u64;
    let mut v490: u32 = v489 & 1071070770u32;
    let mut v491: u32 = v488.wrapping_add(535535385u32);
    let mut v492: u32 = v491.wrapping_sub(v490);
    let mut v493: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v494: u64 = prefix_read_sized::<8>(ctx, v493);
    let mut v495: u64 = v494
        .wrapping_add(5682 as u64);
    let mut v496: u64 = prefix_read_sized::<1>(ctx, v495);
    let mut v497: u32 = v496 as u32;
    let mut v498: u32 = v497 & 255u32;
    let mut v499: u32 = v498 ^ 50u32;
    let mut v500: u32 = v499 << 1 as u64;
    let mut v501: u32 = v500 & 240u32;
    let mut v502: u32 = v499.wrapping_sub(v501);
    let mut v503: u32 = v502 << 8 as u64;
    let mut v504: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v505: u64 = prefix_read_sized::<8>(ctx, v504);
    let mut v506: u64 = v505
        .wrapping_add(1328 as u64);
    let mut v507: u64 = prefix_read_sized::<1>(ctx, v506);
    let mut v508: u32 = v507 as u32;
    let mut v509: u32 = v508 & 255u32;
    let mut v510: u64 = v146
        .wrapping_add(1548 as u64);
    let mut v511: u64 = prefix_read_sized::<1>(ctx, v510);
    let mut v512: u32 = v511 as u32;
    let mut v513: u32 = v512 & 255u32;
    let mut v514: u32 = v492 ^ 535535385u32;
    let mut v515: u32 = v402 ^ 223428797u32;
    let mut v516: u32 = v514 | v515;
    let mut v517: u64 = v516 as u64;
    let mut v518: u64 = v7
        .wrapping_add(18446744073709542944 as u64);
    prefix_write_sized::<8>(ctx, v518, v517);
    let mut v520: u32 = v513 ^ 50u32;
    let mut v521: u32 = v520 << 1 as u64;
    let mut v522: u32 = v521 & 118u32;
    let mut v523: u32 = v520.wrapping_sub(v522);
    let mut v524: u32 = v523 << 16 as u64;
    let mut v525: u64 = v335 ^ (50 as u64);
    let mut v526: u64 = v525 << 1 as u64;
    let mut v527: u64 = v526 & (12 as u64);
    let mut v528: u64 = v525.wrapping_sub(v527);
    let mut v529: u32 = v528 as u32;
    let mut v530: u32 = v529.wrapping_add(363124230u32);
    let mut v531: u32 = v460 ^ 975709435u32;
    let mut v532: u32 = v530 ^ 363124230u32;
    let mut v533: u32 = v531 | v532;
    let mut v534: u64 = v533 as u64;
    let mut v535: u64 = prefix_read_sized::<8>(ctx, v125);
    let mut v536: u64 = v535
        .wrapping_add(5318 as u64);
    let mut v537: u64 = prefix_read_sized::<1>(ctx, v536);
    let mut v538: u32 = v537 as u32;
    let mut v539: u32 = v538 & 255u32;
    let mut v540: u32 = v539 ^ 50u32;
    let mut v541: u32 = v540 << 1 as u64;
    let mut v542: u32 = v541 & 96u32;
    let mut v543: u32 = v540.wrapping_sub(v542);
    let mut v544: u32 = v524.wrapping_add(557514752u32);
    let mut v545: u32 = v544 ^ 557514752u32;
    let mut v546: u32 = v545 << 1 as u64;
    let mut v547: u32 = v546 & 2008285184u32;
    let mut v548: u32 = v545.wrapping_add(2077924455u32);
    let mut v549: u32 = v548.wrapping_sub(v547);
    let mut v550: u32 = v503.wrapping_add(2694346752u32);
    let mut v551: u32 = v550 ^ 2694346752u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 209004032u32;
    let mut v554: u32 = v551.wrapping_add(104502054u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u64 = v163
        .wrapping_add(4438 as u64);
    let mut v557: u64 = prefix_read_sized::<1>(ctx, v556);
    let mut v558: u32 = v557 as u32;
    let mut v559: u32 = v558 & 255u32;
    let mut v560: u32 = v543 << 8 as u64;
    let mut v561: u32 = v549 ^ 2077924455u32;
    let mut v562: u32 = v555 ^ 104502054u32;
    let mut v563: u32 = v561 | v562;
    let mut v564: u32 = v563 << 1 as u64;
    let mut v565: u32 = v564 & 2068750924u32;
    let mut v566: u32 = v563.wrapping_add(2108117286u32);
    let mut v567: u32 = v566.wrapping_sub(v565);
    let mut v568: u32 = v559 ^ 50u32;
    let mut v569: u32 = v568 << 1 as u64;
    let mut v570: u32 = v569 & 72u32;
    let mut v571: u32 = v568.wrapping_add(1535842596u32);
    let mut v572: u32 = v571.wrapping_sub(v570);
    let mut v573: u32 = v567 ^ 2108117286u32;
    let mut v574: u32 = v572 ^ 1535842596u32;
    let mut v575: u32 = v573 | v574;
    let mut v576: u32 = v575 << 1 as u64;
    let mut v577: u32 = v576 & 13235684u32;
    let mut v578: u32 = v575.wrapping_sub(v577);
    let mut v579: u32 = v578 << 8 as u64;
    let mut v580: u64 = v163
        .wrapping_add(2496 as u64);
    let mut v581: u64 = prefix_read_sized::<1>(ctx, v580);
    let mut v582: u32 = v581 as u32;
    let mut v583: u32 = v582 & 255u32;
    let mut v584: u32 = v583 ^ 50u32;
    let mut v585: u32 = v584 << 1 as u64;
    let mut v586: u32 = v585 & 206u32;
    let mut v587: u32 = v584.wrapping_sub(v586);
    let mut v588: u32 = v587 << 16 as u64;
    let mut v589: u32 = v579.wrapping_add(1694167552u32);
    let mut v590: u32 = v589 ^ 1694167552u32;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 3460188672u32;
    let mut v593: u32 = v590.wrapping_add(1730094542u32);
    let mut v594: u32 = v593.wrapping_sub(v592);
    let mut v595: u32 = v509 ^ 50u32;
    let mut v596: u32 = v595 << 1 as u64;
    let mut v597: u32 = v596 & 246u32;
    let mut v598: u32 = v595.wrapping_add(1212472187u32);
    let mut v599: u32 = v598.wrapping_sub(v597);
    let mut v600: u64 = v163
        .wrapping_add(5333 as u64);
    let mut v601: u64 = prefix_read_sized::<1>(ctx, v600);
    let mut v602: u32 = v601 as u32;
    let mut v603: u32 = v602 & 255u32;
    let mut v604: u32 = v594 ^ 1730094542u32;
    let mut v605: u32 = v599 ^ 1212472187u32;
    let mut v606: u32 = v604 | v605;
    let mut v607: u64 = v606 as u64;
    let mut v608: u32 = v603 ^ 50u32;
    let mut v609: u32 = v603 << 1 as u64;
    let mut v610: u32 = v609 & 384u32;
    let mut v611: u32 = v608.wrapping_sub(v610);
    let mut v612: u32 = v588.wrapping_add(2456223744u32);
    let mut v613: u32 = v612 ^ 2456223744u32;
    let mut v614: u32 = v613 << 1 as u64;
    let mut v615: u32 = v614 & 867434496u32;
    let mut v616: u32 = v613.wrapping_add(433778807u32);
    let mut v617: u32 = v616.wrapping_sub(v615);
    let mut v618: u32 = v560.wrapping_add(1215049728u32);
    let mut v619: u32 = v618 ^ 1215049728u32;
    let mut v620: u32 = v619 << 1 as u64;
    let mut v621: u32 = v620 & 1286199808u32;
    let mut v622: u32 = v619.wrapping_add(643100042u32);
    let mut v623: u32 = v622.wrapping_sub(v621);
    let mut v624: u64 = v163
        .wrapping_add(3907 as u64);
    let mut v625: u64 = prefix_read_sized::<1>(ctx, v624);
    let mut v626: u32 = v625 as u32;
    let mut v627: u32 = v626 & 255u32;
    let mut v628: u32 = v617 ^ 433778807u32;
    let mut v629: u32 = v623 ^ 643100042u32;
    let mut v630: u32 = v628 | v629;
    let mut v631: u32 = v630 << 1 as u64;
    let mut v632: u32 = v631 & 1106703708u32;
    let mut v633: u32 = v630.wrapping_add(553351854u32);
    let mut v634: u32 = v633.wrapping_sub(v632);
    let mut v635: u32 = v627 ^ 50u32;
    let mut v636: u32 = v627 << 1 as u64;
    let mut v637: u32 = v636 & 272u32;
    let mut v638: u32 = v635.wrapping_sub(v637);
    let mut v639: u64 = v146
        .wrapping_add(3687 as u64);
    let mut v640: u64 = prefix_read_sized::<1>(ctx, v639);
    let mut v641: u32 = v640 as u32;
    let mut v642: u32 = v641 & 255u32;
    let mut v643: u32 = v642 ^ 50u32;
    let mut v644: u32 = v643 << 1 as u64;
    let mut v645: u32 = v644 & 172u32;
    let mut v646: u32 = v643.wrapping_add(1065575510u32);
    let mut v647: u32 = v646.wrapping_sub(v645);
    let mut v648: u32 = v634 ^ 553351854u32;
    let mut v649: u32 = v647 ^ 1065575510u32;
    let mut v650: u32 = v648 | v649;
    let mut v651: u32 = v650 << 1 as u64;
    let mut v652: u32 = v651 & 3340260u32;
    let mut v653: u32 = v650.wrapping_sub(v652);
    let mut v654: u32 = v653 << 8 as u64;
    let mut v655: u32 = v654.wrapping_add(427553280u32);
    let mut v656: u32 = v655 ^ 427553280u32;
    let mut v657: u32 = v656 << 1 as u64;
    let mut v658: u32 = v657 & 3083686912u32;
    let mut v659: u32 = v656.wrapping_add(1541843517u32);
    let mut v660: u32 = v659.wrapping_sub(v658);
    let mut v661: u64 = v163
        .wrapping_add(630 as u64);
    let mut v662: u64 = prefix_read_sized::<1>(ctx, v661);
    let mut v663: u64 = v662 & (255 as u64);
    let mut v664: u64 = v663 ^ (50 as u64);
    let mut v665: u64 = v664 << 1 as u64;
    let mut v666: u64 = v665 & (350 as u64);
    let mut v667: u64 = v664.wrapping_sub(v666);
    let mut v668: u32 = v667 as u32;
    let mut v669: u32 = v668.wrapping_add(2092962223u32);
    let mut v670: u32 = v611 << 8 as u64;
    let mut v671: u32 = v638 << 16 as u64;
    let mut v672: u32 = v660 ^ 1541843517u32;
    let mut v673: u32 = v669 ^ 2092962223u32;
    let mut v674: u32 = v672 | v673;
    let mut v675: u64 = v674 as u64;
    let mut v676: u32 = v671.wrapping_add(1065877504u32);
    let mut v677: u32 = v676 ^ 1065877504u32;
    let mut v678: u32 = v677 << 1 as u64;
    let mut v679: u32 = v678 & 28049408u32;
    let mut v680: u32 = v677.wrapping_add(14074726u32);
    let mut v681: u32 = v680.wrapping_sub(v679);
    let mut v682: u32 = v670.wrapping_add(3387342848u32);
    let mut v683: u32 = v682 ^ 3387342848u32;
    let mut v684: u32 = v682 & 524544u32;
    let mut v685: u32 = v683 & 1979707136u32;
    let mut v686: u32 = v685 ^ v684;
    let mut v687: u32 = v683.wrapping_add(1442311801u32);
    let mut v688: u32 = v686 << 1 as u64;
    let mut v689: u32 = v687.wrapping_sub(v688);
    let mut v690: u32 = v681 ^ 14074726u32;
    let mut v691: u32 = v689 ^ 1442311801u32;
    let mut v692: u32 = v691 | v690;
    let mut v693: u32 = v692 << 1 as u64;
    let mut v694: u32 = v693 & 1463041590u32;
    let mut v695: u32 = v692.wrapping_add(731520795u32);
    let mut v696: u32 = v695.wrapping_sub(v694);
    let mut v697: u64 = prefix_read_sized::<8>(ctx, v151);
    let mut v698: u64 = v697
        .wrapping_add(3065 as u64);
    let mut v699: u64 = prefix_read_sized::<1>(ctx, v698);
    let mut v700: u32 = v699 as u32;
    let mut v701: u32 = v700 & 255u32;
    let mut v702: u32 = v701 ^ 50u32;
    let mut v703: u32 = v702 << 1 as u64;
    let mut v704: u32 = v703 & 490u32;
    let mut v705: u32 = v702.wrapping_add(1366320885u32);
    let mut v706: u32 = v705.wrapping_sub(v704);
    let mut v707: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v708: u64 = prefix_read_sized::<8>(ctx, v707);
    let mut v709: u64 = v708
        .wrapping_add(1146 as u64);
    let mut v710: u64 = prefix_read_sized::<1>(ctx, v709);
    let mut v711: u64 = v710 & (255 as u64);
    let mut v712: u32 = v696 ^ 731520795u32;
    let mut v713: u32 = v706 ^ 1366320885u32;
    let mut v714: u32 = v712 | v713;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 3232168u32;
    let mut v717: u32 = v714.wrapping_sub(v716);
    let mut v718: u32 = v717 << 8 as u64;
    let mut v719: u32 = v718.wrapping_add(413717504u32);
    let mut v720: u32 = v719 ^ 413717504u32;
    let mut v721: u32 = v720 << 1 as u64;
    let mut v722: u32 = v721 & 3217826816u32;
    let mut v723: u32 = v720.wrapping_add(1608913517u32);
    let mut v724: u32 = v723.wrapping_sub(v722);
    let mut v725: u64 = v711 ^ (50 as u64);
    let mut v726: u64 = v725 << 1 as u64;
    let mut v727: u64 = v726 & (474 as u64);
    let mut v728: u64 = v725.wrapping_sub(v727);
    let mut v729: u32 = v728 as u32;
    let mut v730: u32 = v729.wrapping_add(953799917u32);
    let mut v731: u32 = v724 ^ 1608913517u32;
    let mut v732: u32 = v730 ^ 953799917u32;
    let mut v733: u32 = v731 | v732;
    let mut v734: u64 = v733 as u64;
    let mut v735: u64 = v535
        .wrapping_add(1510 as u64);
    let mut v736: u64 = prefix_read_sized::<1>(ctx, v735);
    let mut v737: u32 = v736 as u32;
    let mut v738: u32 = v737 & 255u32;
    let mut v739: u32 = v738 ^ 50u32;
    let mut v740: u32 = v739 << 1 as u64;
    let mut v741: u32 = v740 & 48u32;
    let mut v742: u32 = v739.wrapping_sub(v741);
    let mut v743: u64 = prefix_read_sized::<8>(ctx, v493);
    let mut v744: u64 = v743
        .wrapping_add(994 as u64);
    let mut v745: u64 = prefix_read_sized::<1>(ctx, v744);
    let mut v746: u32 = v745 as u32;
    let mut v747: u32 = v746 & 255u32;
    let mut v748: u32 = v747 ^ 50u32;
    let mut v749: u32 = v748 << 1 as u64;
    let mut v750: u32 = v749 & 248u32;
    let mut v751: u32 = v748.wrapping_add(2074218108u32);
    let mut v752: u32 = v751.wrapping_sub(v750);
    let mut v753: u64 = v163
        .wrapping_add(1912 as u64);
    let mut v754: u64 = prefix_read_sized::<1>(ctx, v753);
    let mut v755: u32 = v754 as u32;
    let mut v756: u32 = v755 & 255u32;
    let mut v757: u32 = v756 ^ 50u32;
    let mut v758: u32 = v757 << 1 as u64;
    let mut v759: u32 = v758 & 436u32;
    let mut v760: u32 = v757.wrapping_sub(v759);
    let mut v761: u64 = v708
        .wrapping_add(5720 as u64);
    let mut v762: u64 = prefix_read_sized::<1>(ctx, v761);
    let mut v763: u32 = v762 as u32;
    let mut v764: u32 = v763 & 255u32;
    let mut v765: u32 = v764 ^ 50u32;
    let mut v766: u32 = v765 << 1 as u64;
    let mut v767: u32 = v766 & 150u32;
    let mut v768: u32 = v765.wrapping_sub(v767);
    let mut v769: u64 = v708
        .wrapping_add(3376 as u64);
    let mut v770: u64 = prefix_read_sized::<1>(ctx, v769);
    let mut v771: u32 = v770 as u32;
    let mut v772: u32 = v771 & 255u32;
    let mut v773: u32 = v772 ^ 50u32;
    let mut v774: u32 = v773 << 1 as u64;
    let mut v775: u32 = v774 & 160u32;
    let mut v776: u32 = v773.wrapping_sub(v775);
    let mut v777: u32 = v742 << 16 as u64;
    let mut v778: u32 = v777.wrapping_add(3038248960u32);
    let mut v779: u32 = v778 ^ 3038248960u32;
    let mut v780: u32 = v779 << 1 as u64;
    let mut v781: u32 = v780 & 195559424u32;
    let mut v782: u32 = v779.wrapping_add(1171582653u32);
    let mut v783: u32 = v782.wrapping_sub(v781);
    let mut v784: u32 = v760 << 8 as u64;
    let mut v785: u32 = v784.wrapping_add(1101847040u32);
    let mut v786: u32 = v785 ^ 1101847040u32;
    let mut v787: u64 = v786 as u64;
    let mut v788: u32 = v786 << 1 as u64;
    let mut v789: u32 = v788 & 529053696u32;
    let mut v790: u32 = v786.wrapping_add(264526852u32);
    let mut v791: u32 = v790.wrapping_sub(v789);
    let mut v792: u32 = v783 ^ 1171582653u32;
    let mut v793: u32 = v791 ^ 264526852u32;
    let mut v794: u32 = v793 | v792;
    let mut v795: u64 = v794 as u64;
    let mut v796: u32 = v794 << 1 as u64;
    let mut v797: u32 = v796 & 2146575350u32;
    let mut v798: u32 = v794.wrapping_add(2147029499u32);
    let mut v799: u32 = v798.wrapping_sub(v797);
    let mut v800: u32 = v799 ^ 2147029499u32;
    let mut v801: u32 = v752 ^ 2074218108u32;
    let mut v802: u32 = v800 | v801;
    let mut v803: u32 = v802 << 1 as u64;
    let mut v804: u32 = v803 & 1829438u32;
    let mut v805: u32 = v802.wrapping_sub(v804);
    let mut v806: u32 = v805 << 8 as u64;
    let mut v807: u32 = v806.wrapping_add(2381651712u32);
    let mut v808: u32 = v807 ^ 2381651712u32;
    let mut v809: u32 = v808 << 1 as u64;
    let mut v810: u32 = v809 & 3390426112u32;
    let mut v811: u32 = v808.wrapping_add(1695213240u32);
    let mut v812: u32 = v811.wrapping_sub(v810);
    let mut v813: u32 = v768 << 16 as u64;
    let mut v814: u32 = v813.wrapping_add(256573440u32);
    let mut v815: u32 = v814 ^ 256573440u32;
    let mut v816: u32 = v815 << 1 as u64;
    let mut v817: u32 = v816 & 1017643008u32;
    let mut v818: u32 = v815.wrapping_add(508821746u32);
    let mut v819: u32 = v818.wrapping_sub(v817);
    let mut v820: u32 = v776 << 8 as u64;
    let mut v821: u32 = v820.wrapping_add(1033326592u32);
    let mut v822: u32 = v821 ^ 1033326592u32;
    let mut v823: u32 = v822 << 1 as u64;
    let mut v824: u32 = v823 & 1367883776u32;
    let mut v825: u32 = v822.wrapping_add(683942137u32);
    let mut v826: u32 = v825.wrapping_sub(v824);
    let mut v827: u32 = v819 ^ 508821746u32;
    let mut v828: u32 = v826 ^ 683942137u32;
    let mut v829: u32 = v828 | v827;
    let mut v830: u32 = v829 << 1 as u64;
    let mut v831: u32 = v830 & 2729931654u32;
    let mut v832: u32 = v829.wrapping_add(1364965827u32);
    let mut v833: u32 = v832.wrapping_sub(v831);
    let mut v834: u32 = v812 ^ 1695213240u32;
    let mut v835: u32 = v357 ^ 1280683582u32;
    let mut v836: u32 = v834 | v835;
    let mut v837: u64 = v836 as u64;
    let mut v838: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v838, v163);
    let mut v840: u64 = v163
        .wrapping_add(4385 as u64);
    let mut v841: u64 = prefix_read_sized::<1>(ctx, v840);
    let mut v842: u32 = v841 as u32;
    let mut v843: u32 = v842 & 255u32;
    let mut v844: u32 = v843 ^ 50u32;
    let mut v845: u32 = v844 << 1 as u64;
    let mut v846: u32 = v845 & 366u32;
    let mut v847: u32 = v844.wrapping_add(288272055u32);
    let mut v848: u32 = v847.wrapping_sub(v846);
    let mut v849: u32 = v833 ^ 1364965827u32;
    let mut v850: u32 = v848 ^ 288272055u32;
    let mut v851: u32 = v849 | v850;
    let mut v852: u32 = v851 << 1 as u64;
    let mut v853: u32 = v852 & 7786414u32;
    let mut v854: u32 = v851.wrapping_sub(v853);
    let mut v855: u32 = v854 << 8 as u64;
    let mut v856: u32 = v855.wrapping_add(996660992u32);
    let mut v857: u32 = v856 ^ 996660992u32;
    let mut v858: u32 = v857 << 1 as u64;
    let mut v859: u32 = v858 & 3989052928u32;
    let mut v860: u32 = v857.wrapping_add(1994526612u32);
    let mut v861: u32 = v860.wrapping_sub(v859);
    let mut v862: u64 = v535
        .wrapping_add(190 as u64);
    let mut v863: u64 = prefix_read_sized::<1>(ctx, v862);
    let mut v864: u32 = v863 as u32;
    let mut v865: u32 = v864 & 255u32;
    let mut v866: u32 = v865 ^ 50u32;
    let mut v867: u32 = v866 << 1 as u64;
    let mut v868: u32 = v867 & 108u32;
    let mut v869: u32 = v866.wrapping_add(2123311670u32);
    let mut v870: u32 = v869.wrapping_sub(v868);
    let mut v871: u32 = v861 ^ 1994526612u32;
    let mut v872: u32 = v870 ^ 2123311670u32;
    let mut v873: u32 = v871 | v872;
    let mut v874: u64 = v873 as u64;
    let mut v875: u64 = v5 << 32 as u64;
    let mut v876: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v877: u64 = (v875 as i64 >> 30 as u64)
        as u64;
    let mut v878: u64 = v876.wrapping_add(v877);
    let mut v879: u64 = prefix_read_sized::<4>(ctx, v878);
    let mut v880: u64 = v879 << 32 as u64;
    let mut v881: u64 = (v880 as i64 >> 32 as u64)
        as u64;
    let mut v882: u64 = p1
        .wrapping_add(2924731 as u64);
    let mut v883: u64 = v882.wrapping_add(v881);
    let mut v884: u64 = v5.wrapping_add(4 as u64);
    let mut v885: u64 = v884 & (4294967295 as u64);
    let mut v886: u64 = v7
        .wrapping_add(18446744073709547520 as u64);
    let mut v887: u64 = prefix_read_sized::<8>(ctx, v886);
    let mut v888: u64 = v887
        .wrapping_add(799813636 as u64);
    let mut v889: u64 = v888 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v886, v889);
    let mut v891: u64 = v7
        .wrapping_add(18446744073709548120 as u64);
    let mut v892: u64 = prefix_read_sized::<8>(ctx, v891);
    let mut v893: u64 = v892
        .wrapping_add(952804973 as u64);
    let mut v894: u64 = v893 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v891, v894);
    let mut v896: u64 = v7
        .wrapping_add(18446744073709550120 as u64);
    let mut v897: u64 = prefix_read_sized::<8>(ctx, v896);
    let mut v898: u64 = v897
        .wrapping_add(571002173 as u64);
    let mut v899: u64 = v898 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v896, v899);
    let mut v901: u64 = v7
        .wrapping_add(18446744073709546784 as u64);
    let mut v902: u64 = prefix_read_sized::<8>(ctx, v901);
    let mut v903: u64 = v902
        .wrapping_add(1258266493 as u64);
    let mut v904: u64 = v903 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v901, v904);
    let mut v906: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v907: u64 = prefix_read_sized::<4>(ctx, v906);
    let mut v908: u64 = v907 & (1599627272 as u64);
    prefix_write_sized::<4>(ctx, v906, v908);
    let mut v910: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v911: u64 = prefix_read_sized::<4>(ctx, v910);
    let mut v912: u64 = v911 & (1905609946 as u64);
    prefix_write_sized::<4>(ctx, v910, v912);
    let mut v914: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v915: u64 = prefix_read_sized::<4>(ctx, v914);
    let mut v916: u64 = v915 & (1142004346 as u64);
    prefix_write_sized::<4>(ctx, v914, v916);
    let mut v918: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v919: u64 = prefix_read_sized::<4>(ctx, v918);
    let mut v920: u64 = v919 & (2516532986 as u64);
    prefix_write_sized::<4>(ctx, v918, v920);
    let mut v922: u64 = prefix_read_sized::<8>(ctx, v271);
    let mut v923: u32 = v922 as u32;
    let mut v924: u32 = v923 << 1 as u64;
    let mut v925: u32 = v924 ^ v923;
    let mut v926: u8 = ((v924 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v927: u8 = v924 as u8;
    let mut v928: u8 = (v927 as u64 >> 4 as u64)
        as u8;
    let mut v929: u8 = v928 ^ v927;
    let mut v930: u8 = (v929 as u64 >> 2 as u64)
        as u8;
    let mut v931: u8 = v930 ^ v929;
    let mut v932: u8 = (v931 as u64 >> 1 as u64)
        as u8;
    let mut v933: u8 = v932 ^ v931;
    let mut v934: u64 = v924 as u64;
    prefix_write_sized::<4>(ctx, v102, v934);
    let mut v936: u64 = prefix_read_sized::<8>(ctx, v302);
    let mut v937: u64 = v936 << 1 as u64;
    let mut v938: u64 = v937 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v107, v938);
    let mut v940: u64 = prefix_read_sized::<8>(ctx, v412);
    let mut v941: u64 = v940 << 1 as u64;
    let mut v942: u64 = v941 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v115, v942);
    let mut v944: u64 = prefix_read_sized::<8>(ctx, v518);
    let mut v945: u64 = v944 << 1 as u64;
    let mut v946: u64 = v945 & (4294967294 as u64);
    let mut v947: u64 = v7
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<4>(ctx, v947, v946);
    let mut v949: u64 = v7
        .wrapping_add(18446744073709550144 as u64);
    prefix_write_sized::<8>(ctx, v949, v534);
    let mut v951: u32 = v533 << 1 as u64;
    let mut v952: u64 = v951 as u64;
    let mut v953: u64 = v7
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<4>(ctx, v953, v952);
    let mut v955: u64 = v7
        .wrapping_add(18446744073709546800 as u64);
    prefix_write_sized::<8>(ctx, v955, v607);
    let mut v957: u32 = v606 << 1 as u64;
    let mut v958: u64 = v957 as u64;
    let mut v959: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<4>(ctx, v959, v958);
    let mut v961: u64 = v7
        .wrapping_add(18446744073709547600 as u64);
    prefix_write_sized::<8>(ctx, v961, v675);
    let mut v963: u32 = v674 << 1 as u64;
    let mut v964: u64 = v963 as u64;
    let mut v965: u64 = v7
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<4>(ctx, v965, v964);
    let mut v967: u32 = v733 << 1 as u64;
    let mut v968: u64 = v967 as u64;
    let mut v969: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<4>(ctx, v969, v968);
    let mut v971: u64 = v7
        .wrapping_add(18446744073709540600 as u64);
    prefix_write_sized::<8>(ctx, v971, v837);
    let mut v973: u32 = v836 << 1 as u64;
    let mut v974: u64 = v973 as u64;
    let mut v975: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<4>(ctx, v975, v974);
    let mut v977: u64 = v7
        .wrapping_add(18446744073709546848 as u64);
    prefix_write_sized::<8>(ctx, v977, v874);
    let mut v979: u32 = v873 << 1 as u64;
    let mut v980: u64 = v979 as u64;
    let mut v981: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<4>(ctx, v981, v980);
    let mut v983: u64 = p1
        .wrapping_add(2928209 as u64);
    let mut v984: u64 = v883.wrapping_sub(p1);
    *p0 = v980;
    *v0 = v787;
    *v1 = v883;
    *v2 = v874;
    *v3 = v795;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = 2015387115 as u64;
    *v12 = v734;
    *v13 = v607;
    *v14 = v535;
    *v16 = 2859588109 as u64;
    *v18 = v885;
    *v20 = v983;
    *v22 = v675;
    let mut v1001: u64 = v922 >> 31 as u64;
    let mut v1002: u64 = v1001 & (1 as u64);
    let mut v1003: u8 = v933 << 2 as u64;
    let mut v1004: u8 = v1003 & 4u8;
    let mut v1005: u8 = v1004 ^ 4u8;
    let mut v1006: u64 = v1005 as u64;
    let mut v1007: u64 = (if v926 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1008: u32 = (v924 as u64 >> 24 as u64)
        as u32;
    let mut v1009: u32 = v1008 & 128u32;
    let mut v1010: u64 = v1009 as u64;
    let mut v1011: u32 = (v925 as u64 >> 20 as u64)
        as u32;
    let mut v1012: u32 = v1011 & 2048u32;
    let mut v1013: u64 = v1012 as u64;
    let mut v1014: u64 = v1007 | v1002;
    let mut v1015: u64 = v1014 | v1010;
    let mut v1016: u64 = v1015 | v1013;
    let mut v1017: u64 = v1016 | v1006;
    *v23 = v1017;
    *v24 = 2245 as u64;
    return v984;
}
pub(crate) unsafe fn temari_spc_key_setup_2cae00(ctx: *mut super::prefix_context, 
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
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(1446 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v33;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v65: u8 = v45 << 2 as u64;
    let mut v66: u8 = v65 & 4u8;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v36 & (128 as u64);
    let mut v71: u64 = v69 | v70;
    let mut v72: u64 = v71 | v68;
    *v30 = v72;
    *v31 = 2245 as u64;
    return 2928143 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cae0f(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 75u32;
    let mut v32: u32 = v30 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v6 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v4);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v14 & (4294967295 as u64);
    let mut v42: u8 = ((v41 == (2015387370 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v43: u64 = v14.wrapping_add(1 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v34 as u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: u32 = v24 as u32;
    let mut v50: u32 = v42 as u32;
    let mut v51: u32 = v49.wrapping_sub(v50);
    let mut v52: u64 = v51 as u64;
    let mut v53: u32 = v49.wrapping_add(v50);
    let mut v54: u64 = v53 as i32 as u64;
    let mut v55: u64 = v54 << 2 as u64;
    let mut v56: u64 = v55.wrapping_add(v20);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = v59.wrapping_add(v26);
    let mut v61: u8 = ((v60 < v59) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v62: u64 = v26 ^ v59;
    let mut v63: u64 = v62
        ^ (18446744073709551615 as u64);
    let mut v64: u64 = v60 ^ v59;
    let mut v65: u64 = v64 & v63;
    let mut v66: u8 = ((v60 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v67: u8 = v60 as u8;
    let mut v68: u8 = (v67 as u64 >> 4 as u64) as u8;
    let mut v69: u8 = v68 ^ v67;
    let mut v70: u8 = (v69 as u64 >> 2 as u64) as u8;
    let mut v71: u8 = v70 ^ v69;
    let mut v72: u8 = (v71 as u64 >> 1 as u64) as u8;
    let mut v73: u8 = v72 ^ v71;
    *p0 = v60;
    *v1 = v2;
    *v3 = v4;
    *v5 = v52;
    *v48 = v45;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v44;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v52;
    *v25 = v26;
    *v27 = v28;
    let mut v90: u8 = v73 << 2 as u64;
    let mut v91: u8 = v90 & 4u8;
    let mut v92: u8 = v61;
    let mut v93: u8 = v91 | v92;
    let mut v94: u8 = v93 ^ 4u8;
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = (if v66 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v97: u64 = v60 >> 56 as u64;
    let mut v98: u64 = v97 & (128 as u64);
    let mut v99: u64 = v65 >> 52 as u64;
    let mut v100: u64 = v99 & (2048 as u64);
    let mut v101: u64 = v98 | v96;
    let mut v102: u64 = v101 | v100;
    let mut v103: u64 = v102 | v95;
    *v47 = v103;
    *v46 = 2245 as u64;
    let mut v106: u64 = v60.wrapping_sub(p1);
    return v106;
}
