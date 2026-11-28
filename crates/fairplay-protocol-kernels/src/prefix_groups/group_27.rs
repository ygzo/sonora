#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_key_setup_2cfa57_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2cfa57_chunk_0(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_key_setup_2cfa57_state,
) -> u32 {
    let mut v0: u64 = *(*s).p0;
    (*s).v1 = ((*s).p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v2 = ((*s).p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v3 = ((*s).p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v4 = ((*s).p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *(*s).v4;
    (*s).v6 = ((*s).p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v7 = ((*s).p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v8 = *(*s).v7;
    (*s).v9 = ((*s).p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v10 = *(*s).v9;
    (*s).v11 = ((*s).p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *(*s).v11;
    (*s).v13 = ((*s).p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *(*s).v13;
    (*s).v15 = ((*s).p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *(*s).v15;
    (*s).v17 = ((*s).p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *(*s).v17;
    (*s).v19 = ((*s).p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v20 = ((*s).p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *(*s).v20;
    (*s).v22 = ((*s).p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *(*s).v22;
    (*s).v24 = ((*s).p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *(*s).v24;
    (*s).v26 = ((*s).p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v27 = ((*s).p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549904 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    (*s).v30 = (*s)
        .v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, (*s).v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = (*s)
        .v8
        .wrapping_add(18446744073709540808 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    (*s).v37 = (*s)
        .v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, (*s).v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550208 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    (*s).v44 = (*s)
        .v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, (*s).v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = (*s)
        .v8
        .wrapping_add(18446744073709546952 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    (*s).v51 = (*s)
        .v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, (*s).v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = (*s)
        .v8
        .wrapping_add(18446744073709540688 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    (*s).v58 = (*s)
        .v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, (*s).v58);
    let mut v60: u64 = v57.wrapping_sub(v59);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = (*s)
        .v8
        .wrapping_add(18446744073709546792 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    (*s).v65 = (*s)
        .v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, (*s).v65);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v68);
    (*s).v70 = (*s)
        .v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, (*s).v70);
    let mut v72: u32 = v71 as u32;
    let mut v73: u32 = v72 ^ 50u32;
    let mut v74: u32 = v73 << 1 as u64;
    let mut v75: u32 = v74 & 16777150u32;
    let mut v76: u32 = v73.wrapping_sub(v75);
    let mut v77: u32 = v21 as u32;
    let mut v78: u32 = v77 ^ 50u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 82u32;
    let mut v81: u32 = v78.wrapping_sub(v80);
    let mut v82: u32 = v81 << 16 as u64;
    let mut v83: u32 = v82.wrapping_add(3962109952u32);
    let mut v84: u32 = v83 ^ 3962109952u32;
    let mut v85: u32 = v84 & 1878654976u32;
    let mut v86: u32 = v83 & 5242880u32;
    let mut v87: u32 = v85 ^ v86;
    let mut v88: u32 = v84.wrapping_add(1873442683u32);
    let mut v89: u32 = v87 << 1 as u64;
    let mut v90: u32 = v88.wrapping_sub(v89);
    let mut v91: u32 = v76 << 8 as u64;
    let mut v92: u32 = v91.wrapping_add(1827266304u32);
    let mut v93: u32 = v92 ^ 1827266304u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 579396608u32;
    let mut v96: u32 = v93.wrapping_add(289698532u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = v90 ^ 1873442683u32;
    let mut v99: u32 = v97 ^ 289698532u32;
    let mut v100: u32 = v99 | v98;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 4152503720u32;
    let mut v103: u32 = v100.wrapping_add(2076251860u32);
    let mut v104: u32 = v103.wrapping_sub(v102);
    (*s).v105 = (*s)
        .v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, (*s).v105);
    let mut v107: u32 = v106 as u32;
    let mut v108: u32 = v107 ^ 50u32;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 344u32;
    let mut v111: u32 = v108.wrapping_sub(v110);
    (*s).v112 = (*s)
        .v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, (*s).v112);
    let mut v114: u32 = v113 as u32;
    let mut v115: u32 = v114 ^ 50u32;
    let mut v116: u32 = v114 << 1 as u64;
    let mut v117: u32 = v116 & 154u32;
    let mut v118: u32 = v115.wrapping_add(1797942605u32);
    let mut v119: u32 = v118.wrapping_sub(v117);
    let mut v120: u32 = v104 ^ 2076251860u32;
    let mut v121: u32 = v119 ^ 1797942605u32;
    let mut v122: u32 = v120 | v121;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 4493086u32;
    let mut v125: u32 = v122.wrapping_sub(v124);
    let mut v126: u32 = v125 << 8 as u64;
    let mut v127: u32 = v126.wrapping_add(575115008u32);
    let mut v128: u32 = v127 ^ 575115008u32;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 2774170112u32;
    let mut v131: u32 = v128.wrapping_add(1387085114u32);
    let mut v132: u32 = v131.wrapping_sub(v130);
    (*s).v133 = (*s)
        .v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v134: u64 = prefix_read_sized::<8>(ctx, (*s).v133);
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = v135 ^ 50u32;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 4294967256u32;
    let mut v139: u32 = v136.wrapping_add(1436489964u32);
    let mut v140: u32 = v139.wrapping_sub(v138);
    let mut v141: u32 = v132 ^ 1387085114u32;
    let mut v142: u32 = v140 ^ 1436489964u32;
    let mut v143: u32 = v141 | v142;
    let mut v144: u64 = v143 as u64;
    (*s).v145 = (*s)
        .v8
        .wrapping_add(18446744073709546888 as u64);
    prefix_write_sized::<8>(ctx, (*s).v145, v144);
    let mut v147: u32 = v0 as u32;
    let mut v148: u32 = v147 ^ 50u32;
    let mut v149: u32 = v148 << 1 as u64;
    let mut v150: u32 = v149 & 376u32;
    let mut v151: u32 = v148.wrapping_add(1532268732u32);
    let mut v152: u32 = v151.wrapping_sub(v150);
    let mut v153: u32 = v111 << 16 as u64;
    let mut v154: u32 = v153.wrapping_add(413925376u32);
    let mut v155: u32 = v154 ^ 413925376u32;
    let mut v156: u32 = v155 << 1 as u64;
    let mut v157: u32 = v156 & 164364288u32;
    let mut v158: u32 = v155.wrapping_add(82203094u32);
    let mut v159: u32 = v158.wrapping_sub(v157);
    let mut v160: u32 = v94 & 454239744u32;
    let mut v161: u32 = v93.wrapping_add(227119979u32);
    let mut v162: u32 = v161.wrapping_sub(v160);
    let mut v163: u32 = v159 ^ 82203094u32;
    let mut v164: u32 = v162 ^ 227119979u32;
    let mut v165: u32 = v163 | v164;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 1988963086u32;
    let mut v168: u32 = v165.wrapping_add(994481543u32);
    let mut v169: u32 = v168.wrapping_sub(v167);
    let mut v170: u32 = v169 ^ 994481543u32;
    let mut v171: u32 = v152 ^ 1532268732u32;
    let mut v172: u32 = v170 | v171;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 15977966u32;
    let mut v175: u32 = v172.wrapping_sub(v174);
    let mut v176: u32 = v175 << 8 as u64;
    let mut v177: u32 = v176.wrapping_add(2045179648u32);
    let mut v178: u32 = v177 ^ 2045179648u32;
    let mut v179: u32 = v178 << 1 as u64;
    let mut v180: u32 = v179 & 200649216u32;
    let mut v181: u32 = v178.wrapping_add(100324849u32);
    let mut v182: u32 = v181.wrapping_sub(v180);
    let mut v183: u32 = v5 as u32;
    let mut v184: u32 = v183 ^ 50u32;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 65514u32;
    let mut v187: u32 = v184.wrapping_sub(v186);
    let mut v188: u32 = v25 as u32;
    let mut v189: u32 = v188 ^ 50u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 216u32;
    let mut v192: u32 = v189.wrapping_sub(v191);
    let mut v193: u32 = v187 << 16 as u64;
    let mut v194: u32 = v193.wrapping_add(2062876672u32);
    let mut v195: u32 = v194 ^ 2062876672u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 1008074752u32;
    let mut v198: u32 = v195.wrapping_add(504097895u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v192 << 8 as u64;
    let mut v201: u32 = v200.wrapping_add(754019328u32);
    let mut v202: u32 = v201 ^ 754019328u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 2767968256u32;
    let mut v205: u32 = v202.wrapping_add(1383984205u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u32 = v199 ^ 504097895u32;
    let mut v208: u32 = v206 ^ 1383984205u32;
    let mut v209: u32 = v208 | v207;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v210 & 3342425704u32;
    let mut v212: u32 = v209.wrapping_add(1671212852u32);
    let mut v213: u32 = v212.wrapping_sub(v211);
    (*s).v214 = (*s)
        .v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v215: u64 = prefix_read_sized::<8>(ctx, (*s).v214);
    let mut v216: u32 = v215 as u32;
    let mut v217: u32 = v216 ^ 50u32;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 268u32;
    let mut v220: u32 = v217.wrapping_add(86233734u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u32 = v213 ^ 1671212852u32;
    let mut v223: u32 = v221 ^ 86233734u32;
    let mut v224: u32 = v223 | v222;
    let mut v225: u32 = v224 << 1 as u64;
    let mut v226: u32 = v225 & 10031254u32;
    let mut v227: u32 = v224.wrapping_sub(v226);
    let mut v228: u32 = v227 << 8 as u64;
    let mut v229: u32 = v228.wrapping_add(1284000512u32);
    let mut v230: u32 = v229 ^ 1284000512u32;
    let mut v231: u32 = v230 << 1 as u64;
    let mut v232: u32 = v231 & 3645727744u32;
    let mut v233: u32 = v230.wrapping_add(1822864115u32);
    let mut v234: u32 = v233.wrapping_sub(v232);
    (*s).v235 = (*s)
        .v8
        .wrapping_add(18446744073709551336 as u64);
    let mut v236: u64 = prefix_read_sized::<8>(ctx, (*s).v235);
    let mut v237: u32 = v236 as u32;
    let mut v238: u32 = v237 ^ 50u32;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 74u32;
    let mut v241: u32 = v238.wrapping_add(283800101u32);
    let mut v242: u32 = v241.wrapping_sub(v240);
    let mut v243: u32 = v234 ^ 1822864115u32;
    let mut v244: u32 = v242 ^ 283800101u32;
    let mut v245: u32 = v243 | v244;
    let mut v246: u64 = v245 as u64;
    (*s).v247 = (*s)
        .v8
        .wrapping_add(18446744073709547192 as u64);
    prefix_write_sized::<8>(ctx, (*s).v247, v246);
    (*s).v249 = (*s)
        .v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v250: u64 = prefix_read_sized::<8>(ctx, (*s).v249);
    let mut v251: u32 = v250 as u32;
    let mut v252: u32 = v251 ^ 50u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 96u32;
    let mut v255: u32 = v252.wrapping_sub(v254);
    let mut v256: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551312 as u64);
    let mut v257: u64 = prefix_read_sized::<8>(ctx, v256);
    let mut v258: u32 = v257 as u32;
    let mut v259: u32 = v258 ^ 50u32;
    let mut v260: u32 = v259 << 1 as u64;
    let mut v261: u32 = v260 & 16777164u32;
    let mut v262: u32 = v259.wrapping_sub(v261);
    let mut v263: u32 = v255 << 16 as u64;
    let mut v264: u32 = v263.wrapping_add(707788800u32);
    let mut v265: u32 = v264 ^ 707788800u32;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 1073872896u32;
    let mut v268: u32 = v265.wrapping_add(536991184u32);
    let mut v269: u32 = v268.wrapping_sub(v267);
    let mut v270: u32 = v262 << 8 as u64;
    let mut v271: u32 = v270.wrapping_add(506979840u32);
    let mut v272: u32 = v271 ^ 506979840u32;
    let mut v273: u32 = v272 << 1 as u64;
    let mut v274: u32 = v273 & 1861925376u32;
    let mut v275: u32 = v272.wrapping_add(930962758u32);
    let mut v276: u32 = v275.wrapping_sub(v274);
    let mut v277: u32 = v269 ^ 536991184u32;
    let mut v278: u32 = v276 ^ 930962758u32;
    let mut v279: u32 = v278 | v277;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 3310987316u32;
    let mut v282: u32 = v279.wrapping_add(1655493658u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    (*s).v284 = (*s)
        .v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v285: u64 = prefix_read_sized::<8>(ctx, (*s).v284);
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = v286 ^ 50u32;
    let mut v288: u32 = v287 << 1 as u64;
    let mut v289: u32 = v288 & 186u32;
    let mut v290: u32 = v287.wrapping_add(549007709u32);
    let mut v291: u32 = v290.wrapping_sub(v289);
    let mut v292: u32 = v182 ^ 100324849u32;
    let mut v293: u32 = v291 ^ 549007709u32;
    let mut v294: u32 = v292 | v293;
    let mut v295: u64 = v294 as u64;
    (*s).v296 = (*s)
        .v8
        .wrapping_add(18446744073709547536 as u64);
    prefix_write_sized::<8>(ctx, (*s).v296, v295);
    (*s).v298 = (*s)
        .v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v299: u64 = prefix_read_sized::<8>(ctx, (*s).v298);
    let mut v300: u32 = v299 as u32;
    let mut v301: u32 = v300 ^ 50u32;
    let mut v302: u32 = v301 << 1 as u64;
    let mut v303: u32 = v302 & 220u32;
    let mut v304: u32 = v301.wrapping_add(975722862u32);
    let mut v305: u32 = v304.wrapping_sub(v303);
    let mut v306: u32 = v283 ^ 1655493658u32;
    let mut v307: u32 = v305 ^ 975722862u32;
    let mut v308: u32 = v306 | v307;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 7629610u32;
    let mut v311: u32 = v308.wrapping_sub(v310);
    (*s).v312 = (*s)
        .v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v313: u64 = prefix_read_sized::<8>(ctx, (*s).v312);
    let mut v314: u32 = v313 as u32;
    let mut v315: u32 = v314 ^ 50u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316 & 65458u32;
    let mut v318: u32 = v315.wrapping_sub(v317);
    let mut v319: u32 = v16 as u32;
    let mut v320: u32 = v319 ^ 50u32;
    let mut v321: u32 = v320 << 1 as u64;
    let mut v322: u32 = v321 & 250u32;
    let mut v323: u32 = v320.wrapping_sub(v322);
    let mut v324: u32 = v311 << 8 as u64;
    let mut v325: u32 = v324.wrapping_add(976590080u32);
    let mut v326: u32 = v325 ^ 976590080u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 3986706432u32;
    let mut v329: u32 = v326.wrapping_add(1993353248u32);
    let mut v330: u32 = v329.wrapping_sub(v328);
    (*s).v331 = (*s)
        .v8
        .wrapping_add(18446744073709551360 as u64);
    let mut v332: u64 = prefix_read_sized::<8>(ctx, (*s).v331);
    let mut v333: u32 = v332 as u32;
    let mut v334: u32 = v333 ^ 50u32;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 106u32;
    let mut v337: u32 = v334.wrapping_sub(v336);
    let mut v338: u32 = v318 << 16 as u64;
    let mut v339: u32 = v338.wrapping_add(3805872128u32);
    let mut v340: u32 = v339 ^ 3805872128u32;
    let mut v341: u32 = v340 << 1 as u64;
    let mut v342: u32 = v341 & 3215065088u32;
    let mut v343: u32 = v340.wrapping_add(1607565464u32);
    let mut v344: u32 = v343.wrapping_sub(v342);
    let mut v345: u32 = v323 << 8 as u64;
    let mut v346: u32 = v345.wrapping_add(1094614272u32);
    let mut v347: u32 = v346 ^ 1094614272u32;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 2457478144u32;
    let mut v350: u32 = v347.wrapping_add(1228739160u32);
    let mut v351: u32 = v350.wrapping_sub(v349);
    let mut v352: u32 = v344 ^ 1607565464u32;
    let mut v353: u32 = v351 ^ 1228739160u32;
    let mut v354: u32 = v352 | v353;
    let mut v355: u32 = v354 << 1 as u64;
    let mut v356: u32 = v355 & 962758090u32;
    let mut v357: u32 = v354.wrapping_add(481379045u32);
    let mut v358: u32 = v357.wrapping_sub(v356);
    (*s).v359 = (*s)
        .v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v360: u64 = prefix_read_sized::<8>(ctx, (*s).v359);
    let mut v361: u32 = v360 as u32;
    let mut v362: u32 = v361 ^ 50u32;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 & 252u32;
    let mut v365: u32 = v362.wrapping_sub(v364);
    let mut v366: u32 = v12 as u32;
    let mut v367: u32 = v366 ^ 50u32;
    let mut v368: u32 = v366 << 1 as u64;
    let mut v369: u32 = v368 & 4294967170u32;
    let mut v370: u32 = v367.wrapping_add(1275268289u32);
    let mut v371: u32 = v370.wrapping_sub(v369);
    let mut v372: u32 = v337 << 8 as u64;
    let mut v373: u32 = v365 << 16 as u64;
    let mut v374: u32 = v358 ^ 481379045u32;
    let mut v375: u32 = v371 ^ 1275268289u32;
    let mut v376: u32 = v374 | v375;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 3012086u32;
    let mut v379: u32 = v376.wrapping_sub(v378);
    let mut v380: u32 = v379 << 8 as u64;
    let mut v381: u32 = v14 as u32;
    let mut v382: u32 = v381 ^ 50u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 186u32;
    let mut v385: u32 = v382.wrapping_add(2030005597u32);
    let mut v386: u32 = v385.wrapping_sub(v384);
    let mut v387: u32 = v330 ^ 1993353248u32;
    let mut v388: u32 = v386 ^ 2030005597u32;
    let mut v389: u32 = v387 | v388;
    let mut v390: u64 = v389 as u64;
    (*s).v391 = (*s)
        .v8
        .wrapping_add(18446744073709549920 as u64);
    prefix_write_sized::<8>(ctx, (*s).v391, v390);
    let mut v393: u32 = v373.wrapping_add(2659057664u32);
    let mut v394: u32 = v393 ^ 2659057664u32;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 = v395 & 2765225984u32;
    let mut v397: u32 = v394.wrapping_add(1382651035u32);
    let mut v398: u32 = v397.wrapping_sub(v396);
    let mut v399: u32 = v372.wrapping_add(3904713984u32);
    let mut v400: u32 = v399 ^ 3904713984u32;
    let mut v401: u32 = v400 << 1 as u64;
    let mut v402: u32 = v401 & 870392320u32;
    let mut v403: u32 = v400.wrapping_add(435196190u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u32 = v398 ^ 1382651035u32;
    let mut v406: u32 = v404 ^ 435196190u32;
    let mut v407: u32 = v405 | v406;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 1277948894u32;
    let mut v410: u32 = v407.wrapping_add(638974447u32);
    let mut v411: u32 = v410.wrapping_sub(v409);
    let mut v412: u32 = v380.wrapping_add(385547008u32);
    let mut v413: u32 = v412 ^ 385547008u32;
    let mut v414: u32 = v413 << 1 as u64;
    let mut v415: u32 = v414 & 2296606208u32;
    let mut v416: u32 = v413.wrapping_add(1148303231u32);
    let mut v417: u32 = v416.wrapping_sub(v415);
    let mut v418: u32 = v23 as u32;
    let mut v419: u32 = v418 ^ 50u32;
    let mut v420: u32 = v419 << 1 as u64;
    let mut v421: u32 = v420 & 4294967234u32;
    let mut v422: u32 = v419.wrapping_add(937893345u32);
    let mut v423: u32 = v422.wrapping_sub(v421);
    let mut v424: u32 = v411 ^ 638974447u32;
    let mut v425: u32 = v423 ^ 937893345u32;
    let mut v426: u32 = v424 | v425;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 16215654u32;
    let mut v429: u32 = v426.wrapping_sub(v428);
    let mut v430: u32 = v429 << 8 as u64;
    let mut v431: u32 = v430.wrapping_add(2075603712u32);
    let mut v432: u32 = v431 ^ 2075603712u32;
    let mut v433: u32 = v432 << 1 as u64;
    let mut v434: u32 = v433 & 244221952u32;
    let mut v435: u32 = v432.wrapping_add(122111083u32);
    let mut v436: u32 = v435.wrapping_sub(v434);
    let mut v437: u32 = v18 as u32;
    let mut v438: u32 = v437 ^ 50u32;
    let mut v439: u32 = v438 << 1 as u64;
    let mut v440: u32 = v439 & 372u32;
    let mut v441: u32 = v438.wrapping_add(1846059962u32);
    let mut v442: u32 = v441.wrapping_sub(v440);
    let mut v443: u32 = v436 ^ 122111083u32;
    let mut v444: u32 = v442 ^ 1846059962u32;
    let mut v445: u32 = v443 | v444;
    let mut v446: u64 = v445 as u64;
    (*s).v447 = (*s)
        .v8
        .wrapping_add(18446744073709550872 as u64);
    prefix_write_sized::<8>(ctx, (*s).v447, v446);
    let mut v449: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v450: u64 = prefix_read_sized::<8>(ctx, v449);
    let mut v451: u32 = v450 as u32;
    let mut v452: u32 = v451 ^ 50u32;
    let mut v453: u32 = v452 << 1 as u64;
    let mut v454: u32 = v453 & 346u32;
    let mut v455: u32 = v452.wrapping_add(652826285u32);
    let mut v456: u32 = v455.wrapping_sub(v454);
    let mut v457: u32 = v417 ^ 1148303231u32;
    let mut v458: u32 = v456 ^ 652826285u32;
    let mut v459: u32 = v457 | v458;
    let mut v460: u64 = v459 as u64;
    (*s).v461 = (*s)
        .v8
        .wrapping_add(18446744073709550304 as u64);
    prefix_write_sized::<8>(ctx, (*s).v461, v460);
    let mut v463: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v464: u64 = prefix_read_sized::<8>(ctx, v463);
    let mut v465: u64 = v464
        .wrapping_add(3209 as u64);
    let mut v466: u64 = prefix_read_sized::<1>(ctx, v465);
    let mut v467: u64 = v466 & (255 as u64);
    let mut v468: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v469: u64 = prefix_read_sized::<8>(ctx, v468);
    let mut v470: u64 = v469
        .wrapping_add(1199 as u64);
    let mut v471: u64 = prefix_read_sized::<1>(ctx, v470);
    let mut v472: u32 = v471 as u32;
    let mut v473: u32 = v472 & 255u32;
    let mut v474: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v475: u64 = prefix_read_sized::<8>(ctx, v474);
    let mut v476: u64 = v475
        .wrapping_add(4696 as u64);
    let mut v477: u64 = prefix_read_sized::<1>(ctx, v476);
    let mut v478: u32 = v477 as u32;
    let mut v479: u32 = v478 & 255u32;
    let mut v480: u32 = v473 ^ 50u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 120u32;
    let mut v483: u32 = v480.wrapping_sub(v482);
    let mut v484: u32 = v483 << 16 as u64;
    let mut v485: u64 = v467 ^ (50 as u64);
    let mut v486: u64 = v485 << 1 as u64;
    let mut v487: u64 = v486 & (380 as u64);
    let mut v488: u64 = v485.wrapping_sub(v487);
    let mut v489: u32 = v488 as u32;
    (*s).v490 = v489.wrapping_add(1432172990u32);
    let mut v491: u32 = v484.wrapping_add(1731985408u32);
    let mut v492: u32 = v491 ^ 1731985408u32;
    let mut v493: u32 = v492 << 1 as u64;
    let mut v494: u32 = v493 & 903741440u32;
    let mut v495: u32 = v492.wrapping_add(451918975u32);
    let mut v496: u32 = v495.wrapping_sub(v494);
    let mut v497: u32 = (((*s).v490 as u64) << 8 as u64)
        as u32;
    let mut v498: u32 = v497 ^ 1564065280u32;
    let mut v499: u32 = v498 << 1 as u64;
    let mut v500: u32 = v499 & 521327616u32;
    let mut v501: u32 = v498.wrapping_add(260663975u32);
    let mut v502: u32 = v501.wrapping_sub(v500);
    let mut v503: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v504: u64 = prefix_read_sized::<8>(ctx, v503);
    let mut v505: u64 = v504
        .wrapping_add(5447 as u64);
    let mut v506: u64 = prefix_read_sized::<1>(ctx, v505);
    let mut v507: u32 = v506 as u32;
    let mut v508: u32 = v507 & 255u32;
    let mut v509: u32 = v496 ^ 451918975u32;
    let mut v510: u32 = v502 ^ 260663975u32;
    let mut v511: u32 = v509 | v510;
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 1346782918u32;
    let mut v514: u32 = v511.wrapping_add(1747133283u32);
    let mut v515: u32 = v514.wrapping_sub(v513);
    let mut v516: u32 = v479 ^ 50u32;
    let mut v517: u32 = v516 << 1 as u64;
    let mut v518: u32 = v517 & 478u32;
    let mut v519: u32 = v516.wrapping_add(873140719u32);
    let mut v520: u32 = v519.wrapping_sub(v518);
    let mut v521: u32 = v515 ^ 1747133283u32;
    let mut v522: u32 = v520 ^ 873140719u32;
    let mut v523: u32 = v521 | v522;
    let mut v524: u32 = v523 << 1 as u64;
    let mut v525: u32 = v524 & 12317360u32;
    let mut v526: u32 = v523.wrapping_sub(v525);
    let mut v527: u32 = v526 << 8 as u64;
    let mut v528: u32 = v508 ^ 50u32;
    let mut v529: u32 = v528 << 1 as u64;
    let mut v530: u32 = v529 & 326u32;
    let mut v531: u32 = v528.wrapping_sub(v530);
    let mut v532: u32 = v531 << 16 as u64;
    (*s).v533 = (*s)
        .v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v534: u64 = prefix_read_sized::<8>(ctx, (*s).v533);
    let mut v535: u64 = v534
        .wrapping_add(4423 as u64);
    let mut v536: u64 = prefix_read_sized::<1>(ctx, v535);
    let mut v537: u32 = v536 as u32;
    let mut v538: u32 = v537 & 255u32;
    let mut v539: u32 = v538 ^ 50u32;
    let mut v540: u32 = v539 << 1 as u64;
    let mut v541: u32 = v540 & 440u32;
    let mut v542: u32 = v539.wrapping_sub(v541);
    let mut v543: u32 = v542 << 8 as u64;
    let mut v544: u32 = v532.wrapping_add(2896363520u32);
    let mut v545: u32 = v544 ^ 2896363520u32;
    let mut v546: u32 = v545 << 1 as u64;
    let mut v547: u32 = v546 & 308936704u32;
    let mut v548: u32 = v545.wrapping_add(154481617u32);
    let mut v549: u32 = v548.wrapping_sub(v547);
    let mut v550: u32 = v543.wrapping_add(2253773824u32);
    let mut v551: u32 = v550 ^ 2253773824u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 481169920u32;
    let mut v554: u32 = v551.wrapping_add(240585213u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u64 = v469
        .wrapping_add(2443 as u64);
    let mut v557: u64 = prefix_read_sized::<1>(ctx, v556);
    let mut v558: u64 = v557 & (255 as u64);
    let mut v559: u32 = v549 ^ 154481617u32;
    let mut v560: u32 = v555 ^ 240585213u32;
    let mut v561: u32 = v560 | v559;
    let mut v562: u32 = v561 << 1 as u64;
    let mut v563: u32 = v562 & 1150123842u32;
    let mut v564: u32 = v561.wrapping_add(575061921u32);
    let mut v565: u32 = v564.wrapping_sub(v563);
    let mut v566: u32 = v527.wrapping_add(1576622080u32);
    let mut v567: u32 = v566 ^ 1576622080u32;
    let mut v568: u32 = v567 << 1 as u64;
    let mut v569: u32 = v568 & 3300528640u32;
    let mut v570: u32 = v567.wrapping_add(1650264423u32);
    let mut v571: u32 = v570.wrapping_sub(v569);
    let mut v572: u64 = v558 ^ (50 as u64);
    let mut v573: u64 = v572 << 1 as u64;
    let mut v574: u64 = v573 & (64 as u64);
    let mut v575: u64 = v572.wrapping_sub(v574);
    let mut v576: u32 = v575 as u32;
    let mut v577: u32 = v576.wrapping_add(959230240u32);
    let mut v578: u64 = v577 as u64;
    prefix_write_sized::<8>(ctx, v449, v578);
    let mut v580: u64 = v469
        .wrapping_add(99 as u64);
    let mut v581: u64 = prefix_read_sized::<1>(ctx, v580);
    let mut v582: u32 = v581 as u32;
    let mut v583: u32 = v582 & 255u32;
    let mut v584: u32 = v583 ^ 50u32;
    let mut v585: u32 = v584 << 1 as u64;
    let mut v586: u32 = v585 & 286u32;
    let mut v587: u32 = v584.wrapping_add(1686792335u32);
    let mut v588: u32 = v587.wrapping_sub(v586);
    let mut v589: u32 = v571 ^ 1650264423u32;
    let mut v590: u32 = v588 ^ 1686792335u32;
    let mut v591: u32 = v589 | v590;
    let mut v592: u64 = v591 as u64;
    (*s).v593 = (*s)
        .v8
        .wrapping_add(18446744073709550784 as u64);
    prefix_write_sized::<8>(ctx, (*s).v593, v592);
    let mut v595: u32 = v565 ^ 575061921u32;
    let mut v596: u32 = v577 ^ 959230240u32;
    let mut v597: u32 = v595 | v596;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 10971410u32;
    let mut v600: u32 = v597.wrapping_sub(v599);
    let mut v601: u32 = v600 << 8 as u64;
    let mut v602: u32 = v601.wrapping_add(3551824128u32);
    let mut v603: u32 = v602 ^ 3551824128u32;
    let mut v604: u32 = v603 << 1 as u64;
    let mut v605: u32 = v604 & 3024004608u32;
    let mut v606: u32 = v603.wrapping_add(1512002371u32);
    let mut v607: u32 = v606.wrapping_sub(v605);
    let mut v608: u64 = v464
        .wrapping_add(1214 as u64);
    let mut v609: u64 = prefix_read_sized::<1>(ctx, v608);
    let mut v610: u64 = v609 & (255 as u64);
    let mut v611: u64 = v610 ^ (50 as u64);
    let mut v612: u64 = v611 << 1 as u64;
    let mut v613: u64 = v612 & (412 as u64);
    let mut v614: u64 = v611.wrapping_sub(v613);
    let mut v615: u32 = v614 as u32;
    let mut v616: u32 = v615.wrapping_add(1237677006u32);
    let mut v617: u32 = v607 ^ 1512002371u32;
    let mut v618: u32 = v616 ^ 1237677006u32;
    let mut v619: u32 = v617 | v618;
    let mut v620: u64 = v619 as u64;
    (*s).v621 = (*s)
        .v8
        .wrapping_add(18446744073709549760 as u64);
    prefix_write_sized::<8>(ctx, (*s).v621, v620);
    let mut v623: u64 = v475
        .wrapping_add(3103 as u64);
    let mut v624: u64 = prefix_read_sized::<1>(ctx, v623);
    let mut v625: u64 = v624 & (255 as u64);
    let mut v626: u64 = v625 ^ (50 as u64);
    let mut v627: u64 = v626 << 1 as u64;
    let mut v628: u64 = v627 & (420 as u64);
    let mut v629: u64 = v626.wrapping_sub(v628);
    let mut v630: u32 = v629 as u32;
    let mut v631: u32 = v630.wrapping_add(758059730u32);
    let mut v632: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551376 as u64);
    let mut v633: u64 = prefix_read_sized::<8>(ctx, v632);
    let mut v634: u64 = v633
        .wrapping_add(84 as u64);
    let mut v635: u64 = prefix_read_sized::<1>(ctx, v634);
    let mut v636: u32 = v635 as u32;
    let mut v637: u32 = v636 & 255u32;
    let mut v638: u32 = v637 ^ 50u32;
    let mut v639: u32 = v638 << 1 as u64;
    let mut v640: u32 = v639 & 324u32;
    let mut v641: u32 = v638.wrapping_sub(v640);
    let mut v642: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v643: u64 = prefix_read_sized::<8>(ctx, v642);
    let mut v644: u64 = v643
        .wrapping_add(61 as u64);
    let mut v645: u64 = prefix_read_sized::<1>(ctx, v644);
    let mut v646: u32 = v645 as u32;
    let mut v647: u32 = v646 & 255u32;
    let mut v648: u32 = v647 ^ 50u32;
    let mut v649: u32 = v648 << 1 as u64;
    let mut v650: u32 = v649 & 316u32;
    let mut v651: u32 = v648.wrapping_sub(v650);
    let mut v652: u32 = v641 << 16 as u64;
    let mut v653: u32 = v652.wrapping_add(3617718272u32);
    let mut v654: u32 = v653 ^ 3617718272u32;
    let mut v655: u32 = v654 << 1 as u64;
    let mut v656: u32 = v655 & 1395392512u32;
    let mut v657: u32 = v654.wrapping_add(1771459958u32);
    let mut v658: u32 = v657.wrapping_sub(v656);
    let mut v659: u32 = v651 << 8 as u64;
    let mut v660: u32 = v659.wrapping_add(2180488704u32);
    let mut v661: u32 = v660 ^ 2180488704u32;
    let mut v662: u32 = v661 << 1 as u64;
    let mut v663: u32 = v662 & 1147723776u32;
    let mut v664: u32 = v661.wrapping_add(1647603947u32);
    let mut v665: u32 = v664.wrapping_sub(v663);
    let mut v666: u32 = v658 ^ 1771459958u32;
    let mut v667: u32 = v665 ^ 1647603947u32;
    let mut v668: u32 = v667 | v666;
    let mut v669: u32 = v668 << 1 as u64;
    let mut v670: u32 = v669 & 2038347008u32;
    let mut v671: u32 = v668.wrapping_add(2092915328u32);
    let mut v672: u32 = v671.wrapping_sub(v670);
    let mut v673: u32 = v672 ^ 2092915328u32;
    let mut v674: u32 = v631 ^ 758059730u32;
    let mut v675: u32 = v673 | v674;
    let mut v676: u32 = v675 << 1 as u64;
    let mut v677: u32 = v676 & 9918646u32;
    let mut v678: u32 = v675.wrapping_sub(v677);
    let mut v679: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v680: u64 = prefix_read_sized::<8>(ctx, v679);
    let mut v681: u64 = v680
        .wrapping_add(5667 as u64);
    let mut v682: u64 = prefix_read_sized::<1>(ctx, v681);
    let mut v683: u32 = v682 as u32;
    let mut v684: u32 = v683 & 255u32;
    let mut v685: u32 = v684 ^ 50u32;
    let mut v686: u32 = v685 << 1 as u64;
    let mut v687: u32 = v686 & 134u32;
    let mut v688: u32 = v685.wrapping_add(1691735619u32);
    let mut v689: u32 = v688.wrapping_sub(v687);
    let mut v690: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551384 as u64);
    let mut v691: u64 = prefix_read_sized::<8>(ctx, v690);
    let mut v692: u64 = v691
        .wrapping_add(1328 as u64);
    let mut v693: u64 = prefix_read_sized::<1>(ctx, v692);
    let mut v694: u32 = v693 as u32;
    let mut v695: u32 = v694 & 255u32;
    let mut v696: u32 = v695 ^ 50u32;
    let mut v697: u32 = v696 << 1 as u64;
    let mut v698: u32 = v697 & 458u32;
    let mut v699: u32 = v696.wrapping_sub(v698);
    let mut v700: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v701: u64 = prefix_read_sized::<8>(ctx, v700);
    let mut v702: u64 = v701
        .wrapping_add(372 as u64);
    let mut v703: u64 = prefix_read_sized::<1>(ctx, v702);
    let mut v704: u64 = v703 & (255 as u64);
    let mut v705: u64 = v704 ^ (50 as u64);
    let mut v706: u64 = v703 << 1 as u64;
    let mut v707: u64 = v706 & (130 as u64);
    let mut v708: u64 = v705.wrapping_sub(v707);
    let mut v709: u32 = v699 << 16 as u64;
    let mut v710: u32 = v709.wrapping_add(3940876288u32);
    let mut v711: u32 = v710 ^ 3940876288u32;
    let mut v712: u32 = v711 << 1 as u64;
    let mut v713: u32 = v712 & 229244928u32;
    let mut v714: u32 = v711.wrapping_add(114683121u32);
    let mut v715: u32 = v714.wrapping_sub(v713);
    let mut v716: u32 = v708 as u32;
    let mut v717: u32 = v716 << 8 as u64;
    let mut v718: u32 = v717.wrapping_add(474497280u32);
    let mut v719: u32 = v718 ^ 474497280u32;
    let mut v720: u32 = v719 << 1 as u64;
    let mut v721: u32 = v720 & 1841774592u32;
    let mut v722: u32 = v719.wrapping_add(920887472u32);
    let mut v723: u32 = v722.wrapping_sub(v721);
    let mut v724: u32 = v715 ^ 114683121u32;
    let mut v725: u32 = v723 ^ 920887472u32;
    let mut v726: u32 = v725 | v724;
    let mut v727: u32 = v726 << 1 as u64;
    let mut v728: u32 = v727 & 109913836u32;
    let mut v729: u32 = v726.wrapping_add(54956918u32);
    let mut v730: u32 = v729.wrapping_sub(v728);
    let mut v731: u64 = v691
        .wrapping_add(4734 as u64);
    let mut v732: u64 = prefix_read_sized::<1>(ctx, v731);
    let mut v733: u64 = v732 & (255 as u64);
    let mut v734: u64 = v733 ^ (50 as u64);
    let mut v735: u64 = v734 << 1 as u64;
    let mut v736: u64 = v735 & (396 as u64);
    let mut v737: u64 = v734.wrapping_sub(v736);
    let mut v738: u32 = v737 as u32;
    let mut v739: u32 = v738.wrapping_add(1299198406u32);
    let mut v740: u32 = v730 ^ 54956918u32;
    let mut v741: u32 = v739 ^ 1299198406u32;
    let mut v742: u32 = v740 | v741;
    let mut v743: u32 = v742 << 1 as u64;
    let mut v744: u32 = v743 & 2934828u32;
    let mut v745: u32 = v742.wrapping_sub(v744);
    let mut v746: u32 = v745 << 8 as u64;
    let mut v747: u32 = v746.wrapping_add(375657984u32);
    let mut v748: u32 = v747 ^ 375657984u32;
    let mut v749: u32 = v748 & 847903744u32;
    let mut v750: u32 = v747 & 40960u32;
    let mut v751: u32 = v749 ^ v750;
    let mut v752: u32 = v748.wrapping_add(847862887u32);
    let mut v753: u32 = v751 << 1 as u64;
    let mut v754: u32 = v752.wrapping_sub(v753);
    let mut v755: u32 = v678 << 8 as u64;
    let mut v756: u32 = v755.wrapping_add(1269586688u32);
    let mut v757: u32 = v756 ^ 1269586688u32;
    let mut v758: u32 = v757 << 1 as u64;
    let mut v759: u32 = v758 & 1371373568u32;
    let mut v760: u32 = v757.wrapping_add(685686856u32);
    let mut v761: u32 = v760.wrapping_sub(v759);
    (*s).v762 = (*s)
        .v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v763: u64 = prefix_read_sized::<8>(ctx, (*s).v762);
    let mut v764: u64 = v763
        .wrapping_add(5682 as u64);
    let mut v765: u64 = prefix_read_sized::<1>(ctx, v764);
    let mut v766: u64 = v765 & (255 as u64);
    let mut v767: u64 = v766 ^ (50 as u64);
    let mut v768: u64 = v767 << 1 as u64;
    let mut v769: u64 = v768 & (268 as u64);
    let mut v770: u64 = v767.wrapping_sub(v769);
    let mut v771: u32 = v770 as u32;
    let mut v772: u32 = v771.wrapping_add(2107020166u32);
    let mut v773: u32 = v754 ^ 847862887u32;
    let mut v774: u32 = v772 ^ 2107020166u32;
    let mut v775: u32 = v773 | v774;
    let mut v776: u64 = v775 as u64;
    (*s).v777 = (*s)
        .v8
        .wrapping_add(18446744073709549728 as u64);
    prefix_write_sized::<8>(ctx, (*s).v777, v776);
    let mut v779: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v780: u64 = prefix_read_sized::<8>(ctx, v779);
    let mut v781: u64 = v780
        .wrapping_add(5265 as u64);
    let mut v782: u64 = prefix_read_sized::<1>(ctx, v781);
    let mut v783: u32 = v782 as u32;
    let mut v784: u32 = v783 & 255u32;
    let mut v785: u32 = v784 ^ 50u32;
    let mut v786: u32 = v785 << 1 as u64;
    let mut v787: u32 = v786 & 220u32;
    let mut v788: u32 = v785.wrapping_sub(v787);
    let mut v789: u64 = v475
        .wrapping_add(5227 as u64);
    let mut v790: u64 = prefix_read_sized::<1>(ctx, v789);
    let mut v791: u64 = v790 & (255 as u64);
    let mut v792: u64 = v791 ^ (50 as u64);
    let mut v793: u64 = v792 << 1 as u64;
    let mut v794: u64 = v793 & (300 as u64);
    let mut v795: u64 = v792.wrapping_sub(v794);
    let mut v796: u32 = v795 as u32;
    let mut v797: u32 = v796.wrapping_add(1461762454u32);
    let mut v798: u32 = v761 ^ 685686856u32;
    let mut v799: u32 = v689 ^ 1691735619u32;
    let mut v800: u32 = v798 | v799;
    let mut v801: u64 = v800 as u64;
    (*s).v802 = (*s)
        .v8
        .wrapping_add(18446744073709550808 as u64);
    prefix_write_sized::<8>(ctx, (*s).v802, v801);
    let mut v804: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550624 as u64);
    let mut v805: u64 = prefix_read_sized::<8>(ctx, v804);
    let mut v806: u64 = v805
        .wrapping_add(6031 as u64);
    let mut v807: u64 = prefix_read_sized::<1>(ctx, v806);
    let mut v808: u32 = v807 as u32;
    let mut v809: u32 = v808 & 255u32;
    let mut v810: u32 = v809 ^ 50u32;
    let mut v811: u32 = v810 << 1 as u64;
    let mut v812: u32 = v811 & 34u32;
    let mut v813: u32 = v810.wrapping_sub(v812);
    let mut v814: u32 = v788 << 16 as u64;
    let mut v815: u32 = v814.wrapping_add(3060662272u32);
    let mut v816: u32 = v815 ^ 3060662272u32;
    let mut v817: u32 = v816 << 1 as u64;
    let mut v818: u32 = v817 & 571342848u32;
    let mut v819: u32 = v816.wrapping_add(1359416877u32);
    let mut v820: u32 = v819.wrapping_sub(v818);
    let mut v821: u32 = v813 << 8 as u64;
    let mut v822: u32 = v821.wrapping_add(605229312u32);
    let mut v823: u32 = v822 ^ 605229312u32;
    let mut v824: u32 = v823 << 1 as u64;
    let mut v825: u64 = v824 as u64;
    prefix_write_sized::<8>(ctx, (*s).v331, v825);
    let mut v827: u32 = v824 & 145936384u32;
    let mut v828: u32 = v823.wrapping_add(1146710220u32);
    let mut v829: u32 = v828.wrapping_sub(v827);
    let mut v830: u32 = v820 ^ 1359416877u32;
    let mut v831: u32 = v829 ^ 1146710220u32;
    let mut v832: u32 = v831 | v830;
    let mut v833: u32 = v832 << 1 as u64;
    let mut v834: u32 = v833 & 1544996006u32;
    let mut v835: u32 = v832.wrapping_add(1846239827u32);
    let mut v836: u32 = v835.wrapping_sub(v834);
    let mut v837: u64 = v464
        .wrapping_add(2519 as u64);
    let mut v838: u64 = prefix_read_sized::<1>(ctx, v837);
    let mut v839: u32 = v838 as u32;
    let mut v840: u32 = v839 & 255u32;
    let mut v841: u32 = v840 ^ 50u32;
    let mut v842: u32 = v841 << 1 as u64;
    let mut v843: u32 = v842 & 172u32;
    let mut v844: u32 = v841.wrapping_sub(v843);
    let mut v845: u32 = v844.wrapping_add(1611187542u32);
    let mut v846: u64 = v845 as u64;
    prefix_write_sized::<8>(ctx, (*s).v359, v846);
    let mut v848: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v849: u64 = prefix_read_sized::<8>(ctx, v848);
    let mut v850: u64 = v849
        .wrapping_add(5007 as u64);
    let mut v851: u64 = prefix_read_sized::<1>(ctx, v850);
    let mut v852: u32 = v851 as u32;
    let mut v853: u32 = v852 & 255u32;
    let mut v854: u32 = v853 ^ 50u32;
    let mut v855: u32 = v854 << 1 as u64;
    let mut v856: u32 = v855 & 426u32;
    let mut v857: u32 = v854.wrapping_add(638711253u32);
    let mut v858: u32 = v857.wrapping_sub(v856);
    let mut v859: u32 = v836 ^ 1846239827u32;
    let mut v860: u32 = v858 ^ 638711253u32;
    let mut v861: u32 = v859 | v860;
    let mut v862: u32 = v861 << 1 as u64;
    let mut v863: u32 = v862 & 894430u32;
    let mut v864: u32 = v861.wrapping_sub(v863);
    let mut v865: u64 = v464
        .wrapping_add(1085 as u64);
    let mut v866: u64 = prefix_read_sized::<1>(ctx, v865);
    let mut v867: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v867, v464);
    let mut v869: u8 = v866 as u8;
    let mut v870: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v869 as u64
    } else {
        (v869 as u64)
            << (2 as u64 & 7 as u64)
            | v869 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v871: u8 = v870 ^ 200u8;
    let mut v872: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v871 as u64
    } else {
        (v871 as u64)
            << (6 as u64 & 7 as u64)
            | v871 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v873: u32 = v872 as u32;
    let mut v874: u32 = v873 << 1 as u64;
    let mut v875: u32 = v874 & 390u32;
    let mut v876: u32 = v873.wrapping_sub(v875);
    let mut v877: u32 = v845 << 16 as u64;
    let mut v878: u32 = v877 ^ 3310747648u32;
    let mut v879: u32 = v878 << 1 as u64;
    let mut v880: u32 = v879 & 1974992896u32;
    let mut v881: u32 = v878.wrapping_add(987550541u32);
    let mut v882: u32 = v881.wrapping_sub(v880);
    let mut v883: u32 = v876 << 8 as u64;
    let mut v884: u32 = v883.wrapping_add(1227866880u32);
    let mut v885: u32 = v884 ^ 1227866880u32;
    let mut v886: u32 = v885 << 1 as u64;
    let mut v887: u32 = v886 & 1312572928u32;
    let mut v888: u32 = v885.wrapping_add(1730028512u32);
    let mut v889: u32 = v888.wrapping_sub(v887);
    let mut v890: u32 = v882 ^ 987550541u32;
    let mut v891: u32 = v889 ^ 1730028512u32;
    let mut v892: u32 = v891 | v890;
    let mut v893: u32 = v892 << 1 as u64;
    let mut v894: u32 = v893 & 2008669880u32;
    let mut v895: u32 = v892.wrapping_add(2078076764u32);
    let mut v896: u32 = v895.wrapping_sub(v894);
    let mut v897: u64 = v849
        .wrapping_add(2147 as u64);
    let mut v898: u64 = prefix_read_sized::<1>(ctx, v897);
    let mut v899: u32 = v898 as u32;
    let mut v900: u32 = v899 & 255u32;
    let mut v901: u32 = v900 ^ 50u32;
    let mut v902: u32 = v901 << 1 as u64;
    let mut v903: u32 = v902 & 12u32;
    let mut v904: u32 = v901.wrapping_add(1638698502u32);
    let mut v905: u32 = v904.wrapping_sub(v903);
    let mut v906: u32 = v896 ^ 2078076764u32;
    let mut v907: u32 = v905 ^ 1638698502u32;
    let mut v908: u32 = v906 | v907;
    let mut v909: u32 = v908 << 1 as u64;
    let mut v910: u32 = v909 & 16231410u32;
    let mut v911: u32 = v908.wrapping_sub(v910);
    let mut v912: u32 = v911 << 8 as u64;
    let mut v913: u32 = v912.wrapping_add(4225104128u32);
    let mut v914: u32 = v913 ^ 4225104128u32;
    let mut v915: u32 = v914 << 1 as u64;
    let mut v916: u32 = v915 & 3705358336u32;
    let mut v917: u32 = v914.wrapping_add(1852679344u32);
    let mut v918: u32 = v917.wrapping_sub(v916);
    let mut v919: u64 = v464
        .wrapping_add(2094 as u64);
    let mut v920: u64 = prefix_read_sized::<1>(ctx, v919);
    let mut v921: u32 = v920 as u32;
    let mut v922: u32 = v921 & 255u32;
    let mut v923: u32 = v922 ^ 50u32;
    let mut v924: u32 = v922 << 1 as u64;
    let mut v925: u32 = v924 & 384u32;
    let mut v926: u32 = v923.wrapping_sub(v925);
    let mut v927: u64 = v643
        .wrapping_add(1821 as u64);
    let mut v928: u64 = prefix_read_sized::<1>(ctx, v927);
    let mut v929: u64 = v928 & (255 as u64);
    let mut v930: u64 = v929 ^ (50 as u64);
    let mut v931: u64 = v928 << 1 as u64;
    let mut v932: u64 = v931 & (152 as u64);
    let mut v933: u64 = v930.wrapping_sub(v932);
    let mut v934: u32 = v864 << 8 as u64;
    let mut v935: u32 = v934.wrapping_add(114487040u32);
    let mut v936: u32 = v935 ^ 114487040u32;
    let mut v937: u32 = v936 << 1 as u64;
    let mut v938: u32 = v937 & 212452864u32;
    let mut v939: u32 = v936.wrapping_add(106226610u32);
    let mut v940: u32 = v939.wrapping_sub(v938);
    let mut v941: u64 = v933 << 16 as u64;
    let mut v942: u64 = v941
        .wrapping_add(894173184 as u64);
    let mut v943: u64 = v942 & (4294901760 as u64);
    let mut v944: u64 = v943 ^ (894173184 as u64);
    let mut v945: u64 = v944 << 1 as u64;
    let mut v946: u64 = v945 & (1652817920 as u64);
    let mut v947: u64 = v944.wrapping_sub(v946);
    let mut v948: u32 = v947 as u32;
    let mut v949: u32 = v948.wrapping_add(826440779u32);
    let mut v950: u32 = v926 << 8 as u64;
    let mut v951: u32 = v950.wrapping_add(3142238208u32);
    let mut v952: u32 = v951 ^ 3142238208u32;
    let mut v953: u32 = v952 << 1 as u64;
    let mut v954: u32 = v953 & 1441103360u32;
    let mut v955: u32 = v950.wrapping_sub(v954);
    let mut v956: u32 = v952.wrapping_sub(v954);
    let mut v957: u32 = v956.wrapping_add(720551828u32);
    let mut v958: u32 = v957 & 1024u32;
    let mut v959: u32 = v958.wrapping_mul(3u32);
    let mut v960: u32 = v959 ^ 2727486725u32;
    let mut v961: u32 = v960.wrapping_add(1531102018u32);
    let mut v962: u32 = v961 ^ 4258589767u32;
    let mut v963: u32 = v962 | v741;
    let mut v964: u32 = v963 << 1 as u64;
    let mut v965: u32 = v964 & 1545280542u32;
    let mut v966: u32 = v963.wrapping_add(772640271u32);
    let mut v967: u32 = v966.wrapping_sub(v965);
    let mut v968: u32 = v957 & 64256u32;
    let mut v969: u32 = v955 << 1 as u64;
    let mut v970: u32 = v969.wrapping_add(32552u32);
    let mut v971: u32 = v970 & 17920u32;
    let mut v972: u32 = v968.wrapping_add(79897365u32);
    let mut v973: u32 = v972.wrapping_sub(v971);
    let mut v974: u32 = v973 ^ 47186901u32;
    let mut v975: u32 = v974 << 1 as u64;
    let mut v976: u32 = v975 & 81773952u32;
    let mut v977: u32 = v974.wrapping_add(1919935176u32);
    let mut v978: u32 = v977.wrapping_sub(v976);
    let mut v979: u32 = v949 ^ 826440779u32;
    let mut v980: u32 = v978 ^ 1954314504u32;
    let mut v981: u32 = v980 | v979;
    let mut v982: u32 = v981 << 1 as u64;
    let mut v983: u32 = v982 & 1736429846u32;
    let mut v984: u32 = v981.wrapping_add(868214923u32);
    let mut v985: u32 = v984.wrapping_sub(v983);
    let mut v986: u32 = v985 ^ 868214923u32;
    let mut v987: u32 = v967 ^ 772640271u32;
    let mut v988: u32 = v986 | v987;
    let mut v989: u32 = v988 << 1 as u64;
    let mut v990: u32 = v989 & 1107006u32;
    let mut v991: u32 = v988.wrapping_sub(v990);
    let mut v992: u32 = v991 << 8 as u64;
    let mut v993: u32 = v992.wrapping_add(141696768u32);
    let mut v994: u32 = v993 ^ 141696768u32;
    let mut v995: u32 = v994 << 1 as u64;
    let mut v996: u32 = v995 & 1261215744u32;
    let mut v997: u32 = v994.wrapping_add(630607948u32);
    let mut v998: u32 = v997.wrapping_sub(v996);
    let mut v999: u32 = v918 ^ 1852679344u32;
    let mut v1000: u32 = v797 ^ 1461762454u32;
    let mut v1001: u32 = v999 | v1000;
    let mut v1002: u64 = v1001 as u64;
    (*s).v1003 = (*s)
        .v8
        .wrapping_add(18446744073709547568 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1003, v1002);
    let mut v1005: u32 = v940 ^ 106226610u32;
    let mut v1006: u32 = v1005 | v1000;
    let mut v1007: u64 = v1006 as u64;
    (*s).v1008 = (*s)
        .v8
        .wrapping_add(18446744073709550752 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1008, v1007);
    (*s).v1010 = prefix_read_sized::<8>(ctx, v474);
    let mut v1011: u64 = (*s)
        .v1010
        .wrapping_add(5485 as u64);
    let mut v1012: u64 = prefix_read_sized::<1>(ctx, v1011);
    let mut v1013: u32 = v1012 as u32;
    let mut v1014: u32 = v1013 & 255u32;
    let mut v1015: u32 = v1014 ^ 50u32;
    let mut v1016: u32 = v1014 << 1 as u64;
    let mut v1017: u32 = v1016 & 280u32;
    let mut v1018: u32 = v1015.wrapping_add(838350476u32);
    let mut v1019: u32 = v1018.wrapping_sub(v1017);
    let mut v1020: u32 = v998 ^ 630607948u32;
    let mut v1021: u32 = v1019 ^ 838350476u32;
    let mut v1022: u32 = v1020 | v1021;
    let mut v1023: u64 = v1022 as u64;
    (*s).v1024 = (*s)
        .v8
        .wrapping_add(18446744073709549696 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1024, v1023);
    let mut v1026: u64 = prefix_read_sized::<8>(ctx, v679);
    let mut v1027: u64 = v1026
        .wrapping_add(539 as u64);
    let mut v1028: u64 = prefix_read_sized::<1>(ctx, v1027);
    let mut v1029: u32 = v1028 as u32;
    let mut v1030: u32 = v1029 & 255u32;
    let mut v1031: u32 = v1030 ^ 50u32;
    let mut v1032: u32 = v1031 << 1 as u64;
    let mut v1033: u32 = v1032 & 298u32;
    let mut v1034: u32 = v1031.wrapping_sub(v1033);
    let mut v1035: u64 = prefix_read_sized::<8>(ctx, v700);
    let mut v1036: u64 = v1035
        .wrapping_add(175 as u64);
    let mut v1037: u64 = prefix_read_sized::<1>(ctx, v1036);
    let mut v1038: u32 = v1037 as u32;
    let mut v1039: u32 = v1038 & 255u32;
    let mut v1040: u32 = v1039 ^ 50u32;
    let mut v1041: u32 = v1040 << 1 as u64;
    let mut v1042: u32 = v1041 & 160u32;
    let mut v1043: u32 = v1040.wrapping_sub(v1042);
    let mut v1044: u64 = v643
        .wrapping_add(941 as u64);
    let mut v1045: u64 = prefix_read_sized::<1>(ctx, v1044);
    let mut v1046: u32 = v1045 as u32;
    let mut v1047: u32 = v1046 & 255u32;
    let mut v1048: u32 = v1047 ^ 50u32;
    let mut v1049: u32 = v1048 << 1 as u64;
    let mut v1050: u32 = v1049 & 208u32;
    let mut v1051: u32 = v1048.wrapping_add(1823430760u32);
    let mut v1052: u32 = v1051.wrapping_sub(v1050);
    let mut v1053: u32 = v1034 << 16 as u64;
    let mut v1054: u32 = v1053.wrapping_add(143982592u32);
    (*s).v1055 = v1054 ^ 143982592u32;
    let mut v1056: u32 = v1054 & 84017152u32;
    let mut v1057: u32 = ((*s).v1055 as u64
        & (265224192 as u64)) as u32;
    let mut v1058: u32 = v1057 ^ v1056;
    let mut v1059: u32 = v1043 << 8 as u64;
    let mut v1060: u32 = v1059.wrapping_add(2746241024u32);
    let mut v1061: u32 = v1060 ^ 2746241024u32;
    let mut v1062: u32 = v1060 & 141824u32;
    let mut v1063: u32 = v1061 & 1281883904u32;
    let mut v1064: u32 = v1063 ^ v1062;
    let mut v1065: u32 = v1061.wrapping_add(1147524538u32);
    let mut v1066: u32 = v1064 << 1 as u64;
    let mut v1067: u32 = v1065.wrapping_sub(v1066);
    let mut v1068: u32 = ((*s).v1055 as u64)
        .wrapping_add(1523438955 as u64) as u32;
    let mut v1069: u32 = v1058 << 1 as u64;
    let mut v1070: u32 = v1068.wrapping_sub(v1069);
    let mut v1071: u32 = v1070 ^ 1523438955u32;
    let mut v1072: u32 = v1067 ^ 1147524538u32;
    let mut v1073: u32 = v1072 | v1071;
    let mut v1074: u32 = v1073 << 1 as u64;
    let mut v1075: u32 = v1074 & 3870160616u32;
    let mut v1076: u32 = v1073.wrapping_add(1935080308u32);
    let mut v1077: u32 = v1076.wrapping_sub(v1075);
    let mut v1078: u64 = v849
        .wrapping_add(2481 as u64);
    let mut v1079: u64 = prefix_read_sized::<1>(ctx, v1078);
    let mut v1080: u32 = v1079 as u32;
    let mut v1081: u32 = v1080 & 255u32;
    let mut v1082: u32 = v1081 ^ 50u32;
    let mut v1083: u32 = v1082 << 1 as u64;
    let mut v1084: u32 = v1083 & 466u32;
    let mut v1085: u32 = v1082.wrapping_add(921012969u32);
    let mut v1086: u32 = v1085.wrapping_sub(v1084);
    let mut v1087: u32 = v1077 ^ 1935080308u32;
    let mut v1088: u32 = v1086 ^ 921012969u32;
    let mut v1089: u32 = v1087 | v1088;
    let mut v1090: u32 = v1089 << 1 as u64;
    let mut v1091: u32 = v1090 & 1167714u32;
    let mut v1092: u32 = v1089.wrapping_sub(v1091);
    let mut v1093: u32 = v1092 << 8 as u64;
    let mut v1094: u32 = v1093.wrapping_add(2296951040u32);
    let mut v1095: u32 = v1094 ^ 2296951040u32;
    let mut v1096: u32 = v1095 << 1 as u64;
    let mut v1097: u32 = v1096 & 1321165312u32;
    let mut v1098: u32 = v1095.wrapping_add(660582814u32);
    let mut v1099: u32 = v1098.wrapping_sub(v1097);
    let mut v1100: u32 = v1099 ^ 660582814u32;
    let mut v1101: u32 = v1052 ^ 1823430760u32;
    let mut v1102: u32 = v1100 | v1101;
    let mut v1103: u64 = v1102 as u64;
    (*s).v1104 = (*s)
        .v8
        .wrapping_add(18446744073709550360 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1104, v1103);
    let mut v1106: u64 = prefix_read_sized::<8>(ctx, v468);
    let mut v1107: u64 = v1106
        .wrapping_add(4643 as u64);
    let mut v1108: u64 = prefix_read_sized::<1>(ctx, v1107);
    let mut v1109: u32 = v1108 as u32;
    let mut v1110: u32 = v1109 & 255u32;
    let mut v1111: u32 = v1110 ^ 50u32;
    let mut v1112: u32 = v1111 << 1 as u64;
    let mut v1113: u32 = v1112 & 472u32;
    let mut v1114: u32 = v1111.wrapping_sub(v1113);
    let mut v1115: u32 = v1114 << 8 as u64;
    let mut v1116: u32 = v1115.wrapping_add(2631330816u32);
    let mut v1117: u32 = v1116 ^ 2631330816u32;
    let mut v1118: u32 = v1117 << 1 as u64;
    let mut v1119: u32 = v1118 & 1183049728u32;
    let mut v1120: u32 = v1117.wrapping_add(1665266797u32);
    let mut v1121: u32 = v1120.wrapping_sub(v1119);
    let mut v1122: u64 = v1106
        .wrapping_add(1730 as u64);
    let mut v1123: u64 = prefix_read_sized::<1>(ctx, v1122);
    let mut v1124: u32 = v1123 as u32;
    let mut v1125: u32 = v1124 & 255u32;
    let mut v1126: u32 = v1125 ^ 50u32;
    let mut v1127: u32 = v1126 << 1 as u64;
    let mut v1128: u32 = v1127 & 116u32;
    let mut v1129: u32 = v1126.wrapping_add(2142359098u32);
    let mut v1130: u32 = v1129.wrapping_sub(v1128);
    let mut v1131: u32 = v1121 ^ 1665266797u32;
    let mut v1132: u32 = v1130 ^ 2142359098u32;
    let mut v1133: u32 = v1131 | v1132;
    let mut v1134: u32 = v1133 << 1 as u64;
    let mut v1135: u32 = v1134 & 29470u32;
    let mut v1136: u32 = v1133.wrapping_sub(v1135);
    let mut v1137: u32 = v1136 << 16 as u64;
    let mut v1138: u32 = v1137.wrapping_add(965672960u32);
    let mut v1139: u32 = v1138 ^ 965672960u32;
    let mut v1140: u32 = v1139 << 1 as u64;
    let mut v1141: u32 = v1140 & 1251082240u32;
    let mut v1142: u32 = v1139.wrapping_add(625585780u32);
    let mut v1143: u32 = v1142.wrapping_sub(v1141);
    let mut v1144: u32 = v616 << 8 as u64;
    let mut v1145: u32 = v1144 ^ 3312700928u32;
    let mut v1146: u32 = v1145 << 1 as u64;
    let mut v1147: u32 = v1146 & 1519030272u32;
    let mut v1148: u32 = v1145.wrapping_add(759515288u32);
    let mut v1149: u32 = v1148.wrapping_sub(v1147);
    let mut v1150: u32 = v1143 ^ 625585780u32;
    let mut v1151: u32 = v1149 ^ 759515288u32;
    let mut v1152: u32 = v1150 | v1151;
    let mut v1153: u32 = v1152 << 1 as u64;
    let mut v1154: u32 = v1153 & 3426904950u32;
    let mut v1155: u32 = v1152.wrapping_add(1713452475u32);
    let mut v1156: u32 = v1155.wrapping_sub(v1154);
    let mut v1157: u64 = (*s)
        .v1010
        .wrapping_add(2534 as u64);
    let mut v1158: u64 = prefix_read_sized::<1>(ctx, v1157);
    let mut v1159: u64 = v1158 & (255 as u64);
    let mut v1160: u64 = v1159 ^ (50 as u64);
    let mut v1161: u64 = v1159 << 1 as u64;
    let mut v1162: u64 = v1161 & (400 as u64);
    let mut v1163: u64 = v1160.wrapping_sub(v1162);
    let mut v1164: u32 = v1163 as u32;
    let mut v1165: u32 = v1164.wrapping_add(2109193416u32);
    let mut v1166: u32 = v1156 ^ 1713452475u32;
    let mut v1167: u32 = v1165 ^ 2109193416u32;
    (*s).v1168 = v1166 | v1167;
    (*s).v1169 = (*s).v1168 as u64;
    let mut v1170: u64 = (*s)
        .v1010
        .wrapping_add(2572 as u64);
    let mut v1171: u64 = prefix_read_sized::<1>(ctx, v1170);
    let mut v1172: u32 = v1171 as u32;
    let mut v1173: u32 = v1172 & 255u32;
    let mut v1174: u32 = v1173 ^ 50u32;
    let mut v1175: u32 = v1174 << 1 as u64;
    let mut v1176: u32 = v1175 & 46u32;
    let mut v1177: u32 = v1174.wrapping_sub(v1176);
    let mut v1178: u64 = (*s)
        .v1010
        .wrapping_add(4711 as u64);
    let mut v1179: u64 = prefix_read_sized::<1>(ctx, v1178);
    let mut v1180: u32 = v1179 as u32;
    let mut v1181: u32 = v1180 & 255u32;
    let mut v1182: u32 = v1181 ^ 50u32;
    let mut v1183: u32 = v1182 << 1 as u64;
    let mut v1184: u32 = v1183 & 364u32;
    let mut v1185: u32 = v1182.wrapping_add(1300700854u32);
    let mut v1186: u32 = v1185.wrapping_sub(v1184);
    let mut v1187: u64 = v1026
        .wrapping_add(1017 as u64);
    let mut v1188: u64 = prefix_read_sized::<1>(ctx, v1187);
    let mut v1189: u64 = v1188 & (255 as u64);
    let mut v1190: u64 = v1189 ^ (50 as u64);
    let mut v1191: u64 = v1188 << 1 as u64;
    let mut v1192: u64 = v1191 & (138 as u64);
    let mut v1193: u64 = v1190.wrapping_sub(v1192);
    let mut v1194: u32 = v1177 << 16 as u64;
    let mut v1195: u32 = v1194.wrapping_add(4145479680u32);
    let mut v1196: u32 = v1195 ^ 4145479680u32;
    let mut v1197: u32 = v1196 << 1 as u64;
    let mut v1198: u32 = v1197 & 1509294080u32;
    let mut v1199: u32 = v1196.wrapping_add(1828416304u32);
    let mut v1200: u32 = v1199.wrapping_sub(v1198);
    let mut v1201: u32 = v1193 as u32;
    let mut v1202: u32 = v1201 << 8 as u64;
    let mut v1203: u32 = v1202.wrapping_add(839927040u32);
    let mut v1204: u32 = v1203 ^ 839927040u32;
    let mut v1205: u32 = v1204 << 1 as u64;
    let mut v1206: u32 = v1205 & 1096276480u32;
    let mut v1207: u32 = v1204.wrapping_add(548138319u32);
    let mut v1208: u32 = v1207.wrapping_sub(v1206);
    let mut v1209: u32 = v1200 ^ 1828416304u32;
    let mut v1210: u32 = v1208 ^ 548138319u32;
    let mut v1211: u32 = v1210 | v1209;
    let mut v1212: u32 = v1211 << 1 as u64;
    let mut v1213: u32 = v1212 & 543408996u32;
    let mut v1214: u32 = v1211.wrapping_add(1345446322u32);
    let mut v1215: u32 = v1214.wrapping_sub(v1213);
    let mut v1216: u32 = v1215 ^ 1345446322u32;
    let mut v1217: u32 = v1186 ^ 1300700854u32;
    let mut v1218: u32 = v1216 | v1217;
    let mut v1219: u32 = v1218 << 1 as u64;
    let mut v1220: u32 = v1219 & 14218760u32;
    let mut v1221: u32 = v1218.wrapping_sub(v1220);
    let mut v1222: u32 = v1221 << 8 as u64;
    let mut v1223: u32 = v1222.wrapping_add(1820001280u32);
    let mut v1224: u32 = v1223 ^ 1820001280u32;
    let mut v1225: u32 = v1224 << 1 as u64;
    let mut v1226: u32 = v1225 & 3275357696u32;
    let mut v1227: u32 = v1224.wrapping_add(1637679072u32);
    let mut v1228: u32 = v1227.wrapping_sub(v1226);
    let mut v1229: u64 = v1106
        .wrapping_add(706 as u64);
    let mut v1230: u64 = prefix_read_sized::<1>(ctx, v1229);
    let mut v1231: u32 = v1230 as u32;
    let mut v1232: u32 = v1231 & 255u32;
    let mut v1233: u32 = v1232 ^ 50u32;
    let mut v1234: u32 = v1233 << 1 as u64;
    let mut v1235: u32 = v1234 & 84u32;
    let mut v1236: u32 = v1233.wrapping_add(1771965738u32);
    let mut v1237: u32 = v1236.wrapping_sub(v1235);
    let mut v1238: u32 = v1228 ^ 1637679072u32;
    let mut v1239: u32 = v1237 ^ 1771965738u32;
    let mut v1240: u32 = v1238 | v1239;
    let mut v1241: u64 = v1240 as u64;
    (*s).v1242 = (*s)
        .v8
        .wrapping_add(18446744073709550712 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1242, v1241);
    let mut v1244: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551416 as u64);
    let mut v1245: u64 = prefix_read_sized::<8>(ctx, v1244);
    let mut v1246: u64 = v1245
        .wrapping_add(3065 as u64);
    let mut v1247: u64 = prefix_read_sized::<1>(ctx, v1246);
    let mut v1248: u32 = v1247 as u32;
    let mut v1249: u32 = v1248 & 255u32;
    let mut v1250: u32 = v1249 ^ 50u32;
    let mut v1251: u32 = v1250 << 1 as u64;
    let mut v1252: u32 = v1251 & 320u32;
    let mut v1253: u32 = v1250.wrapping_sub(v1252);
    (*s).v1254 = prefix_read_sized::<8>(ctx, v867);
    let mut v1255: u64 = (*s)
        .v1254
        .wrapping_add(1965 as u64);
    let mut v1256: u64 = prefix_read_sized::<1>(ctx, v1255);
    let mut v1257: u32 = v1256 as u32;
    let mut v1258: u32 = v1257 & 255u32;
    let mut v1259: u32 = v1258 ^ 50u32;
    let mut v1260: u32 = v1259 << 1 as u64;
    let mut v1261: u32 = v1260 & 480u32;
    let mut v1262: u32 = v1259.wrapping_add(45109744u32);
    let mut v1263: u32 = v1262.wrapping_sub(v1261);
    let mut v1264: u32 = v1263 ^ 45109744u32;
    let mut v1265: u32 = v1264 | v1131;
    let mut v1266: u32 = v1265 << 1 as u64;
    let mut v1267: u32 = v1266 & 38726u32;
    let mut v1268: u32 = v1265.wrapping_sub(v1267);
    let mut v1269: u32 = v1165 << 16 as u64;
    let mut v1270: u32 = v1269 ^ 3167223808u32;
    let mut v1271: u32 = v1270 << 1 as u64;
    let mut v1272: u32 = v1271 & 616038400u32;
    let mut v1273: u32 = v1270.wrapping_add(308036849u32);
    let mut v1274: u32 = v1273.wrapping_sub(v1272);
    let mut v1275: u32 = v1253 << 8 as u64;
    let mut v1276: u32 = v1275.wrapping_add(3691094016u32);
    let mut v1277: u32 = v1276 ^ 3691094016u32;
    let mut v1278: u32 = v1277 << 1 as u64;
    let mut v1279: u32 = v1278 & 1912573952u32;
    let mut v1280: u32 = v1277.wrapping_add(956287099u32);
    let mut v1281: u32 = v1280.wrapping_sub(v1279);
    let mut v1282: u32 = v1274 ^ 308036849u32;
    let mut v1283: u32 = v1281 ^ 956287099u32;
    let mut v1284: u32 = v1283 | v1282;
    let mut v1285: u32 = v1284 << 1 as u64;
    let mut v1286: u32 = v1285 & 641478962u32;
    let mut v1287: u32 = v1284.wrapping_add(1394481305u32);
    let mut v1288: u32 = v1287.wrapping_sub(v1286);
    let mut v1289: u32 = v1268 << 16 as u64;
    let mut v1290: u32 = v1289.wrapping_add(1268973568u32);
    let mut v1291: u32 = v1290 ^ 1268973568u32;
    let mut v1292: u32 = v1291 << 1 as u64;
    let mut v1293: u32 = v1292 & 1348075520u32;
    let mut v1294: u32 = v1291.wrapping_add(674071438u32);
    let mut v1295: u32 = v1294.wrapping_sub(v1293);
    let mut v1296: u64 = prefix_read_sized::<8>(ctx, (*s).v331);
    let mut v1297: u32 = v1296 as u32;
    let mut v1298: u32 = v1297 & 2695632384u32;
    let mut v1299: u32 = v823.wrapping_add(1347816317u32);
    let mut v1300: u32 = v1299.wrapping_sub(v1298);
    let mut v1301: u32 = v1295 ^ 674071438u32;
    let mut v1302: u32 = v1300 ^ 1347816317u32;
    let mut v1303: u32 = v1301 | v1302;
    let mut v1304: u32 = v1303 << 1 as u64;
    let mut v1305: u32 = v1304 & 2671807380u32;
    let mut v1306: u32 = v1303.wrapping_add(1335903690u32);
    let mut v1307: u32 = v1306.wrapping_sub(v1305);
    let mut v1308: u64 = (*s)
        .v1010
        .wrapping_add(3672 as u64);
    let mut v1309: u64 = prefix_read_sized::<1>(ctx, v1308);
    let mut v1310: u32 = v1309 as u32;
    let mut v1311: u32 = v1310 & 255u32;
    let mut v1312: u32 = v1311 ^ 50u32;
    let mut v1313: u32 = v1311 << 1 as u64;
    let mut v1314: u32 = v1313 & 410u32;
    let mut v1315: u32 = v1312.wrapping_add(569059021u32);
    let mut v1316: u32 = v1315.wrapping_sub(v1314);
    let mut v1317: u32 = v1288 ^ 1394481305u32;
    let mut v1318: u32 = v1316 ^ 569059021u32;
    let mut v1319: u32 = v1317 | v1318;
    let mut v1320: u32 = v1319 << 1 as u64;
    let mut v1321: u32 = v1320 & 1798436u32;
    let mut v1322: u32 = v1319.wrapping_sub(v1321);
    let mut v1323: u32 = v1322 << 8 as u64;
    let mut v1324: u32 = v1323.wrapping_add(2377683456u32);
    let mut v1325: u32 = v1324 ^ 2377683456u32;
    let mut v1326: u32 = v1325 << 1 as u64;
    let mut v1327: u32 = v1326 & 3101979648u32;
    let mut v1328: u32 = v1325.wrapping_add(1550989879u32);
    let mut v1329: u32 = v1328.wrapping_sub(v1327);
    let mut v1330: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551456 as u64);
    (*s).v1331 = prefix_read_sized::<8>(ctx, v1330);
    let mut v1332: u64 = (*s)
        .v1331
        .wrapping_add(4620 as u64);
    let mut v1333: u64 = prefix_read_sized::<1>(ctx, v1332);
    let mut v1334: u32 = v1333 as u32;
    let mut v1335: u32 = v1334 & 255u32;
    let mut v1336: u32 = v1335 ^ 50u32;
    let mut v1337: u32 = v1336 << 1 as u64;
    let mut v1338: u32 = v1337 & 474u32;
    let mut v1339: u32 = v1336.wrapping_sub(v1338);
    let mut v1340: u64 = (*s)
        .v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v1341: u64 = prefix_read_sized::<8>(ctx, v1340);
    let mut v1342: u64 = v1341
        .wrapping_add(4954 as u64);
    let mut v1343: u64 = prefix_read_sized::<1>(ctx, v1342);
    let mut v1344: u32 = v1343 as u32;
    let mut v1345: u32 = v1344 & 255u32;
    let mut v1346: u32 = v1345 ^ 50u32;
    let mut v1347: u32 = v1346 << 1 as u64;
    let mut v1348: u32 = v1347 & 112u32;
    let mut v1349: u32 = v1346.wrapping_add(1764021816u32);
    let mut v1350: u32 = v1349.wrapping_sub(v1348);
    let mut v1351: u32 = v1329 ^ 1550989879u32;
    let mut v1352: u32 = v1350 ^ 1764021816u32;
    let mut v1353: u32 = v1351 | v1352;
    let mut v1354: u64 = v1353 as u64;
    (*s).v1355 = (*s)
        .v8
        .wrapping_add(18446744073709549816 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1355, v1354);
    let mut v1357: u64 = (*s)
        .v1254
        .wrapping_add(1639 as u64);
    let mut v1358: u64 = prefix_read_sized::<1>(ctx, v1357);
    let mut v1359: u64 = v1358 & (255 as u64);
    let mut v1360: u64 = v1359 ^ (50 as u64);
    let mut v1361: u64 = v1360 << 1 as u64;
    let mut v1362: u64 = v1361 & (12 as u64);
    let mut v1363: u32 = v1307 ^ 1335903690u32;
    let mut v1364: u64 = v1360.wrapping_sub(v1362);
    let mut v1365: u32 = v1364 as u32;
    let mut v1366: u32 = v1365.wrapping_add(1489589254u32);
    let mut v1367: u32 = v1366 ^ 1489589254u32;
    (*s).v1368 = v1363 | v1367;
    (*s).v1369 = (*s).v1368 as u64;
    let mut v1370: u64 = prefix_read_sized::<8>(ctx, v449);
    let mut v1371: u32 = v1370 as u32;
    let mut v1372: u32 = v1371 << 16 as u64;
    let mut v1373: u32 = v1372 ^ 2971664384u32;
    let mut v1374: u32 = v1373 << 1 as u64;
    let mut v1375: u32 = v1374 & 3671064576u32;
    let mut v1376: u32 = v1373.wrapping_add(1835576754u32);
    let mut v1377: u32 = v1376.wrapping_sub(v1375);
    let mut v1378: u32 = v1339 << 8 as u64;
    let mut v1379: u32 = v1378.wrapping_add(3406949632u32);
    let mut v1380: u32 = v1379 ^ 3406949632u32;
    let mut v1381: u32 = v1380 << 1 as u64;
    let mut v1382: u32 = v1381 & 1681603072u32;
    let mut v1383: u32 = v1380.wrapping_add(1914543554u32);
    (*s).v1384 = v1383.wrapping_sub(v1382);
    (*s).v1385 = v1377 ^ 1835576754u32;
    return 1 as u32;
}
