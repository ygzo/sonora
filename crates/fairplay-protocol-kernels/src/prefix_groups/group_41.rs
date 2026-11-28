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
pub(crate) unsafe fn temari_spc_key_setup_2e8397(ctx: *mut super::prefix_context, 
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
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v7
        .wrapping_add(18446744073709541448 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709551088 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u64 = v7
        .wrapping_add(18446744073709541312 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v34.wrapping_sub(v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v38);
    let mut v40: u64 = v7
        .wrapping_add(18446744073709551048 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42 ^ 50u32;
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v44 & 134u32;
    let mut v46: u32 = v43.wrapping_sub(v45);
    let mut v47: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u32 = v48 as u32;
    let mut v50: u32 = v49 ^ 50u32;
    let mut v51: u32 = v50 << 1 as u64;
    let mut v52: u32 = v51 & 170u32;
    let mut v53: u32 = v50.wrapping_sub(v52);
    let mut v54: u32 = v46 << 16 as u64;
    let mut v55: u32 = v54.wrapping_add(1598226432u32);
    let mut v56: u32 = v55 ^ 1598226432u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 745275392u32;
    let mut v59: u32 = v56.wrapping_add(372679395u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v53 << 8 as u64;
    let mut v62: u32 = v61.wrapping_add(828855552u32);
    let mut v63: u32 = v62 ^ 828855552u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 661262336u32;
    let mut v66: u32 = v63.wrapping_add(330631168u32);
    let mut v67: u32 = v66.wrapping_sub(v65);
    let mut v68: u32 = v60 ^ 372679395u32;
    let mut v69: u32 = v67 ^ 330631168u32;
    let mut v70: u32 = v69 | v68;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 4217535392u32;
    let mut v73: u32 = v70.wrapping_add(2108767696u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u32 = v76 as u32;
    let mut v78: u32 = v77 ^ 50u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 148u32;
    let mut v81: u32 = v78.wrapping_add(1545716042u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = v74 ^ 2108767696u32;
    let mut v84: u32 = v82 ^ 1545716042u32;
    let mut v85: u32 = v83 | v84;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 5244818u32;
    let mut v88: u32 = v85.wrapping_sub(v87);
    let mut v89: u32 = v88 << 8 as u64;
    let mut v90: u32 = v89.wrapping_add(671336704u32);
    let mut v91: u32 = v90 ^ 671336704u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 3138280448u32;
    let mut v94: u32 = v91.wrapping_add(1569140424u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = v98 ^ 50u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v100 & 4294967290u32;
    let mut v102: u32 = v99.wrapping_add(1278392829u32);
    let mut v103: u32 = v102.wrapping_sub(v101);
    let mut v104: u32 = v95 ^ 1569140424u32;
    let mut v105: u32 = v103 ^ 1278392829u32;
    let mut v106: u32 = v104 | v105;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = v7
        .wrapping_add(18446744073709546312 as u64);
    prefix_write_sized::<8>(ctx, v108, v107);
    let mut v110: u32 = v21 as u32;
    let mut v111: u32 = v110 ^ 50u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 65524u32;
    let mut v114: u32 = v111.wrapping_sub(v113);
    let mut v115: u32 = v16 as u32;
    let mut v116: u32 = v115 ^ 50u32;
    let mut v117: u32 = v116 << 1 as u64;
    let mut v118: u32 = v117 & 244u32;
    let mut v119: u32 = v116.wrapping_sub(v118);
    let mut v120: u32 = v114 << 16 as u64;
    let mut v121: u32 = v120.wrapping_add(2902065152u32);
    let mut v122: u32 = v121 ^ 2902065152u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 1127088128u32;
    let mut v125: u32 = v122.wrapping_add(563586471u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u32 = v119 << 8 as u64;
    let mut v128: u32 = v127.wrapping_add(1026980352u32);
    let mut v129: u32 = v128 ^ 1026980352u32;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 3860733440u32;
    let mut v132: u32 = v129.wrapping_add(1930366825u32);
    let mut v133: u32 = v132.wrapping_sub(v131);
    let mut v134: u32 = v126 ^ 563586471u32;
    let mut v135: u32 = v133 ^ 1930366825u32;
    let mut v136: u32 = v134 | v135;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 824861438u32;
    let mut v139: u32 = v136.wrapping_add(412430719u32);
    let mut v140: u32 = v139.wrapping_sub(v138);
    let mut v141: u32 = v4 as u32;
    let mut v142: u32 = v141 ^ 50u32;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 220u32;
    let mut v145: u32 = v142.wrapping_add(671202926u32);
    let mut v146: u32 = v145.wrapping_sub(v144);
    let mut v147: u32 = v140 ^ 412430719u32;
    let mut v148: u32 = v146 ^ 671202926u32;
    let mut v149: u32 = v147 | v148;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 13158272u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u32 = v152 << 8 as u64;
    let mut v154: u32 = v153.wrapping_add(1684258816u32);
    let mut v155: u32 = v154 ^ 1684258816u32;
    let mut v156: u32 = v155 << 1 as u64;
    let mut v157: u32 = v156 & 1948209152u32;
    let mut v158: u32 = v155.wrapping_add(974104803u32);
    let mut v159: u32 = v158.wrapping_sub(v157);
    let mut v160: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v161: u64 = prefix_read_sized::<4>(ctx, v160);
    let mut v162: u32 = v161 as u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v159 ^ 974104803u32;
    let mut v165: u32 = v164 | v163;
    let mut v166: u64 = v165 as u64;
    let mut v167: u64 = v7
        .wrapping_add(18446744073709551184 as u64);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169 ^ 50u32;
    let mut v171: u32 = v170 << 1 as u64;
    let mut v172: u32 = v171 & 65414u32;
    let mut v173: u32 = v170.wrapping_sub(v172);
    let mut v174: u64 = v7
        .wrapping_add(18446744073709551064 as u64);
    let mut v175: u64 = prefix_read_sized::<8>(ctx, v174);
    let mut v176: u32 = v175 as u32;
    let mut v177: u32 = v176 ^ 50u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 200u32;
    let mut v180: u32 = v177.wrapping_sub(v179);
    let mut v181: u64 = v7
        .wrapping_add(18446744073709551208 as u64);
    let mut v182: u64 = prefix_read_sized::<8>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 ^ 50u32;
    let mut v185: u32 = v183 << 1 as u64;
    let mut v186: u32 = v185 & 258u32;
    let mut v187: u32 = v184.wrapping_add(85609345u32);
    let mut v188: u32 = v187.wrapping_sub(v186);
    let mut v189: u32 = v173 << 16 as u64;
    let mut v190: u32 = v189.wrapping_add(1673723904u32);
    let mut v191: u32 = v190 ^ 1673723904u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 583270400u32;
    let mut v194: u32 = v191.wrapping_add(291665657u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u32 = v180 << 8 as u64;
    let mut v197: u32 = v196.wrapping_add(17851392u32);
    let mut v198: u32 = v197 ^ 17851392u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 4122833408u32;
    let mut v201: u32 = v198.wrapping_add(2061416729u32);
    let mut v202: u32 = v201.wrapping_sub(v200);
    let mut v203: u32 = v195 ^ 291665657u32;
    let mut v204: u32 = v202 ^ 2061416729u32;
    let mut v205: u32 = v204 | v203;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 4214381444u32;
    let mut v208: u32 = v205.wrapping_add(2107190722u32);
    let mut v209: u32 = v208.wrapping_sub(v207);
    let mut v210: u64 = v7
        .wrapping_add(18446744073709551104 as u64);
    let mut v211: u64 = prefix_read_sized::<8>(ctx, v210);
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 ^ 50u32;
    let mut v214: u32 = v212 << 1 as u64;
    let mut v215: u32 = v214 & 4294967170u32;
    let mut v216: u32 = v213.wrapping_add(156731073u32);
    let mut v217: u32 = v216.wrapping_sub(v215);
    let mut v218: u32 = v209 ^ 2107190722u32;
    let mut v219: u32 = v217 ^ 156731073u32;
    let mut v220: u32 = v218 | v219;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 3283250u32;
    let mut v223: u32 = v220.wrapping_sub(v222);
    let mut v224: u32 = v223 << 8 as u64;
    let mut v225: u32 = v224.wrapping_add(2567739648u32);
    let mut v226: u32 = v225 ^ 2567739648u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 3914668032u32;
    let mut v229: u32 = v226.wrapping_add(1957334206u32);
    let mut v230: u32 = v229.wrapping_sub(v228);
    let mut v231: u32 = v230 ^ 1957334206u32;
    let mut v232: u32 = v188 ^ 85609345u32;
    let mut v233: u32 = v231 | v232;
    let mut v234: u64 = v233 as u64;
    let mut v235: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v236: u64 = prefix_read_sized::<8>(ctx, v235);
    let mut v237: u32 = v236 as u32;
    let mut v238: u32 = v237 ^ 50u32;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 348u32;
    let mut v241: u32 = v238.wrapping_sub(v240);
    let mut v242: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v243: u64 = prefix_read_sized::<8>(ctx, v242);
    let mut v244: u32 = v243 as u32;
    let mut v245: u32 = v244 ^ 50u32;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 104u32;
    let mut v248: u32 = v245.wrapping_sub(v247);
    let mut v249: u32 = v241 << 16 as u64;
    let mut v250: u32 = v249.wrapping_add(699269120u32);
    let mut v251: u32 = v250 ^ 699269120u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 1795424256u32;
    let mut v254: u32 = v251.wrapping_add(897734000u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u32 = v248 << 8 as u64;
    let mut v257: u32 = v256.wrapping_add(2303144960u32);
    let mut v258: u32 = v257 ^ 2303144960u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 73618432u32;
    let mut v261: u32 = v258.wrapping_add(36809443u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v255 ^ 897734000u32;
    let mut v264: u32 = v262 ^ 36809443u32;
    let mut v265: u32 = v264 | v263;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 2094204614u32;
    let mut v268: u32 = v265.wrapping_add(1047102307u32);
    let mut v269: u32 = v268.wrapping_sub(v267);
    let mut v270: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v271: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v272: u32 = v271 as u32;
    let mut v273: u32 = v272 ^ 50u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 170u32;
    let mut v276: u32 = v273.wrapping_add(700736597u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v269 ^ 1047102307u32;
    let mut v279: u32 = v277 ^ 700736597u32;
    let mut v280: u32 = v278 | v279;
    let mut v281: u32 = v280 << 1 as u64;
    let mut v282: u32 = v281 & 15474766u32;
    let mut v283: u32 = v280.wrapping_sub(v282);
    let mut v284: u32 = v283 << 8 as u64;
    let mut v285: u32 = v284.wrapping_add(4128253696u32);
    let mut v286: u32 = v285 ^ 4128253696u32;
    let mut v287: u32 = v286 << 1 as u64;
    let mut v288: u32 = v287 & 1482405888u32;
    let mut v289: u32 = v286.wrapping_add(741203048u32);
    let mut v290: u32 = v289.wrapping_sub(v288);
    let mut v291: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v292: u64 = prefix_read_sized::<8>(ctx, v291);
    let mut v293: u32 = v292 as u32;
    let mut v294: u32 = v293 ^ 50u32;
    let mut v295: u32 = v294 << 1 as u64;
    let mut v296: u32 = v295 & 278u32;
    let mut v297: u32 = v294.wrapping_add(785405323u32);
    let mut v298: u32 = v297.wrapping_sub(v296);
    let mut v299: u32 = v290 ^ 741203048u32;
    let mut v300: u32 = v298 ^ 785405323u32;
    let mut v301: u32 = v299 | v300;
    let mut v302: u64 = v301 as u64;
    let mut v303: u64 = v7
        .wrapping_add(18446744073709546400 as u64);
    prefix_write_sized::<8>(ctx, v303, v302);
    let mut v305: u32 = v19 as u32;
    let mut v306: u32 = v305 ^ 50u32;
    let mut v307: u32 = v306 << 1 as u64;
    let mut v308: u32 = v307 & 164u32;
    let mut v309: u32 = v306.wrapping_sub(v308);
    let mut v310: u32 = v309 << 16 as u64;
    let mut v311: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v312: u64 = prefix_read_sized::<8>(ctx, v311);
    let mut v313: u32 = v312 as u32;
    let mut v314: u32 = v313 ^ 50u32;
    let mut v315: u32 = v314 << 1 as u64;
    let mut v316: u32 = v315 & 206u32;
    let mut v317: u32 = v314.wrapping_sub(v316);
    let mut v318: u32 = v317 << 8 as u64;
    let mut v319: u32 = v310.wrapping_add(2354184192u32);
    let mut v320: u32 = v319 ^ 2354184192u32;
    let mut v321: u32 = v320 << 1 as u64;
    let mut v322: u32 = v321 & 807927808u32;
    let mut v323: u32 = v320.wrapping_add(404008772u32);
    let mut v324: u32 = v323.wrapping_sub(v322);
    let mut v325: u32 = v318.wrapping_add(1495688960u32);
    let mut v326: u32 = v325 ^ 1495688960u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 3110498304u32;
    let mut v329: u32 = v326.wrapping_add(1555249263u32);
    let mut v330: u32 = v329.wrapping_sub(v328);
    let mut v331: u32 = v324 ^ 404008772u32;
    let mut v332: u32 = v330 ^ 1555249263u32;
    let mut v333: u32 = v332 | v331;
    let mut v334: u32 = v333 << 1 as u64;
    let mut v335: u32 = v334 & 3635061810u32;
    let mut v336: u32 = v333.wrapping_add(1817530905u32);
    let mut v337: u32 = v336.wrapping_sub(v335);
    let mut v338: u64 = v23 & (4294967295 as u64);
    let mut v339: u64 = v338 ^ (50 as u64);
    let mut v340: u64 = v339 << 1 as u64;
    let mut v341: u64 = v340 & (20 as u64);
    let mut v342: u64 = v339.wrapping_sub(v341);
    let mut v343: u32 = v342 as u32;
    let mut v344: u32 = v343.wrapping_add(795755530u32);
    let mut v345: u32 = v337 ^ 1817530905u32;
    let mut v346: u32 = v344 ^ 795755530u32;
    let mut v347: u32 = v345 | v346;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 5547984u32;
    let mut v350: u32 = v347.wrapping_sub(v349);
    let mut v351: u32 = v350 << 8 as u64;
    let mut v352: u32 = v351.wrapping_add(710141952u32);
    let mut v353: u32 = v352 ^ 710141952u32;
    let mut v354: u32 = v353 << 1 as u64;
    let mut v355: u32 = v354 & 168449536u32;
    let mut v356: u32 = v353.wrapping_add(84224914u32);
    let mut v357: u32 = v356.wrapping_sub(v355);
    let mut v358: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v359: u64 = prefix_read_sized::<8>(ctx, v358);
    let mut v360: u32 = v359 as u32;
    let mut v361: u32 = v360 ^ 50u32;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 262u32;
    let mut v364: u32 = v361.wrapping_add(1816177283u32);
    let mut v365: u32 = v364.wrapping_sub(v363);
    let mut v366: u32 = v357 ^ 84224914u32;
    let mut v367: u32 = v365 ^ 1816177283u32;
    let mut v368: u32 = v366 | v367;
    let mut v369: u64 = v368 as u64;
    let mut v370: u64 = v7
        .wrapping_add(18446744073709549360 as u64);
    prefix_write_sized::<8>(ctx, v370, v369);
    let mut v372: u32 = v13 as u32;
    let mut v373: u32 = v372 ^ 50u32;
    let mut v374: u32 = v373 << 1 as u64;
    let mut v375: u32 = v374 & 296u32;
    let mut v376: u32 = v373.wrapping_sub(v375);
    let mut v377: u32 = v376 << 16 as u64;
    let mut v378: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v379: u64 = prefix_read_sized::<8>(ctx, v378);
    let mut v380: u32 = v379 as u32;
    let mut v381: u32 = v380 ^ 50u32;
    let mut v382: u32 = v380 << 1 as u64;
    let mut v383: u32 = v382 & 4294967192u32;
    let mut v384: u32 = v381.wrapping_sub(v383);
    let mut v385: u32 = v384.wrapping_add(1037983436u32);
    let mut v386: u32 = v377.wrapping_add(3163815936u32);
    let mut v387: u32 = v386 ^ 3163815936u32;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 43646976u32;
    let mut v390: u32 = v387.wrapping_add(21879280u32);
    let mut v391: u32 = v390.wrapping_sub(v389);
    let mut v392: u32 = v385 << 8 as u64;
    let mut v393: u32 = v392 ^ 3730754560u32;
    let mut v394: u32 = v393 << 1 as u64;
    let mut v395: u32 = v394 & 3802459136u32;
    let mut v396: u32 = v393.wrapping_add(1901229788u32);
    let mut v397: u32 = v396.wrapping_sub(v395);
    let mut v398: u32 = v391 ^ 21879280u32;
    let mut v399: u32 = v397 ^ 1901229788u32;
    let mut v400: u32 = v399 | v398;
    let mut v401: u32 = v400 << 1 as u64;
    let mut v402: u32 = v401 & 1652068834u32;
    let mut v403: u32 = v400.wrapping_add(826034417u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u32 = v404 ^ 826034417u32;
    let mut v406: u32 = v385 ^ 1037983436u32;
    let mut v407: u32 = v405 | v406;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 9627330u32;
    let mut v410: u32 = v407.wrapping_sub(v409);
    let mut v411: u32 = v410 << 8 as u64;
    let mut v412: u32 = v411.wrapping_add(3379781888u32);
    let mut v413: u32 = v412 ^ 3379781888u32;
    let mut v414: u32 = v413 << 1 as u64;
    let mut v415: u32 = v414 & 1176887296u32;
    let mut v416: u32 = v413.wrapping_add(588443724u32);
    let mut v417: u32 = v416.wrapping_sub(v415);
    let mut v418: u32 = v417 ^ 588443724u32;
    let mut v419: u32 = v418 | v346;
    let mut v420: u64 = v419 as u64;
    let mut v421: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v422: u64 = prefix_read_sized::<8>(ctx, v421);
    let mut v423: u64 = v422
        .wrapping_add(1654 as u64);
    let mut v424: u64 = prefix_read_sized::<1>(ctx, v423);
    let mut v425: u32 = v424 as u32;
    let mut v426: u32 = v425 & 255u32;
    let mut v427: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v428: u64 = prefix_read_sized::<8>(ctx, v427);
    let mut v429: u64 = v428
        .wrapping_add(2443 as u64);
    let mut v430: u64 = prefix_read_sized::<1>(ctx, v429);
    let mut v431: u32 = v430 as u32;
    let mut v432: u32 = v431 & 255u32;
    let mut v433: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v434: u64 = prefix_read_sized::<8>(ctx, v433);
    let mut v435: u64 = v434
        .wrapping_add(5887 as u64);
    let mut v436: u64 = prefix_read_sized::<1>(ctx, v435);
    let mut v437: u32 = v436 as u32;
    let mut v438: u32 = v437 & 255u32;
    let mut v439: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v440: u64 = prefix_read_sized::<8>(ctx, v439);
    let mut v441: u64 = v440
        .wrapping_add(3452 as u64);
    let mut v442: u64 = prefix_read_sized::<1>(ctx, v441);
    let mut v443: u32 = v442 as u32;
    let mut v444: u32 = v443 & 255u32;
    let mut v445: u32 = v438 ^ 50u32;
    let mut v446: u32 = v445 << 1 as u64;
    let mut v447: u32 = v446 & 278u32;
    let mut v448: u32 = v445.wrapping_sub(v447);
    let mut v449: u32 = v448 << 16 as u64;
    let mut v450: u32 = v432 ^ 50u32;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 228u32;
    let mut v453: u32 = v450.wrapping_sub(v452);
    let mut v454: u32 = v453 << 8 as u64;
    let mut v455: u32 = v449.wrapping_add(3230334976u32);
    let mut v456: u32 = v455 ^ 3230334976u32;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 3782344704u32;
    let mut v459: u32 = v456.wrapping_add(1891183647u32);
    let mut v460: u32 = v459.wrapping_sub(v458);
    let mut v461: u32 = v454.wrapping_add(3520557568u32);
    let mut v462: u32 = v461 ^ 3520557568u32;
    let mut v463: u32 = v462 << 1 as u64;
    let mut v464: u32 = v463 & 342248960u32;
    let mut v465: u32 = v462.wrapping_add(171124554u32);
    let mut v466: u32 = v465.wrapping_sub(v464);
    let mut v467: u32 = v460 ^ 1891183647u32;
    let mut v468: u32 = v466 ^ 171124554u32;
    let mut v469: u32 = v467 | v468;
    let mut v470: u32 = v469 << 1 as u64;
    let mut v471: u32 = v470 & 1244912886u32;
    let mut v472: u32 = v469.wrapping_add(622456443u32);
    let mut v473: u32 = v472.wrapping_sub(v471);
    let mut v474: u32 = v426 ^ 50u32;
    let mut v475: u32 = v425 << 1 as u64;
    let mut v476: u32 = v475 & 136u32;
    let mut v477: u32 = v474.wrapping_sub(v476);
    let mut v478: u32 = v477.wrapping_add(1743729476u32);
    let mut v479: u32 = v473 ^ 622456443u32;
    let mut v480: u32 = v478 ^ 1743729476u32;
    let mut v481: u32 = v479 | v480;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 15540860u32;
    let mut v484: u32 = v481.wrapping_sub(v483);
    let mut v485: u32 = v484 << 8 as u64;
    let mut v486: u32 = v485.wrapping_add(1989230080u32);
    let mut v487: u32 = v486 ^ 1989230080u32;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 4139249152u32;
    let mut v490: u32 = v487.wrapping_add(2069624788u32);
    let mut v491: u32 = v490.wrapping_sub(v489);
    let mut v492: u32 = v444 ^ 50u32;
    let mut v493: u32 = v492 << 1 as u64;
    let mut v494: u32 = v493 & 220u32;
    let mut v495: u32 = v492.wrapping_add(1952474734u32);
    let mut v496: u32 = v495.wrapping_sub(v494);
    let mut v497: u32 = v491 ^ 2069624788u32;
    let mut v498: u32 = v496 ^ 1952474734u32;
    let mut v499: u32 = v497 | v498;
    let mut v500: u64 = v499 as u64;
    let mut v501: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v502: u64 = prefix_read_sized::<8>(ctx, v501);
    let mut v503: u64 = v502
        .wrapping_add(1965 as u64);
    let mut v504: u64 = prefix_read_sized::<1>(ctx, v503);
    let mut v505: u32 = v504 as u32;
    let mut v506: u32 = v505 & 255u32;
    let mut v507: u64 = v422
        .wrapping_add(4218 as u64);
    let mut v508: u64 = prefix_read_sized::<1>(ctx, v507);
    let mut v509: u64 = v508 & (255 as u64);
    let mut v510: u64 = prefix_read_sized::<8>(ctx, v108);
    let mut v511: u64 = v428
        .wrapping_add(5045 as u64);
    let mut v512: u64 = prefix_read_sized::<1>(ctx, v511);
    let mut v513: u32 = v512 as u32;
    let mut v514: u32 = v513 & 255u32;
    let mut v515: u64 = v509 ^ (50 as u64);
    let mut v516: u64 = v515 << 1 as u64;
    let mut v517: u64 = v516 & (316 as u64);
    let mut v518: u64 = v515.wrapping_sub(v517);
    let mut v519: u32 = v518 as u32;
    let mut v520: u32 = v519.wrapping_add(851366302u32);
    let mut v521: u32 = v514 ^ 50u32;
    let mut v522: u32 = v521 << 1 as u64;
    let mut v523: u32 = v522 & 188u32;
    let mut v524: u32 = v521.wrapping_sub(v523);
    let mut v525: u32 = v524 << 8 as u64;
    let mut v526: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v527: u64 = prefix_read_sized::<8>(ctx, v526);
    let mut v528: u64 = v527
        .wrapping_add(577 as u64);
    let mut v529: u64 = prefix_read_sized::<1>(ctx, v528);
    let mut v530: u32 = v529 as u32;
    let mut v531: u32 = v530 & 255u32;
    let mut v532: u32 = v531 ^ 50u32;
    let mut v533: u32 = v532 << 1 as u64;
    let mut v534: u32 = v533 & 156u32;
    let mut v535: u32 = v532.wrapping_sub(v534);
    let mut v536: u32 = v535 << 16 as u64;
    let mut v537: u32 = v536.wrapping_add(575537152u32);
    let mut v538: u32 = v537 ^ 575537152u32;
    let mut v539: u32 = v538 << 1 as u64;
    let mut v540: u32 = v539 & 609222656u32;
    let mut v541: u32 = v538.wrapping_add(1378397152u32);
    let mut v542: u32 = v541.wrapping_sub(v540);
    let mut v543: u32 = v525.wrapping_add(1451908608u32);
    let mut v544: u32 = v543 ^ 1451908608u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 396722688u32;
    let mut v547: u32 = v544.wrapping_add(1272103250u32);
    let mut v548: u32 = v547.wrapping_sub(v546);
    let mut v549: u32 = v542 ^ 1378397152u32;
    let mut v550: u32 = v548 ^ 1272103250u32;
    let mut v551: u32 = v549 | v550;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 373778244u32;
    let mut v554: u32 = v551.wrapping_add(1260630946u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u32 = v506 ^ 50u32;
    let mut v557: u32 = v505 << 1 as u64;
    let mut v558: u32 = v557 & 144u32;
    let mut v559: u32 = v556.wrapping_sub(v558);
    let mut v560: u32 = v559.wrapping_add(1613828936u32);
    let mut v561: u32 = v555 ^ 1260630946u32;
    let mut v562: u32 = v560 ^ 1613828936u32;
    let mut v563: u32 = v561 | v562;
    let mut v564: u32 = v563 << 1 as u64;
    let mut v565: u32 = v564 & 6108990u32;
    let mut v566: u32 = v563.wrapping_sub(v565);
    let mut v567: u32 = v566 << 8 as u64;
    let mut v568: u32 = v567.wrapping_add(2929434368u32);
    let mut v569: u32 = v568 ^ 2929434368u32;
    let mut v570: u32 = v569 << 1 as u64;
    let mut v571: u32 = v570 & 317240832u32;
    let mut v572: u32 = v569.wrapping_add(158620640u32);
    let mut v573: u32 = v572.wrapping_sub(v571);
    let mut v574: u32 = v573 ^ 158620640u32;
    let mut v575: u32 = v520 ^ 851366302u32;
    let mut v576: u32 = v574 | v575;
    let mut v577: u64 = v576 as u64;
    let mut v578: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v579: u64 = prefix_read_sized::<8>(ctx, v578);
    let mut v580: u64 = v579
        .wrapping_add(3543 as u64);
    let mut v581: u64 = prefix_read_sized::<1>(ctx, v580);
    let mut v582: u64 = v581 & (255 as u64);
    let mut v583: u64 = v582 ^ (50 as u64);
    let mut v584: u64 = v583 << 1 as u64;
    let mut v585: u64 = v584 & (366 as u64);
    let mut v586: u64 = v583.wrapping_sub(v585);
    let mut v587: u32 = v586 as u32;
    let mut v588: u32 = v587.wrapping_add(952760247u32);
    let mut v589: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v590: u64 = prefix_read_sized::<8>(ctx, v589);
    let mut v591: u64 = v590
        .wrapping_add(3854 as u64);
    let mut v592: u64 = prefix_read_sized::<1>(ctx, v591);
    let mut v593: u32 = v592 as u32;
    let mut v594: u32 = v593 & 255u32;
    let mut v595: u32 = v594 ^ 50u32;
    let mut v596: u32 = v595 << 1 as u64;
    let mut v597: u32 = v596 & 134u32;
    let mut v598: u32 = v595.wrapping_sub(v597);
    let mut v599: u32 = v598 << 16 as u64;
    let mut v600: u64 = v7
        .wrapping_add(18446744073709551336 as u64);
    let mut v601: u64 = prefix_read_sized::<8>(ctx, v600);
    let mut v602: u64 = v601
        .wrapping_add(463 as u64);
    let mut v603: u64 = prefix_read_sized::<1>(ctx, v602);
    let mut v604: u32 = v599.wrapping_add(742588416u32);
    let mut v605: u32 = v604 ^ 742588416u32;
    let mut v606: u32 = v604 & 17301504u32;
    let mut v607: u32 = v605 & 2069757952u32;
    let mut v608: u32 = v607 ^ v606;
    let mut v609: u32 = v603 as u32;
    let mut v610: u32 = v609 << 8 as u64;
    let mut v611: u32 = v610 & 65280u32;
    let mut v612: u32 = v611 ^ 4294954240u32;
    let mut v613: u32 = v608.wrapping_mul(4294967294u32);
    let mut v614: u64 = v613 as u64;
    let mut v615: u32 = v605.wrapping_add(2052502733u32);
    let mut v616: u32 = v615.wrapping_add(v613);
    let mut v617: u32 = v612.wrapping_add(3189964800u32);
    let mut v618: u32 = v617 ^ 3189964544u32;
    let mut v619: u32 = v618 << 1 as u64;
    let mut v620: u32 = v619 & 106496u32;
    let mut v621: u32 = v618.wrapping_add(855494775u32);
    let mut v622: u32 = v621.wrapping_sub(v620);
    let mut v623: u64 = v11.wrapping_add(1 as u64);
    let mut v624: u64 = v623 & (4294967295 as u64);
    let mut v625: u32 = v616 ^ 2052502733u32;
    let mut v626: u32 = v622 ^ 855494775u32;
    let mut v627: u32 = v625 | v626;
    let mut v628: u32 = v627 << 1 as u64;
    let mut v629: u32 = v628 & 287534024u32;
    let mut v630: u32 = v627.wrapping_add(143767012u32);
    let mut v631: u32 = v630.wrapping_sub(v629);
    let mut v632: u64 = v434
        .wrapping_add(5978 as u64);
    let mut v633: u64 = prefix_read_sized::<1>(ctx, v632);
    let mut v634: u64 = v633 & (255 as u64);
    let mut v635: u32 = v631 ^ 143767012u32;
    let mut v636: u32 = v588 ^ 952760247u32;
    let mut v637: u32 = v635 | v636;
    let mut v638: u32 = v637 << 1 as u64;
    let mut v639: u32 = v638 & 13031540u32;
    let mut v640: u32 = v637.wrapping_sub(v639);
    let mut v641: u32 = v640 << 8 as u64;
    let mut v642: u32 = v641.wrapping_add(1668037120u32);
    let mut v643: u32 = v642 ^ 1668037120u32;
    let mut v644: u32 = v643 << 1 as u64;
    let mut v645: u32 = v644 & 2851739648u32;
    let mut v646: u32 = v643.wrapping_add(1425869844u32);
    let mut v647: u32 = v646.wrapping_sub(v645);
    let mut v648: u64 = v634 ^ (50 as u64);
    let mut v649: u64 = v648 << 1 as u64;
    let mut v650: u64 = v649 & (284 as u64);
    let mut v651: u64 = v648.wrapping_sub(v650);
    let mut v652: u32 = v651 as u32;
    let mut v653: u32 = v652.wrapping_add(746456974u32);
    let mut v654: u64 = v510 << 1 as u64;
    let mut v655: u64 = v654 & (4294967294 as u64);
    let mut v656: u64 = v7
        .wrapping_add(18446744073709550496 as u64);
    prefix_write_sized::<4>(ctx, v656, v655);
    let mut v658: u32 = v647 ^ 1425869844u32;
    let mut v659: u32 = v653 ^ 746456974u32;
    let mut v660: u32 = v658 | v659;
    let mut v661: u64 = v660 as u64;
    let mut v662: u64 = v11 << 32 as u64;
    let mut v663: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v664: u64 = (v662 as i64 >> 30 as u64)
        as u64;
    let mut v665: u64 = v664.wrapping_add(v663);
    let mut v666: u64 = prefix_read_sized::<4>(ctx, v665);
    let mut v667: u64 = v666 << 32 as u64;
    let mut v668: u64 = (v667 as i64 >> 32 as u64)
        as u64;
    let mut v669: u64 = p1
        .wrapping_add(3048343 as u64);
    let mut v670: u64 = v669.wrapping_add(v668);
    let mut v671: u32 = v165 << 1 as u64;
    let mut v672: u64 = v671 as u64;
    let mut v673: u64 = v7
        .wrapping_add(18446744073709550200 as u64);
    prefix_write_sized::<4>(ctx, v673, v672);
    let mut v675: u32 = v233 << 1 as u64;
    let mut v676: u64 = v675 as u64;
    let mut v677: u64 = v7
        .wrapping_add(18446744073709550184 as u64);
    prefix_write_sized::<4>(ctx, v677, v676);
    let mut v679: u64 = prefix_read_sized::<8>(ctx, v303);
    let mut v680: u32 = v679 as u32;
    let mut v681: u32 = v680 << 1 as u64;
    let mut v682: u32 = v681 ^ v680;
    let mut v683: u8 = ((v681 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v684: u8 = v681 as u8;
    let mut v685: u8 = (v684 as u64 >> 4 as u64)
        as u8;
    let mut v686: u8 = v685 ^ v684;
    let mut v687: u8 = (v686 as u64 >> 2 as u64)
        as u8;
    let mut v688: u8 = v687 ^ v686;
    let mut v689: u8 = (v688 as u64 >> 1 as u64)
        as u8;
    let mut v690: u8 = v689 ^ v688;
    let mut v691: u64 = v681 as u64;
    let mut v692: u64 = v7
        .wrapping_add(18446744073709550320 as u64);
    prefix_write_sized::<4>(ctx, v692, v691);
    let mut v694: u64 = prefix_read_sized::<8>(ctx, v370);
    let mut v695: u64 = v694 << 1 as u64;
    let mut v696: u64 = v695 & (4294967294 as u64);
    let mut v697: u64 = v7
        .wrapping_add(18446744073709550352 as u64);
    prefix_write_sized::<4>(ctx, v697, v696);
    let mut v699: u64 = v7
        .wrapping_add(18446744073709546416 as u64);
    prefix_write_sized::<8>(ctx, v699, v420);
    let mut v701: u32 = v419 << 1 as u64;
    let mut v702: u64 = v701 as u64;
    let mut v703: u64 = v7
        .wrapping_add(18446744073709550344 as u64);
    prefix_write_sized::<4>(ctx, v703, v702);
    let mut v705: u64 = v7
        .wrapping_add(18446744073709545896 as u64);
    prefix_write_sized::<8>(ctx, v705, v500);
    let mut v707: u32 = v499 << 1 as u64;
    let mut v708: u64 = v707 as u64;
    let mut v709: u64 = v7
        .wrapping_add(18446744073709550448 as u64);
    prefix_write_sized::<4>(ctx, v709, v708);
    let mut v711: u32 = v576 << 1 as u64;
    let mut v712: u64 = v711 as u64;
    let mut v713: u64 = v7
        .wrapping_add(18446744073709550552 as u64);
    prefix_write_sized::<4>(ctx, v713, v712);
    let mut v715: u32 = v660 << 1 as u64;
    let mut v716: u64 = v715 as u64;
    let mut v717: u64 = p1
        .wrapping_add(3050912 as u64);
    let mut v718: u64 = v670.wrapping_sub(p1);
    *p0 = 1671727743 as u64;
    *v0 = v420;
    *v1 = v624;
    *v2 = v717;
    *v3 = v670;
    *v5 = v614;
    *v6 = v7;
    *v8 = v9;
    *v10 = v663;
    *v12 = v716;
    *v14 = v679;
    *v15 = v166;
    *v17 = v234;
    *v18 = v510;
    *v20 = v661;
    *v22 = v577;
    let mut v735: u64 = v679 >> 31 as u64;
    let mut v736: u64 = v735 & (1 as u64);
    let mut v737: u8 = v690 << 2 as u64;
    let mut v738: u8 = v737 & 4u8;
    let mut v739: u8 = v738 ^ 4u8;
    let mut v740: u64 = v739 as u64;
    let mut v741: u64 = (if v683 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v742: u32 = (v681 as u64 >> 24 as u64)
        as u32;
    let mut v743: u32 = v742 & 128u32;
    let mut v744: u64 = v743 as u64;
    let mut v745: u32 = (v682 as u64 >> 20 as u64)
        as u32;
    let mut v746: u32 = v745 & 2048u32;
    let mut v747: u64 = v746 as u64;
    let mut v748: u64 = v741 | v736;
    let mut v749: u64 = v748 | v744;
    let mut v750: u64 = v749 | v747;
    let mut v751: u64 = v750 | v740;
    *v24 = v751;
    *v25 = 2245 as u64;
    return v718;
}
pub(crate) unsafe fn temari_spc_key_setup_2e8da0(ctx: *mut super::prefix_context, 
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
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
    let mut v27: u32 = v26.wrapping_add(2339106385u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(2340749649u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v36
        .wrapping_mul(125400505 as u64);
    let mut v38: u64 = v37 >> 40 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294958528u32);
    let mut v41: u32 = v35.wrapping_add(v40);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v34 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = v42 << 2 as u64;
    let mut v50: u64 = v44.wrapping_add(v49);
    prefix_write_sized::<4>(ctx, v50, v48);
    let mut v52: u64 = v0 & (4294967295 as u64);
    let mut v53: u8 = ((v52 == (1671727998 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v0.wrapping_add(1 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: u32 = (if v53 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = v53 as u64;
    let mut v64: u32 = v2 as u32;
    let mut v65: u64 = v2.wrapping_add(v63);
    let mut v66: u32 = v64.wrapping_sub(v61);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v65 << 32 as u64;
    let mut v69: u64 = (v68 as i64 >> 30 as u64)
        as u64;
    let mut v70: u64 = v69.wrapping_add(v10);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 << 32 as u64;
    let mut v73: u64 = (v72 as i64 >> 32 as u64)
        as u64;
    let mut v74: u64 = v73.wrapping_add(v4);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = v4 ^ v73;
    let mut v77: u64 = v76
        ^ (18446744073709551615 as u64);
    let mut v78: u64 = v74 ^ v73;
    let mut v79: u64 = v78 & v77;
    let mut v80: u8 = ((v74 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v81: u8 = v74 as u8;
    let mut v82: u8 = (v81 as u64 >> 4 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 2 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    let mut v86: u8 = (v85 as u64 >> 1 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    *p0 = v55;
    *v60 = v44;
    *v1 = v67;
    *v3 = v4;
    *v59 = v74;
    *v58 = v62;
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
    let mut v104: u8 = v87 << 2 as u64;
    let mut v105: u8 = v104 & 4u8;
    let mut v106: u8 = v75;
    let mut v107: u8 = v105 | v106;
    let mut v108: u8 = v107 ^ 4u8;
    let mut v109: u64 = v108 as u64;
    let mut v110: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v111: u64 = v74 >> 56 as u64;
    let mut v112: u64 = v111 & (128 as u64);
    let mut v113: u64 = v79 >> 52 as u64;
    let mut v114: u64 = v113 & (2048 as u64);
    let mut v115: u64 = v112 | v110;
    let mut v116: u64 = v115 | v114;
    let mut v117: u64 = v116 | v109;
    *v57 = v117;
    *v56 = 2245 as u64;
    let mut v120: u64 = v74.wrapping_sub(p1);
    return v120;
}
pub(crate) unsafe fn temari_spc_key_setup_2e8e1d(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v3.wrapping_add(1 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v25
        .wrapping_add(2010542484 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v11
        .wrapping_add(18446744073709546312 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v21
        .wrapping_add(2146010858 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v11
        .wrapping_add(18446744073709541208 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v23
        .wrapping_add(161910878 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v11
        .wrapping_add(18446744073709541216 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v19
        .wrapping_add(1136160239 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v11
        .wrapping_add(18446744073709546400 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v11
        .wrapping_add(18446744073709549360 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(1177329046 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v52, v55);
    let mut v57: u64 = v11
        .wrapping_add(18446744073709546416 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(180581549 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v57, v60);
    let mut v62: u64 = v11
        .wrapping_add(18446744073709545896 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v63
        .wrapping_add(2049293571 as u64);
    let mut v65: u64 = v64 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v65);
    let mut v67: u64 = v29
        .wrapping_add(356928471 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    let mut v69: u64 = v11
        .wrapping_add(18446744073709541232 as u64);
    prefix_write_sized::<8>(ctx, v69, v68);
    let mut v71: u64 = v27
        .wrapping_add(74963708 as u64);
    let mut v72: u64 = v71 & (4294967295 as u64);
    let mut v73: u64 = v11
        .wrapping_add(18446744073709541224 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u64 = v11
        .wrapping_add(18446744073709550496 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v76 & (4021084968 as u64);
    prefix_write_sized::<4>(ctx, v75, v77);
    let mut v79: u64 = v11
        .wrapping_add(18446744073709550200 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & (4292021716 as u64);
    prefix_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v11
        .wrapping_add(18446744073709550184 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & (323821756 as u64);
    prefix_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v11
        .wrapping_add(18446744073709550320 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (2272320478 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v11
        .wrapping_add(18446744073709550352 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v92 & (2354658092 as u64);
    prefix_write_sized::<4>(ctx, v91, v93);
    let mut v95: u64 = v11
        .wrapping_add(18446744073709550344 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v96 & (361163098 as u64);
    prefix_write_sized::<4>(ctx, v95, v97);
    let mut v99: u64 = v11
        .wrapping_add(18446744073709550448 as u64);
    let mut v100: u64 = prefix_read_sized::<4>(ctx, v99);
    let mut v101: u64 = v100 & (4098587142 as u64);
    prefix_write_sized::<4>(ctx, v99, v101);
    let mut v103: u64 = v11
        .wrapping_add(18446744073709550552 as u64);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v105: u64 = v104 & (713856942 as u64);
    prefix_write_sized::<4>(ctx, v103, v105);
    let mut v107: u64 = v17 & (149927416 as u64);
    let mut v108: u64 = v11
        .wrapping_add(18446744073709550136 as u64);
    prefix_write_sized::<4>(ctx, v108, v107);
    let mut v110: u64 = v3 << 32 as u64;
    let mut v111: u64 = (v110 as i64 >> 30 as u64)
        as u64;
    let mut v112: u64 = v15.wrapping_add(v111);
    let mut v113: u64 = prefix_read_sized::<4>(ctx, v112);
    let mut v114: u64 = v113 << 32 as u64;
    let mut v115: u64 = (v114 as i64 >> 32 as u64)
        as u64;
    let mut v116: u64 = p1
        .wrapping_add(3051037 as u64);
    let mut v117: u64 = v115.wrapping_add(v116);
    let mut v118: u8 = ((v117 < v116) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v119: u64 = (18446744073706500578 as u64)
        .wrapping_sub(p1);
    let mut v120: u64 = v119 ^ v115;
    let mut v121: u64 = v117 ^ v116;
    let mut v122: u64 = v121 & v120;
    let mut v123: u8 = ((v117 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v124: u8 = v117 as u8;
    let mut v125: u8 = (v124 as u64 >> 4 as u64)
        as u8;
    let mut v126: u8 = v125 ^ v124;
    let mut v127: u8 = (v126 as u64 >> 2 as u64)
        as u8;
    let mut v128: u8 = v127 ^ v126;
    let mut v129: u8 = (v128 as u64 >> 1 as u64)
        as u8;
    let mut v130: u8 = v129 ^ v128;
    let mut v131: u64 = v11
        .wrapping_add(18446744073709551520 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v11
        .wrapping_add(18446744073709551472 as u64);
    let mut v134: u64 = prefix_read_sized::<8>(ctx, v133);
    let mut v135: u64 = v11
        .wrapping_add(18446744073709551544 as u64);
    let mut v136: u64 = prefix_read_sized::<8>(ctx, v135);
    let mut v137: u64 = v117.wrapping_sub(p1);
    *p0 = v115;
    *v0 = v1;
    *v2 = v117;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = 550324910 as u64;
    *v18 = v49;
    *v20 = v134;
    *v22 = v45;
    *v24 = v37;
    *v26 = v132;
    *v28 = v136;
    let mut v154: u8 = v130 << 2 as u64;
    let mut v155: u8 = v154 & 4u8;
    let mut v156: u8 = v118;
    let mut v157: u8 = v155 | v156;
    let mut v158: u8 = v157 ^ 4u8;
    let mut v159: u64 = v158 as u64;
    let mut v160: u64 = (if v123 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v161: u64 = v117 >> 56 as u64;
    let mut v162: u64 = v161 & (128 as u64);
    let mut v163: u64 = v122 >> 52 as u64;
    let mut v164: u64 = v163 & (2048 as u64);
    let mut v165: u64 = v162 | v160;
    let mut v166: u64 = v165 | v164;
    let mut v167: u64 = v166 | v159;
    *v30 = v167;
    *v31 = 2245 as u64;
    return v137;
}
pub(crate) unsafe fn temari_spc_key_setup_2e8f40(ctx: *mut super::prefix_context, 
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: u32 = v5 as u32;
    let mut v13: u32 = v12.wrapping_mul(5621u32);
    let mut v14: u32 = v13.wrapping_add(3321295166u32);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v15
        .wrapping_mul(2859588109 as u64);
    let mut v17: u64 = v16 >> 44 as u64;
    let mut v18: u32 = v17 as u32;
    let mut v19: u32 = v18.wrapping_mul(4294961144u32);
    let mut v20: u32 = v19.wrapping_add(v14);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v23.wrapping_add(v21);
    let mut v25: u64 = prefix_read_sized::<1>(ctx, v24);
    let mut v26: u32 = v25 as u32;
    let mut v27: u32 = v26 & 255u32;
    let mut v28: u32 = v27 ^ 3153985485u32;
    let mut v29: u32 = v27 << 1 as u64;
    let mut v30: u32 = v29 ^ 100u32;
    let mut v31: u32 = v30.wrapping_add(v28);
    let mut v32: u32 = v31.wrapping_mul(6419u32);
    let mut v33: u32 = v32.wrapping_add(1072295026u32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        .wrapping_mul(125400505 as u64);
    let mut v36: u64 = v35 >> 40 as u64;
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_mul(4294958528u32);
    let mut v39: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u32 = v38.wrapping_add(v33);
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v44 << 2 as u64;
    let mut v46: u64 = v45.wrapping_add(v40);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v9
        .wrapping_add(1988 as u64);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v49 & (255 as u64);
    let mut v51: u64 = v1
        .wrapping_add(18446744073709550680 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u32 = v47 as u32;
    let mut v54: u32 = v53 & 255u32;
    let mut v55: u32 = (v53 as u64 >> 8 as u64)
        as u32;
    let mut v56: u32 = v55 & 255u32;
    let mut v57: u32 = (v53 as u64 >> 16 as u64)
        as u32;
    let mut v58: u32 = v57 & 255u32;
    let mut v59: u32 = v58 ^ 132u32;
    let mut v60: u64 = v1
        .wrapping_add(18446744073709550920 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(1950 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v1
        .wrapping_add(18446744073709550736 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u32 = v59 << 1 as u64;
    let mut v68: u32 = v67 & 248u32;
    let mut v69: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(2170 as u64);
    let mut v72: u64 = prefix_read_sized::<1>(ctx, v71);
    let mut v73: u64 = v72 & (255 as u64);
    let mut v74: u64 = v1
        .wrapping_add(18446744073709550728 as u64);
    prefix_write_sized::<8>(ctx, v74, v73);
    let mut v76: u32 = v59.wrapping_add(63358076u32);
    let mut v77: u32 = v76.wrapping_sub(v68);
    let mut v78: u32 = v77 ^ 29639189u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 67437202u32;
    let mut v81: u32 = v78.wrapping_add(464161097u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = v54 ^ 245u32;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v84 & 478u32;
    let mut v86: u32 = v83.wrapping_add(8114415u32);
    let mut v87: u32 = v86.wrapping_sub(v85);
    let mut v88: u32 = v87 ^ 2867439u32;
    let mut v89: u32 = v88 << 1 as u64;
    let mut v90: u32 = v89 & 13354u32;
    let mut v91: u32 = v88.wrapping_add(950508053u32);
    let mut v92: u32 = v91.wrapping_sub(v90);
    let mut v93: u32 = v92 ^ 955747028u32;
    let mut v94: u32 = v56 ^ 139u32;
    let mut v95: u32 = v93.wrapping_mul(5621u32);
    let mut v96: u32 = v94 << 1 as u64;
    let mut v97: u32 = v96 & 198u32;
    let mut v98: u32 = v93.wrapping_mul(11242u32);
    let mut v99: u32 = v94.wrapping_add(1469670243u32);
    let mut v100: u32 = v99.wrapping_sub(v97);
    let mut v101: u32 = v100 ^ 379352931u32;
    let mut v102: u32 = v101 << 1 as u64;
    let mut v103: u32 = v95 ^ 3756326350u32;
    let mut v104: u32 = v102 & 8780u32;
    let mut v105: u32 = v101.wrapping_add(247648550u32);
    let mut v106: u32 = v105.wrapping_sub(v104);
    let mut v107: u32 = v98 & 1070201756u32;
    let mut v108: u32 = v106 ^ 1338492274u32;
    let mut v109: u32 = v108.wrapping_mul(5621u32);
    let mut v110: u32 = v108.wrapping_mul(11242u32);
    let mut v111: u32 = v109 ^ 2012837887u32;
    let mut v112: u32 = v110 & 1878192126u32;
    let mut v113: u32 = v112.wrapping_add(2314157867u32);
    let mut v114: u32 = v113.wrapping_add(v111);
    let mut v115: u32 = v82 ^ 430444363u32;
    let mut v116: u32 = v103.wrapping_add(570669404u32);
    let mut v117: u32 = v116.wrapping_add(v107);
    let mut v118: u32 = v115.wrapping_mul(5621u32);
    let mut v119: u32 = v118 ^ 467435517u32;
    let mut v120: u32 = v115.wrapping_mul(11242u32);
    let mut v121: u64 = v114 as u64;
    let mut v122: u64 = v121
        .wrapping_mul(2859588109 as u64);
    let mut v123: u32 = v120 & 934871034u32;
    let mut v124: u32 = v123.wrapping_add(3859560237u32);
    let mut v125: u32 = v124.wrapping_add(v119);
    let mut v126: u64 = v125 as u64;
    let mut v127: u64 = v126
        .wrapping_mul(2859588109 as u64);
    let mut v128: u64 = v127 >> 44 as u64;
    let mut v129: u32 = (v53 as u64 >> 24 as u64)
        as u32;
    let mut v130: u32 = v129 ^ 77u32;
    let mut v131: u32 = v130.wrapping_mul(5621u32);
    let mut v132: u32 = v131 ^ 1604051157u32;
    let mut v133: u32 = v128 as u32;
    let mut v134: u32 = v133.wrapping_mul(4294961144u32);
    let mut v135: u32 = v130.wrapping_mul(11242u32);
    let mut v136: u32 = v135 & 3654058u32;
    let mut v137: u32 = v136.wrapping_add(2722944597u32);
    let mut v138: u32 = v137.wrapping_add(v132);
    let mut v139: u32 = v134.wrapping_add(v125);
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = v138 as u64;
    let mut v142: u64 = v141
        .wrapping_mul(2859588109 as u64);
    let mut v143: u64 = v142 >> 44 as u64;
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144.wrapping_mul(4294961144u32);
    let mut v146: u64 = v23.wrapping_add(v140);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u32 = v147 as u32;
    let mut v149: u32 = v148 & 255u32;
    let mut v150: u32 = v145.wrapping_add(v138);
    let mut v151: u64 = v150 as u64;
    let mut v152: u64 = v23.wrapping_add(v151);
    let mut v153: u64 = prefix_read_sized::<1>(ctx, v152);
    let mut v154: u32 = v153 as u32;
    let mut v155: u32 = v154 & 255u32;
    let mut v156: u32 = v12.wrapping_mul(6419u32);
    let mut v157: u64 = v122 >> 44 as u64;
    let mut v158: u32 = v156.wrapping_add(2258703316u32);
    let mut v159: u64 = v158 as u64;
    let mut v160: u64 = v159
        .wrapping_mul(125400505 as u64);
    let mut v161: u64 = v160 >> 40 as u64;
    let mut v162: u32 = v157 as u32;
    let mut v163: u32 = v162.wrapping_mul(4294961144u32);
    let mut v164: u32 = v161 as u32;
    let mut v165: u32 = v164.wrapping_mul(4294958528u32);
    let mut v166: u32 = v165.wrapping_add(v158);
    let mut v167: u64 = v166 as u64;
    let mut v168: u32 = v155 ^ 50u32;
    let mut v169: u32 = v163.wrapping_add(v114);
    let mut v170: u64 = v169 as u64;
    let mut v171: u32 = v155 << 1 as u64;
    let mut v172: u32 = v171 & 18u32;
    let mut v173: u32 = v168.wrapping_sub(v172);
    let mut v174: u32 = v173 << 16 as u64;
    let mut v175: u32 = v149 ^ 50u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 496u32;
    let mut v178: u64 = v23.wrapping_add(v170);
    let mut v179: u64 = prefix_read_sized::<1>(ctx, v178);
    let mut v180: u32 = v179 as u32;
    let mut v181: u32 = v180 & 255u32;
    let mut v182: u32 = v175.wrapping_sub(v177);
    let mut v183: u32 = v182 << 8 as u64;
    let mut v184: u32 = v174.wrapping_add(3741908992u32);
    let mut v185: u32 = v184 ^ 3741908992u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 292945920u32;
    let mut v188: u32 = v185.wrapping_add(146482229u32);
    let mut v189: u32 = v188.wrapping_sub(v187);
    let mut v190: u32 = v183.wrapping_add(2470246400u32);
    let mut v191: u32 = v190 ^ 2470246400u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v194: u64 = prefix_read_sized::<8>(ctx, v193);
    let mut v195: u64 = v194
        .wrapping_add(2390 as u64);
    let mut v196: u64 = prefix_read_sized::<1>(ctx, v195);
    let mut v197: u32 = v192 & 979377152u32;
    let mut v198: u32 = v191.wrapping_add(489688706u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v181 ^ 50u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 322u32;
    let mut v203: u32 = v200.wrapping_add(262548385u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u64 = v7
        .wrapping_add(1730 as u64);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v205);
    let mut v207: u64 = v206 & (255 as u64);
    let mut v208: u64 = v1
        .wrapping_add(18446744073709550768 as u64);
    prefix_write_sized::<8>(ctx, v208, v207);
    let mut v210: u32 = v189 ^ 146482229u32;
    let mut v211: u32 = v199 ^ 489688706u32;
    let mut v212: u32 = v211 | v210;
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u32 = v213 & 470382768u32;
    let mut v215: u32 = v212.wrapping_add(235191384u32);
    let mut v216: u32 = v215.wrapping_sub(v214);
    let mut v217: u64 = v117 as u64;
    let mut v218: u64 = v217
        .wrapping_mul(2859588109 as u64);
    let mut v219: u64 = v218 >> 44 as u64;
    let mut v220: u32 = v219 as u32;
    let mut v221: u32 = v220.wrapping_mul(4294961144u32);
    let mut v222: u32 = v221.wrapping_add(v117);
    let mut v223: u64 = v222 as u64;
    let mut v224: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v225: u64 = prefix_read_sized::<8>(ctx, v224);
    let mut v226: u64 = v225
        .wrapping_add(577 as u64);
    let mut v227: u64 = prefix_read_sized::<1>(ctx, v226);
    let mut v228: u64 = v227 & (255 as u64);
    let mut v229: u64 = v1
        .wrapping_add(18446744073709550912 as u64);
    prefix_write_sized::<8>(ctx, v229, v228);
    let mut v231: u32 = v216 ^ 235191384u32;
    let mut v232: u32 = v204 ^ 262548385u32;
    let mut v233: u64 = v23.wrapping_add(v223);
    let mut v234: u64 = prefix_read_sized::<1>(ctx, v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 & 255u32;
    let mut v237: u32 = v231 | v232;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 9825586u32;
    let mut v240: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v240);
    let mut v242: u64 = v241
        .wrapping_add(2898 as u64);
    let mut v243: u64 = prefix_read_sized::<1>(ctx, v242);
    let mut v244: u64 = v243 & (255 as u64);
    let mut v245: u64 = v1
        .wrapping_add(18446744073709550640 as u64);
    prefix_write_sized::<8>(ctx, v245, v244);
    let mut v247: u32 = v237.wrapping_sub(v239);
    let mut v248: u32 = v247 << 8 as u64;
    let mut v249: u32 = v248.wrapping_add(3405158656u32);
    let mut v250: u32 = v249 ^ 3405158656u32;
    let mut v251: u32 = v250 << 1 as u64;
    let mut v252: u32 = v251 & 3694683648u32;
    let mut v253: u32 = v250.wrapping_add(1847341837u32);
    let mut v254: u32 = v253.wrapping_sub(v252);
    let mut v255: u32 = v236 ^ 50u32;
    let mut v256: u32 = v255 << 1 as u64;
    let mut v257: u32 = v256 & 296u32;
    let mut v258: u32 = v255.wrapping_add(35703444u32);
    let mut v259: u32 = v258.wrapping_sub(v257);
    let mut v260: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v261: u64 = prefix_read_sized::<8>(ctx, v260);
    let mut v262: u64 = v261
        .wrapping_add(3156 as u64);
    let mut v263: u64 = prefix_read_sized::<1>(ctx, v262);
    let mut v264: u64 = v263 & (255 as u64);
    let mut v265: u64 = v1
        .wrapping_add(18446744073709550760 as u64);
    prefix_write_sized::<8>(ctx, v265, v264);
    let mut v267: u32 = v259 ^ 35703444u32;
    let mut v268: u32 = v254 ^ 1847341837u32;
    let mut v269: u32 = v268 | v267;
    let mut v270: u32 = v269 << 1 as u64;
    let mut v271: u32 = v270 & 2615131752u32;
    let mut v272: u32 = v269.wrapping_add(1307565876u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u64 = v273 as u64;
    let mut v275: u64 = v11
        .wrapping_add(190 as u64);
    let mut v276: u64 = prefix_read_sized::<1>(ctx, v275);
    let mut v277: u64 = v276 & (255 as u64);
    let mut v278: u64 = v1
        .wrapping_add(18446744073709550848 as u64);
    prefix_write_sized::<8>(ctx, v278, v277);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v281: u64 = prefix_read_sized::<8>(ctx, v280);
    let mut v282: u64 = v281
        .wrapping_add(4658 as u64);
    let mut v283: u64 = prefix_read_sized::<1>(ctx, v282);
    let mut v284: u64 = v283 & (255 as u64);
    let mut v285: u64 = v1
        .wrapping_add(18446744073709550688 as u64);
    prefix_write_sized::<8>(ctx, v285, v284);
    let mut v287: u64 = v7
        .wrapping_add(3323 as u64);
    let mut v288: u64 = prefix_read_sized::<1>(ctx, v287);
    let mut v289: u64 = v288 & (255 as u64);
    let mut v290: u64 = v1
        .wrapping_add(18446744073709550928 as u64);
    prefix_write_sized::<8>(ctx, v290, v289);
    let mut v292: u64 = v9.wrapping_add(46 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u64 = v293 & (255 as u64);
    let mut v295: u64 = v1
        .wrapping_add(18446744073709550792 as u64);
    prefix_write_sized::<8>(ctx, v295, v294);
    let mut v297: u64 = v11
        .wrapping_add(5553 as u64);
    let mut v298: u64 = prefix_read_sized::<1>(ctx, v297);
    let mut v299: u64 = v298 & (255 as u64);
    let mut v300: u64 = v1
        .wrapping_add(18446744073709550856 as u64);
    prefix_write_sized::<8>(ctx, v300, v299);
    let mut v302: u64 = v225
        .wrapping_add(1305 as u64);
    let mut v303: u64 = prefix_read_sized::<1>(ctx, v302);
    let mut v304: u64 = v303 & (255 as u64);
    let mut v305: u64 = v1
        .wrapping_add(18446744073709550776 as u64);
    prefix_write_sized::<8>(ctx, v305, v304);
    let mut v307: u64 = v7
        .wrapping_add(5796 as u64);
    let mut v308: u64 = prefix_read_sized::<1>(ctx, v307);
    let mut v309: u64 = v308 & (255 as u64);
    let mut v310: u64 = v1
        .wrapping_add(18446744073709550840 as u64);
    prefix_write_sized::<8>(ctx, v310, v309);
    let mut v312: u64 = v281
        .wrapping_add(2519 as u64);
    let mut v313: u64 = prefix_read_sized::<1>(ctx, v312);
    let mut v314: u64 = v313 & (255 as u64);
    let mut v315: u64 = v1
        .wrapping_add(18446744073709550744 as u64);
    prefix_write_sized::<8>(ctx, v315, v314);
    let mut v317: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v318: u64 = prefix_read_sized::<8>(ctx, v317);
    let mut v319: u64 = v318
        .wrapping_add(5136 as u64);
    let mut v320: u64 = prefix_read_sized::<1>(ctx, v319);
    let mut v321: u64 = v320 & (255 as u64);
    let mut v322: u64 = v1
        .wrapping_add(18446744073709550824 as u64);
    prefix_write_sized::<8>(ctx, v322, v321);
    let mut v324: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v325: u64 = prefix_read_sized::<8>(ctx, v324);
    let mut v326: u64 = v325
        .wrapping_add(5667 as u64);
    let mut v327: u64 = prefix_read_sized::<1>(ctx, v326);
    let mut v328: u64 = v327 & (255 as u64);
    let mut v329: u64 = v1
        .wrapping_add(18446744073709550672 as u64);
    prefix_write_sized::<8>(ctx, v329, v328);
    let mut v331: u64 = v11
        .wrapping_add(668 as u64);
    let mut v332: u64 = prefix_read_sized::<1>(ctx, v331);
    let mut v333: u64 = v332 & (255 as u64);
    let mut v334: u64 = v1
        .wrapping_add(18446744073709550704 as u64);
    prefix_write_sized::<8>(ctx, v334, v333);
    let mut v336: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v337: u64 = prefix_read_sized::<8>(ctx, v336);
    let mut v338: u64 = v337
        .wrapping_add(6122 as u64);
    let mut v339: u64 = prefix_read_sized::<1>(ctx, v338);
    let mut v340: u64 = v339 & (255 as u64);
    let mut v341: u64 = v1
        .wrapping_add(18446744073709550888 as u64);
    prefix_write_sized::<8>(ctx, v341, v340);
    let mut v343: u64 = v11
        .wrapping_add(6016 as u64);
    let mut v344: u64 = prefix_read_sized::<1>(ctx, v343);
    let mut v345: u64 = v344 & (255 as u64);
    let mut v346: u64 = v1
        .wrapping_add(18446744073709550656 as u64);
    prefix_write_sized::<8>(ctx, v346, v345);
    let mut v348: u64 = v337
        .wrapping_add(3505 as u64);
    let mut v349: u64 = prefix_read_sized::<1>(ctx, v348);
    let mut v350: u64 = v349 & (255 as u64);
    let mut v351: u64 = v1
        .wrapping_add(18446744073709550664 as u64);
    prefix_write_sized::<8>(ctx, v351, v350);
    let mut v353: u64 = v261
        .wrapping_add(3634 as u64);
    let mut v354: u64 = prefix_read_sized::<1>(ctx, v353);
    let mut v355: u64 = v354 & (255 as u64);
    let mut v356: u64 = v1
        .wrapping_add(18446744073709550800 as u64);
    prefix_write_sized::<8>(ctx, v356, v355);
    let mut v358: u64 = v9
        .wrapping_add(4385 as u64);
    let mut v359: u64 = prefix_read_sized::<1>(ctx, v358);
    let mut v360: u64 = v359 & (255 as u64);
    let mut v361: u64 = v1
        .wrapping_add(18446744073709550864 as u64);
    prefix_write_sized::<8>(ctx, v361, v360);
    let mut v363: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    let mut v364: u64 = prefix_read_sized::<8>(ctx, v363);
    let mut v365: u64 = v364
        .wrapping_add(3778 as u64);
    let mut v366: u64 = prefix_read_sized::<1>(ctx, v365);
    let mut v367: u64 = v366 & (255 as u64);
    let mut v368: u64 = v1
        .wrapping_add(18446744073709550952 as u64);
    prefix_write_sized::<8>(ctx, v368, v367);
    let mut v370: u64 = v225
        .wrapping_add(4620 as u64);
    let mut v371: u64 = prefix_read_sized::<1>(ctx, v370);
    let mut v372: u64 = v371 & (255 as u64);
    let mut v373: u64 = v1
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<8>(ctx, v373, v372);
    let mut v375: u64 = v337
        .wrapping_add(8 as u64);
    let mut v376: u64 = prefix_read_sized::<1>(ctx, v375);
    let mut v377: u64 = v376 & (255 as u64);
    let mut v378: u64 = v1
        .wrapping_add(18446744073709550896 as u64);
    prefix_write_sized::<8>(ctx, v378, v377);
    let mut v380: u64 = v1
        .wrapping_add(18446744073709551328 as u64);
    let mut v381: u64 = prefix_read_sized::<8>(ctx, v380);
    let mut v382: u64 = v381
        .wrapping_add(2678 as u64);
    let mut v383: u64 = prefix_read_sized::<1>(ctx, v382);
    let mut v384: u64 = v383 & (255 as u64);
    let mut v385: u64 = v1
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<8>(ctx, v385, v384);
    let mut v387: u64 = v281
        .wrapping_add(926 as u64);
    let mut v388: u64 = prefix_read_sized::<1>(ctx, v387);
    let mut v389: u64 = v388 & (255 as u64);
    let mut v390: u64 = v1
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<8>(ctx, v390, v389);
    let mut v392: u64 = v325
        .wrapping_add(1434 as u64);
    let mut v393: u64 = prefix_read_sized::<1>(ctx, v392);
    let mut v394: u64 = v393 & (255 as u64);
    let mut v395: u64 = v1
        .wrapping_add(18446744073709550992 as u64);
    prefix_write_sized::<8>(ctx, v395, v394);
    let mut v397: u64 = v261
        .wrapping_add(4423 as u64);
    let mut v398: u64 = prefix_read_sized::<1>(ctx, v397);
    let mut v399: u64 = v398 & (255 as u64);
    let mut v400: u64 = v1
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<8>(ctx, v400, v399);
    let mut v402: u64 = v225
        .wrapping_add(3012 as u64);
    let mut v403: u64 = prefix_read_sized::<1>(ctx, v402);
    let mut v404: u64 = v403 & (255 as u64);
    let mut v405: u64 = v1
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<8>(ctx, v405, v404);
    let mut v407: u64 = v1
        .wrapping_add(18446744073709551384 as u64);
    let mut v408: u64 = prefix_read_sized::<8>(ctx, v407);
    let mut v409: u64 = v408
        .wrapping_add(4734 as u64);
    let mut v410: u64 = prefix_read_sized::<1>(ctx, v409);
    let mut v411: u64 = v410 & (255 as u64);
    let mut v412: u64 = v1
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<8>(ctx, v412, v411);
    let mut v414: u64 = v11
        .wrapping_add(1525 as u64);
    let mut v415: u64 = prefix_read_sized::<1>(ctx, v414);
    let mut v416: u64 = v415 & (255 as u64);
    let mut v417: u64 = v1
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<8>(ctx, v417, v416);
    let mut v419: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    let mut v420: u64 = prefix_read_sized::<8>(ctx, v419);
    let mut v421: u64 = v420
        .wrapping_add(4294 as u64);
    let mut v422: u64 = prefix_read_sized::<1>(ctx, v421);
    let mut v423: u64 = v422 & (255 as u64);
    let mut v424: u64 = v1
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<8>(ctx, v424, v423);
    let mut v426: u64 = v325
        .wrapping_add(539 as u64);
    let mut v427: u64 = prefix_read_sized::<1>(ctx, v426);
    let mut v428: u64 = v427 & (255 as u64);
    let mut v429: u64 = v1
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<8>(ctx, v429, v428);
    let mut v431: u64 = v337
        .wrapping_add(4074 as u64);
    let mut v432: u64 = prefix_read_sized::<1>(ctx, v431);
    let mut v433: u64 = v432 & (255 as u64);
    let mut v434: u64 = v1
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v434, v433);
    let mut v436: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v437: u64 = v436
        .wrapping_add(2807 as u64);
    let mut v438: u64 = prefix_read_sized::<1>(ctx, v437);
    let mut v439: u64 = v438 & (255 as u64);
    let mut v440: u64 = v1
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v440, v439);
    let mut v442: u64 = v7
        .wrapping_add(4643 as u64);
    let mut v443: u64 = prefix_read_sized::<1>(ctx, v442);
    let mut v444: u64 = v443 & (255 as u64);
    let mut v445: u64 = v1
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v445, v444);
    let mut v447: u64 = v318
        .wrapping_add(3687 as u64);
    let mut v448: u64 = prefix_read_sized::<1>(ctx, v447);
    let mut v449: u64 = v448 & (255 as u64);
    let mut v450: u64 = v1
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v450, v449);
    let mut v452: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v453: u64 = prefix_read_sized::<8>(ctx, v452);
    let mut v454: u64 = v453
        .wrapping_add(4309 as u64);
    let mut v455: u64 = prefix_read_sized::<1>(ctx, v454);
    let mut v456: u64 = v455 & (255 as u64);
    let mut v457: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v457, v456);
    let mut v459: u64 = v225
        .wrapping_add(2587 as u64);
    let mut v460: u64 = prefix_read_sized::<1>(ctx, v459);
    let mut v461: u64 = v460 & (255 as u64);
    let mut v462: u64 = v1
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v462, v461);
    let mut v464: u64 = v337
        .wrapping_add(2792 as u64);
    let mut v465: u64 = prefix_read_sized::<1>(ctx, v464);
    let mut v466: u64 = v465 & (255 as u64);
    let mut v467: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v467, v466);
    let mut v469: u64 = v1
        .wrapping_add(18446744073709551376 as u64);
    let mut v470: u64 = prefix_read_sized::<8>(ctx, v469);
    let mut v471: u64 = v470
        .wrapping_add(2056 as u64);
    let mut v472: u64 = prefix_read_sized::<1>(ctx, v471);
    let mut v473: u64 = v472 & (255 as u64);
    let mut v474: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v474, v473);
    let mut v476: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v477: u64 = prefix_read_sized::<8>(ctx, v476);
    let mut v478: u64 = v477
        .wrapping_add(448 as u64);
    let mut v479: u64 = prefix_read_sized::<1>(ctx, v478);
    let mut v480: u64 = v479 & (255 as u64);
    let mut v481: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v481, v480);
    let mut v483: u64 = v436
        .wrapping_add(3581 as u64);
    let mut v484: u64 = prefix_read_sized::<1>(ctx, v483);
    let mut v485: u64 = v484 & (255 as u64);
    let mut v486: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v486, v485);
    let mut v488: u64 = v318
        .wrapping_add(774 as u64);
    let mut v489: u64 = prefix_read_sized::<1>(ctx, v488);
    let mut v490: u64 = v489 & (255 as u64);
    let mut v491: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v491, v490);
    let mut v493: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    let mut v494: u64 = prefix_read_sized::<8>(ctx, v493);
    let mut v495: u64 = v494
        .wrapping_add(3854 as u64);
    let mut v496: u64 = prefix_read_sized::<1>(ctx, v495);
    let mut v497: u64 = v496 & (255 as u64);
    let mut v498: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v498, v497);
    let mut v500: u64 = v436
        .wrapping_add(994 as u64);
    let mut v501: u64 = prefix_read_sized::<1>(ctx, v500);
    let mut v502: u64 = v501 & (255 as u64);
    let mut v503: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v503, v502);
    let mut v505: u64 = v9
        .wrapping_add(2496 as u64);
    let mut v506: u64 = prefix_read_sized::<1>(ctx, v505);
    let mut v507: u64 = v506 & (255 as u64);
    let mut v508: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v508, v507);
    let mut v510: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v511: u64 = prefix_read_sized::<8>(ctx, v510);
    let mut v512: u64 = v511
        .wrapping_add(372 as u64);
    let mut v513: u64 = prefix_read_sized::<1>(ctx, v512);
    let mut v514: u64 = v513 & (255 as u64);
    let mut v515: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v515, v514);
    let mut v517: u64 = v477
        .wrapping_add(228 as u64);
    let mut v518: u64 = prefix_read_sized::<1>(ctx, v517);
    let mut v519: u64 = v518 & (255 as u64);
    let mut v520: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v520, v519);
    let mut v522: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v523: u64 = v167 << 2 as u64;
    let mut v524: u64 = v522.wrapping_add(v523);
    prefix_write_sized::<4>(ctx, v524, v274);
    let mut v526: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v527: u64 = prefix_read_sized::<8>(ctx, v526);
    let mut v528: u64 = v5 & (4294967295 as u64);
    let mut v529: u8 = ((v528 == (550325165 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v530: u64 = v5.wrapping_add(1 as u64);
    let mut v531: u64 = v530 & (4294967295 as u64);
    let mut v532: u64 = v196 & (255 as u64);
    let mut v533: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v534: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v535: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v536: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v537: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v538: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v539: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v540: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v541: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v542: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v543: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v544: u64 = (if v529 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v545: u32 = v527 as u32;
    let mut v546: u64 = v527.wrapping_add(v544);
    let mut v547: u64 = v546 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v526, v547);
    let mut v549: u32 = v529 as u32;
    let mut v550: u32 = v545.wrapping_add(v549);
    let mut v551: u64 = v550 as u64;
    let mut v552: u64 = v550 as i32 as u64;
    let mut v553: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v554: u64 = v552 << 2 as u64;
    let mut v555: u64 = v553.wrapping_add(v554);
    let mut v556: u64 = prefix_read_sized::<4>(ctx, v555);
    let mut v557: u64 = v556 << 32 as u64;
    let mut v558: u64 = (v557 as i64 >> 32 as u64)
        as u64;
    let mut v559: u64 = p1
        .wrapping_add(3051328 as u64);
    let mut v560: u64 = v558.wrapping_add(v559);
    let mut v561: u8 = ((v560 < v558) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v562: u64 = (18446744073706500287 as u64)
        .wrapping_sub(p1);
    let mut v563: u64 = v562 ^ v558;
    let mut v564: u64 = v560 ^ v558;
    let mut v565: u64 = v564 & v563;
    let mut v566: u8 = ((v560 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v567: u8 = v560 as u8;
    let mut v568: u8 = (v567 as u64 >> 4 as u64)
        as u8;
    let mut v569: u8 = v568 ^ v567;
    let mut v570: u8 = (v569 as u64 >> 2 as u64)
        as u8;
    let mut v571: u8 = v570 ^ v569;
    let mut v572: u8 = (v571 as u64 >> 1 as u64)
        as u8;
    let mut v573: u8 = v572 ^ v571;
    *p0 = v559;
    *v543 = v551;
    *v542 = v477;
    *v541 = v436;
    *v540 = v560;
    *v539 = v281;
    *v0 = v1;
    *v2 = v3;
    *v538 = v225;
    *v4 = v531;
    *v537 = v532;
    *v6 = v7;
    *v536 = v337;
    *v535 = v318;
    *v8 = v9;
    *v10 = v11;
    let mut v590: u8 = v573 << 2 as u64;
    let mut v591: u8 = v590 & 4u8;
    let mut v592: u8 = v561;
    let mut v593: u8 = v591 | v592;
    let mut v594: u8 = v593 ^ 4u8;
    let mut v595: u64 = v594 as u64;
    let mut v596: u64 = (if v566 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v597: u64 = v560 >> 56 as u64;
    let mut v598: u64 = v597 & (128 as u64);
    let mut v599: u64 = v565 >> 52 as u64;
    let mut v600: u64 = v599 & (2048 as u64);
    let mut v601: u64 = v598 | v596;
    let mut v602: u64 = v601 | v600;
    let mut v603: u64 = v602 | v595;
    *v534 = v603;
    *v533 = 2245 as u64;
    let mut v606: u64 = v560.wrapping_sub(p1);
    return v606;
}
pub(crate) unsafe fn temari_spc_key_setup_2e9615(ctx: *mut super::prefix_context, 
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
        .wrapping_add(18446744073709546312 as u64);
    let mut v21: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v22: u64 = v6
        .wrapping_add(18446744073709550496 as u64);
    let mut v23: u64 = prefix_read_sized::<4>(ctx, v22);
    let mut v24: u64 = v21.wrapping_sub(v23);
    let mut v25: u64 = v24 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v20, v25);
    let mut v27: u64 = v6
        .wrapping_add(18446744073709541208 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v6
        .wrapping_add(18446744073709550200 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v6
        .wrapping_add(18446744073709541216 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v6
        .wrapping_add(18446744073709550184 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v6
        .wrapping_add(18446744073709546400 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v6
        .wrapping_add(18446744073709550320 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v6
        .wrapping_add(18446744073709549360 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v6
        .wrapping_add(18446744073709550352 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v6
        .wrapping_add(18446744073709546416 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v6
        .wrapping_add(18446744073709550344 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v56.wrapping_sub(v58);
    let mut v60: u64 = v59 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v60);
    let mut v62: u64 = v6
        .wrapping_add(18446744073709545896 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v6
        .wrapping_add(18446744073709550448 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v63.wrapping_sub(v65);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v67);
    let mut v69: u64 = v6
        .wrapping_add(18446744073709541232 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v6
        .wrapping_add(18446744073709550552 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v70.wrapping_sub(v72);
    let mut v74: u64 = v73 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v74);
    let mut v76: u64 = v6
        .wrapping_add(18446744073709541224 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u64 = v6
        .wrapping_add(18446744073709550136 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v77.wrapping_sub(v79);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v76, v81);
    let mut v83: u64 = v6
        .wrapping_add(18446744073709550736 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u32 = v84 as u32;
    let mut v86: u32 = v85 ^ 50u32;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 170u32;
    let mut v89: u32 = v86.wrapping_sub(v88);
    let mut v90: u32 = v12 as u32;
    let mut v91: u32 = v90 ^ 50u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 65412u32;
    let mut v94: u32 = v91.wrapping_sub(v93);
    let mut v95: u32 = v94 << 16 as u64;
    let mut v96: u32 = v95.wrapping_add(717357056u32);
    let mut v97: u32 = v96 ^ 717357056u32;
    let mut v98: u32 = v96 & 1114112u32;
    let mut v99: u32 = v97 & 1201340416u32;
    let mut v100: u32 = v99 ^ v98;
    let mut v101: u32 = v97.wrapping_add(126539951u32);
    let mut v102: u32 = v100 << 1 as u64;
    let mut v103: u32 = v101.wrapping_sub(v102);
    let mut v104: u32 = v89 << 8 as u64;
    let mut v105: u32 = v104.wrapping_add(1719620864u32);
    let mut v106: u32 = v105 ^ 1719620864u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 244083200u32;
    let mut v109: u32 = v106.wrapping_add(122041831u32);
    let mut v110: u32 = v109.wrapping_sub(v108);
    let mut v111: u32 = v103 ^ 126539951u32;
    let mut v112: u32 = v110 ^ 122041831u32;
    let mut v113: u32 = v112 | v111;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 599336754u32;
    let mut v116: u32 = v113.wrapping_add(299668377u32);
    let mut v117: u32 = v116.wrapping_sub(v115);
    let mut v118: u64 = v6
        .wrapping_add(18446744073709550728 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = v120 ^ 50u32;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 168u32;
    let mut v124: u32 = v121.wrapping_add(1600346708u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u32 = v117 ^ 299668377u32;
    let mut v127: u32 = v125 ^ 1600346708u32;
    let mut v128: u32 = v126 | v127;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 603548u32;
    let mut v131: u32 = v128.wrapping_sub(v130);
    let mut v132: u32 = v131 << 8 as u64;
    let mut v133: u32 = v132.wrapping_add(2224737792u32);
    let mut v134: u32 = v133 ^ 2224737792u32;
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 593877504u32;
    let mut v137: u32 = v134.wrapping_add(296938999u32);
    let mut v138: u32 = v137.wrapping_sub(v136);
    let mut v139: u64 = v6
        .wrapping_add(18446744073709550680 as u64);
    let mut v140: u64 = prefix_read_sized::<8>(ctx, v139);
    let mut v141: u64 = v140 & (4294967295 as u64);
    let mut v142: u64 = v141 ^ (50 as u64);
    let mut v143: u64 = v142 << 1 as u64;
    let mut v144: u64 = v143 & (106 as u64);
    let mut v145: u64 = v142.wrapping_sub(v144);
    let mut v146: u32 = v145 as u32;
    let mut v147: u32 = v146.wrapping_add(250815285u32);
    let mut v148: u32 = v138 ^ 296938999u32;
    let mut v149: u32 = v147 ^ 250815285u32;
    let mut v150: u32 = v148 | v149;
    let mut v151: u64 = v150 as u64;
    let mut v152: u64 = v6
        .wrapping_add(18446744073709546432 as u64);
    prefix_write_sized::<8>(ctx, v152, v151);
    let mut v154: u64 = v6
        .wrapping_add(18446744073709550768 as u64);
    let mut v155: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v156: u32 = v155 as u32;
    let mut v157: u32 = v156 ^ 50u32;
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 98u32;
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u64 = v6
        .wrapping_add(18446744073709550760 as u64);
    let mut v162: u64 = prefix_read_sized::<8>(ctx, v161);
    let mut v163: u64 = v162 & (4294967295 as u64);
    let mut v164: u64 = v163 ^ (50 as u64);
    let mut v165: u64 = v164 << 1 as u64;
    let mut v166: u64 = v165 & (4294967282 as u64);
    let mut v167: u64 = v164.wrapping_sub(v166);
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = v168.wrapping_add(755002873u32);
    let mut v170: u32 = v160 << 16 as u64;
    let mut v171: u32 = v170.wrapping_add(3543203840u32);
    let mut v172: u32 = v171 ^ 3543203840u32;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 308543488u32;
    let mut v175: u32 = v172.wrapping_add(154288110u32);
    let mut v176: u32 = v175.wrapping_sub(v174);
    let mut v177: u32 = v169 << 8 as u64;
    let mut v178: u32 = v177 ^ 7207168u32;
    let mut v179: u64 = v178 as u64;
    prefix_write_sized::<8>(ctx, v139, v179);
    let mut v181: u32 = v178 << 1 as u64;
    let mut v182: u64 = v181 as u64;
    let mut v183: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v183, v182);
    let mut v185: u32 = v181 & 2893452800u32;
    let mut v186: u32 = v178.wrapping_add(1446726430u32);
    let mut v187: u32 = v186.wrapping_sub(v185);
    let mut v188: u32 = v176 ^ 154288110u32;
    let mut v189: u32 = v187 ^ 1446726430u32;
    let mut v190: u32 = v189 | v188;
    let mut v191: u32 = v190 << 1 as u64;
    let mut v192: u32 = v191 & 1873518870u32;
    let mut v193: u32 = v190.wrapping_add(936759435u32);
    let mut v194: u32 = v193.wrapping_sub(v192);
    let mut v195: u64 = v6
        .wrapping_add(18446744073709550640 as u64);
    let mut v196: u64 = prefix_read_sized::<8>(ctx, v195);
    let mut v197: u64 = v196 ^ (50 as u64);
    let mut v198: u64 = v196 << 1 as u64;
    let mut v199: u64 = v198 & (4294967178 as u64);
    let mut v200: u64 = v197.wrapping_sub(v199);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201.wrapping_add(508872389u32);
    let mut v203: u32 = v194 ^ 936759435u32;
    let mut v204: u32 = v202 ^ 508872389u32;
    let mut v205: u32 = v203 | v204;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 12771784u32;
    let mut v208: u32 = v205.wrapping_sub(v207);
    let mut v209: u32 = v208 << 8 as u64;
    let mut v210: u32 = v209.wrapping_add(1634788352u32);
    let mut v211: u32 = v210 ^ 1634788352u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 1806543872u32;
    let mut v214: u32 = v211.wrapping_add(903272039u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u64 = v6
        .wrapping_add(18446744073709550912 as u64);
    let mut v217: u64 = prefix_read_sized::<8>(ctx, v216);
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = v218 ^ 50u32;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 56u32;
    let mut v222: u32 = v219.wrapping_add(431817756u32);
    let mut v223: u32 = v222.wrapping_sub(v221);
    let mut v224: u32 = v215 ^ 903272039u32;
    let mut v225: u32 = v223 ^ 431817756u32;
    let mut v226: u32 = v224 | v225;
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v6
        .wrapping_add(18446744073709549352 as u64);
    prefix_write_sized::<8>(ctx, v228, v227);
    let mut v230: u64 = v6
        .wrapping_add(18446744073709550928 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u64 = v231 ^ (50 as u64);
    let mut v233: u64 = v231 << 1 as u64;
    let mut v234: u64 = v233 & (65416 as u64);
    let mut v235: u64 = v232.wrapping_sub(v234);
    let mut v236: u64 = v6
        .wrapping_add(18446744073709550848 as u64);
    let mut v237: u64 = prefix_read_sized::<8>(ctx, v236);
    let mut v238: u32 = v237 as u32;
    let mut v239: u32 = v238 ^ 50u32;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 202u32;
    let mut v242: u32 = v239.wrapping_sub(v241);
    let mut v243: u32 = v235 as u32;
    let mut v244: u32 = v243 << 16 as u64;
    let mut v245: u32 = v244.wrapping_add(2076442624u32);
    let mut v246: u32 = v245 ^ 2076442624u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 3436707840u32;
    let mut v249: u32 = v246.wrapping_add(1718371541u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v242 << 8 as u64;
    let mut v252: u32 = v251.wrapping_add(3918554368u32);
    let mut v253: u32 = v252 ^ 3918554368u32;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 1244116480u32;
    let mut v256: u32 = v253.wrapping_add(622058436u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u32 = v250 ^ 1718371541u32;
    let mut v259: u32 = v257 ^ 622058436u32;
    let mut v260: u32 = v259 | v258;
    let mut v261: u32 = v260 << 1 as u64;
    let mut v262: u32 = v261 & 1921960830u32;
    let mut v263: u32 = v260.wrapping_add(960980415u32);
    let mut v264: u32 = v263.wrapping_sub(v262);
    let mut v265: u32 = v264 ^ 960980415u32;
    let mut v266: u32 = v169 ^ 755002873u32;
    let mut v267: u32 = v265 | v266;
    let mut v268: u32 = v267 << 1 as u64;
    let mut v269: u32 = v268 & 13014026u32;
    let mut v270: u32 = v267.wrapping_sub(v269);
    let mut v271: u32 = v270 << 8 as u64;
    let mut v272: u32 = v271.wrapping_add(3813278976u32);
    let mut v273: u32 = v272 ^ 3813278976u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 3114947072u32;
    let mut v276: u32 = v273.wrapping_add(1557473724u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u64 = v6
        .wrapping_add(18446744073709550688 as u64);
    let mut v279: u64 = prefix_read_sized::<8>(ctx, v278);
    let mut v280: u64 = v279 & (4294967295 as u64);
    let mut v281: u64 = v280 ^ (50 as u64);
    let mut v282: u64 = v281 << 1 as u64;
    let mut v283: u64 = v282 & (4294967290 as u64);
    let mut v284: u64 = v281.wrapping_sub(v283);
    let mut v285: u32 = v284 as u32;
    let mut v286: u32 = v285.wrapping_add(1570984445u32);
    let mut v287: u32 = v277 ^ 1557473724u32;
    let mut v288: u32 = v286 ^ 1570984445u32;
    let mut v289: u32 = v287 | v288;
    let mut v290: u64 = v289 as u64;
    let mut v291: u64 = v6
        .wrapping_add(18446744073709549456 as u64);
    prefix_write_sized::<8>(ctx, v291, v290);
    let mut v293: u64 = v6
        .wrapping_add(18446744073709550856 as u64);
    let mut v294: u64 = prefix_read_sized::<8>(ctx, v293);
    let mut v295: u32 = v294 as u32;
    let mut v296: u32 = v295 ^ 50u32;
    let mut v297: u32 = v296 << 1 as u64;
    let mut v298: u32 = v297 & 140u32;
    let mut v299: u32 = v296.wrapping_sub(v298);
    let mut v300: u64 = v6
        .wrapping_add(18446744073709550776 as u64);
    let mut v301: u64 = prefix_read_sized::<8>(ctx, v300);
    let mut v302: u32 = v301 as u32;
    let mut v303: u32 = v302 ^ 50u32;
    let mut v304: u32 = v303 << 1 as u64;
    let mut v305: u32 = v304 & 348u32;
    let mut v306: u32 = v303.wrapping_sub(v305);
    let mut v307: u64 = v6
        .wrapping_add(18446744073709550840 as u64);
    let mut v308: u64 = prefix_read_sized::<8>(ctx, v307);
    let mut v309: u32 = v308 as u32;
    let mut v310: u32 = v309 ^ 50u32;
    let mut v311: u32 = v310 << 1 as u64;
    let mut v312: u32 = v311 & 194u32;
    let mut v313: u32 = v310.wrapping_add(1137661537u32);
    let mut v314: u32 = v313.wrapping_sub(v312);
    let mut v315: u32 = v299 << 16 as u64;
    let mut v316: u32 = v315.wrapping_add(3091595264u32);
    let mut v317: u32 = v316 ^ 3091595264u32;
    let mut v318: u32 = v317 << 1 as u64;
    let mut v319: u32 = v318 & 3934126080u32;
    let mut v320: u32 = v317.wrapping_add(1967067476u32);
    let mut v321: u32 = v320.wrapping_sub(v319);
    let mut v322: u32 = v306 << 8 as u64;
    let mut v323: u32 = v322.wrapping_add(2897718784u32);
    let mut v324: u32 = v323 ^ 2897718784u32;
    let mut v325: u32 = v324 << 1 as u64;
    let mut v326: u32 = v325 & 1782610944u32;
    let mut v327: u32 = v324.wrapping_add(891305636u32);
    let mut v328: u32 = v327.wrapping_sub(v326);
    let mut v329: u32 = v321 ^ 1967067476u32;
    let mut v330: u32 = v328 ^ 891305636u32;
    let mut v331: u32 = v330 | v329;
    let mut v332: u32 = v331 << 1 as u64;
    let mut v333: u32 = v332 & 4244830874u32;
    let mut v334: u32 = v331.wrapping_add(2122415437u32);
    let mut v335: u32 = v334.wrapping_sub(v333);
    let mut v336: u32 = v335 ^ 2122415437u32;
    let mut v337: u32 = v314 ^ 1137661537u32;
    let mut v338: u32 = v336 | v337;
    let mut v339: u32 = v338 << 1 as u64;
    let mut v340: u32 = v339 & 13608912u32;
    let mut v341: u32 = v338.wrapping_sub(v340);
    let mut v342: u32 = v341 << 8 as u64;
    let mut v343: u32 = v342.wrapping_add(1741940736u32);
    let mut v344: u32 = v343 ^ 1741940736u32;
    let mut v345: u32 = v344 << 1 as u64;
    let mut v346: u32 = v345 & 1084352000u32;
    let mut v347: u32 = v344.wrapping_add(542176208u32);
    let mut v348: u32 = v347.wrapping_sub(v346);
    let mut v349: u64 = v6
        .wrapping_add(18446744073709550792 as u64);
    let mut v350: u64 = prefix_read_sized::<8>(ctx, v349);
    let mut v351: u32 = v350 as u32;
    let mut v352: u32 = v351 ^ 50u32;
    let mut v353: u32 = v352 << 1 as u64;
    let mut v354: u32 = v353 & 160u32;
    let mut v355: u32 = v352.wrapping_add(1109941840u32);
    let mut v356: u32 = v355.wrapping_sub(v354);
    let mut v357: u32 = v348 ^ 542176208u32;
    let mut v358: u32 = v356 ^ 1109941840u32;
    let mut v359: u32 = v357 | v358;
    let mut v360: u64 = v359 as u64;
    let mut v361: u64 = v6
        .wrapping_add(18446744073709549368 as u64);
    prefix_write_sized::<8>(ctx, v361, v360);
    let mut v363: u64 = v6
        .wrapping_add(18446744073709550744 as u64);
    let mut v364: u64 = prefix_read_sized::<8>(ctx, v363);
    let mut v365: u64 = v364 & (4294967295 as u64);
    let mut v366: u64 = v365 ^ (50 as u64);
    let mut v367: u64 = v366 << 1 as u64;
    let mut v368: u64 = v367 & (320 as u64);
    let mut v369: u64 = v366.wrapping_sub(v368);
    let mut v370: u32 = v369 as u32;
    let mut v371: u32 = v370.wrapping_add(1552917920u32);
    let mut v372: u64 = v6
        .wrapping_add(18446744073709550824 as u64);
    let mut v373: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = v374 ^ 50u32;
    let mut v376: u32 = v375 << 1 as u64;
    let mut v377: u32 = v376 & 38u32;
    let mut v378: u32 = v375.wrapping_sub(v377);
    let mut v379: u64 = v6
        .wrapping_add(18446744073709550672 as u64);
    let mut v380: u64 = prefix_read_sized::<8>(ctx, v379);
    let mut v381: u32 = v380 as u32;
    let mut v382: u32 = v381 ^ 50u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 20u32;
    let mut v385: u32 = v382.wrapping_sub(v384);
    let mut v386: u32 = v385.wrapping_add(162761226u32);
    let mut v387: u64 = v386 as u64;
    prefix_write_sized::<8>(ctx, v372, v387);
    let mut v389: u32 = v378 << 16 as u64;
    let mut v390: u32 = v389.wrapping_add(4212326400u32);
    let mut v391: u32 = v390 ^ 4212326400u32;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 4192862208u32;
    let mut v394: u32 = v391.wrapping_add(2096444132u32);
    let mut v395: u32 = v394.wrapping_sub(v393);
    let mut v396: u32 = v386 << 8 as u64;
    let mut v397: u32 = v396 ^ 3012168192u32;
    let mut v398: u32 = v397 << 1 as u64;
    let mut v399: u32 = v398 & 1915357696u32;
    let mut v400: u32 = v397.wrapping_add(957678982u32);
    let mut v401: u32 = v400.wrapping_sub(v399);
    let mut v402: u32 = v395 ^ 2096444132u32;
    let mut v403: u32 = v401 ^ 957678982u32;
    let mut v404: u32 = v403 | v402;
    let mut v405: u32 = v404 << 1 as u64;
    let mut v406: u32 = v405 & 1113832170u32;
    let mut v407: u32 = v404.wrapping_add(556916085u32);
    let mut v408: u32 = v407.wrapping_sub(v406);
    let mut v409: u64 = v6
        .wrapping_add(18446744073709550704 as u64);
    let mut v410: u64 = prefix_read_sized::<8>(ctx, v409);
    let mut v411: u32 = v410 as u32;
    let mut v412: u32 = v411 ^ 50u32;
    let mut v413: u32 = v412 << 1 as u64;
    let mut v414: u32 = v413 & 6u32;
    let mut v415: u32 = v412.wrapping_add(1643971587u32);
    let mut v416: u32 = v415.wrapping_sub(v414);
    let mut v417: u32 = v408 ^ 556916085u32;
    let mut v418: u32 = v416 ^ 1643971587u32;
    let mut v419: u32 = v417 | v418;
    let mut v420: u32 = v419 << 1 as u64;
    let mut v421: u32 = v420 & 14061042u32;
    let mut v422: u32 = v419.wrapping_sub(v421);
    let mut v423: u32 = v422 << 8 as u64;
    let mut v424: u32 = v423.wrapping_add(1799813376u32);
    let mut v425: u32 = v424 ^ 1799813376u32;
    let mut v426: u32 = v425 << 1 as u64;
    let mut v427: u32 = v426 & 1906503680u32;
    let mut v428: u32 = v425.wrapping_add(953251911u32);
    let mut v429: u32 = v428.wrapping_sub(v427);
    let mut v430: u32 = v429 ^ 953251911u32;
    let mut v431: u32 = v371 ^ 1552917920u32;
    let mut v432: u32 = v430 | v431;
    let mut v433: u64 = v432 as u64;
    let mut v434: u64 = v6
        .wrapping_add(18446744073709549520 as u64);
    prefix_write_sized::<8>(ctx, v434, v433);
    let mut v436: u64 = v6
        .wrapping_add(18446744073709550656 as u64);
    let mut v437: u64 = prefix_read_sized::<8>(ctx, v436);
    let mut v438: u32 = v437 as u32;
    let mut v439: u32 = v438 ^ 50u32;
    let mut v440: u32 = v439 << 1 as u64;
    let mut v441: u32 = v440 & 318u32;
    let mut v442: u32 = v439.wrapping_sub(v441);
    let mut v443: u64 = v6
        .wrapping_add(18446744073709550664 as u64);
    let mut v444: u64 = prefix_read_sized::<8>(ctx, v443);
    let mut v445: u32 = v444 as u32;
    let mut v446: u32 = v445 ^ 50u32;
    let mut v447: u32 = v446 << 1 as u64;
    let mut v448: u32 = v447 & 40u32;
    let mut v449: u32 = v446.wrapping_sub(v448);
    let mut v450: u32 = v449.wrapping_add(1490183700u32);
    let mut v451: u32 = v442 << 16 as u64;
    let mut v452: u32 = v451.wrapping_add(530513920u32);
    let mut v453: u32 = v452 ^ 530513920u32;
    let mut v454: u32 = v453 << 1 as u64;
    let mut v455: u32 = v454 & 2931032064u32;
    let mut v456: u32 = v453.wrapping_add(1465526265u32);
    let mut v457: u32 = v456.wrapping_sub(v455);
    let mut v458: u32 = v450 << 8 as u64;
    let mut v459: u32 = v458 ^ 3529905152u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 3971467264u32;
    let mut v462: u32 = v459.wrapping_add(1985733749u32);
    let mut v463: u32 = v462.wrapping_sub(v461);
    let mut v464: u32 = v457 ^ 1465526265u32;
    let mut v465: u32 = v463 ^ 1985733749u32;
    let mut v466: u32 = v465 | v464;
    let mut v467: u32 = v466 << 1 as u64;
    let mut v468: u32 = v467 & 2337389182u32;
    let mut v469: u32 = v466.wrapping_add(1168694591u32);
    let mut v470: u32 = v469.wrapping_sub(v468);
    let mut v471: u64 = v6
        .wrapping_add(18446744073709550888 as u64);
    let mut v472: u64 = prefix_read_sized::<8>(ctx, v471);
    let mut v473: u32 = v472 as u32;
    let mut v474: u32 = v473 ^ 50u32;
    let mut v475: u32 = v473 << 1 as u64;
    let mut v476: u32 = v475 & 4294967186u32;
    let mut v477: u32 = v474.wrapping_add(1013302729u32);
    let mut v478: u32 = v477.wrapping_sub(v476);
    let mut v479: u32 = v470 ^ 1168694591u32;
    let mut v480: u32 = v478 ^ 1013302729u32;
    let mut v481: u32 = v479 | v480;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 10786904u32;
    let mut v484: u32 = v481.wrapping_sub(v483);
    let mut v485: u32 = v484 << 8 as u64;
    let mut v486: u32 = v485.wrapping_add(3528207360u32);
    let mut v487: u32 = v486 ^ 3528207360u32;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 2667127808u32;
    let mut v490: u32 = v487.wrapping_add(1333564059u32);
    let mut v491: u32 = v490.wrapping_sub(v489);
    let mut v492: u64 = v6
        .wrapping_add(18446744073709550800 as u64);
    let mut v493: u64 = prefix_read_sized::<8>(ctx, v492);
    let mut v494: u32 = v493 as u32;
    let mut v495: u32 = v494 ^ 50u32;
    let mut v496: u32 = v495 << 1 as u64;
    let mut v497: u32 = v496 & 4294967204u32;
    let mut v498: u32 = v495.wrapping_add(863550674u32);
    let mut v499: u32 = v498.wrapping_sub(v497);
    let mut v500: u32 = v491 ^ 1333564059u32;
    let mut v501: u32 = v499 ^ 863550674u32;
    let mut v502: u32 = v500 | v501;
    let mut v503: u64 = v502 as u64;
    let mut v504: u64 = v6
        .wrapping_add(18446744073709546336 as u64);
    prefix_write_sized::<8>(ctx, v504, v503);
    let mut v506: u64 = v6
        .wrapping_add(18446744073709550864 as u64);
    let mut v507: u64 = prefix_read_sized::<8>(ctx, v506);
    let mut v508: u64 = v507 ^ (50 as u64);
    let mut v509: u64 = v507 << 1 as u64;
    let mut v510: u64 = v509 & (8 as u64);
    let mut v511: u64 = v508.wrapping_sub(v510);
    let mut v512: u64 = v6
        .wrapping_add(18446744073709551016 as u64);
    let mut v513: u64 = prefix_read_sized::<8>(ctx, v512);
    let mut v514: u32 = v513 as u32;
    let mut v515: u32 = v514 ^ 50u32;
    let mut v516: u32 = v515 << 1 as u64;
    let mut v517: u32 = v516 & 356u32;
    let mut v518: u32 = v515.wrapping_sub(v517);
    let mut v519: u32 = v511 as u32;
    let mut v520: u32 = v519 << 16 as u64;
    let mut v521: u32 = v520.wrapping_add(1661206528u32);
    let mut v522: u32 = v521 ^ 1661206528u32;
    let mut v523: u32 = v522 << 1 as u64;
    let mut v524: u32 = v523 & 2591555584u32;
    let mut v525: u32 = v522.wrapping_add(1295789200u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u32 = v518 << 8 as u64;
    let mut v528: u32 = v527.wrapping_add(3861623296u32);
    let mut v529: u32 = v528 ^ 3861623296u32;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 345118720u32;
    let mut v532: u32 = v529.wrapping_add(172559376u32);
    let mut v533: u32 = v532.wrapping_sub(v531);
    let mut v534: u32 = v526 ^ 1295789200u32;
    let mut v535: u32 = v533 ^ 172559376u32;
    let mut v536: u32 = v535 | v534;
    let mut v537: u32 = v536 << 1 as u64;
    let mut v538: u32 = v537 & 934773336u32;
    let mut v539: u32 = v536.wrapping_add(467386668u32);
    let mut v540: u32 = v539.wrapping_sub(v538);
    let mut v541: u64 = v6
        .wrapping_add(18446744073709550952 as u64);
    let mut v542: u64 = prefix_read_sized::<8>(ctx, v541);
    let mut v543: u32 = v542 as u32;
    let mut v544: u32 = v543 ^ 50u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 290u32;
    let mut v547: u32 = v544.wrapping_add(1940737169u32);
    let mut v548: u32 = v547.wrapping_sub(v546);
    let mut v549: u32 = v540 ^ 467386668u32;
    let mut v550: u32 = v548 ^ 1940737169u32;
    let mut v551: u32 = v549 | v550;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 16074120u32;
    let mut v554: u32 = v551.wrapping_sub(v553);
    let mut v555: u32 = v554 << 8 as u64;
    let mut v556: u32 = v555.wrapping_add(2057487360u32);
    let mut v557: u32 = v556 ^ 2057487360u32;
    let mut v558: u32 = v557 << 1 as u64;
    let mut v559: u32 = v558 & 995929088u32;
    let mut v560: u32 = v557.wrapping_add(497964776u32);
    let mut v561: u32 = v560.wrapping_sub(v559);
    let mut v562: u64 = v6
        .wrapping_add(18446744073709550896 as u64);
    let mut v563: u64 = prefix_read_sized::<8>(ctx, v562);
    let mut v564: u32 = v563 as u32;
    let mut v565: u32 = v564 ^ 50u32;
    let mut v566: u32 = v565 << 1 as u64;
    let mut v567: u32 = v566 & 232u32;
    let mut v568: u32 = v565.wrapping_add(16211828u32);
    let mut v569: u32 = v568.wrapping_sub(v567);
    let mut v570: u32 = v561 ^ 497964776u32;
    let mut v571: u32 = v569 ^ 16211828u32;
    let mut v572: u32 = v570 | v571;
    let mut v573: u64 = v572 as u64;
    prefix_write_sized::<8>(ctx, v71, v573);
    let mut v575: u64 = v6
        .wrapping_add(18446744073709550976 as u64);
    let mut v576: u64 = prefix_read_sized::<8>(ctx, v575);
    let mut v577: u32 = v576 as u32;
    let mut v578: u32 = v577 ^ 50u32;
    let mut v579: u32 = v578 << 1 as u64;
    let mut v580: u32 = v579 & 4294967290u32;
    let mut v581: u32 = v578.wrapping_add(1897758461u32);
    let mut v582: u32 = v581.wrapping_sub(v580);
    let mut v583: u64 = v6
        .wrapping_add(18446744073709550992 as u64);
    let mut v584: u64 = prefix_read_sized::<8>(ctx, v583);
    let mut v585: u32 = v584 as u32;
    let mut v586: u32 = v585 ^ 50u32;
    let mut v587: u32 = v586 << 1 as u64;
    let mut v588: u32 = v587 & 16777172u32;
    let mut v589: u32 = v586.wrapping_sub(v588);
    let mut v590: u32 = v450 << 16 as u64;
    let mut v591: u32 = v590 ^ 1712586752u32;
    let mut v592: u32 = v591 & 66977792u32;
    let mut v593: u32 = v590 & 16908288u32;
    let mut v594: u32 = v592 ^ v593;
    let mut v595: u32 = v591.wrapping_add(788317649u32);
    let mut v596: u32 = v594 << 1 as u64;
    let mut v597: u32 = v595.wrapping_sub(v596);
    let mut v598: u32 = v589 << 8 as u64;
    let mut v599: u32 = v598.wrapping_add(3565414912u32);
    let mut v600: u32 = v599 ^ 3565414912u32;
    let mut v601: u32 = v600 << 1 as u64;
    let mut v602: u32 = v601 & 641772544u32;
    let mut v603: u32 = v600.wrapping_add(320886356u32);
    let mut v604: u32 = v603.wrapping_sub(v602);
    let mut v605: u32 = v597 ^ 788317649u32;
    let mut v606: u32 = v604 ^ 320886356u32;
    let mut v607: u32 = v606 | v605;
    let mut v608: u32 = v607 << 1 as u64;
    let mut v609: u32 = v608 & 4102930090u32;
    let mut v610: u32 = v607.wrapping_add(2051465045u32);
    let mut v611: u32 = v610.wrapping_sub(v609);
    let mut v612: u32 = v611 ^ 2051465045u32;
    let mut v613: u32 = v582 ^ 1897758461u32;
    let mut v614: u32 = v612 | v613;
    let mut v615: u32 = v614 << 1 as u64;
    let mut v616: u32 = v615 & 2197886u32;
    let mut v617: u32 = v614.wrapping_sub(v616);
    let mut v618: u32 = v617 << 8 as u64;
    let mut v619: u32 = v618.wrapping_add(281329408u32);
    let mut v620: u32 = v619 ^ 281329408u32;
    let mut v621: u32 = v620 << 1 as u64;
    let mut v622: u32 = v621 & 1422109184u32;
    let mut v623: u32 = v620.wrapping_add(711054736u32);
    let mut v624: u32 = v623.wrapping_sub(v622);
    let mut v625: u64 = v6
        .wrapping_add(18446744073709550936 as u64);
    let mut v626: u64 = prefix_read_sized::<8>(ctx, v625);
    let mut v627: u64 = v626 & (4294967295 as u64);
    let mut v628: u64 = v627 ^ (50 as u64);
    let mut v629: u64 = v628 << 1 as u64;
    let mut v630: u64 = v629 & (60 as u64);
    let mut v631: u64 = v628.wrapping_sub(v630);
    let mut v632: u32 = v631 as u32;
    let mut v633: u32 = v632.wrapping_add(1144093726u32);
    let mut v634: u64 = v6
        .wrapping_add(18446744073709551000 as u64);
    let mut v635: u64 = prefix_read_sized::<8>(ctx, v634);
    let mut v636: u32 = v635 as u32;
    let mut v637: u32 = v636 ^ 50u32;
    let mut v638: u32 = v637 << 1 as u64;
    let mut v639: u32 = v638 & 176u32;
    let mut v640: u32 = v637.wrapping_sub(v639);
    let mut v641: u64 = v6
        .wrapping_add(18446744073709550968 as u64);
    let mut v642: u64 = prefix_read_sized::<8>(ctx, v641);
    let mut v643: u32 = v642 as u32;
    let mut v644: u32 = v643 ^ 50u32;
    let mut v645: u32 = v644 << 1 as u64;
    let mut v646: u32 = v645 & 65526u32;
    let mut v647: u32 = v644.wrapping_sub(v646);
    let mut v648: u32 = v647 << 16 as u64;
    let mut v649: u32 = v648.wrapping_add(3824877568u32);
    let mut v650: u32 = v649 ^ 3824877568u32;
    let mut v651: u32 = v650 << 1 as u64;
    let mut v652: u32 = v651 & 799145984u32;
    let mut v653: u32 = v650.wrapping_add(399595641u32);
    let mut v654: u32 = v653.wrapping_sub(v652);
    let mut v655: u32 = v640 << 8 as u64;
    let mut v656: u32 = v655.wrapping_add(3925497856u32);
    let mut v657: u32 = v656 ^ 3925497856u32;
    let mut v658: u32 = v657 << 1 as u64;
    let mut v659: u32 = v658 & 1749527040u32;
    let mut v660: u32 = v657.wrapping_add(874763544u32);
    let mut v661: u32 = v660.wrapping_sub(v659);
    let mut v662: u32 = v654 ^ 399595641u32;
    let mut v663: u32 = v661 ^ 874763544u32;
    let mut v664: u32 = v662 | v663;
    let mut v665: u32 = v664 << 1 as u64;
    let mut v666: u32 = v665 & 3572668410u32;
    let mut v667: u32 = v664.wrapping_add(1786334205u32);
    let mut v668: u32 = v667.wrapping_sub(v666);
    let mut v669: u64 = v6
        .wrapping_add(18446744073709550960 as u64);
    let mut v670: u64 = prefix_read_sized::<8>(ctx, v669);
    let mut v671: u32 = v670 as u32;
    let mut v672: u32 = v671 ^ 50u32;
    let mut v673: u32 = v672 << 1 as u64;
    let mut v674: u32 = v673 & 120u32;
    let mut v675: u32 = v672.wrapping_add(1140894780u32);
    let mut v676: u32 = v675.wrapping_sub(v674);
    let mut v677: u32 = v668 ^ 1786334205u32;
    let mut v678: u32 = v676 ^ 1140894780u32;
    let mut v679: u32 = v677 | v678;
    let mut v680: u32 = v679 << 1 as u64;
    let mut v681: u32 = v680 & 11720748u32;
    let mut v682: u32 = v679.wrapping_sub(v681);
    let mut v683: u32 = v682 << 8 as u64;
    let mut v684: u32 = v683.wrapping_add(1500255744u32);
    let mut v685: u32 = v684 ^ 1500255744u32;
    let mut v686: u32 = v685 << 1 as u64;
    let mut v687: u32 = v686 & 1978094592u32;
    let mut v688: u32 = v685.wrapping_add(989047371u32);
    let mut v689: u32 = v688.wrapping_sub(v687);
    let mut v690: u64 = v6
        .wrapping_add(18446744073709551024 as u64);
    let mut v691: u64 = prefix_read_sized::<8>(ctx, v690);
    let mut v692: u64 = v691 & (4294967295 as u64);
    let mut v693: u64 = v692 ^ (50 as u64);
    let mut v694: u64 = v693 << 1 as u64;
    let mut v695: u64 = v694 & (44 as u64);
    let mut v696: u64 = v693.wrapping_sub(v695);
    let mut v697: u32 = v696 as u32;
    let mut v698: u32 = v697.wrapping_add(1964030230u32);
    let mut v699: u32 = v689 ^ 989047371u32;
    let mut v700: u32 = v698 ^ 1964030230u32;
    let mut v701: u32 = v699 | v700;
    let mut v702: u64 = v701 as u64;
    let mut v703: u64 = v6
        .wrapping_add(18446744073709551080 as u64);
    let mut v704: u64 = prefix_read_sized::<8>(ctx, v703);
    let mut v705: u32 = v704 as u32;
    let mut v706: u32 = v705 ^ 50u32;
    let mut v707: u32 = v706 << 1 as u64;
    let mut v708: u32 = v707 & 196u32;
    let mut v709: u32 = v706.wrapping_sub(v708);
    let mut v710: u32 = v709 << 16 as u64;
    let mut v711: u32 = v710.wrapping_add(1734475776u32);
    let mut v712: u32 = v711 ^ 1734475776u32;
    let mut v713: u32 = v712 << 1 as u64;
    let mut v714: u32 = v713 & 2345533440u32;
    let mut v715: u32 = v712.wrapping_add(1172778576u32);
    let mut v716: u32 = v715.wrapping_sub(v714);
    let mut v717: u32 = v530 & 284936704u32;
    let mut v718: u32 = v529.wrapping_add(142468439u32);
    let mut v719: u32 = v718.wrapping_sub(v717);
    let mut v720: u32 = v716 ^ 1172778576u32;
    let mut v721: u32 = v719 ^ 142468439u32;
    let mut v722: u32 = v720 | v721;
    let mut v723: u32 = v722 << 1 as u64;
    let mut v724: u32 = v723 & 2280775824u32;
    let mut v725: u32 = v722.wrapping_add(1140387912u32);
    let mut v726: u32 = v725.wrapping_sub(v724);
    let mut v727: u64 = v6
        .wrapping_add(18446744073709551056 as u64);
    let mut v728: u64 = prefix_read_sized::<8>(ctx, v727);
    let mut v729: u32 = v728 as u32;
    let mut v730: u32 = v729 ^ 50u32;
    let mut v731: u32 = v730 << 1 as u64;
    let mut v732: u32 = v731 & 162u32;
    let mut v733: u32 = v730.wrapping_add(1431967569u32);
    let mut v734: u32 = v733.wrapping_sub(v732);
    let mut v735: u32 = v726 ^ 1140387912u32;
    let mut v736: u32 = v734 ^ 1431967569u32;
    let mut v737: u32 = v735 | v736;
    let mut v738: u32 = v737 << 1 as u64;
    let mut v739: u32 = v738 & 1421842u32;
    let mut v740: u32 = v737.wrapping_sub(v739);
    let mut v741: u64 = v6
        .wrapping_add(18446744073709551088 as u64);
    let mut v742: u64 = prefix_read_sized::<8>(ctx, v741);
    let mut v743: u64 = v742 ^ (50 as u64);
    let mut v744: u64 = v742 << 1 as u64;
    let mut v745: u64 = v744 & (4294967194 as u64);
    let mut v746: u64 = v743.wrapping_sub(v745);
    let mut v747: u32 = v746 as u32;
    let mut v748: u32 = v747.wrapping_add(1985854157u32);
    let mut v749: u32 = v740 << 8 as u64;
    let mut v750: u32 = v749.wrapping_add(2329479424u32);
    let mut v751: u32 = v750 ^ 2329479424u32;
    let mut v752: u32 = v751 << 1 as u64;
    let mut v753: u32 = v752 & 4112023040u32;
    let mut v754: u32 = v751.wrapping_add(2056011691u32);
    let mut v755: u32 = v754.wrapping_sub(v753);
    let mut v756: u32 = v755 ^ 2056011691u32;
    let mut v757: u32 = v748 ^ 1985854157u32;
    let mut v758: u32 = v756 | v757;
    let mut v759: u64 = v758 as u64;
    let mut v760: u64 = v6
        .wrapping_add(18446744073709551208 as u64);
    let mut v761: u64 = prefix_read_sized::<8>(ctx, v760);
    let mut v762: u32 = v761 as u32;
    let mut v763: u32 = v762 ^ 50u32;
    let mut v764: u32 = v763 << 1 as u64;
    let mut v765: u32 = v764 & 96u32;
    let mut v766: u32 = v763.wrapping_sub(v765);
    let mut v767: u32 = v766 << 16 as u64;
    let mut v768: u32 = v767.wrapping_add(3408920576u32);
    let mut v769: u32 = v768 ^ 3408920576u32;
    let mut v770: u32 = v769 << 1 as u64;
    let mut v771: u32 = v770 & 1007550464u32;
    let mut v772: u32 = v769.wrapping_add(503791570u32);
    let mut v773: u32 = v772.wrapping_sub(v771);
    let mut v774: u32 = v286 << 8 as u64;
    let mut v775: u32 = v774 ^ 2740059392u32;
    let mut v776: u32 = v775 << 1 as u64;
    let mut v777: u32 = v776 & 2238755328u32;
    let mut v778: u32 = v775.wrapping_add(1119377791u32);
    let mut v779: u32 = v778.wrapping_sub(v777);
    let mut v780: u32 = v773 ^ 503791570u32;
    let mut v781: u32 = v779 ^ 1119377791u32;
    let mut v782: u32 = v780 | v781;
    let mut v783: u32 = v782 << 1 as u64;
    let mut v784: u32 = v783 & 1488752110u32;
    let mut v785: u32 = v782.wrapping_add(744376055u32);
    let mut v786: u32 = v785.wrapping_sub(v784);
    let mut v787: u64 = v6
        .wrapping_add(18446744073709551184 as u64);
    let mut v788: u64 = prefix_read_sized::<8>(ctx, v787);
    let mut v789: u32 = v788 as u32;
    let mut v790: u32 = v789 ^ 50u32;
    let mut v791: u32 = v789 << 1 as u64;
    let mut v792: u32 = v791 & 154u32;
    let mut v793: u32 = v790.wrapping_add(486225997u32);
    let mut v794: u32 = v793.wrapping_sub(v792);
    let mut v795: u32 = v786 ^ 744376055u32;
    let mut v796: u32 = v794 ^ 486225997u32;
    let mut v797: u32 = v795 | v796;
    let mut v798: u32 = v797 << 1 as u64;
    let mut v799: u32 = v798 & 2459330u32;
    let mut v800: u32 = v797.wrapping_sub(v799);
    let mut v801: u64 = v6
        .wrapping_add(18446744073709551064 as u64);
    let mut v802: u64 = prefix_read_sized::<8>(ctx, v801);
    let mut v803: u32 = v802 as u32;
    let mut v804: u32 = v803 ^ 50u32;
    let mut v805: u32 = v804 << 1 as u64;
    let mut v806: u32 = v805 & 218u32;
    let mut v807: u32 = v804.wrapping_add(1928706413u32);
    let mut v808: u32 = v807.wrapping_sub(v806);
    let mut v809: u32 = v800 << 8 as u64;
    let mut v810: u32 = v809.wrapping_add(2462277888u32);
    let mut v811: u32 = v810 ^ 2462277888u32;
    let mut v812: u32 = v811 << 1 as u64;
    let mut v813: u32 = v812 & 665804800u32;
    let mut v814: u32 = v811.wrapping_add(332902523u32);
    let mut v815: u32 = v814.wrapping_sub(v813);
    let mut v816: u32 = v815 ^ 332902523u32;
    let mut v817: u32 = v808 ^ 1928706413u32;
    let mut v818: u32 = v816 | v817;
    let mut v819: u64 = v818 as u64;
    let mut v820: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v821: u32 = v820 as u32;
    let mut v822: u32 = v821 << 16 as u64;
    let mut v823: u32 = v822 ^ 2315911168u32;
    let mut v824: u32 = v823 << 1 as u64;
    let mut v825: u32 = v824 & 3819700224u32;
    let mut v826: u32 = v823.wrapping_add(1909864874u32);
    let mut v827: u32 = v826.wrapping_sub(v825);
    let mut v828: u32 = v147 << 8 as u64;
    let mut v829: u32 = v828 ^ 4079170816u32;
    let mut v830: u32 = v829 << 1 as u64;
    let mut v831: u32 = v830 & 2763622400u32;
    let mut v832: u32 = v829.wrapping_add(1381811341u32);
    let mut v833: u32 = v832.wrapping_sub(v831);
    let mut v834: u32 = v827 ^ 1909864874u32;
    let mut v835: u32 = v833 ^ 1381811341u32;
    let mut v836: u32 = v834 | v835;
    let mut v837: u32 = v836 << 1 as u64;
    let mut v838: u32 = v837 & 2464674666u32;
    let mut v839: u32 = v836.wrapping_add(1232337333u32);
    let mut v840: u32 = v839.wrapping_sub(v838);
    let mut v841: u64 = v6
        .wrapping_add(18446744073709551104 as u64);
    let mut v842: u64 = prefix_read_sized::<8>(ctx, v841);
    let mut v843: u32 = v842 as u32;
    let mut v844: u32 = v843 ^ 50u32;
    let mut v845: u32 = v844 << 1 as u64;
    let mut v846: u32 = v845 & 100u32;
    let mut v847: u32 = v844.wrapping_add(971075634u32);
    let mut v848: u32 = v847.wrapping_sub(v846);
    let mut v849: u32 = v840 ^ 1232337333u32;
    let mut v850: u32 = v848 ^ 971075634u32;
    let mut v851: u32 = v849 | v850;
    let mut v852: u32 = v851 << 1 as u64;
    let mut v853: u32 = v852 & 14310100u32;
    let mut v854: u32 = v851.wrapping_sub(v853);
    let mut v855: u32 = v854 << 8 as u64;
    let mut v856: u32 = v855.wrapping_add(1831692800u32);
    let mut v857: u32 = v856 ^ 1831692800u32;
    let mut v858: u32 = v857 << 1 as u64;
    let mut v859: u32 = v858 & 3260499968u32;
    let mut v860: u32 = v857.wrapping_add(1630250108u32);
    let mut v861: u32 = v860.wrapping_sub(v859);
    let mut v862: u64 = v6
        .wrapping_add(18446744073709551048 as u64);
    let mut v863: u64 = prefix_read_sized::<8>(ctx, v862);
    let mut v864: u64 = v863 ^ (50 as u64);
    let mut v865: u64 = v863 << 1 as u64;
    let mut v866: u64 = v865 & (4294967184 as u64);
    let mut v867: u64 = v864.wrapping_sub(v866);
    let mut v868: u32 = v867 as u32;
    let mut v869: u32 = v868.wrapping_add(833638344u32);
    let mut v870: u32 = v861 ^ 1630250108u32;
    let mut v871: u32 = v869 ^ 833638344u32;
    let mut v872: u32 = v870 | v871;
    let mut v873: u64 = v872 as u64;
    let mut v874: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v875: u64 = prefix_read_sized::<8>(ctx, v874);
    let mut v876: u32 = v875 as u32;
    let mut v877: u32 = v876 ^ 50u32;
    let mut v878: u32 = v877 << 1 as u64;
    let mut v879: u32 = v878 & 16777200u32;
    let mut v880: u32 = v877.wrapping_sub(v879);
    let mut v881: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    let mut v882: u64 = prefix_read_sized::<8>(ctx, v881);
    let mut v883: u32 = v882 as u32;
    let mut v884: u32 = v883 ^ 50u32;
    let mut v885: u32 = v884 << 1 as u64;
    let mut v886: u32 = v885 & 66u32;
    let mut v887: u32 = v884.wrapping_sub(v886);
    let mut v888: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    let mut v889: u64 = prefix_read_sized::<8>(ctx, v888);
    let mut v890: u32 = v889 as u32;
    let mut v891: u32 = v890 ^ 50u32;
    let mut v892: u32 = v891 << 1 as u64;
    let mut v893: u32 = v892 & 162u32;
    let mut v894: u32 = v891.wrapping_add(1555575889u32);
    let mut v895: u32 = v894.wrapping_sub(v893);
    let mut v896: u32 = v887 << 16 as u64;
    let mut v897: u32 = v896.wrapping_add(2820734976u32);
    let mut v898: u32 = v897 ^ 2820734976u32;
    let mut v899: u32 = v898 << 1 as u64;
    let mut v900: u32 = v899 & 3285450752u32;
    let mut v901: u32 = v898.wrapping_add(1642776972u32);
    let mut v902: u32 = v901.wrapping_sub(v900);
    let mut v903: u32 = v880 << 8 as u64;
    let mut v904: u32 = v903.wrapping_add(2447243264u32);
    let mut v905: u32 = v904 ^ 2447243264u32;
    let mut v906: u32 = v905 << 1 as u64;
    let mut v907: u32 = v906 & 3223237120u32;
    let mut v908: u32 = v905.wrapping_add(1611618657u32);
    let mut v909: u32 = v908.wrapping_sub(v907);
    let mut v910: u32 = v902 ^ 1642776972u32;
    let mut v911: u32 = v909 ^ 1611618657u32;
    let mut v912: u32 = v910 | v911;
    let mut v913: u32 = v912 << 1 as u64;
    let mut v914: u32 = v913 & 4248378298u32;
    let mut v915: u32 = v912.wrapping_add(2124189149u32);
    let mut v916: u32 = v915.wrapping_sub(v914);
    let mut v917: u32 = v916 ^ 2124189149u32;
    let mut v918: u32 = v895 ^ 1555575889u32;
    let mut v919: u32 = v917 | v918;
    let mut v920: u32 = v919 << 1 as u64;
    let mut v921: u32 = v920 & 12277626u32;
    let mut v922: u32 = v919.wrapping_sub(v921);
    let mut v923: u32 = v922 << 8 as u64;
    let mut v924: u32 = v923.wrapping_add(1571536128u32);
    let mut v925: u32 = v924 ^ 1571536128u32;
    let mut v926: u32 = v925 << 1 as u64;
    let mut v927: u32 = v926 & 3312618496u32;
    let mut v928: u32 = v925.wrapping_add(1656309487u32);
    let mut v929: u32 = v928.wrapping_sub(v927);
    let mut v930: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    let mut v931: u64 = prefix_read_sized::<8>(ctx, v930);
    let mut v932: u64 = v931 & (4294967295 as u64);
    let mut v933: u64 = v932 ^ (50 as u64);
    let mut v934: u64 = v933 << 1 as u64;
    let mut v935: u64 = v934 & (344 as u64);
    let mut v936: u64 = v933.wrapping_sub(v935);
    let mut v937: u32 = v936 as u32;
    let mut v938: u32 = v937.wrapping_add(1297018796u32);
    let mut v939: u32 = v929 ^ 1656309487u32;
    let mut v940: u32 = v938 ^ 1297018796u32;
    let mut v941: u32 = v939 | v940;
    let mut v942: u64 = v941 as u64;
    let mut v943: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    let mut v944: u64 = prefix_read_sized::<8>(ctx, v943);
    let mut v945: u32 = v944 as u32;
    let mut v946: u32 = v945 ^ 50u32;
    let mut v947: u32 = v946 << 1 as u64;
    let mut v948: u32 = v947 & 224u32;
    let mut v949: u32 = v946.wrapping_sub(v948);
    let mut v950: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    let mut v951: u64 = prefix_read_sized::<8>(ctx, v950);
    let mut v952: u32 = v951 as u32;
    let mut v953: u32 = v952 ^ 50u32;
    let mut v954: u32 = v953 << 1 as u64;
    let mut v955: u32 = v954 & 202u32;
    let mut v956: u32 = v953.wrapping_add(1157491301u32);
    let mut v957: u32 = v956.wrapping_sub(v955);
    let mut v958: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    let mut v959: u64 = prefix_read_sized::<8>(ctx, v958);
    let mut v960: u32 = v959 as u32;
    let mut v961: u32 = v960 ^ 50u32;
    let mut v962: u32 = v961 << 1 as u64;
    let mut v963: u32 = v962 & 334u32;
    let mut v964: u32 = v961.wrapping_sub(v963);
    let mut v965: u32 = v949 << 16 as u64;
    let mut v966: u32 = v965.wrapping_add(2976907264u32);
    let mut v967: u32 = v966 ^ 2976907264u32;
    let mut v968: u32 = v967 << 1 as u64;
    let mut v969: u32 = v968 & 2627469312u32;
    let mut v970: u32 = v967.wrapping_add(1145969600u32);
    let mut v971: u32 = v970.wrapping_sub(v969);
    let mut v972: u32 = v964 << 8 as u64;
    let mut v973: u32 = v972.wrapping_add(3675170560u32);
    let mut v974: u32 = v973 ^ 3675170560u32;
    let mut v975: u32 = v974 << 1 as u64;
    let mut v976: u32 = v975 & 583446016u32;
    let mut v977: u32 = v974.wrapping_add(291723057u32);
    let mut v978: u32 = v977.wrapping_sub(v976);
    let mut v979: u32 = v971 ^ 1145969600u32;
    let mut v980: u32 = v978 ^ 291723057u32;
    let mut v981: u32 = v980 | v979;
    let mut v982: u32 = v981 << 1 as u64;
    let mut v983: u32 = v982 & 1215140328u32;
    let mut v984: u32 = v981.wrapping_add(607570164u32);
    let mut v985: u32 = v984.wrapping_sub(v983);
    let mut v986: u32 = v985 ^ 607570164u32;
    let mut v987: u32 = v957 ^ 1157491301u32;
    let mut v988: u32 = v986 | v987;
    let mut v989: u32 = v988 << 1 as u64;
    let mut v990: u32 = v989 & 594486u32;
    let mut v991: u32 = v988.wrapping_sub(v990);
    let mut v992: u32 = v991 << 8 as u64;
    let mut v993: u32 = v992.wrapping_add(2223577856u32);
    let mut v994: u32 = v993 ^ 2223577856u32;
    let mut v995: u32 = v994 << 1 as u64;
    let mut v996: u32 = v995 & 3814259712u32;
    let mut v997: u32 = v994.wrapping_add(1907129923u32);
    let mut v998: u32 = v997.wrapping_sub(v996);
    let mut v999: u32 = v624 ^ 711054736u32;
    let mut v1000: u32 = v633 ^ 1144093726u32;
    let mut v1001: u32 = v999 | v1000;
    let mut v1002: u64 = v1001 as u64;
    let mut v1003: u32 = v998 ^ 1907129923u32;
    let mut v1004: u32 = v1003 | v1000;
    let mut v1005: u64 = v1004 as u64;
    let mut v1006: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v1007: u64 = prefix_read_sized::<8>(ctx, v1006);
    let mut v1008: u32 = v1007 as u32;
    let mut v1009: u32 = v1008 ^ 50u32;
    let mut v1010: u32 = v1009 << 1 as u64;
    let mut v1011: u32 = v1010 & 190u32;
    let mut v1012: u32 = v1009.wrapping_sub(v1011);
    let mut v1013: u32 = v1012 << 16 as u64;
    let mut v1014: u32 = v1013.wrapping_add(459210752u32);
    let mut v1015: u32 = v1014 ^ 459210752u32;
    let mut v1016: u32 = v1015 << 1 as u64;
    let mut v1017: u32 = v1016 & 1627914240u32;
    let mut v1018: u32 = v1015.wrapping_add(814003829u32);
    let mut v1019: u32 = v1018.wrapping_sub(v1017);
    let mut v1020: u64 = prefix_read_sized::<8>(ctx, v183);
    let mut v1021: u32 = v1020 as u32;
    let mut v1022: u32 = v1021 & 988186112u32;
    let mut v1023: u64 = prefix_read_sized::<8>(ctx, v139);
    let mut v1024: u32 = v1023 as u32;
    let mut v1025: u32 = v1024.wrapping_sub(v1022);
    let mut v1026: u32 = v1025.wrapping_add(494093075u32);
    let mut v1027: u32 = v1019 ^ 814003829u32;
    let mut v1028: u32 = v1026 ^ 494093075u32;
    let mut v1029: u32 = v1027 | v1028;
    let mut v1030: u32 = v1029 << 1 as u64;
    let mut v1031: u32 = v1030 & 3094431892u32;
    let mut v1032: u32 = v1029.wrapping_add(1547215946u32);
    let mut v1033: u32 = v1032.wrapping_sub(v1031);
    let mut v1034: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v1035: u64 = prefix_read_sized::<8>(ctx, v1034);
    let mut v1036: u32 = v1035 as u32;
    let mut v1037: u32 = v1036 ^ 50u32;
    let mut v1038: u32 = v1037 << 1 as u64;
    let mut v1039: u32 = v1038 & 234u32;
    let mut v1040: u32 = v1037.wrapping_add(399640949u32);
    let mut v1041: u32 = v1040.wrapping_sub(v1039);
    let mut v1042: u32 = v1033 ^ 1547215946u32;
    let mut v1043: u32 = v1041 ^ 399640949u32;
    let mut v1044: u32 = v1042 | v1043;
    let mut v1045: u32 = v1044 << 1 as u64;
    let mut v1046: u32 = v1045 & 11747214u32;
    let mut v1047: u32 = v1044.wrapping_sub(v1046);
    let mut v1048: u32 = v1047 << 8 as u64;
    let mut v1049: u32 = v1048.wrapping_add(1503643392u32);
    let mut v1050: u32 = v1049 ^ 1503643392u32;
    let mut v1051: u32 = v1050 << 1 as u64;
    let mut v1052: u32 = v1051 & 2016356352u32;
    let mut v1053: u32 = v1050.wrapping_add(1008178266u32);
    let mut v1054: u32 = v1053.wrapping_sub(v1052);
    let mut v1055: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v1056: u64 = prefix_read_sized::<8>(ctx, v1055);
    let mut v1057: u64 = v1056 & (4294967295 as u64);
    let mut v1058: u64 = v1057 ^ (50 as u64);
    let mut v1059: u64 = v1058 << 1 as u64;
    let mut v1060: u64 = v1059 & (80 as u64);
    let mut v1061: u64 = v1058.wrapping_sub(v1060);
    let mut v1062: u32 = v1061 as u32;
    let mut v1063: u32 = v1062.wrapping_add(1762253864u32);
    let mut v1064: u32 = v1054 ^ 1008178266u32;
    let mut v1065: u32 = v1063 ^ 1762253864u32;
    let mut v1066: u32 = v1064 | v1065;
    let mut v1067: u64 = v1066 as u64;
    let mut v1068: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v1069: u64 = prefix_read_sized::<8>(ctx, v1068);
    let mut v1070: u32 = v1069 as u32;
    let mut v1071: u64 = v1069 << 32 as u64;
    let mut v1072: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1073: u64 = (v1071 as i64 >> 30 as u64)
        as u64;
    let mut v1074: u64 = v1073.wrapping_add(v1072);
    let mut v1075: u64 = prefix_read_sized::<4>(ctx, v1074);
    let mut v1076: u64 = v1075 << 32 as u64;
    let mut v1077: u64 = (v1076 as i64 >> 32 as u64)
        as u64;
    let mut v1078: u64 = p1
        .wrapping_add(3053077 as u64);
    let mut v1079: u64 = v1078.wrapping_add(v1077);
    let mut v1080: u32 = v1070.wrapping_add(1u32);
    let mut v1081: u8 = ((v1070
        == 4294967295 as u64 as u32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v1082: u32 = v1070 ^ 4294967295u32;
    let mut v1083: u32 = v1080 & v1082;
    let mut v1084: u8 = ((v1080 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1085: u8 = v1080 as u8;
    let mut v1086: u8 = (v1085 as u64 >> 4 as u64)
        as u8;
    let mut v1087: u8 = v1086 ^ v1085;
    let mut v1088: u8 = (v1087 as u64 >> 2 as u64)
        as u8;
    let mut v1089: u8 = v1088 ^ v1087;
    let mut v1090: u8 = (v1089 as u64 >> 1 as u64)
        as u8;
    let mut v1091: u8 = v1090 ^ v1089;
    let mut v1092: u64 = v1080 as u64;
    let mut v1093: u64 = prefix_read_sized::<8>(ctx, v152);
    let mut v1094: u64 = v1093 << 1 as u64;
    let mut v1095: u64 = v1094 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v801, v1095);
    let mut v1097: u64 = prefix_read_sized::<8>(ctx, v228);
    let mut v1098: u64 = v1097 << 1 as u64;
    let mut v1099: u64 = v1098 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v841, v1099);
    let mut v1101: u64 = prefix_read_sized::<8>(ctx, v291);
    let mut v1102: u64 = v1101 << 1 as u64;
    let mut v1103: u64 = v1102 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v862, v1103);
    let mut v1105: u64 = prefix_read_sized::<8>(ctx, v361);
    let mut v1106: u64 = v1105 << 1 as u64;
    let mut v1107: u64 = v1106 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v888, v1107);
    let mut v1109: u64 = prefix_read_sized::<8>(ctx, v434);
    let mut v1110: u64 = v1109 << 1 as u64;
    let mut v1111: u64 = v1110 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v881, v1111);
    let mut v1113: u64 = prefix_read_sized::<8>(ctx, v504);
    let mut v1114: u64 = v1113 << 1 as u64;
    let mut v1115: u64 = v1114 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v874, v1115);
    let mut v1117: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v1118: u64 = v1117 << 1 as u64;
    let mut v1119: u64 = v1118 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v930, v1119);
    let mut v1121: u64 = v6
        .wrapping_add(18446744073709544248 as u64);
    prefix_write_sized::<8>(ctx, v1121, v1002);
    let mut v1123: u32 = v1001 << 1 as u64;
    let mut v1124: u64 = v1123 as u64;
    prefix_write_sized::<4>(ctx, v950, v1124);
    let mut v1126: u32 = v701 << 1 as u64;
    let mut v1127: u64 = v1126 as u64;
    prefix_write_sized::<4>(ctx, v943, v1127);
    let mut v1129: u32 = v758 << 1 as u64;
    let mut v1130: u64 = v1129 as u64;
    prefix_write_sized::<4>(ctx, v958, v1130);
    let mut v1132: u64 = v6
        .wrapping_add(18446744073709546344 as u64);
    prefix_write_sized::<8>(ctx, v1132, v819);
    let mut v1134: u32 = v818 << 1 as u64;
    let mut v1135: u64 = v1134 as u64;
    prefix_write_sized::<4>(ctx, v1006, v1135);
    let mut v1137: u64 = v6
        .wrapping_add(18446744073709545456 as u64);
    prefix_write_sized::<8>(ctx, v1137, v873);
    let mut v1139: u32 = v872 << 1 as u64;
    let mut v1140: u64 = v1139 as u64;
    prefix_write_sized::<4>(ctx, v1034, v1140);
    let mut v1142: u64 = v6
        .wrapping_add(18446744073709544232 as u64);
    prefix_write_sized::<8>(ctx, v1142, v942);
    let mut v1144: u32 = v941 << 1 as u64;
    let mut v1145: u64 = v1144 as u64;
    prefix_write_sized::<4>(ctx, v1055, v1145);
    let mut v1147: u32 = v1004 << 1 as u64;
    let mut v1148: u64 = v1147 as u64;
    prefix_write_sized::<4>(ctx, v183, v1148);
    let mut v1150: u32 = v1066 << 1 as u64;
    let mut v1151: u64 = v1150 as u64;
    prefix_write_sized::<4>(ctx, v1068, v1151);
    let mut v1153: u64 = p1
        .wrapping_add(3057392 as u64);
    let mut v1154: u64 = v1079.wrapping_sub(p1);
    *p0 = 913048135 as u64;
    *v0 = v702;
    *v1 = v1092;
    *v2 = v1079;
    *v3 = v1072;
    *v4 = v1153;
    *v5 = v6;
    *v7 = v8;
    *v9 = v702;
    *v10 = v873;
    *v11 = v1113;
    *v13 = v1072;
    *v14 = v1093;
    *v15 = v759;
    *v16 = v1067;
    *v17 = v1005;
    let mut v1171: u8 = v1091 << 2 as u64;
    let mut v1172: u8 = v1171 & 4u8;
    let mut v1173: u8 = v1081;
    let mut v1174: u8 = v1172 | v1173;
    let mut v1175: u8 = v1174 ^ 4u8;
    let mut v1176: u64 = v1175 as u64;
    let mut v1177: u64 = (if v1084 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1178: u32 = (v1080 as u64 >> 24 as u64)
        as u32;
    let mut v1179: u32 = v1178 & 128u32;
    let mut v1180: u64 = v1179 as u64;
    let mut v1181: u32 = (v1083 as u64 >> 20 as u64)
        as u32;
    let mut v1182: u32 = v1181 & 2048u32;
    let mut v1183: u64 = v1182 as u64;
    let mut v1184: u64 = v1177 | v1180;
    let mut v1185: u64 = v1184 | v1183;
    let mut v1186: u64 = v1185 | v1176;
    *v18 = v1186;
    *v19 = 2245 as u64;
    return v1154;
}
pub(crate) unsafe fn temari_spc_key_setup_2ea6f0(ctx: *mut super::prefix_context, 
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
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
    let mut v27: u32 = v26.wrapping_add(1810596473u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(1803991322u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v36
        .wrapping_mul(125400505 as u64);
    let mut v38: u64 = v37 >> 40 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294958528u32);
    let mut v41: u32 = v35.wrapping_add(v40);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v34 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = v42 << 2 as u64;
    let mut v50: u64 = v44.wrapping_add(v49);
    prefix_write_sized::<4>(ctx, v50, v48);
    let mut v52: u64 = v0 & (4294967295 as u64);
    let mut v53: u8 = ((v52 == (913048390 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v0.wrapping_add(1 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u32 = v2 as u32;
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: u32 = v53 as u32;
    let mut v63: u64 = (if v53 as i32 != 0 {
        7 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v64: u64 = v63.wrapping_add(v2);
    let mut v65: u64 = v64 & (4294967295 as u64);
    let mut v66: u32 = v62.wrapping_add(v56);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v66 as i32 as u64;
    let mut v69: u64 = v68 << 2 as u64;
    let mut v70: u64 = v16.wrapping_add(v69);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 << 32 as u64;
    let mut v73: u64 = (v72 as i64 >> 32 as u64)
        as u64;
    let mut v74: u64 = v73.wrapping_add(v4);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = v4 ^ v73;
    let mut v77: u64 = v76
        ^ (18446744073709551615 as u64);
    let mut v78: u64 = v74 ^ v73;
    let mut v79: u64 = v78 & v77;
    let mut v80: u8 = ((v74 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v81: u8 = v74 as u8;
    let mut v82: u8 = (v81 as u64 >> 4 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 2 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    let mut v86: u8 = (v85 as u64 >> 1 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    *p0 = v55;
    *v61 = v48;
    *v1 = v65;
    *v60 = v74;
    *v59 = v67;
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
    let mut v104: u8 = v87 << 2 as u64;
    let mut v105: u8 = v104 & 4u8;
    let mut v106: u8 = v75;
    let mut v107: u8 = v105 | v106;
    let mut v108: u8 = v107 ^ 4u8;
    let mut v109: u64 = v108 as u64;
    let mut v110: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v111: u64 = v74 >> 56 as u64;
    let mut v112: u64 = v111 & (128 as u64);
    let mut v113: u64 = v79 >> 52 as u64;
    let mut v114: u64 = v113 & (2048 as u64);
    let mut v115: u64 = v112 | v110;
    let mut v116: u64 = v115 | v114;
    let mut v117: u64 = v116 | v109;
    *v58 = v117;
    *v57 = 2245 as u64;
    let mut v120: u64 = v74.wrapping_sub(p1);
    return v120;
}
pub(crate) unsafe fn temari_spc_key_setup_2ea770(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v3
        .wrapping_add(4294967294 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v21
        .wrapping_add(1329995821 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709546432 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709549352 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        .wrapping_add(1214168757 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v39);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709549456 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(1941491330 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709549368 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(1881372304 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v49);
    let mut v51: u64 = v10
        .wrapping_add(18446744073709549520 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52
        .wrapping_add(1461284769 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v54);
    let mut v56: u64 = v17
        .wrapping_add(1621215377 as u64);
    let mut v57: u64 = v56 & (4294967295 as u64);
    let mut v58: u64 = v10
        .wrapping_add(18446744073709546336 as u64);
    prefix_write_sized::<8>(ctx, v58, v57);
    let mut v60: u64 = v10
        .wrapping_add(18446744073709550552 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(1056618760 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v60, v63);
    let mut v65: u64 = v10
        .wrapping_add(18446744073709544248 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v66
        .wrapping_add(1567939032 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v65, v68);
    let mut v70: u64 = v14
        .wrapping_add(928943506 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    let mut v72: u64 = v10
        .wrapping_add(18446744073709541344 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u64 = v23
        .wrapping_add(1928659428 as u64);
    let mut v75: u64 = v74 & (4294967295 as u64);
    let mut v76: u64 = v10
        .wrapping_add(18446744073709541440 as u64);
    prefix_write_sized::<8>(ctx, v76, v75);
    let mut v78: u64 = v10
        .wrapping_add(18446744073709546344 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79
        .wrapping_add(1852731198 as u64);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v81);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709545456 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v84
        .wrapping_add(496437866 as u64);
    let mut v86: u64 = v85 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v83, v86);
    let mut v88: u64 = v10
        .wrapping_add(18446744073709544232 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    let mut v90: u64 = v89
        .wrapping_add(755634411 as u64);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v88, v91);
    let mut v93: u64 = v27
        .wrapping_add(2095907573 as u64);
    let mut v94: u64 = v93 & (4294967295 as u64);
    let mut v95: u64 = v10
        .wrapping_add(18446744073709541296 as u64);
    prefix_write_sized::<8>(ctx, v95, v94);
    let mut v97: u64 = v25
        .wrapping_add(486163161 as u64);
    let mut v98: u64 = v97 & (4294967295 as u64);
    let mut v99: u64 = v10
        .wrapping_add(18446744073709541272 as u64);
    prefix_write_sized::<8>(ctx, v99, v98);
    let mut v101: u64 = v10
        .wrapping_add(18446744073709551064 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 & (2659991642 as u64);
    prefix_write_sized::<4>(ctx, v101, v103);
    let mut v105: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    let mut v106: u64 = prefix_read_sized::<4>(ctx, v105);
    let mut v107: u64 = v106 & (2428337514 as u64);
    prefix_write_sized::<4>(ctx, v105, v107);
    let mut v109: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    let mut v110: u64 = prefix_read_sized::<4>(ctx, v109);
    let mut v111: u64 = v110 & (3882982660 as u64);
    prefix_write_sized::<4>(ctx, v109, v111);
    let mut v113: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    let mut v114: u64 = prefix_read_sized::<4>(ctx, v113);
    let mut v115: u64 = v114 & (3762744608 as u64);
    prefix_write_sized::<4>(ctx, v113, v115);
    let mut v117: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    let mut v118: u64 = prefix_read_sized::<4>(ctx, v117);
    let mut v119: u64 = v118 & (2922569538 as u64);
    prefix_write_sized::<4>(ctx, v117, v119);
    let mut v121: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v122: u64 = prefix_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v122 & (3242430754 as u64);
    prefix_write_sized::<4>(ctx, v121, v123);
    let mut v125: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v126: u64 = prefix_read_sized::<4>(ctx, v125);
    let mut v127: u64 = v126 & (2113237520 as u64);
    prefix_write_sized::<4>(ctx, v125, v127);
    let mut v129: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v130: u64 = prefix_read_sized::<4>(ctx, v129);
    let mut v131: u64 = v130 & (3135878064 as u64);
    prefix_write_sized::<4>(ctx, v129, v131);
    let mut v133: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v134: u64 = prefix_read_sized::<4>(ctx, v133);
    let mut v135: u64 = v134 & (1857887012 as u64);
    prefix_write_sized::<4>(ctx, v133, v135);
    let mut v137: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v138: u64 = prefix_read_sized::<4>(ctx, v137);
    let mut v139: u64 = v138 & (3857318856 as u64);
    prefix_write_sized::<4>(ctx, v137, v139);
    let mut v141: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v142: u64 = prefix_read_sized::<4>(ctx, v141);
    let mut v143: u64 = v142 & (3705462396 as u64);
    prefix_write_sized::<4>(ctx, v141, v143);
    let mut v145: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v146: u64 = prefix_read_sized::<4>(ctx, v145);
    let mut v147: u64 = v146 & (992875732 as u64);
    prefix_write_sized::<4>(ctx, v145, v147);
    let mut v149: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v150: u64 = prefix_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v150 & (1511268822 as u64);
    prefix_write_sized::<4>(ctx, v149, v151);
    let mut v153: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v154: u64 = prefix_read_sized::<4>(ctx, v153);
    let mut v155: u64 = v154 & (4191815146 as u64);
    prefix_write_sized::<4>(ctx, v153, v155);
    let mut v157: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v158: u64 = prefix_read_sized::<4>(ctx, v157);
    let mut v159: u64 = v158 & (972326322 as u64);
    prefix_write_sized::<4>(ctx, v157, v159);
    let mut v161: u64 = v3 << 32 as u64;
    let mut v162: u64 = (v161 as i64 >> 30 as u64)
        as u64;
    let mut v163: u64 = v19.wrapping_add(v162);
    let mut v164: u64 = prefix_read_sized::<4>(ctx, v163);
    let mut v165: u64 = v164 << 32 as u64;
    let mut v166: u64 = (v165 as i64 >> 32 as u64)
        as u64;
    let mut v167: u64 = p1
        .wrapping_add(3057520 as u64);
    let mut v168: u64 = v166.wrapping_add(v167);
    let mut v169: u8 = ((v168 < v167) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v170: u64 = (18446744073706494095 as u64)
        .wrapping_sub(p1);
    let mut v171: u64 = v170 ^ v166;
    let mut v172: u64 = v168 ^ v167;
    let mut v173: u64 = v172 & v171;
    let mut v174: u8 = ((v168 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v175: u8 = v168 as u8;
    let mut v176: u8 = (v175 as u64 >> 4 as u64)
        as u8;
    let mut v177: u8 = v176 ^ v175;
    let mut v178: u8 = (v177 as u64 >> 2 as u64)
        as u8;
    let mut v179: u8 = v178 ^ v177;
    let mut v180: u8 = (v179 as u64 >> 1 as u64)
        as u8;
    let mut v181: u8 = v180 ^ v179;
    let mut v182: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v183: u64 = prefix_read_sized::<8>(ctx, v182);
    let mut v184: u64 = v10
        .wrapping_add(18446744073709551008 as u64);
    let mut v185: u64 = prefix_read_sized::<8>(ctx, v184);
    let mut v186: u64 = v168.wrapping_sub(p1);
    *p0 = v91;
    *v0 = v1;
    *v2 = v166;
    *v4 = v168;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v183;
    *v15 = v31;
    *v16 = 2124585255 as u64;
    *v18 = 2859588109 as u64;
    *v20 = v33;
    *v22 = v75;
    *v24 = v185;
    *v26 = v94;
    let mut v203: u8 = v181 << 2 as u64;
    let mut v204: u8 = v203 & 4u8;
    let mut v205: u8 = v169;
    let mut v206: u8 = v204 | v205;
    let mut v207: u8 = v206 ^ 4u8;
    let mut v208: u64 = v207 as u64;
    let mut v209: u64 = (if v174 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v210: u64 = v168 >> 56 as u64;
    let mut v211: u64 = v210 & (128 as u64);
    let mut v212: u64 = v173 >> 52 as u64;
    let mut v213: u64 = v212 & (2048 as u64);
    let mut v214: u64 = v211 | v209;
    let mut v215: u64 = v214 | v213;
    let mut v216: u64 = v215 | v208;
    *v28 = v216;
    *v29 = 2245 as u64;
    return v186;
}
pub(crate) unsafe fn temari_spc_key_setup_2ea940(ctx: *mut super::prefix_context, 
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
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: u32 = v9 as u32;
    let mut v15: u32 = v14.wrapping_mul(5621u32);
    let mut v16: u32 = v15.wrapping_add(2036525681u32);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v11.wrapping_mul(v17);
    let mut v19: u64 = v18 >> 44 as u64;
    let mut v20: u32 = v19 as u32;
    let mut v21: u32 = v20.wrapping_mul(4294961144u32);
    let mut v22: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u32 = v21.wrapping_add(v16);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v23.wrapping_add(v25);
    let mut v27: u64 = prefix_read_sized::<1>(ctx, v26);
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 3220909021u32;
    let mut v31: u32 = v28 << 1 as u64;
    let mut v32: u32 = v31 & 478u32;
    let mut v33: u32 = v32 ^ 68u32;
    let mut v34: u32 = v33.wrapping_add(v30);
    let mut v35: u32 = v34.wrapping_mul(6419u32);
    let mut v36: u32 = v35.wrapping_add(978823292u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u32 = v41.wrapping_add(v36);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v45 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v43);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u32 = v48 as u32;
    let mut v50: u32 = v49 & 255u32;
    let mut v51: u32 = v50 ^ 55u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 22u32;
    let mut v54: u32 = v51.wrapping_add(3455603979u32);
    let mut v55: u32 = v54.wrapping_sub(v53);
    let mut v56: u32 = v55 ^ 1305039626u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = (v49 as u64 >> 8 as u64)
        as u32;
    let mut v59: u32 = v58 & 255u32;
    let mut v60: u32 = v59 ^ 94u32;
    let mut v61: u32 = v57 & 6291478u32;
    let mut v62: u32 = v60 << 1 as u64;
    let mut v63: u32 = v62 & 96u32;
    let mut v64: u32 = v60.wrapping_add(25190448u32);
    let mut v65: u32 = v64.wrapping_sub(v63);
    let mut v66: u32 = v65 ^ 279984177u32;
    let mut v67: u32 = v56.wrapping_add(549218315u32);
    let mut v68: u32 = v67.wrapping_sub(v61);
    let mut v69: u32 = v66 << 1 as u64;
    let mut v70: u32 = v69 & 536936098u32;
    let mut v71: u32 = v66.wrapping_add(1954873169u32);
    let mut v72: u32 = v71.wrapping_sub(v70);
    let mut v73: u32 = (v49 as u64 >> 16 as u64)
        as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v74 ^ 125u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v68 ^ 2693623305u32;
    let mut v78: u32 = v76 & 346u32;
    let mut v79: u32 = v75.wrapping_add(654781613u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v77.wrapping_mul(5621u32);
    let mut v82: u32 = v81 ^ 2482658603u32;
    let mut v83: u32 = v77.wrapping_mul(11242u32);
    let mut v84: u32 = v83 & 670349910u32;
    let mut v85: u32 = v84.wrapping_add(1844337151u32);
    let mut v86: u32 = v85.wrapping_add(v82);
    let mut v87: u32 = v80 ^ 54988733u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 1207960732u32;
    let mut v90: u32 = v87.wrapping_add(1049100878u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u32 = (v49 as u64 >> 24 as u64)
        as u32;
    let mut v93: u32 = v92 ^ 77u32;
    let mut v94: u32 = v93.wrapping_mul(5621u32);
    let mut v95: u32 = v94 ^ 4155744251u32;
    let mut v96: u32 = v93.wrapping_mul(11242u32);
    let mut v97: u32 = v91 ^ 449323468u32;
    let mut v98: u32 = v96 & 2572278u32;
    let mut v99: u32 = v98.wrapping_add(171251503u32);
    let mut v100: u32 = v99.wrapping_add(v95);
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = v11.wrapping_mul(v101);
    let mut v103: u64 = v102 >> 44 as u64;
    let mut v104: u32 = v72 ^ 1706338257u32;
    let mut v105: u32 = v103 as u32;
    let mut v106: u32 = v105.wrapping_mul(4294961144u32);
    let mut v107: u32 = v106.wrapping_add(v100);
    let mut v108: u64 = v107 as u64;
    let mut v109: u32 = v97.wrapping_mul(5621u32);
    let mut v110: u32 = v109 ^ 4285669371u32;
    let mut v111: u32 = v97.wrapping_mul(11242u32);
    let mut v112: u32 = v111 & 2128887798u32;
    let mut v113: u32 = v110.wrapping_add(41326383u32);
    let mut v114: u32 = v113.wrapping_add(v112);
    let mut v115: u32 = v104.wrapping_mul(5621u32);
    let mut v116: u32 = v115 ^ 2069612861u32;
    let mut v117: u32 = v104.wrapping_mul(11242u32);
    let mut v118: u32 = v117 & 1991742074u32;
    let mut v119: u32 = v118.wrapping_add(2257382893u32);
    let mut v120: u32 = v119.wrapping_add(v116);
    let mut v121: u64 = v86 as u64;
    let mut v122: u64 = v11.wrapping_mul(v121);
    let mut v123: u64 = v122 >> 44 as u64;
    let mut v124: u32 = v123 as u32;
    let mut v125: u32 = v124.wrapping_mul(4294961144u32);
    let mut v126: u32 = v125.wrapping_add(v86);
    let mut v127: u64 = v126 as u64;
    let mut v128: u64 = v120 as u64;
    let mut v129: u64 = v11.wrapping_mul(v128);
    let mut v130: u64 = v129 >> 44 as u64;
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = v131.wrapping_mul(4294961144u32);
    let mut v133: u32 = v132.wrapping_add(v120);
    let mut v134: u64 = v133 as u64;
    let mut v135: u64 = v114 as u64;
    let mut v136: u64 = v11.wrapping_mul(v135);
    let mut v137: u64 = v136 >> 44 as u64;
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138.wrapping_mul(4294961144u32);
    let mut v140: u64 = v23.wrapping_add(v108);
    let mut v141: u64 = prefix_read_sized::<1>(ctx, v140);
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142 & 255u32;
    let mut v144: u32 = v139.wrapping_add(v114);
    let mut v145: u64 = v144 as u64;
    let mut v146: u32 = v143 ^ 50u32;
    let mut v147: u32 = v146 << 1 as u64;
    let mut v148: u32 = v147 & 430u32;
    let mut v149: u32 = v146.wrapping_sub(v148);
    let mut v150: u64 = v23.wrapping_add(v145);
    let mut v151: u64 = prefix_read_sized::<1>(ctx, v150);
    let mut v152: u32 = v151 as u32;
    let mut v153: u32 = v152 & 255u32;
    let mut v154: u32 = v153 ^ 50u32;
    let mut v155: u32 = v149 << 16 as u64;
    let mut v156: u32 = v154 << 1 as u64;
    let mut v157: u32 = v156 & 296u32;
    let mut v158: u32 = v154.wrapping_sub(v157);
    let mut v159: u64 = v23.wrapping_add(v134);
    let mut v160: u64 = prefix_read_sized::<1>(ctx, v159);
    let mut v161: u32 = v160 as u32;
    let mut v162: u32 = v161 & 255u32;
    let mut v163: u32 = v158 << 8 as u64;
    let mut v164: u32 = v155.wrapping_add(3906404352u32);
    let mut v165: u32 = v164 ^ 3906404352u32;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 33292288u32;
    let mut v168: u32 = v163.wrapping_add(2607977472u32);
    let mut v169: u32 = v165.wrapping_add(1090399343u32);
    let mut v170: u32 = v169.wrapping_sub(v167);
    let mut v171: u32 = v168 ^ 2607977472u32;
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172 & 929866240u32;
    let mut v174: u32 = v171.wrapping_add(1538674999u32);
    let mut v175: u32 = v174.wrapping_sub(v173);
    let mut v176: u32 = v170 ^ 1090399343u32;
    let mut v177: u32 = v175 ^ 1538674999u32;
    let mut v178: u32 = v177 | v176;
    let mut v179: u32 = v178 << 1 as u64;
    let mut v180: u32 = v179 & 856913300u32;
    let mut v181: u32 = v178.wrapping_add(428456650u32);
    let mut v182: u32 = v181.wrapping_sub(v180);
    let mut v183: u32 = v162 ^ 50u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 202u32;
    let mut v186: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v187: u64 = prefix_read_sized::<8>(ctx, v186);
    let mut v188: u64 = v187
        .wrapping_add(1616 as u64);
    let mut v189: u64 = prefix_read_sized::<1>(ctx, v188);
    let mut v190: u32 = v183.wrapping_add(312005989u32);
    let mut v191: u32 = v190.wrapping_sub(v185);
    let mut v192: u64 = v5
        .wrapping_add(4840 as u64);
    let mut v193: u64 = prefix_read_sized::<1>(ctx, v192);
    let mut v194: u32 = v182 ^ 428456650u32;
    let mut v195: u32 = v191 ^ 312005989u32;
    let mut v196: u32 = v194 | v195;
    let mut v197: u64 = v13
        .wrapping_add(2314 as u64);
    let mut v198: u64 = prefix_read_sized::<1>(ctx, v197);
    let mut v199: u64 = v23.wrapping_add(v127);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v199);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201 & 255u32;
    let mut v203: u32 = v196 << 1 as u64;
    let mut v204: u32 = v203 & 7222702u32;
    let mut v205: u32 = v196.wrapping_sub(v204);
    let mut v206: u32 = v202 ^ 50u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 462u32;
    let mut v209: u32 = v206.wrapping_add(1022393063u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u32 = v205 << 8 as u64;
    let mut v212: u32 = v211.wrapping_add(924505856u32);
    let mut v213: u32 = v212 ^ 924505856u32;
    let mut v214: u32 = v213 << 1 as u64;
    let mut v215: u32 = v214 & 1146033152u32;
    let mut v216: u32 = v213.wrapping_add(573016757u32);
    let mut v217: u32 = v216.wrapping_sub(v215);
    let mut v218: u32 = v217 ^ 573016757u32;
    let mut v219: u32 = v210 ^ 1022393063u32;
    let mut v220: u32 = v14.wrapping_mul(6419u32);
    let mut v221: u32 = v220.wrapping_add(3139596249u32);
    let mut v222: u32 = v218 | v219;
    let mut v223: u64 = v221 as u64;
    let mut v224: u64 = v223
        .wrapping_mul(125400505 as u64);
    let mut v225: u64 = v224 >> 40 as u64;
    let mut v226: u32 = v225 as u32;
    let mut v227: u32 = v226.wrapping_mul(4294958528u32);
    let mut v228: u32 = v227.wrapping_add(v221);
    let mut v229: u64 = v228 as u64;
    let mut v230: u32 = v222 << 1 as u64;
    let mut v231: u32 = v230 & 2615131752u32;
    let mut v232: u32 = v222.wrapping_add(1307565876u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u64 = v233 as u64;
    let mut v235: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v236: u64 = prefix_read_sized::<8>(ctx, v235);
    let mut v237: u64 = v236
        .wrapping_add(486 as u64);
    let mut v238: u64 = prefix_read_sized::<1>(ctx, v237);
    let mut v239: u64 = v229 << 2 as u64;
    let mut v240: u64 = v239.wrapping_add(v43);
    prefix_write_sized::<4>(ctx, v240, v234);
    let mut v242: u64 = v9 & (4294967295 as u64);
    let mut v243: u8 = ((v242 == (2124585510 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v244: u64 = v9.wrapping_add(1 as u64);
    let mut v245: u64 = v244 & (4294967295 as u64);
    let mut v246: u64 = v238 & (255 as u64);
    let mut v247: u64 = v198 & (255 as u64);
    let mut v248: u64 = v193 & (255 as u64);
    let mut v249: u64 = v189 & (255 as u64);
    let mut v250: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v251: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v252: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v253: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v254: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v255: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v256: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v257: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v258: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v259: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v260: u64 = (if v243 as i32 != 0 {
        4294967293 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v261: u64 = v243 as u64;
    let mut v262: u64 = v7.wrapping_add(v261);
    let mut v263: u64 = v260.wrapping_add(v7);
    let mut v264: u64 = v263 & (4294967295 as u64);
    let mut v265: u64 = v262 << 32 as u64;
    let mut v266: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v267: u64 = (v265 as i64 >> 30 as u64)
        as u64;
    let mut v268: u64 = v266.wrapping_add(v267);
    let mut v269: u64 = prefix_read_sized::<4>(ctx, v268);
    let mut v270: u64 = v269 << 32 as u64;
    let mut v271: u64 = (v270 as i64 >> 32 as u64)
        as u64;
    let mut v272: u64 = p1
        .wrapping_add(3057984 as u64);
    let mut v273: u64 = v271.wrapping_add(v272);
    let mut v274: u8 = ((v273 < v271) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v275: u64 = (18446744073706493631 as u64)
        .wrapping_sub(p1);
    let mut v276: u64 = v275 ^ v271;
    let mut v277: u64 = v273 ^ v271;
    let mut v278: u64 = v277 & v276;
    let mut v279: u8 = ((v273 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v280: u8 = v273 as u8;
    let mut v281: u8 = (v280 as u64 >> 4 as u64)
        as u8;
    let mut v282: u8 = v281 ^ v280;
    let mut v283: u8 = (v282 as u64 >> 2 as u64)
        as u8;
    let mut v284: u8 = v283 ^ v282;
    let mut v285: u8 = (v284 as u64 >> 1 as u64)
        as u8;
    let mut v286: u8 = v285 ^ v284;
    *p0 = v273;
    *v259 = v246;
    *v258 = v248;
    *v257 = v272;
    *v256 = v229;
    *v255 = v247;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v264;
    *v8 = v245;
    *v10 = v11;
    *v254 = v23;
    *v253 = v249;
    *v12 = v13;
    *v252 = v43;
    let mut v303: u8 = v286 << 2 as u64;
    let mut v304: u8 = v303 & 4u8;
    let mut v305: u8 = v274;
    let mut v306: u8 = v304 | v305;
    let mut v307: u8 = v306 ^ 4u8;
    let mut v308: u64 = v307 as u64;
    let mut v309: u64 = (if v279 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v310: u64 = v273 >> 56 as u64;
    let mut v311: u64 = v310 & (128 as u64);
    let mut v312: u64 = v278 >> 52 as u64;
    let mut v313: u64 = v312 & (2048 as u64);
    let mut v314: u64 = v311 | v309;
    let mut v315: u64 = v314 | v313;
    let mut v316: u64 = v315 | v308;
    *v251 = v316;
    *v250 = 2245 as u64;
    let mut v319: u64 = v273.wrapping_sub(p1);
    return v319;
}
