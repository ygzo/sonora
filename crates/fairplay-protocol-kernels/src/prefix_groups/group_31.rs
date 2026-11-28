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
pub(crate) unsafe fn temari_spc_key_setup_2d3374(ctx: *mut super::prefix_context, 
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
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v22, v6);
    let mut v24: u64 = v8
        .wrapping_add(18446744073709550488 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25 ^ (50 as u64);
    let mut v27: u64 = v25 << 1 as u64;
    let mut v28: u64 = v27 & (16777090 as u64);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 << 8 as u64;
    let mut v31: u64 = v30
        .wrapping_add(1752350976 as u64);
    let mut v32: u64 = v31 & (4294967040 as u64);
    let mut v33: u64 = v32 ^ (1752350976 as u64);
    let mut v34: u64 = v33 << 1 as u64;
    let mut v35: u64 = v34 & (1277283840 as u64);
    let mut v36: u64 = v33.wrapping_sub(v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_add(638642140u32);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709550328 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u32 = v40 as u32;
    let mut v42: u32 = v41 ^ 50u32;
    let mut v43: u32 = v42 << 1 as u64;
    let mut v44: u32 = v43 & 252u32;
    let mut v45: u32 = v42.wrapping_add(500691582u32);
    let mut v46: u32 = v45.wrapping_sub(v44);
    let mut v47: u32 = v38 ^ 638642140u32;
    let mut v48: u32 = v46 ^ 500691582u32;
    let mut v49: u32 = v47 | v48;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 41496u32;
    let mut v52: u32 = v49.wrapping_sub(v51);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709550544 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55 ^ 50u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 356u32;
    let mut v59: u32 = v56.wrapping_sub(v58);
    let mut v60: u64 = v8
        .wrapping_add(18446744073709550376 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u32 = v61 as u32;
    let mut v63: u32 = v62 ^ 50u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 118u32;
    let mut v66: u32 = v63.wrapping_add(1292769851u32);
    let mut v67: u32 = v66.wrapping_sub(v65);
    let mut v68: u32 = v52 << 16 as u64;
    let mut v69: u32 = v68.wrapping_add(3507224576u32);
    let mut v70: u32 = v69 ^ 3507224576u32;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 2769289216u32;
    let mut v73: u32 = v70.wrapping_add(1384696951u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u32 = v59 << 8 as u64;
    let mut v76: u32 = v75.wrapping_add(1177727488u32);
    let mut v77: u32 = v76 ^ 1177727488u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 1232725504u32;
    let mut v80: u32 = v77.wrapping_add(616362808u32);
    let mut v81: u32 = v80.wrapping_sub(v79);
    let mut v82: u32 = v74 ^ 1384696951u32;
    let mut v83: u32 = v81 ^ 616362808u32;
    let mut v84: u32 = v82 | v83;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 3889409852u32;
    let mut v87: u32 = v84.wrapping_add(1944704926u32);
    let mut v88: u32 = v87.wrapping_sub(v86);
    let mut v89: u32 = v88 ^ 1944704926u32;
    let mut v90: u32 = v67 ^ 1292769851u32;
    let mut v91: u32 = v89 | v90;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = v8
        .wrapping_add(18446744073709549864 as u64);
    prefix_write_sized::<8>(ctx, v93, v92);
    let mut v95: u64 = v8
        .wrapping_add(18446744073709550696 as u64);
    let mut v96: u64 = prefix_read_sized::<8>(ctx, v95);
    let mut v97: u64 = v96 & (4294967295 as u64);
    let mut v98: u64 = v97 ^ (50 as u64);
    let mut v99: u64 = v98 << 1 as u64;
    let mut v100: u64 = v99 & (4294967262 as u64);
    let mut v101: u64 = v98.wrapping_sub(v100);
    let mut v102: u32 = v101 as u32;
    let mut v103: u32 = v102.wrapping_add(1094656495u32);
    let mut v104: u32 = v103 ^ 1094656495u32;
    let mut v105: u32 = v104 | v47;
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v106 & 1732u32;
    let mut v108: u32 = v105.wrapping_sub(v107);
    let mut v109: u64 = v8
        .wrapping_add(18446744073709550600 as u64);
    let mut v110: u64 = prefix_read_sized::<8>(ctx, v109);
    let mut v111: u64 = v110 ^ (50 as u64);
    let mut v112: u64 = v110 << 1 as u64;
    let mut v113: u64 = v112 & (136 as u64);
    let mut v114: u64 = v111.wrapping_sub(v113);
    let mut v115: u32 = v114 as u32;
    let mut v116: u32 = v115.wrapping_add(2082616900u32);
    let mut v117: u64 = v8
        .wrapping_add(18446744073709550616 as u64);
    let mut v118: u64 = prefix_read_sized::<8>(ctx, v117);
    let mut v119: u64 = v118 ^ (50 as u64);
    let mut v120: u64 = v118 << 1 as u64;
    let mut v121: u64 = v120 & (2 as u64);
    let mut v122: u64 = v119.wrapping_sub(v121);
    let mut v123: u64 = v8
        .wrapping_add(18446744073709550560 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v125 ^ 50u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 110u32;
    let mut v129: u32 = v126.wrapping_sub(v128);
    let mut v130: u64 = v8
        .wrapping_add(18446744073709550760 as u64);
    let mut v131: u64 = prefix_read_sized::<8>(ctx, v130);
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v132 ^ 50u32;
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134 & 380u32;
    let mut v136: u32 = v133.wrapping_sub(v135);
    let mut v137: u32 = v122 as u32;
    let mut v138: u32 = v137 << 16 as u64;
    let mut v139: u32 = v138.wrapping_add(3657498624u32);
    let mut v140: u32 = v139 ^ 3657498624u32;
    let mut v141: u32 = v137 << 17 as u64;
    let mut v142: u32 = v141.wrapping_add(67239936u32);
    let mut v143: u32 = v142 & 178782208u32;
    let mut v144: u32 = v129 << 8 as u64;
    let mut v145: u32 = v144.wrapping_add(3548657408u32);
    let mut v146: u32 = v145 ^ 3548657408u32;
    let mut v147: u32 = v146 << 1 as u64;
    let mut v148: u32 = v147 & 1220208640u32;
    let mut v149: u32 = v146.wrapping_add(610104375u32);
    let mut v150: u32 = v149.wrapping_sub(v148);
    let mut v151: u32 = v140.wrapping_sub(v143);
    let mut v152: u32 = v151.wrapping_add(626263852u32);
    let mut v153: u32 = v152 ^ 626263852u32;
    let mut v154: u32 = v150 ^ 610104375u32;
    let mut v155: u32 = v154 | v153;
    let mut v156: u32 = v155 << 1 as u64;
    let mut v157: u32 = v156 & 337620168u32;
    let mut v158: u32 = v155.wrapping_add(168810084u32);
    let mut v159: u32 = v158.wrapping_sub(v157);
    let mut v160: u32 = v159 ^ 168810084u32;
    let mut v161: u32 = v116 ^ 2082616900u32;
    let mut v162: u32 = v160 | v161;
    let mut v163: u32 = v162 << 1 as u64;
    let mut v164: u32 = v163 & 10711818u32;
    let mut v165: u32 = v162.wrapping_sub(v164);
    let mut v166: u32 = v108 << 16 as u64;
    let mut v167: u32 = v166.wrapping_add(2204237824u32);
    let mut v168: u32 = v167 ^ 2204237824u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 3720216576u32;
    let mut v171: u32 = v168.wrapping_add(1860120477u32);
    let mut v172: u32 = v171.wrapping_sub(v170);
    let mut v173: u32 = v136 << 8 as u64;
    let mut v174: u32 = v173.wrapping_add(1940307456u32);
    let mut v175: u32 = v174 ^ 1940307456u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 4029679616u32;
    let mut v178: u32 = v175.wrapping_add(2014839935u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v172 ^ 1860120477u32;
    let mut v181: u32 = v179 ^ 2014839935u32;
    let mut v182: u32 = v180 | v181;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 655275074u32;
    let mut v185: u32 = v182.wrapping_add(327637537u32);
    let mut v186: u32 = v185.wrapping_sub(v184);
    let mut v187: u32 = v165 << 8 as u64;
    let mut v188: u32 = v187.wrapping_add(3518596352u32);
    let mut v189: u32 = v188 ^ 3518596352u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 1104308736u32;
    let mut v192: u32 = v189.wrapping_add(552154379u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u64 = v8
        .wrapping_add(18446744073709550928 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v195 & (4294967295 as u64);
    let mut v197: u64 = v196 ^ (50 as u64);
    let mut v198: u64 = v197 << 1 as u64;
    let mut v199: u64 = v198 & (32 as u64);
    let mut v200: u64 = v197.wrapping_sub(v199);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201.wrapping_add(812420624u32);
    let mut v203: u32 = v186 ^ 327637537u32;
    let mut v204: u32 = v202 ^ 812420624u32;
    let mut v205: u32 = v203 | v204;
    let mut v206: u64 = v8
        .wrapping_add(18446744073709550648 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u64 = v207 & (4294967295 as u64);
    let mut v209: u64 = v208 ^ (50 as u64);
    let mut v210: u64 = v209 << 1 as u64;
    let mut v211: u64 = v210 & (112 as u64);
    let mut v212: u64 = v209.wrapping_sub(v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213.wrapping_add(634761784u32);
    let mut v215: u64 = v8
        .wrapping_add(18446744073709550768 as u64);
    let mut v216: u64 = prefix_read_sized::<8>(ctx, v215);
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = v217 ^ 50u32;
    let mut v219: u32 = v218 << 1 as u64;
    let mut v220: u32 = v219 & 370u32;
    let mut v221: u32 = v218.wrapping_sub(v220);
    let mut v222: u64 = v8
        .wrapping_add(18446744073709550640 as u64);
    let mut v223: u64 = prefix_read_sized::<8>(ctx, v222);
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224 ^ 50u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 344u32;
    let mut v228: u32 = v225.wrapping_sub(v227);
    let mut v229: u32 = v221 << 16 as u64;
    let mut v230: u32 = v229.wrapping_add(548995072u32);
    let mut v231: u32 = v230 ^ 548995072u32;
    let mut v232: u32 = v231 << 1 as u64;
    let mut v233: u32 = v232 & 1666187264u32;
    let mut v234: u32 = v231.wrapping_add(833098105u32);
    let mut v235: u32 = v234.wrapping_sub(v233);
    let mut v236: u32 = v228 << 8 as u64;
    let mut v237: u32 = v236.wrapping_add(272739328u32);
    let mut v238: u32 = v237 ^ 272739328u32;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 3631905280u32;
    let mut v241: u32 = v238.wrapping_add(1815952856u32);
    let mut v242: u32 = v241.wrapping_sub(v240);
    let mut v243: u32 = v235 ^ 833098105u32;
    let mut v244: u32 = v242 ^ 1815952856u32;
    let mut v245: u32 = v244 | v243;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 3585087214u32;
    let mut v248: u32 = v245.wrapping_add(1792543607u32);
    let mut v249: u32 = v248.wrapping_sub(v247);
    let mut v250: u32 = v193 ^ 552154379u32;
    let mut v251: u32 = v214 ^ 634761784u32;
    let mut v252: u32 = v250 | v251;
    let mut v253: u64 = v252 as u64;
    let mut v254: u64 = v8
        .wrapping_add(18446744073709549928 as u64);
    prefix_write_sized::<8>(ctx, v254, v253);
    let mut v256: u32 = v15 as u32;
    let mut v257: u32 = v256 ^ 50u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 100u32;
    let mut v260: u32 = v257.wrapping_add(252942898u32);
    let mut v261: u32 = v260.wrapping_sub(v259);
    let mut v262: u32 = v249 ^ 1792543607u32;
    let mut v263: u32 = v261 ^ 252942898u32;
    let mut v264: u32 = v262 | v263;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 770110u32;
    let mut v267: u32 = v264.wrapping_sub(v266);
    let mut v268: u32 = v267 << 8 as u64;
    let mut v269: u32 = v268.wrapping_add(2246057728u32);
    let mut v270: u32 = v269 ^ 2246057728u32;
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 2898622976u32;
    let mut v273: u32 = v270.wrapping_add(1449311511u32);
    let mut v274: u32 = v273.wrapping_sub(v272);
    let mut v275: u64 = v8
        .wrapping_add(18446744073709550912 as u64);
    let mut v276: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v277: u64 = v276 ^ (50 as u64);
    let mut v278: u64 = v276 << 1 as u64;
    let mut v279: u64 = v278 & (10 as u64);
    let mut v280: u64 = v277.wrapping_sub(v279);
    let mut v281: u32 = v280 as u32;
    let mut v282: u32 = v281.wrapping_add(1882639365u32);
    let mut v283: u32 = v274 ^ 1449311511u32;
    let mut v284: u32 = v282 ^ 1882639365u32;
    let mut v285: u32 = v283 | v284;
    let mut v286: u64 = v8
        .wrapping_add(18446744073709550848 as u64);
    let mut v287: u64 = prefix_read_sized::<8>(ctx, v286);
    let mut v288: u32 = v287 as u32;
    let mut v289: u32 = v288 ^ 50u32;
    let mut v290: u32 = v289 << 1 as u64;
    let mut v291: u32 = v290 & 176u32;
    let mut v292: u32 = v289.wrapping_sub(v291);
    let mut v293: u64 = v8
        .wrapping_add(18446744073709550736 as u64);
    let mut v294: u64 = prefix_read_sized::<8>(ctx, v293);
    let mut v295: u32 = v294 as u32;
    let mut v296: u32 = v295 ^ 50u32;
    let mut v297: u32 = v296 << 1 as u64;
    let mut v298: u32 = v297 & 140u32;
    let mut v299: u32 = v296.wrapping_sub(v298);
    let mut v300: u32 = v292 << 16 as u64;
    let mut v301: u32 = v300.wrapping_add(1868038144u32);
    let mut v302: u32 = v301 ^ 1868038144u32;
    let mut v303: u32 = v302 << 1 as u64;
    let mut v304: u32 = v303 & 3280601088u32;
    let mut v305: u32 = v302.wrapping_add(1640334606u32);
    let mut v306: u32 = v305.wrapping_sub(v304);
    let mut v307: u32 = v299 << 8 as u64;
    let mut v308: u32 = v307.wrapping_add(1056458240u32);
    let mut v309: u32 = v308 ^ 1056458240u32;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 360970752u32;
    let mut v312: u32 = v309.wrapping_add(180485377u32);
    let mut v313: u32 = v312.wrapping_sub(v311);
    let mut v314: u32 = v306 ^ 1640334606u32;
    let mut v315: u32 = v313 ^ 180485377u32;
    let mut v316: u32 = v315 | v314;
    let mut v317: u32 = v316 << 1 as u64;
    let mut v318: u32 = v317 & 3849724556u32;
    let mut v319: u32 = v316.wrapping_add(1924862278u32);
    let mut v320: u32 = v319.wrapping_sub(v318);
    let mut v321: u64 = v8
        .wrapping_add(18446744073709550728 as u64);
    let mut v322: u64 = prefix_read_sized::<8>(ctx, v321);
    let mut v323: u32 = v322 as u32;
    let mut v324: u32 = v323 ^ 50u32;
    let mut v325: u32 = v324 << 1 as u64;
    let mut v326: u32 = v325 & 172u32;
    let mut v327: u32 = v324.wrapping_add(2102954326u32);
    let mut v328: u32 = v327.wrapping_sub(v326);
    let mut v329: u32 = v320 ^ 1924862278u32;
    let mut v330: u32 = v328 ^ 2102954326u32;
    let mut v331: u32 = v329 | v330;
    let mut v332: u32 = v331 << 1 as u64;
    let mut v333: u32 = v332 & 13083788u32;
    let mut v334: u32 = v331.wrapping_sub(v333);
    let mut v335: u32 = v334 << 8 as u64;
    let mut v336: u32 = v335.wrapping_add(3822208512u32);
    let mut v337: u32 = v336 ^ 3822208512u32;
    let mut v338: u32 = v337 << 1 as u64;
    let mut v339: u32 = v338 & 1347718144u32;
    let mut v340: u32 = v337.wrapping_add(673859249u32);
    let mut v341: u32 = v340.wrapping_sub(v339);
    let mut v342: u32 = v341 ^ 673859249u32;
    let mut v343: u32 = v342 | v330;
    let mut v344: u64 = v8
        .wrapping_add(18446744073709550688 as u64);
    let mut v345: u64 = prefix_read_sized::<8>(ctx, v344);
    let mut v346: u32 = v345 as u32;
    let mut v347: u32 = v346 ^ 50u32;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 68u32;
    let mut v350: u32 = v347.wrapping_sub(v349);
    let mut v351: u64 = v8
        .wrapping_add(18446744073709550840 as u64);
    let mut v352: u64 = prefix_read_sized::<8>(ctx, v351);
    let mut v353: u32 = v352 as u32;
    let mut v354: u32 = v353 ^ 50u32;
    let mut v355: u32 = v354 << 1 as u64;
    let mut v356: u32 = v355 & 65448u32;
    let mut v357: u32 = v354.wrapping_sub(v356);
    let mut v358: u32 = v357 << 16 as u64;
    let mut v359: u32 = v358.wrapping_add(3973316608u32);
    let mut v360: u32 = v359 ^ 3973316608u32;
    let mut v361: u32 = v360 << 1 as u64;
    let mut v362: u32 = v361 & 1409679360u32;
    let mut v363: u32 = v360.wrapping_add(704844824u32);
    let mut v364: u32 = v363.wrapping_sub(v362);
    let mut v365: u32 = v350 << 8 as u64;
    let mut v366: u32 = v365.wrapping_add(733028864u32);
    let mut v367: u32 = v366 ^ 733028864u32;
    let mut v368: u32 = v367 << 1 as u64;
    let mut v369: u32 = v368 & 1088323584u32;
    let mut v370: u32 = v367.wrapping_add(544161836u32);
    let mut v371: u32 = v370.wrapping_sub(v369);
    let mut v372: u32 = v364 ^ 704844824u32;
    let mut v373: u32 = v371 ^ 544161836u32;
    let mut v374: u32 = v372 | v373;
    let mut v375: u32 = v374 << 1 as u64;
    let mut v376: u32 = v375 & 4060347136u32;
    let mut v377: u32 = v374.wrapping_add(2030173568u32);
    let mut v378: u32 = v377.wrapping_sub(v376);
    let mut v379: u64 = v8
        .wrapping_add(18446744073709550856 as u64);
    let mut v380: u64 = prefix_read_sized::<8>(ctx, v379);
    let mut v381: u32 = v380 as u32;
    let mut v382: u32 = v381 ^ 50u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 182u32;
    let mut v385: u32 = v382.wrapping_add(1611546715u32);
    let mut v386: u32 = v385.wrapping_sub(v384);
    let mut v387: u32 = v378 ^ 2030173568u32;
    let mut v388: u32 = v386 ^ 1611546715u32;
    let mut v389: u32 = v387 | v388;
    let mut v390: u32 = v389 << 1 as u64;
    let mut v391: u32 = v390 & 9174970u32;
    let mut v392: u32 = v389.wrapping_sub(v391);
    let mut v393: u64 = v8
        .wrapping_add(18446744073709550776 as u64);
    let mut v394: u64 = prefix_read_sized::<8>(ctx, v393);
    let mut v395: u32 = v394 as u32;
    let mut v396: u32 = v395 ^ 50u32;
    let mut v397: u32 = v396 << 1 as u64;
    let mut v398: u32 = v397 & 238u32;
    let mut v399: u32 = v396.wrapping_add(315937399u32);
    let mut v400: u32 = v399.wrapping_sub(v398);
    let mut v401: u32 = v392 << 8 as u64;
    let mut v402: u32 = v401.wrapping_add(3321879808u32);
    let mut v403: u32 = v402 ^ 3321879808u32;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 4138163712u32;
    let mut v406: u32 = v403.wrapping_add(2069082096u32);
    let mut v407: u32 = v406.wrapping_sub(v405);
    let mut v408: u64 = v8
        .wrapping_add(18446744073709550680 as u64);
    let mut v409: u64 = prefix_read_sized::<8>(ctx, v408);
    let mut v410: u32 = v409 as u32;
    let mut v411: u32 = v410 ^ 4294967245u32;
    let mut v412: u32 = v411.wrapping_add(380339200u32);
    let mut v413: u32 = v407 ^ 2069082096u32;
    let mut v414: u32 = v412 ^ 380339199u32;
    let mut v415: u32 = v413 | v414;
    let mut v416: u64 = v415 as u64;
    let mut v417: u64 = v8
        .wrapping_add(18446744073709546880 as u64);
    prefix_write_sized::<8>(ctx, v417, v416);
    let mut v419: u64 = v8
        .wrapping_add(18446744073709550792 as u64);
    let mut v420: u64 = prefix_read_sized::<8>(ctx, v419);
    let mut v421: u32 = v420 as u32;
    let mut v422: u32 = v421 ^ 50u32;
    let mut v423: u32 = v422 << 1 as u64;
    let mut v424: u32 = v423 & 240u32;
    let mut v425: u32 = v422.wrapping_sub(v424);
    let mut v426: u32 = v0 as u32;
    let mut v427: u32 = v426 ^ 50u32;
    let mut v428: u32 = v427 << 1 as u64;
    let mut v429: u32 = v428 & 318u32;
    let mut v430: u32 = v427.wrapping_sub(v429);
    let mut v431: u32 = v425 << 16 as u64;
    let mut v432: u32 = v431.wrapping_add(1618477056u32);
    let mut v433: u32 = v432 ^ 1618477056u32;
    let mut v434: u32 = v433 << 1 as u64;
    let mut v435: u32 = v434 & 4246470656u32;
    let mut v436: u32 = v433.wrapping_add(2123249004u32);
    let mut v437: u32 = v436.wrapping_sub(v435);
    let mut v438: u32 = v430 << 8 as u64;
    let mut v439: u32 = v438.wrapping_add(3678183168u32);
    let mut v440: u32 = v439 ^ 3678183168u32;
    let mut v441: u32 = v440 << 1 as u64;
    let mut v442: u32 = v441 & 855450624u32;
    let mut v443: u32 = v440.wrapping_add(427725517u32);
    let mut v444: u32 = v443.wrapping_sub(v442);
    let mut v445: u32 = v437 ^ 2123249004u32;
    let mut v446: u32 = v444 ^ 427725517u32;
    let mut v447: u32 = v445 | v446;
    let mut v448: u32 = v447 << 1 as u64;
    let mut v449: u32 = v448 & 3469596382u32;
    let mut v450: u32 = v447.wrapping_add(1734798191u32);
    let mut v451: u32 = v450.wrapping_sub(v449);
    let mut v452: u32 = v451 ^ 1734798191u32;
    let mut v453: u32 = v400 ^ 315937399u32;
    let mut v454: u32 = v452 | v453;
    let mut v455: u32 = v454 << 1 as u64;
    let mut v456: u32 = v455 & 1279830u32;
    let mut v457: u32 = v454.wrapping_sub(v456);
    let mut v458: u32 = v457 << 8 as u64;
    let mut v459: u32 = v458.wrapping_add(2311301888u32);
    let mut v460: u32 = v459 ^ 2311301888u32;
    let mut v461: u32 = v460 << 1 as u64;
    let mut v462: u32 = v461 & 1420059136u32;
    let mut v463: u32 = v460.wrapping_add(710029606u32);
    let mut v464: u32 = v463.wrapping_sub(v462);
    let mut v465: u64 = v8
        .wrapping_add(18446744073709550672 as u64);
    let mut v466: u64 = prefix_read_sized::<4>(ctx, v465);
    let mut v467: u32 = v466 as u32;
    let mut v468: u32 = v467 ^ 50u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 224u32;
    let mut v471: u32 = v468.wrapping_sub(v470);
    let mut v472: u64 = v8
        .wrapping_add(18446744073709550824 as u64);
    let mut v473: u64 = prefix_read_sized::<8>(ctx, v472);
    let mut v474: u32 = v473 as u32;
    let mut v475: u32 = v474 ^ 50u32;
    let mut v476: u32 = v475 << 1 as u64;
    let mut v477: u32 = v476 & 34u32;
    let mut v478: u32 = v475.wrapping_sub(v477);
    let mut v479: u64 = v8
        .wrapping_add(18446744073709550744 as u64);
    let mut v480: u64 = prefix_read_sized::<8>(ctx, v479);
    let mut v481: u32 = v480 as u32;
    let mut v482: u32 = v481 ^ 50u32;
    let mut v483: u32 = v482 << 1 as u64;
    let mut v484: u32 = v483 & 380u32;
    let mut v485: u32 = v482.wrapping_add(264439742u32);
    let mut v486: u32 = v485.wrapping_sub(v484);
    let mut v487: u32 = v464 ^ 710029606u32;
    let mut v488: u32 = v486 ^ 264439742u32;
    let mut v489: u32 = v487 | v488;
    let mut v490: u64 = v489 as u64;
    let mut v491: u64 = v8
        .wrapping_add(18446744073709542960 as u64);
    prefix_write_sized::<8>(ctx, v491, v490);
    let mut v493: u32 = v471 << 16 as u64;
    let mut v494: u32 = v493.wrapping_add(661651456u32);
    let mut v495: u32 = v494 ^ 661651456u32;
    let mut v496: u32 = v493 & 262144u32;
    let mut v497: u32 = v495 & 2140602368u32;
    let mut v498: u32 = v497 ^ v496;
    let mut v499: u32 = v495.wrapping_add(798181604u32);
    let mut v500: u32 = v498 << 1 as u64;
    let mut v501: u32 = v499.wrapping_sub(v500);
    let mut v502: u32 = v478 << 8 as u64;
    let mut v503: u32 = v502.wrapping_add(107680000u32);
    let mut v504: u32 = v503 ^ 107680000u32;
    let mut v505: u32 = v504 << 1 as u64;
    let mut v506: u32 = v505 & 2540829184u32;
    let mut v507: u32 = v504.wrapping_add(1270414799u32);
    let mut v508: u32 = v507.wrapping_sub(v506);
    let mut v509: u32 = v501 ^ 798181604u32;
    let mut v510: u32 = v508 ^ 1270414799u32;
    let mut v511: u32 = v510 | v509;
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 958164244u32;
    let mut v514: u32 = v511.wrapping_add(479082122u32);
    let mut v515: u32 = v514.wrapping_sub(v513);
    let mut v516: u64 = v8
        .wrapping_add(18446744073709550704 as u64);
    let mut v517: u64 = prefix_read_sized::<8>(ctx, v516);
    let mut v518: u32 = v517 as u32;
    let mut v519: u32 = v518 ^ 50u32;
    let mut v520: u32 = v518 << 1 as u64;
    let mut v521: u32 = v520 & 144u32;
    let mut v522: u32 = v519.wrapping_sub(v521);
    let mut v523: u32 = v522.wrapping_add(1924818248u32);
    let mut v524: u32 = v515 ^ 479082122u32;
    let mut v525: u32 = v523 ^ 1924818248u32;
    let mut v526: u32 = v524 | v525;
    let mut v527: u32 = v526 << 1 as u64;
    let mut v528: u32 = v527 & 7587692u32;
    let mut v529: u32 = v526.wrapping_sub(v528);
    let mut v530: u64 = v8
        .wrapping_add(18446744073709550664 as u64);
    let mut v531: u64 = prefix_read_sized::<8>(ctx, v530);
    let mut v532: u64 = v531 & (4294967295 as u64);
    let mut v533: u64 = v532 ^ (50 as u64);
    let mut v534: u64 = v533 << 1 as u64;
    let mut v535: u64 = v534 & (4294967242 as u64);
    let mut v536: u64 = v533.wrapping_sub(v535);
    let mut v537: u32 = v536 as u32;
    let mut v538: u32 = v537.wrapping_add(1091583973u32);
    let mut v539: u32 = v529 << 8 as u64;
    let mut v540: u32 = v539.wrapping_add(3118708224u32);
    let mut v541: u32 = v540 ^ 3118708224u32;
    let mut v542: u32 = v541 << 1 as u64;
    let mut v543: u32 = v542 & 995709952u32;
    let mut v544: u32 = v541.wrapping_add(497855026u32);
    let mut v545: u32 = v544.wrapping_sub(v543);
    let mut v546: u64 = v8
        .wrapping_add(18446744073709550656 as u64);
    let mut v547: u64 = prefix_read_sized::<8>(ctx, v546);
    let mut v548: u32 = v547 as u32;
    let mut v549: u32 = v548 ^ 50u32;
    let mut v550: u32 = v549 << 1 as u64;
    let mut v551: u32 = v550 & 60u32;
    let mut v552: u32 = v549.wrapping_add(491675934u32);
    let mut v553: u32 = v552.wrapping_sub(v551);
    let mut v554: u32 = v545 ^ 497855026u32;
    let mut v555: u32 = v553 ^ 491675934u32;
    let mut v556: u32 = v554 | v555;
    let mut v557: u64 = v556 as u64;
    let mut v558: u64 = v8
        .wrapping_add(18446744073709542968 as u64);
    prefix_write_sized::<8>(ctx, v558, v557);
    let mut v560: u64 = v8
        .wrapping_add(18446744073709550888 as u64);
    let mut v561: u64 = prefix_read_sized::<8>(ctx, v560);
    let mut v562: u32 = v561 as u32;
    let mut v563: u32 = v562 ^ 50u32;
    let mut v564: u32 = v563 << 1 as u64;
    let mut v565: u32 = v564 & 58u32;
    let mut v566: u32 = v563.wrapping_sub(v565);
    let mut v567: u64 = v8
        .wrapping_add(18446744073709550800 as u64);
    let mut v568: u64 = prefix_read_sized::<8>(ctx, v567);
    let mut v569: u32 = v568 as u32;
    let mut v570: u32 = v569 ^ 50u32;
    let mut v571: u32 = v570 << 1 as u64;
    let mut v572: u32 = v571 & 12u32;
    let mut v573: u32 = v570.wrapping_sub(v572);
    let mut v574: u32 = v566 << 16 as u64;
    let mut v575: u32 = v574.wrapping_add(488439808u32);
    let mut v576: u32 = v575 ^ 488439808u32;
    let mut v577: u32 = v576 << 1 as u64;
    let mut v578: u32 = v577 & 3034185728u32;
    let mut v579: u32 = v576.wrapping_add(1517123406u32);
    let mut v580: u32 = v579.wrapping_sub(v578);
    let mut v581: u32 = v573 << 8 as u64;
    let mut v582: u32 = v581.wrapping_add(1233585664u32);
    let mut v583: u32 = v582 ^ 1233585664u32;
    let mut v584: u32 = v583 << 1 as u64;
    let mut v585: u32 = v584 & 2287636480u32;
    let mut v586: u32 = v583.wrapping_add(1143818422u32);
    let mut v587: u32 = v586.wrapping_sub(v585);
    let mut v588: u32 = v580 ^ 1517123406u32;
    let mut v589: u32 = v587 ^ 1143818422u32;
    let mut v590: u32 = v589 | v588;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 3061998960u32;
    let mut v593: u32 = v590.wrapping_add(1530999480u32);
    let mut v594: u32 = v593.wrapping_sub(v592);
    let mut v595: u64 = v8
        .wrapping_add(18446744073709550864 as u64);
    let mut v596: u64 = prefix_read_sized::<8>(ctx, v595);
    let mut v597: u32 = v596 as u32;
    let mut v598: u32 = v597 ^ 50u32;
    let mut v599: u32 = v598 << 1 as u64;
    let mut v600: u32 = v599 & 338u32;
    let mut v601: u32 = v598.wrapping_add(622262953u32);
    let mut v602: u32 = v601.wrapping_sub(v600);
    let mut v603: u32 = v594 ^ 1530999480u32;
    let mut v604: u32 = v602 ^ 622262953u32;
    let mut v605: u32 = v603 | v604;
    let mut v606: u32 = v605 << 1 as u64;
    let mut v607: u32 = v606 & 12983428u32;
    let mut v608: u32 = v605.wrapping_sub(v607);
    let mut v609: u64 = v8
        .wrapping_add(18446744073709550952 as u64);
    let mut v610: u64 = prefix_read_sized::<8>(ctx, v609);
    let mut v611: u32 = v610 as u32;
    let mut v612: u32 = v611 ^ 50u32;
    let mut v613: u32 = v612 << 1 as u64;
    let mut v614: u32 = v613 & 244u32;
    let mut v615: u32 = v612.wrapping_sub(v614);
    let mut v616: u32 = v608 << 8 as u64;
    let mut v617: u32 = v616.wrapping_add(3809362432u32);
    let mut v618: u32 = v617 ^ 3809362432u32;
    let mut v619: u32 = v618 << 1 as u64;
    let mut v620: u32 = v619 & 3816076288u32;
    let mut v621: u32 = v618.wrapping_add(1908038214u32);
    let mut v622: u32 = v621.wrapping_sub(v620);
    let mut v623: u64 = v8
        .wrapping_add(18446744073709550896 as u64);
    let mut v624: u64 = prefix_read_sized::<8>(ctx, v623);
    let mut v625: u64 = v624 ^ (50 as u64);
    let mut v626: u64 = v624 << 1 as u64;
    let mut v627: u64 = v626 & (258 as u64);
    let mut v628: u64 = v625.wrapping_sub(v627);
    let mut v629: u32 = v615 << 16 as u64;
    let mut v630: u32 = v629.wrapping_add(3464101888u32);
    let mut v631: u32 = v630 ^ 3464101888u32;
    let mut v632: u32 = v631 << 1 as u64;
    let mut v633: u32 = v632 & 1110048768u32;
    let mut v634: u32 = v631.wrapping_add(555081133u32);
    let mut v635: u32 = v634.wrapping_sub(v633);
    let mut v636: u32 = v628 as u32;
    let mut v637: u32 = v636 << 8 as u64;
    let mut v638: u32 = v637.wrapping_add(1249804544u32);
    let mut v639: u32 = v638 ^ 1249804544u32;
    let mut v640: u32 = v639 << 1 as u64;
    let mut v641: u32 = v640 & 1069035520u32;
    let mut v642: u32 = v639.wrapping_add(534517896u32);
    let mut v643: u32 = v642.wrapping_sub(v641);
    let mut v644: u32 = v635 ^ 555081133u32;
    let mut v645: u32 = v643 ^ 534517896u32;
    let mut v646: u32 = v645 | v644;
    let mut v647: u32 = v646 << 1 as u64;
    let mut v648: u32 = v647 & 3981712520u32;
    let mut v649: u32 = v646.wrapping_add(1990856260u32);
    let mut v650: u32 = v649.wrapping_sub(v648);
    let mut v651: u64 = v8
        .wrapping_add(18446744073709550976 as u64);
    let mut v652: u64 = prefix_read_sized::<8>(ctx, v651);
    let mut v653: u32 = v652 as u32;
    let mut v654: u32 = v653 ^ 50u32;
    let mut v655: u32 = v654 << 1 as u64;
    let mut v656: u32 = v655 & 232u32;
    let mut v657: u32 = v654.wrapping_add(677676916u32);
    let mut v658: u32 = v657.wrapping_sub(v656);
    let mut v659: u32 = v650 ^ 1990856260u32;
    let mut v660: u32 = v658 ^ 677676916u32;
    let mut v661: u32 = v659 | v660;
    let mut v662: u32 = v661 << 1 as u64;
    let mut v663: u32 = v662 & 11849930u32;
    let mut v664: u32 = v661.wrapping_sub(v663);
    let mut v665: u32 = v664 << 8 as u64;
    let mut v666: u32 = v665.wrapping_add(3664274688u32);
    let mut v667: u32 = v666 ^ 3664274688u32;
    let mut v668: u32 = v667 << 1 as u64;
    let mut v669: u32 = v668 & 19871232u32;
    let mut v670: u32 = v667.wrapping_add(9935741u32);
    let mut v671: u32 = v670.wrapping_sub(v669);
    let mut v672: u64 = v8
        .wrapping_add(18446744073709550992 as u64);
    let mut v673: u64 = prefix_read_sized::<8>(ctx, v672);
    let mut v674: u32 = v673 as u32;
    let mut v675: u32 = v674 ^ 50u32;
    let mut v676: u32 = v675 << 1 as u64;
    let mut v677: u32 = v676 & 212u32;
    let mut v678: u32 = v675.wrapping_sub(v677);
    let mut v679: u32 = v678.wrapping_add(2123485290u32);
    let mut v680: u32 = v671 ^ 9935741u32;
    let mut v681: u32 = v679 ^ 2123485290u32;
    let mut v682: u32 = v680 | v681;
    let mut v683: u64 = v682 as u64;
    prefix_write_sized::<8>(ctx, v117, v683);
    let mut v685: u32 = v622 ^ 1908038214u32;
    let mut v686: u32 = v538 ^ 1091583973u32;
    let mut v687: u32 = v685 | v686;
    let mut v688: u64 = v687 as u64;
    prefix_write_sized::<8>(ctx, v39, v688);
    let mut v690: u64 = v8
        .wrapping_add(18446744073709550936 as u64);
    let mut v691: u64 = prefix_read_sized::<8>(ctx, v690);
    let mut v692: u32 = v691 as u32;
    let mut v693: u32 = v692 ^ 50u32;
    let mut v694: u32 = v693 << 1 as u64;
    let mut v695: u32 = v694 & 148u32;
    let mut v696: u32 = v693.wrapping_add(116387658u32);
    let mut v697: u32 = v696.wrapping_sub(v695);
    let mut v698: u64 = v8
        .wrapping_add(18446744073709550968 as u64);
    let mut v699: u64 = prefix_read_sized::<8>(ctx, v698);
    let mut v700: u32 = v699 as u32;
    let mut v701: u32 = v700 ^ 50u32;
    let mut v702: u32 = v701 << 1 as u64;
    let mut v703: u32 = v702 & 62u32;
    let mut v704: u32 = v701.wrapping_sub(v703);
    let mut v705: u32 = v523 << 16 as u64;
    let mut v706: u32 = v705 ^ 1699217408u32;
    let mut v707: u32 = v706 << 1 as u64;
    let mut v708: u32 = v707 & 3427926016u32;
    let mut v709: u32 = v706.wrapping_add(1713965564u32);
    let mut v710: u32 = v709.wrapping_sub(v708);
    let mut v711: u32 = v704 << 8 as u64;
    let mut v712: u32 = v711.wrapping_add(83173120u32);
    let mut v713: u32 = v712 ^ 83173120u32;
    let mut v714: u32 = v713 << 1 as u64;
    let mut v715: u32 = v714 & 2778980864u32;
    let mut v716: u32 = v713.wrapping_add(1389490678u32);
    let mut v717: u32 = v716.wrapping_sub(v715);
    let mut v718: u32 = v710 ^ 1713965564u32;
    let mut v719: u32 = v717 ^ 1389490678u32;
    let mut v720: u32 = v719 | v718;
    let mut v721: u32 = v720 << 1 as u64;
    let mut v722: u32 = v721 & 2630572812u32;
    let mut v723: u32 = v720.wrapping_add(1315286406u32);
    let mut v724: u32 = v723.wrapping_sub(v722);
    let mut v725: u32 = v724 ^ 1315286406u32;
    let mut v726: u32 = v697 ^ 116387658u32;
    let mut v727: u32 = v725 | v726;
    let mut v728: u32 = v727 << 1 as u64;
    let mut v729: u32 = v728 & 7145152u32;
    let mut v730: u32 = v727.wrapping_sub(v729);
    let mut v731: u32 = v730 << 8 as u64;
    let mut v732: u32 = v731.wrapping_add(3062063104u32);
    let mut v733: u32 = v732 ^ 3062063104u32;
    let mut v734: u32 = v733 << 1 as u64;
    let mut v735: u32 = v734 & 3717965312u32;
    let mut v736: u32 = v733.wrapping_add(1858982823u32);
    let mut v737: u32 = v736.wrapping_sub(v735);
    let mut v738: u64 = v8
        .wrapping_add(18446744073709551000 as u64);
    let mut v739: u64 = prefix_read_sized::<8>(ctx, v738);
    let mut v740: u64 = v739 & (4294967295 as u64);
    let mut v741: u64 = v740 ^ (50 as u64);
    let mut v742: u64 = v741 << 1 as u64;
    let mut v743: u64 = v742 & (4294967242 as u64);
    let mut v744: u64 = v741.wrapping_sub(v743);
    let mut v745: u32 = v744 as u32;
    let mut v746: u32 = v745.wrapping_add(302740453u32);
    let mut v747: u32 = v737 ^ 1858982823u32;
    let mut v748: u32 = v746 ^ 302740453u32;
    let mut v749: u32 = v747 | v748;
    let mut v750: u64 = v8
        .wrapping_add(18446744073709551024 as u64);
    let mut v751: u64 = prefix_read_sized::<8>(ctx, v750);
    let mut v752: u32 = v751 as u32;
    let mut v753: u32 = v752 ^ 50u32;
    let mut v754: u32 = v753 << 1 as u64;
    let mut v755: u32 = v754 & 65532u32;
    let mut v756: u32 = v753.wrapping_sub(v755);
    let mut v757: u64 = v8
        .wrapping_add(18446744073709551080 as u64);
    let mut v758: u64 = prefix_read_sized::<8>(ctx, v757);
    let mut v759: u32 = v758 as u32;
    let mut v760: u32 = v759 ^ 50u32;
    let mut v761: u32 = v760 << 1 as u64;
    let mut v762: u32 = v761 & 16777158u32;
    let mut v763: u32 = v760.wrapping_sub(v762);
    let mut v764: u64 = v8
        .wrapping_add(18446744073709550960 as u64);
    let mut v765: u64 = prefix_read_sized::<8>(ctx, v764);
    let mut v766: u32 = v765 as u32;
    let mut v767: u32 = v766 ^ 50u32;
    let mut v768: u32 = v767 << 1 as u64;
    let mut v769: u32 = v768 & 226u32;
    let mut v770: u32 = v767.wrapping_add(662184817u32);
    let mut v771: u32 = v770.wrapping_sub(v769);
    let mut v772: u32 = v756 << 16 as u64;
    let mut v773: u32 = v772.wrapping_add(2382233600u32);
    let mut v774: u32 = v773 ^ 2382233600u32;
    let mut v775: u32 = v774 << 1 as u64;
    let mut v776: u32 = v775 & 1142161408u32;
    let mut v777: u32 = v774.wrapping_add(571082052u32);
    let mut v778: u32 = v777.wrapping_sub(v776);
    let mut v779: u32 = v763 << 8 as u64;
    let mut v780: u32 = v779.wrapping_add(1345184512u32);
    let mut v781: u32 = v780 ^ 1345184512u32;
    let mut v782: u32 = v781 << 1 as u64;
    let mut v783: u32 = v782 & 1380271616u32;
    let mut v784: u32 = v781.wrapping_add(690136027u32);
    let mut v785: u32 = v784.wrapping_sub(v783);
    let mut v786: u32 = v778 ^ 571082052u32;
    let mut v787: u32 = v785 ^ 690136027u32;
    let mut v788: u32 = v787 | v786;
    let mut v789: u32 = v788 << 1 as u64;
    let mut v790: u32 = v789 & 3536728192u32;
    let mut v791: u32 = v788.wrapping_add(1768364096u32);
    let mut v792: u32 = v791.wrapping_sub(v790);
    let mut v793: u32 = v792 ^ 1768364096u32;
    let mut v794: u32 = v771 ^ 662184817u32;
    let mut v795: u32 = v793 | v794;
    let mut v796: u32 = v795 << 1 as u64;
    let mut v797: u32 = v796 & 14227054u32;
    let mut v798: u32 = v795.wrapping_sub(v797);
    let mut v799: u32 = v798 << 8 as u64;
    let mut v800: u32 = v799.wrapping_add(3968546560u32);
    let mut v801: u32 = v800 ^ 3968546560u32;
    let mut v802: u32 = v801 << 1 as u64;
    let mut v803: u32 = v802 & 3991013888u32;
    let mut v804: u32 = v801.wrapping_add(1995507049u32);
    let mut v805: u32 = v804.wrapping_sub(v803);
    let mut v806: u64 = v8
        .wrapping_add(18446744073709551016 as u64);
    let mut v807: u64 = prefix_read_sized::<8>(ctx, v806);
    let mut v808: u32 = v807 as u32;
    let mut v809: u32 = v808 ^ 50u32;
    let mut v810: u32 = v808 << 1 as u64;
    let mut v811: u32 = v810 & 4294967192u32;
    let mut v812: u32 = v809.wrapping_add(1055344588u32);
    let mut v813: u32 = v812.wrapping_sub(v811);
    let mut v814: u32 = v805 ^ 1995507049u32;
    let mut v815: u32 = v813 ^ 1055344588u32;
    let mut v816: u32 = v814 | v815;
    let mut v817: u64 = v816 as u64;
    let mut v818: u64 = v8
        .wrapping_add(18446744073709550816 as u64);
    prefix_write_sized::<8>(ctx, v818, v817);
    let mut v820: u64 = v8
        .wrapping_add(18446744073709551056 as u64);
    let mut v821: u64 = prefix_read_sized::<8>(ctx, v820);
    let mut v822: u64 = v821 ^ (50 as u64);
    let mut v823: u64 = v821 << 1 as u64;
    let mut v824: u64 = v823 & (2 as u64);
    let mut v825: u64 = v822.wrapping_sub(v824);
    let mut v826: u64 = v8
        .wrapping_add(18446744073709551088 as u64);
    let mut v827: u64 = prefix_read_sized::<8>(ctx, v826);
    let mut v828: u32 = v827 as u32;
    let mut v829: u32 = v828 ^ 50u32;
    let mut v830: u32 = v829 << 1 as u64;
    let mut v831: u32 = v830 & 64u32;
    let mut v832: u32 = v829.wrapping_sub(v831);
    let mut v833: u32 = v825 as u32;
    let mut v834: u32 = v833 << 16 as u64;
    let mut v835: u32 = v834.wrapping_add(2365652992u32);
    let mut v836: u32 = v835 ^ 2365652992u32;
    let mut v837: u32 = v836 << 1 as u64;
    let mut v838: u32 = v837 & 2003042304u32;
    let mut v839: u32 = v836.wrapping_add(1001569801u32);
    let mut v840: u32 = v839.wrapping_sub(v838);
    let mut v841: u32 = v832 << 8 as u64;
    let mut v842: u32 = v841.wrapping_add(3046318080u32);
    let mut v843: u32 = v842 ^ 3046318080u32;
    let mut v844: u32 = v843 & 716103168u32;
    let mut v845: u32 = v842 & 2886656u32;
    let mut v846: u32 = v844 ^ v845;
    let mut v847: u32 = v843.wrapping_add(713216615u32);
    let mut v848: u32 = v846 << 1 as u64;
    let mut v849: u32 = v847.wrapping_sub(v848);
    let mut v850: u32 = v840 ^ 1001569801u32;
    let mut v851: u32 = v849 ^ 713216615u32;
    let mut v852: u32 = v851 | v850;
    let mut v853: u32 = v852 << 1 as u64;
    let mut v854: u32 = v853 & 1167860136u32;
    let mut v855: u32 = v852.wrapping_add(583930068u32);
    let mut v856: u32 = v855.wrapping_sub(v854);
    let mut v857: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    let mut v858: u64 = prefix_read_sized::<8>(ctx, v857);
    let mut v859: u32 = v858 as u32;
    let mut v860: u32 = v859 ^ 50u32;
    let mut v861: u32 = v860 << 1 as u64;
    let mut v862: u32 = v861 & 44u32;
    let mut v863: u32 = v860.wrapping_add(2033763862u32);
    let mut v864: u32 = v863.wrapping_sub(v862);
    let mut v865: u32 = v856 ^ 583930068u32;
    let mut v866: u32 = v864 ^ 2033763862u32;
    let mut v867: u32 = v865 | v866;
    let mut v868: u32 = v867 << 1 as u64;
    let mut v869: u32 = v868 & 2373750u32;
    let mut v870: u32 = v867.wrapping_sub(v869);
    let mut v871: u32 = v870 << 8 as u64;
    let mut v872: u32 = v871.wrapping_add(303840000u32);
    let mut v873: u32 = v872 ^ 303840000u32;
    let mut v874: u32 = v873 << 1 as u64;
    let mut v875: u32 = v874 & 1895984640u32;
    let mut v876: u32 = v873.wrapping_add(947992497u32);
    let mut v877: u32 = v876.wrapping_sub(v875);
    let mut v878: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    let mut v879: u64 = prefix_read_sized::<8>(ctx, v878);
    let mut v880: u32 = v879 as u32;
    let mut v881: u32 = v880 ^ 50u32;
    let mut v882: u32 = v881 << 1 as u64;
    let mut v883: u32 = v882 & 50u32;
    let mut v884: u32 = v877 ^ 947992497u32;
    let mut v885: u32 = v881.wrapping_add(519113241u32);
    let mut v886: u32 = v885.wrapping_sub(v883);
    let mut v887: u32 = v886 ^ 519113241u32;
    let mut v888: u32 = v884 | v887;
    let mut v889: u64 = v888 as u64;
    let mut v890: u64 = v8
        .wrapping_add(18446744073709549888 as u64);
    prefix_write_sized::<8>(ctx, v890, v889);
    let mut v892: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    let mut v893: u64 = prefix_read_sized::<8>(ctx, v892);
    let mut v894: u32 = v893 as u32;
    let mut v895: u32 = v894 ^ 50u32;
    let mut v896: u32 = v894 << 1 as u64;
    let mut v897: u32 = v896 & 266u32;
    let mut v898: u32 = v895.wrapping_add(1519539333u32);
    let mut v899: u32 = v898.wrapping_sub(v897);
    let mut v900: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    let mut v901: u64 = prefix_read_sized::<8>(ctx, v900);
    let mut v902: u32 = v901 as u32;
    let mut v903: u32 = v902 ^ 50u32;
    let mut v904: u32 = v903 << 1 as u64;
    let mut v905: u32 = v904 & 334u32;
    let mut v906: u32 = v903.wrapping_sub(v905);
    let mut v907: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    let mut v908: u64 = prefix_read_sized::<8>(ctx, v907);
    let mut v909: u32 = v908 as u32;
    let mut v910: u32 = v909 ^ 50u32;
    let mut v911: u32 = v910 << 1 as u64;
    let mut v912: u32 = v911 & 16777142u32;
    let mut v913: u32 = v910.wrapping_sub(v912);
    let mut v914: u32 = v906 << 16 as u64;
    let mut v915: u32 = v914.wrapping_add(2695299072u32);
    let mut v916: u32 = v915 ^ 2695299072u32;
    let mut v917: u32 = v916 << 1 as u64;
    let mut v918: u32 = v917 & 1478885376u32;
    let mut v919: u32 = v916.wrapping_add(739459252u32);
    let mut v920: u32 = v919.wrapping_sub(v918);
    let mut v921: u32 = v913 << 8 as u64;
    let mut v922: u32 = v921.wrapping_add(3631864576u32);
    let mut v923: u32 = v922 ^ 3631864576u32;
    let mut v924: u32 = v923 << 1 as u64;
    let mut v925: u32 = v924 & 125141504u32;
    let mut v926: u32 = v923.wrapping_add(62570929u32);
    let mut v927: u32 = v926.wrapping_sub(v925);
    let mut v928: u32 = v920 ^ 739459252u32;
    let mut v929: u32 = v927 ^ 62570929u32;
    let mut v930: u32 = v929 | v928;
    let mut v931: u32 = v930 << 1 as u64;
    let mut v932: u32 = v931 & 1365592012u32;
    let mut v933: u32 = v930.wrapping_add(682796006u32);
    let mut v934: u32 = v933.wrapping_sub(v932);
    let mut v935: u32 = v934 ^ 682796006u32;
    let mut v936: u32 = v899 ^ 1519539333u32;
    let mut v937: u32 = v935 | v936;
    let mut v938: u32 = v937 << 1 as u64;
    let mut v939: u32 = v938 & 6423922u32;
    let mut v940: u32 = v937.wrapping_sub(v939);
    let mut v941: u64 = v8
        .wrapping_add(18446744073709550920 as u64);
    let mut v942: u64 = prefix_read_sized::<8>(ctx, v941);
    let mut v943: u64 = v942 ^ (50 as u64);
    let mut v944: u64 = v942 << 1 as u64;
    let mut v945: u64 = v944 & (266 as u64);
    let mut v946: u64 = v943.wrapping_sub(v945);
    let mut v947: u32 = v940 << 8 as u64;
    let mut v948: u32 = v947.wrapping_add(822262016u32);
    let mut v949: u32 = v948 ^ 822262016u32;
    let mut v950: u32 = v949 & 1469048576u32;
    let mut v951: u32 = v948 & 42222592u32;
    let mut v952: u32 = v950 ^ v951;
    let mut v953: u32 = v949.wrapping_add(1426826071u32);
    let mut v954: u32 = v952 << 1 as u64;
    let mut v955: u32 = v953.wrapping_sub(v954);
    let mut v956: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    let mut v957: u64 = prefix_read_sized::<8>(ctx, v956);
    let mut v958: u64 = v957 & (4294967295 as u64);
    let mut v959: u64 = v958 ^ (50 as u64);
    let mut v960: u64 = v959 << 1 as u64;
    let mut v961: u64 = v960 & (324 as u64);
    let mut v962: u64 = v959.wrapping_sub(v961);
    let mut v963: u32 = v962 as u32;
    let mut v964: u32 = v963.wrapping_add(222683810u32);
    let mut v965: u32 = v955 ^ 1426826071u32;
    let mut v966: u32 = v964 ^ 222683810u32;
    let mut v967: u32 = v965 | v966;
    let mut v968: u64 = v967 as u64;
    let mut v969: u64 = v8
        .wrapping_add(18446744073709550880 as u64);
    let mut v970: u64 = prefix_read_sized::<8>(ctx, v969);
    let mut v971: u32 = v970 as u32;
    let mut v972: u32 = v971 ^ 50u32;
    let mut v973: u32 = v972 << 1 as u64;
    let mut v974: u32 = v973 & 142u32;
    let mut v975: u32 = v972.wrapping_sub(v974);
    let mut v976: u32 = v946 as u32;
    let mut v977: u32 = v976 << 16 as u64;
    let mut v978: u32 = v977.wrapping_add(2793734144u32);
    let mut v979: u32 = v978 ^ 2793734144u32;
    let mut v980: u32 = v979 << 1 as u64;
    let mut v981: u32 = v980 & 3179151360u32;
    let mut v982: u32 = v979.wrapping_add(1589591463u32);
    let mut v983: u32 = v982.wrapping_sub(v981);
    let mut v984: u32 = v975 << 8 as u64;
    let mut v985: u32 = v984.wrapping_add(65423104u32);
    let mut v986: u32 = v985 ^ 65423104u32;
    let mut v987: u32 = v986 << 1 as u64;
    let mut v988: u32 = v987 & 1526709248u32;
    let mut v989: u32 = v986.wrapping_add(763354744u32);
    let mut v990: u32 = v989.wrapping_sub(v988);
    let mut v991: u32 = v983 ^ 1589591463u32;
    let mut v992: u32 = v990 ^ 763354744u32;
    let mut v993: u32 = v992 | v991;
    let mut v994: u32 = v993 << 1 as u64;
    let mut v995: u32 = v994 & 1107763674u32;
    let mut v996: u32 = v993.wrapping_add(553881837u32);
    let mut v997: u32 = v996.wrapping_sub(v995);
    let mut v998: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    let mut v999: u64 = prefix_read_sized::<8>(ctx, v998);
    let mut v1000: u32 = v999 as u32;
    let mut v1001: u32 = v1000 ^ 50u32;
    let mut v1002: u32 = v1000 << 1 as u64;
    let mut v1003: u32 = v1002 & 138u32;
    let mut v1004: u32 = v1001.wrapping_add(1872450885u32);
    let mut v1005: u32 = v1004.wrapping_sub(v1003);
    let mut v1006: u32 = v997 ^ 553881837u32;
    let mut v1007: u32 = v1005 ^ 1872450885u32;
    let mut v1008: u32 = v1006 | v1007;
    let mut v1009: u32 = v1008 << 1 as u64;
    let mut v1010: u32 = v1009 & 3944682u32;
    let mut v1011: u32 = v1008.wrapping_sub(v1010);
    let mut v1012: u32 = v1011 << 8 as u64;
    let mut v1013: u32 = v1012.wrapping_add(504919296u32);
    let mut v1014: u32 = v1013 ^ 504919296u32;
    let mut v1015: u32 = v1014 << 1 as u64;
    let mut v1016: u32 = v1015 & 3187753984u32;
    let mut v1017: u32 = v1014.wrapping_add(1593877120u32);
    let mut v1018: u32 = v1017.wrapping_sub(v1016);
    let mut v1019: u64 = v8
        .wrapping_add(18446744073709551176 as u64);
    let mut v1020: u64 = prefix_read_sized::<8>(ctx, v1019);
    let mut v1021: u32 = v1020 as u32;
    let mut v1022: u32 = v1021 ^ 50u32;
    let mut v1023: u32 = v1022 << 1 as u64;
    let mut v1024: u32 = v1023 & 134u32;
    let mut v1025: u32 = v1022.wrapping_add(66653507u32);
    let mut v1026: u32 = v1025.wrapping_sub(v1024);
    let mut v1027: u32 = v1018 ^ 1593877120u32;
    let mut v1028: u32 = v1026 ^ 66653507u32;
    let mut v1029: u32 = v1027 | v1028;
    let mut v1030: u64 = v1029 as u64;
    let mut v1031: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v1032: u64 = prefix_read_sized::<8>(ctx, v1031);
    let mut v1033: u64 = v1032 & (4294967295 as u64);
    let mut v1034: u64 = v1033 ^ (50 as u64);
    let mut v1035: u64 = v1034 << 1 as u64;
    let mut v1036: u64 = v1035 & (66 as u64);
    let mut v1037: u64 = v1034.wrapping_sub(v1036);
    let mut v1038: u32 = v1037 as u32;
    let mut v1039: u32 = v1038.wrapping_add(682889761u32);
    let mut v1040: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v1041: u64 = prefix_read_sized::<8>(ctx, v1040);
    let mut v1042: u32 = v1041 as u32;
    let mut v1043: u32 = v1042 ^ 50u32;
    let mut v1044: u32 = v1043 << 1 as u64;
    let mut v1045: u32 = v1044 & 310u32;
    let mut v1046: u32 = v1043.wrapping_sub(v1045);
    let mut v1047: u64 = v8
        .wrapping_add(18446744073709551032 as u64);
    let mut v1048: u64 = prefix_read_sized::<8>(ctx, v1047);
    let mut v1049: u32 = v1048 as u32;
    let mut v1050: u32 = v1049 ^ 50u32;
    let mut v1051: u32 = v1050 << 1 as u64;
    let mut v1052: u32 = v1051 & 248u32;
    let mut v1053: u32 = v1050.wrapping_add(1696556924u32);
    let mut v1054: u32 = v1053.wrapping_sub(v1052);
    let mut v1055: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v1056: u64 = prefix_read_sized::<8>(ctx, v1055);
    let mut v1057: u32 = v1056 as u32;
    let mut v1058: u32 = v1057 ^ 50u32;
    let mut v1059: u32 = v1058 << 1 as u64;
    let mut v1060: u32 = v1059 & 42u32;
    let mut v1061: u32 = v1058.wrapping_add(849673493u32);
    let mut v1062: u32 = v1061.wrapping_sub(v1060);
    let mut v1063: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v1064: u64 = prefix_read_sized::<8>(ctx, v1063);
    let mut v1065: u32 = v1064 as u32;
    let mut v1066: u32 = v1065 ^ 50u32;
    let mut v1067: u32 = v1066 << 1 as u64;
    let mut v1068: u32 = v1067 & 92u32;
    let mut v1069: u32 = v1066.wrapping_sub(v1068);
    let mut v1070: u32 = v1046 << 16 as u64;
    let mut v1071: u32 = v1070.wrapping_add(3097165824u32);
    let mut v1072: u32 = v1071 ^ 3097165824u32;
    let mut v1073: u32 = v1072 << 1 as u64;
    let mut v1074: u32 = v1073 & 638844928u32;
    let mut v1075: u32 = v1072.wrapping_add(319480323u32);
    let mut v1076: u32 = v1075.wrapping_sub(v1074);
    let mut v1077: u32 = v1069 << 8 as u64;
    let mut v1078: u32 = v1077.wrapping_add(871050752u32);
    let mut v1079: u32 = v1078 ^ 871050752u32;
    let mut v1080: u32 = v1079 << 1 as u64;
    let mut v1081: u32 = v1080 & 1203748352u32;
    let mut v1082: u32 = v1079.wrapping_add(601874215u32);
    let mut v1083: u32 = v1082.wrapping_sub(v1081);
    let mut v1084: u32 = v1076 ^ 319480323u32;
    let mut v1085: u32 = v1083 ^ 601874215u32;
    let mut v1086: u32 = v1085 | v1084;
    let mut v1087: u32 = v1086 << 1 as u64;
    let mut v1088: u32 = v1087 & 436132594u32;
    let mut v1089: u32 = v1086.wrapping_add(218066297u32);
    let mut v1090: u32 = v1089.wrapping_sub(v1088);
    let mut v1091: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v1092: u64 = prefix_read_sized::<8>(ctx, v1091);
    let mut v1093: u32 = v1092 as u32;
    let mut v1094: u32 = v1093 ^ 50u32;
    let mut v1095: u32 = v1094 << 1 as u64;
    let mut v1096: u32 = v1095 & 65444u32;
    let mut v1097: u32 = v1094.wrapping_sub(v1096);
    let mut v1098: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v1099: u64 = prefix_read_sized::<8>(ctx, v1098);
    let mut v1100: u64 = v1099 ^ (50 as u64);
    let mut v1101: u64 = v1099 << 1 as u64;
    let mut v1102: u64 = v1101 & (16777114 as u64);
    let mut v1103: u64 = v1100.wrapping_sub(v1102);
    let mut v1104: u32 = v1097 << 16 as u64;
    let mut v1105: u32 = v1104.wrapping_add(1339162624u32);
    let mut v1106: u32 = v1105 ^ 1339162624u32;
    let mut v1107: u32 = v1106 << 1 as u64;
    let mut v1108: u32 = v1107 & 108920832u32;
    let mut v1109: u32 = v1106.wrapping_add(54460593u32);
    let mut v1110: u32 = v1109.wrapping_sub(v1108);
    let mut v1111: u32 = v1103 as u32;
    let mut v1112: u32 = v1111 << 8 as u64;
    let mut v1113: u32 = v1112.wrapping_add(1439812864u32);
    let mut v1114: u32 = v1113 ^ 1439812864u32;
    let mut v1115: u32 = v1114 << 1 as u64;
    let mut v1116: u32 = v1115 & 1429238272u32;
    let mut v1117: u32 = v1114.wrapping_add(714619196u32);
    let mut v1118: u32 = v1117.wrapping_sub(v1116);
    let mut v1119: u32 = v1110 ^ 54460593u32;
    let mut v1120: u32 = v1118 ^ 714619196u32;
    let mut v1121: u32 = v1120 | v1119;
    let mut v1122: u32 = v1121 << 1 as u64;
    let mut v1123: u32 = v1122 & 1740053770u32;
    let mut v1124: u32 = v1121.wrapping_add(870026885u32);
    let mut v1125: u32 = v1124.wrapping_sub(v1123);
    let mut v1126: u32 = v1090 ^ 218066297u32;
    let mut v1127: u32 = v1039 ^ 682889761u32;
    let mut v1128: u32 = v1126 | v1127;
    let mut v1129: u32 = v1128 << 1 as u64;
    let mut v1130: u32 = v1129 & 15786144u32;
    let mut v1131: u32 = v1128.wrapping_sub(v1130);
    let mut v1132: u32 = v1131 << 8 as u64;
    let mut v1133: u32 = v1132.wrapping_add(2020626432u32);
    let mut v1134: u32 = v1133 ^ 2020626432u32;
    let mut v1135: u32 = v1134 << 1 as u64;
    let mut v1136: u32 = v1135 & 3376966656u32;
    let mut v1137: u32 = v1134.wrapping_add(1688483352u32);
    let mut v1138: u32 = v1137.wrapping_sub(v1136);
    let mut v1139: u32 = v1138 ^ 1688483352u32;
    let mut v1140: u32 = v1054 ^ 1696556924u32;
    let mut v1141: u32 = v1139 | v1140;
    let mut v1142: u64 = v1141 as u64;
    let mut v1143: u32 = v1125 ^ 870026885u32;
    let mut v1144: u32 = v1062 ^ 849673493u32;
    let mut v1145: u32 = v1143 | v1144;
    let mut v1146: u32 = v1145 << 1 as u64;
    let mut v1147: u32 = v1146 & 3880598u32;
    let mut v1148: u32 = v1145.wrapping_sub(v1147);
    let mut v1149: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v1150: u64 = prefix_read_sized::<8>(ctx, v1149);
    let mut v1151: u32 = v1150 as u32;
    let mut v1152: u32 = v1151 ^ 50u32;
    let mut v1153: u32 = v1152 << 1 as u64;
    let mut v1154: u32 = v1153 & 340u32;
    let mut v1155: u32 = v1152.wrapping_sub(v1154);
    let mut v1156: u32 = v1148 << 8 as u64;
    let mut v1157: u32 = v1156.wrapping_add(2644200192u32);
    let mut v1158: u32 = v1157 ^ 2644200192u32;
    let mut v1159: u32 = v1158 << 1 as u64;
    let mut v1160: u32 = v1159 & 4010486784u32;
    let mut v1161: u32 = v1158.wrapping_add(2005243534u32);
    let mut v1162: u32 = v1161.wrapping_sub(v1160);
    let mut v1163: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v1164: u64 = prefix_read_sized::<8>(ctx, v1163);
    let mut v1165: u32 = v1164 as u32;
    let mut v1166: u32 = v1165 ^ 50u32;
    let mut v1167: u32 = v1166 << 1 as u64;
    let mut v1168: u32 = v1167 & 234u32;
    let mut v1169: u32 = v1166.wrapping_add(550869621u32);
    let mut v1170: u32 = v1169.wrapping_sub(v1168);
    let mut v1171: u32 = v1162 ^ 2005243534u32;
    let mut v1172: u32 = v1170 ^ 550869621u32;
    let mut v1173: u32 = v1171 | v1172;
    let mut v1174: u64 = v1173 as u64;
    let mut v1175: u32 = v1155 << 16 as u64;
    let mut v1176: u32 = v1175.wrapping_add(212467712u32);
    let mut v1177: u32 = v1176 ^ 212467712u32;
    let mut v1178: u32 = v1176 & 5570560u32;
    let mut v1179: u32 = v1177 & 2145320960u32;
    let mut v1180: u32 = v1179 ^ v1178;
    let mut v1181: u32 = v1177.wrapping_add(1066049974u32);
    let mut v1182: u32 = v1180 << 1 as u64;
    let mut v1183: u32 = v1181.wrapping_sub(v1182);
    let mut v1184: u32 = v679 << 8 as u64;
    let mut v1185: u32 = v1184 ^ 2446354944u32;
    let mut v1186: u32 = v1185 << 1 as u64;
    let mut v1187: u32 = v1186 & 169456640u32;
    let mut v1188: u32 = v1185.wrapping_add(84728512u32);
    let mut v1189: u32 = v1188.wrapping_sub(v1187);
    let mut v1190: u32 = v1183 ^ 1066049974u32;
    let mut v1191: u32 = v1189 ^ 84728512u32;
    let mut v1192: u32 = v1190 | v1191;
    let mut v1193: u32 = v1192 << 1 as u64;
    let mut v1194: u32 = v1193 & 768365816u32;
    let mut v1195: u32 = v1192.wrapping_add(384182908u32);
    let mut v1196: u32 = v1195.wrapping_sub(v1194);
    let mut v1197: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v1198: u64 = prefix_read_sized::<8>(ctx, v1197);
    let mut v1199: u32 = v1198 as u32;
    let mut v1200: u32 = v1199 ^ 50u32;
    let mut v1201: u32 = v1200 << 1 as u64;
    let mut v1202: u32 = v1201 & 376u32;
    let mut v1203: u32 = v1200.wrapping_add(1501653180u32);
    let mut v1204: u32 = v1203.wrapping_sub(v1202);
    let mut v1205: u32 = v1196 ^ 384182908u32;
    let mut v1206: u32 = v1204 ^ 1501653180u32;
    let mut v1207: u32 = v1205 | v1206;
    let mut v1208: u32 = v1207 << 1 as u64;
    let mut v1209: u32 = v1208 & 5553732u32;
    let mut v1210: u32 = v1207.wrapping_sub(v1209);
    let mut v1211: u32 = v1210 << 8 as u64;
    let mut v1212: u32 = v1211.wrapping_add(2858361344u32);
    let mut v1213: u32 = v1212 ^ 2858361344u32;
    let mut v1214: u32 = v1213 << 1 as u64;
    let mut v1215: u32 = v1214 & 3470531072u32;
    let mut v1216: u32 = v1213.wrapping_add(1735265762u32);
    let mut v1217: u32 = v1216.wrapping_sub(v1215);
    let mut v1218: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v1219: u64 = prefix_read_sized::<8>(ctx, v1218);
    let mut v1220: u64 = v1219 & (4294967295 as u64);
    let mut v1221: u64 = v1220 ^ (50 as u64);
    let mut v1222: u64 = v1221 << 1 as u64;
    let mut v1223: u64 = v1222 & (4294967198 as u64);
    let mut v1224: u64 = v1221.wrapping_sub(v1223);
    let mut v1225: u32 = v1224 as u32;
    let mut v1226: u32 = v1225.wrapping_add(817148623u32);
    let mut v1227: u32 = v1217 ^ 1735265762u32;
    let mut v1228: u32 = v1226 ^ 817148623u32;
    let mut v1229: u32 = v1227 | v1228;
    let mut v1230: u64 = v1229 as u64;
    let mut v1231: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v1232: u64 = prefix_read_sized::<8>(ctx, v1231);
    let mut v1233: u32 = v1232 as u32;
    let mut v1234: u32 = v1233 ^ 50u32;
    let mut v1235: u32 = v1234 << 1 as u64;
    let mut v1236: u32 = v1235 & 65454u32;
    let mut v1237: u32 = v1234.wrapping_sub(v1236);
    let mut v1238: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v1239: u64 = prefix_read_sized::<8>(ctx, v1238);
    let mut v1240: u32 = v1239 as u32;
    let mut v1241: u32 = v1240 ^ 50u32;
    let mut v1242: u32 = v1241 << 1 as u64;
    let mut v1243: u32 = v1242 & 296u32;
    let mut v1244: u32 = v1241.wrapping_sub(v1243);
    let mut v1245: u32 = v1237 << 16 as u64;
    let mut v1246: u32 = v1245.wrapping_add(601292800u32);
    let mut v1247: u32 = v1246 ^ 601292800u32;
    let mut v1248: u32 = v1247 << 1 as u64;
    let mut v1249: u32 = v1248 & 443547648u32;
    let mut v1250: u32 = v1247.wrapping_add(221821038u32);
    let mut v1251: u32 = v1250.wrapping_sub(v1249);
    let mut v1252: u32 = v1244 << 8 as u64;
    let mut v1253: u32 = v1252.wrapping_add(511218688u32);
    let mut v1254: u32 = v1253 ^ 511218688u32;
    let mut v1255: u32 = v1254 << 1 as u64;
    let mut v1256: u32 = v1255 & 3777129984u32;
    let mut v1257: u32 = v1254.wrapping_add(1888565189u32);
    let mut v1258: u32 = v1257.wrapping_sub(v1256);
    let mut v1259: u32 = v1251 ^ 221821038u32;
    let mut v1260: u32 = v1258 ^ 1888565189u32;
    let mut v1261: u32 = v1260 | v1259;
    let mut v1262: u32 = v1261 << 1 as u64;
    let mut v1263: u32 = v1262 & 574941306u32;
    let mut v1264: u32 = v1261.wrapping_add(287470653u32);
    let mut v1265: u32 = v1264.wrapping_sub(v1263);
    let mut v1266: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v1267: u64 = prefix_read_sized::<8>(ctx, v1266);
    let mut v1268: u32 = v1267 as u32;
    let mut v1269: u32 = v1268 ^ 50u32;
    let mut v1270: u32 = v1268 << 1 as u64;
    let mut v1271: u32 = v1270 & 280u32;
    let mut v1272: u32 = v1269.wrapping_add(1578311564u32);
    let mut v1273: u32 = v1272.wrapping_sub(v1271);
    let mut v1274: u32 = v1265 ^ 287470653u32;
    let mut v1275: u32 = v1273 ^ 1578311564u32;
    let mut v1276: u32 = v1274 | v1275;
    let mut v1277: u32 = v1276 << 1 as u64;
    let mut v1278: u32 = v1277 & 7318518u32;
    let mut v1279: u32 = v1276.wrapping_sub(v1278);
    let mut v1280: u32 = v1279 << 8 as u64;
    let mut v1281: u32 = v1280.wrapping_add(936770304u32);
    let mut v1282: u32 = v1281 ^ 936770304u32;
    let mut v1283: u32 = v1282 << 1 as u64;
    let mut v1284: u32 = v1283 & 1825364480u32;
    let mut v1285: u32 = v1282.wrapping_add(912682483u32);
    let mut v1286: u32 = v1285.wrapping_sub(v1284);
    let mut v1287: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v1288: u64 = prefix_read_sized::<8>(ctx, v1287);
    let mut v1289: u64 = v1288 & (4294967295 as u64);
    let mut v1290: u64 = v1289 ^ (50 as u64);
    let mut v1291: u64 = v1290 << 1 as u64;
    let mut v1292: u64 = v1291 & (32 as u64);
    let mut v1293: u32 = v1286 ^ 912682483u32;
    let mut v1294: u64 = v1290.wrapping_sub(v1292);
    let mut v1295: u32 = v1294 as u32;
    let mut v1296: u32 = v1295.wrapping_add(2047738640u32);
    let mut v1297: u32 = v1296 ^ 2047738640u32;
    let mut v1298: u32 = v1293 | v1297;
    let mut v1299: u64 = v1298 as u64;
    let mut v1300: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v1301: u64 = prefix_read_sized::<8>(ctx, v1300);
    let mut v1302: u64 = v1301 << 32 as u64;
    let mut v1303: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1304: u64 = (v1302 as i64 >> 30 as u64)
        as u64;
    let mut v1305: u64 = v1303.wrapping_add(v1304);
    let mut v1306: u64 = prefix_read_sized::<4>(ctx, v1305);
    let mut v1307: u64 = v1306 << 32 as u64;
    let mut v1308: u64 = (v1307 as i64 >> 32 as u64)
        as u64;
    let mut v1309: u64 = p1
        .wrapping_add(2962292 as u64);
    let mut v1310: u64 = v1309.wrapping_add(v1308);
    let mut v1311: u64 = v1301
        .wrapping_add(1 as u64);
    let mut v1312: u64 = v1311 & (4294967295 as u64);
    let mut v1313: u64 = v8
        .wrapping_add(18446744073709547008 as u64);
    let mut v1314: u64 = prefix_read_sized::<8>(ctx, v1313);
    let mut v1315: u64 = v1314
        .wrapping_add(607891947 as u64);
    let mut v1316: u64 = v1315 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v1313, v1316);
    let mut v1318: u64 = v8
        .wrapping_add(18446744073709550288 as u64);
    let mut v1319: u64 = prefix_read_sized::<8>(ctx, v1318);
    let mut v1320: u64 = v1319
        .wrapping_add(559505459 as u64);
    let mut v1321: u64 = v1320 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v1318, v1321);
    let mut v1323: u64 = v8
        .wrapping_add(18446744073709546896 as u64);
    let mut v1324: u64 = prefix_read_sized::<8>(ctx, v1323);
    let mut v1325: u64 = v1324
        .wrapping_add(1239732319 as u64);
    let mut v1326: u64 = v1325 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v1323, v1326);
    let mut v1328: u64 = v8
        .wrapping_add(18446744073709546928 as u64);
    let mut v1329: u64 = prefix_read_sized::<8>(ctx, v1328);
    let mut v1330: u64 = v1329
        .wrapping_add(376780590 as u64);
    let mut v1331: u64 = v1330 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v1328, v1331);
    let mut v1333: u64 = v8
        .wrapping_add(18446744073709550496 as u64);
    let mut v1334: u64 = prefix_read_sized::<4>(ctx, v1333);
    let mut v1335: u64 = v1334 & (1215783894 as u64);
    prefix_write_sized::<4>(ctx, v1333, v1335);
    let mut v1337: u64 = v8
        .wrapping_add(18446744073709550512 as u64);
    let mut v1338: u64 = prefix_read_sized::<4>(ctx, v1337);
    let mut v1339: u64 = v1338 & (1119010918 as u64);
    prefix_write_sized::<4>(ctx, v1337, v1339);
    let mut v1341: u64 = v8
        .wrapping_add(18446744073709550720 as u64);
    let mut v1342: u64 = prefix_read_sized::<4>(ctx, v1341);
    let mut v1343: u64 = v1342 & (2479464638 as u64);
    prefix_write_sized::<4>(ctx, v1341, v1343);
    let mut v1345: u64 = v8
        .wrapping_add(18446744073709550592 as u64);
    let mut v1346: u64 = prefix_read_sized::<4>(ctx, v1345);
    let mut v1347: u64 = v1346 & (753561180 as u64);
    prefix_write_sized::<4>(ctx, v1345, v1347);
    let mut v1349: u32 = v205 << 1 as u64;
    let mut v1350: u64 = v1349 as u64;
    let mut v1351: u32 = v205.wrapping_add(853001591u32);
    let mut v1352: u64 = v1351 as u64;
    let mut v1353: u64 = v8
        .wrapping_add(18446744073709540864 as u64);
    prefix_write_sized::<8>(ctx, v1353, v1352);
    let mut v1355: u32 = v285 << 1 as u64;
    let mut v1356: u64 = v1355 as u64;
    let mut v1357: u32 = v285.wrapping_add(782442368u32);
    let mut v1358: u64 = v1357 as u64;
    let mut v1359: u64 = v8
        .wrapping_add(18446744073709550096 as u64);
    prefix_write_sized::<8>(ctx, v1359, v1358);
    let mut v1361: u32 = v343 << 1 as u64;
    let mut v1362: u64 = v1361 as u64;
    let mut v1363: u32 = v343.wrapping_add(2072411583u32);
    let mut v1364: u64 = v1363 as u64;
    let mut v1365: u64 = v8
        .wrapping_add(18446744073709550192 as u64);
    prefix_write_sized::<8>(ctx, v1365, v1364);
    let mut v1367: u64 = prefix_read_sized::<8>(ctx, v417);
    let mut v1368: u64 = v1367 << 1 as u64;
    let mut v1369: u64 = v1368 & (4294967294 as u64);
    let mut v1370: u64 = v1367
        .wrapping_add(1367730655 as u64);
    let mut v1371: u64 = v1370 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v417, v1371);
    let mut v1373: u32 = v749 << 1 as u64;
    let mut v1374: u64 = v1373 as u64;
    let mut v1375: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<4>(ctx, v1375, v1374);
    let mut v1377: u32 = v749.wrapping_add(1777835157u32);
    let mut v1378: u64 = v1377 as u64;
    let mut v1379: u64 = v8
        .wrapping_add(18446744073709541016 as u64);
    prefix_write_sized::<8>(ctx, v1379, v1378);
    let mut v1381: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v1382: u64 = v1381 << 1 as u64;
    let mut v1383: u64 = v1382 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1091, v1383);
    let mut v1385: u64 = prefix_read_sized::<8>(ctx, v254);
    let mut v1386: u64 = v1385 << 1 as u64;
    let mut v1387: u64 = v1386 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1098, v1387);
    let mut v1389: u64 = prefix_read_sized::<8>(ctx, v491);
    let mut v1390: u64 = v1389 << 1 as u64;
    let mut v1391: u64 = v1390 & (4294967294 as u64);
    let mut v1392: u64 = prefix_read_sized::<8>(ctx, v558);
    let mut v1393: u64 = v1392 << 1 as u64;
    let mut v1394: u64 = v1393 & (4294967294 as u64);
    let mut v1395: u64 = v8
        .wrapping_add(18446744073709541056 as u64);
    prefix_write_sized::<8>(ctx, v1395, v1394);
    let mut v1397: u64 = prefix_read_sized::<8>(ctx, v117);
    let mut v1398: u64 = v1397 << 1 as u64;
    let mut v1399: u64 = v1398 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1163, v1399);
    let mut v1401: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v1402: u64 = v1401 << 1 as u64;
    let mut v1403: u64 = v1402 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1149, v1403);
    let mut v1405: u64 = prefix_read_sized::<8>(ctx, v818);
    let mut v1406: u64 = v1405 << 1 as u64;
    let mut v1407: u64 = v1406 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1197, v1407);
    let mut v1409: u64 = prefix_read_sized::<8>(ctx, v890);
    let mut v1410: u64 = v1409 << 1 as u64;
    let mut v1411: u64 = v1410 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1218, v1411);
    let mut v1413: u64 = v8
        .wrapping_add(18446744073709546832 as u64);
    prefix_write_sized::<8>(ctx, v1413, v968);
    let mut v1415: u32 = v967 << 1 as u64;
    let mut v1416: u64 = v1415 as u64;
    prefix_write_sized::<4>(ctx, v1231, v1416);
    let mut v1418: u64 = v8
        .wrapping_add(18446744073709547000 as u64);
    prefix_write_sized::<8>(ctx, v1418, v1030);
    let mut v1420: u32 = v1029 << 1 as u64;
    let mut v1421: u64 = v1420 as u64;
    prefix_write_sized::<4>(ctx, v1238, v1421);
    let mut v1423: u64 = v8
        .wrapping_add(18446744073709546904 as u64);
    prefix_write_sized::<8>(ctx, v1423, v1142);
    let mut v1425: u32 = v1141 << 1 as u64;
    let mut v1426: u64 = v1425 as u64;
    prefix_write_sized::<4>(ctx, v1266, v1426);
    let mut v1428: u64 = v8
        .wrapping_add(18446744073709546984 as u64);
    prefix_write_sized::<8>(ctx, v1428, v1174);
    let mut v1430: u32 = v1173 << 1 as u64;
    let mut v1431: u64 = v1430 as u64;
    prefix_write_sized::<4>(ctx, v1287, v1431);
    let mut v1433: u64 = v8
        .wrapping_add(18446744073709546936 as u64);
    prefix_write_sized::<8>(ctx, v1433, v1230);
    let mut v1435: u32 = v1229 << 1 as u64;
    let mut v1436: u64 = v1435 as u64;
    prefix_write_sized::<4>(ctx, v1300, v1436);
    prefix_write_sized::<8>(ctx, v206, v1299);
    let mut v1439: u32 = v1298 << 1 as u64;
    let mut v1440: u32 = v1439 ^ v1298;
    let mut v1441: u8 = ((v1439 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1442: u8 = v1439 as u8;
    let mut v1443: u8 = (v1442 as u64 >> 4 as u64)
        as u8;
    let mut v1444: u8 = v1443 ^ v1442;
    let mut v1445: u8 = (v1444 as u64 >> 2 as u64)
        as u8;
    let mut v1446: u8 = v1445 ^ v1444;
    let mut v1447: u8 = (v1446 as u64 >> 1 as u64)
        as u8;
    let mut v1448: u8 = v1447 ^ v1446;
    let mut v1449: u64 = v1439 as u64;
    let mut v1450: u64 = p1
        .wrapping_add(2967792 as u64);
    let mut v1451: u64 = v1310.wrapping_sub(p1);
    *p0 = 298592673 as u64;
    *v1 = v1449;
    *v2 = v1350;
    *v3 = v1310;
    *v4 = v1230;
    *v5 = v1174;
    *v7 = v8;
    *v9 = v10;
    *v11 = v1391;
    *v12 = v1369;
    *v13 = v1312;
    *v14 = v1356;
    *v16 = v968;
    *v17 = v1362;
    *v18 = 2859588109 as u64;
    *v19 = v1450;
    let mut v1468: u32 = (v1298 as u64 >> 31 as u64)
        as u32;
    let mut v1469: u8 = v1448 << 2 as u64;
    let mut v1470: u8 = v1469 & 4u8;
    let mut v1471: u8 = v1470 ^ 4u8;
    let mut v1472: u32 = v1471 as u32;
    let mut v1473: u32 = v1468 | v1472;
    let mut v1474: u64 = v1473 as u64;
    let mut v1475: u64 = (if v1441 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1476: u32 = (v1439 as u64 >> 24 as u64)
        as u32;
    let mut v1477: u32 = v1476 & 128u32;
    let mut v1478: u64 = v1477 as u64;
    let mut v1479: u32 = (v1440 as u64 >> 20 as u64)
        as u32;
    let mut v1480: u32 = v1479 & 2048u32;
    let mut v1481: u64 = v1480 as u64;
    let mut v1482: u64 = v1475 | v1478;
    let mut v1483: u64 = v1482 | v1481;
    let mut v1484: u64 = v1483 | v1474;
    *v20 = v1484;
    *v21 = 2245 as u64;
    return v1451;
}
pub(crate) unsafe fn temari_spc_key_setup_2d48f0(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: u32 = v0 as u32;
    let mut v24: u32 = v23.wrapping_mul(5621u32);
    let mut v25: u32 = v23.wrapping_mul(6419u32);
    let mut v26: u32 = v24.wrapping_add(967513340u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v20.wrapping_mul(v27);
    let mut v29: u64 = v28 >> 44 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294961144u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = v25.wrapping_add(3220229323u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u32 = v39.wrapping_add(v34);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v41 << 2 as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48.wrapping_add(v33);
    let mut v50: u64 = v46 & (255 as u64);
    let mut v51: u64 = v50 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v49, v51);
    let mut v53: u64 = v0 & (4294967295 as u64);
    let mut v54: u8 = ((v53 == (298592928 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u64 = v0.wrapping_add(1 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v14 & (4294967295 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = (if v54 as i32 != 0 {
        15 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v65: u64 = v14.wrapping_add(v64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = v54 as u64;
    let mut v68: u64 = v14.wrapping_add(v67);
    let mut v69: u64 = v68 << 32 as u64;
    let mut v70: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v71: u64 = (v69 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v70);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = v75.wrapping_add(v22);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = v22 ^ v75;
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
    *p0 = v56;
    *v1 = v2;
    *v3 = v4;
    *v63 = v76;
    *v62 = v70;
    *v61 = v33;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v66;
    *v15 = v16;
    *v60 = v57;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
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
    *v59 = v119;
    *v58 = 2245 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_key_setup_2d4978(ctx: *mut super::prefix_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v16
        .wrapping_add(4294967288 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709547008 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709550496 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709550288 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709550512 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709546896 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709550720 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = v8
        .wrapping_add(18446744073709546928 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v8
        .wrapping_add(18446744073709550592 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709549864 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(872132069 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v59);
    let mut v61: u64 = v3 & (1706003182 as u64);
    let mut v62: u64 = v8
        .wrapping_add(18446744073709540864 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v63.wrapping_sub(v61);
    let mut v65: u64 = v64 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v65);
    let mut v67: u64 = v8
        .wrapping_add(18446744073709549928 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v68
        .wrapping_add(2054764136 as u64);
    let mut v70: u64 = v69 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v67, v70);
    let mut v72: u64 = v18 & (1564884736 as u64);
    let mut v73: u64 = v8
        .wrapping_add(18446744073709550096 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74.wrapping_sub(v72);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v76);
    let mut v78: u64 = v21 & (4144823166 as u64);
    let mut v79: u64 = v8
        .wrapping_add(18446744073709550192 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v80.wrapping_sub(v78);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v79, v82);
    let mut v84: u64 = v14 & (2735461310 as u64);
    let mut v85: u64 = v8
        .wrapping_add(18446744073709546880 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v86.wrapping_sub(v84);
    let mut v88: u64 = v87 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v85, v88);
    let mut v90: u64 = v12 & (1308716708 as u64);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709542960 as u64);
    let mut v92: u64 = prefix_read_sized::<8>(ctx, v91);
    let mut v93: u64 = v8
        .wrapping_add(18446744073709541056 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v94 & (4217220990 as u64);
    prefix_write_sized::<8>(ctx, v93, v95);
    let mut v97: u64 = v8
        .wrapping_add(18446744073709550616 as u64);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v97);
    let mut v99: u64 = v98
        .wrapping_add(877412261 as u64);
    let mut v100: u64 = v99 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v97, v100);
    let mut v102: u64 = v8
        .wrapping_add(18446744073709550328 as u64);
    let mut v103: u64 = prefix_read_sized::<8>(ctx, v102);
    let mut v104: u64 = v103
        .wrapping_add(855724204 as u64);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v102, v105);
    let mut v107: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108 & (3555670314 as u64);
    let mut v110: u64 = v8
        .wrapping_add(18446744073709541016 as u64);
    let mut v111: u64 = prefix_read_sized::<8>(ctx, v110);
    let mut v112: u64 = v111.wrapping_sub(v109);
    let mut v113: u64 = v112 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v110, v113);
    let mut v115: u64 = v8
        .wrapping_add(18446744073709550816 as u64);
    let mut v116: u64 = prefix_read_sized::<8>(ctx, v115);
    let mut v117: u64 = v116
        .wrapping_add(389592539 as u64);
    let mut v118: u64 = v117 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v115, v118);
    let mut v120: u64 = v8
        .wrapping_add(18446744073709549888 as u64);
    let mut v121: u64 = prefix_read_sized::<8>(ctx, v120);
    let mut v122: u64 = v121
        .wrapping_add(1308917118 as u64);
    let mut v123: u64 = v122 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v120, v123);
    let mut v125: u64 = v8
        .wrapping_add(18446744073709546832 as u64);
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v125);
    let mut v127: u64 = v126
        .wrapping_add(1056429767 as u64);
    let mut v128: u64 = v127 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v125, v128);
    let mut v130: u64 = v8
        .wrapping_add(18446744073709547000 as u64);
    let mut v131: u64 = prefix_read_sized::<8>(ctx, v130);
    let mut v132: u64 = v131
        .wrapping_add(668913308 as u64);
    let mut v133: u64 = v132 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v130, v133);
    let mut v135: u64 = v8
        .wrapping_add(18446744073709546904 as u64);
    let mut v136: u64 = prefix_read_sized::<8>(ctx, v135);
    let mut v137: u64 = v136
        .wrapping_add(922791205 as u64);
    let mut v138: u64 = v137 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v135, v138);
    let mut v140: u64 = v8
        .wrapping_add(18446744073709546984 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v141
        .wrapping_add(1242407461 as u64);
    let mut v143: u64 = v142 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v140, v143);
    let mut v145: u64 = v8
        .wrapping_add(18446744073709546936 as u64);
    let mut v146: u64 = prefix_read_sized::<8>(ctx, v145);
    let mut v147: u64 = v146
        .wrapping_add(448656909 as u64);
    let mut v148: u64 = v147 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v145, v148);
    let mut v150: u64 = v8
        .wrapping_add(18446744073709550648 as u64);
    let mut v151: u64 = prefix_read_sized::<8>(ctx, v150);
    let mut v152: u64 = v151
        .wrapping_add(1096356845 as u64);
    let mut v153: u64 = v152 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v150, v153);
    let mut v155: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v156: u64 = prefix_read_sized::<4>(ctx, v155);
    let mut v157: u64 = v156 & (1744264138 as u64);
    prefix_write_sized::<4>(ctx, v155, v157);
    let mut v159: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v160: u64 = prefix_read_sized::<4>(ctx, v159);
    let mut v161: u64 = v160 & (4109528272 as u64);
    prefix_write_sized::<4>(ctx, v159, v161);
    let mut v163: u64 = v92.wrapping_sub(v90);
    let mut v164: u64 = v163
        .wrapping_add(654358354 as u64);
    let mut v165: u64 = v164 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v91, v165);
    let mut v167: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u64 = v168 & (1754824522 as u64);
    prefix_write_sized::<4>(ctx, v167, v169);
    let mut v171: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v172: u64 = prefix_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v172 & (1711448408 as u64);
    prefix_write_sized::<4>(ctx, v171, v173);
    let mut v175: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v176: u64 = prefix_read_sized::<4>(ctx, v175);
    let mut v177: u64 = v176 & (779185078 as u64);
    prefix_write_sized::<4>(ctx, v175, v177);
    let mut v179: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v180: u64 = prefix_read_sized::<4>(ctx, v179);
    let mut v181: u64 = v180 & (2617834236 as u64);
    prefix_write_sized::<4>(ctx, v179, v181);
    let mut v183: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v184: u64 = prefix_read_sized::<4>(ctx, v183);
    let mut v185: u64 = v184 & (2112859534 as u64);
    prefix_write_sized::<4>(ctx, v183, v185);
    let mut v187: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v188: u64 = prefix_read_sized::<4>(ctx, v187);
    let mut v189: u64 = v188 & (1337826616 as u64);
    prefix_write_sized::<4>(ctx, v187, v189);
    let mut v191: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v192: u64 = prefix_read_sized::<4>(ctx, v191);
    let mut v193: u64 = v192 & (1845582410 as u64);
    prefix_write_sized::<4>(ctx, v191, v193);
    let mut v195: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v196: u64 = prefix_read_sized::<4>(ctx, v195);
    let mut v197: u64 = v196 & (2484814922 as u64);
    prefix_write_sized::<4>(ctx, v195, v197);
    let mut v199: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v200: u64 = prefix_read_sized::<4>(ctx, v199);
    let mut v201: u64 = v200 & (897313818 as u64);
    prefix_write_sized::<4>(ctx, v199, v201);
    let mut v203: u64 = v1 & (2192713690 as u64);
    let mut v204: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<4>(ctx, v204, v203);
    let mut v206: u64 = v8
        .wrapping_add(18446744073709551384 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u64 = v207
        .wrapping_add(4734 as u64);
    let mut v209: u64 = prefix_read_sized::<1>(ctx, v208);
    let mut v210: u32 = v209 as u32;
    let mut v211: u32 = v210 & 255u32;
    let mut v212: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v213: u64 = prefix_read_sized::<8>(ctx, v212);
    let mut v214: u64 = v213
        .wrapping_add(6016 as u64);
    let mut v215: u64 = prefix_read_sized::<1>(ctx, v214);
    let mut v216: u32 = v215 as u32;
    let mut v217: u32 = v216 & 255u32;
    let mut v218: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v219: u64 = prefix_read_sized::<8>(ctx, v218);
    let mut v220: u64 = v219
        .wrapping_add(3027 as u64);
    let mut v221: u64 = prefix_read_sized::<1>(ctx, v220);
    let mut v222: u64 = v221 & (255 as u64);
    let mut v223: u32 = v217 ^ 50u32;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 6u32;
    let mut v226: u32 = v223.wrapping_sub(v225);
    let mut v227: u32 = v226 << 16 as u64;
    let mut v228: u64 = v222 ^ (50 as u64);
    let mut v229: u64 = v221 << 1 as u64;
    let mut v230: u64 = v229 & (136 as u64);
    let mut v231: u64 = v228.wrapping_sub(v230);
    let mut v232: u32 = v231 as u32;
    let mut v233: u32 = v232 << 8 as u64;
    let mut v234: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v235: u64 = prefix_read_sized::<8>(ctx, v234);
    let mut v236: u64 = v235
        .wrapping_add(4969 as u64);
    let mut v237: u64 = prefix_read_sized::<1>(ctx, v236);
    let mut v238: u64 = v237 & (255 as u64);
    let mut v239: u32 = v227.wrapping_add(2969763840u32);
    let mut v240: u32 = v239 ^ 2969763840u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 322699264u32;
    let mut v243: u32 = v240.wrapping_add(161379001u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u32 = v233.wrapping_add(2097366016u32);
    let mut v246: u32 = v245 ^ 2097366016u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 984659456u32;
    let mut v249: u32 = v246.wrapping_add(1566071693u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v244 ^ 161379001u32;
    let mut v252: u32 = v250 ^ 1566071693u32;
    let mut v253: u32 = v252 | v251;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 1750073702u32;
    let mut v256: u32 = v253.wrapping_add(1948778675u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v259: u64 = prefix_read_sized::<8>(ctx, v258);
    let mut v260: u64 = v259
        .wrapping_add(3596 as u64);
    let mut v261: u64 = prefix_read_sized::<1>(ctx, v260);
    let mut v262: u32 = v261 as u32;
    let mut v263: u32 = v262 & 255u32;
    let mut v264: u32 = v211 ^ 50u32;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 134u32;
    let mut v267: u32 = v264.wrapping_add(533003587u32);
    let mut v268: u32 = v267.wrapping_sub(v266);
    let mut v269: u32 = v257 ^ 1948778675u32;
    let mut v270: u32 = v268 ^ 533003587u32;
    let mut v271: u32 = v269 | v270;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 9198688u32;
    let mut v274: u32 = v271.wrapping_sub(v273);
    let mut v275: u32 = v274 << 8 as u64;
    let mut v276: u32 = v275.wrapping_add(3324915712u32);
    let mut v277: u32 = v276 ^ 3324915712u32;
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 4061409280u32;
    let mut v280: u32 = v277.wrapping_add(2030704764u32);
    let mut v281: u32 = v280.wrapping_sub(v279);
    let mut v282: u64 = v238 ^ (50 as u64);
    let mut v283: u64 = v282 << 1 as u64;
    let mut v284: u64 = v283 & (302 as u64);
    let mut v285: u64 = v282.wrapping_sub(v284);
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = v286.wrapping_add(194305943u32);
    let mut v288: u32 = v281 ^ 2030704764u32;
    let mut v289: u32 = v287 ^ 194305943u32;
    let mut v290: u32 = v288 | v289;
    let mut v291: u64 = v290 as u64;
    let mut v292: u64 = v8
        .wrapping_add(18446744073709546920 as u64);
    prefix_write_sized::<8>(ctx, v292, v291);
    let mut v294: u32 = v290 << 1 as u64;
    let mut v295: u64 = v294 as u64;
    prefix_write_sized::<4>(ctx, v107, v295);
    let mut v297: u32 = v263 ^ 50u32;
    let mut v298: u32 = v297 << 1 as u64;
    let mut v299: u32 = v298 & 240u32;
    let mut v300: u32 = v297.wrapping_add(657759608u32);
    let mut v301: u32 = v300.wrapping_sub(v299);
    let mut v302: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v303: u64 = prefix_read_sized::<8>(ctx, v302);
    let mut v304: u64 = v303
        .wrapping_add(5136 as u64);
    let mut v305: u64 = prefix_read_sized::<1>(ctx, v304);
    let mut v306: u32 = v305 as u32;
    let mut v307: u32 = v306 & 255u32;
    let mut v308: u32 = v307 ^ 50u32;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 504u32;
    let mut v311: u32 = v308.wrapping_sub(v310);
    let mut v312: u32 = v311 << 16 as u64;
    let mut v313: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v314: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v315: u64 = v314
        .wrapping_add(4916 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u32 = v316 as u32;
    let mut v318: u32 = v317 & 255u32;
    let mut v319: u64 = v8
        .wrapping_add(18446744073709551376 as u64);
    let mut v320: u64 = prefix_read_sized::<8>(ctx, v319);
    let mut v321: u64 = v320
        .wrapping_add(2056 as u64);
    let mut v322: u64 = prefix_read_sized::<1>(ctx, v321);
    let mut v323: u32 = v322 as u32;
    let mut v324: u32 = v323 & 255u32;
    let mut v325: u32 = v324 ^ 50u32;
    let mut v326: u32 = v325 << 1 as u64;
    let mut v327: u32 = v326 & 162u32;
    let mut v328: u32 = v325.wrapping_add(296043089u32);
    let mut v329: u32 = v328.wrapping_sub(v327);
    let mut v330: u64 = v219
        .wrapping_add(4036 as u64);
    let mut v331: u64 = prefix_read_sized::<1>(ctx, v330);
    let mut v332: u32 = v331 as u32;
    let mut v333: u32 = v332 & 255u32;
    let mut v334: u32 = v333 ^ 50u32;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 28u32;
    let mut v337: u32 = v334.wrapping_sub(v336);
    let mut v338: u32 = v337 << 16 as u64;
    let mut v339: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v340: u64 = prefix_read_sized::<8>(ctx, v339);
    let mut v341: u64 = v340
        .wrapping_add(5189 as u64);
    let mut v342: u64 = prefix_read_sized::<1>(ctx, v341);
    let mut v343: u32 = v342 as u32;
    let mut v344: u32 = v343 & 255u32;
    let mut v345: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v346: u64 = prefix_read_sized::<8>(ctx, v345);
    let mut v347: u64 = v346
        .wrapping_add(2921 as u64);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = v349 & 255u32;
    let mut v351: u32 = v344 ^ 50u32;
    let mut v352: u32 = v351 << 1 as u64;
    let mut v353: u32 = v352 & 506u32;
    let mut v354: u32 = v351.wrapping_sub(v353);
    let mut v355: u32 = v350 ^ 50u32;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 474u32;
    let mut v358: u32 = v355.wrapping_sub(v357);
    let mut v359: u32 = v358 << 8 as u64;
    let mut v360: u32 = v338.wrapping_add(3540910080u32);
    let mut v361: u32 = v360 ^ 3540910080u32;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 445775872u32;
    let mut v364: u32 = v361.wrapping_add(222894694u32);
    let mut v365: u32 = v364.wrapping_sub(v363);
    let mut v366: u32 = v359.wrapping_add(1385753856u32);
    let mut v367: u32 = v366 ^ 1385753856u32;
    let mut v368: u32 = v367 << 1 as u64;
    let mut v369: u32 = v368 & 659045376u32;
    let mut v370: u32 = v367.wrapping_add(1403264668u32);
    let mut v371: u32 = v370.wrapping_sub(v369);
    let mut v372: u64 = v340
        .wrapping_add(2443 as u64);
    let mut v373: u64 = prefix_read_sized::<1>(ctx, v372);
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = v374 & 255u32;
    let mut v376: u32 = v354 << 8 as u64;
    let mut v377: u32 = v365 ^ 222894694u32;
    let mut v378: u32 = v371 ^ 1403264668u32;
    let mut v379: u32 = v378 | v377;
    let mut v380: u32 = v379 << 1 as u64;
    let mut v381: u32 = v380 & 1570706488u32;
    let mut v382: u32 = v379.wrapping_add(1859095068u32);
    let mut v383: u32 = v382.wrapping_sub(v381);
    let mut v384: u32 = v318 ^ 50u32;
    let mut v385: u32 = v384 << 1 as u64;
    let mut v386: u32 = v385 & 442u32;
    let mut v387: u32 = v384.wrapping_add(1527746525u32);
    let mut v388: u32 = v387.wrapping_sub(v386);
    let mut v389: u32 = v383 ^ 1859095068u32;
    let mut v390: u32 = v388 ^ 1527746525u32;
    let mut v391: u32 = v389 | v390;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 4202972u32;
    let mut v394: u32 = v391.wrapping_sub(v393);
    let mut v395: u32 = v394 << 8 as u64;
    let mut v396: u32 = v312.wrapping_add(1627127808u32);
    let mut v397: u32 = v396 ^ 1627127808u32;
    let mut v398: u32 = v397 << 1 as u64;
    let mut v399: u32 = v398 & 2064777216u32;
    let mut v400: u32 = v397.wrapping_add(2106143503u32);
    let mut v401: u32 = v400.wrapping_sub(v399);
    let mut v402: u32 = v376.wrapping_add(381484288u32);
    let mut v403: u32 = v402 ^ 381484288u32;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 353689600u32;
    let mut v406: u32 = v403.wrapping_add(176845023u32);
    let mut v407: u32 = v406.wrapping_sub(v405);
    let mut v408: u32 = v401 ^ 2106143503u32;
    let mut v409: u32 = v407 ^ 176845023u32;
    let mut v410: u32 = v409 | v408;
    let mut v411: u32 = v410 << 1 as u64;
    let mut v412: u32 = v411 & 1112526760u32;
    let mut v413: u32 = v410.wrapping_add(556263380u32);
    let mut v414: u32 = v413.wrapping_sub(v412);
    let mut v415: u32 = v375 ^ 50u32;
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 122u32;
    let mut v418: u32 = v415.wrapping_add(2077026621u32);
    let mut v419: u32 = v418.wrapping_sub(v417);
    let mut v420: u32 = v414 ^ 556263380u32;
    let mut v421: u32 = v419 ^ 2077026621u32;
    let mut v422: u32 = v420 | v421;
    let mut v423: u32 = v422 << 1 as u64;
    let mut v424: u32 = v423 & 344882u32;
    let mut v425: u32 = v422.wrapping_sub(v424);
    let mut v426: u32 = v425 << 8 as u64;
    let mut v427: u32 = v395.wrapping_add(537980416u32);
    let mut v428: u32 = v427 ^ 537980416u32;
    let mut v429: u32 = v428 << 1 as u64;
    let mut v430: u32 = v429 & 1927770624u32;
    let mut v431: u32 = v428.wrapping_add(963885375u32);
    let mut v432: u32 = v431.wrapping_sub(v430);
    let mut v433: u32 = v426.wrapping_add(44144896u32);
    let mut v434: u32 = v433 ^ 44144896u32;
    let mut v435: u64 = v434 as u64;
    let mut v436: u32 = v434 & 1393440512u32;
    let mut v437: u64 = v436 as u64;
    let mut v438: u32 = v433 & 131584u32;
    let mut v439: u32 = v436 ^ v438;
    let mut v440: u32 = v434.wrapping_add(1393309051u32);
    let mut v441: u32 = v439 << 1 as u64;
    let mut v442: u32 = v440.wrapping_sub(v441);
    let mut v443: u32 = v442 ^ 1393309051u32;
    let mut v444: u32 = v301 ^ 657759608u32;
    let mut v445: u32 = v443 | v444;
    let mut v446: u64 = v445 as u64;
    let mut v447: u32 = v445 << 1 as u64;
    let mut v448: u64 = v447 as u64;
    let mut v449: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<4>(ctx, v449, v448);
    let mut v451: u32 = v432 ^ 963885375u32;
    let mut v452: u32 = v329 ^ 296043089u32;
    let mut v453: u32 = v451 | v452;
    let mut v454: u64 = v453 as u64;
    let mut v455: u64 = v8
        .wrapping_add(18446744073709546992 as u64);
    prefix_write_sized::<8>(ctx, v455, v454);
    let mut v457: u32 = v453 << 1 as u64;
    let mut v458: u64 = v457 as u64;
    let mut v459: u64 = v8
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<4>(ctx, v459, v458);
    let mut v461: u64 = v16 << 32 as u64;
    let mut v462: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v463: u64 = (v461 as i64 >> 30 as u64)
        as u64;
    let mut v464: u64 = v463.wrapping_add(v462);
    let mut v465: u64 = prefix_read_sized::<4>(ctx, v464);
    let mut v466: u64 = v465 << 32 as u64;
    let mut v467: u64 = (v466 as i64 >> 32 as u64)
        as u64;
    let mut v468: u64 = p1
        .wrapping_add(2967928 as u64);
    let mut v469: u64 = v467.wrapping_add(v468);
    let mut v470: u8 = ((v469 < v468) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v471: u64 = (18446744073706583687 as u64)
        .wrapping_sub(p1);
    let mut v472: u64 = v471 ^ v467;
    let mut v473: u64 = v469 ^ v468;
    let mut v474: u64 = v473 & v472;
    let mut v475: u8 = ((v469 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v476: u8 = v469 as u8;
    let mut v477: u8 = (v476 as u64 >> 4 as u64)
        as u8;
    let mut v478: u8 = v477 ^ v476;
    let mut v479: u8 = (v478 as u64 >> 2 as u64)
        as u8;
    let mut v480: u8 = v479 ^ v478;
    let mut v481: u8 = (v480 as u64 >> 1 as u64)
        as u8;
    let mut v482: u8 = v481 ^ v480;
    let mut v483: u64 = p1
        .wrapping_add(2969520 as u64);
    let mut v484: u64 = v8
        .wrapping_add(18446744073709550232 as u64);
    prefix_write_sized::<8>(ctx, v484, v235);
    let mut v486: u64 = v469.wrapping_sub(p1);
    *p0 = v462;
    *v0 = v235;
    *v2 = v467;
    *v4 = v469;
    *v5 = v435;
    *v6 = v437;
    *v7 = v8;
    *v9 = v10;
    *v11 = 2859588109 as u64;
    *v13 = 1040893991 as u64;
    *v15 = v483;
    *v17 = v235;
    *v19 = v454;
    *v20 = v446;
    *v22 = v27;
    *v23 = v446;
    let mut v503: u8 = v482 << 2 as u64;
    let mut v504: u8 = v503 & 4u8;
    let mut v505: u8 = v470;
    let mut v506: u8 = v504 | v505;
    let mut v507: u8 = v506 ^ 4u8;
    let mut v508: u64 = v507 as u64;
    let mut v509: u64 = (if v475 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v510: u64 = v469 >> 56 as u64;
    let mut v511: u64 = v510 & (128 as u64);
    let mut v512: u64 = v474 >> 52 as u64;
    let mut v513: u64 = v512 & (2048 as u64);
    let mut v514: u64 = v511 | v509;
    let mut v515: u64 = v514 | v513;
    let mut v516: u64 = v515 | v508;
    *v24 = v516;
    *v25 = 2245 as u64;
    return v486;
}
pub(crate) unsafe fn temari_spc_key_setup_2d4fb0(ctx: *mut super::prefix_context, 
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
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u32 = v13 as u32;
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v26.wrapping_add(3201494897u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v11.wrapping_mul(v28);
    let mut v30: u64 = v29 >> 44 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294961144u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v1.wrapping_add(v34);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37 & 255u32;
    let mut v39: u32 = v25.wrapping_mul(6419u32);
    let mut v40: u32 = v38 ^ 4226531023u32;
    let mut v41: u32 = v37 << 1 as u64;
    let mut v42: u32 = v41 & 506u32;
    let mut v43: u32 = v42 ^ 96u32;
    let mut v44: u32 = v43.wrapping_add(v40);
    let mut v45: u32 = v44.wrapping_mul(5621u32);
    let mut v46: u32 = v45.wrapping_add(2449746482u32);
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v11.wrapping_mul(v47);
    let mut v49: u64 = v48 >> 44 as u64;
    let mut v50: u32 = v39.wrapping_add(1506800345u32);
    let mut v51: u32 = v49 as u32;
    let mut v52: u32 = v51.wrapping_mul(4294961144u32);
    let mut v53: u64 = v50 as u64;
    let mut v54: u64 = v53
        .wrapping_mul(125400505 as u64);
    let mut v55: u64 = v54 >> 40 as u64;
    let mut v56: u32 = v55 as u32;
    let mut v57: u32 = v56.wrapping_mul(4294958528u32);
    let mut v58: u32 = v52.wrapping_add(v46);
    let mut v59: u64 = v58 as u64;
    let mut v60: u32 = v57.wrapping_add(v50);
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = v1.wrapping_add(v59);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v61 << 2 as u64;
    let mut v68: u64 = v67.wrapping_add(v66);
    prefix_write_sized::<4>(ctx, v68, 1307565876 as u64);
    let mut v70: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v71
        .wrapping_add(5163 as u64);
    let mut v73: u64 = prefix_read_sized::<1>(ctx, v72);
    let mut v74: u8 = v63 as u8;
    let mut v75: u64 = v63 & (1 as u64);
    let mut v76: u8 = ((v75 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v77: u32 = v73 as u32;
    let mut v78: u32 = v77 & 255u32;
    let mut v79: u32 = v78 ^ 50u32;
    let mut v80: u32 = (if v76 as i32 != 0 {
        0 as u64
    } else {
        v79 as u64
    }) as u32;
    let mut v81: u32 = v80 << 1 as u64;
    let mut v82: u32 = v81 & 104u32;
    let mut v83: u32 = v80.wrapping_sub(v82);
    let mut v84: u32 = v83.wrapping_add(1307565876u32);
    let mut v85: u64 = v84 as u64;
    prefix_write_sized::<4>(ctx, v68, v85);
    let mut v87: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v88: u64 = v87
        .wrapping_add(4632 as u64);
    let mut v89: u64 = prefix_read_sized::<1>(ctx, v88);
    let mut v90: u64 = v64 ^ (50 as u64);
    let mut v91: u8 = v90 as u8;
    let mut v92: u32 = v89 as u32;
    let mut v93: u32 = v84 ^ v92;
    let mut v94: u32 = v93 ^ 36u32;
    let mut v95: u8 = v91 & 2u8;
    let mut v96: u8 = ((v95 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v97: u32 = v84 ^ 22u32;
    let mut v98: u32 = if v96 as i32 != 0 { v97 } else { v94 };
    let mut v99: u32 = v98 & 255u32;
    let mut v100: u32 = v99 ^ 34u32;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 104u32;
    let mut v103: u32 = v100.wrapping_sub(v102);
    let mut v104: u32 = v103.wrapping_add(1307565876u32);
    let mut v105: u64 = v104 as u64;
    prefix_write_sized::<4>(ctx, v68, v105);
    let mut v107: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v108: u64 = v107
        .wrapping_add(4101 as u64);
    let mut v109: u64 = prefix_read_sized::<1>(ctx, v108);
    let mut v110: u32 = v109 as u32;
    let mut v111: u32 = v104 ^ v110;
    let mut v112: u32 = v111 ^ 36u32;
    let mut v113: u32 = v104 ^ 22u32;
    let mut v114: u8 = v74 & 4u8;
    let mut v115: u8 = ((v114 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v116: u32 = if v115 as i32 != 0 { v113 } else { v112 };
    let mut v117: u32 = v116 & 255u32;
    let mut v118: u32 = v117 ^ 34u32;
    let mut v119: u32 = v118 << 1 as u64;
    let mut v120: u32 = v119 & 104u32;
    let mut v121: u32 = v118.wrapping_sub(v120);
    let mut v122: u32 = v121.wrapping_add(1307565876u32);
    let mut v123: u64 = v122 as u64;
    prefix_write_sized::<4>(ctx, v68, v123);
    let mut v125: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v126: u64 = v125
        .wrapping_add(3570 as u64);
    let mut v127: u64 = prefix_read_sized::<1>(ctx, v126);
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = v122 ^ v128;
    let mut v130: u32 = v129 ^ 36u32;
    let mut v131: u32 = v122 ^ 22u32;
    let mut v132: u64 = v63 & (8 as u64);
    let mut v133: u8 = ((v132 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v134: u32 = if v133 as i32 != 0 { v131 } else { v130 };
    let mut v135: u32 = v134 & 255u32;
    let mut v136: u32 = v135 ^ 34u32;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 104u32;
    let mut v139: u32 = v136.wrapping_sub(v138);
    let mut v140: u32 = v139.wrapping_add(1307565876u32);
    let mut v141: u64 = v140 as u64;
    prefix_write_sized::<4>(ctx, v68, v141);
    let mut v143: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v144: u64 = v143
        .wrapping_add(3039 as u64);
    let mut v145: u64 = prefix_read_sized::<1>(ctx, v144);
    let mut v146: u32 = v145 as u32;
    let mut v147: u32 = v140 ^ v146;
    let mut v148: u32 = v147 ^ 36u32;
    let mut v149: u64 = v90 & (16 as u64);
    let mut v150: u8 = ((v149 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v151: u32 = v140 ^ 22u32;
    let mut v152: u32 = if v150 as i32 != 0 { v151 } else { v148 };
    let mut v153: u32 = v152 & 255u32;
    let mut v154: u32 = v153 ^ 34u32;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 104u32;
    let mut v157: u32 = v154.wrapping_sub(v156);
    let mut v158: u32 = v157.wrapping_add(1307565876u32);
    let mut v159: u64 = v158 as u64;
    prefix_write_sized::<4>(ctx, v68, v159);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v162: u64 = v161
        .wrapping_add(2508 as u64);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v158 ^ v164;
    let mut v166: u32 = v165 ^ 36u32;
    let mut v167: u32 = v158 ^ 22u32;
    let mut v168: u8 = v91 & 32u8;
    let mut v169: u8 = ((v168 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v170: u32 = if v169 as i32 != 0 { v167 } else { v166 };
    let mut v171: u32 = v170 & 255u32;
    let mut v172: u32 = v171 ^ 34u32;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 104u32;
    let mut v175: u32 = v172.wrapping_sub(v174);
    let mut v176: u32 = v175.wrapping_add(1307565876u32);
    let mut v177: u64 = v176 as u64;
    prefix_write_sized::<4>(ctx, v68, v177);
    let mut v179: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v180: u64 = v179
        .wrapping_add(1977 as u64);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u32 = v176 & 255u32;
    let mut v183: u32 = v182 ^ 22u32;
    let mut v184: u64 = v183 as u64;
    let mut v185: u32 = v181 as u32;
    let mut v186: u32 = v176 ^ v185;
    let mut v187: u64 = v63 & (64 as u64);
    let mut v188: u8 = ((v187 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v189: u32 = v186 & 255u32;
    let mut v190: u32 = v189 ^ 36u32;
    let mut v191: u32 = if v188 as i32 != 0 { v183 } else { v190 };
    let mut v192: u32 = v191 ^ 34u32;
    let mut v193: u32 = v192 << 1 as u64;
    let mut v194: u32 = v193 & 104u32;
    let mut v195: u32 = v192.wrapping_sub(v194);
    let mut v196: u32 = v195.wrapping_add(1307565876u32);
    let mut v197: u64 = v196 as u64;
    prefix_write_sized::<4>(ctx, v68, v197);
    let mut v199: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v200: u64 = v199
        .wrapping_add(1446 as u64);
    let mut v201: u64 = prefix_read_sized::<1>(ctx, v200);
    let mut v202: u64 = v13 & (4294967295 as u64);
    let mut v203: u8 = ((v202 == (1040894246 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v204: u64 = v13.wrapping_add(1 as u64);
    let mut v205: u8 = (((v74 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v206: u32 = v201 as u32;
    let mut v207: u32 = v196 ^ v206;
    let mut v208: u32 = v207 ^ 36u32;
    let mut v209: u32 = v196 ^ 22u32;
    let mut v210: u32 = if v205 as i32 != 0 { v208 } else { v209 };
    let mut v211: u32 = v210 & 255u32;
    let mut v212: u32 = v211 ^ 34u32;
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u32 = v213 & 104u32;
    let mut v215: u32 = v212.wrapping_add(1307565876u32);
    let mut v216: u32 = v215.wrapping_sub(v214);
    let mut v217: u64 = v216 as u64;
    let mut v218: u64 = v204 & (4294967295 as u64);
    let mut v219: u32 = v21 as u32;
    let mut v220: u64 = v21 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v68, v217);
    let mut v222: u64 = v203 as u64;
    let mut v223: u32 = (if v203 as i32 != 0 {
        7 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v224: u64 = v21.wrapping_add(v222);
    let mut v225: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v226: u64 = v224 << 32 as u64;
    let mut v227: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v228: u64 = (v226 as i64 >> 30 as u64)
        as u64;
    let mut v229: u64 = v228.wrapping_add(v227);
    let mut v230: u64 = prefix_read_sized::<4>(ctx, v229);
    let mut v231: u64 = v230 << 32 as u64;
    let mut v232: u64 = (v231 as i64 >> 32 as u64)
        as u64;
    let mut v233: u64 = v232.wrapping_add(v15);
    let mut v234: u32 = v223.wrapping_add(v219);
    let mut v235: u8 = ((v234 < v223) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v236: u32 = v219 ^ 4294967295u32;
    let mut v237: u32 = v234 & v236;
    let mut v238: u8 = ((v234 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v239: u8 = v234 as u8;
    let mut v240: u8 = (v239 as u64 >> 4 as u64)
        as u8;
    let mut v241: u8 = v240 ^ v239;
    let mut v242: u8 = (v241 as u64 >> 2 as u64)
        as u8;
    let mut v243: u8 = v242 ^ v241;
    let mut v244: u8 = (v243 as u64 >> 1 as u64)
        as u8;
    let mut v245: u8 = v244 ^ v243;
    let mut v246: u64 = v234 as u64;
    *p0 = v233;
    *v0 = v225;
    *v2 = v227;
    *v3 = v220;
    *v4 = v184;
    *v5 = v66;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v218;
    *v14 = v15;
    *v16 = v64;
    *v17 = v61;
    *v18 = v19;
    *v20 = v246;
    *v22 = v90;
    let mut v263: u8 = v245 << 2 as u64;
    let mut v264: u8 = v263 & 4u8;
    let mut v265: u8 = v235;
    let mut v266: u8 = v264 | v265;
    let mut v267: u8 = v266 ^ 4u8;
    let mut v268: u64 = v267 as u64;
    let mut v269: u64 = (if v238 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v270: u32 = (v234 as u64 >> 24 as u64)
        as u32;
    let mut v271: u32 = v270 & 128u32;
    let mut v272: u64 = v271 as u64;
    let mut v273: u32 = (v237 as u64 >> 20 as u64)
        as u32;
    let mut v274: u32 = v273 & 2048u32;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = v269 | v272;
    let mut v277: u64 = v276 | v275;
    let mut v278: u64 = v277 | v268;
    *v23 = v278;
    *v24 = 2245 as u64;
    let mut v281: u64 = v233.wrapping_sub(p1);
    return v281;
}
pub(crate) unsafe fn temari_spc_key_setup_2d5254(ctx: *mut super::prefix_context, 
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
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v7
        .wrapping_add(18446744073709549864 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v25: u64 = prefix_read_sized::<4>(ctx, v24);
    let mut v26: u64 = v23.wrapping_sub(v25);
    let mut v27: u64 = v26 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v22, v27);
    let mut v29: u64 = v18
        .wrapping_add(4294967292 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709549928 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v32.wrapping_sub(v34);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v36);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709542968 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v40 ^ (4256094143 as u64);
    prefix_write_sized::<8>(ctx, v38, v41);
    let mut v43: u64 = v7
        .wrapping_add(18446744073709550616 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v43, v48);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709550328 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v55);
    let mut v57: u64 = v7
        .wrapping_add(18446744073709550816 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v58.wrapping_sub(v60);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v57, v62);
    let mut v64: u64 = v7
        .wrapping_add(18446744073709549888 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65.wrapping_sub(v67);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v69);
    let mut v71: u64 = v7
        .wrapping_add(18446744073709546832 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v7
        .wrapping_add(18446744073709547000 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v7
        .wrapping_add(18446744073709546904 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709551216 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v86.wrapping_sub(v88);
    let mut v90: u64 = v89 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v85, v90);
    let mut v92: u64 = v7
        .wrapping_add(18446744073709546984 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v7
        .wrapping_add(18446744073709551240 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v93.wrapping_sub(v95);
    let mut v97: u64 = v96 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v92, v97);
    let mut v99: u64 = v7
        .wrapping_add(18446744073709546936 as u64);
    let mut v100: u64 = prefix_read_sized::<8>(ctx, v99);
    let mut v101: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v100.wrapping_sub(v102);
    let mut v104: u64 = v103 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v99, v104);
    let mut v106: u64 = v7
        .wrapping_add(18446744073709550648 as u64);
    let mut v107: u64 = prefix_read_sized::<8>(ctx, v106);
    let mut v108: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v109: u64 = prefix_read_sized::<4>(ctx, v108);
    let mut v110: u64 = v107.wrapping_sub(v109);
    let mut v111: u64 = v110 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v106, v111);
    let mut v113: u64 = v7
        .wrapping_add(18446744073709546920 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u64 = v114
        .wrapping_add(1018307038 as u64);
    let mut v116: u64 = v115 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v113, v116);
    let mut v118: u64 = v16
        .wrapping_add(788820975 as u64);
    let mut v119: u64 = v118 & (4294967295 as u64);
    let mut v120: u64 = v7
        .wrapping_add(18446744073709540880 as u64);
    prefix_write_sized::<8>(ctx, v120, v119);
    let mut v122: u64 = v7
        .wrapping_add(18446744073709546992 as u64);
    let mut v123: u64 = prefix_read_sized::<8>(ctx, v122);
    let mut v124: u64 = v123
        .wrapping_add(1142613313 as u64);
    let mut v125: u64 = v124 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v122, v125);
    let mut v127: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v128: u64 = prefix_read_sized::<4>(ctx, v127);
    let mut v129: u64 = v128 & (2036614076 as u64);
    prefix_write_sized::<4>(ctx, v127, v129);
    let mut v131: u64 = v7
        .wrapping_add(18446744073709551264 as u64);
    let mut v132: u64 = prefix_read_sized::<4>(ctx, v131);
    let mut v133: u64 = v132 & (1577641950 as u64);
    prefix_write_sized::<4>(ctx, v131, v133);
    let mut v135: u64 = v7
        .wrapping_add(18446744073709551336 as u64);
    let mut v136: u64 = prefix_read_sized::<4>(ctx, v135);
    let mut v137: u64 = v136 & (2285226626 as u64);
    prefix_write_sized::<4>(ctx, v135, v137);
    let mut v139: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v140: u64 = prefix_read_sized::<8>(ctx, v139);
    let mut v141: u64 = v140
        .wrapping_add(4658 as u64);
    let mut v142: u64 = prefix_read_sized::<1>(ctx, v141);
    let mut v143: u32 = v142 as u32;
    let mut v144: u32 = v143 & 255u32;
    let mut v145: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v146: u64 = prefix_read_sized::<8>(ctx, v145);
    let mut v147: u64 = v146
        .wrapping_add(4529 as u64);
    let mut v148: u64 = prefix_read_sized::<1>(ctx, v147);
    let mut v149: u64 = v148 & (255 as u64);
    prefix_write_sized::<8>(ctx, v94, v149);
    let mut v151: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v152: u64 = prefix_read_sized::<8>(ctx, v151);
    let mut v153: u64 = v152
        .wrapping_add(84 as u64);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v153);
    let mut v155: u64 = v154 & (255 as u64);
    prefix_write_sized::<4>(ctx, v87, v155);
    let mut v157: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v158: u64 = prefix_read_sized::<8>(ctx, v157);
    let mut v159: u64 = v158
        .wrapping_add(5265 as u64);
    let mut v160: u64 = prefix_read_sized::<1>(ctx, v159);
    let mut v161: u32 = v160 as u32;
    let mut v162: u32 = v161 & 255u32;
    let mut v163: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u64 = v164
        .wrapping_add(1161 as u64);
    let mut v166: u64 = prefix_read_sized::<1>(ctx, v165);
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = v167 & 255u32;
    let mut v169: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v170: u64 = prefix_read_sized::<8>(ctx, v169);
    let mut v171: u64 = v170
        .wrapping_add(2701 as u64);
    let mut v172: u64 = prefix_read_sized::<1>(ctx, v171);
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173 & 255u32;
    let mut v175: u64 = v7
        .wrapping_add(18446744073709551368 as u64);
    let mut v176: u64 = prefix_read_sized::<8>(ctx, v175);
    let mut v177: u64 = v176
        .wrapping_add(3429 as u64);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v177);
    let mut v179: u32 = v178 as u32;
    let mut v180: u32 = v179 & 255u32;
    let mut v181: u64 = v1
        .wrapping_add(888 as u64);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 & 255u32;
    prefix_write_sized::<8>(ctx, v101, v1);
    let mut v186: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v187: u64 = prefix_read_sized::<8>(ctx, v186);
    let mut v188: u64 = v187
        .wrapping_add(4931 as u64);
    let mut v189: u64 = prefix_read_sized::<1>(ctx, v188);
    let mut v190: u64 = v189 & (255 as u64);
    let mut v191: u64 = v190 ^ (50 as u64);
    let mut v192: u64 = v191 << 1 as u64;
    let mut v193: u64 = v192 & (42 as u64);
    let mut v194: u64 = v191.wrapping_sub(v193);
    let mut v195: u32 = v184 ^ 50u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 134u32;
    let mut v198: u32 = v195.wrapping_sub(v197);
    let mut v199: u32 = v198 << 8 as u64;
    let mut v200: u32 = v180 ^ 50u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 252u32;
    let mut v203: u32 = v200.wrapping_add(681164670u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u32 = v194 as u32;
    let mut v206: u32 = v205.wrapping_add(1972930837u32);
    let mut v207: u32 = v206 << 16 as u64;
    let mut v208: u32 = v207 ^ 2299854848u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 1646526464u32;
    let mut v211: u32 = v208.wrapping_add(823291734u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v199.wrapping_add(2065646336u32);
    let mut v214: u32 = v213 ^ 2065646336u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 1220572160u32;
    let mut v217: u32 = v214.wrapping_add(610286146u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u64 = v140
        .wrapping_add(3209 as u64);
    let mut v220: u64 = prefix_read_sized::<1>(ctx, v219);
    let mut v221: u32 = v220 as u32;
    let mut v222: u32 = v221 & 255u32;
    let mut v223: u32 = v212 ^ 823291734u32;
    let mut v224: u32 = v218 ^ 610286146u32;
    let mut v225: u32 = v223 | v224;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 1464325174u32;
    let mut v228: u32 = v225.wrapping_add(732162587u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u64 = v231
        .wrapping_add(5462 as u64);
    let mut v233: u64 = prefix_read_sized::<1>(ctx, v232);
    let mut v234: u64 = v233 & (255 as u64);
    let mut v235: u32 = v229 ^ 732162587u32;
    let mut v236: u32 = v204 ^ 681164670u32;
    let mut v237: u32 = v235 | v236;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 16393874u32;
    let mut v240: u32 = v237.wrapping_sub(v239);
    let mut v241: u32 = v240 << 8 as u64;
    let mut v242: u32 = v241.wrapping_add(2098415872u32);
    let mut v243: u32 = v242 ^ 2098415872u32;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 4000109056u32;
    let mut v246: u32 = v243.wrapping_add(2000054743u32);
    let mut v247: u32 = v246.wrapping_sub(v245);
    let mut v248: u64 = v234 ^ (50 as u64);
    let mut v249: u64 = v248 << 1 as u64;
    let mut v250: u64 = v249 & (362 as u64);
    let mut v251: u64 = v248.wrapping_sub(v250);
    let mut v252: u32 = v251 as u32;
    let mut v253: u32 = v252.wrapping_add(959675317u32);
    let mut v254: u32 = v222 ^ 50u32;
    let mut v255: u32 = v254 << 1 as u64;
    let mut v256: u32 = v255 & 134u32;
    let mut v257: u32 = v254.wrapping_sub(v256);
    let mut v258: u32 = v174 ^ 50u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 156u32;
    let mut v261: u32 = v258.wrapping_sub(v260);
    let mut v262: u32 = v168 ^ 50u32;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 304u32;
    let mut v265: u32 = v262.wrapping_add(28562840u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u64 = v170
        .wrapping_add(4514 as u64);
    let mut v268: u64 = prefix_read_sized::<1>(ctx, v267);
    let mut v269: u64 = v268 & (255 as u64);
    let mut v270: u32 = v257 << 8 as u64;
    let mut v271: u32 = v261 << 16 as u64;
    let mut v272: u32 = v247 ^ 2000054743u32;
    let mut v273: u32 = v266 ^ 28562840u32;
    let mut v274: u32 = v272 | v273;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = v7
        .wrapping_add(18446744073709550064 as u64);
    prefix_write_sized::<8>(ctx, v276, v275);
    let mut v278: u32 = v271.wrapping_add(3360555008u32);
    let mut v279: u32 = v278 ^ 3360555008u32;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 406716416u32;
    let mut v282: u32 = v279.wrapping_add(203373449u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    let mut v284: u32 = v270.wrapping_add(594625280u32);
    let mut v285: u32 = v284 ^ 594625280u32;
    let mut v286: u32 = v285 << 1 as u64;
    let mut v287: u32 = v286 & 981814784u32;
    let mut v288: u32 = v285.wrapping_add(1564649337u32);
    let mut v289: u32 = v288.wrapping_sub(v287);
    let mut v290: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291
        .wrapping_add(152 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u32 = v293 as u32;
    let mut v295: u32 = v294 & 255u32;
    let mut v296: u32 = v283 ^ 203373449u32;
    let mut v297: u32 = v289 ^ 1564649337u32;
    let mut v298: u32 = v297 | v296;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 4162319056u32;
    let mut v301: u32 = v298.wrapping_add(2081159528u32);
    let mut v302: u32 = v301.wrapping_sub(v300);
    let mut v303: u64 = prefix_read_sized::<8>(ctx, v186);
    let mut v304: u64 = v303
        .wrapping_add(5045 as u64);
    let mut v305: u64 = prefix_read_sized::<1>(ctx, v304);
    let mut v306: u32 = v305 as u32;
    let mut v307: u32 = v306 & 255u32;
    let mut v308: u32 = v302 ^ 2081159528u32;
    let mut v309: u32 = v253 ^ 959675317u32;
    let mut v310: u32 = v308 | v309;
    let mut v311: u32 = v310 << 1 as u64;
    let mut v312: u32 = v311 & 2698590u32;
    let mut v313: u32 = v310.wrapping_sub(v312);
    let mut v314: u32 = v313 << 8 as u64;
    let mut v315: u32 = v307 ^ 50u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316 & 286u32;
    let mut v318: u32 = v315.wrapping_sub(v317);
    let mut v319: u32 = v318 << 16 as u64;
    let mut v320: u32 = v314.wrapping_add(345419520u32);
    let mut v321: u32 = v320 ^ 345419520u32;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 1930996224u32;
    let mut v324: u32 = v321.wrapping_add(965498144u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u32 = v295 ^ 50u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 326u32;
    let mut v329: u32 = v326.wrapping_sub(v328);
    let mut v330: u32 = v329 << 8 as u64;
    let mut v331: u32 = v319.wrapping_add(1720647680u32);
    let mut v332: u32 = v331 ^ 1720647680u32;
    let mut v333: u32 = v332 << 1 as u64;
    let mut v334: u32 = v333 & 1489108992u32;
    let mut v335: u32 = v332.wrapping_add(1818336724u32);
    let mut v336: u32 = v335.wrapping_sub(v334);
    let mut v337: u32 = v330.wrapping_add(1043243776u32);
    let mut v338: u32 = v337 ^ 1043243776u32;
    let mut v339: u32 = v338 << 1 as u64;
    let mut v340: u32 = v339 & 567747072u32;
    let mut v341: u32 = v338.wrapping_add(1357615591u32);
    let mut v342: u32 = v341.wrapping_sub(v340);
    let mut v343: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v344: u64 = prefix_read_sized::<8>(ctx, v343);
    let mut v345: u64 = v344
        .wrapping_add(2534 as u64);
    let mut v346: u64 = prefix_read_sized::<1>(ctx, v345);
    let mut v347: u32 = v346 as u32;
    let mut v348: u32 = v347 & 255u32;
    let mut v349: u32 = v336 ^ 1818336724u32;
    let mut v350: u32 = v342 ^ 1357615591u32;
    let mut v351: u32 = v349 | v350;
    let mut v352: u32 = v351 << 1 as u64;
    let mut v353: u32 = v352 & 1385917310u32;
    let mut v354: u32 = v351.wrapping_add(1766700479u32);
    let mut v355: u32 = v354.wrapping_sub(v353);
    let mut v356: u32 = v348 ^ 50u32;
    let mut v357: u32 = v347 << 1 as u64;
    let mut v358: u32 = v357 & 152u32;
    let mut v359: u32 = v356.wrapping_sub(v358);
    let mut v360: u32 = v359.wrapping_add(636310348u32);
    let mut v361: u64 = v170
        .wrapping_add(3869 as u64);
    let mut v362: u64 = prefix_read_sized::<1>(ctx, v361);
    let mut v363: u64 = v362 & (255 as u64);
    let mut v364: u32 = v355 ^ 1766700479u32;
    let mut v365: u32 = v360 ^ 636310348u32;
    let mut v366: u32 = v364 | v365;
    let mut v367: u32 = v366 << 1 as u64;
    let mut v368: u32 = v367 & 6598528u32;
    let mut v369: u32 = v366.wrapping_sub(v368);
    let mut v370: u32 = v369 << 8 as u64;
    let mut v371: u32 = v370.wrapping_add(2992095232u32);
    let mut v372: u32 = v371 ^ 2992095232u32;
    let mut v373: u32 = v372 << 1 as u64;
    let mut v374: u32 = v373 & 3364224512u32;
    let mut v375: u32 = v372.wrapping_add(1682112493u32);
    let mut v376: u32 = v375.wrapping_sub(v374);
    let mut v377: u64 = v363 ^ (50 as u64);
    let mut v378: u64 = v377 << 1 as u64;
    let mut v379: u64 = v378 & (380 as u64);
    let mut v380: u64 = v377.wrapping_sub(v379);
    let mut v381: u32 = v380 as u32;
    let mut v382: u32 = v381.wrapping_add(1225508030u32);
    let mut v383: u64 = v344
        .wrapping_add(3763 as u64);
    let mut v384: u64 = prefix_read_sized::<1>(ctx, v383);
    let mut v385: u32 = v384 as u32;
    let mut v386: u32 = v385 & 255u32;
    let mut v387: u32 = v376 ^ 1682112493u32;
    let mut v388: u32 = v382 ^ 1225508030u32;
    let mut v389: u32 = v387 | v388;
    let mut v390: u64 = v389 as u64;
    let mut v391: u32 = v386 ^ 50u32;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 182u32;
    let mut v394: u32 = v391.wrapping_sub(v393);
    let mut v395: u32 = v394 << 16 as u64;
    let mut v396: u32 = v395.wrapping_add(4217044992u32);
    let mut v397: u32 = v396 ^ 4217044992u32;
    let mut v398: u32 = v397 << 1 as u64;
    let mut v399: u32 = v398 & 713687040u32;
    let mut v400: u32 = v397.wrapping_add(1430624697u32);
    let mut v401: u32 = v400.wrapping_sub(v399);
    let mut v402: u32 = v206 << 8 as u64;
    let mut v403: u32 = v402 ^ 2559120640u32;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 2077941760u32;
    let mut v406: u32 = v403.wrapping_add(2112712954u32);
    let mut v407: u32 = v406.wrapping_sub(v405);
    let mut v408: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v409: u64 = prefix_read_sized::<8>(ctx, v408);
    let mut v410: u64 = v409
        .wrapping_add(4271 as u64);
    let mut v411: u64 = prefix_read_sized::<1>(ctx, v410);
    let mut v412: u32 = v411 as u32;
    let mut v413: u32 = v412 & 255u32;
    let mut v414: u32 = v401 ^ 1430624697u32;
    let mut v415: u32 = v407 ^ 2112712954u32;
    let mut v416: u32 = v414 | v415;
    let mut v417: u32 = v416 << 1 as u64;
    let mut v418: u32 = v417 & 953559268u32;
    let mut v419: u32 = v416.wrapping_add(1550521458u32);
    let mut v420: u32 = v419.wrapping_sub(v418);
    let mut v421: u32 = v413 ^ 50u32;
    let mut v422: u32 = v421 << 1 as u64;
    let mut v423: u32 = v422 & 112u32;
    let mut v424: u32 = v421.wrapping_add(346971704u32);
    let mut v425: u32 = v424.wrapping_sub(v423);
    let mut v426: u32 = v420 ^ 1550521458u32;
    let mut v427: u32 = v425 ^ 346971704u32;
    let mut v428: u64 = v427 as u64;
    prefix_write_sized::<4>(ctx, v80, v428);
    let mut v430: u32 = v426 | v427;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 839822u32;
    let mut v433: u32 = v430.wrapping_sub(v432);
    let mut v434: u32 = v433 << 8 as u64;
    let mut v435: u32 = v434.wrapping_add(2254980864u32);
    let mut v436: u32 = v435 ^ 2254980864u32;
    let mut v437: u32 = v436 << 1 as u64;
    let mut v438: u32 = v437 & 570225152u32;
    let mut v439: u32 = v436.wrapping_add(285112614u32);
    let mut v440: u32 = v439.wrapping_sub(v438);
    let mut v441: u64 = v269 ^ (50 as u64);
    let mut v442: u64 = v441 << 1 as u64;
    let mut v443: u64 = v442 & (20 as u64);
    let mut v444: u64 = v441.wrapping_sub(v443);
    let mut v445: u32 = v444 as u32;
    let mut v446: u32 = v445.wrapping_add(741411594u32);
    let mut v447: u64 = prefix_read_sized::<8>(ctx, v186);
    let mut v448: u64 = v447
        .wrapping_add(1730 as u64);
    let mut v449: u64 = prefix_read_sized::<1>(ctx, v448);
    let mut v450: u32 = v449 as u32;
    let mut v451: u32 = v450 & 255u32;
    let mut v452: u32 = v440 ^ 285112614u32;
    let mut v453: u32 = v446 ^ 741411594u32;
    let mut v454: u32 = v452 | v453;
    let mut v455: u64 = v454 as u64;
    let mut v456: u32 = v451 ^ 50u32;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 314u32;
    let mut v459: u32 = v456.wrapping_sub(v458);
    let mut v460: u32 = v459 << 16 as u64;
    let mut v461: u32 = v162 ^ 50u32;
    let mut v462: u32 = v461 << 1 as u64;
    let mut v463: u32 = v462 & 84u32;
    let mut v464: u32 = v461.wrapping_sub(v463);
    let mut v465: u32 = v464 << 8 as u64;
    let mut v466: u32 = v460.wrapping_add(3130851328u32);
    let mut v467: u32 = v466 ^ 3130851328u32;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 2124546048u32;
    let mut v470: u32 = v467.wrapping_add(1062286330u32);
    let mut v471: u32 = v470.wrapping_sub(v469);
    let mut v472: u32 = v465.wrapping_add(1669540352u32);
    let mut v473: u32 = v472 ^ 1669540352u32;
    let mut v474: u32 = v473 << 1 as u64;
    let mut v475: u32 = v474 & 439581696u32;
    let mut v476: u32 = v473.wrapping_add(219790891u32);
    let mut v477: u32 = v476.wrapping_sub(v475);
    let mut v478: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v479: u64 = prefix_read_sized::<8>(ctx, v478);
    let mut v480: u64 = v479
        .wrapping_add(5318 as u64);
    let mut v481: u64 = prefix_read_sized::<1>(ctx, v480);
    let mut v482: u64 = v481 & (255 as u64);
    let mut v483: u32 = v471 ^ 1062286330u32;
    let mut v484: u32 = v477 ^ 219790891u32;
    let mut v485: u32 = v483 | v484;
    let mut v486: u32 = v485 << 1 as u64;
    let mut v487: u32 = v486 & 2856154270u32;
    let mut v488: u32 = v485.wrapping_add(1428077135u32);
    let mut v489: u32 = v488.wrapping_sub(v487);
    let mut v490: u64 = v482 ^ (50 as u64);
    let mut v491: u64 = v490 << 1 as u64;
    let mut v492: u64 = v491 & (114 as u64);
    let mut v493: u64 = v490.wrapping_sub(v492);
    let mut v494: u32 = v493 as u32;
    let mut v495: u32 = v494.wrapping_add(1553156921u32);
    let mut v496: u64 = v170
        .wrapping_add(5993 as u64);
    let mut v497: u64 = prefix_read_sized::<1>(ctx, v496);
    let mut v498: u32 = v497 as u32;
    let mut v499: u32 = v498 & 255u32;
    let mut v500: u32 = v325 ^ 965498144u32;
    let mut v501: u32 = v495 ^ 1553156921u32;
    let mut v502: u32 = v500 | v501;
    let mut v503: u64 = v502 as u64;
    let mut v504: u32 = v499 ^ 50u32;
    let mut v505: u32 = v499 << 1 as u64;
    let mut v506: u32 = v505 & 394u32;
    let mut v507: u32 = v504.wrapping_add(1466475717u32);
    let mut v508: u32 = v507.wrapping_sub(v506);
    let mut v509: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v510: u64 = prefix_read_sized::<8>(ctx, v509);
    let mut v511: u64 = v510
        .wrapping_add(5333 as u64);
    let mut v512: u64 = prefix_read_sized::<1>(ctx, v511);
    let mut v513: u64 = v512 & (255 as u64);
    let mut v514: u32 = v489 ^ 1428077135u32;
    let mut v515: u32 = v508 ^ 1466475717u32;
    let mut v516: u32 = v514 | v515;
    let mut v517: u32 = v516 << 1 as u64;
    let mut v518: u32 = v517 & 5845180u32;
    let mut v519: u32 = v516.wrapping_sub(v518);
    let mut v520: u32 = v519 << 8 as u64;
    let mut v521: u32 = v520.wrapping_add(748183040u32);
    let mut v522: u32 = v521 ^ 748183040u32;
    let mut v523: u32 = v522 << 1 as u64;
    let mut v524: u32 = v523 & 2508875776u32;
    let mut v525: u32 = v522.wrapping_add(1254437906u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u64 = v513 ^ (50 as u64);
    let mut v528: u64 = v527 << 1 as u64;
    let mut v529: u64 = v528 & (482 as u64);
    let mut v530: u64 = v527.wrapping_sub(v529);
    let mut v531: u32 = v530 as u32;
    let mut v532: u32 = v531.wrapping_add(380233457u32);
    let mut v533: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v534: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v535: u32 = v534 as u32;
    let mut v536: u32 = v535 ^ 50u32;
    let mut v537: u32 = v536 << 1 as u64;
    let mut v538: u32 = v537 & 4294967212u32;
    let mut v539: u32 = v536.wrapping_add(555741654u32);
    let mut v540: u32 = v539.wrapping_sub(v538);
    let mut v541: u32 = v144 ^ 50u32;
    let mut v542: u32 = v541 << 1 as u64;
    let mut v543: u32 = v542 & 494u32;
    let mut v544: u32 = v541.wrapping_sub(v543);
    let mut v545: u32 = v544 << 8 as u64;
    let mut v546: u32 = v533 as u32;
    let mut v547: u32 = v546 ^ 50u32;
    let mut v548: u32 = v547 << 16 as u64;
    let mut v549: u32 = v547 << 17 as u64;
    let mut v550: u32 = v549 & 27262976u32;
    let mut v551: u32 = v545.wrapping_add(3440834304u32);
    let mut v552: u32 = v551 ^ 3440834304u32;
    let mut v553: u32 = v552 << 1 as u64;
    let mut v554: u32 = v553 & 579100672u32;
    let mut v555: u32 = v552.wrapping_add(289550462u32);
    let mut v556: u32 = v555.wrapping_sub(v554);
    let mut v557: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v558: u64 = v557
        .wrapping_add(5758 as u64);
    let mut v559: u64 = prefix_read_sized::<1>(ctx, v558);
    let mut v560: u32 = v559 as u32;
    let mut v561: u32 = v560 & 255u32;
    let mut v562: u32 = v548.wrapping_add(1355839797u32);
    let mut v563: u32 = v562.wrapping_sub(v550);
    let mut v564: u32 = v563 ^ 1355839797u32;
    let mut v565: u32 = v556 ^ 289550462u32;
    let mut v566: u32 = v564 | v565;
    let mut v567: u32 = v566 << 1 as u64;
    let mut v568: u32 = v567 & 4182569094u32;
    let mut v569: u32 = v566.wrapping_add(2091284547u32);
    let mut v570: u32 = v569.wrapping_sub(v568);
    let mut v571: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v572: u64 = v571
        .wrapping_add(3854 as u64);
    let mut v573: u64 = prefix_read_sized::<1>(ctx, v572);
    let mut v574: u32 = v573 as u32;
    let mut v575: u32 = v574 & 255u32;
    let mut v576: u32 = v570 ^ 2091284547u32;
    let mut v577: u32 = v540 ^ 555741654u32;
    let mut v578: u32 = v576 | v577;
    let mut v579: u32 = v578 << 1 as u64;
    let mut v580: u32 = v579 & 5253336u32;
    let mut v581: u32 = v578.wrapping_sub(v580);
    let mut v582: u32 = v581 << 8 as u64;
    let mut v583: u32 = v582.wrapping_add(2819910656u32);
    let mut v584: u32 = v583 ^ 2819910656u32;
    let mut v585: u32 = v584 << 1 as u64;
    let mut v586: u32 = v585 & 75106816u32;
    let mut v587: u32 = v584.wrapping_add(37553610u32);
    let mut v588: u32 = v587.wrapping_sub(v586);
    let mut v589: u64 = v479
        .wrapping_add(3452 as u64);
    let mut v590: u64 = prefix_read_sized::<1>(ctx, v589);
    let mut v591: u32 = v590 as u32;
    let mut v592: u32 = v591 & 255u32;
    let mut v593: u32 = v526 ^ 1254437906u32;
    let mut v594: u32 = v532 ^ 380233457u32;
    let mut v595: u32 = v593 | v594;
    let mut v596: u64 = v595 as u64;
    let mut v597: u32 = v588 ^ 37553610u32;
    let mut v598: u32 = v597 | v594;
    let mut v599: u32 = v592 ^ 50u32;
    let mut v600: u32 = v599 << 1 as u64;
    let mut v601: u32 = v600 & 412u32;
    let mut v602: u32 = v599.wrapping_sub(v601);
    let mut v603: u32 = v602 << 16 as u64;
    let mut v604: u32 = v575 ^ 50u32;
    let mut v605: u32 = v604 << 1 as u64;
    let mut v606: u32 = v605 & 62u32;
    let mut v607: u32 = v604.wrapping_sub(v606);
    let mut v608: u32 = v607 << 8 as u64;
    let mut v609: u32 = v603.wrapping_add(3989700608u32);
    let mut v610: u32 = v609 ^ 3989700608u32;
    let mut v611: u32 = v610 << 1 as u64;
    let mut v612: u32 = v611 & 1331822592u32;
    let mut v613: u32 = v610.wrapping_add(1739685193u32);
    let mut v614: u32 = v613.wrapping_sub(v612);
    let mut v615: u32 = v608.wrapping_add(1124802304u32);
    let mut v616: u32 = v615 ^ 1124802304u32;
    let mut v617: u32 = v616 << 1 as u64;
    let mut v618: u32 = v617 & 2124220416u32;
    let mut v619: u32 = v616.wrapping_add(1062110432u32);
    let mut v620: u32 = v619.wrapping_sub(v618);
    let mut v621: u64 = prefix_read_sized::<8>(ctx, v276);
    let mut v622: u64 = v621 << 1 as u64;
    let mut v623: u64 = v622 & (4294967294 as u64);
    let mut v624: u64 = v7
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<4>(ctx, v624, v623);
    let mut v626: u32 = v614 ^ 1739685193u32;
    let mut v627: u32 = v620 ^ 1062110432u32;
    let mut v628: u32 = v626 | v627;
    let mut v629: u32 = v628 << 1 as u64;
    let mut v630: u32 = v629 & 591357050u32;
    let mut v631: u32 = v628.wrapping_add(295678525u32);
    let mut v632: u32 = v631.wrapping_sub(v630);
    let mut v633: u32 = v561 ^ 50u32;
    let mut v634: u32 = v561 << 1 as u64;
    let mut v635: u32 = v634 & 408u32;
    let mut v636: u32 = v633.wrapping_add(2063314124u32);
    let mut v637: u32 = v636.wrapping_sub(v635);
    let mut v638: u64 = v7
        .wrapping_add(18446744073709547056 as u64);
    prefix_write_sized::<8>(ctx, v638, v390);
    let mut v640: u32 = v389 << 1 as u64;
    let mut v641: u64 = v640 as u64;
    let mut v642: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<4>(ctx, v642, v641);
    let mut v644: u32 = v632 ^ 295678525u32;
    let mut v645: u32 = v637 ^ 2063314124u32;
    let mut v646: u32 = v644 | v645;
    let mut v647: u32 = v646 << 1 as u64;
    let mut v648: u32 = v647 & 2497316u32;
    let mut v649: u32 = v646.wrapping_sub(v648);
    let mut v650: u32 = v649 << 8 as u64;
    let mut v651: u32 = v650.wrapping_add(2467140096u32);
    let mut v652: u32 = v651 ^ 2467140096u32;
    let mut v653: u32 = v652 << 1 as u64;
    let mut v654: u32 = v653 & 1664315904u32;
    let mut v655: u32 = v652.wrapping_add(832158060u32);
    let mut v656: u32 = v655.wrapping_sub(v654);
    let mut v657: u32 = v454 << 1 as u64;
    let mut v658: u64 = v657 as u64;
    let mut v659: u64 = v7
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<4>(ctx, v659, v658);
    let mut v661: u32 = v656 ^ 832158060u32;
    let mut v662: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v663: u32 = v662 as u32;
    let mut v664: u32 = v661 | v663;
    let mut v665: u64 = v664 as u64;
    let mut v666: u64 = v18 << 32 as u64;
    let mut v667: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v668: u64 = (v666 as i64 >> 30 as u64)
        as u64;
    let mut v669: u64 = v668.wrapping_add(v667);
    let mut v670: u64 = prefix_read_sized::<4>(ctx, v669);
    let mut v671: u64 = v670 << 32 as u64;
    let mut v672: u64 = (v671 as i64 >> 32 as u64)
        as u64;
    let mut v673: u64 = p1
        .wrapping_add(2970196 as u64);
    let mut v674: u64 = v673.wrapping_add(v672);
    let mut v675: u32 = v598 << 1 as u64;
    let mut v676: u64 = v675 as u64;
    let mut v677: u32 = v598.wrapping_add(1511261127u32);
    let mut v678: u8 = ((v598 > 2783706168 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v679: u32 = v598 ^ 4294967295u32;
    let mut v680: u32 = v677 & v679;
    let mut v681: u8 = ((v677 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v682: u8 = v677 as u8;
    let mut v683: u8 = (v682 as u64 >> 4 as u64)
        as u8;
    let mut v684: u8 = v683 ^ v682;
    let mut v685: u8 = (v684 as u64 >> 2 as u64)
        as u8;
    let mut v686: u8 = v685 ^ v684;
    let mut v687: u8 = (v686 as u64 >> 1 as u64)
        as u8;
    let mut v688: u8 = v687 ^ v686;
    let mut v689: u64 = v677 as u64;
    let mut v690: u64 = v7
        .wrapping_add(18446744073709550224 as u64);
    prefix_write_sized::<8>(ctx, v690, v689);
    let mut v692: u32 = v502 << 1 as u64;
    let mut v693: u64 = v692 as u64;
    let mut v694: u64 = v7
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<4>(ctx, v694, v693);
    let mut v696: u32 = v595 << 1 as u64;
    let mut v697: u64 = v696 as u64;
    let mut v698: u64 = v7
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<4>(ctx, v698, v697);
    let mut v700: u32 = v664 << 1 as u64;
    let mut v701: u64 = v700 as u64;
    let mut v702: u64 = v7
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<4>(ctx, v702, v701);
    let mut v704: u64 = p1
        .wrapping_add(2972608 as u64);
    let mut v705: u64 = v674.wrapping_sub(p1);
    *p0 = v701;
    *v0 = v674;
    *v2 = 1581351183 as u64;
    *v3 = v641;
    *v4 = v623;
    *v5 = v30;
    *v6 = v7;
    *v8 = v9;
    *v10 = v676;
    *v11 = 2859588109 as u64;
    *v12 = v704;
    *v13 = v667;
    *v14 = v596;
    *v15 = v455;
    *v17 = v503;
    *v19 = v665;
    let mut v722: u8 = v688 << 2 as u64;
    let mut v723: u8 = v722 & 4u8;
    let mut v724: u8 = v678;
    let mut v725: u8 = v723 | v724;
    let mut v726: u8 = v725 ^ 4u8;
    let mut v727: u64 = v726 as u64;
    let mut v728: u64 = (if v681 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v729: u32 = (v677 as u64 >> 24 as u64)
        as u32;
    let mut v730: u32 = v729 & 128u32;
    let mut v731: u64 = v730 as u64;
    let mut v732: u32 = (v680 as u64 >> 20 as u64)
        as u32;
    let mut v733: u32 = v732 & 2048u32;
    let mut v734: u64 = v733 as u64;
    let mut v735: u64 = v728 | v731;
    let mut v736: u64 = v735 | v734;
    let mut v737: u64 = v736 | v727;
    *v20 = v737;
    *v21 = 2245 as u64;
    return v705;
}
pub(crate) unsafe fn temari_spc_key_setup_2d5bc0(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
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
    let mut v23: u64 = *v22;
    let mut v24: u32 = v1 as u32;
    let mut v25: u32 = v24.wrapping_mul(6419u32);
    let mut v26: u32 = v25.wrapping_add(2645660065u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(125400505 as u64);
    let mut v29: u64 = v28 >> 40 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294958528u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = v24.wrapping_mul(5621u32);
    let mut v35: u32 = v34.wrapping_add(1829106936u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v11.wrapping_mul(v36);
    let mut v38: u64 = v37 >> 44 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294961144u32);
    let mut v41: u32 = v40.wrapping_add(v35);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v33 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<1>(ctx, v46);
    let mut v48: u64 = v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49.wrapping_add(v42);
    let mut v51: u64 = v47 & (255 as u64);
    let mut v52: u64 = v51 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v50, v52);
    let mut v54: u64 = v1 & (4294967295 as u64);
    let mut v55: u8 = ((v54 == (1581351438 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v1.wrapping_add(1 as u64);
    let mut v57: u64 = v56 & (4294967295 as u64);
    let mut v58: u32 = v3 as u32;
    let mut v59: u64 = v3 & (4294967295 as u64);
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u32 = v55 as u32;
    let mut v66: u32 = v58.wrapping_sub(v65);
    let mut v67: u64 = v66 as u64;
    let mut v68: u32 = v65.wrapping_add(v58);
    let mut v69: u64 = v68 as i32 as u64;
    let mut v70: u64 = v69 << 2 as u64;
    let mut v71: u64 = v15.wrapping_add(v70);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 << 32 as u64;
    let mut v74: u64 = (v73 as i64 >> 32 as u64)
        as u64;
    let mut v75: u64 = v74.wrapping_add(v13);
    let mut v76: u8 = ((v75 < v74) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v77: u64 = v13 ^ v74;
    let mut v78: u64 = v77
        ^ (18446744073709551615 as u64);
    let mut v79: u64 = v75 ^ v74;
    let mut v80: u64 = v79 & v78;
    let mut v81: u8 = ((v75 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v82: u8 = v75 as u8;
    let mut v83: u8 = (v82 as u64 >> 4 as u64) as u8;
    let mut v84: u8 = v83 ^ v82;
    let mut v85: u8 = (v84 as u64 >> 2 as u64) as u8;
    let mut v86: u8 = v85 ^ v84;
    let mut v87: u8 = (v86 as u64 >> 1 as u64) as u8;
    let mut v88: u8 = v87 ^ v86;
    *p0 = v75;
    *v64 = v59;
    *v0 = v57;
    *v63 = v49;
    *v62 = v42;
    *v2 = v67;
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
    let mut v105: u8 = v88 << 2 as u64;
    let mut v106: u8 = v105 & 4u8;
    let mut v107: u8 = v76;
    let mut v108: u8 = v106 | v107;
    let mut v109: u8 = v108 ^ 4u8;
    let mut v110: u64 = v109 as u64;
    let mut v111: u64 = (if v81 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v112: u64 = v75 >> 56 as u64;
    let mut v113: u64 = v112 & (128 as u64);
    let mut v114: u64 = v80 >> 52 as u64;
    let mut v115: u64 = v114 & (2048 as u64);
    let mut v116: u64 = v113 | v111;
    let mut v117: u64 = v116 | v115;
    let mut v118: u64 = v117 | v110;
    *v61 = v118;
    *v60 = 2245 as u64;
    let mut v121: u64 = v75.wrapping_sub(p1);
    return v121;
}
pub(crate) unsafe fn temari_spc_key_setup_2d5c35(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v10
        .wrapping_add(18446744073709546920 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u64 = v8.wrapping_add(3 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709540880 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551264 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v40.wrapping_sub(v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v44);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709546992 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709551336 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v47.wrapping_sub(v49);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v51);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709550064 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1437225091 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v56);
    let mut v58: u64 = v10
        .wrapping_add(18446744073709547056 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(1288583913 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v23
        .wrapping_add(114378674 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v10
        .wrapping_add(18446744073709540776 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v25
        .wrapping_add(359977884 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    let mut v69: u64 = v10
        .wrapping_add(18446744073709540800 as u64);
    prefix_write_sized::<8>(ctx, v69, v68);
    let mut v71: u64 = v21
        .wrapping_add(820840019 as u64);
    let mut v72: u64 = v71 & (4294967295 as u64);
    let mut v73: u64 = v10
        .wrapping_add(18446744073709540768 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u64 = v14 & (3022522254 as u64);
    let mut v76: u64 = v10
        .wrapping_add(18446744073709550224 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u64 = v77.wrapping_sub(v75);
    let mut v79: u64 = v78 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v76, v79);
    let mut v81: u64 = v27
        .wrapping_add(466029322 as u64);
    let mut v82: u64 = v81 & (4294967295 as u64);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709540856 as u64);
    prefix_write_sized::<8>(ctx, v83, v82);
    let mut v85: u64 = v10
        .wrapping_add(18446744073709551088 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 & (2874450182 as u64);
    prefix_write_sized::<4>(ctx, v85, v87);
    let mut v89: u64 = v10
        .wrapping_add(18446744073709551056 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v90 & (2577167826 as u64);
    prefix_write_sized::<4>(ctx, v89, v91);
    let mut v93: u64 = v10
        .wrapping_add(18446744073709551016 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v94 & (228757348 as u64);
    prefix_write_sized::<4>(ctx, v93, v95);
    let mut v97: u64 = v10
        .wrapping_add(18446744073709550960 as u64);
    let mut v98: u64 = prefix_read_sized::<4>(ctx, v97);
    let mut v99: u64 = v98 & (719955768 as u64);
    prefix_write_sized::<4>(ctx, v97, v99);
    let mut v101: u64 = v10
        .wrapping_add(18446744073709551024 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 & (1641680038 as u64);
    prefix_write_sized::<4>(ctx, v101, v103);
    let mut v105: u64 = v10
        .wrapping_add(18446744073709551080 as u64);
    let mut v106: u64 = prefix_read_sized::<4>(ctx, v105);
    let mut v107: u64 = v106 & (932058644 as u64);
    prefix_write_sized::<4>(ctx, v105, v107);
    let mut v109: u64 = v8 << 32 as u64;
    let mut v110: u64 = (v109 as i64 >> 30 as u64)
        as u64;
    let mut v111: u64 = v19.wrapping_add(v110);
    let mut v112: u64 = prefix_read_sized::<4>(ctx, v111);
    let mut v113: u64 = v112 << 32 as u64;
    let mut v114: u64 = (v113 as i64 >> 32 as u64)
        as u64;
    let mut v115: u64 = p1
        .wrapping_add(2972725 as u64);
    let mut v116: u64 = v114.wrapping_add(v115);
    let mut v117: u8 = ((v116 < v115) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v118: u64 = (18446744073706578890 as u64)
        .wrapping_sub(p1);
    let mut v119: u64 = v118 ^ v114;
    let mut v120: u64 = v116 ^ v115;
    let mut v121: u64 = v120 & v119;
    let mut v122: u8 = ((v116 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v123: u8 = v116 as u8;
    let mut v124: u8 = (v123 as u64 >> 4 as u64)
        as u8;
    let mut v125: u8 = v124 ^ v123;
    let mut v126: u8 = (v125 as u64 >> 2 as u64)
        as u8;
    let mut v127: u8 = v126 ^ v125;
    let mut v128: u8 = (v127 as u64 >> 1 as u64)
        as u8;
    let mut v129: u8 = v128 ^ v127;
    let mut v130: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v131: u64 = prefix_read_sized::<8>(ctx, v130);
    let mut v132: u64 = v10
        .wrapping_add(18446744073709551464 as u64);
    let mut v133: u64 = prefix_read_sized::<8>(ctx, v132);
    let mut v134: u64 = v116.wrapping_sub(p1);
    *p0 = v114;
    *v0 = v1;
    *v2 = v116;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v131;
    *v15 = v16;
    *v17 = v38;
    *v18 = v19;
    *v20 = v133;
    *v22 = 2140648165 as u64;
    *v24 = v68;
    *v26 = v82;
    let mut v151: u8 = v129 << 2 as u64;
    let mut v152: u8 = v151 & 4u8;
    let mut v153: u8 = v117;
    let mut v154: u8 = v152 | v153;
    let mut v155: u8 = v154 ^ 4u8;
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = (if v122 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v158: u64 = v116 >> 56 as u64;
    let mut v159: u64 = v158 & (128 as u64);
    let mut v160: u64 = v121 >> 52 as u64;
    let mut v161: u64 = v160 & (2048 as u64);
    let mut v162: u64 = v159 | v157;
    let mut v163: u64 = v162 | v161;
    let mut v164: u64 = v163 | v156;
    *v28 = v164;
    *v29 = 2245 as u64;
    return v134;
}
pub(crate) unsafe fn temari_spc_key_setup_2d5d50(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v2;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 22u8;
    let mut v39: u8 = ((v37 as i32
        == 22 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v2
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v48;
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
    return 2973024 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d5d60(ctx: *mut super::prefix_context, 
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
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v30: u64 = v2 & (255 as u64);
    let mut v31: u64 = v30 ^ (16 as u64);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = 0u32.wrapping_sub(v34);
    let mut v36: u64 = v35 as u64;
    let mut v37: u32 = v32.wrapping_add(1307565876u32);
    let mut v38: u32 = v37.wrapping_sub(v34);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v0 << 2 as u64;
    let mut v41: u64 = v4.wrapping_add(v40);
    prefix_write_sized::<4>(ctx, v41, v39);
    let mut v43: u32 = v23 as u32;
    let mut v44: u32 = v43.wrapping_add(2154319132u32);
    let mut v45: u32 = v44 ^ 4288659429u32;
    let mut v46: u32 = v44 & 4288659429u32;
    let mut v47: u64 = v46 as u64;
    let mut v48: u32 = v43.wrapping_add(2154318876u32);
    let mut v49: u8 = ((v48 < 4294967040 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u64 = (if v49 as i32 != 0 {
        12 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v51: u64 = v50.wrapping_add(v17);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u8 = ((v44 < 256 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v17.wrapping_add(v54);
    let mut v56: u32 = v46 << 1 as u64;
    let mut v57: u32 = v45.wrapping_add(2146956032u32);
    let mut v58: u32 = v57.wrapping_add(v56);
    let mut v59: u64 = v58 as u64;
    let mut v60: u64 = v55 << 32 as u64;
    let mut v61: u64 = (v60 as i64 >> 30 as u64)
        as u64;
    let mut v62: u64 = v61.wrapping_add(v19);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v63 << 32 as u64;
    let mut v65: u64 = (v64 as i64 >> 32 as u64)
        as u64;
    let mut v66: u64 = p1
        .wrapping_add(2973142 as u64);
    let mut v67: u64 = v65.wrapping_add(v66);
    let mut v68: u8 = ((v67 < v65) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v69: u64 = (18446744073706578473 as u64)
        .wrapping_sub(p1);
    let mut v70: u64 = v69 ^ v65;
    let mut v71: u64 = v67 ^ v65;
    let mut v72: u64 = v71 & v70;
    let mut v73: u8 = ((v67 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v74: u8 = v67 as u8;
    let mut v75: u8 = (v74 as u64 >> 4 as u64) as u8;
    let mut v76: u8 = v75 ^ v74;
    let mut v77: u8 = (v76 as u64 >> 2 as u64) as u8;
    let mut v78: u8 = v77 ^ v76;
    let mut v79: u8 = (v78 as u64 >> 1 as u64) as u8;
    let mut v80: u8 = v79 ^ v78;
    *p0 = v52;
    *v1 = v31;
    *v3 = v67;
    *v5 = v66;
    *v6 = v47;
    *v7 = v36;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v52;
    *v18 = v19;
    *v20 = v21;
    *v22 = v59;
    *v24 = v25;
    *v26 = v27;
    let mut v97: u8 = v80 << 2 as u64;
    let mut v98: u8 = v97 & 4u8;
    let mut v99: u8 = v68;
    let mut v100: u8 = v98 | v99;
    let mut v101: u8 = v100 ^ 4u8;
    let mut v102: u64 = v101 as u64;
    let mut v103: u64 = (if v73 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v104: u64 = v67 >> 56 as u64;
    let mut v105: u64 = v104 & (128 as u64);
    let mut v106: u64 = v72 >> 52 as u64;
    let mut v107: u64 = v106 & (2048 as u64);
    let mut v108: u64 = v105 | v103;
    let mut v109: u64 = v108 | v107;
    let mut v110: u64 = v109 | v102;
    *v28 = v110;
    *v29 = 2245 as u64;
    let mut v113: u64 = v67.wrapping_sub(p1);
    return v113;
}
pub(crate) unsafe fn temari_spc_key_setup_2d5dd6(ctx: *mut super::prefix_context, 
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
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: u32 = v11 as u32;
    let mut v13: u32 = v12.wrapping_mul(5621u32);
    let mut v14: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v15: u64 = prefix_read_sized::<8>(ctx, v14);
    let mut v16: u64 = v15
        .wrapping_add(4036 as u64);
    let mut v17: u64 = prefix_read_sized::<1>(ctx, v16);
    let mut v18: u32 = v13.wrapping_add(1941221787u32);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v19
        .wrapping_mul(2859588109 as u64);
    let mut v21: u64 = v20 >> 44 as u64;
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22.wrapping_mul(4294961144u32);
    let mut v24: u32 = v23.wrapping_add(v18);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27
        .wrapping_add(4954 as u64);
    let mut v29: u64 = prefix_read_sized::<1>(ctx, v28);
    let mut v30: u64 = v29 & (255 as u64);
    let mut v31: u64 = v1
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v31, v30);
    let mut v33: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34.wrapping_add(v25);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37 & 255u32;
    let mut v39: u64 = v34
        .wrapping_add(463 as u64);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(1419 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v44 & (255 as u64);
    let mut v46: u64 = v1
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49
        .wrapping_add(266 as u64);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v51 & (255 as u64);
    let mut v53: u64 = v1
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(3854 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u64 = v58 & (255 as u64);
    let mut v60: u64 = v1
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = v9.wrapping_add(926 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v68
        .wrapping_add(5333 as u64);
    let mut v70: u64 = prefix_read_sized::<1>(ctx, v69);
    let mut v71: u64 = v70 & (255 as u64);
    let mut v72: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u64 = v42
        .wrapping_add(4514 as u64);
    let mut v75: u64 = prefix_read_sized::<1>(ctx, v74);
    let mut v76: u64 = v75 & (255 as u64);
    let mut v77: u64 = v1
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u32 = v38 ^ 2475686861u32;
    let mut v80: u32 = v38 << 1 as u64;
    let mut v81: u32 = v80 ^ 100u32;
    let mut v82: u32 = v81.wrapping_add(v79);
    let mut v83: u32 = v82.wrapping_mul(5621u32);
    let mut v84: u32 = v12.wrapping_mul(6419u32);
    let mut v85: u32 = v83.wrapping_add(4155768799u32);
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v86
        .wrapping_mul(2859588109 as u64);
    let mut v88: u64 = v87 >> 44 as u64;
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v89.wrapping_mul(4294961144u32);
    let mut v91: u32 = v90.wrapping_add(v85);
    let mut v92: u64 = v91 as u64;
    let mut v93: u32 = v84.wrapping_add(3110992063u32);
    let mut v94: u64 = v93 as u64;
    let mut v95: u64 = v94
        .wrapping_mul(125400505 as u64);
    let mut v96: u64 = v95 >> 40 as u64;
    let mut v97: u32 = v96 as u32;
    let mut v98: u32 = v97.wrapping_mul(4294958528u32);
    let mut v99: u32 = v98.wrapping_add(v93);
    let mut v100: u64 = v99 as u64;
    let mut v101: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v102
        .wrapping_add(5318 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u64 = v104 & (255 as u64);
    let mut v106: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v106, v105);
    let mut v108: u64 = v1
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, v108, v34);
    let mut v110: u64 = v34.wrapping_add(v92);
    let mut v111: u64 = prefix_read_sized::<1>(ctx, v110);
    let mut v112: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113
        .wrapping_add(5174 as u64);
    let mut v115: u64 = prefix_read_sized::<1>(ctx, v114);
    let mut v116: u64 = v115 & (255 as u64);
    let mut v117: u64 = v1
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v117, v116);
    let mut v119: u64 = v68
        .wrapping_add(2496 as u64);
    let mut v120: u64 = prefix_read_sized::<1>(ctx, v119);
    let mut v121: u64 = v120 & (255 as u64);
    let mut v122: u64 = v1
        .wrapping_add(18446744073709550880 as u64);
    prefix_write_sized::<8>(ctx, v122, v121);
    let mut v124: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v125: u64 = prefix_read_sized::<8>(ctx, v124);
    let mut v126: u64 = v125
        .wrapping_add(3194 as u64);
    let mut v127: u64 = prefix_read_sized::<1>(ctx, v126);
    let mut v128: u64 = v127 & (255 as u64);
    let mut v129: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v129, v128);
    let mut v131: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v132
        .wrapping_add(3103 as u64);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u64 = v134 & (255 as u64);
    let mut v136: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v136, v135);
    let mut v138: u64 = v113
        .wrapping_add(5902 as u64);
    let mut v139: u64 = prefix_read_sized::<1>(ctx, v138);
    let mut v140: u64 = v139 & (255 as u64);
    let mut v141: u64 = v1
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, v141, v140);
    let mut v143: u64 = v1
        .wrapping_add(18446744073709550624 as u64);
    let mut v144: u64 = prefix_read_sized::<8>(ctx, v143);
    let mut v145: u64 = v144
        .wrapping_add(6031 as u64);
    let mut v146: u64 = prefix_read_sized::<1>(ctx, v145);
    let mut v147: u64 = v146 & (255 as u64);
    let mut v148: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v148, v147);
    let mut v150: u64 = v27
        .wrapping_add(2390 as u64);
    let mut v151: u64 = prefix_read_sized::<1>(ctx, v150);
    let mut v152: u64 = v151 & (255 as u64);
    let mut v153: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v153, v152);
    let mut v155: u64 = v42
        .wrapping_add(5682 as u64);
    let mut v156: u64 = prefix_read_sized::<1>(ctx, v155);
    let mut v157: u64 = v156 & (255 as u64);
    let mut v158: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v158, v157);
    let mut v160: u64 = v125
        .wrapping_add(3998 as u64);
    let mut v161: u64 = prefix_read_sized::<1>(ctx, v160);
    let mut v162: u64 = v161 & (255 as u64);
    let mut v163: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v163, v162);
    let mut v165: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v166: u64 = prefix_read_sized::<8>(ctx, v165);
    let mut v167: u64 = v166
        .wrapping_add(979 as u64);
    let mut v168: u64 = prefix_read_sized::<1>(ctx, v167);
    let mut v169: u64 = v168 & (255 as u64);
    let mut v170: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v170, v169);
    let mut v172: u64 = v113
        .wrapping_add(4309 as u64);
    let mut v173: u64 = prefix_read_sized::<1>(ctx, v172);
    let mut v174: u64 = v173 & (255 as u64);
    let mut v175: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v175, v174);
    let mut v177: u64 = v102
        .wrapping_add(357 as u64);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v177);
    let mut v179: u64 = v178 & (255 as u64);
    let mut v180: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v180, v179);
    let mut v182: u64 = v132
        .wrapping_add(1692 as u64);
    let mut v183: u64 = prefix_read_sized::<1>(ctx, v182);
    let mut v184: u64 = v183 & (255 as u64);
    let mut v185: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v185, v184);
    let mut v187: u64 = v5
        .wrapping_add(4400 as u64);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u64 = v188 & (255 as u64);
    let mut v190: u64 = v1
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v190, v189);
    let mut v192: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    let mut v193: u64 = prefix_read_sized::<8>(ctx, v192);
    let mut v194: u64 = v193
        .wrapping_add(2845 as u64);
    let mut v195: u64 = prefix_read_sized::<1>(ctx, v194);
    let mut v196: u64 = v195 & (255 as u64);
    let mut v197: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v197, v196);
    let mut v199: u64 = v132
        .wrapping_add(4696 as u64);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v199);
    let mut v201: u64 = v200 & (255 as u64);
    let mut v202: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v202, v201);
    let mut v204: u64 = v125
        .wrapping_add(2443 as u64);
    let mut v205: u64 = prefix_read_sized::<1>(ctx, v204);
    let mut v206: u64 = v205 & (255 as u64);
    let mut v207: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v207, v206);
    let mut v209: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v210: u64 = prefix_read_sized::<8>(ctx, v209);
    let mut v211: u64 = v210
        .wrapping_add(2079 as u64);
    let mut v212: u64 = prefix_read_sized::<1>(ctx, v211);
    let mut v213: u64 = v212 & (255 as u64);
    let mut v214: u64 = v1
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v214, v213);
    let mut v216: u64 = v132
        .wrapping_add(4074 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u64 = v217 & (255 as u64);
    let mut v219: u64 = v1
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<8>(ctx, v219, v218);
    let mut v221: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v222: u64 = prefix_read_sized::<8>(ctx, v221);
    let mut v223: u64 = v100 << 2 as u64;
    let mut v224: u64 = v222.wrapping_add(v223);
    prefix_write_sized::<4>(ctx, v224, 1307565876 as u64);
    let mut v226: u64 = prefix_read_sized::<8>(ctx, v221);
    let mut v227: u64 = v226.wrapping_add(v223);
    let mut v228: u64 = prefix_read_sized::<1>(ctx, v227);
    let mut v229: u64 = v111 & (1 as u64);
    let mut v230: u8 = v229 as u8;
    let mut v231: u64 = v229 << 1 as u64;
    let mut v232: u8 = v231 as u8;
    let mut v233: u8 = v230.wrapping_sub(v232);
    let mut v234: u8 = (v233 as u64 >> 4 as u64)
        as u8;
    let mut v235: u8 = v234 ^ v233;
    let mut v236: u8 = (v235 as u64 >> 2 as u64)
        as u8;
    let mut v237: u8 = v236 ^ v235;
    let mut v238: u8 = (v237 as u64 >> 1 as u64)
        as u8;
    let mut v239: u8 = v238 ^ v237;
    let mut v240: u64 = v228 & (255 as u64);
    let mut v241: u64 = v111 & (255 as u64);
    let mut v242: u64 = v241 ^ (50 as u64);
    let mut v243: u64 = v40 & (255 as u64);
    let mut v244: u64 = v17 & (255 as u64);
    let mut v245: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v246: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v247: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v248: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v249: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v250: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v251: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v252: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v253: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v254: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v255: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v100;
    *v255 = v240;
    *v254 = v226;
    *v253 = v213;
    *v252 = v231;
    *v251 = v229;
    *v0 = v1;
    *v2 = v3;
    *v4 = v242;
    *v250 = v241;
    *v6 = v7;
    *v249 = v27;
    *v8 = v113;
    *v10 = v11;
    *v248 = v243;
    *v247 = v244;
    let mut v272: u8 = v239 << 2 as u64;
    let mut v273: u8 = v272 & 4u8;
    let mut v274: u8 = v273 ^ 4u8;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = v229 << 6 as u64;
    let mut v277: u64 = v276 | v275;
    let mut v278: u8 = v233 & 128u8;
    let mut v279: u64 = v278 as u64;
    let mut v280: u64 = v277 | v279;
    let mut v281: u64 = v280 | v229;
    let mut v282: u64 = v281 ^ (64 as u64);
    *v246 = v282;
    *v245 = 2245 as u64;
    let mut v285: u8 = ((v229 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v286: u64 = (if v285 as i32 != 0 {
        2973840 as u64
    } else {
        2973813 as u64
    }) as u64;
    return v286;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6075(ctx: *mut super::prefix_context, 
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
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v2;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 22u8;
    let mut v39: u8 = ((v37 as i32
        == 22 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v2
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v48;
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
    return 2973843 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6090(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 36u8;
    let mut v6: u8 = ((v4 as i32
        == 36 as u64 as u8 as i32)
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
    return 2973843 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6093(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: u64 = v2 & (255 as u64);
    let mut v24: u64 = v23 ^ (16 as u64);
    let mut v25: u64 = v24 << 1 as u64;
    let mut v26: u64 = v25 & (104 as u64);
    let mut v27: u64 = v24
        .wrapping_add(1307565876 as u64);
    let mut v28: u64 = v27.wrapping_sub(v26);
    let mut v29: u64 = v0 << 2 as u64;
    let mut v30: u64 = v4.wrapping_add(v29);
    prefix_write_sized::<4>(ctx, v30, v28);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33.wrapping_add(v29);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v12 & (4294967042 as u64);
    let mut v39: u8 = v38 as u8;
    let mut v40: u64 = v38 << 1 as u64;
    let mut v41: u8 = v40 as u8;
    let mut v42: u8 = v39.wrapping_sub(v41);
    let mut v43: u8 = (v42 as u64 >> 4 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u8 = (v44 as u64 >> 2 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 1 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = ((v39 as i32 == v41 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = (((v39 as i32) < v41 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u64 = v40 & (4294966788 as u64);
    let mut v52: u64 = v35 & (255 as u64);
    let mut v53: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v24;
    *v3 = v52;
    *v5 = v6;
    *v58 = v38;
    *v57 = v51;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v56 = v33;
    *v55 = v37;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    let mut v75: u8 = v48 << 2 as u64;
    let mut v76: u8 = v75 & 4u8;
    let mut v77: u8 = v50;
    let mut v78: u8 = v76 | v77;
    let mut v79: u8 = v78 ^ 4u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v49 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u8 = v42 & 128u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = v81 | v83;
    let mut v85: u64 = v84 | v80;
    *v54 = v85;
    *v53 = 2245 as u64;
    let mut v88: u64 = (if v49 as i32 != 0 {
        2973936 as u64
    } else {
        2973909 as u64
    }) as u64;
    return v88;
}
pub(crate) unsafe fn temari_spc_key_setup_2d60d5(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 22u8;
    let mut v39: u8 = ((v37 as i32
        == 22 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v4
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v48;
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
    return 2973939 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d60f0(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 36u8;
    let mut v6: u8 = ((v4 as i32
        == 36 as u64 as u8 as i32)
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
    return 2973939 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d60f3(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 16u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = 0u32.wrapping_sub(v31);
    let mut v33: u32 = v29.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v31);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v0 << 2 as u64;
    let mut v37: u64 = v18.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v14 & (4 as u64);
    let mut v44: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u64 = v42 & (255 as u64);
    let mut v46: u64 = v32 as u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v50 = v45;
    *v1 = v40;
    *v3 = v4;
    *v49 = v46;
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
    let mut v67: u64 = (if v44 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v48 = v67;
    *v47 = 2245 as u64;
    let mut v70: u64 = (if v44 as i32 != 0 {
        2974016 as u64
    } else {
        2973989 as u64
    }) as u64;
    return v70;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6125(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v2;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 22u8;
    let mut v39: u8 = ((v37 as i32
        == 22 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v2
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v48;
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
    return 2974019 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6140(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 36u8;
    let mut v6: u8 = ((v4 as i32
        == 36 as u64 as u8 as i32)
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
    return 2974019 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6143(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v2 as u32;
    let mut v26: u32 = v25 & 255u32;
    let mut v27: u32 = v26 ^ 16u32;
    let mut v28: u32 = v27 << 1 as u64;
    let mut v29: u32 = v28 & 104u32;
    let mut v30: u32 = v27.wrapping_add(1307565876u32);
    let mut v31: u32 = v30.wrapping_sub(v29);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v0 << 2 as u64;
    let mut v34: u64 = v4.wrapping_add(v33);
    prefix_write_sized::<4>(ctx, v34, v32);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v33);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v14 & (4294967048 as u64);
    let mut v41: u8 = v40 as u8;
    let mut v42: u64 = v40 << 1 as u64;
    let mut v43: u8 = v42 as u8;
    let mut v44: u8 = v41.wrapping_sub(v43);
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = ((v41 as i32 == v43 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = (((v41 as i32) < v43 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v42 & (4294966800 as u64);
    let mut v54: u64 = v39 & (255 as u64);
    let mut v55: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v54;
    *v3 = v37;
    *v5 = v6;
    *v60 = v40;
    *v59 = v53;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v58 = v55;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v77: u8 = v50 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v52;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u8 = v44 & 128u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v83 | v85;
    let mut v87: u64 = v86 | v82;
    *v57 = v87;
    *v56 = 2245 as u64;
    let mut v90: u64 = (if v51 as i32 != 0 {
        2974112 as u64
    } else {
        2974084 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6184(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3570 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v2;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 22u8;
    let mut v39: u8 = ((v37 as i32
        == 22 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v2
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v48;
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
    return 2974115 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d61a0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 36u8;
    let mut v6: u8 = ((v4 as i32
        == 36 as u64 as u8 as i32)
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
    return 2974115 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d61a3(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 16u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = 0u32.wrapping_sub(v31);
    let mut v33: u32 = v29.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v31);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v0 << 2 as u64;
    let mut v37: u64 = v4.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v12 & (16 as u64);
    let mut v44: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u64 = v42 & (255 as u64);
    let mut v46: u64 = v32 as u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v45;
    *v3 = v40;
    *v5 = v6;
    *v50 = v35;
    *v49 = v46;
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
    let mut v67: u64 = (if v44 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v48 = v67;
    *v47 = 2245 as u64;
    let mut v70: u64 = (if v44 as i32 != 0 {
        2974192 as u64
    } else {
        2974164 as u64
    }) as u64;
    return v70;
}
pub(crate) unsafe fn temari_spc_key_setup_2d61d4(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3039 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v2;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 22u8;
    let mut v39: u8 = ((v37 as i32
        == 22 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v2
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v48;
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
    return 2974195 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d61f0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 36u8;
    let mut v6: u8 = ((v4 as i32
        == 36 as u64 as u8 as i32)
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
    return 2974195 as u64;
}
