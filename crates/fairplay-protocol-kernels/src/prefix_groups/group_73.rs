#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_read_sized,prefix_write_sized,temari_spc_skr1_cipher_30cff0_state};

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
pub(crate) unsafe fn temari_spc_skr1_cipher_30cff0_chunk_0(ctx: *mut super::prefix_context, 
    mut s: *mut temari_spc_skr1_cipher_30cff0_state,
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
    let mut v6: u64 = *(*s).v5;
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
    (*s).v16 = ((*s).p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v17 = ((*s).p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v18 = ((*s).p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v19 = ((*s).p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v20 = ((*s).p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v21 = ((*s).p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v22 = ((*s).p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    (*s).v23 = (*s)
        .v8
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, (*s).v23, v4);
    (*s).v25 = (*s)
        .v8
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, (*s).v25, v6);
    (*s).v27 = (*s)
        .v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v29: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550104 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30 << 2 as u64;
    let mut v32: u64 = v31.wrapping_add(v28);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550368 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 ^ v33;
    let mut v37: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549896 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38 << 2 as u64;
    let mut v40: u64 = v39.wrapping_add(v28);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550752 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v43 ^ v41;
    (*s).v45 = (*s)
        .v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, (*s).v45);
    let mut v47: u64 = v46
        .wrapping_add(2003 as u64);
    prefix_write_sized::<1>(ctx, v47, 20 as u64);
    let mut v49: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549912 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50 << 2 as u64;
    let mut v52: u64 = v51.wrapping_add(v28);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550168 as u64);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 ^ v53;
    let mut v57: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549976 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58 << 2 as u64;
    let mut v60: u64 = v59.wrapping_add(v28);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v56 ^ v61;
    let mut v63: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549920 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64 << 2 as u64;
    let mut v66: u64 = v65.wrapping_add(v28);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v62 ^ v67;
    let mut v69: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550016 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70 << 2 as u64;
    let mut v72: u64 = v71.wrapping_add(v28);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v36 ^ v73;
    let mut v75: u64 = v14
        .wrapping_add(2147 as u64);
    prefix_write_sized::<1>(ctx, v75, 155 as u64);
    let mut v77: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549880 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v78 << 2 as u64;
    let mut v80: u64 = v79.wrapping_add(v28);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550712 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v83 ^ v81;
    (*s).v85 = (*s)
        .v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, (*s).v85);
    let mut v87: u64 = v86
        .wrapping_add(3687 as u64);
    prefix_write_sized::<1>(ctx, v87, 181 as u64);
    let mut v89: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549864 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v90 << 2 as u64;
    let mut v92: u64 = v91.wrapping_add(v28);
    let mut v93: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v94: u64 = v68 ^ v93;
    let mut v95: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549936 as u64);
    let mut v96: u64 = prefix_read_sized::<8>(ctx, v95);
    let mut v97: u64 = v96 << 2 as u64;
    let mut v98: u64 = v97.wrapping_add(v28);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v74 ^ v99;
    let mut v101: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549960 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v102 << 2 as u64;
    let mut v104: u64 = v103.wrapping_add(v28);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v100 ^ v105;
    let mut v107: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549968 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v108 << 2 as u64;
    let mut v110: u64 = v109.wrapping_add(v28);
    let mut v111: u64 = prefix_read_sized::<4>(ctx, v110);
    let mut v112: u64 = v84 ^ v111;
    let mut v113: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549888 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u64 = v114 << 2 as u64;
    let mut v116: u64 = v115.wrapping_add(v28);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v112 ^ v117;
    let mut v119: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549944 as u64);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v121: u64 = v120 << 2 as u64;
    let mut v122: u64 = v121.wrapping_add(v28);
    let mut v123: u64 = prefix_read_sized::<4>(ctx, v122);
    let mut v124: u64 = v44 ^ v123;
    let mut v125: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549904 as u64);
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v125);
    let mut v127: u64 = v126 << 2 as u64;
    let mut v128: u64 = v127.wrapping_add(v28);
    let mut v129: u64 = prefix_read_sized::<4>(ctx, v128);
    let mut v130: u64 = v124 ^ v129;
    let mut v131: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549952 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v132 << 2 as u64;
    let mut v134: u64 = v133.wrapping_add(v28);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v130 ^ v135;
    let mut v137: u32 = v136 as u32;
    let mut v138: u32 = v137 & 255u32;
    let mut v139: u32 = v137 << 1 as u64;
    let mut v140: u64 = v136 >> 8 as u64;
    let mut v141: u64 = v140 & (255 as u64);
    (*s).v142 = (*s)
        .v8
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, (*s).v142, v141);
    let mut v144: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549928 as u64);
    let mut v145: u64 = prefix_read_sized::<8>(ctx, v144);
    let mut v146: u64 = v145 << 2 as u64;
    let mut v147: u64 = v146.wrapping_add(v28);
    let mut v148: u64 = prefix_read_sized::<4>(ctx, v147);
    let mut v149: u64 = v118 ^ v148;
    let mut v150: u64 = v149 & (4294967295 as u64);
    (*s).v151 = (*s)
        .v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v152: u64 = prefix_read_sized::<8>(ctx, (*s).v151);
    let mut v153: u64 = v152
        .wrapping_add(5500 as u64);
    prefix_write_sized::<1>(ctx, v153, 19 as u64);
    let mut v155: u64 = v12
        .wrapping_add(1367 as u64);
    prefix_write_sized::<1>(ctx, v155, 12 as u64);
    let mut v157: u64 = v12
        .wrapping_add(85 as u64);
    prefix_write_sized::<1>(ctx, v157, 190 as u64);
    let mut v159: u32 = v138 ^ 20u32;
    let mut v160: u32 = v139 & 260u32;
    let mut v161: u32 = v159.wrapping_sub(v160);
    let mut v162: u32 = v161.wrapping_add(756331906u32);
    let mut v163: u32 = v162 ^ 202651011u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 1107299644u32;
    let mut v166: u32 = v163.wrapping_add(2065979038u32);
    let mut v167: u32 = v166.wrapping_sub(v165);
    let mut v168: u32 = v106 as u32;
    let mut v169: u32 = (v168 as u64 >> 16 as u64)
        as u32;
    let mut v170: u32 = v169 & 255u32;
    let mut v171: u32 = v170 ^ 116u32;
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172 & 404u32;
    let mut v174: u32 = v171.wrapping_add(377823178u32);
    let mut v175: u32 = v174.wrapping_sub(v173);
    let mut v176: u32 = v175 ^ 129306578u32;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 570445996u32;
    let mut v179: u32 = v176.wrapping_add(331360342u32);
    let mut v180: u32 = v179.wrapping_sub(v178);
    let mut v181: u32 = v94 as u32;
    let mut v182: u32 = (v181 as u64 >> 8 as u64)
        as u32;
    let mut v183: u32 = v182 & 255u32;
    let mut v184: u32 = v183 ^ 86u32;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 346u32;
    let mut v187: u32 = v184.wrapping_add(1717520045u32);
    let mut v188: u32 = v187.wrapping_sub(v186);
    let mut v189: u32 = v188 ^ 643815160u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 2147492304u32;
    let mut v192: u32 = v189.wrapping_add(1274557672u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u64 = v150 >> 24 as u64;
    let mut v195: u64 = v194 ^ (94 as u64);
    let mut v196: u64 = v195
        .wrapping_mul(6419 as u64);
    let mut v197: u64 = v196 ^ (3969253245 as u64);
    let mut v198: u64 = v195
        .wrapping_mul(12838 as u64);
    let mut v199: u64 = v198 & (2883322 as u64);
    let mut v200: u64 = v199.wrapping_add(v197);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201.wrapping_add(345446057u32);
    let mut v203: u64 = v202 as u64;
    let mut v204: u64 = v203
        .wrapping_mul(125400505 as u64);
    let mut v205: u64 = v204 >> 40 as u64;
    let mut v206: u32 = v205 as u32;
    let mut v207: u32 = v206.wrapping_mul(4294958528u32);
    let mut v208: u32 = v207.wrapping_add(v202);
    let mut v209: u64 = v208 as u64;
    let mut v210: u32 = v180 ^ 49297428u32;
    let mut v211: u32 = v210.wrapping_mul(6419u32);
    let mut v212: u32 = v211 ^ 2524044063u32;
    let mut v213: u32 = v210.wrapping_mul(12838u32);
    let mut v214: u32 = v213 & 753120830u32;
    let mut v215: u32 = v212.wrapping_add(1789011975u32);
    let mut v216: u32 = v215.wrapping_add(v214);
    let mut v217: u64 = v216 as u64;
    let mut v218: u64 = v217
        .wrapping_mul(125400505 as u64);
    let mut v219: u64 = v218 >> 40 as u64;
    let mut v220: u32 = v219 as u32;
    let mut v221: u32 = v220.wrapping_mul(4294958528u32);
    let mut v222: u32 = v221.wrapping_add(v216);
    let mut v223: u64 = v222 as u64;
    let mut v224: u32 = v149 as u32;
    let mut v225: u32 = v224 & 255u32;
    (*s).v226 = (*s)
        .v8
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<4>(ctx, (*s).v226, v150);
    let mut v228: u32 = v225 ^ 124u32;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 480u32;
    let mut v231: u32 = v228.wrapping_add(656368880u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u32 = v232 ^ 18185394u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 1074790616u32;
    let mut v236: u32 = v233.wrapping_add(1620672620u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u64 = v237 as u64;
    (*s).v239 = (*s)
        .v8
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<4>(ctx, (*s).v239, v238);
    let mut v241: u32 = v193 ^ 200844520u32;
    let mut v242: u32 = v241.wrapping_mul(6419u32);
    let mut v243: u32 = v242 ^ 1676533718u32;
    let mut v244: u32 = v241.wrapping_mul(12838u32);
    let mut v245: u32 = v244 & 1205583788u32;
    let mut v246: u32 = v243.wrapping_add(2651356629u32);
    let mut v247: u32 = v246.wrapping_add(v245);
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = v248
        .wrapping_mul(125400505 as u64);
    let mut v250: u64 = v249 >> 40 as u64;
    let mut v251: u32 = v250 as u32;
    let mut v252: u32 = v251.wrapping_mul(4294958528u32);
    let mut v253: u32 = v252.wrapping_add(v247);
    let mut v254: u64 = v253 as u64;
    let mut v255: u32 = v167 ^ 1512363642u32;
    let mut v256: u32 = v255.wrapping_mul(6419u32);
    let mut v257: u32 = v256 ^ 3144670203u32;
    let mut v258: u32 = v255.wrapping_mul(12838u32);
    let mut v259: u32 = v258 & 1994373110u32;
    let mut v260: u32 = v257.wrapping_add(1174971729u32);
    let mut v261: u32 = v260.wrapping_add(v259);
    let mut v262: u64 = v261 as u64;
    let mut v263: u64 = v262
        .wrapping_mul(125400505 as u64);
    let mut v264: u64 = v263 >> 40 as u64;
    let mut v265: u32 = v264 as u32;
    let mut v266: u32 = v265.wrapping_mul(4294958528u32);
    let mut v267: u32 = v266.wrapping_add(v261);
    let mut v268: u64 = v267 as u64;
    let mut v269: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v270: u64 = v209 << 2 as u64;
    let mut v271: u64 = v270.wrapping_add(v269);
    let mut v272: u64 = prefix_read_sized::<4>(ctx, v271);
    let mut v273: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550344 as u64);
    let mut v274: u64 = prefix_read_sized::<4>(ctx, v273);
    let mut v275: u64 = v274 ^ v272;
    let mut v276: u64 = v223 << 2 as u64;
    let mut v277: u64 = v276.wrapping_add(v269);
    let mut v278: u64 = prefix_read_sized::<4>(ctx, v277);
    let mut v279: u64 = v275 ^ v278;
    let mut v280: u64 = v254 << 2 as u64;
    let mut v281: u64 = v280.wrapping_add(v269);
    let mut v282: u64 = prefix_read_sized::<4>(ctx, v281);
    let mut v283: u64 = v279 ^ v282;
    let mut v284: u64 = v268 << 2 as u64;
    let mut v285: u64 = v284.wrapping_add(v269);
    let mut v286: u64 = prefix_read_sized::<4>(ctx, v285);
    let mut v287: u64 = v283 ^ v286;
    let mut v288: u64 = v287 & (4294967295 as u64);
    (*s).v289 = (*s)
        .v8
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<4>(ctx, (*s).v289, v288);
    let mut v291: u32 = (v168 as u64 >> 8 as u64)
        as u32;
    let mut v292: u32 = v291 & 255u32;
    let mut v293: u32 = v292 ^ 86u32;
    let mut v294: u32 = v293 << 1 as u64;
    let mut v295: u32 = v294 & 68u32;
    let mut v296: u32 = v293.wrapping_add(3436112674u32);
    let mut v297: u32 = v296.wrapping_sub(v295);
    let mut v298: u32 = v297 ^ 223013634u32;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 531092u32;
    let mut v301: u32 = v298.wrapping_add(3060759882u32);
    let mut v302: u32 = v301.wrapping_sub(v300);
    let mut v303: u32 = v302 ^ 2011921738u32;
    let mut v304: u32 = v303.wrapping_mul(12838u32);
    let mut v305: u32 = v304 & 1180692220u32;
    let mut v306: u32 = v305.wrapping_add(3737544237u32);
    let mut v307: u32 = v303.wrapping_mul(6419u32);
    let mut v308: u32 = v307 ^ 590346110u32;
    let mut v309: u32 = v306.wrapping_add(v308);
    let mut v310: u32 = v181 & 255u32;
    let mut v311: u32 = v310 ^ 118u32;
    let mut v312: u32 = v311 << 1 as u64;
    let mut v313: u32 = v312 & 450u32;
    let mut v314: u32 = v311.wrapping_add(2497249u32);
    let mut v315: u32 = v314.wrapping_sub(v313);
    let mut v316: u32 = v315 ^ 330176u32;
    let mut v317: u32 = v316 << 1 as u64;
    let mut v318: u32 = v317 & 4596142u32;
    let mut v319: u32 = v316.wrapping_add(263665879u32);
    let mut v320: u32 = v319.wrapping_sub(v318);
    let mut v321: u32 = v320 ^ 261368791u32;
    let mut v322: u32 = v321.wrapping_mul(12838u32);
    let mut v323: u32 = v322 & 1585446772u32;
    let mut v324: u32 = v321.wrapping_mul(6419u32);
    let mut v325: u32 = v324 ^ 4013948858u32;
    let mut v326: u32 = v325.wrapping_add(305693074u32);
    let mut v327: u32 = v326.wrapping_add(v323);
    let mut v328: u64 = v327 as u64;
    let mut v329: u64 = v328
        .wrapping_mul(125400505 as u64);
    let mut v330: u64 = v329 >> 41 as u64;
    let mut v331: u32 = v330 as u32;
    let mut v332: u32 = v331.wrapping_mul(4294949760u32);
    let mut v333: u32 = v332.wrapping_add(v327);
    let mut v334: u32 = v333 ^ 450474423u32;
    let mut v335: u32 = v333 << 1 as u64;
    let mut v336: u32 = v335 & 25454u32;
    let mut v337: u32 = v336.wrapping_add(v334);
    let mut v338: u32 = v337.wrapping_add(3844492873u32);
    let mut v339: u8 = ((v338 < 8768 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v340: u64 = v106 >> 24 as u64;
    let mut v341: u64 = v94 >> 24 as u64;
    let mut v342: u32 = (v224 as u64 >> 16 as u64)
        as u32;
    let mut v343: u32 = v342 & 255u32;
    let mut v344: u32 = v343 ^ 49u32;
    let mut v345: u32 = v344 << 1 as u64;
    let mut v346: u32 = v345 & 314u32;
    let mut v347: u32 = v344.wrapping_add(122029469u32);
    let mut v348: u32 = v347.wrapping_sub(v346);
    let mut v349: u32 = v348 ^ 17737215u32;
    let mut v350: u32 = v349 << 1 as u64;
    let mut v351: u32 = v350 & 209798686u32;
    let mut v352: u32 = v349.wrapping_add(1181000463u32);
    let mut v353: u32 = v352.wrapping_sub(v351);
    let mut v354: u32 = v353 ^ 1076626315u32;
    let mut v355: u32 = v354.wrapping_mul(12838u32);
    let mut v356: u32 = v355 & 2843140014u32;
    let mut v357: u32 = v354.wrapping_mul(6419u32);
    let mut v358: u32 = v357 ^ 3569053655u32;
    let mut v359: u32 = v358.wrapping_add(744002383u32);
    let mut v360: u32 = v359.wrapping_add(v356);
    let mut v361: u64 = v360 as u64;
    let mut v362: u64 = v361
        .wrapping_mul(125400505 as u64);
    let mut v363: u64 = v362 >> 40 as u64;
    let mut v364: u32 = v363 as u32;
    let mut v365: u32 = v364.wrapping_mul(4294958528u32);
    let mut v366: u32 = v365.wrapping_add(v360);
    let mut v367: u64 = v366 as u64;
    let mut v368: u64 = v136 >> 24 as u64;
    let mut v369: u64 = v368 & (255 as u64);
    let mut v370: u64 = v369 ^ (78 as u64);
    let mut v371: u64 = v370
        .wrapping_mul(12838 as u64);
    let mut v372: u64 = v371 & (4020218 as u64);
    let mut v373: u64 = v370
        .wrapping_mul(6419 as u64);
    let mut v374: u64 = v373 ^ (3858672637 as u64);
    let mut v375: u64 = v372.wrapping_add(v374);
    let mut v376: u32 = v375 as u32;
    let mut v377: u32 = v376.wrapping_add(456026665u32);
    let mut v378: u64 = v377 as u64;
    let mut v379: u64 = v378
        .wrapping_mul(125400505 as u64);
    let mut v380: u64 = v379 >> 40 as u64;
    let mut v381: u32 = v380 as u32;
    let mut v382: u32 = v381.wrapping_mul(4294958528u32);
    let mut v383: u32 = v382.wrapping_add(v377);
    let mut v384: u64 = v383 as u64;
    let mut v385: u32 = (v181 as u64 >> 16 as u64)
        as u32;
    let mut v386: u32 = v385 & 255u32;
    let mut v387: u32 = (if v339 as i32 != 0 {
        4294868608 as u64
    } else {
        4294859840 as u64
    }) as u32;
    let mut v388: u64 = v309 as u64;
    let mut v389: u64 = v388
        .wrapping_mul(125400505 as u64);
    let mut v390: u64 = v389 >> 40 as u64;
    let mut v391: u32 = v390 as u32;
    let mut v392: u32 = v391.wrapping_mul(4294958528u32);
    let mut v393: u32 = v392.wrapping_add(v309);
    let mut v394: u64 = v393 as u64;
    let mut v395: u64 = v341 & (255 as u64);
    let mut v396: u64 = v395 ^ (120 as u64);
    let mut v397: u64 = v396
        .wrapping_mul(6419 as u64);
    let mut v398: u64 = v397 ^ (4294836106 as u64);
    let mut v399: u64 = v396
        .wrapping_mul(12838 as u64);
    let mut v400: u64 = v399 & (3931924 as u64);
    let mut v401: u64 = v400.wrapping_add(v398);
    let mut v402: u32 = v401 as u32;
    let mut v403: u32 = v402.wrapping_add(19863196u32);
    let mut v404: u64 = v403 as u64;
    let mut v405: u64 = v404
        .wrapping_mul(125400505 as u64);
    let mut v406: u64 = v405 >> 40 as u64;
    let mut v407: u32 = v406 as u32;
    let mut v408: u32 = v407.wrapping_mul(4294958528u32);
    let mut v409: u32 = v408.wrapping_add(v403);
    let mut v410: u64 = v409 as u64;
    let mut v411: u64 = prefix_read_sized::<8>(ctx, (*s).v142);
    let mut v412: u32 = v411 as u32;
    let mut v413: u32 = v412 ^ 236u32;
    let mut v414: u32 = v413 << 1 as u64;
    let mut v415: u32 = v414 & 76u32;
    let mut v416: u32 = v413.wrapping_add(660388646u32);
    let mut v417: u32 = v416.wrapping_sub(v415);
    let mut v418: u32 = v417 ^ 190624059u32;
    let mut v419: u32 = v418 << 1 as u64;
    let mut v420: u32 = v419 & 134221040u32;
    let mut v421: u32 = v418.wrapping_add(1177790072u32);
    let mut v422: u32 = v421.wrapping_sub(v420);
    let mut v423: u32 = v337.wrapping_add(3844591561u32);
    let mut v424: u32 = v423.wrapping_add(v387);
    let mut v425: u64 = v424 as u64;
    let mut v426: u32 = v386 ^ 132u32;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 90u32;
    let mut v429: u32 = v426.wrapping_add(3893293869u32);
    let mut v430: u32 = v429.wrapping_sub(v428);
    let mut v431: u32 = v430 ^ 1814978857u32;
    let mut v432: u32 = v431 << 1 as u64;
    let mut v433: u32 = v432 & 138488228u32;
    let mut v434: u32 = v431.wrapping_add(3065894098u32);
    let mut v435: u32 = v434.wrapping_sub(v433);
    let mut v436: u32 = v168 & 255u32;
    let mut v437: u32 = v436 ^ 40u32;
    let mut v438: u32 = v168 << 1 as u64;
    let mut v439: u32 = v438 & 292u32;
    let mut v440: u64 = v384 << 2 as u64;
    let mut v441: u64 = v440.wrapping_add(v269);
    let mut v442: u64 = prefix_read_sized::<4>(ctx, v441);
    let mut v443: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550832 as u64);
    let mut v444: u64 = prefix_read_sized::<4>(ctx, v443);
    let mut v445: u64 = v444 ^ v442;
    let mut v446: u64 = v367 << 2 as u64;
    let mut v447: u64 = v446.wrapping_add(v269);
    let mut v448: u64 = prefix_read_sized::<4>(ctx, v447);
    let mut v449: u64 = v445 ^ v448;
    let mut v450: u32 = v437.wrapping_sub(v439);
    let mut v451: u32 = v450.wrapping_add(722364818u32);
    let mut v452: u32 = v451 ^ 172812503u32;
    let mut v453: u32 = v452 << 1 as u64;
    let mut v454: u32 = v453 & 1082461118u32;
    let mut v455: u32 = v452.wrapping_add(955418079u32);
    let mut v456: u32 = v455.wrapping_sub(v454);
    let mut v457: u64 = v394 << 2 as u64;
    let mut v458: u64 = v457.wrapping_add(v269);
    let mut v459: u64 = prefix_read_sized::<4>(ctx, v458);
    let mut v460: u64 = v449 ^ v459;
    let mut v461: u64 = v340 & (255 as u64);
    let mut v462: u64 = v461 ^ (91 as u64);
    let mut v463: u64 = v462
        .wrapping_mul(6419 as u64);
    let mut v464: u64 = v463 ^ (4294670079 as u64);
    let mut v465: u64 = v462
        .wrapping_mul(12838 as u64);
    let mut v466: u64 = v465 & (3599870 as u64);
    let mut v467: u64 = v466.wrapping_add(v464);
    let mut v468: u32 = v467 as u32;
    let mut v469: u32 = v468.wrapping_add(20029223u32);
    let mut v470: u64 = v469 as u64;
    let mut v471: u64 = v470
        .wrapping_mul(125400505 as u64);
    let mut v472: u64 = v471 >> 40 as u64;
    let mut v473: u32 = v472 as u32;
    let mut v474: u32 = v473.wrapping_mul(4294958528u32);
    let mut v475: u32 = v474.wrapping_add(v469);
    let mut v476: u64 = v475 as u64;
    let mut v477: u64 = v425 << 2 as u64;
    let mut v478: u64 = v477.wrapping_add(v269);
    let mut v479: u64 = prefix_read_sized::<4>(ctx, v478);
    let mut v480: u64 = v460 ^ v479;
    let mut v481: u64 = v480 & (4294967295 as u64);
    let mut v482: u32 = (v137 as u64 >> 16 as u64)
        as u32;
    let mut v483: u32 = v482 & 255u32;
    let mut v484: u32 = v483 ^ 204u32;
    let mut v485: u32 = v484 << 1 as u64;
    let mut v486: u32 = v485 & 132u32;
    let mut v487: u32 = v484.wrapping_add(1239854402u32);
    let mut v488: u32 = v487.wrapping_sub(v486);
    let mut v489: u32 = v488 ^ 867102538u32;
    let mut v490: u32 = v489 << 1 as u64;
    let mut v491: u32 = v490 & 3019933176u32;
    let mut v492: u32 = v489.wrapping_add(1586848508u32);
    let mut v493: u32 = v492.wrapping_sub(v491);
    let mut v494: u32 = v456 ^ 430965997u32;
    let mut v495: u32 = v494.wrapping_mul(6419u32);
    let mut v496: u32 = v495 ^ 3992420334u32;
    let mut v497: u32 = v494.wrapping_mul(12838u32);
    let mut v498: u32 = v497 & 1542389724u32;
    let mut v499: u32 = v498.wrapping_add(327221598u32);
    let mut v500: u32 = v499.wrapping_add(v496);
    let mut v501: u64 = v500 as u64;
    let mut v502: u64 = v501
        .wrapping_mul(125400505 as u64);
    let mut v503: u64 = v502 >> 40 as u64;
    let mut v504: u32 = v503 as u32;
    let mut v505: u32 = v504.wrapping_mul(4294958528u32);
    let mut v506: u32 = v505.wrapping_add(v500);
    let mut v507: u64 = v506 as u64;
    let mut v508: u32 = v493 ^ 618471640u32;
    let mut v509: u32 = v508.wrapping_mul(6419u32);
    let mut v510: u32 = v509 ^ 4149181695u32;
    let mut v511: u32 = v508.wrapping_mul(12838u32);
    let mut v512: u32 = v511 & 1855912446u32;
    let mut v513: u32 = v510.wrapping_add(163874343u32);
    let mut v514: u32 = v513.wrapping_add(v512);
    let mut v515: u64 = v514 as u64;
    let mut v516: u64 = v515
        .wrapping_mul(125400505 as u64);
    let mut v517: u64 = v516 >> 40 as u64;
    let mut v518: u32 = v517 as u32;
    let mut v519: u32 = v518.wrapping_mul(4294958528u32);
    let mut v520: u32 = v519.wrapping_add(v514);
    let mut v521: u64 = v520 as u64;
    let mut v522: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v523: u32 = v522 as u32;
    let mut v524: u32 = (v523 as u64 >> 8 as u64)
        as u32;
    let mut v525: u32 = v524 & 255u32;
    let mut v526: u32 = v525 ^ 67u32;
    let mut v527: u32 = (v523 as u64 >> 7 as u64)
        as u32;
    let mut v528: u32 = v527 & 320u32;
    let mut v529: u64 = v410 << 2 as u64;
    let mut v530: u64 = v269.wrapping_add(v529);
    let mut v531: u64 = prefix_read_sized::<4>(ctx, v530);
    let mut v532: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550192 as u64);
    let mut v533: u64 = prefix_read_sized::<4>(ctx, v532);
    let mut v534: u64 = v533 ^ v531;
    let mut v535: u64 = v507 << 2 as u64;
    let mut v536: u64 = v535.wrapping_add(v269);
    let mut v537: u64 = prefix_read_sized::<4>(ctx, v536);
    let mut v538: u64 = v534 ^ v537;
    let mut v539: u32 = v526.wrapping_sub(v528);
    let mut v540: u32 = v539.wrapping_add(1246749600u32);
    let mut v541: u32 = v540 ^ 37733120u32;
    let mut v542: u32 = v541 << 1 as u64;
    let mut v543: u32 = v542 & 2420125570u32;
    let mut v544: u32 = v541.wrapping_add(1579227073u32);
    let mut v545: u32 = v544.wrapping_sub(v543);
    let mut v546: u64 = v521 << 2 as u64;
    let mut v547: u64 = v546.wrapping_add(v269);
    let mut v548: u64 = prefix_read_sized::<4>(ctx, v547);
    let mut v549: u64 = v538 ^ v548;
    let mut v550: u32 = v545 ^ 374421449u32;
    let mut v551: u32 = v550.wrapping_mul(6419u32);
    let mut v552: u32 = v551 ^ 970931903u32;
    let mut v553: u32 = v550.wrapping_mul(12838u32);
    let mut v554: u32 = v553 & 1941863806u32;
    let mut v555: u32 = v552.wrapping_add(3356958444u32);
    let mut v556: u32 = v555.wrapping_add(v554);
    let mut v557: u64 = v556 as u64;
    let mut v558: u64 = v557
        .wrapping_mul(125400505 as u64);
    let mut v559: u64 = v558 >> 40 as u64;
    let mut v560: u32 = v559 as u32;
    let mut v561: u32 = v560.wrapping_mul(4294958528u32);
    let mut v562: u32 = v561.wrapping_add(v556);
    let mut v563: u64 = v562 as u64;
    let mut v564: u64 = v563 << 2 as u64;
    let mut v565: u64 = v564.wrapping_add(v269);
    let mut v566: u64 = prefix_read_sized::<4>(ctx, v565);
    let mut v567: u64 = v549 ^ v566;
    let mut v568: u64 = v567 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, (*s).v226, v568);
    let mut v570: u32 = v435 ^ 849168024u32;
    let mut v571: u32 = v570.wrapping_mul(6419u32);
    let mut v572: u32 = v571 ^ 4222330731u32;
    let mut v573: u32 = v570.wrapping_mul(12838u32);
    let mut v574: u32 = v573 & 2002210518u32;
    let mut v575: u32 = v574.wrapping_add(90725307u32);
    let mut v576: u32 = v575.wrapping_add(v572);
    let mut v577: u64 = v576 as u64;
    let mut v578: u64 = v577
        .wrapping_mul(125400505 as u64);
    let mut v579: u64 = v578 >> 40 as u64;
    let mut v580: u32 = v579 as u32;
    let mut v581: u32 = v580.wrapping_mul(4294958528u32);
    let mut v582: u32 = v581.wrapping_add(v576);
    let mut v583: u64 = v582 as u64;
    let mut v584: u32 = v422 ^ 1781771354u32;
    let mut v585: u32 = v584.wrapping_mul(6419u32);
    let mut v586: u32 = v585 ^ 2105016254u32;
    let mut v587: u32 = v584.wrapping_mul(12838u32);
    let mut v588: u32 = v587 & 4210032508u32;
    let mut v589: u32 = v586.wrapping_add(2222874093u32);
    let mut v590: u32 = v589.wrapping_add(v588);
    let mut v591: u64 = v590 as u64;
    let mut v592: u64 = v591
        .wrapping_mul(125400505 as u64);
    let mut v593: u64 = v592 >> 40 as u64;
    let mut v594: u32 = v593 as u32;
    let mut v595: u32 = v594.wrapping_mul(4294958528u32);
    let mut v596: u32 = v595.wrapping_add(v590);
    let mut v597: u64 = v596 as u64;
    let mut v598: u64 = v476 << 2 as u64;
    let mut v599: u64 = v269.wrapping_add(v598);
    let mut v600: u64 = prefix_read_sized::<4>(ctx, v599);
    let mut v601: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550216 as u64);
    let mut v602: u64 = prefix_read_sized::<4>(ctx, v601);
    let mut v603: u64 = v602 ^ v600;
    let mut v604: u64 = v583 << 2 as u64;
    let mut v605: u64 = v604.wrapping_add(v269);
    let mut v606: u64 = prefix_read_sized::<4>(ctx, v605);
    let mut v607: u64 = v603 ^ v606;
    (*s).v608 = (*s)
        .v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v609: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v610: u64 = v609
        .wrapping_add(5175 as u64);
    prefix_write_sized::<1>(ctx, v610, 97 as u64);
    let mut v612: u64 = v597 << 2 as u64;
    let mut v613: u64 = v612.wrapping_add(v269);
    let mut v614: u64 = prefix_read_sized::<4>(ctx, v613);
    let mut v615: u64 = v607 ^ v614;
    let mut v616: u64 = prefix_read_sized::<4>(ctx, (*s).v239);
    let mut v617: u32 = v616 as u32;
    let mut v618: u32 = v617 ^ 1184077892u32;
    let mut v619: u32 = v618.wrapping_mul(6419u32);
    let mut v620: u32 = v619 ^ 4227595896u32;
    let mut v621: u32 = v618.wrapping_mul(12838u32);
    let mut v622: u32 = v621 & 4160224496u32;
    let mut v623: u32 = v622.wrapping_add(92046036u32);
    let mut v624: u32 = v623.wrapping_add(v620);
    let mut v625: u64 = v624 as u64;
    let mut v626: u64 = v625
        .wrapping_mul(125400505 as u64);
    let mut v627: u64 = v626 >> 40 as u64;
    let mut v628: u32 = v627 as u32;
    let mut v629: u32 = v628.wrapping_mul(4294958528u32);
    let mut v630: u32 = v629.wrapping_add(v624);
    let mut v631: u64 = v630 as u64;
    let mut v632: u64 = v631 << 2 as u64;
    let mut v633: u64 = v632.wrapping_add(v269);
    let mut v634: u64 = prefix_read_sized::<4>(ctx, v633);
    let mut v635: u64 = v615 ^ v634;
    let mut v636: u64 = prefix_read_sized::<4>(ctx, (*s).v289);
    let mut v637: u64 = v636 & (4294967295 as u64);
    let mut v638: u64 = v637 >> 24 as u64;
    let mut v639: u32 = v638 as u32;
    let mut v640: u32 = v639 ^ 4160224193u32;
    let mut v641: u64 = v637 >> 23 as u64;
    let mut v642: u32 = v641 as u32;
    let mut v643: u32 = v642 & 32u32;
    let mut v644: u32 = v643.wrapping_add(v640);
    let mut v645: u32 = v642 & 428u32;
    let mut v646: u32 = v645 ^ 44u32;
    let mut v647: u32 = v644.wrapping_add(v646);
    let mut v648: u32 = v647 << 1 as u64;
    let mut v649: u32 = v648.wrapping_add(269486132u32);
    let mut v650: u32 = v649 & 3700215790u32;
    let mut v651: u32 = v647.wrapping_add(1984850961u32);
    let mut v652: u32 = v651.wrapping_sub(v650);
    let mut v653: u32 = v652 ^ 1850107879u32;
    let mut v654: u32 = v653.wrapping_mul(6419u32);
    let mut v655: u32 = v654 ^ 3682265597u32;
    let mut v656: u32 = v653.wrapping_mul(12838u32);
    let mut v657: u32 = v656 & 3069563898u32;
    let mut v658: u32 = v657.wrapping_add(632433705u32);
    let mut v659: u32 = v658.wrapping_add(v655);
    let mut v660: u64 = v659 as u64;
    let mut v661: u64 = v660
        .wrapping_mul(125400505 as u64);
    let mut v662: u64 = v661 >> 40 as u64;
    let mut v663: u32 = v662 as u32;
    let mut v664: u32 = v663.wrapping_mul(4294958528u32);
    let mut v665: u32 = v664.wrapping_add(v659);
    let mut v666: u64 = v665 as u64;
    let mut v667: u32 = v636 as u32;
    let mut v668: u32 = (v667 as u64 >> 8 as u64)
        as u32;
    let mut v669: u32 = v668 & 255u32;
    let mut v670: u32 = v667 & 255u32;
    let mut v671: u64 = v609
        .wrapping_add(5653 as u64);
    prefix_write_sized::<1>(ctx, v671, 154 as u64);
    let mut v673: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v674: u64 = v666 << 2 as u64;
    let mut v675: u64 = v674.wrapping_add(v673);
    let mut v676: u64 = prefix_read_sized::<4>(ctx, v675);
    (*s).v677 = (*s)
        .v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v678: u64 = prefix_read_sized::<8>(ctx, (*s).v677);
    let mut v679: u64 = v678
        .wrapping_add(5462 as u64);
    prefix_write_sized::<1>(ctx, v679, 37 as u64);
    let mut v681: u64 = v609
        .wrapping_add(1056 as u64);
    prefix_write_sized::<1>(ctx, v681, 213 as u64);
    let mut v683: u32 = v635 as u32;
    let mut v684: u32 = (v683 as u64 >> 16 as u64)
        as u32;
    let mut v685: u32 = v684 & 255u32;
    let mut v686: u32 = v685 ^ 155u32;
    let mut v687: u32 = v686 << 1 as u64;
    let mut v688: u32 = v687 & 232u32;
    let mut v689: u32 = v686.wrapping_add(48216692u32);
    let mut v690: u32 = v689.wrapping_sub(v688);
    let mut v691: u32 = v690 ^ 1642012661u32;
    let mut v692: u32 = v691 << 1 as u64;
    let mut v693: u32 = v692 & 1073745140u32;
    let mut v694: u32 = v691.wrapping_add(1017054842u32);
    let mut v695: u32 = v694.wrapping_sub(v693);
    let mut v696: u32 = v695 ^ 1604297482u32;
    let mut v697: u32 = v696.wrapping_mul(6419u32);
    let mut v698: u32 = v697 ^ 3590322143u32;
    let mut v699: u32 = v696.wrapping_mul(12838u32);
    let mut v700: u32 = v699 & 738193342u32;
    let mut v701: u32 = v698.wrapping_add(722733895u32);
    let mut v702: u32 = v701.wrapping_add(v700);
    let mut v703: u64 = v702 as u64;
    let mut v704: u64 = v703
        .wrapping_mul(125400505 as u64);
    let mut v705: u64 = v704 >> 40 as u64;
    let mut v706: u32 = v705 as u32;
    let mut v707: u32 = v706.wrapping_mul(4294958528u32);
    let mut v708: u32 = v707.wrapping_add(v702);
    let mut v709: u64 = v708 as u64;
    let mut v710: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550320 as u64);
    let mut v711: u64 = prefix_read_sized::<4>(ctx, v710);
    let mut v712: u64 = v711 ^ v676;
    let mut v713: u64 = v709 << 2 as u64;
    let mut v714: u64 = v713.wrapping_add(v673);
    let mut v715: u64 = prefix_read_sized::<4>(ctx, v714);
    let mut v716: u64 = v712 ^ v715;
    let mut v717: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v718: u32 = v717 as u32;
    let mut v719: u32 = (v718 as u64 >> 8 as u64)
        as u32;
    let mut v720: u32 = v719 & 255u32;
    let mut v721: u32 = v720 ^ 251u32;
    let mut v722: u32 = v721 << 1 as u64;
    let mut v723: u32 = v722 & 96u32;
    let mut v724: u32 = v721.wrapping_add(11058736u32);
    let mut v725: u32 = v724.wrapping_sub(v723);
    let mut v726: u32 = v725 ^ 539012664u32;
    let mut v727: u32 = v726 << 1 as u64;
    let mut v728: u32 = v727 & 1058184u32;
    let mut v729: u32 = v726.wrapping_add(2675396u32);
    let mut v730: u32 = v729.wrapping_sub(v728);
    let mut v731: u32 = (v667 as u64 >> 16 as u64)
        as u32;
    let mut v732: u32 = v731 & 255u32;
    let mut v733: u32 = v732 ^ 236u32;
    let mut v734: u32 = v733 << 1 as u64;
    let mut v735: u32 = v734 & 234u32;
    let mut v736: u32 = v733.wrapping_add(1916666229u32);
    let mut v737: u32 = v736.wrapping_sub(v735);
    let mut v738: u32 = v737 ^ 977175668u32;
    let mut v739: u32 = v738 << 1 as u64;
    let mut v740: u32 = v739 & 92456u32;
    let mut v741: u32 = v738.wrapping_add(15774868u32);
    let mut v742: u32 = v741.wrapping_sub(v740);
    let mut v743: u32 = v480 as u32;
    let mut v744: u32 = v743 & 255u32;
    let mut v745: u32 = v744 ^ 85u32;
    let mut v746: u32 = v745 << 1 as u64;
    let mut v747: u32 = v746 & 48u32;
    let mut v748: u32 = v745.wrapping_add(3354759960u32);
    let mut v749: u32 = v748.wrapping_sub(v747);
    let mut v750: u32 = v749 ^ 66171816u32;
    let mut v751: u32 = v750 << 1 as u64;
    let mut v752: u32 = v751 & 134750786u32;
    let mut v753: u32 = v750.wrapping_add(471748897u32);
    let mut v754: u32 = v753.wrapping_sub(v752);
    let mut v755: u32 = (v683 as u64 >> 8 as u64)
        as u32;
    let mut v756: u32 = v755 & 255u32;
    let mut v757: u32 = v756 ^ 71u32;
    let mut v758: u32 = v757 << 1 as u64;
    let mut v759: u32 = v758 & 492u32;
    let mut v760: u32 = v757.wrapping_add(3838502902u32);
    let mut v761: u32 = v760.wrapping_sub(v759);
    let mut v762: u32 = v761 ^ 1892345844u32;
    let mut v763: u32 = v762 << 1 as u64;
    let mut v764: u32 = v763 & 13654u32;
    let mut v765: u32 = v762.wrapping_add(3903969963u32);
    let mut v766: u32 = v765.wrapping_sub(v764);
    let mut v767: u64 = v481 >> 24 as u64;
    let mut v768: u32 = v767 as u32;
    let mut v769: u32 = (v743 as u64 >> 23 as u64)
        as u32;
    let mut v770: u32 = v769 & 4u32;
    let mut v771: u32 = v768 ^ 3086u32;
    let mut v772: u32 = v771.wrapping_add(v770);
    let mut v773: u32 = v772 ^ 4294949149u32;
    let mut v774: u32 = v772 << 1 as u64;
    let mut v775: u32 = v774 & 4666u32;
    let mut v776: u32 = v775.wrapping_add(v773);
    let mut v777: u32 = v754 ^ 3625611616u32;
    let mut v778: u32 = v777.wrapping_mul(6419u32);
    let mut v779: u32 = v778 ^ 1474525055u32;
    let mut v780: u32 = v777.wrapping_mul(12838u32);
    let mut v781: u32 = v780 & 801566462u32;
    let mut v782: u32 = v779.wrapping_add(2845116877u32);
    let mut v783: u32 = v782.wrapping_add(v781);
    let mut v784: u64 = v783 as u64;
    let mut v785: u64 = v784
        .wrapping_mul(125400505 as u64);
    let mut v786: u64 = v785 >> 40 as u64;
    let mut v787: u32 = v786 as u32;
    let mut v788: u32 = v787.wrapping_mul(4294958528u32);
    let mut v789: u32 = v788.wrapping_add(v783);
    let mut v790: u64 = v789 as u64;
    let mut v791: u32 = v776.wrapping_mul(6419u32);
    let mut v792: u32 = v791.wrapping_add(116485593u32);
    let mut v793: u64 = v792 as u64;
    let mut v794: u64 = v793
        .wrapping_mul(125400505 as u64);
    let mut v795: u64 = v794 >> 40 as u64;
    let mut v796: u32 = v795 as u32;
    let mut v797: u32 = v796.wrapping_mul(4294958528u32);
    let mut v798: u32 = v797.wrapping_add(v792);
    let mut v799: u64 = v798 as u64;
    let mut v800: u32 = v742 ^ 1223700756u32;
    let mut v801: u32 = v800.wrapping_mul(6419u32);
    let mut v802: u32 = v801 ^ 2079060991u32;
    let mut v803: u32 = v800.wrapping_mul(12838u32);
    let mut v804: u32 = v803 & 2010638334u32;
    let mut v805: u32 = v802.wrapping_add(2233995047u32);
    let mut v806: u32 = v805.wrapping_add(v804);
    let mut v807: u64 = v806 as u64;
    let mut v808: u64 = v807
        .wrapping_mul(125400505 as u64);
    let mut v809: u64 = v808 >> 40 as u64;
    let mut v810: u32 = v809 as u32;
    let mut v811: u32 = v810.wrapping_mul(4294958528u32);
    let mut v812: u32 = v811.wrapping_add(v806);
    let mut v813: u64 = v812 as u64;
    let mut v814: u32 = v730 ^ 547406470u32;
    let mut v815: u32 = v814.wrapping_mul(6419u32);
    let mut v816: u32 = v815 ^ 1337849531u32;
    let mut v817: u32 = v814.wrapping_mul(12838u32);
    let mut v818: u32 = v817 & 528215414u32;
    let mut v819: u32 = v818.wrapping_add(2990040816u32);
    let mut v820: u32 = v819.wrapping_add(v816);
    let mut v821: u64 = v820 as u64;
    let mut v822: u64 = v821
        .wrapping_mul(125400505 as u64);
    let mut v823: u64 = v822 >> 40 as u64;
    let mut v824: u32 = v823 as u32;
    let mut v825: u32 = v824.wrapping_mul(4294958528u32);
    let mut v826: u32 = v825.wrapping_add(v820);
    let mut v827: u64 = v826 as u64;
    let mut v828: u32 = v766 ^ 2092030591u32;
    let mut v829: u32 = v828.wrapping_mul(6419u32);
    let mut v830: u32 = v829 ^ 4289380350u32;
    let mut v831: u32 = v828.wrapping_mul(12838u32);
    let mut v832: u32 = v831 & 2136309756u32;
    let mut v833: u32 = v830.wrapping_add(38509997u32);
    let mut v834: u32 = v833.wrapping_add(v832);
    let mut v835: u64 = v834 as u64;
    let mut v836: u64 = v835
        .wrapping_mul(125400505 as u64);
    let mut v837: u64 = v836 >> 40 as u64;
    let mut v838: u32 = v837 as u32;
    let mut v839: u32 = v838.wrapping_mul(4294958528u32);
    let mut v840: u32 = v839.wrapping_add(v834);
    let mut v841: u64 = v840 as u64;
    let mut v842: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v843: u64 = v827 << 2 as u64;
    let mut v844: u64 = v843.wrapping_add(v842);
    let mut v845: u64 = prefix_read_sized::<4>(ctx, v844);
    let mut v846: u64 = v716 ^ v845;
    let mut v847: u64 = v790 << 2 as u64;
    let mut v848: u64 = v842.wrapping_add(v847);
    let mut v849: u64 = prefix_read_sized::<4>(ctx, v848);
    let mut v850: u64 = v846 ^ v849;
    let mut v851: u64 = v850 & (4294967295 as u64);
    let mut v852: u64 = v799 << 2 as u64;
    let mut v853: u64 = v842.wrapping_add(v852);
    let mut v854: u64 = prefix_read_sized::<4>(ctx, v853);
    let mut v855: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550464 as u64);
    let mut v856: u64 = prefix_read_sized::<4>(ctx, v855);
    let mut v857: u64 = v856 ^ v854;
    let mut v858: u64 = v813 << 2 as u64;
    let mut v859: u64 = v858.wrapping_add(v842);
    let mut v860: u64 = prefix_read_sized::<4>(ctx, v859);
    let mut v861: u64 = v857 ^ v860;
    let mut v862: u64 = v841 << 2 as u64;
    let mut v863: u64 = v862.wrapping_add(v842);
    let mut v864: u64 = prefix_read_sized::<4>(ctx, v863);
    let mut v865: u64 = v861 ^ v864;
    let mut v866: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    let mut v867: u32 = v866 as u32;
    let mut v868: u32 = v867 & 255u32;
    let mut v869: u32 = v868 ^ 137u32;
    let mut v870: u32 = v869 << 1 as u64;
    let mut v871: u32 = v870 & 252u32;
    let mut v872: u32 = v869.wrapping_add(75686270u32);
    let mut v873: u32 = v872.wrapping_sub(v871);
    let mut v874: u32 = v873 ^ 90218u32;
    let mut v875: u32 = v874 << 1 as u64;
    let mut v876: u32 = v875 & 151288712u32;
    let mut v877: u32 = v874.wrapping_add(1036418500u32);
    let mut v878: u32 = v877.wrapping_sub(v876);
    let mut v879: u32 = v878 ^ 960887820u32;
    let mut v880: u32 = v879.wrapping_mul(6419u32);
    let mut v881: u32 = v880 ^ 4289424319u32;
    let mut v882: u32 = v879.wrapping_mul(12838u32);
    let mut v883: u32 = v882 & 4283881342u32;
    let mut v884: u32 = v881.wrapping_add(30217613u32);
    let mut v885: u32 = v884.wrapping_add(v883);
    let mut v886: u64 = v885 as u64;
    let mut v887: u64 = v886
        .wrapping_mul(125400505 as u64);
    let mut v888: u64 = v887 >> 40 as u64;
    let mut v889: u32 = v888 as u32;
    let mut v890: u32 = v889.wrapping_mul(4294958528u32);
    let mut v891: u32 = v890.wrapping_add(v885);
    let mut v892: u64 = v891 as u64;
    let mut v893: u32 = (v743 as u64 >> 16 as u64)
        as u32;
    let mut v894: u32 = v893 & 255u32;
    let mut v895: u32 = v894 ^ 88u32;
    let mut v896: u32 = v895 << 1 as u64;
    let mut v897: u32 = v896 & 308u32;
    let mut v898: u32 = v895.wrapping_add(18435738u32);
    let mut v899: u32 = v898.wrapping_sub(v897);
    let mut v900: u32 = v899 ^ 45182137u32;
    let mut v901: u32 = v900 << 1 as u64;
    let mut v902: u32 = v901 & 1048690u32;
    let mut v903: u32 = v900.wrapping_add(1884243001u32);
    let mut v904: u32 = v903.wrapping_sub(v902);
    let mut v905: u32 = v669 ^ 157u32;
    let mut v906: u32 = v905 << 1 as u64;
    let mut v907: u32 = v906 & 316u32;
    let mut v908: u32 = v905.wrapping_add(54453662u32);
    let mut v909: u32 = v908.wrapping_sub(v907);
    let mut v910: u32 = v909 ^ 3467198u32;
    let mut v911: u32 = v910 << 1 as u64;
    let mut v912: u32 = v911 & 33819434u32;
    let mut v913: u32 = v910.wrapping_add(90367381u32);
    let mut v914: u32 = v913.wrapping_sub(v912);
    let mut v915: u64 = prefix_read_sized::<8>(ctx, (*s).v151);
    let mut v916: u64 = v915
        .wrapping_add(2572 as u64);
    prefix_write_sized::<1>(ctx, v916, 209 as u64);
    let mut v918: u64 = v892 << 2 as u64;
    let mut v919: u64 = v918.wrapping_add(v842);
    let mut v920: u64 = prefix_read_sized::<4>(ctx, v919);
    let mut v921: u64 = v865 ^ v920;
    let mut v922: u64 = v921 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, (*s).v226, v922);
    let mut v924: u64 = v866 >> 24 as u64;
    let mut v925: u64 = v924 & (255 as u64);
    let mut v926: u64 = v925 ^ (66 as u64);
    let mut v927: u64 = v926
        .wrapping_mul(6419 as u64);
    let mut v928: u64 = v927 ^ (1610529999 as u64);
    let mut v929: u64 = v926
        .wrapping_mul(12838 as u64);
    let mut v930: u64 = v929 & (4028830 as u64);
    let mut v931: u64 = v930.wrapping_add(v928);
    let mut v932: u32 = v931 as u32;
    let mut v933: u32 = v932.wrapping_add(2704169303u32);
    let mut v934: u64 = v933 as u64;
    let mut v935: u64 = v934
        .wrapping_mul(125400505 as u64);
    let mut v936: u64 = v935 >> 40 as u64;
    let mut v937: u32 = v936 as u32;
    let mut v938: u32 = v937.wrapping_mul(4294958528u32);
    let mut v939: u32 = v938.wrapping_add(v933);
    let mut v940: u64 = v939 as u64;
    let mut v941: u32 = v914 ^ 107538201u32;
    let mut v942: u32 = v941.wrapping_mul(6419u32);
    let mut v943: u32 = v942 ^ 2147153402u32;
    let mut v944: u32 = v941.wrapping_mul(12838u32);
    let mut v945: u32 = v944 & 2146823156u32;
    let mut v946: u32 = v945.wrapping_add(2180736945u32);
    let mut v947: u32 = v946.wrapping_add(v943);
    let mut v948: u64 = v947 as u64;
    let mut v949: u64 = v948
        .wrapping_mul(125400505 as u64);
    let mut v950: u64 = v949 >> 40 as u64;
    let mut v951: u32 = v950 as u32;
    let mut v952: u32 = v951.wrapping_mul(4294958528u32);
    let mut v953: u32 = v952.wrapping_add(v947);
    let mut v954: u64 = v953 as u64;
    let mut v955: u32 = v904 ^ 1944544817u32;
    let mut v956: u32 = v955.wrapping_mul(6419u32);
    let mut v957: u32 = v956 ^ 3086450617u32;
    let mut v958: u32 = v955.wrapping_mul(12838u32);
    let mut v959: u32 = v958 & 1877933938u32;
    let mut v960: u32 = v959.wrapping_add(1226605421u32);
    let mut v961: u32 = v960.wrapping_add(v957);
    let mut v962: u64 = v961 as u64;
    let mut v963: u64 = v962
        .wrapping_mul(125400505 as u64);
    let mut v964: u64 = v963 >> 40 as u64;
    let mut v965: u32 = v964 as u32;
    let mut v966: u32 = v965.wrapping_mul(4294958528u32);
    let mut v967: u32 = v966.wrapping_add(v961);
    let mut v968: u64 = v967 as u64;
    let mut v969: u32 = (v867 as u64 >> 16 as u64)
        as u32;
    let mut v970: u32 = v969 & 255u32;
    let mut v971: u32 = v970 ^ 173u32;
    let mut v972: u32 = v971 << 1 as u64;
    let mut v973: u32 = v972 & 114u32;
    let mut v974: u32 = v971.wrapping_add(142001721u32);
    let mut v975: u32 = v974.wrapping_sub(v973);
    let mut v976: u32 = v975 ^ 813346579u32;
    let mut v977: u32 = v976 << 1 as u64;
    let mut v978: u32 = v977 & 541104u32;
    let mut v979: u32 = v976.wrapping_add(1179070680u32);
    let mut v980: u32 = v979.wrapping_sub(v978);
    let mut v981: u32 = v683 & 255u32;
    let mut v982: u64 = v954 << 2 as u64;
    let mut v983: u64 = v982.wrapping_add(v842);
    let mut v984: u64 = prefix_read_sized::<4>(ctx, v983);
    let mut v985: u64 = v940 << 2 as u64;
    let mut v986: u64 = v985.wrapping_add(v842);
    let mut v987: u64 = prefix_read_sized::<4>(ctx, v986);
    let mut v988: u64 = v968 << 2 as u64;
    let mut v989: u64 = v842.wrapping_add(v988);
    let mut v990: u64 = prefix_read_sized::<4>(ctx, v989);
    let mut v991: u64 = v990 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, (*s).v142, v991);
    let mut v993: u32 = v981 ^ 174u32;
    let mut v994: u32 = v993 << 1 as u64;
    let mut v995: u32 = v994 & 386u32;
    let mut v996: u32 = v993.wrapping_add(3958687937u32);
    let mut v997: u32 = v996.wrapping_sub(v995);
    let mut v998: u32 = v997 ^ 1843711140u32;
    let mut v999: u32 = v998 << 1 as u64;
    let mut v1000: u32 = v999 & 136319480u32;
    let mut v1001: u32 = v998.wrapping_add(3036629244u32);
    let mut v1002: u32 = v1001.wrapping_sub(v1000);
    let mut v1003: u64 = v635 >> 24 as u64;
    let mut v1004: u64 = v1003 & (255 as u64);
    let mut v1005: u64 = v1004 ^ (10 as u64);
    let mut v1006: u64 = v1005
        .wrapping_mul(6419 as u64);
    let mut v1007: u64 = v1006 ^ (1543372543 as u64);
    let mut v1008: u64 = v1005
        .wrapping_mul(12838 as u64);
    let mut v1009: u64 = v1008 & (3931646 as u64);
    let mut v1010: u64 = v1009.wrapping_add(v1007);
    let mut v1011: u32 = v1010 as u32;
    let mut v1012: u32 = v1011.wrapping_add(2771326759u32);
    let mut v1013: u64 = v1012 as u64;
    let mut v1014: u64 = v1013
        .wrapping_mul(125400505 as u64);
    let mut v1015: u64 = v1014 >> 40 as u64;
    let mut v1016: u32 = v1015 as u32;
    let mut v1017: u32 = v1016.wrapping_mul(4294958528u32);
    let mut v1018: u32 = v1017.wrapping_add(v1012);
    let mut v1019: u64 = v1018 as u64;
    let mut v1020: u32 = v980 ^ 2118867400u32;
    let mut v1021: u32 = v1020.wrapping_mul(6419u32);
    let mut v1022: u32 = v1021 ^ 4168089385u32;
    let mut v1023: u32 = v1020.wrapping_mul(12838u32);
    let mut v1024: u32 = v1023 & 1893727826u32;
    let mut v1025: u32 = v1022.wrapping_add(144966653u32);
    let mut v1026: u32 = v1025.wrapping_add(v1024);
    let mut v1027: u64 = v1026 as u64;
    let mut v1028: u64 = v1027
        .wrapping_mul(125400505 as u64);
    let mut v1029: u64 = v1028 >> 40 as u64;
    let mut v1030: u32 = v1029 as u32;
    let mut v1031: u32 = v1030.wrapping_mul(4294958528u32);
    let mut v1032: u32 = v1031.wrapping_add(v1026);
    let mut v1033: u64 = v1032 as u64;
    let mut v1034: u32 = v1002 ^ 854543478u32;
    let mut v1035: u32 = v1034.wrapping_mul(6419u32);
    let mut v1036: u32 = v1035 ^ 2121980927u32;
    let mut v1037: u32 = v1034.wrapping_mul(12838u32);
    let mut v1038: u32 = v1037 & 2096478206u32;
    let mut v1039: u32 = v1036.wrapping_add(2197661005u32);
    let mut v1040: u32 = v1039.wrapping_add(v1038);
    let mut v1041: u64 = v1040 as u64;
    let mut v1042: u64 = v1041
        .wrapping_mul(125400505 as u64);
    let mut v1043: u64 = v1042 >> 40 as u64;
    let mut v1044: u32 = v1043 as u32;
    let mut v1045: u32 = v1044.wrapping_mul(4294958528u32);
    let mut v1046: u32 = v1045.wrapping_add(v1040);
    let mut v1047: u64 = v1046 as u64;
    let mut v1048: u32 = v670 ^ 10u32;
    let mut v1049: u32 = v1048 << 1 as u64;
    let mut v1050: u32 = v1049 & 280u32;
    let mut v1051: u32 = v1048.wrapping_add(109899404u32);
    let mut v1052: u32 = v1051.wrapping_sub(v1050);
    let mut v1053: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v1054: u64 = v1053
        .wrapping_add(3218 as u64);
    prefix_write_sized::<1>(ctx, v1054, 10 as u64);
    let mut v1056: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v1057: u64 = v1047 << 2 as u64;
    let mut v1058: u64 = v1056.wrapping_add(v1057);
    let mut v1059: u64 = prefix_read_sized::<4>(ctx, v1058);
    let mut v1060: u64 = v1059 ^ v984;
    let mut v1061: u32 = v1060 as u32;
    let mut v1062: u32 = v1052 ^ 9022252u32;
    let mut v1063: u32 = v1062 << 1 as u64;
    let mut v1064: u32 = v1063 & 134873700u32;
    let mut v1065: u32 = v1062.wrapping_add(623229234u32);
    let mut v1066: u32 = v1065.wrapping_sub(v1064);
    prefix_write_sized::<4>(ctx, (*s).v289, v851);
    let mut v1068: u64 = v850 >> 8 as u64;
    let mut v1069: u64 = v1068 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v239, v1069);
    let mut v1071: u32 = v850 as u32;
    let mut v1072: u32 = v1071 << 12 as u64;
    let mut v1073: u32 = v1072 ^ 2521874432u32;
    let mut v1074: u32 = v1073 << 1 as u64;
    let mut v1075: u32 = v1074 & 630784u32;
    let mut v1076: u32 = v1073.wrapping_add(842837u32);
    let mut v1077: u32 = v1076.wrapping_sub(v1075);
    let mut v1078: u64 = v1077 as u64;
    (*s).v1079 = (*s)
        .v8
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, (*s).v1079, v1078);
    let mut v1081: u64 = v1019 << 2 as u64;
    let mut v1082: u64 = v1056.wrapping_add(v1081);
    let mut v1083: u64 = prefix_read_sized::<4>(ctx, v1082);
    let mut v1084: u64 = v1053
        .wrapping_add(2414 as u64);
    prefix_write_sized::<1>(ctx, v1084, 119 as u64);
    let mut v1086: u64 = v481 >> 8 as u64;
    let mut v1087: u32 = v1086 as u32;
    let mut v1088: u32 = v1087 & 255u32;
    let mut v1089: u32 = v1088 ^ 210u32;
    let mut v1090: u32 = v1089 << 1 as u64;
    let mut v1091: u32 = v1090 & 394u32;
    let mut v1092: u32 = v1089.wrapping_add(4201157u32);
    let mut v1093: u32 = v1092.wrapping_sub(v1091);
    let mut v1094: u32 = v1093 ^ 2108039u32;
    let mut v1095: u32 = v1094 << 1 as u64;
    let mut v1096: u32 = v1095 & 12591742u32;
    let mut v1097: u32 = v1094.wrapping_add(1801622847u32);
    let mut v1098: u32 = v1097.wrapping_sub(v1096);
    let mut v1099: u32 = (v743 as u64 >> 6 as u64)
        as u32;
    let mut v1100: u32 = v1099 & 20u32;
    let mut v1101: u32 = v1100.wrapping_add(5u32);
    let mut v1102: u32 = v1087 << 1 as u64;
    let mut v1103: u32 = v1101.wrapping_sub(v1102);
    let mut v1104: u32 = v1103 & 18u32;
    let mut v1105: u32 = v1098 ^ 1795338678u32;
    let mut v1106: u32 = v1105.wrapping_add(v1104);
    let mut v1107: u32 = v1106 ^ 2415787889u32;
    let mut v1108: u32 = v1106 << 1 as u64;
    let mut v1109: u32 = v1108 & 536608482u32;
    let mut v1110: u32 = v1109.wrapping_add(v1107);
    let mut v1111: u32 = v1066 ^ 589364273u32;
    let mut v1112: u32 = v1111.wrapping_mul(6419u32);
    let mut v1113: u32 = v1112 ^ 2141171551u32;
    let mut v1114: u32 = v1111.wrapping_mul(12838u32);
    let mut v1115: u32 = v1114 & 2134859454u32;
    let mut v1116: u32 = v1113.wrapping_add(2178470381u32);
    let mut v1117: u32 = v1116.wrapping_add(v1115);
    let mut v1118: u64 = v1117 as u64;
    let mut v1119: u64 = v1118
        .wrapping_mul(125400505 as u64);
    let mut v1120: u64 = v1119 >> 40 as u64;
    let mut v1121: u32 = v1120 as u32;
    let mut v1122: u32 = v1121.wrapping_mul(4294958528u32);
    let mut v1123: u32 = v1122.wrapping_add(v1117);
    let mut v1124: u64 = v1123 as u64;
    let mut v1125: u32 = v1110.wrapping_mul(6419u32);
    let mut v1126: u32 = v1125.wrapping_add(2184446365u32);
    let mut v1127: u64 = v1126 as u64;
    let mut v1128: u64 = v1127
        .wrapping_mul(125400505 as u64);
    let mut v1129: u64 = v1128 >> 40 as u64;
    let mut v1130: u32 = v1129 as u32;
    let mut v1131: u32 = v1130.wrapping_mul(4294958528u32);
    let mut v1132: u32 = v1131.wrapping_add(v1126);
    let mut v1133: u64 = v1132 as u64;
    let mut v1134: u64 = (*s)
        .v8
        .wrapping_add(18446744073709549856 as u64);
    let mut v1135: u64 = prefix_read_sized::<4>(ctx, v1134);
    let mut v1136: u64 = v1135 ^ v1083;
    let mut v1137: u64 = v1033 << 2 as u64;
    let mut v1138: u64 = v1137.wrapping_add(v1056);
    let mut v1139: u64 = prefix_read_sized::<4>(ctx, v1138);
    let mut v1140: u64 = v1136 ^ v1139;
    let mut v1141: u64 = v1133 << 2 as u64;
    let mut v1142: u64 = v1056.wrapping_add(v1141);
    let mut v1143: u64 = prefix_read_sized::<4>(ctx, v1142);
    let mut v1144: u64 = v1140 ^ v1143;
    let mut v1145: u64 = v1124 << 2 as u64;
    let mut v1146: u64 = v1056.wrapping_add(v1145);
    let mut v1147: u64 = prefix_read_sized::<4>(ctx, v1146);
    let mut v1148: u64 = v1144 ^ v1147;
    let mut v1149: u32 = v1148 as u32;
    let mut v1150: u64 = v1148 & (4294967295 as u64);
    let mut v1151: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550568 as u64);
    let mut v1152: u64 = prefix_read_sized::<4>(ctx, v1151);
    let mut v1153: u64 = v1152 ^ v987;
    let mut v1154: u32 = v1153 as u32;
    let mut v1155: u64 = prefix_read_sized::<4>(ctx, (*s).v142);
    let mut v1156: u32 = v1155 as u32;
    let mut v1157: u32 = v1156 ^ 1307565876u32;
    let mut v1158: u32 = v1154 ^ 1644177338u32;
    let mut v1159: u32 = v1157 & v1158;
    let mut v1160: u32 = v1159 << 1 as u64;
    let mut v1161: u32 = v1160 & 1856840348u32;
    let mut v1162: u32 = v1159.wrapping_sub(v1161);
    let mut v1163: u32 = v1158.wrapping_add(v1157);
    let mut v1164: u32 = v1163 ^ 3959275125u32;
    let mut v1165: u32 = v1163 << 1 as u64;
    let mut v1166: u32 = v1165 & 3623582954u32;
    let mut v1167: u32 = v1166.wrapping_add(v1164);
    let mut v1168: u32 = v1162 << 1 as u64;
    let mut v1169: u32 = v1168.wrapping_add(1856840348u32);
    let mut v1170: u32 = v1169 ^ 2438126946u32;
    let mut v1171: u32 = v1170.wrapping_add(2u32);
    let mut v1172: u32 = v1171 ^ 3413233645u32;
    let mut v1173: u32 = v1167.wrapping_add(v1172);
    let mut v1174: u32 = v1171 << 1 as u64;
    let mut v1175: u32 = v1174 & 2531499992u32;
    let mut v1176: u32 = v1173.wrapping_add(v1175);
    let mut v1177: u32 = v1176 << 1 as u64;
    let mut v1178: u32 = v1177.wrapping_add(2434851644u32);
    let mut v1179: u32 = v1178 & 4013951604u32;
    let mut v1180: u32 = v1176.wrapping_add(3224401624u32);
    let mut v1181: u32 = v1180.wrapping_sub(v1179);
    (*s).v1182 = v1181 ^ v1061;
    (*s).v1183 = (*s)
        .v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v1184: u64 = prefix_read_sized::<8>(ctx, (*s).v1183);
    let mut v1185: u64 = v1184
        .wrapping_add(941 as u64);
    prefix_write_sized::<1>(ctx, v1185, 215 as u64);
    let mut v1187: u64 = prefix_read_sized::<8>(ctx, (*s).v608);
    let mut v1188: u64 = v1187
        .wrapping_add(3347 as u64);
    prefix_write_sized::<1>(ctx, v1188, 181 as u64);
    let mut v1190: u64 = v1187
        .wrapping_add(1041 as u64);
    prefix_write_sized::<1>(ctx, v1190, 25 as u64);
    let mut v1192: u64 = v1150 >> 16 as u64;
    let mut v1193: u32 = v1192 as u32;
    let mut v1194: u32 = v1193 & 255u32;
    let mut v1195: u32 = v1194 ^ 243u32;
    let mut v1196: u32 = v1195 << 1 as u64;
    let mut v1197: u32 = v1196 & 224u32;
    let mut v1198: u32 = v1195.wrapping_add(2558137200u32);
    let mut v1199: u32 = v1198.wrapping_sub(v1197);
    let mut v1200: u32 = v1199 ^ 1012933488u32;
    let mut v1201: u32 = v1200 << 1 as u64;
    let mut v1202: u32 = v1201 & 1075070888u32;
    let mut v1203: u32 = v1200.wrapping_add(2875974612u32);
    let mut v1204: u32 = v1203.wrapping_sub(v1202);
    let mut v1205: u64 = v851 >> 24 as u64;
    let mut v1206: u32 = v1205 as u32;
    let mut v1207: u32 = v1206 ^ 82u32;
    let mut v1208: u32 = v1207.wrapping_mul(6419u32);
    let mut v1209: u32 = v1208 ^ 4226805713u32;
    let mut v1210: u32 = v1207.wrapping_mul(12838u32);
    let mut v1211: u32 = v1210 & 2088866u32;
    let mut v1212: u32 = v1211.wrapping_add(87893589u32);
    let mut v1213: u32 = v1212.wrapping_add(v1209);
    let mut v1214: u64 = v1213 as u64;
    let mut v1215: u64 = v1214
        .wrapping_mul(125400505 as u64);
    let mut v1216: u64 = v1215 >> 40 as u64;
    let mut v1217: u32 = v1216 as u32;
    let mut v1218: u32 = v1217.wrapping_mul(4294958528u32);
    let mut v1219: u32 = v1218.wrapping_add(v1213);
    let mut v1220: u64 = v1219 as u64;
    let mut v1221: u32 = ((*s).v1182 as u64 >> 8 as u64)
        as u32;
    let mut v1222: u32 = v1221 & 255u32;
    let mut v1223: u32 = v1222 ^ 210u32;
    let mut v1224: u32 = v1223 << 1 as u64;
    let mut v1225: u32 = v1224 & 262u32;
    let mut v1226: u32 = v1223.wrapping_add(529888899u32);
    let mut v1227: u32 = v1226.wrapping_sub(v1225);
    let mut v1228: u32 = v1227 ^ 1796601345u32;
    let mut v1229: u32 = v1228 << 1 as u64;
    let mut v1230: u32 = v1229 & 1208026922u32;
    let mut v1231: u32 = v1228.wrapping_add(790005653u32);
    let mut v1232: u32 = v1231.wrapping_sub(v1230);
    let mut v1233: u64 = v1192 << 1 as u64;
    let mut v1234: u32 = v1233 as u32;
    let mut v1235: u32 = v1234 ^ 4u32;
    let mut v1236: u32 = v1193 << 2 as u64;
    let mut v1237: u32 = v1236 | 2u32;
    let mut v1238: u32 = v1237.wrapping_add(v1235);
    let mut v1239: u32 = v1238 & 4u32;
    let mut v1240: u32 = v1239 ^ 4277861310u32;
    let mut v1241: u32 = v1239 << 1 as u64;
    let mut v1242: u32 = v1204 ^ 259119243u32;
    let mut v1243: u32 = v1241 | 17105986u32;
    let mut v1244: u32 = v1243.wrapping_add(v1240);
    let mut v1245: u32 = v1244.wrapping_add(v1242);
    let mut v1246: u32 = v1245 ^ 2101679995u32;
    let mut v1247: u32 = v1245 << 1 as u64;
    let mut v1248: u32 = v1247 & 4203359990u32;
    let mut v1249: u32 = v1248.wrapping_add(v1246);
    let mut v1250: u32 = v1249.wrapping_mul(6419u32);
    let mut v1251: u32 = v1250.wrapping_add(4103356127u32);
    let mut v1252: u64 = v1251 as u64;
    let mut v1253: u64 = v1252
        .wrapping_mul(125400505 as u64);
    let mut v1254: u64 = v1253 >> 40 as u64;
    let mut v1255: u32 = v1254 as u32;
    let mut v1256: u32 = v1255.wrapping_mul(4294958528u32);
    let mut v1257: u32 = v1256.wrapping_add(v1251);
    let mut v1258: u64 = v1257 as u64;
    let mut v1259: u64 = prefix_read_sized::<4>(ctx, (*s).v226);
    (*s).v1260 = v1259 as u32;
    let mut v1261: u32 = ((*s).v1260 as u64
        & (255 as u64)) as u32;
    let mut v1262: u64 = v1259 >> 8 as u64;
    let mut v1263: u64 = v1262 & (255 as u64);
    prefix_write_sized::<8>(ctx, (*s).v142, v1263);
    let mut v1265: u64 = prefix_read_sized::<8>(ctx, (*s).v27);
    let mut v1266: u64 = v1220 << 2 as u64;
    let mut v1267: u64 = v1265.wrapping_add(v1266);
    let mut v1268: u64 = prefix_read_sized::<4>(ctx, v1267);
    let mut v1269: u64 = (*s)
        .v8
        .wrapping_add(18446744073709550088 as u64);
    let mut v1270: u64 = prefix_read_sized::<4>(ctx, v1269);
    let mut v1271: u64 = v1270 ^ v1268;
    let mut v1272: u64 = v1258 << 2 as u64;
    let mut v1273: u64 = v1272.wrapping_add(v1265);
    let mut v1274: u64 = prefix_read_sized::<4>(ctx, v1273);
    let mut v1275: u64 = v1271 ^ v1274;
    let mut v1276: u32 = v1232 ^ 1536559040u32;
    let mut v1277: u32 = v1276.wrapping_mul(6419u32);
    let mut v1278: u32 = v1277 ^ 1610607999u32;
    let mut v1279: u32 = v1276.wrapping_mul(12838u32);
    let mut v1280: u32 = v1279 & 1073732350u32;
    let mut v1281: u32 = v1278.wrapping_add(2717282348u32);
    let mut v1282: u32 = v1281.wrapping_add(v1280);
    let mut v1283: u64 = v1282 as u64;
    let mut v1284: u64 = v1283
        .wrapping_mul(125400505 as u64);
    let mut v1285: u64 = v1284 >> 40 as u64;
    let mut v1286: u32 = v1285 as u32;
    let mut v1287: u32 = v1286.wrapping_mul(4294958528u32);
    let mut v1288: u32 = v1287.wrapping_add(v1282);
    let mut v1289: u64 = v1288 as u64;
    (*s).v1290 = (*s)
        .v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v1291: u64 = prefix_read_sized::<8>(ctx, (*s).v1290);
    let mut v1292: u64 = v1291
        .wrapping_add(4916 as u64);
    prefix_write_sized::<1>(ctx, v1292, 249 as u64);
    let mut v1294: u64 = v1289 << 2 as u64;
    let mut v1295: u64 = v1294.wrapping_add(v1265);
    let mut v1296: u64 = prefix_read_sized::<4>(ctx, v1295);
    (*s).v1297 = v1275 ^ v1296;
    let mut v1298: u32 = v1149 & 1u32;
    let mut v1299: u32 = 254417251u32.wrapping_sub(v1298);
    let mut v1300: u32 = v1299 ^ 121285994u32;
    let mut v1301: u32 = v1300 << 1 as u64;
    let mut v1302: u32 = v1301 & 2121746u32;
    let mut v1303: u32 = v1300.wrapping_add(889139225u32);
    let mut v1304: u32 = v1303.wrapping_sub(v1302);
    let mut v1305: u32 = v1149 & 192u32;
    let mut v1306: u32 = v1305 ^ 192u32;
    let mut v1307: u32 = v1306 << 1 as u64;
    let mut v1308: u32 = v1307 & 256u32;
    let mut v1309: u32 = v1306.wrapping_add(189549757u32);
    let mut v1310: u32 = v1309.wrapping_sub(v1308);
    let mut v1311: u32 = v1310 ^ 589260973u32;
    let mut v1312: u32 = v1311 << 1 as u64;
    let mut v1313: u32 = v1312 & 1084493344u32;
    let mut v1314: u32 = v1311.wrapping_add(895145751u32);
    let mut v1315: u32 = v1314.wrapping_sub(v1313);
    (*s).v1316 = (*s)
        .v8
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<4>(ctx, (*s).v1316, v1150);
    let mut v1318: u32 = v1149 & 62u32;
    let mut v1319: u32 = v1318 ^ 26u32;
    let mut v1320: u32 = v1319 << 1 as u64;
    let mut v1321: u32 = v1320 & 116u32;
    let mut v1322: u32 = v1319.wrapping_add(5893306u32);
    let mut v1323: u32 = v1322.wrapping_sub(v1321);
    let mut v1324: u32 = v1323 ^ 1164970u32;
    let mut v1325: u32 = v1324 << 1 as u64;
    let mut v1326: u32 = v1325 & 9438252u32;
    let mut v1327: u32 = v1324.wrapping_add(180930326u32);
    let mut v1328: u32 = v1327.wrapping_sub(v1326);
    let mut v1329: u32 = v1315 ^ 487191367u32;
    let mut v1330: u32 = v1328 ^ 176221462u32;
    let mut v1331: u32 = v1330 | v1329;
    let mut v1332: u32 = v1331 << 1 as u64;
    let mut v1333: u32 = v1332 & 846968334u32;
    let mut v1334: u32 = v1331.wrapping_add(423484167u32);
    let mut v1335: u32 = v1334.wrapping_sub(v1333);
    let mut v1336: u32 = v1335 ^ 423484167u32;
    let mut v1337: u32 = v1304 ^ 1022329873u32;
    let mut v1338: u32 = v1336 | v1337;
    let mut v1339: u32 = v1338 << 1 as u64;
    let mut v1340: u32 = v1339 & 924287708u32;
    let mut v1341: u32 = v1338.wrapping_add(1535885678u32);
    (*s).v1342 = v1341.wrapping_sub(v1340);
    let mut v1343: u32 = v1261 ^ 251u32;
    let mut v1344: u32 = v1343 << 1 as u64;
    let mut v1345: u32 = v1344 & 198u32;
    let mut v1346: u32 = v1343.wrapping_add(3198877539u32);
    let mut v1347: u32 = v1346.wrapping_sub(v1345);
    let mut v1348: u32 = v1347 ^ 380302949u32;
    let mut v1349: u32 = v1348 << 1 as u64;
    let mut v1350: u32 = v1349 & 268881636u32;
    let mut v1351: u32 = v1348.wrapping_add(2309973874u32);
    let mut v1352: u32 = v1351.wrapping_sub(v1350);
    let mut v1353: u64 = prefix_read_sized::<4>(ctx, (*s).v289);
    let mut v1354: u32 = v1353 as u32;
    let mut v1355: u32 = (v1354 as u64 >> 16 as u64)
        as u32;
    let mut v1356: u32 = v1355 & 255u32;
    let mut v1357: u32 = v1356 ^ 135u32;
    let mut v1358: u32 = v1357 << 1 as u64;
    let mut v1359: u32 = v1358 & 452u32;
    let mut v1360: u32 = v1357.wrapping_add(1110905570u32);
    let mut v1361: u32 = v1360.wrapping_sub(v1359);
    let mut v1362: u32 = v1361 ^ 313989732u32;
    let mut v1363: u32 = v1362 << 1 as u64;
    let mut v1364: u32 = v1363 & 553652788u32;
    let mut v1365: u32 = v1362.wrapping_add(500903194u32);
    (*s).v1366 = v1365.wrapping_sub(v1364);
    let mut v1367: u32 = v1352 ^ 565145130u32;
    let mut v1368: u32 = v1367.wrapping_mul(6419u32);
    let mut v1369: u32 = v1368 ^ 4294638554u32;
    let mut v1370: u32 = v1367.wrapping_mul(12838u32);
    let mut v1371: u32 = v1370 & 4294309812u32;
    let mut v1372: u32 = v1369.wrapping_add(25003378u32);
    let mut v1373: u32 = v1372.wrapping_add(v1371);
    let mut v1374: u64 = v1373 as u64;
    let mut v1375: u64 = v1374
        .wrapping_mul(125400505 as u64);
    let mut v1376: u64 = v1375 >> 40 as u64;
    let mut v1377: u32 = v1376 as u32;
    let mut v1378: u32 = v1377.wrapping_mul(4294958528u32);
    let mut v1379: u32 = v1378.wrapping_add(v1373);
    (*s).v1380 = v1379 as u64;
    let mut v1381: u32 = (v1149 as u64 >> 8 as u64)
        as u32;
    let mut v1382: u32 = v1381 & 255u32;
    let mut v1383: u32 = v1382 ^ 211u32;
    let mut v1384: u32 = v1383 << 1 as u64;
    let mut v1385: u32 = v1384 & 362u32;
    let mut v1386: u32 = v1383.wrapping_add(2584806581u32);
    let mut v1387: u32 = v1386.wrapping_sub(v1385);
    let mut v1388: u32 = v1387 ^ 578883765u32;
    let mut v1389: u32 = v1388 << 1 as u64;
    let mut v1390: u32 = v1389 & 553650984u32;
    let mut v1391: u32 = v1388.wrapping_add(333448596u32);
    (*s).v1392 = v1391.wrapping_sub(v1390);
    let mut v1393: u64 = v1259 >> 24 as u64;
    let mut v1394: u64 = v1393 & (255 as u64);
    let mut v1395: u64 = v1394 ^ (38 as u64);
    let mut v1396: u64 = v1395
        .wrapping_mul(6419 as u64);
    let mut v1397: u64 = v1396 ^ (2679387635 as u64);
    let mut v1398: u64 = v1395
        .wrapping_mul(12838 as u64);
    let mut v1399: u64 = v1398 & (2649062 as u64);
    let mut v1400: u64 = v1399.wrapping_add(v1397);
    let mut v1401: u32 = v1400 as u32;
    let mut v1402: u32 = v1401.wrapping_add(1635311667u32);
    let mut v1403: u64 = v1402 as u64;
    let mut v1404: u64 = v1403
        .wrapping_mul(125400505 as u64);
    let mut v1405: u64 = v1404 >> 40 as u64;
    let mut v1406: u32 = v1405 as u32;
    let mut v1407: u32 = v1406.wrapping_mul(4294958528u32);
    let mut v1408: u32 = v1407.wrapping_add(v1402);
    (*s).v1409 = v1408 as u64;
    let mut v1410: u32 = ((*s).v1182 as u64
        & (255 as u64)) as u32;
    let mut v1411: u32 = v1410 ^ 121u32;
    let mut v1412: u32 = v1411 << 1 as u64;
    let mut v1413: u32 = v1412 & 340u32;
    let mut v1414: u32 = v1411.wrapping_add(261498282u32);
    let mut v1415: u32 = v1414.wrapping_sub(v1413);
    (*s).v1416 = v1415 ^ 118891946u32;
    let mut v1417: u32 = (((*s).v1416 as u64) << 1 as u64)
        as u32;
    (*s).v1418 = v1417 & 285213926u32;
    return 1 as u32;
}
