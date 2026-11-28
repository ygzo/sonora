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
pub(crate) unsafe fn temari_spc_key_setup_2fe130(ctx: *mut super::prefix_context, 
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
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v30: u64 = v20 & (255 as u64);
    prefix_write_sized::<1>(ctx, v29, v30);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551184 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v33
        .wrapping_add(18446744073184570028 as u64);
    let mut v37: u64 = v36.wrapping_add(v35);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u8 = v5 as u8;
    let mut v40: u8 = v38 as u8;
    let mut v41: u8 = v40 ^ 50u8;
    let mut v42: u8 = v41 ^ v39;
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43 ^ 1073461662u32;
    let mut v45: u32 = v43 << 1 as u64;
    let mut v46: u32 = v45 & 316u32;
    let mut v47: u32 = v46.wrapping_add(v44);
    let mut v48: u8 = v1 as u8;
    let mut v49: u8 = v41 ^ v48;
    let mut v50: u32 = v49 as u32;
    let mut v51: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v52: u64 = prefix_read_sized::<1>(ctx, v51);
    let mut v53: u32 = v50 ^ 4292867839u32;
    let mut v54: u32 = v50 << 1 as u64;
    let mut v55: u32 = v53.wrapping_add(v54);
    let mut v56: u8 = v22 as u8;
    let mut v57: u8 = v41 ^ v56;
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = v58 ^ 1609301503u32;
    let mut v60: u32 = v58 << 1 as u64;
    let mut v61: u32 = v59.wrapping_add(v60);
    let mut v62: u32 = v47.wrapping_mul(5621u32);
    let mut v63: u32 = v55.wrapping_mul(5621u32);
    let mut v64: u32 = v63.wrapping_add(3234372903u32);
    let mut v65: u64 = v64 as u64;
    let mut v66: u64 = v65
        .wrapping_mul(2859588109 as u64);
    let mut v67: u64 = v66 >> 44 as u64;
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68.wrapping_mul(4294961144u32);
    let mut v70: u32 = v69.wrapping_add(v64);
    let mut v71: u64 = v70 as u64;
    let mut v72: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u32 = v61.wrapping_mul(5621u32);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v76: u64 = prefix_read_sized::<1>(ctx, v75);
    let mut v77: u8 = v76 as u8;
    let mut v78: u8 = v41 ^ v77;
    let mut v79: u32 = v78 as u32;
    let mut v80: u32 = v79 ^ 1238756991u32;
    let mut v81: u32 = v79 << 1 as u64;
    let mut v82: u32 = v81 & 254u32;
    let mut v83: u32 = v82.wrapping_add(v80);
    let mut v84: u32 = v83.wrapping_mul(5621u32);
    let mut v85: u32 = v62.wrapping_add(524308476u32);
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v86
        .wrapping_mul(2859588109 as u64);
    let mut v88: u64 = v87 >> 44 as u64;
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v89.wrapping_mul(4294961144u32);
    let mut v91: u32 = v90.wrapping_add(v85);
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v93, v92);
    let mut v95: u32 = v74.wrapping_add(3635604007u32);
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = v96
        .wrapping_mul(2859588109 as u64);
    let mut v98: u64 = v97 >> 44 as u64;
    let mut v99: u32 = v98 as u32;
    let mut v100: u32 = v99.wrapping_mul(4294961144u32);
    let mut v101: u32 = v100.wrapping_add(v95);
    let mut v102: u64 = v101 as u64;
    prefix_write_sized::<8>(ctx, v75, v102);
    let mut v104: u32 = v84.wrapping_add(3407167399u32);
    let mut v105: u64 = v104 as u64;
    let mut v106: u64 = v105
        .wrapping_mul(2859588109 as u64);
    let mut v107: u64 = v106 >> 44 as u64;
    let mut v108: u32 = v107 as u32;
    let mut v109: u32 = v108.wrapping_mul(4294961144u32);
    let mut v110: u32 = v109.wrapping_add(v104);
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v112, v111);
    let mut v114: u8 = v26 as u8;
    let mut v115: u8 = v41 ^ v114;
    let mut v116: u32 = v115 as u32;
    let mut v117: u32 = v116 ^ 4122990015u32;
    let mut v118: u32 = v116 << 1 as u64;
    let mut v119: u32 = v118 & 382u32;
    let mut v120: u32 = v119.wrapping_add(v117);
    let mut v121: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v122: u64 = prefix_read_sized::<1>(ctx, v121);
    let mut v123: u8 = v122 as u8;
    let mut v124: u8 = v41 ^ v123;
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v125 ^ 2542124413u32;
    let mut v127: u32 = v125 << 1 as u64;
    let mut v128: u32 = v127 & 250u32;
    let mut v129: u32 = v128.wrapping_add(v126);
    let mut v130: u32 = v129.wrapping_mul(5621u32);
    let mut v131: u32 = v130.wrapping_add(98128017u32);
    let mut v132: u64 = v131 as u64;
    let mut v133: u64 = v132
        .wrapping_mul(2859588109 as u64);
    let mut v134: u64 = v133 >> 44 as u64;
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = v135.wrapping_mul(4294961144u32);
    let mut v137: u32 = v136.wrapping_add(v131);
    let mut v138: u64 = v137 as u64;
    prefix_write_sized::<8>(ctx, v121, v138);
    let mut v140: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v141: u64 = prefix_read_sized::<1>(ctx, v140);
    let mut v142: u8 = v141 as u8;
    let mut v143: u8 = v41 ^ v142;
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144 ^ 3539465461u32;
    let mut v146: u32 = v144 << 1 as u64;
    let mut v147: u32 = v146 & 490u32;
    let mut v148: u32 = v147.wrapping_add(v145);
    let mut v149: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v150: u64 = prefix_read_sized::<1>(ctx, v149);
    let mut v151: u8 = v150 as u8;
    let mut v152: u32 = v148.wrapping_mul(5621u32);
    let mut v153: u32 = v152.wrapping_add(3271385785u32);
    let mut v154: u64 = v153 as u64;
    let mut v155: u64 = v154
        .wrapping_mul(2859588109 as u64);
    let mut v156: u64 = v155 >> 44 as u64;
    let mut v157: u32 = v156 as u32;
    let mut v158: u32 = v157.wrapping_mul(4294961144u32);
    let mut v159: u32 = v158.wrapping_add(v153);
    let mut v160: u64 = v159 as u64;
    prefix_write_sized::<8>(ctx, v140, v160);
    let mut v162: u8 = v15 as u8;
    let mut v163: u8 = v41 ^ v162;
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v164 ^ 1803414270u32;
    let mut v166: u32 = v164 << 1 as u64;
    let mut v167: u32 = v166 & 508u32;
    let mut v168: u32 = v167.wrapping_add(v165);
    let mut v169: u32 = v168.wrapping_mul(5621u32);
    let mut v170: u32 = v169.wrapping_add(3449433884u32);
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = v171
        .wrapping_mul(2859588109 as u64);
    let mut v173: u64 = v172 >> 44 as u64;
    let mut v174: u32 = v173 as u32;
    let mut v175: u32 = v174.wrapping_mul(4294961144u32);
    let mut v176: u32 = v175.wrapping_add(v170);
    let mut v177: u64 = v176 as u64;
    let mut v178: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v178, v177);
    let mut v180: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u8 = v181 as u8;
    let mut v183: u8 = v41 ^ v182;
    let mut v184: u32 = v183 as u32;
    let mut v185: u32 = v184 ^ 3622018679u32;
    let mut v186: u32 = v184 << 1 as u64;
    let mut v187: u32 = v186 & 238u32;
    let mut v188: u32 = v187.wrapping_add(v185);
    let mut v189: u8 = v41 ^ v151;
    let mut v190: u32 = v189 as u32;
    let mut v191: u32 = v190 ^ 1526710271u32;
    let mut v192: u32 = v190 << 1 as u64;
    let mut v193: u32 = v191.wrapping_add(v192);
    let mut v194: u32 = v193.wrapping_mul(5621u32);
    let mut v195: u32 = v194.wrapping_add(4024451111u32);
    let mut v196: u64 = v195 as u64;
    let mut v197: u64 = v196
        .wrapping_mul(2859588109 as u64);
    let mut v198: u64 = v197 >> 44 as u64;
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = v199.wrapping_mul(4294961144u32);
    let mut v201: u32 = v200.wrapping_add(v195);
    let mut v202: u64 = v201 as u64;
    let mut v203: u8 = v24 as u8;
    let mut v204: u8 = v41 ^ v203;
    let mut v205: u32 = v204 as u32;
    let mut v206: u32 = v205 ^ 2264553335u32;
    let mut v207: u32 = v205 << 1 as u64;
    let mut v208: u32 = v207 & 238u32;
    let mut v209: u32 = v208.wrapping_add(v206);
    let mut v210: u32 = v188.wrapping_mul(5621u32);
    let mut v211: u32 = v210.wrapping_add(3096215375u32);
    let mut v212: u64 = v211 as u64;
    let mut v213: u64 = v212
        .wrapping_mul(2859588109 as u64);
    let mut v214: u64 = v213 >> 44 as u64;
    let mut v215: u32 = v214 as u32;
    let mut v216: u32 = v215.wrapping_mul(4294961144u32);
    let mut v217: u32 = v216.wrapping_add(v211);
    let mut v218: u64 = v217 as u64;
    prefix_write_sized::<8>(ctx, v180, v218);
    let mut v220: u32 = v209.wrapping_mul(5621u32);
    let mut v221: u32 = v220.wrapping_add(1252029007u32);
    let mut v222: u64 = v221 as u64;
    let mut v223: u64 = v222
        .wrapping_mul(2859588109 as u64);
    let mut v224: u64 = v223 >> 44 as u64;
    let mut v225: u32 = v224 as u32;
    let mut v226: u32 = v225.wrapping_mul(4294961144u32);
    let mut v227: u32 = v226.wrapping_add(v221);
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = v10
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v229, v228);
    let mut v231: u32 = v120.wrapping_mul(5621u32);
    let mut v232: u32 = v231.wrapping_add(339914599u32);
    let mut v233: u64 = v232 as u64;
    let mut v234: u64 = v233
        .wrapping_mul(2859588109 as u64);
    let mut v235: u64 = v234 >> 44 as u64;
    let mut v236: u32 = v235 as u32;
    let mut v237: u32 = v236.wrapping_mul(4294961144u32);
    let mut v238: u32 = v237.wrapping_add(v232);
    let mut v239: u64 = v238 as u64;
    let mut v240: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v241: u64 = prefix_read_sized::<1>(ctx, v240);
    let mut v242: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v243: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v244: u64 = prefix_read_sized::<8>(ctx, v243);
    let mut v245: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v246: u64 = v245
        .wrapping_add(1 as u64);
    prefix_write_sized::<8>(ctx, v34, v246);
    let mut v248: u8 = ((v245 == (524981634 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v249: u8 = v242 as u8;
    let mut v250: u8 = v41 ^ v249;
    let mut v251: u32 = v250 as u32;
    let mut v252: u32 = v251 ^ 2137996287u32;
    let mut v253: u32 = v251 << 1 as u64;
    let mut v254: u32 = v252.wrapping_add(v253);
    let mut v255: u32 = v254.wrapping_mul(5621u32);
    let mut v256: u32 = v255.wrapping_add(3959591975u32);
    let mut v257: u64 = v256 as u64;
    let mut v258: u64 = v257
        .wrapping_mul(2859588109 as u64);
    let mut v259: u64 = v258 >> 44 as u64;
    let mut v260: u32 = v259 as u32;
    let mut v261: u32 = v260.wrapping_mul(4294961144u32);
    let mut v262: u32 = v261.wrapping_add(v256);
    let mut v263: u64 = v262 as u64;
    let mut v264: u8 = v3 as u8;
    let mut v265: u8 = v41 ^ v264;
    let mut v266: u32 = v265 as u32;
    let mut v267: u32 = v266 ^ 4142851065u32;
    let mut v268: u32 = v266 << 1 as u64;
    let mut v269: u32 = v268 & 498u32;
    let mut v270: u32 = v269.wrapping_add(v267);
    let mut v271: u32 = v270.wrapping_mul(5621u32);
    let mut v272: u32 = v271.wrapping_add(370102245u32);
    let mut v273: u64 = v272 as u64;
    let mut v274: u64 = v273
        .wrapping_mul(2859588109 as u64);
    let mut v275: u64 = v274 >> 44 as u64;
    let mut v276: u32 = v275 as u32;
    let mut v277: u32 = v276.wrapping_mul(4294961144u32);
    let mut v278: u32 = v277.wrapping_add(v272);
    let mut v279: u64 = v278 as u64;
    let mut v280: u8 = v8 as u8;
    let mut v281: u8 = v41 ^ v280;
    let mut v282: u32 = v281 as u32;
    let mut v283: u32 = v282 ^ 4135040719u32;
    let mut v284: u32 = v282 << 1 as u64;
    let mut v285: u32 = v284 & 414u32;
    let mut v286: u32 = v285.wrapping_add(v283);
    let mut v287: u32 = v286.wrapping_mul(5621u32);
    let mut v288: u32 = v287.wrapping_add(1322384151u32);
    let mut v289: u64 = v288 as u64;
    let mut v290: u64 = v289
        .wrapping_mul(2859588109 as u64);
    let mut v291: u64 = v290 >> 44 as u64;
    let mut v292: u32 = v291 as u32;
    let mut v293: u32 = v292.wrapping_mul(4294961144u32);
    let mut v294: u32 = v293.wrapping_add(v288);
    let mut v295: u64 = v294 as u64;
    let mut v296: u8 = v241 as u8;
    let mut v297: u8 = v41 ^ v296;
    let mut v298: u32 = v297 as u32;
    let mut v299: u32 = v298 ^ 3753893419u32;
    let mut v300: u32 = v298 << 1 as u64;
    let mut v301: u32 = v300 & 86u32;
    let mut v302: u32 = v301.wrapping_add(v299);
    let mut v303: u32 = v302.wrapping_mul(1438976u32);
    let mut v304: u32 = v303.wrapping_add(2311326464u32);
    let mut v305: u32 = (if 6 as u64
        & 31 as u64 == 0 as u64
    {
        v304 as u64
    } else {
        (v304 as u64)
            << (6 as u64 & 31 as u64)
            | v304 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        6 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v306: u32 = v305 | 64u32;
    let mut v307: u64 = v306 as u64;
    let mut v308: u64 = v307 << 50 as u64;
    let mut v309: u64 = v305 as u64;
    let mut v310: u64 = v309 << 18 as u64;
    let mut v311: u64 = v308 | v310;
    let mut v312: u64 = v311 >> 32 as u64;
    let mut v313: u64 = v312
        .wrapping_mul(2859588109 as u64);
    let mut v314: u64 = v313 >> 44 as u64;
    let mut v315: u64 = v314
        .wrapping_mul(4294961144 as u64);
    let mut v316: u64 = v315.wrapping_add(v312);
    let mut v317: u64 = v316 & (4294967295 as u64);
    let mut v318: u8 = v52 as u8;
    let mut v319: u8 = v41 ^ v318;
    let mut v320: u32 = v319 as u32;
    let mut v321: u32 = v320 ^ 2013230719u32;
    let mut v322: u32 = v320 << 1 as u64;
    let mut v323: u32 = v322 & 254u32;
    let mut v324: u32 = v323.wrapping_add(v321);
    let mut v325: u32 = v324.wrapping_mul(5621u32);
    let mut v326: u32 = v325.wrapping_add(892213159u32);
    let mut v327: u64 = v326 as u64;
    let mut v328: u64 = v327
        .wrapping_mul(2859588109 as u64);
    let mut v329: u64 = v328 >> 44 as u64;
    let mut v330: u32 = v329 as u32;
    let mut v331: u32 = v330.wrapping_mul(4294961144u32);
    let mut v332: u32 = v331.wrapping_add(v326);
    let mut v333: u64 = v332 as u64;
    let mut v334: u64 = (if v248 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v335: u64 = v334.wrapping_add(v244);
    let mut v336: u64 = v335 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v243, v336);
    let mut v338: u32 = v248 as u32;
    let mut v339: u32 = v244 as u32;
    let mut v340: u32 = v338.wrapping_add(v339);
    let mut v341: u64 = v340 as u64;
    let mut v342: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v343: u64 = v342.wrapping_add(v17);
    let mut v344: u64 = prefix_read_sized::<1>(ctx, v343);
    let mut v345: u64 = v344 & (255 as u64);
    let mut v346: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v347: u64 = v346.wrapping_add(v17);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u64 = v348 & (255 as u64);
    let mut v350: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v351: u64 = v350.wrapping_add(v17);
    let mut v352: u64 = prefix_read_sized::<1>(ctx, v351);
    let mut v353: u64 = v352 & (255 as u64);
    prefix_write_sized::<1>(ctx, v75, v353);
    let mut v355: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v356: u64 = v355.wrapping_add(v17);
    let mut v357: u64 = prefix_read_sized::<1>(ctx, v356);
    let mut v358: u64 = v357 & (255 as u64);
    let mut v359: u64 = prefix_read_sized::<8>(ctx, v121);
    let mut v360: u64 = v359.wrapping_add(v17);
    let mut v361: u64 = prefix_read_sized::<1>(ctx, v360);
    let mut v362: u64 = v361 & (255 as u64);
    prefix_write_sized::<1>(ctx, v121, v362);
    let mut v364: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v365: u64 = v364.wrapping_add(v17);
    let mut v366: u64 = prefix_read_sized::<1>(ctx, v365);
    let mut v367: u64 = v366 & (255 as u64);
    prefix_write_sized::<1>(ctx, v140, v367);
    let mut v369: u64 = v17.wrapping_add(v202);
    let mut v370: u64 = prefix_read_sized::<1>(ctx, v369);
    let mut v371: u64 = v370 & (255 as u64);
    prefix_write_sized::<1>(ctx, v149, v371);
    let mut v373: u64 = prefix_read_sized::<8>(ctx, v178);
    let mut v374: u64 = v373.wrapping_add(v17);
    let mut v375: u64 = prefix_read_sized::<1>(ctx, v374);
    let mut v376: u64 = v375 & (255 as u64);
    let mut v377: u64 = prefix_read_sized::<8>(ctx, v180);
    let mut v378: u64 = v377.wrapping_add(v17);
    let mut v379: u64 = prefix_read_sized::<1>(ctx, v378);
    let mut v380: u64 = v379 & (255 as u64);
    prefix_write_sized::<1>(ctx, v180, v380);
    let mut v382: u64 = v17.wrapping_add(v333);
    let mut v383: u64 = prefix_read_sized::<1>(ctx, v382);
    let mut v384: u64 = v383 & (255 as u64);
    prefix_write_sized::<1>(ctx, v51, v384);
    let mut v386: u64 = v17.wrapping_add(v239);
    let mut v387: u64 = prefix_read_sized::<1>(ctx, v386);
    let mut v388: u64 = v387 & (255 as u64);
    let mut v389: u64 = v17.wrapping_add(v295);
    let mut v390: u64 = prefix_read_sized::<1>(ctx, v389);
    let mut v391: u64 = v390 & (255 as u64);
    let mut v392: u64 = v17.wrapping_add(v279);
    let mut v393: u64 = prefix_read_sized::<1>(ctx, v392);
    let mut v394: u64 = v393 & (255 as u64);
    let mut v395: u64 = v317.wrapping_add(v17);
    let mut v396: u64 = prefix_read_sized::<1>(ctx, v395);
    let mut v397: u64 = v396 & (255 as u64);
    prefix_write_sized::<1>(ctx, v240, v397);
    let mut v399: u64 = v17.wrapping_add(v263);
    let mut v400: u64 = prefix_read_sized::<1>(ctx, v399);
    let mut v401: u64 = v400 & (255 as u64);
    let mut v402: u64 = prefix_read_sized::<8>(ctx, v229);
    let mut v403: u64 = v402.wrapping_add(v17);
    let mut v404: u64 = prefix_read_sized::<1>(ctx, v403);
    let mut v405: u64 = v404 & (255 as u64);
    let mut v406: u64 = v340 as i32 as u64;
    let mut v407: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v408: u64 = v406 << 2 as u64;
    let mut v409: u64 = v407.wrapping_add(v408);
    let mut v410: u64 = prefix_read_sized::<4>(ctx, v409);
    let mut v411: u64 = v410 << 32 as u64;
    let mut v412: u64 = (v411 as i64 >> 32 as u64)
        as u64;
    let mut v413: u64 = p1
        .wrapping_add(3137840 as u64);
    let mut v414: u64 = v412.wrapping_add(v413);
    let mut v415: u8 = ((v414 < v412) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v416: u64 = (18446744073706413775 as u64)
        .wrapping_sub(p1);
    let mut v417: u64 = v416 ^ v412;
    let mut v418: u64 = v414 ^ v412;
    let mut v419: u64 = v418 & v417;
    let mut v420: u8 = ((v414 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v421: u8 = v414 as u8;
    let mut v422: u8 = (v421 as u64 >> 4 as u64)
        as u8;
    let mut v423: u8 = v422 ^ v421;
    let mut v424: u8 = (v423 as u64 >> 2 as u64)
        as u8;
    let mut v425: u8 = v424 ^ v423;
    let mut v426: u8 = (v425 as u64 >> 1 as u64)
        as u8;
    let mut v427: u8 = v426 ^ v425;
    *p0 = v414;
    *v0 = v345;
    *v2 = v394;
    *v4 = v358;
    *v6 = v413;
    *v7 = v391;
    *v9 = v10;
    *v11 = v12;
    *v13 = v341;
    *v14 = v376;
    *v16 = v17;
    *v18 = v349;
    *v19 = v401;
    *v21 = v349;
    *v23 = v405;
    *v25 = v388;
    let mut v444: u8 = v427 << 2 as u64;
    let mut v445: u8 = v444 & 4u8;
    let mut v446: u8 = v415;
    let mut v447: u8 = v445 | v446;
    let mut v448: u8 = v447 ^ 4u8;
    let mut v449: u64 = v448 as u64;
    let mut v450: u64 = (if v420 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v451: u64 = v414 >> 56 as u64;
    let mut v452: u64 = v451 & (128 as u64);
    let mut v453: u64 = v419 >> 52 as u64;
    let mut v454: u64 = v453 & (2048 as u64);
    let mut v455: u64 = v452 | v450;
    let mut v456: u64 = v455 | v454;
    let mut v457: u64 = v456 | v449;
    *v27 = v457;
    *v28 = 2245 as u64;
    let mut v460: u64 = v414.wrapping_sub(p1);
    return v460;
}
