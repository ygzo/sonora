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
pub(crate) unsafe fn temari_spc_prefix_material_26128e(ctx: *mut super::prefix_context, 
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
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v15 ^ v5;
    let mut v27: u32 = v26 as u32;
    let mut v28: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30 ^ 2687021366u32;
    let mut v32: u32 = v31.wrapping_add(1u32);
    let mut v33: u32 = v32 ^ 530496751u32;
    let mut v34: u32 = v32 << 1 as u64;
    let mut v35: u32 = v34 & 1060993502u32;
    let mut v36: u32 = v27 ^ 1195600569u32;
    let mut v37: u32 = v33.wrapping_add(v36);
    let mut v38: u32 = v37.wrapping_add(v35);
    let mut v39: u32 = v38 << 1 as u64;
    let mut v40: u32 = v39.wrapping_add(3233973794u32);
    let mut v41: u32 = v40 & 2467047422u32;
    let mut v42: u32 = v11 as u32;
    let mut v43: u32 = v17 as u32;
    let mut v44: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46 ^ 3442817981u32;
    let mut v48: u32 = v47.wrapping_add(1u32);
    let mut v49: u32 = v48 ^ 1193244670u32;
    let mut v50: u32 = v48 << 1 as u64;
    let mut v51: u32 = v50 & 2386489340u32;
    let mut v52: u32 = v13 as u32;
    let mut v53: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55 ^ 4220861644u32;
    let mut v57: u32 = v19 as u32;
    let mut v58: u32 = v52.wrapping_add(v42);
    let mut v59: u32 = v58.wrapping_add(v43);
    let mut v60: u32 = v59.wrapping_add(v57);
    let mut v61: u32 = v60.wrapping_add(v56);
    let mut v62: u32 = v61.wrapping_add(v49);
    let mut v63: u32 = v62.wrapping_add(v51);
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64.wrapping_add(2045060048u32);
    let mut v66: u32 = v65 & 1965974118u32;
    let mut v67: u32 = v30 & 3879617310u32;
    let mut v68: u32 = v67 ^ 3792306448u32;
    let mut v69: u32 = v68 << 1 as u64;
    let mut v70: u32 = v69 & 170917940u32;
    let mut v71: u32 = v68.wrapping_add(228167834u32);
    let mut v72: u32 = v71.wrapping_sub(v70);
    let mut v73: u32 = v72 ^ 98111872u32;
    let mut v74: u32 = v73 << 1 as u64;
    let mut v75: u32 = v74 & 1120764680u32;
    let mut v76: u32 = v73.wrapping_add(560463237u32);
    let mut v77: u32 = v76.wrapping_sub(v75);
    let mut v78: u32 = v22 as u32;
    let mut v79: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v78 as u64
    } else {
        (v78 as u64)
            << (8 as u64 & 31 as u64)
            | v78 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v80: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v81: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v82: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u32 = v81 as u32;
    let mut v85: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v83 ^ v86;
    let mut v88: u64 = v87 ^ v81;
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v38.wrapping_add(703026960u32);
    let mut v91: u32 = v90.wrapping_sub(v41);
    let mut v92: u64 = v91 as u64;
    let mut v93: u32 = v91 ^ 328400236u32;
    let mut v94: u32 = v79 ^ v89;
    let mut v95: u32 = v94 ^ 1389667435u32;
    let mut v96: u32 = v93.wrapping_add(v95);
    let mut v97: u32 = v96 << 1 as u64;
    let mut v98: u32 = v97 & 2345096810u32;
    let mut v99: u32 = v96.wrapping_sub(v98);
    let mut v100: u32 = v63.wrapping_add(2005517083u32);
    let mut v101: u32 = v100.wrapping_sub(v66);
    let mut v102: u32 = v30 ^ 2348825504u32;
    let mut v103: u32 = v102.wrapping_add(1u32);
    let mut v104: u32 = v103 ^ 4244036790u32;
    let mut v105: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u32 = v106 as u32;
    let mut v108: u32 = v101 ^ v107;
    let mut v109: u32 = v108 ^ v84;
    let mut v110: u32 = v109 ^ 1869203363u32;
    let mut v111: u32 = v103 << 1 as u64;
    let mut v112: u32 = v111 & 4193106284u32;
    let mut v113: u32 = v104.wrapping_add(50930506u32);
    let mut v114: u32 = v113.wrapping_add(v112);
    let mut v115: u32 = v114.wrapping_add(v110);
    let mut v116: u32 = v55 ^ 3448243001u32;
    let mut v117: u32 = v116.wrapping_add(1u32);
    let mut v118: u32 = v117 ^ 1070855679u32;
    let mut v119: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 ^ v46;
    let mut v123: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v122 ^ v125;
    let mut v127: u32 = v126 ^ 1770073300u32;
    let mut v128: u32 = v117 << 1 as u64;
    let mut v129: u32 = v128 & 2141711358u32;
    let mut v130: u32 = v118.wrapping_add(3224111617u32);
    let mut v131: u32 = v130.wrapping_add(v129);
    let mut v132: u32 = v131.wrapping_add(v127);
    let mut v133: u32 = v132 ^ 3755794390u32;
    let mut v134: u32 = v132 << 1 as u64;
    let mut v135: u32 = v134 & 3216621484u32;
    let mut v136: u32 = v107 ^ 4167641214u32;
    let mut v137: u32 = v133.wrapping_add(v136);
    let mut v138: u32 = v137.wrapping_add(v135);
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139.wrapping_add(1078345812u32);
    let mut v141: u32 = v140 & 2349142966u32;
    let mut v142: u32 = v138.wrapping_add(1713744389u32);
    let mut v143: u32 = v142.wrapping_sub(v141);
    let mut v144: u32 = v77 ^ 690061189u32;
    let mut v145: u32 = v143 ^ v84;
    let mut v146: u32 = v145 ^ 837726437u32;
    let mut v147: u32 = v146 & v144;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 1557954124u32;
    let mut v150: u32 = v147.wrapping_sub(v149);
    let mut v151: u32 = v115 ^ 2060910559u32;
    let mut v152: u32 = v115 << 1 as u64;
    let mut v153: u32 = v152 & 4121821118u32;
    let mut v154: u32 = v91 ^ 2800469678u32;
    let mut v155: u32 = v154.wrapping_add(2234056737u32);
    let mut v156: u32 = v155.wrapping_add(v151);
    let mut v157: u32 = v156.wrapping_add(v153);
    let mut v158: u32 = v146.wrapping_add(v144);
    let mut v159: u32 = v157 ^ 4260363762u32;
    let mut v160: u32 = v157 << 1 as u64;
    let mut v161: u32 = v160 & 4225760228u32;
    let mut v162: u32 = v99.wrapping_add(1172548405u32);
    let mut v163: u64 = v162 as u64;
    let mut v164: u32 = v162 ^ 1347192471u32;
    let mut v165: u32 = v159.wrapping_add(v164);
    let mut v166: u32 = v165.wrapping_add(v161);
    let mut v167: u32 = v166.wrapping_add(34603534u32);
    let mut v168: u32 = v166 << 1 as u64;
    let mut v169: u32 = v168.wrapping_add(2098204u32);
    let mut v170: u32 = v169 & 12351294u32;
    let mut v171: u32 = v167.wrapping_sub(v170);
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172.wrapping_add(12351294u32);
    let mut v174: u64 = v173 as u64;
    prefix_write_sized::<8>(ctx, v82, v174);
    let mut v176: u32 = v173 ^ 12351294u32;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 376174216u32;
    let mut v179: u32 = v176.wrapping_sub(v178);
    let mut v180: u32 = v179.wrapping_add(456522564u32);
    let mut v181: u32 = v158 ^ 4227814367u32;
    let mut v182: u32 = v158 << 1 as u64;
    let mut v183: u32 = v182 & 4160661438u32;
    let mut v184: u32 = v150 << 1 as u64;
    let mut v185: u32 = v184.wrapping_add(3705437772u32);
    let mut v186: u32 = v185 ^ 589529522u32;
    let mut v187: u32 = v186.wrapping_add(2u32);
    let mut v188: u32 = v187 ^ 2682220349u32;
    let mut v189: u32 = v187 << 1 as u64;
    let mut v190: u32 = v189 & 1069473400u32;
    let mut v191: u32 = v91 ^ 2305619174u32;
    let mut v192: u32 = v191.wrapping_add(1u32);
    let mut v193: u32 = v192 ^ 2078277589u32;
    let mut v194: u32 = v192 << 1 as u64;
    let mut v195: u32 = v194 & 4156555178u32;
    let mut v196: u32 = v162 ^ 341422996u32;
    let mut v197: u32 = v195.wrapping_add(v193);
    let mut v198: u32 = v197.wrapping_add(v196);
    let mut v199: u32 = v198.wrapping_add(v181);
    let mut v200: u32 = v199.wrapping_add(v183);
    let mut v201: u32 = v200.wrapping_add(v188);
    let mut v202: u32 = v201.wrapping_add(v190);
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203.wrapping_add(3498211870u32);
    let mut v205: u32 = v204 & 4150086646u32;
    let mut v206: u32 = v121 ^ 270252470u32;
    let mut v207: u32 = v206.wrapping_add(1u32);
    let mut v208: u32 = v207 ^ 1609039734u32;
    let mut v209: u32 = v207 << 1 as u64;
    let mut v210: u32 = v209 & 3218079468u32;
    let mut v211: u64 = v7
        .wrapping_add(18446744073709550624 as u64);
    let mut v212: u64 = prefix_read_sized::<8>(ctx, v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v208.wrapping_add(2685927562u32);
    let mut v215: u32 = v214.wrapping_add(v213);
    let mut v216: u32 = v215.wrapping_add(v210);
    let mut v217: u32 = v216 << 1 as u64;
    let mut v218: u32 = v217 & 2326063162u32;
    let mut v219: u32 = v171.wrapping_add(6175647u32);
    let mut v220: u64 = v219 as u64;
    let mut v221: u32 = v202.wrapping_add(1676665610u32);
    let mut v222: u32 = v221.wrapping_sub(v205);
    let mut v223: u32 = v222 ^ 2075043323u32;
    let mut v224: u32 = v219 ^ 1826924851u32;
    let mut v225: u32 = v223 & v224;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 415442306u32;
    let mut v228: u32 = v225.wrapping_sub(v227);
    let mut v229: u32 = v91 << 1 as u64;
    let mut v230: u64 = v229 as u64;
    let mut v231: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v231, v230);
    let mut v233: u32 = v229 ^ 2467047422u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 606708212u32;
    let mut v236: u32 = v233.wrapping_sub(v235);
    let mut v237: u32 = v236.wrapping_add(1913966843u32);
    let mut v238: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v239: u64 = prefix_read_sized::<4>(ctx, v238);
    let mut v240: u32 = v239 as u32;
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v242: u32 = v241 as u32;
    let mut v243: u32 = v242 ^ 1308314749u32;
    let mut v244: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v245: u32 = v244 as u32;
    let mut v246: u32 = v122 ^ v240;
    let mut v247: u32 = v246 ^ v245;
    let mut v248: u32 = v247 ^ 2829409254u32;
    let mut v249: u32 = v248.wrapping_add(v243);
    let mut v250: u32 = v249 ^ 2564813759u32;
    let mut v251: u32 = v249 << 1 as u64;
    let mut v252: u32 = v251 & 834660222u32;
    let mut v253: u32 = v84 ^ 1354427314u32;
    let mut v254: u32 = v253.wrapping_add(1730153537u32);
    let mut v255: u32 = v254.wrapping_add(v250);
    let mut v256: u32 = v255.wrapping_add(v252);
    let mut v257: u32 = v228 << 1 as u64;
    let mut v258: u32 = v257.wrapping_add(415442306u32);
    let mut v259: u32 = v258 ^ 2797521535u32;
    let mut v260: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<4>(ctx, v260, v220);
    let mut v262: u32 = v219 ^ v222;
    let mut v263: u32 = v262 ^ 390728904u32;
    let mut v264: u32 = v228 << 2 as u64;
    let mut v265: u32 = v264.wrapping_add(830884612u32);
    let mut v266: u32 = v265 & 2096881656u32;
    let mut v267: u32 = v266 ^ 813845248u32;
    let mut v268: u32 = v263.wrapping_add(1099042819u32);
    let mut v269: u32 = v268.wrapping_add(v259);
    let mut v270: u32 = v269.wrapping_add(v267);
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 3170690956u32;
    let mut v273: u32 = v270.wrapping_sub(v272);
    let mut v274: u64 = v273 as u64;
    let mut v275: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<8>(ctx, v275, v274);
    let mut v277: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v277, v92);
    let mut v279: u32 = v91 ^ 1233523711u32;
    let mut v280: u64 = v279 as u64;
    prefix_write_sized::<8>(ctx, v123, v280);
    let mut v282: u32 = v279.wrapping_add(377436114u32);
    let mut v283: u32 = v282 ^ 1744567295u32;
    let mut v284: u32 = v282 << 1 as u64;
    let mut v285: u32 = v284 & 3489134590u32;
    let mut v286: u32 = v285.wrapping_add(v283);
    let mut v287: u32 = v237 & 754872228u32;
    let mut v288: u32 = v287 ^ 679740581u32;
    let mut v289: u32 = v286.wrapping_add(v288);
    let mut v290: u32 = v237 << 1 as u64;
    let mut v291: u32 = v290 & 1222399808u32;
    let mut v292: u32 = v291 ^ 3220700863u32;
    let mut v293: u32 = v289.wrapping_add(v292);
    let mut v294: u32 = v293 << 1 as u64;
    let mut v295: u32 = v294.wrapping_add(518488058u32);
    let mut v296: u32 = v295 & 3577758816u32;
    let mut v297: u32 = v256 ^ 2145353582u32;
    let mut v298: u32 = v256 << 1 as u64;
    let mut v299: u32 = v298 & 4290707164u32;
    let mut v300: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v301: u32 = v300 as u32;
    let mut v302: u32 = v301 ^ 34250007u32;
    let mut v303: u32 = v302.wrapping_add(1u32);
    let mut v304: u32 = v303 ^ 4193205246u32;
    let mut v305: u32 = v303 << 1 as u64;
    let mut v306: u32 = v305 & 4091443196u32;
    let mut v307: u32 = v304.wrapping_add(v297);
    let mut v308: u32 = v307.wrapping_add(v299);
    let mut v309: u32 = v308.wrapping_add(v306);
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310.wrapping_add(207784232u32);
    let mut v312: u32 = v311 & 2570841334u32;
    let mut v313: u32 = v293.wrapping_add(4195607085u32);
    let mut v314: u32 = v313.wrapping_sub(v296);
    let mut v315: u32 = v309.wrapping_add(3536796431u32);
    let mut v316: u32 = v315.wrapping_sub(v312);
    let mut v317: u32 = v219 ^ 4288791648u32;
    let mut v318: u32 = v314 ^ v316;
    let mut v319: u32 = v318 ^ v162;
    let mut v320: u32 = v319 ^ 3956577873u32;
    let mut v321: u32 = v180 & 277146620u32;
    let mut v322: u32 = v321 ^ 3308983469u32;
    let mut v323: u32 = v179 << 1 as u64;
    let mut v324: u32 = v323.wrapping_add(913045128u32);
    let mut v325: u32 = v324 & 537515984u32;
    let mut v326: u32 = v325 ^ 537515648u32;
    let mut v327: u32 = v320.wrapping_add(v317);
    let mut v328: u32 = v327.wrapping_add(2726136346u32);
    let mut v329: u32 = v328.wrapping_add(v322);
    let mut v330: u32 = v329.wrapping_add(v326);
    let mut v331: u32 = v330 << 1 as u64;
    let mut v332: u32 = v331 & 87597044u32;
    let mut v333: u32 = v330.wrapping_sub(v332);
    let mut v334: u64 = v333 as u64;
    let mut v335: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v335, v334);
    let mut v337: u32 = v91 & 3741484403u32;
    let mut v338: u32 = v337 ^ 1476428048u32;
    let mut v339: u32 = v338 << 1 as u64;
    let mut v340: u32 = v339 & 536938662u32;
    let mut v341: u32 = v338.wrapping_add(280333523u32);
    let mut v342: u32 = v341.wrapping_sub(v340);
    let mut v343: u32 = v342 ^ 9424571u32;
    let mut v344: u32 = v343 << 1 as u64;
    let mut v345: u32 = v344 & 910692920u32;
    let mut v346: u32 = v343.wrapping_add(467929372u32);
    let mut v347: u32 = v346.wrapping_sub(v345);
    let mut v348: u32 = v216.wrapping_add(1163031581u32);
    let mut v349: u32 = v348.wrapping_sub(v218);
    let mut v350: u32 = v242 ^ 1581507392u32;
    let mut v351: u32 = v350.wrapping_add(1u32);
    let mut v352: u32 = v351 ^ 1860173823u32;
    let mut v353: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v354: u32 = v353 as u32;
    let mut v355: u32 = v349 ^ v245;
    let mut v356: u32 = v355 ^ v354;
    let mut v357: u32 = v356 ^ 1403048481u32;
    let mut v358: u32 = v351 << 1 as u64;
    let mut v359: u32 = v358 & 3720347646u32;
    let mut v360: u32 = v352.wrapping_add(2434793473u32);
    let mut v361: u32 = v360.wrapping_add(v359);
    let mut v362: u32 = v361.wrapping_add(v357);
    let mut v363: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v364: u32 = v363 as u32;
    let mut v365: u32 = v364 ^ 2602031231u32;
    let mut v366: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v367: u64 = prefix_read_sized::<8>(ctx, v366);
    let mut v368: u32 = v367 as u32;
    let mut v369: u32 = v365.wrapping_add(v368);
    let mut v370: u32 = v364 & 902902542u32;
    let mut v371: u32 = v370 ^ 2013241791u32;
    let mut v372: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    let mut v373: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = v374 & 1805795868u32;
    let mut v376: u32 = v362 ^ 2146959357u32;
    let mut v377: u32 = v362 << 1 as u64;
    let mut v378: u32 = v377 & 4293918714u32;
    let mut v379: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v380: u32 = v379 as u32;
    let mut v381: u32 = v380 ^ 2069707444u32;
    let mut v382: u32 = v381.wrapping_add(1u32);
    let mut v383: u32 = v301 ^ 1876337594u32;
    let mut v384: u32 = v383.wrapping_add(1u32);
    let mut v385: u32 = v384 ^ 3606937165u32;
    let mut v386: u32 = v384 << 1 as u64;
    let mut v387: u32 = v386 & 2918907034u32;
    let mut v388: u32 = v385.wrapping_add(2217407559u32);
    let mut v389: u32 = v388.wrapping_add(v387);
    let mut v390: u32 = v389.wrapping_add(v382);
    let mut v391: u32 = v390.wrapping_add(v376);
    let mut v392: u32 = v391.wrapping_add(v378);
    let mut v393: u32 = v392 << 1 as u64;
    let mut v394: u32 = v393.wrapping_add(1237261022u32);
    let mut v395: u32 = v394 & 2160276220u32;
    let mut v396: u32 = v392.wrapping_add(1698768621u32);
    let mut v397: u32 = v396.wrapping_sub(v395);
    let mut v398: u32 = v242 << 1 as u64;
    let mut v399: u64 = v398 as u64;
    prefix_write_sized::<4>(ctx, v85, v399);
    let mut v401: u32 = v398 ^ 2286455216u32;
    let mut v402: u32 = v401 << 1 as u64;
    let mut v403: u32 = v402 & 95235720u32;
    let mut v404: u32 = v401.wrapping_sub(v403);
    let mut v405: u32 = v404.wrapping_add(2195101508u32);
    let mut v406: u32 = v354 ^ 889906128u32;
    let mut v407: u32 = v406.wrapping_add(1u32);
    let mut v408: u32 = v407 ^ 3992936284u32;
    let mut v409: u32 = v162 ^ 2553794347u32;
    let mut v410: u32 = v409.wrapping_add(1u32);
    let mut v411: u32 = v410 ^ 3656873983u32;
    let mut v412: u32 = v410 << 1 as u64;
    let mut v413: u32 = v412 & 3018780670u32;
    let mut v414: u32 = v347 ^ v397;
    let mut v415: u32 = v414 ^ 1522356841u32;
    let mut v416: u32 = v411.wrapping_add(638093313u32);
    let mut v417: u32 = v416.wrapping_add(v413);
    let mut v418: u32 = v417.wrapping_add(v415);
    let mut v419: u32 = v405 & 1972353848u32;
    let mut v420: u32 = v419 ^ 2495555u32;
    let mut v421: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v422: u64 = prefix_read_sized::<4>(ctx, v421);
    let mut v423: u32 = v422 as u32;
    let mut v424: u32 = v405 << 1 as u64;
    let mut v425: u32 = v424 & 3927863408u32;
    let mut v426: u32 = v425 ^ 4294172671u32;
    let mut v427: u32 = v426.wrapping_add(v420);
    let mut v428: u32 = v427.wrapping_add(v423);
    let mut v429: u32 = v428 << 1 as u64;
    let mut v430: u32 = v429.wrapping_add(2312203464u32);
    let mut v431: u32 = v430 & 4162122668u32;
    let mut v432: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v433: u64 = prefix_read_sized::<4>(ctx, v432);
    let mut v434: u32 = v433 as u32;
    let mut v435: u32 = v407 << 1 as u64;
    let mut v436: u32 = v435 & 3690905272u32;
    let mut v437: u32 = v245 ^ 2420013542u32;
    let mut v438: u32 = v437.wrapping_add(1u32);
    let mut v439: u32 = v438 ^ 3087003591u32;
    let mut v440: u32 = v438 << 1 as u64;
    let mut v441: u32 = v440 & 1879039886u32;
    let mut v442: u32 = v441.wrapping_add(v439);
    let mut v443: u32 = v442.wrapping_add(v371);
    let mut v444: u32 = v443.wrapping_add(v408);
    let mut v445: u32 = v444.wrapping_add(v375);
    let mut v446: u32 = v445.wrapping_add(v436);
    let mut v447: u32 = v446.wrapping_add(v434);
    let mut v448: u32 = v447 << 1 as u64;
    let mut v449: u32 = v448.wrapping_add(3288473148u32);
    let mut v450: u32 = v449 & 2223318802u32;
    let mut v451: u32 = v428.wrapping_add(1089679418u32);
    let mut v452: u32 = v451.wrapping_sub(v431);
    let mut v453: u32 = v447.wrapping_add(608412327u32);
    let mut v454: u32 = v453.wrapping_sub(v450);
    let mut v455: u32 = v452 ^ v454;
    let mut v456: u32 = v455 ^ 1044965983u32;
    let mut v457: u32 = v380 ^ 895465086u32;
    let mut v458: u32 = v456.wrapping_add(v457);
    let mut v459: u32 = v301 & 2959161883u32;
    let mut v460: u32 = v459 ^ 268426647u32;
    let mut v461: u32 = v458 ^ 503304651u32;
    let mut v462: u32 = v162 & 1580234259u32;
    let mut v463: u32 = v462 ^ 1477453314u32;
    let mut v464: u32 = v463 << 1 as u64;
    let mut v465: u32 = v464 & 807422978u32;
    let mut v466: u32 = v463.wrapping_add(961947621u32);
    let mut v467: u32 = v466.wrapping_sub(v465);
    let mut v468: u32 = v467 ^ 292955860u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 199660626u32;
    let mut v471: u32 = v468.wrapping_add(100616745u32);
    let mut v472: u32 = v471.wrapping_sub(v470);
    let mut v473: u32 = v458 << 1 as u64;
    let mut v474: u32 = v473 & 1006609302u32;
    let mut v475: u32 = v301 << 1 as u64;
    let mut v476: u32 = v475 & 1623196720u32;
    let mut v477: u32 = v476 ^ 1610613776u32;
    let mut v478: u64 = prefix_read_sized::<8>(ctx, v277);
    let mut v479: u32 = v478 as u32;
    let mut v480: u32 = v479 ^ 2324320322u32;
    let mut v481: u32 = v480.wrapping_add(1u32);
    let mut v482: u32 = v481 ^ 1962917119u32;
    let mut v483: u32 = v481 << 1 as u64;
    let mut v484: u32 = v483 & 3925834238u32;
    let mut v485: u32 = v477.wrapping_add(v460);
    let mut v486: u32 = v485.wrapping_add(v482);
    let mut v487: u32 = v486.wrapping_add(v484);
    let mut v488: u32 = v487.wrapping_add(v461);
    let mut v489: u32 = v488.wrapping_add(v474);
    let mut v490: u32 = v489 << 1 as u64;
    let mut v491: u32 = v490.wrapping_add(1510167348u32);
    let mut v492: u32 = v491 & 2482588314u32;
    let mut v493: u32 = v489.wrapping_add(4143861479u32);
    let mut v494: u32 = v493.wrapping_sub(v492);
    let mut v495: u64 = prefix_read_sized::<4>(ctx, v260);
    let mut v496: u32 = v495 as u32;
    let mut v497: u64 = v495 & (1546376872 as u64);
    let mut v498: u64 = v497 ^ (1509277671 as u64);
    let mut v499: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v500: u64 = v499 & (2958493776 as u64);
    let mut v501: u64 = v500 ^ (1310736 as u64);
    let mut v502: u64 = v501.wrapping_add(v498);
    let mut v503: u32 = v418 ^ 1969835636u32;
    let mut v504: u32 = v418 << 1 as u64;
    let mut v505: u32 = v504 & 3939671272u32;
    let mut v506: u32 = v496 ^ 384438283u32;
    let mut v507: u32 = v506.wrapping_add(1u32);
    let mut v508: u32 = v507 ^ 3221209081u32;
    let mut v509: u32 = v507 << 1 as u64;
    let mut v510: u32 = v509 & 2147450866u32;
    let mut v511: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v512: u32 = v511 as u32;
    let mut v513: u32 = v512.wrapping_add(1585345478u32);
    let mut v514: u64 = v513 as u64;
    let mut v515: u64 = prefix_read_sized::<8>(ctx, v335);
    let mut v516: u32 = v515 as u32;
    let mut v517: u32 = v516.wrapping_add(43798522u32);
    let mut v518: u32 = v517 ^ v513;
    let mut v519: u64 = v518 as u64;
    let mut v520: u32 = v518 & 893305733u32;
    let mut v521: u32 = v520 ^ 2570712860u32;
    prefix_write_sized::<8>(ctx, v275, v514);
    let mut v523: u32 = v513 ^ 2236565489u32;
    let mut v524: u32 = v523.wrapping_add(1u32);
    let mut v525: u32 = v524 ^ 526353918u32;
    let mut v526: u32 = v518 << 1 as u64;
    let mut v527: u64 = v526 as u64;
    prefix_write_sized::<8>(ctx, v211, v527);
    prefix_write_sized::<8>(ctx, v335, v519);
    let mut v530: u32 = v526 & 1780286730u32;
    let mut v531: u32 = v530 ^ 3723426807u32;
    let mut v532: u32 = v524 << 1 as u64;
    let mut v533: u32 = v532 & 1052707836u32;
    let mut v534: u32 = v510.wrapping_add(v508);
    let mut v535: u32 = v534.wrapping_add(v525);
    let mut v536: u32 = v535.wrapping_add(v521);
    let mut v537: u32 = v536.wrapping_add(v533);
    let mut v538: u32 = v537.wrapping_add(v531);
    let mut v539: u32 = v538.wrapping_add(v503);
    let mut v540: u32 = v539.wrapping_add(v505);
    let mut v541: u32 = v540 << 1 as u64;
    let mut v542: u32 = v541.wrapping_add(1175186684u32);
    let mut v543: u32 = v542 & 2317980214u32;
    let mut v544: u32 = v540.wrapping_sub(v543);
    let mut v545: u32 = v472 ^ v494;
    let mut v546: u32 = v545 ^ 2014571078u32;
    let mut v547: u32 = v502 as u32;
    let mut v548: u32 = v547.wrapping_add(2785038993u32);
    let mut v549: u32 = v548.wrapping_add(v546);
    let mut v550: u32 = v549 << 1 as u64;
    let mut v551: u32 = v550 & 729254950u32;
    let mut v552: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v553: u32 = v552 as u32;
    let mut v554: u32 = v553 << 2 as u64;
    let mut v555: u32 = v554 & 2588077160u32;
    let mut v556: u32 = v374.wrapping_sub(v555);
    let mut v557: u32 = v556.wrapping_add(1294038581u32);
    let mut v558: u32 = v549.wrapping_add(364627475u32);
    let mut v559: u32 = v558.wrapping_sub(v551);
    let mut v560: u32 = v518 ^ 2704612643u32;
    let mut v561: u32 = v513 ^ v559;
    let mut v562: u32 = v561 ^ 1470224088u32;
    let mut v563: u32 = v562.wrapping_add(v560);
    let mut v564: u32 = v369 ^ 2054945791u32;
    let mut v565: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v566: u32 = v565 as u32;
    let mut v567: u32 = v566 ^ 2878728380u32;
    let mut v568: u32 = v369 << 1 as u64;
    let mut v569: u32 = v568 & 4109891582u32;
    let mut v570: u32 = v564.wrapping_add(2240021505u32);
    let mut v571: u32 = v570.wrapping_add(v569);
    let mut v572: u32 = v571.wrapping_add(v567);
    let mut v573: u32 = v572 << 1 as u64;
    let mut v574: u32 = v573 & 2191236116u32;
    let mut v575: u32 = v572.wrapping_add(1095618058u32);
    let mut v576: u32 = v575.wrapping_sub(v574);
    let mut v577: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v578: u32 = v577 as u32;
    let mut v579: u32 = v576 ^ v578;
    let mut v580: u32 = v579 ^ 4131449041u32;
    let mut v581: u32 = v242 ^ 2783985758u32;
    let mut v582: u32 = v580.wrapping_add(v581);
    let mut v583: u32 = v582 << 1 as u64;
    let mut v584: u32 = v583 & 4203464146u32;
    let mut v585: u32 = v162 & 1221308680u32;
    let mut v586: u32 = v585 ^ 1212321800u32;
    let mut v587: u32 = v586 << 1 as u64;
    let mut v588: u32 = v587 & 2416050176u32;
    let mut v589: u32 = v586.wrapping_add(3725657824u32);
    let mut v590: u32 = v589.wrapping_sub(v588);
    let mut v591: u32 = v590 ^ 1410354052u32;
    let mut v592: u32 = v591 << 1 as u64;
    let mut v593: u32 = v592 & 345641048u32;
    let mut v594: u32 = v591.wrapping_add(239929916u32);
    let mut v595: u32 = v594.wrapping_sub(v593);
    let mut v596: u32 = v544.wrapping_add(1746583449u32);
    let mut v597: u64 = v596 as u64;
    let mut v598: u32 = v596 ^ 2458932586u32;
    let mut v599: u32 = v598.wrapping_add(1u32);
    let mut v600: u32 = v599 ^ 3723351517u32;
    let mut v601: u32 = v563.wrapping_add(v600);
    let mut v602: u32 = v599 << 1 as u64;
    let mut v603: u32 = v602 & 3151735738u32;
    let mut v604: u32 = v601.wrapping_add(v603);
    let mut v605: u32 = v604 << 1 as u64;
    let mut v606: u32 = v605.wrapping_add(1143231558u32);
    let mut v607: u32 = v606 & 2678907480u32;
    let mut v608: u64 = prefix_read_sized::<8>(ctx, v277);
    let mut v609: u32 = v608 as u32;
    let mut v610: u32 = v609 & 4294967263u32;
    let mut v611: u32 = v610 ^ 1586113414u32;
    let mut v612: u32 = v611 << 1 as u64;
    let mut v613: u32 = v612 & 172109726u32;
    let mut v614: u32 = v611.wrapping_add(86054895u32);
    let mut v615: u32 = v614.wrapping_sub(v613);
    let mut v616: u32 = v615 ^ 287643638u32;
    let mut v617: u32 = v616 << 1 as u64;
    let mut v618: u32 = v617 & 454504696u32;
    let mut v619: u32 = v616.wrapping_add(227252348u32);
    let mut v620: u32 = v619.wrapping_sub(v618);
    let mut v621: u32 = v609 & 32u32;
    let mut v622: u32 = v621 ^ 69207218u32;
    let mut v623: u32 = v622.wrapping_add(774280827u32);
    let mut v624: u32 = v582.wrapping_add(2101732073u32);
    let mut v625: u32 = v624.wrapping_sub(v584);
    let mut v626: u64 = v7
        .wrapping_add(18446744073709551328 as u64);
    let mut v627: u64 = prefix_read_sized::<4>(ctx, v626);
    let mut v628: u32 = v627 as u32;
    let mut v629: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v630: u32 = v629 as u32;
    let mut v631: u32 = v630 ^ v628;
    let mut v632: u64 = v631 as u64;
    prefix_write_sized::<8>(ctx, v366, v632);
    let mut v634: u32 = v631 ^ v625;
    let mut v635: u32 = v634 ^ 2282457163u32;
    let mut v636: u32 = v623 ^ v620;
    let mut v637: u32 = v636 ^ 3340419164u32;
    let mut v638: u32 = v635.wrapping_add(v637);
    let mut v639: u32 = v638 << 1 as u64;
    let mut v640: u32 = v639.wrapping_add(2u32);
    let mut v641: u32 = v640 & 4111297048u32;
    let mut v642: u32 = v638.wrapping_add(2055648525u32);
    let mut v643: u32 = v642.wrapping_sub(v641);
    let mut v644: u32 = v557 & 3648925440u32;
    let mut v645: u32 = v644 ^ 1658276591u32;
    let mut v646: u32 = v557 << 1 as u64;
    let mut v647: u32 = v646 & 317478912u32;
    let mut v648: u32 = v647 ^ 306202624u32;
    let mut v649: u64 = prefix_read_sized::<4>(ctx, v119);
    let mut v650: u32 = v649 as u32;
    let mut v651: u32 = v566 ^ 444960260u32;
    let mut v652: u32 = v651.wrapping_add(1u32);
    let mut v653: u32 = v652 ^ 1971055207u32;
    let mut v654: u32 = v652 << 1 as u64;
    let mut v655: u32 = v654 & 3942110414u32;
    let mut v656: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v657: u64 = prefix_read_sized::<4>(ctx, v656);
    let mut v658: u32 = v657 as u32;
    let mut v659: u32 = v578 ^ 2514371767u32;
    let mut v660: u32 = v659.wrapping_add(1u32);
    let mut v661: u32 = v660 ^ 3489065879u32;
    let mut v662: u32 = v660 << 1 as u64;
    let mut v663: u32 = v662 & 2683164462u32;
    let mut v664: u32 = v242 ^ 1567345917u32;
    let mut v665: u32 = v664.wrapping_add(1u32);
    let mut v666: u32 = v665 ^ 2375991263u32;
    let mut v667: u32 = v665 << 1 as u64;
    let mut v668: u32 = v667 & 457015230u32;
    let mut v669: u32 = v630 ^ 3979266706u32;
    let mut v670: u32 = v668.wrapping_add(v666);
    let mut v671: u32 = v670.wrapping_add(v653);
    let mut v672: u32 = v671.wrapping_add(v655);
    let mut v673: u32 = v672.wrapping_add(v661);
    let mut v674: u32 = v673.wrapping_add(v645);
    let mut v675: u32 = v674.wrapping_add(v663);
    let mut v676: u32 = v675.wrapping_add(v669);
    let mut v677: u32 = v676.wrapping_sub(v650);
    let mut v678: u32 = v677.wrapping_add(v648);
    let mut v679: u32 = v678.wrapping_add(v658);
    let mut v680: u32 = v679 << 1 as u64;
    let mut v681: u32 = v680.wrapping_add(678415208u32);
    let mut v682: u32 = v681 & 3716486216u32;
    let mut v683: u64 = prefix_read_sized::<4>(ctx, v260);
    let mut v684: u32 = v683 as u32;
    let mut v685: u32 = v684 ^ 1749430544u32;
    let mut v686: u32 = v685.wrapping_add(1u32);
    let mut v687: u32 = v686 ^ 2105467775u32;
    let mut v688: u32 = v686 << 1 as u64;
    let mut v689: u32 = v688 & 4210935550u32;
    let mut v690: u32 = v595 ^ v643;
    let mut v691: u32 = v690 ^ 4132160348u32;
    let mut v692: u32 = v687.wrapping_add(2189499521u32);
    let mut v693: u32 = v692.wrapping_add(v689);
    let mut v694: u32 = v693.wrapping_add(v691);
    let mut v695: u32 = v694 ^ 993509375u32;
    let mut v696: u32 = v694 << 1 as u64;
    let mut v697: u32 = v696 & 1987018750u32;
    let mut v698: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v699: u32 = v698 as u32;
    let mut v700: u32 = v699 ^ 3108220729u32;
    let mut v701: u32 = v700.wrapping_add(3301457921u32);
    let mut v702: u32 = v701.wrapping_add(v695);
    let mut v703: u32 = v702.wrapping_add(v697);
    let mut v704: u32 = v703 ^ 2112839407u32;
    let mut v705: u64 = prefix_read_sized::<8>(ctx, v335);
    let mut v706: u32 = v705 as u32;
    let mut v707: u32 = v706 ^ 1935547933u32;
    let mut v708: u32 = v703 << 1 as u64;
    let mut v709: u32 = v708 & 4225678814u32;
    let mut v710: u32 = v707.wrapping_add(2182127889u32);
    let mut v711: u32 = v710.wrapping_add(v704);
    let mut v712: u32 = v711.wrapping_add(v709);
    let mut v713: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v714: u64 = prefix_read_sized::<4>(ctx, v713);
    let mut v715: u32 = v712 ^ 1870163955u32;
    let mut v716: u32 = v712 << 1 as u64;
    let mut v717: u32 = v716 & 3740327910u32;
    let mut v718: u32 = v596 ^ 2860948635u32;
    let mut v719: u32 = v718.wrapping_add(1u32);
    let mut v720: u32 = v719 ^ 4013281004u32;
    let mut v721: u32 = v719 << 1 as u64;
    let mut v722: u32 = v721 & 3731594712u32;
    let mut v723: u32 = v604.wrapping_add(1911069519u32);
    let mut v724: u32 = v723.wrapping_sub(v607);
    let mut v725: u64 = v724 as u64;
    prefix_write_sized::<8>(ctx, v432, v725);
    let mut v727: u32 = v724 ^ 1708794217u32;
    let mut v728: u32 = v727.wrapping_add(1u32);
    let mut v729: u32 = v728 ^ 1341835707u32;
    let mut v730: u32 = v728 << 1 as u64;
    let mut v731: u32 = v730 & 2683671414u32;
    let mut v732: u32 = v722.wrapping_add(v720);
    let mut v733: u32 = v732.wrapping_add(v729);
    let mut v734: u32 = v733.wrapping_add(v731);
    let mut v735: u32 = v734.wrapping_add(v715);
    let mut v736: u32 = v735.wrapping_add(v717);
    let mut v737: u32 = v736 << 1 as u64;
    let mut v738: u32 = v737.wrapping_add(581824204u32);
    let mut v739: u32 = v738 & 1018204608u32;
    let mut v740: u32 = v679.wrapping_add(2197450712u32);
    let mut v741: u32 = v740.wrapping_sub(v682);
    let mut v742: u64 = prefix_read_sized::<8>(ctx, v277);
    let mut v743: u32 = v742 as u32;
    let mut v744: u32 = v743 ^ 950117053u32;
    let mut v745: u32 = v744.wrapping_add(1u32);
    let mut v746: u32 = v745 ^ 2671697790u32;
    let mut v747: u32 = v741 ^ v628;
    let mut v748: u32 = v747 ^ 3067070482u32;
    let mut v749: u32 = v745 << 1 as u64;
    let mut v750: u32 = v749 & 1048428284u32;
    let mut v751: u32 = v746.wrapping_add(1623269506u32);
    let mut v752: u32 = v751.wrapping_add(v750);
    let mut v753: u32 = v752.wrapping_add(v748);
    let mut v754: u32 = v753 << 1 as u64;
    let mut v755: u32 = v754 & 2814106542u32;
    let mut v756: u64 = prefix_read_sized::<8>(ctx, v211);
    let mut v757: u64 = v756 & (4294967295 as u64);
    let mut v758: u64 = v757 ^ (571673832 as u64);
    let mut v759: u64 = v758 << 1 as u64;
    let mut v760: u64 = v759 & (2370246652 as u64);
    let mut v761: u64 = v758.wrapping_sub(v760);
    let mut v762: u32 = v761 as u32;
    let mut v763: u32 = v762.wrapping_add(1185123327u32);
    let mut v764: u32 = v566 & 4294934527u32;
    let mut v765: u32 = v764 ^ 2686657753u32;
    let mut v766: u32 = v765 << 1 as u64;
    let mut v767: u32 = v766 & 2960309744u32;
    let mut v768: u32 = v765.wrapping_add(3627671288u32);
    let mut v769: u32 = v768.wrapping_sub(v767);
    let mut v770: u32 = v769 ^ 70639355u32;
    let mut v771: u32 = v770 << 1 as u64;
    let mut v772: u32 = v771 & 3236708302u32;
    let mut v773: u32 = v770.wrapping_add(1618354151u32);
    let mut v774: u32 = v773.wrapping_sub(v772);
    let mut v775: u64 = v774 as u64;
    let mut v776: u32 = v753.wrapping_add(1407053271u32);
    let mut v777: u32 = v776.wrapping_sub(v755);
    prefix_write_sized::<8>(ctx, v82, v163);
    let mut v779: u32 = v162 ^ v684;
    let mut v780: u64 = v779 as u64;
    prefix_write_sized::<8>(ctx, v372, v780);
    let mut v782: u32 = v779 ^ v777;
    let mut v783: u32 = v782 ^ 4076893347u32;
    let mut v784: u32 = v699 ^ 1726058432u32;
    let mut v785: u32 = v783.wrapping_add(v784);
    let mut v786: u32 = v785 ^ 927940575u32;
    let mut v787: u32 = v706 ^ 910261354u32;
    let mut v788: u32 = v785 << 1 as u64;
    let mut v789: u32 = v788 & 1855881150u32;
    let mut v790: u32 = v787.wrapping_add(3367026721u32);
    let mut v791: u32 = v790.wrapping_add(v786);
    let mut v792: u32 = v791.wrapping_add(v789);
    let mut v793: u32 = v792 ^ 712243871u32;
    let mut v794: u32 = v792 << 1 as u64;
    let mut v795: u32 = v794 & 1424487742u32;
    prefix_write_sized::<8>(ctx, v238, v597);
    let mut v797: u32 = v596 ^ 367480356u32;
    let mut v798: u32 = v793.wrapping_add(v797);
    let mut v799: u32 = v798.wrapping_add(v795);
    let mut v800: u32 = v799 << 1 as u64;
    let mut v801: u32 = v800.wrapping_add(186124994u32);
    let mut v802: u32 = v801 & 450827422u32;
    let mut v803: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v804: u64 = prefix_read_sized::<8>(ctx, v803);
    let mut v805: u32 = v804 as u32;
    let mut v806: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v805 as u64
    } else {
        (v805 as u64)
            << (16 as u64 & 31 as u64)
            | v805 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v807: u64 = v806 as u64;
    prefix_write_sized::<8>(ctx, v803, v807);
    let mut v809: u64 = v705 & (4294967295 as u64);
    let mut v810: u64 = v809 ^ (2433320564 as u64);
    let mut v811: u64 = v810
        .wrapping_add(3951874355 as u64);
    let mut v812: u64 = v811 & (4294967295 as u64);
    let mut v813: u64 = v812 ^ (3212300279 as u64);
    prefix_write_sized::<8>(ctx, v421, v810);
    let mut v815: u64 = v810 << 1 as u64;
    let mut v816: u64 = v815
        .wrapping_add(1461297766 as u64);
    let mut v817: u64 = v816 & (2129633262 as u64);
    let mut v818: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v819: u64 = v818 & (4246329317 as u64);
    let mut v820: u64 = v819 ^ (3422513946 as u64);
    let mut v821: u32 = v818 as u32;
    let mut v822: u32 = v821 << 1 as u64;
    let mut v823: u64 = v822 as u64;
    let mut v824: u64 = v7
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<4>(ctx, v824, v823);
    let mut v826: u32 = v822 & 4195495882u32;
    let mut v827: u32 = v826 ^ 1744841162u32;
    let mut v828: u64 = v827 as u64;
    let mut v829: u32 = v714 as u32;
    let mut v830: u32 = 45704u32.wrapping_sub(v829);
    let mut v831: u32 = v830 & 32768u32;
    let mut v832: u32 = v831.wrapping_mul(3u32);
    let mut v833: u64 = v832 as u64;
    let mut v834: u32 = v736.wrapping_add(1873756230u32);
    let mut v835: u32 = v834.wrapping_sub(v739);
    let mut v836: u64 = v835 as u64;
    prefix_write_sized::<8>(ctx, v713, v836);
    let mut v838: u32 = v763 & 3608781414u32;
    let mut v839: u32 = v838 ^ 1176569571u32;
    let mut v840: u64 = v839 as u64;
    let mut v841: u32 = v763 << 1 as u64;
    let mut v842: u32 = v841 & 2922529988u32;
    let mut v843: u32 = v842 ^ 1946024763u32;
    let mut v844: u64 = v843 as u64;
    let mut v845: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v846: u64 = v845 & (947306770 as u64);
    let mut v847: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v848: u64 = prefix_read_sized::<8>(ctx, v847);
    let mut v849: u64 = v848 & (1348731396 as u64);
    let mut v850: u64 = v849 ^ (1348469248 as u64);
    let mut v851: u32 = v799.wrapping_add(3808137136u32);
    let mut v852: u32 = v851.wrapping_sub(v802);
    let mut v853: u64 = v852 as u64;
    prefix_write_sized::<8>(ctx, v656, v853);
    let mut v855: u8 = ((v831 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v856: u32 = (v831 as u64 >> 14 as u64)
        as u32;
    let mut v857: u32 = (if v855 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v858: u32 = v857 | v856;
    let mut v859: u64 = v7
        .wrapping_add(18446744073709551032 as u64);
    let mut v860: u64 = prefix_read_sized::<4>(ctx, v859);
    let mut v861: u32 = v860 as u32;
    let mut v862: u32 = v858.wrapping_add(v861);
    let mut v863: u64 = v862 as u64;
    let mut v864: u32 = (v831 as u64 >> 15 as u64)
        as u32;
    let mut v865: u32 = v864 ^ 1u32;
    let mut v866: u32 = v865.wrapping_add(v861);
    let mut v867: u64 = v866 as i32 as u64;
    let mut v868: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v869: u64 = v867 << 2 as u64;
    let mut v870: u64 = v868.wrapping_add(v869);
    let mut v871: u64 = prefix_read_sized::<4>(ctx, v870);
    let mut v872: u64 = v871 << 32 as u64;
    let mut v873: u64 = (v872 as i64 >> 32 as u64)
        as u64;
    let mut v874: u64 = p1
        .wrapping_add(2495118 as u64);
    let mut v875: u64 = v873.wrapping_add(v874);
    let mut v876: u8 = ((v875 < v873) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v877: u64 = (18446744073707056497 as u64)
        .wrapping_sub(p1);
    let mut v878: u64 = v877 ^ v873;
    let mut v879: u64 = v875 ^ v873;
    let mut v880: u64 = v879 & v878;
    let mut v881: u8 = ((v875 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v882: u8 = v875 as u8;
    let mut v883: u8 = (v882 as u64 >> 4 as u64)
        as u8;
    let mut v884: u8 = v883 ^ v882;
    let mut v885: u8 = (v884 as u64 >> 2 as u64)
        as u8;
    let mut v886: u8 = v885 ^ v884;
    let mut v887: u8 = (v886 as u64 >> 1 as u64)
        as u8;
    let mut v888: u8 = v887 ^ v886;
    *p0 = v875;
    *v0 = v874;
    *v1 = v775;
    *v2 = v850;
    *v3 = v833;
    *v4 = v846;
    *v6 = v7;
    *v8 = v9;
    *v10 = v844;
    *v12 = v817;
    *v14 = v828;
    *v16 = 633274748 as u64;
    *v18 = v820;
    *v20 = v813;
    *v21 = v840;
    *v23 = v863;
    let mut v905: u8 = v888 << 2 as u64;
    let mut v906: u8 = v905 & 4u8;
    let mut v907: u8 = v876;
    let mut v908: u8 = v906 | v907;
    let mut v909: u8 = v908 ^ 4u8;
    let mut v910: u64 = v909 as u64;
    let mut v911: u64 = (if v881 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v912: u64 = v875 >> 56 as u64;
    let mut v913: u64 = v912 & (128 as u64);
    let mut v914: u64 = v880 >> 52 as u64;
    let mut v915: u64 = v914 & (2048 as u64);
    let mut v916: u64 = v913 | v911;
    let mut v917: u64 = v916 | v915;
    let mut v918: u64 = v917 | v910;
    *v24 = v918;
    *v25 = 2245 as u64;
    let mut v921: u64 = v875.wrapping_sub(p1);
    return v921;
}
pub(crate) unsafe fn temari_spc_prefix_material_26213a(ctx: *mut super::prefix_context, 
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
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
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
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v31: u64 = v27 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v30, v31);
    let mut v33: u64 = v19 ^ v2;
    let mut v34: u32 = v33 as u32;
    let mut v35: u64 = v9
        .wrapping_add(18446744073709551440 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37 & 4048255954u32;
    let mut v39: u32 = v38 ^ 290025538u32;
    let mut v40: u32 = v39 << 1 as u64;
    let mut v41: u32 = v40 & 9585412u32;
    let mut v42: u32 = v39.wrapping_add(216901026u32);
    let mut v43: u32 = v42.wrapping_sub(v41);
    let mut v44: u32 = v43 ^ 75113858u32;
    let mut v45: u32 = v44 << 1 as u64;
    let mut v46: u32 = v45 & 1984691644u32;
    let mut v47: u32 = v44.wrapping_add(992345823u32);
    let mut v48: u32 = v47.wrapping_sub(v46);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<4>(ctx, v50, v49);
    let mut v52: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u32 = v53 as u32;
    let mut v57: u64 = v55 ^ v53;
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = v58 ^ 1235732261u32;
    let mut v60: u32 = v34 ^ 1288299948u32;
    let mut v61: u32 = v59.wrapping_add(v60);
    let mut v62: u32 = v7 as u32;
    let mut v63: u32 = v62 ^ 3348101371u32;
    let mut v64: u32 = v4 as u32;
    let mut v65: u32 = v63.wrapping_add(v64);
    let mut v66: u64 = v9
        .wrapping_add(18446744073709551400 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68 & 3256399166u32;
    let mut v70: u32 = v69 ^ 1094784585u32;
    let mut v71: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u32 = v72 as u32;
    let mut v74: u32 = v73 & 2217822812u32;
    let mut v75: u32 = v74 ^ 2147481583u32;
    let mut v76: u32 = v21 as u32;
    let mut v77: u32 = v17 as u32;
    let mut v78: u32 = v61 ^ 2147325663u32;
    let mut v79: u32 = v61 << 1 as u64;
    let mut v80: u32 = v79 & 4294651326u32;
    let mut v81: u32 = v65.wrapping_add(v77);
    let mut v82: u32 = v81.wrapping_add(v76);
    let mut v83: u32 = v82.wrapping_add(v70);
    let mut v84: u32 = v83.wrapping_add(v75);
    let mut v85: u32 = v84.wrapping_add(v78);
    let mut v86: u32 = v85.wrapping_add(v80);
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87.wrapping_add(506313166u32);
    let mut v89: u32 = v88 & 2735162338u32;
    let mut v90: u32 = v86.wrapping_add(3768221400u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u32 = v93 as u32;
    let mut v95: u32 = v94 ^ 919486125u32;
    let mut v96: u64 = v9
        .wrapping_add(18446744073709551280 as u64);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = v91 ^ v98;
    let mut v100: u32 = v99 ^ 3998544370u32;
    let mut v101: u32 = v100.wrapping_add(v95);
    let mut v102: u32 = v101 ^ 4160728575u32;
    let mut v103: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v104: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105 ^ 2273958029u32;
    let mut v107: u32 = v102.wrapping_add(v106);
    let mut v108: u32 = v101 << 1 as u64;
    let mut v109: u32 = v108 & 4026489854u32;
    let mut v110: u32 = v107.wrapping_add(v109);
    let mut v111: u32 = v110 << 1 as u64;
    let mut v112: u32 = v111.wrapping_add(268477442u32);
    let mut v113: u32 = v112 & 672926864u32;
    let mut v114: u32 = v110.wrapping_add(470702153u32);
    let mut v115: u32 = v114.wrapping_sub(v113);
    let mut v116: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u32 = v117 as u32;
    let mut v119: u32 = v115 ^ v118;
    let mut v120: u32 = v37 ^ 347721459u32;
    let mut v121: u32 = v119 ^ 1052207204u32;
    let mut v122: u32 = v121 & v120;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 1767242898u32;
    let mut v125: u32 = v122.wrapping_sub(v124);
    let mut v126: u32 = v125 << 1 as u64;
    let mut v127: u32 = v126.wrapping_add(1767242898u32);
    let mut v128: u32 = v127 ^ 1409368909u32;
    let mut v129: u32 = v119 ^ v37;
    let mut v130: u32 = v129 ^ 2853086871u32;
    let mut v131: u32 = v127 << 1 as u64;
    let mut v132: u32 = v131 & 2057928636u32;
    let mut v133: u32 = v132 ^ 1386838308u32;
    let mut v134: u32 = v130.wrapping_add(3266002977u32);
    let mut v135: u32 = v134.wrapping_add(v128);
    let mut v136: u32 = v135.wrapping_add(v133);
    let mut v137: u32 = v23 as u32;
    let mut v138: u32 = v15 as u32;
    let mut v139: u32 = v136 ^ 4156551071u32;
    let mut v140: u32 = v136 & 4156551071u32;
    let mut v141: u64 = v140 as u64;
    let mut v142: u32 = v25 as u32;
    let mut v143: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v144: u64 = prefix_read_sized::<8>(ctx, v143);
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v145 ^ 1268500831u32;
    let mut v147: u32 = v146.wrapping_add(1u32);
    let mut v148: u32 = v13 as u32;
    let mut v149: u32 = v147 ^ 1875378139u32;
    let mut v150: u32 = v138.wrapping_add(v148);
    let mut v151: u32 = v150.wrapping_add(v137);
    let mut v152: u32 = v151.wrapping_add(v142);
    let mut v153: u32 = v152.wrapping_add(v139);
    let mut v154: u64 = v153 as u64;
    let mut v155: u64 = v141 << 1 as u64;
    let mut v156: u32 = v155 as u32;
    let mut v157: u32 = v153.wrapping_add(v156);
    let mut v158: u64 = v154
        .wrapping_add(1 as u64);
    let mut v159: u64 = v158.wrapping_add(v155);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v157 << 1 as u64;
    let mut v162: u32 = v161.wrapping_add(290420684u32);
    let mut v163: u32 = v162 & 536203978u32;
    let mut v164: u32 = v160.wrapping_add(1487054154u32);
    let mut v165: u32 = v164.wrapping_sub(v163);
    let mut v166: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v167: u64 = prefix_read_sized::<8>(ctx, v166);
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = v168 ^ 3956742526u32;
    let mut v170: u32 = v169.wrapping_add(1u32);
    let mut v171: u32 = v170 ^ 1072611321u32;
    let mut v172: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v173: u32 = v147 << 1 as u64;
    let mut v174: u32 = v173 & 3750756278u32;
    let mut v175: u32 = v170 << 1 as u64;
    let mut v176: u32 = v175 & 2145222642u32;
    let mut v177: u32 = v172 as u32;
    let mut v178: u32 = v177 ^ 1578459633u32;
    let mut v179: u32 = v56.wrapping_add(1346977836u32);
    let mut v180: u32 = v179.wrapping_add(v149);
    let mut v181: u32 = v180.wrapping_add(v178);
    let mut v182: u32 = v181.wrapping_add(v174);
    let mut v183: u32 = v182.wrapping_add(v171);
    let mut v184: u32 = v183.wrapping_add(v176);
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 1823413416u32;
    let mut v187: u32 = v184.wrapping_add(911706708u32);
    let mut v188: u32 = v187.wrapping_sub(v186);
    let mut v189: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v190: u64 = prefix_read_sized::<8>(ctx, v189);
    let mut v191: u32 = v190 as u32;
    let mut v192: u32 = v191 ^ 1311076012u32;
    let mut v193: u64 = v9
        .wrapping_add(18446744073709551416 as u64);
    let mut v194: u64 = prefix_read_sized::<8>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v165 ^ v195;
    let mut v197: u32 = v196 ^ 273117424u32;
    let mut v198: u32 = v197.wrapping_add(v192);
    let mut v199: u32 = v195 << 1 as u64;
    let mut v200: u32 = v199 ^ 2317980214u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 165742744u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203.wrapping_add(82871373u32);
    let mut v205: u32 = v168 & 1986383981u32;
    let mut v206: u32 = v205 ^ 572637225u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 2227208408u32;
    let mut v209: u32 = v206.wrapping_add(1256875518u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u32 = v210 ^ 242906619u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 310935834u32;
    let mut v214: u32 = v211.wrapping_add(155476111u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v98 ^ 1439549838u32;
    let mut v217: u32 = v216.wrapping_add(1u32);
    let mut v218: u32 = v217 ^ 4275565292u32;
    let mut v219: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v220: u64 = prefix_read_sized::<8>(ctx, v219);
    let mut v221: u32 = v220 as u32;
    let mut v222: u32 = v188 ^ v221;
    let mut v223: u32 = v222 ^ 2481262089u32;
    let mut v224: u32 = v217 << 1 as u64;
    let mut v225: u32 = v224 & 4256163288u32;
    let mut v226: u32 = v225.wrapping_add(v218);
    let mut v227: u32 = v226.wrapping_add(v223);
    let mut v228: u32 = v227 << 1 as u64;
    let mut v229: u32 = v228.wrapping_add(38804008u32);
    let mut v230: u32 = v229 & 1431081816u32;
    let mut v231: u32 = v198 ^ 2141388671u32;
    let mut v232: u64 = v9
        .wrapping_add(18446744073709551384 as u64);
    let mut v233: u64 = prefix_read_sized::<8>(ctx, v232);
    let mut v234: u32 = v233 as u32;
    let mut v235: u32 = v234 ^ 3056833181u32;
    let mut v236: u32 = v198 << 1 as u64;
    let mut v237: u32 = v236 & 4282777342u32;
    let mut v238: u32 = v235.wrapping_add(2153578625u32);
    let mut v239: u32 = v238.wrapping_add(v231);
    let mut v240: u32 = v239.wrapping_add(v237);
    let mut v241: u32 = v234 ^ v191;
    let mut v242: u64 = v241 as u64;
    let mut v243: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v244: u64 = prefix_read_sized::<8>(ctx, v243);
    let mut v245: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v245, v242);
    let mut v247: u32 = v244 as u32;
    let mut v248: u32 = v241 ^ v247;
    let mut v249: u64 = v248 as u64;
    let mut v250: u32 = v240 ^ 4294803391u32;
    let mut v251: u32 = v248 ^ 3271488246u32;
    let mut v252: u32 = v250.wrapping_add(v251);
    let mut v253: u32 = v240 << 1 as u64;
    let mut v254: u32 = v253 & 4294639486u32;
    let mut v255: u32 = v252.wrapping_add(v254);
    let mut v256: u32 = v255 << 1 as u64;
    let mut v257: u32 = v256.wrapping_add(327810u32);
    let mut v258: u32 = v257 & 3080558290u32;
    let mut v259: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v260: u64 = prefix_read_sized::<8>(ctx, v259);
    let mut v261: u32 = v260 as u32;
    let mut v262: u32 = v261 & 1507071162u32;
    let mut v263: u32 = v262 ^ 1652390871u32;
    let mut v264: u64 = v9
        .wrapping_add(18446744073709550624 as u64);
    let mut v265: u64 = prefix_read_sized::<8>(ctx, v264);
    let mut v266: u32 = v265 as u32;
    let mut v267: u32 = v266 & 2728929604u32;
    let mut v268: u32 = v267 ^ 570427456u32;
    let mut v269: u32 = v227.wrapping_add(734942912u32);
    let mut v270: u32 = v269.wrapping_sub(v230);
    let mut v271: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v272: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v273: u64 = v271 ^ v272;
    let mut v274: u32 = v273 as u32;
    let mut v275: u32 = v270 ^ v274;
    let mut v276: u32 = v275 ^ 2482755879u32;
    let mut v277: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v278: u32 = v277 as u32;
    let mut v279: u32 = v278 ^ 790888010u32;
    let mut v280: u32 = v276.wrapping_add(v279);
    let mut v281: u32 = v280 << 1 as u64;
    let mut v282: u32 = v281 & 1217668246u32;
    let mut v283: u32 = v280.wrapping_add(608834123u32);
    let mut v284: u32 = v283.wrapping_sub(v282);
    let mut v285: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = v195 ^ 1158990107u32;
    let mut v288: u32 = v284 ^ v286;
    let mut v289: u32 = v288 ^ 1459318580u32;
    let mut v290: u32 = v263.wrapping_add(2357362713u32);
    let mut v291: u32 = v290.wrapping_add(v268);
    let mut v292: u32 = v291.wrapping_add(v289);
    let mut v293: u32 = v292 ^ 4242208111u32;
    let mut v294: u32 = v292 << 1 as u64;
    let mut v295: u32 = v294 & 4189448926u32;
    let mut v296: u32 = v287.wrapping_add(4257572606u32);
    let mut v297: u32 = v296 ^ 104891392u32;
    let mut v298: u32 = v191 & 487957459u32;
    let mut v299: u32 = v298 ^ 2968189590u32;
    let mut v300: u32 = v287 << 1 as u64;
    let mut v301: u32 = v300.wrapping_add(4220177916u32);
    let mut v302: u32 = v301 & 4085184510u32;
    let mut v303: u32 = v191 << 1 as u64;
    let mut v304: u32 = v303 & 975767332u32;
    let mut v305: u32 = v304 ^ 438829568u32;
    let mut v306: u32 = v204 & 4220177916u32;
    let mut v307: u32 = v306 ^ 2112584690u32;
    let mut v308: u32 = v248 ^ 1540258000u32;
    let mut v309: u64 = v308 as u64;
    prefix_write_sized::<4>(ctx, v264, v309);
    let mut v311: u32 = v203 << 1 as u64;
    let mut v312: u32 = v311.wrapping_add(165742746u32);
    let mut v313: u32 = v312 & 4061502328u32;
    let mut v314: u32 = v313 ^ 67608u32;
    let mut v315: u32 = v255.wrapping_add(1540443050u32);
    let mut v316: u32 = v315.wrapping_sub(v258);
    let mut v317: u64 = v316 as u64;
    let mut v318: u32 = v234 ^ 2663298756u32;
    let mut v319: u32 = v221 ^ 312942084u32;
    let mut v320: u32 = v319.wrapping_add(1u32);
    let mut v321: u32 = v320 ^ 812580841u32;
    let mut v322: u64 = prefix_read_sized::<4>(ctx, v143);
    let mut v323: u32 = v322 as u32;
    let mut v324: u32 = v215 ^ v323;
    let mut v325: u32 = v324 ^ 2012016765u32;
    let mut v326: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v327: u32 = v326 as u32;
    let mut v328: u32 = v327 ^ 2580671088u32;
    let mut v329: u32 = v328.wrapping_add(v325);
    let mut v330: u32 = v329 ^ 1607438763u32;
    let mut v331: u32 = v329 << 1 as u64;
    let mut v332: u32 = v331 & 3214877526u32;
    let mut v333: u32 = v320 << 1 as u64;
    let mut v334: u32 = v333 & 1625161682u32;
    let mut v335: u32 = v334.wrapping_add(v321);
    let mut v336: u32 = v335.wrapping_add(v330);
    let mut v337: u32 = v336.wrapping_add(v332);
    let mut v338: u32 = v337 << 1 as u64;
    let mut v339: u32 = v338.wrapping_add(528669912u32);
    let mut v340: u32 = v339 & 589838974u32;
    let mut v341: u32 = v337.wrapping_sub(v340);
    let mut v342: u32 = v341.wrapping_add(2169867179u32);
    let mut v343: u32 = v221 & 3933282721u32;
    let mut v344: u32 = v343 ^ 571548833u32;
    let mut v345: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v346: u64 = prefix_read_sized::<4>(ctx, v345);
    let mut v347: u32 = v346 as u32;
    let mut v348: u32 = v347 & 3504358210u32;
    let mut v349: u32 = v348 ^ 3219111613u32;
    let mut v350: u64 = v349 as u64;
    let mut v351: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v352: u32 = v351 as u32;
    let mut v353: u32 = v352 ^ 1157336038u32;
    let mut v354: u32 = v342 ^ 294919487u32;
    let mut v355: u32 = v354 & v353;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 1587258514u32;
    let mut v358: u32 = v355.wrapping_sub(v357);
    let mut v359: u32 = v358 << 1 as u64;
    let mut v360: u32 = v359.wrapping_add(1587258514u32);
    let mut v361: u32 = v360 ^ 3898438256u32;
    let mut v362: u32 = v360 << 1 as u64;
    let mut v363: u32 = v362 & 1838001604u32;
    let mut v364: u32 = v363 ^ 755304708u32;
    prefix_write_sized::<8>(ctx, v243, v249);
    let mut v366: u32 = v248 ^ 174336883u32;
    let mut v367: u32 = v299.wrapping_add(3245976381u32);
    let mut v368: u32 = v367.wrapping_add(v305);
    let mut v369: u32 = v368.wrapping_add(v297);
    let mut v370: u32 = v369.wrapping_add(v318);
    let mut v371: u32 = v370.wrapping_sub(v302);
    let mut v372: u32 = v371.wrapping_add(v366);
    let mut v373: u32 = v372.wrapping_add(v307);
    let mut v374: u32 = v373.wrapping_add(v314);
    let mut v375: u32 = v374.wrapping_add(v293);
    let mut v376: u32 = v375.wrapping_add(v295);
    prefix_write_sized::<8>(ctx, v52, v317);
    let mut v378: u32 = v316 ^ 2452575307u32;
    let mut v379: u32 = v378.wrapping_add(1u32);
    let mut v380: u32 = v327 ^ 275432998u32;
    let mut v381: u32 = v168 ^ 1815925172u32;
    let mut v382: u32 = v380.wrapping_add(v381);
    let mut v383: u32 = v376 ^ 4202673560u32;
    let mut v384: u32 = v376 << 1 as u64;
    let mut v385: u32 = v384 & 4110379824u32;
    let mut v386: u32 = v385.wrapping_add(v383);
    let mut v387: u32 = v379 ^ 4043010040u32;
    let mut v388: u32 = v379 & 4043010040u32;
    let mut v389: u64 = v388 as u64;
    prefix_write_sized::<8>(ctx, v345, v389);
    let mut v391: u32 = v386.wrapping_add(v387);
    let mut v392: u64 = v391 as u64;
    prefix_write_sized::<8>(ctx, v50, v392);
    let mut v394: u32 = v382 ^ 2128214783u32;
    let mut v395: u32 = v342 ^ v352;
    let mut v396: u32 = v395 ^ 1433376473u32;
    let mut v397: u32 = v396.wrapping_add(1228482846u32);
    let mut v398: u32 = v397.wrapping_add(v361);
    let mut v399: u32 = v398.wrapping_add(v364);
    let mut v400: u32 = v399 << 1 as u64;
    let mut v401: u32 = v400 & 2178088700u32;
    let mut v402: u32 = v399.wrapping_add(1089044350u32);
    let mut v403: u32 = v402.wrapping_sub(v401);
    let mut v404: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v405: u32 = v404 as u32;
    let mut v406: u32 = v405 ^ 985879018u32;
    let mut v407: u32 = v406.wrapping_add(1u32);
    let mut v408: u32 = v407 ^ 4015521695u32;
    let mut v409: u32 = v382 << 1 as u64;
    let mut v410: u32 = v409 & 4256429566u32;
    let mut v411: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v412: u32 = v411 as u32;
    let mut v413: u32 = v412 ^ 3299674761u32;
    let mut v414: u32 = v413.wrapping_add(1u32);
    let mut v415: u32 = v414 ^ 2933317407u32;
    let mut v416: u32 = v394.wrapping_add(v344);
    let mut v417: u32 = v416.wrapping_add(v349);
    let mut v418: u32 = v417.wrapping_add(v410);
    let mut v419: u32 = v418 << 1 as u64;
    let mut v420: u32 = v419.wrapping_add(4266263044u32);
    let mut v421: u32 = v420 & 3121076968u32;
    let mut v422: u32 = v418.wrapping_add(3693670006u32);
    let mut v423: u32 = v422.wrapping_sub(v421);
    let mut v424: u64 = v423 as u64;
    let mut v425: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v426: u32 = v425 as u32;
    let mut v427: u32 = v403 ^ v426;
    let mut v428: u32 = v427 ^ 2100157084u32;
    let mut v429: u32 = v414 << 1 as u64;
    let mut v430: u32 = v429 & 1571667518u32;
    let mut v431: u32 = v415.wrapping_add(1361649889u32);
    let mut v432: u32 = v431.wrapping_add(v430);
    let mut v433: u32 = v432.wrapping_add(v428);
    let mut v434: u32 = v433 ^ 2130558841u32;
    let mut v435: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v436: u32 = v435 as u32;
    let mut v437: u32 = v436 ^ 2455354792u32;
    let mut v438: u32 = v437.wrapping_add(1u32);
    let mut v439: u32 = v438 ^ 1274994687u32;
    let mut v440: u32 = v433 << 1 as u64;
    let mut v441: u32 = v440 & 4261117682u32;
    let mut v442: u64 = prefix_read_sized::<8>(ctx, v259);
    let mut v443: u32 = v442 as u32;
    let mut v444: u32 = v443 ^ 3681474483u32;
    let mut v445: u32 = v407 << 1 as u64;
    let mut v446: u32 = v445 & 3736076094u32;
    let mut v447: u32 = v438 << 1 as u64;
    let mut v448: u32 = v447 & 2549989374u32;
    let mut v449: u32 = v408.wrapping_add(1168859369u32);
    let mut v450: u32 = v449.wrapping_add(v446);
    let mut v451: u32 = v450.wrapping_add(v444);
    let mut v452: u32 = v451.wrapping_add(v439);
    let mut v453: u32 = v452.wrapping_add(v448);
    let mut v454: u32 = v453.wrapping_add(v434);
    let mut v455: u32 = v454.wrapping_add(v441);
    let mut v456: u32 = v455 << 1 as u64;
    let mut v457: u32 = v456 & 868539356u32;
    let mut v458: u32 = v455.wrapping_add(434269678u32);
    let mut v459: u32 = v458.wrapping_sub(v457);
    let mut v460: u64 = prefix_read_sized::<8>(ctx, v189);
    let mut v461: u32 = v460 as u32;
    let mut v462: u32 = v461 ^ 201820938u32;
    let mut v463: u32 = v462.wrapping_add(1u32);
    let mut v464: u32 = v463 ^ 3805730635u32;
    let mut v465: u64 = prefix_read_sized::<4>(ctx, v193);
    let mut v466: u32 = v465 as u32;
    let mut v467: u32 = v459 ^ v466;
    let mut v468: u32 = v467 ^ 1442721368u32;
    let mut v469: u32 = v463 << 1 as u64;
    let mut v470: u32 = v469 & 3316493974u32;
    let mut v471: u32 = v464.wrapping_add(489236661u32);
    let mut v472: u32 = v471.wrapping_add(v470);
    let mut v473: u32 = v472.wrapping_add(v468);
    let mut v474: u32 = v473 ^ 1269279327u32;
    let mut v475: u32 = v473 << 1 as u64;
    let mut v476: u32 = v475 & 2538558654u32;
    let mut v477: u32 = v476.wrapping_add(v474);
    let mut v478: u32 = v477.wrapping_add(72897953u32);
    let mut v479: u32 = v478 & 134217728u32;
    let mut v480: u64 = v479 as u64;
    let mut v481: u32 = v234 ^ 239618080u32;
    let mut v482: u32 = v221 & 2202971324u32;
    let mut v483: u32 = v482 ^ 4026061378u32;
    let mut v484: u64 = v483 as u64;
    let mut v485: u32 = v482 << 1 as u64;
    let mut v486: u32 = v485 ^ 809336u32;
    let mut v487: u64 = v486 as u64;
    let mut v488: u32 = v477.wrapping_add(3025687969u32);
    let mut v489: u32 = v488 & 4160749567u32;
    let mut v490: u32 = v488 << 1 as u64;
    let mut v491: u32 = v490 & 4017637814u32;
    let mut v492: u32 = v489.wrapping_add(2008818907u32);
    let mut v493: u32 = v492.wrapping_sub(v491);
    let mut v494: u64 = v493 as u64;
    let mut v495: u32 = v479 & v481;
    let mut v496: u8 = ((v495 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v497: u64 = v496 as u64;
    let mut v498: u32 = (v495 as u64 >> 27 as u64)
        as u32;
    let mut v499: u32 = v498 ^ 1u32;
    let mut v500: u32 = v499.wrapping_mul(101u32);
    let mut v501: u32 = (if v496 as i32 != 0 {
        0 as u64
    } else {
        8 as u64
    }) as u32;
    let mut v502: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v503: u32 = v502 as u32;
    let mut v504: u32 = v501.wrapping_add(v503);
    let mut v505: u32 = v504.wrapping_add(v500);
    let mut v506: u64 = v505 as u64;
    let mut v507: u32 = v499.wrapping_add(v503);
    let mut v508: u64 = v507 as i32 as u64;
    let mut v509: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v510: u64 = v508 << 2 as u64;
    let mut v511: u64 = v510.wrapping_add(v509);
    let mut v512: u64 = prefix_read_sized::<4>(ctx, v511);
    let mut v513: u64 = v512 << 32 as u64;
    let mut v514: u64 = (v513 as i64 >> 32 as u64)
        as u64;
    let mut v515: u64 = p1
        .wrapping_add(2498874 as u64);
    let mut v516: u64 = v514.wrapping_add(v515);
    let mut v517: u8 = ((v516 < v514) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v518: u64 = (18446744073707052741 as u64)
        .wrapping_sub(p1);
    let mut v519: u64 = v518 ^ v514;
    let mut v520: u64 = v516 ^ v514;
    let mut v521: u64 = v520 & v519;
    let mut v522: u8 = ((v516 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v523: u8 = v516 as u8;
    let mut v524: u8 = (v523 as u64 >> 4 as u64)
        as u8;
    let mut v525: u8 = v524 ^ v523;
    let mut v526: u8 = (v525 as u64 >> 2 as u64)
        as u8;
    let mut v527: u8 = v526 ^ v525;
    let mut v528: u8 = (v527 as u64 >> 1 as u64)
        as u8;
    let mut v529: u8 = v528 ^ v527;
    *p0 = v509;
    *v0 = v480;
    *v1 = v516;
    *v3 = v506;
    *v5 = v509;
    *v6 = v497;
    *v8 = v9;
    *v10 = v11;
    *v12 = v494;
    *v14 = v424;
    *v16 = v484;
    *v18 = v233;
    *v20 = v487;
    *v22 = v350;
    *v24 = v351;
    *v26 = v317;
    let mut v546: u8 = v529 << 2 as u64;
    let mut v547: u8 = v546 & 4u8;
    let mut v548: u8 = v517;
    let mut v549: u8 = v547 | v548;
    let mut v550: u8 = v549 ^ 4u8;
    let mut v551: u64 = v550 as u64;
    let mut v552: u64 = (if v522 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v553: u64 = v516 >> 56 as u64;
    let mut v554: u64 = v553 & (128 as u64);
    let mut v555: u64 = v521 >> 52 as u64;
    let mut v556: u64 = v555 & (2048 as u64);
    let mut v557: u64 = v554 | v552;
    let mut v558: u64 = v557 | v556;
    let mut v559: u64 = v558 | v551;
    *v28 = v559;
    *v29 = 2245 as u64;
    let mut v562: u64 = v516.wrapping_sub(p1);
    return v562;
}
pub(crate) unsafe fn temari_spc_prefix_material_262882(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v19 as u32;
    let mut v31: u32 = v30 ^ 4172835096u32;
    let mut v32: u32 = v2 as u32;
    let mut v33: u32 = v31.wrapping_add(v32);
    let mut v34: u32 = v33 << 1 as u64;
    let mut v35: u32 = v34 & 988712038u32;
    let mut v36: u32 = v33.wrapping_add(494356019u32);
    let mut v37: u32 = v36.wrapping_sub(v35);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v5 << 32 as u64;
    let mut v42: u64 = v5
        .wrapping_add(4294967197 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = (v41 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v0);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(2500738 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073707050877 as u64)
        .wrapping_sub(p1);
    let mut v53: u64 = v52 ^ v48;
    let mut v54: u64 = v50 ^ v48;
    let mut v55: u64 = v54 & v53;
    let mut v56: u8 = ((v50 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = v50 as u8;
    let mut v58: u8 = (v57 as u64 >> 4 as u64) as u8;
    let mut v59: u8 = v58 ^ v57;
    let mut v60: u8 = (v59 as u64 >> 2 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u8 = (v61 as u64 >> 1 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<4>(ctx, v64, v43);
    let mut v66: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v9
        .wrapping_add(18446744073709551376 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v50.wrapping_sub(p1);
    *p0 = v67;
    *v1 = v38;
    *v3 = v50;
    *v4 = v69;
    *v6 = v71;
    *v7 = v73;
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
    let mut v91: u8 = v63 << 2 as u64;
    let mut v92: u8 = v91 & 4u8;
    let mut v93: u8 = v51;
    let mut v94: u8 = v92 | v93;
    let mut v95: u8 = v94 ^ 4u8;
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v98: u64 = v50 >> 56 as u64;
    let mut v99: u64 = v98 & (128 as u64);
    let mut v100: u64 = v55 >> 52 as u64;
    let mut v101: u64 = v100 & (2048 as u64);
    let mut v102: u64 = v99 | v97;
    let mut v103: u64 = v102 | v101;
    let mut v104: u64 = v103 | v96;
    *v28 = v104;
    *v29 = 2245 as u64;
    return v74;
}
pub(crate) unsafe fn temari_spc_prefix_material_2629a0(ctx: *mut super::prefix_context, 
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: u64 = v0
        .wrapping_add(3571748583 as u64);
    let mut v20: u64 = v19.wrapping_add(v2);
    let mut v21: u64 = v20 & (4294967295 as u64);
    let mut v22: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    prefix_write_sized::<8>(ctx, v22, v21);
    let mut v24: u64 = v8
        .wrapping_add(18446744073709551328 as u64);
    let mut v25: u64 = prefix_read_sized::<4>(ctx, v24);
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u32 = v27 as u32;
    let mut v29: u64 = v27 & (1363908767 as u64);
    let mut v30: u64 = v29 ^ (25866271 as u64);
    let mut v31: u64 = v14 ^ v25;
    let mut v32: u64 = v31 ^ (2639338156 as u64);
    let mut v33: u64 = v6 & (579219518 as u64);
    let mut v34: u64 = v33 ^ (4261142465 as u64);
    let mut v35: u64 = v32.wrapping_add(v34);
    let mut v36: u64 = v35.wrapping_add(v30);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_add(3212271489u32);
    let mut v39: u32 = v38 ^ 2000158708u32;
    let mut v40: u32 = v38 << 1 as u64;
    let mut v41: u32 = v40 & 4000317416u32;
    let mut v42: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44 & 1384356796u32;
    let mut v46: u32 = v45 ^ 1037592551u32;
    let mut v47: u32 = v44 << 1 as u64;
    let mut v48: u32 = v47 & 2684817696u32;
    let mut v49: u32 = v48 ^ 2147946528u32;
    let mut v50: u32 = v49.wrapping_add(v46);
    let mut v51: u32 = v50.wrapping_add(v39);
    let mut v52: u32 = v51.wrapping_add(v41);
    let mut v53: u32 = v52 << 1 as u64;
    let mut v54: u32 = v53.wrapping_add(383264370u32);
    let mut v55: u32 = v54 & 3796550268u32;
    let mut v56: u64 = v8
        .wrapping_add(18446744073709551416 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = v58 & 1437622241u32;
    let mut v60: u32 = v59 ^ 1150289665u32;
    let mut v61: u32 = v60 << 1 as u64;
    let mut v62: u32 = v61 & 39894658u32;
    let mut v63: u32 = v60.wrapping_add(695328601u32);
    let mut v64: u32 = v63.wrapping_sub(v62);
    let mut v65: u32 = v64 ^ 49536345u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v66 & 2651232644u32;
    let mut v68: u32 = v65.wrapping_add(1325616322u32);
    let mut v69: u32 = v68.wrapping_sub(v67);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709550624 as u64);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 ^ v12;
    let mut v73: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v72 ^ v74;
    let mut v76: u64 = v75 & (4294967295 as u64);
    let mut v77: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u32 = v52.wrapping_add(2089907319u32);
    let mut v80: u32 = v79.wrapping_sub(v55);
    let mut v81: u64 = v16.wrapping_add(v4);
    let mut v82: u64 = v81.wrapping_add(v18);
    let mut v83: u32 = v82 as u32;
    let mut v84: u32 = v83.wrapping_add(268501250u32);
    let mut v85: u32 = v84 ^ 2147422811u32;
    let mut v86: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v87: u64 = prefix_read_sized::<8>(ctx, v86);
    let mut v88: u32 = v87 as u32;
    let mut v89: u32 = v88 ^ 2961181247u32;
    let mut v90: u32 = v84 << 1 as u64;
    let mut v91: u32 = v90 & 4294845622u32;
    let mut v92: u32 = v85.wrapping_add(2147544485u32);
    let mut v93: u32 = v92.wrapping_add(v91);
    let mut v94: u32 = v93.wrapping_add(v89);
    let mut v95: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u32 = v96 as u32;
    let mut v98: u32 = v97 & 2201927544u32;
    let mut v99: u32 = v98 ^ 36052288u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v100 & 75307040u32;
    let mut v102: u32 = v99.wrapping_add(37735572u32);
    let mut v103: u32 = v102.wrapping_sub(v101);
    let mut v104: u32 = v103 ^ 79163087u32;
    let mut v105: u32 = v104 << 1 as u64;
    let mut v106: u32 = v105 & 474143970u32;
    let mut v107: u32 = v104.wrapping_add(237071989u32);
    let mut v108: u32 = v107.wrapping_sub(v106);
    let mut v109: u32 = v94 ^ 4009532173u32;
    let mut v110: u32 = v94 << 1 as u64;
    let mut v111: u32 = v110 & 3724097050u32;
    let mut v112: u32 = v28 ^ 1023507411u32;
    let mut v113: u32 = v112.wrapping_add(285435123u32);
    let mut v114: u32 = v113.wrapping_add(v109);
    let mut v115: u32 = v114.wrapping_add(v111);
    let mut v116: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v117: u64 = prefix_read_sized::<8>(ctx, v116);
    let mut v118: u32 = v117 as u32;
    let mut v119: u32 = v118 ^ 4241139853u32;
    let mut v120: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v121: u64 = prefix_read_sized::<8>(ctx, v120);
    let mut v122: u32 = v121 as u32;
    let mut v123: u32 = v80 ^ v122;
    let mut v124: u32 = v123 ^ v97;
    let mut v125: u32 = v124 ^ 2713106807u32;
    let mut v126: u32 = v125.wrapping_add(v119);
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 1975607792u32;
    let mut v129: u32 = v115 ^ 4227782551u32;
    let mut v130: u32 = v126.wrapping_add(987803896u32);
    let mut v131: u32 = v130.wrapping_sub(v128);
    let mut v132: u32 = v44 ^ 1382055164u32;
    let mut v133: u32 = v132.wrapping_add(1u32);
    let mut v134: u32 = v115 << 1 as u64;
    let mut v135: u32 = v134 & 4160597806u32;
    let mut v136: u32 = v133 ^ 4169068031u32;
    let mut v137: u32 = v133 << 1 as u64;
    let mut v138: u32 = v137 & 4043168766u32;
    let mut v139: u32 = v138.wrapping_add(v136);
    let mut v140: u32 = v139.wrapping_add(v129);
    let mut v141: u32 = v140.wrapping_add(v135);
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 = v142.wrapping_add(386168020u32);
    let mut v144: u32 = v143 & 2649187066u32;
    let mut v145: u32 = v141.wrapping_add(1517677543u32);
    let mut v146: u32 = v145.wrapping_sub(v144);
    let mut v147: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u32 = v148 as u32;
    let mut v150: u32 = v149 ^ 3034486310u32;
    let mut v151: u32 = v150.wrapping_add(1u32);
    let mut v152: u32 = v151 ^ 3753893725u32;
    let mut v153: u32 = v69 ^ v131;
    let mut v154: u32 = v153 ^ 1608626234u32;
    let mut v155: u32 = v151 << 1 as u64;
    let mut v156: u32 = v155 & 3212820154u32;
    let mut v157: u32 = v152.wrapping_add(541073571u32);
    let mut v158: u32 = v157.wrapping_add(v156);
    let mut v159: u32 = v158.wrapping_add(v154);
    let mut v160: u32 = v159 ^ 1342012411u32;
    let mut v161: u64 = v8
        .wrapping_add(18446744073709551384 as u64);
    let mut v162: u64 = prefix_read_sized::<8>(ctx, v161);
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = v163 ^ 137955116u32;
    let mut v165: u32 = v159 << 1 as u64;
    let mut v166: u32 = v165 & 2684024822u32;
    let mut v167: u32 = v164.wrapping_add(2952954885u32);
    let mut v168: u32 = v167.wrapping_add(v160);
    let mut v169: u32 = v168.wrapping_add(v166);
    let mut v170: u32 = v169 ^ 2129384375u32;
    let mut v171: u32 = v122 ^ 329912307u32;
    let mut v172: u32 = v171.wrapping_add(1u32);
    let mut v173: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v174: u64 = prefix_read_sized::<8>(ctx, v173);
    let mut v175: u32 = v174 as u32;
    let mut v176: u32 = v175 ^ 3501344927u32;
    let mut v177: u32 = v172 ^ 2075750271u32;
    let mut v178: u32 = v169 << 1 as u64;
    let mut v179: u32 = v178 & 4258768750u32;
    let mut v180: u32 = v176.wrapping_add(2165582921u32);
    let mut v181: u32 = v180.wrapping_add(v170);
    let mut v182: u32 = v181.wrapping_add(v179);
    let mut v183: u32 = v182 ^ 2813324027u32;
    let mut v184: u32 = v108 ^ v146;
    let mut v185: u32 = v184 ^ 1147329291u32;
    let mut v186: u32 = v172 << 1 as u64;
    let mut v187: u32 = v186 & 4151500542u32;
    let mut v188: u32 = v177.wrapping_add(2219217025u32);
    let mut v189: u32 = v188.wrapping_add(v187);
    let mut v190: u32 = v189.wrapping_add(v185);
    let mut v191: u32 = v190 ^ 3556738571u32;
    let mut v192: u32 = v118 ^ 2518266114u32;
    let mut v193: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v194: u32 = v193 as u32;
    let mut v195: u32 = v194 ^ 991429703u32;
    let mut v196: u32 = v195.wrapping_add(1u32);
    let mut v197: u32 = v190 << 1 as u64;
    let mut v198: u32 = v197 & 2818509846u32;
    let mut v199: u32 = v192.wrapping_add(738228725u32);
    let mut v200: u32 = v199.wrapping_add(v191);
    let mut v201: u32 = v200.wrapping_add(v198);
    let mut v202: u32 = v196 ^ 3464445939u32;
    let mut v203: u32 = v182 << 1 as u64;
    let mut v204: u32 = v203 & 1331680758u32;
    let mut v205: u32 = v74 as u32;
    let mut v206: u32 = v205 ^ 3891950121u32;
    let mut v207: u32 = v206.wrapping_add(1481643269u32);
    let mut v208: u32 = v207.wrapping_add(v183);
    let mut v209: u32 = v208.wrapping_add(v204);
    let mut v210: u32 = v44 ^ 1482909971u32;
    let mut v211: u32 = v210.wrapping_add(1u32);
    let mut v212: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v213: u64 = prefix_read_sized::<8>(ctx, v212);
    let mut v214: u64 = v213 ^ v27;
    let mut v215: u32 = v214 as u32;
    let mut v216: u32 = v211 ^ 4121952247u32;
    let mut v217: u32 = v215 ^ 1705558469u32;
    let mut v218: u32 = v211 << 1 as u64;
    let mut v219: u32 = v218 & 3948937198u32;
    let mut v220: u32 = v219.wrapping_add(v216);
    let mut v221: u32 = v220.wrapping_add(v217);
    let mut v222: u32 = v201 ^ 1071054583u32;
    let mut v223: u32 = v221 << 1 as u64;
    let mut v224: u32 = v223.wrapping_add(346030098u32);
    let mut v225: u32 = v224 & 2335151970u32;
    let mut v226: u32 = v209 ^ 1517591621u32;
    let mut v227: u64 = v226 as u64;
    prefix_write_sized::<8>(ctx, v212, v227);
    let mut v229: u32 = v209 & 3665075269u32;
    let mut v230: u64 = v229 as u64;
    prefix_write_sized::<8>(ctx, v26, v230);
    let mut v232: u32 = v221.wrapping_add(1340591034u32);
    let mut v233: u32 = v232.wrapping_sub(v225);
    let mut v234: u32 = v201 << 1 as u64;
    let mut v235: u32 = v234 & 2142109166u32;
    let mut v236: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v237: u32 = v236 as u32;
    let mut v238: u32 = v237 ^ 2570658591u32;
    let mut v239: u32 = v238.wrapping_add(1u32);
    let mut v240: u32 = v239 ^ 4118544383u32;
    let mut v241: u32 = v196 << 1 as u64;
    let mut v242: u32 = v241 & 2633924582u32;
    let mut v243: u32 = v122 ^ 2422432075u32;
    let mut v244: u32 = v243.wrapping_add(1u32);
    let mut v245: u32 = v163 ^ 2678174732u32;
    let mut v246: u32 = v239 << 1 as u64;
    let mut v247: u32 = v246 & 3942121470u32;
    let mut v248: u32 = v245.wrapping_add(4230856983u32);
    let mut v249: u32 = v248.wrapping_add(v202);
    let mut v250: u32 = v249.wrapping_add(v242);
    let mut v251: u32 = v250.wrapping_add(v240);
    let mut v252: u32 = v251.wrapping_add(v247);
    let mut v253: u32 = v252.wrapping_add(v222);
    let mut v254: u32 = v253.wrapping_add(v235);
    let mut v255: u32 = v254 ^ 2109718271u32;
    let mut v256: u64 = prefix_read_sized::<8>(ctx, v173);
    let mut v257: u32 = v256 as u32;
    let mut v258: u32 = v257 ^ 589881114u32;
    let mut v259: u32 = v244 ^ 3154050927u32;
    let mut v260: u32 = v254 << 1 as u64;
    let mut v261: u32 = v260 & 4219436542u32;
    let mut v262: u32 = v258.wrapping_add(2185249026u32);
    let mut v263: u32 = v262.wrapping_add(v255);
    let mut v264: u32 = v263.wrapping_add(v261);
    let mut v265: u32 = v264 ^ 2142605054u32;
    let mut v266: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v267: u32 = v266 as u32;
    let mut v268: u32 = v233 ^ v267;
    let mut v269: u32 = v268 ^ 4252417062u32;
    let mut v270: u32 = v257 << 1 as u64;
    let mut v271: u32 = v270 ^ 3115205066u32;
    let mut v272: u32 = v271.wrapping_add(2u32);
    let mut v273: u32 = v244 << 1 as u64;
    let mut v274: u32 = v273 & 2013134558u32;
    let mut v275: u32 = v259.wrapping_add(1140916369u32);
    let mut v276: u32 = v275.wrapping_add(v274);
    let mut v277: u32 = v276.wrapping_add(v269);
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 2391304246u32;
    let mut v280: u32 = v272 ^ 4014365675u32;
    let mut v281: u32 = v277.wrapping_add(1195652123u32);
    let mut v282: u32 = v281.wrapping_sub(v279);
    let mut v283: u32 = v272 << 1 as u64;
    let mut v284: u32 = v283 & 3733764052u32;
    let mut v285: u32 = v194 ^ 4232291118u32;
    let mut v286: u32 = v285.wrapping_add(1u32);
    let mut v287: u32 = v286 ^ 2138941103u32;
    let mut v288: u32 = v264 << 1 as u64;
    let mut v289: u32 = v288 & 4285210108u32;
    let mut v290: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = v291 ^ 3908442456u32;
    let mut v293: u32 = v292.wrapping_add(2432963863u32);
    let mut v294: u32 = v293.wrapping_add(v280);
    let mut v295: u32 = v294.wrapping_add(v284);
    let mut v296: u32 = v295.wrapping_add(v265);
    let mut v297: u32 = v296.wrapping_add(v289);
    let mut v298: u32 = v297 ^ 1610593983u32;
    let mut v299: u64 = v298 as u64;
    let mut v300: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v300, v299);
    let mut v302: u64 = prefix_read_sized::<8>(ctx, v116);
    let mut v303: u32 = v302 as u32;
    let mut v304: u32 = v282 ^ v303;
    let mut v305: u32 = v304 ^ 92088602u32;
    let mut v306: u32 = v286 << 1 as u64;
    let mut v307: u32 = v306 & 4277882206u32;
    let mut v308: u32 = v287.wrapping_add(2156026193u32);
    let mut v309: u32 = v308.wrapping_add(v307);
    let mut v310: u32 = v309.wrapping_add(v305);
    let mut v311: u32 = v310 ^ 502747126u32;
    let mut v312: u32 = v237 ^ 3582300273u32;
    let mut v313: u32 = v312.wrapping_add(1u32);
    let mut v314: u32 = v310 << 1 as u64;
    let mut v315: u32 = v314 & 1005494252u32;
    let mut v316: u32 = v313 ^ 1941961906u32;
    let mut v317: u64 = prefix_read_sized::<8>(ctx, v161);
    let mut v318: u32 = v313 << 1 as u64;
    let mut v319: u32 = v318 & 3883923812u32;
    let mut v320: u32 = v317 as u32;
    let mut v321: u32 = v320 ^ 2287796884u32;
    let mut v322: u32 = v316.wrapping_add(1850258264u32);
    let mut v323: u32 = v322.wrapping_add(v319);
    let mut v324: u32 = v323.wrapping_add(v321);
    let mut v325: u32 = v324.wrapping_add(v311);
    let mut v326: u32 = v325.wrapping_add(v315);
    let mut v327: u32 = v326 ^ 267382745u32;
    let mut v328: u32 = v257 ^ 1124701619u32;
    let mut v329: u32 = v327.wrapping_add(v328);
    let mut v330: u32 = v326 << 1 as u64;
    let mut v331: u32 = v330 & 534765490u32;
    let mut v332: u32 = v329.wrapping_add(v331);
    let mut v333: u32 = v332.wrapping_add(4027584551u32);
    let mut v334: u64 = v333 as u64;
    prefix_write_sized::<8>(ctx, v86, v334);
    let mut v336: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v337: u64 = prefix_read_sized::<4>(ctx, v336);
    let mut v338: u64 = prefix_read_sized::<8>(ctx, v120);
    let mut v339: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v340: u64 = prefix_read_sized::<8>(ctx, v339);
    let mut v341: u64 = v290 & (504459791 as u64);
    let mut v342: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<4>(ctx, v342, v341);
    let mut v344: u64 = v290 << 1 as u64;
    let mut v345: u64 = v344 & (472048666 as u64);
    let mut v346: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<4>(ctx, v346, v345);
    let mut v348: u64 = v290 & (524288 as u64);
    let mut v349: u8 = ((v348 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v350: u32 = v338 as u32;
    let mut v351: u32 = v350 ^ 986639009u32;
    let mut v352: u32 = v351.wrapping_add(1u32);
    let mut v353: u32 = v352 << 1 as u64;
    let mut v354: u32 = v353 & 4157858302u32;
    let mut v355: u32 = v44 ^ 2089711384u32;
    let mut v356: u32 = v337 as u32;
    let mut v357: u32 = v355.wrapping_add(v356);
    let mut v358: u32 = v357 & 4286445290u32;
    let mut v359: u32 = v358 << 1 as u64;
    let mut v360: u32 = v357 ^ 2138961642u32;
    let mut v361: u32 = v267 ^ 729301447u32;
    let mut v362: u32 = v361.wrapping_add(2156005654u32);
    let mut v363: u32 = v362.wrapping_add(v360);
    let mut v364: u32 = v363.wrapping_add(v359);
    let mut v365: u32 = v364 << 1 as u64;
    let mut v366: u32 = v365 & 3730734010u32;
    let mut v367: u32 = v364 ^ 1865367005u32;
    let mut v368: u32 = v352 ^ 2078929151u32;
    let mut v369: u32 = v354.wrapping_add(v368);
    let mut v370: u32 = v369.wrapping_add(v367);
    let mut v371: u32 = v370.wrapping_add(v366);
    let mut v372: u32 = v371 << 1 as u64;
    let mut v373: u32 = v372.wrapping_add(701342280u32);
    let mut v374: u32 = v373 & 674525458u32;
    let mut v375: u32 = v371.wrapping_add(687933869u32);
    let mut v376: u32 = v375.wrapping_sub(v374);
    let mut v377: u64 = v376 as u64;
    let mut v378: u32 = v350 ^ 23591009u32;
    let mut v379: u32 = v378.wrapping_add(1u32);
    let mut v380: u32 = v379 << 1 as u64;
    let mut v381: u32 = v380 & 3715950578u32;
    let mut v382: u32 = v340 as u32;
    let mut v383: u32 = v382 ^ 1212369935u32;
    let mut v384: u32 = v379 ^ 4005458937u32;
    let mut v385: u32 = v384.wrapping_add(v383);
    let mut v386: u32 = v385.wrapping_add(v381);
    let mut v387: u32 = v386 << 1 as u64;
    let mut v388: u32 = v387.wrapping_add(579016718u32);
    let mut v389: u32 = v388 & 1967735282u32;
    let mut v390: u32 = v386.wrapping_add(1273376000u32);
    let mut v391: u32 = v390.wrapping_sub(v389);
    let mut v392: u64 = v391 as u64;
    let mut v393: u64 = v358 as u64;
    let mut v394: u64 = v332 as u64;
    let mut v395: u32 = v303 ^ 1141030765u32;
    let mut v396: u32 = v28 ^ v88;
    let mut v397: u32 = v396 ^ 3937517636u32;
    let mut v398: u32 = v44 ^ 639502808u32;
    let mut v399: u32 = v398.wrapping_add(1u32);
    let mut v400: u32 = v399 ^ 2884630290u32;
    let mut v401: u32 = v399 << 1 as u64;
    let mut v402: u32 = v401 & 1474293284u32;
    let mut v403: u32 = v400.wrapping_add(1410337006u32);
    let mut v404: u32 = v403.wrapping_add(v402);
    let mut v405: u32 = v404.wrapping_add(v397);
    let mut v406: u32 = v405 << 1 as u64;
    let mut v407: u32 = v406 & 728625310u32;
    let mut v408: u32 = v405.wrapping_add(364312655u32);
    let mut v409: u32 = v408.wrapping_sub(v407);
    let mut v410: u32 = v122 & 3566852454u32;
    let mut v411: u32 = v410 ^ v409;
    let mut v412: u32 = v411 ^ v97;
    let mut v413: u32 = v412 ^ 245585099u32;
    let mut v414: u32 = v395.wrapping_add(v413);
    let mut v415: u32 = v414 << 1 as u64;
    let mut v416: u32 = v415 & 4152360406u32;
    let mut v417: u32 = v414 ^ 2076180203u32;
    let mut v418: u32 = v194 ^ 3178478907u32;
    let mut v419: u32 = v418.wrapping_add(1u32);
    let mut v420: u32 = v419 ^ 2738745951u32;
    let mut v421: u32 = v419 << 1 as u64;
    let mut v422: u32 = v421 & 1182524606u32;
    let mut v423: u32 = v420.wrapping_add(3775008438u32);
    let mut v424: u32 = v423.wrapping_add(v422);
    let mut v425: u32 = v424.wrapping_add(v417);
    let mut v426: u32 = v425.wrapping_add(v416);
    let mut v427: u64 = v426 as u64;
    let mut v428: u32 = v297 & 3758077631u32;
    let mut v429: u64 = v428 as u64;
    let mut v430: u64 = v266 & (4294967295 as u64);
    let mut v431: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v432: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v433: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v434: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v435: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v436: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v437: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v438: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v439: u64 = (if v349 as i32 != 0 {
        0 as u64
    } else {
        7 as u64
    }) as u64;
    let mut v440: u32 = v349 as u32;
    let mut v441: u64 = v348 >> 14 as u64;
    let mut v442: u64 = v441 ^ (32 as u64);
    let mut v443: u64 = v442
        .wrapping_mul(3 as u64);
    let mut v444: u64 = v443 | v439;
    let mut v445: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v446: u64 = prefix_read_sized::<4>(ctx, v445);
    let mut v447: u32 = v446 as u32;
    let mut v448: u64 = v444.wrapping_add(v446);
    let mut v449: u64 = v448 & (4294967295 as u64);
    let mut v450: u32 = v447.wrapping_add(v440);
    let mut v451: u64 = v450 as u64;
    let mut v452: u32 = v332 << 1 as u64;
    let mut v453: u32 = v452.wrapping_add(3760201806u32);
    let mut v454: u64 = v453 as u64;
    let mut v455: u64 = v8
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<4>(ctx, v455, v454);
    let mut v457: u64 = v450 as i32 as u64;
    let mut v458: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v459: u64 = v457 << 2 as u64;
    let mut v460: u64 = v459.wrapping_add(v458);
    let mut v461: u64 = prefix_read_sized::<4>(ctx, v460);
    let mut v462: u64 = v461 << 32 as u64;
    let mut v463: u64 = (v462 as i64 >> 32 as u64)
        as u64;
    let mut v464: u64 = p1
        .wrapping_add(2501024 as u64);
    let mut v465: u64 = v463.wrapping_add(v464);
    let mut v466: u8 = ((v465 < v463) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v467: u64 = (18446744073707050591 as u64)
        .wrapping_sub(p1);
    let mut v468: u64 = v467 ^ v463;
    let mut v469: u64 = v465 ^ v463;
    let mut v470: u64 = v469 & v468;
    let mut v471: u8 = ((v465 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v472: u8 = v465 as u8;
    let mut v473: u8 = (v472 as u64 >> 4 as u64)
        as u8;
    let mut v474: u8 = v473 ^ v472;
    let mut v475: u8 = (v474 as u64 >> 2 as u64)
        as u8;
    let mut v476: u8 = v475 ^ v474;
    let mut v477: u8 = (v476 as u64 >> 1 as u64)
        as u8;
    let mut v478: u8 = v477 ^ v476;
    *p0 = v465;
    *v438 = v449;
    *v437 = v464;
    *v1 = v377;
    *v3 = v451;
    *v5 = v458;
    *v7 = v8;
    *v9 = v10;
    *v11 = v290;
    *v13 = v393;
    *v15 = v290;
    *v436 = v394;
    *v17 = v427;
    *v435 = v392;
    *v434 = v430;
    *v433 = v429;
    let mut v495: u8 = v478 << 2 as u64;
    let mut v496: u8 = v495 & 4u8;
    let mut v497: u8 = v466;
    let mut v498: u8 = v496 | v497;
    let mut v499: u8 = v498 ^ 4u8;
    let mut v500: u64 = v499 as u64;
    let mut v501: u64 = (if v471 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v502: u64 = v465 >> 56 as u64;
    let mut v503: u64 = v502 & (128 as u64);
    let mut v504: u64 = v470 >> 52 as u64;
    let mut v505: u64 = v504 & (2048 as u64);
    let mut v506: u64 = v503 | v501;
    let mut v507: u64 = v506 | v505;
    let mut v508: u64 = v507 | v500;
    *v432 = v508;
    *v431 = 2245 as u64;
    let mut v511: u64 = v465.wrapping_sub(p1);
    return v511;
}
pub(crate) unsafe fn temari_spc_prefix_material_263100(ctx: *mut super::prefix_context, 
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
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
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
    let mut v29: u64 = v13 & (4294967295 as u64);
    let mut v30: u64 = v29 ^ (1540279145 as u64);
    let mut v31: u64 = v30 << 1 as u64;
    let mut v32: u64 = v31
        .wrapping_add(1048576 as u64);
    let mut v33: u64 = v32 & (1908568000 as u64);
    let mut v34: u64 = v30
        .wrapping_add(954808288 as u64);
    let mut v35: u64 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v1 << 32 as u64;
    let mut v38: u64 = v1.wrapping_add(2 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<4>(ctx, v40, v39);
    let mut v42: u64 = (v37 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v7.wrapping_add(v42);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(2502912 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v46) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073707048703 as u64)
        .wrapping_sub(p1);
    let mut v51: u64 = v50 ^ v46;
    let mut v52: u64 = v48 ^ v46;
    let mut v53: u64 = v52 & v51;
    let mut v54: u8 = ((v48 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = v48 as u8;
    let mut v56: u8 = (v55 as u64 >> 4 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    let mut v58: u8 = (v57 as u64 >> 2 as u64) as u8;
    let mut v59: u8 = v58 ^ v57;
    let mut v60: u8 = (v59 as u64 >> 1 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v9
        .wrapping_add(18446744073709551032 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v48.wrapping_sub(p1);
    *p0 = v63;
    *v0 = v39;
    *v2 = v48;
    *v3 = v4;
    *v5 = v65;
    *v6 = v67;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v36;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v85: u8 = v61 << 2 as u64;
    let mut v86: u8 = v85 & 4u8;
    let mut v87: u8 = v49;
    let mut v88: u8 = v86 | v87;
    let mut v89: u8 = v88 ^ 4u8;
    let mut v90: u64 = v89 as u64;
    let mut v91: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v92: u64 = v48 >> 56 as u64;
    let mut v93: u64 = v92 & (128 as u64);
    let mut v94: u64 = v53 >> 52 as u64;
    let mut v95: u64 = v94 & (2048 as u64);
    let mut v96: u64 = v93 | v91;
    let mut v97: u64 = v96 | v95;
    let mut v98: u64 = v97 | v90;
    *v27 = v98;
    *v28 = 2245 as u64;
    return v68;
}
pub(crate) unsafe fn temari_spc_prefix_material_263156(ctx: *mut super::prefix_context, 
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
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v0 << 1 as u64;
    let mut v29: u64 = v6.wrapping_add(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<8>(ctx, v31, v30);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34 ^ v8;
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v36);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709551536 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v39 << 1 as u64;
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v44);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v25 << 1 as u64;
    let mut v49: u64 = v47.wrapping_add(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709550624 as u64);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v20 ^ v56;
    let mut v58: u64 = v57 ^ v54;
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v14 as u32;
    let mut v61: u32 = v60 ^ 352877778u32;
    let mut v62: u32 = v61.wrapping_add(1u32);
    let mut v63: u32 = v62 ^ 795160319u32;
    let mut v64: u32 = v59 ^ 662935677u32;
    let mut v65: u32 = v62 << 1 as u64;
    let mut v66: u32 = v65 & 1590320638u32;
    let mut v67: u32 = v63.wrapping_add(3499806977u32);
    let mut v68: u32 = v67.wrapping_add(v66);
    let mut v69: u32 = v68.wrapping_add(v64);
    let mut v70: u32 = v69 ^ 4223377015u32;
    let mut v71: u32 = v69 << 1 as u64;
    let mut v72: u32 = v71 & 4151786734u32;
    let mut v73: u32 = v72.wrapping_add(v70);
    let mut v74: u64 = v73 as u64;
    prefix_write_sized::<4>(ctx, v55, v74);
    let mut v76: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u32 = v77 as u32;
    let mut v79: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u32 = v80 as u32;
    let mut v82: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v4 ^ v83;
    let mut v85: u64 = v84 ^ v77;
    let mut v86: u64 = v85 ^ v80;
    let mut v87: u64 = v86 ^ (2311834568 as u64);
    let mut v88: u64 = v10
        .wrapping_add(18446744073709551384 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    let mut v90: u32 = v89 as u32;
    let mut v91: u64 = v89 ^ (3321692213 as u64);
    let mut v92: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u32 = v93 as u32;
    let mut v95: u64 = v93 ^ (2385347571 as u64);
    let mut v96: u64 = v95.wrapping_add(1 as u64);
    let mut v97: u64 = v96.wrapping_add(v91);
    let mut v98: u64 = v97.wrapping_add(v87);
    let mut v99: u64 = v98 ^ v18;
    let mut v100: u64 = v99 & (4294967295 as u64);
    let mut v101: u64 = v10
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<4>(ctx, v101, v100);
    let mut v103: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v104: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105 & 618912023u32;
    let mut v107: u32 = v106 ^ 69212179u32;
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108 & 8757770u32;
    let mut v110: u32 = v107.wrapping_add(5167085u32);
    let mut v111: u32 = v110.wrapping_sub(v109);
    let mut v112: u32 = v111 ^ 303049u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 1065493574u32;
    let mut v115: u32 = v112.wrapping_add(532746787u32);
    let mut v116: u32 = v115.wrapping_sub(v114);
    let mut v117: u64 = v116 as u64;
    prefix_write_sized::<4>(ctx, v40, v117);
    let mut v119: u32 = v78 | 152539448u32;
    let mut v120: u32 = v119 ^ 1744156731u32;
    let mut v121: u32 = v78 ^ 1742858419u32;
    let mut v122: u32 = v121.wrapping_add(1u32);
    let mut v123: u32 = v122 ^ 1583390715u32;
    let mut v124: u32 = v123.wrapping_add(v120);
    let mut v125: u32 = v81 & 3396459035u32;
    let mut v126: u32 = v125 ^ 1048593u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 73499650u32;
    let mut v129: u32 = v126.wrapping_add(850838209u32);
    let mut v130: u32 = v129.wrapping_sub(v128);
    let mut v131: u32 = v130 ^ 1387432515u32;
    let mut v132: u32 = v131 << 1 as u64;
    let mut v133: u32 = v132 & 2211378334u32;
    let mut v134: u32 = v131.wrapping_add(1105689423u32);
    let mut v135: u32 = v134.wrapping_sub(v133);
    let mut v136: u64 = v135 as u64;
    let mut v137: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<4>(ctx, v137, v136);
    let mut v139: u32 = v122 << 1 as u64;
    let mut v140: u32 = v139 & 3166781430u32;
    let mut v141: u32 = v124.wrapping_add(v140);
    let mut v142: u32 = v119 << 1 as u64;
    let mut v143: u32 = v142 & 4026236158u32;
    let mut v144: u32 = v143 ^ 537922696u32;
    let mut v145: u32 = v141.wrapping_add(v144);
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146.wrapping_add(1396917004u32);
    let mut v148: u32 = v147 & 2005035998u32;
    let mut v149: u32 = v78 ^ 3485787404u32;
    let mut v150: u32 = v149.wrapping_add(1u32);
    let mut v151: u32 = v150 ^ 2009849150u32;
    let mut v152: u32 = v105 ^ 1585345478u32;
    let mut v153: u32 = v150 << 1 as u64;
    let mut v154: u32 = v153 & 4019698300u32;
    let mut v155: u32 = v151.wrapping_add(2285118146u32);
    let mut v156: u32 = v155.wrapping_add(v154);
    let mut v157: u32 = v156.wrapping_add(v152);
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 3976568826u32;
    let mut v160: u32 = v81 ^ 2847244400u32;
    let mut v161: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v162: u64 = prefix_read_sized::<4>(ctx, v161);
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = v160.wrapping_add(v163);
    let mut v165: u32 = v164 << 1 as u64;
    let mut v166: u32 = v165 & 145085608u32;
    let mut v167: u32 = v94 ^ 835366713u32;
    let mut v168: u32 = v167.wrapping_add(1u32);
    let mut v169: u32 = v168 ^ 1609517694u32;
    let mut v170: u64 = v77 ^ v22;
    let mut v171: u64 = v170 ^ v80;
    let mut v172: u64 = v171 ^ v54;
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173 ^ 4204737942u32;
    let mut v175: u32 = v168 << 1 as u64;
    let mut v176: u32 = v175 & 3219035388u32;
    let mut v177: u32 = v174.wrapping_add(2685449602u32);
    let mut v178: u32 = v177.wrapping_add(v169);
    let mut v179: u32 = v178.wrapping_add(v176);
    let mut v180: u64 = v10
        .wrapping_add(18446744073709551424 as u64);
    let mut v181: u64 = prefix_read_sized::<8>(ctx, v180);
    let mut v182: u32 = v181 as u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183.wrapping_add(1368662016u32);
    let mut v185: u32 = v184 & 4283646272u32;
    let mut v186: u32 = v182.wrapping_add(678670496u32);
    let mut v187: u32 = v186.wrapping_sub(v185);
    let mut v188: u64 = v10
        .wrapping_add(18446744073709551360 as u64);
    let mut v189: u64 = prefix_read_sized::<4>(ctx, v188);
    let mut v190: u32 = v189 as u32;
    let mut v191: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193.wrapping_add(3297360282u32);
    let mut v195: u32 = v187 ^ v190;
    let mut v196: u32 = v195 ^ v194;
    let mut v197: u32 = v196 ^ 857112463u32;
    let mut v198: u32 = v197 << 1 as u64;
    let mut v199: u32 = v198 & 3202326946u32;
    let mut v200: u32 = v197.wrapping_add(1601163473u32);
    let mut v201: u32 = v200.wrapping_sub(v199);
    let mut v202: u32 = v94 & 1204898512u32;
    let mut v203: u32 = v202 ^ 125911184u32;
    let mut v204: u32 = v203 << 1 as u64;
    let mut v205: u32 = v204 & 102798464u32;
    let mut v206: u32 = v203.wrapping_add(456322889u32);
    let mut v207: u32 = v206.wrapping_sub(v205);
    let mut v208: u32 = v207 ^ 166915660u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 1690724610u32;
    let mut v211: u32 = v208.wrapping_add(845362345u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v214: u64 = prefix_read_sized::<4>(ctx, v213);
    let mut v215: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v216: u64 = v215 ^ v214;
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = v145.wrapping_add(3848460149u32);
    let mut v219: u32 = v218.wrapping_sub(v148);
    let mut v220: u64 = prefix_read_sized::<4>(ctx, v137);
    let mut v221: u32 = v220 as u32;
    let mut v222: u32 = v219 ^ v217;
    let mut v223: u32 = v222 ^ v221;
    let mut v224: u32 = v223 ^ 1169548965u32;
    let mut v225: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v226: u32 = v225 as u32;
    let mut v227: u32 = v226 ^ 1773931818u32;
    let mut v228: u32 = v224.wrapping_add(v227);
    let mut v229: u32 = v228 ^ 935034773u32;
    let mut v230: u32 = v228 << 1 as u64;
    let mut v231: u32 = v230 & 1870069546u32;
    let mut v232: u32 = v90 ^ 3124854355u32;
    let mut v233: u32 = v232.wrapping_add(1u32);
    let mut v234: u32 = v233 ^ 4235981310u32;
    let mut v235: u32 = v233 << 1 as u64;
    let mut v236: u32 = v235 & 4176995324u32;
    let mut v237: u32 = v236.wrapping_add(v234);
    let mut v238: u32 = v237.wrapping_add(v229);
    let mut v239: u32 = v238.wrapping_add(v231);
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240.wrapping_add(2542869722u32);
    let mut v242: u32 = v241 & 2673580732u32;
    let mut v243: u32 = v239.wrapping_add(460741579u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u32 = v60 & 3331041961u32;
    let mut v246: u32 = v245 ^ 67242024u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 2281981202u32;
    let mut v249: u32 = v246.wrapping_add(2084709325u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v250 ^ 818557404u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 148795254u32;
    let mut v254: u32 = v251.wrapping_add(91174843u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u64 = v255 as u64;
    prefix_write_sized::<4>(ctx, v161, v256);
    let mut v258: u32 = v212 ^ v244;
    let mut v259: u32 = v258 ^ 685683378u32;
    let mut v260: u32 = v60 ^ 4075806125u32;
    let mut v261: u32 = v259.wrapping_add(v260);
    let mut v262: u32 = v157.wrapping_add(1988284413u32);
    let mut v263: u32 = v262.wrapping_sub(v159);
    let mut v264: u32 = v263 ^ v81;
    let mut v265: u32 = v264 ^ 3496724222u32;
    let mut v266: u32 = v226 ^ 3483296310u32;
    let mut v267: u32 = v266.wrapping_add(v265);
    let mut v268: u32 = v90 ^ 881221483u32;
    let mut v269: u32 = v164.wrapping_add(72542804u32);
    let mut v270: u32 = v269.wrapping_sub(v166);
    let mut v271: u32 = v270 ^ v226;
    let mut v272: u32 = v271 ^ 292485140u32;
    let mut v273: u32 = v272.wrapping_add(v268);
    let mut v274: u32 = v273 ^ 1839184857u32;
    let mut v275: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v276: u32 = v275 as u32;
    let mut v277: u32 = v276 ^ 2442503572u32;
    let mut v278: u32 = v277.wrapping_add(1u32);
    let mut v279: u32 = v278 ^ 3547310395u32;
    let mut v280: u32 = v278 << 1 as u64;
    let mut v281: u32 = v280 & 2799653494u32;
    let mut v282: u32 = v273 << 1 as u64;
    let mut v283: u32 = v282 & 3678369714u32;
    let mut v284: u32 = v60 ^ 3770635840u32;
    let mut v285: u32 = v284.wrapping_add(1u32);
    let mut v286: u32 = v285 ^ 1977021439u32;
    let mut v287: u32 = v285 << 1 as u64;
    let mut v288: u32 = v287 & 3954042878u32;
    let mut v289: u32 = v288.wrapping_add(v286);
    let mut v290: u32 = v289.wrapping_add(v274);
    let mut v291: u32 = v290.wrapping_add(v283);
    let mut v292: u32 = v291.wrapping_add(v279);
    let mut v293: u32 = v292.wrapping_add(v281);
    let mut v294: u64 = v293 as u64;
    let mut v295: u32 = v179 ^ 2981297901u32;
    let mut v296: u32 = v179 << 1 as u64;
    let mut v297: u32 = v296 & 1667628506u32;
    let mut v298: u32 = v60 ^ 973161634u32;
    let mut v299: u32 = v298.wrapping_add(1313669395u32);
    let mut v300: u32 = v299.wrapping_add(v295);
    let mut v301: u32 = v300.wrapping_add(v297);
    let mut v302: u32 = v301 ^ 4013785039u32;
    let mut v303: u32 = v301 << 1 as u64;
    let mut v304: u32 = v303 & 3732602782u32;
    let mut v305: u32 = v302.wrapping_add(2010836672u32);
    let mut v306: u32 = v305.wrapping_add(v304);
    let mut v307: u64 = v306 as u64;
    prefix_write_sized::<8>(ctx, v213, v307);
    let mut v309: u32 = v201 ^ 1601163473u32;
    let mut v310: u64 = prefix_read_sized::<4>(ctx, v180);
    let mut v311: u32 = v310 as u32;
    let mut v312: u32 = v309.wrapping_sub(v311);
    let mut v313: u32 = v312.wrapping_add(1463152639u32);
    let mut v314: u32 = v313 ^ 1809480318u32;
    let mut v315: u32 = v313 << 1 as u64;
    let mut v316: u32 = v315 & 3618960636u32;
    let mut v317: u32 = v60 ^ 64292001u32;
    let mut v318: u32 = v317.wrapping_add(1u32);
    let mut v319: u32 = v318 ^ 2333777877u32;
    let mut v320: u32 = v276 ^ 1884404469u32;
    let mut v321: u32 = v318 << 1 as u64;
    let mut v322: u32 = v321 & 372588458u32;
    let mut v323: u32 = v319.wrapping_add(1961189419u32);
    let mut v324: u32 = v323.wrapping_add(v322);
    let mut v325: u32 = v324.wrapping_add(v320);
    let mut v326: u32 = v325 ^ 4289423351u32;
    let mut v327: u32 = v325 << 1 as u64;
    let mut v328: u32 = v327 & 4283879406u32;
    let mut v329: u32 = v328.wrapping_add(v326);
    let mut v330: u64 = v329 as u64;
    prefix_write_sized::<8>(ctx, v76, v330);
    let mut v332: u32 = v276 ^ 4278107441u32;
    let mut v333: u32 = v332.wrapping_add(1u32);
    let mut v334: u32 = v333 ^ 736750463u32;
    let mut v335: u32 = v90 ^ 509102304u32;
    let mut v336: u32 = v334.wrapping_add(v335);
    let mut v337: u32 = v333 << 1 as u64;
    let mut v338: u32 = v337 & 1473500926u32;
    let mut v339: u32 = v336.wrapping_add(v338);
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340.wrapping_add(2894082u32);
    let mut v342: u32 = v341 & 124953640u32;
    let mut v343: u32 = v267 ^ 3212776103u32;
    let mut v344: u32 = v267 << 1 as u64;
    let mut v345: u32 = v344 & 2130584910u32;
    let mut v346: u32 = v90 ^ 1416945446u32;
    let mut v347: u32 = v346.wrapping_add(1082191193u32);
    let mut v348: u32 = v347.wrapping_add(v343);
    let mut v349: u32 = v348.wrapping_add(v345);
    let mut v350: u32 = v226 ^ 1339453740u32;
    let mut v351: u32 = v90 ^ 529748000u32;
    let mut v352: u32 = v350 & v351;
    let mut v353: u32 = v352 << 1 as u64;
    let mut v354: u32 = v353 & 481658118u32;
    let mut v355: u32 = v352.wrapping_sub(v354);
    prefix_write_sized::<8>(ctx, v103, v294);
    let mut v357: u64 = v10
        .wrapping_add(18446744073709551312 as u64);
    let mut v358: u64 = prefix_read_sized::<8>(ctx, v357);
    let mut v359: u32 = v358 as u32;
    let mut v360: u32 = v359.wrapping_add(3396984588u32);
    let mut v361: u32 = v360.wrapping_add(v314);
    let mut v362: u32 = v361.wrapping_add(v316);
    let mut v363: u32 = v362.wrapping_add(v293);
    let mut v364: u32 = v355 << 1 as u64;
    let mut v365: u32 = v364.wrapping_add(2629141766u32);
    let mut v366: u32 = v365 ^ 3812778865u32;
    let mut v367: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v368: u32 = v367 as u32;
    let mut v369: u32 = v368 ^ 3494191372u32;
    let mut v370: u32 = v365 << 1 as u64;
    let mut v371: u32 = v370 & 4293905644u32;
    let mut v372: u32 = v371 ^ 963315724u32;
    let mut v373: u32 = v366.wrapping_add(2148014473u32);
    let mut v374: u32 = v373.wrapping_add(v369);
    let mut v375: u32 = v374.wrapping_add(v372);
    let mut v376: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v377: u32 = v376 as u32;
    let mut v378: u32 = v377.wrapping_add(26u32);
    let mut v379: u32 = v378 & 16u32;
    let mut v380: u32 = v379 ^ 938862719u32;
    let mut v381: u32 = v379 << 1 as u64;
    let mut v382: u32 = v380.wrapping_add(v381);
    let mut v383: u64 = v382 as u64;
    let mut v384: u32 = v382.wrapping_add(3356104577u32);
    let mut v385: u64 = v10
        .wrapping_add(18446744073709551408 as u64);
    let mut v386: u64 = prefix_read_sized::<8>(ctx, v385);
    let mut v387: u32 = v386 as u32;
    let mut v388: u32 = v387.wrapping_add(4294967295u32);
    let mut v389: u32 = v388 ^ 2145329111u32;
    let mut v390: u32 = v388 << 1 as u64;
    let mut v391: u32 = v390 & 4290658222u32;
    let mut v392: u32 = v391.wrapping_add(v389);
    let mut v393: u64 = v392 as u64;
    let mut v394: u32 = v392.wrapping_add(2149638185u32);
    let mut v395: u32 = v394 & v384;
    let mut v396: u32 = v395 << 1 as u64;
    let mut v397: u32 = v396 & 3231795456u32;
    let mut v398: u32 = v375 ^ 2138398719u32;
    let mut v399: u32 = v276 ^ 1948181124u32;
    let mut v400: u32 = v375 << 1 as u64;
    let mut v401: u32 = v400 & 4276797438u32;
    let mut v402: u32 = v399.wrapping_add(2156568577u32);
    let mut v403: u32 = v402.wrapping_add(v398);
    let mut v404: u32 = v403.wrapping_add(v401);
    let mut v405: u32 = v404 << 1 as u64;
    let mut v406: u32 = v405 & 3051998972u32;
    let mut v407: u32 = v194 & 4294967279u32;
    let mut v408: u32 = v377 << 1 as u64;
    let mut v409: u32 = v408.wrapping_add(152269620u32);
    let mut v410: u32 = v409 & 2072829650u32;
    let mut v411: u64 = v10
        .wrapping_add(18446744073709551464 as u64);
    let mut v412: u64 = prefix_read_sized::<4>(ctx, v411);
    let mut v413: u64 = v412 & (4294967295 as u64);
    let mut v414: u64 = v413 ^ (3563044036 as u64);
    prefix_write_sized::<4>(ctx, v411, v414);
    let mut v416: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v417: u64 = prefix_read_sized::<4>(ctx, v416);
    let mut v418: u64 = v417 & (4294967295 as u64);
    let mut v419: u64 = v418 ^ (335578130 as u64);
    prefix_write_sized::<4>(ctx, v416, v419);
    let mut v421: u64 = v10
        .wrapping_add(18446744073709551280 as u64);
    let mut v422: u64 = prefix_read_sized::<8>(ctx, v421);
    let mut v423: u64 = v422 & (4294967295 as u64);
    let mut v424: u64 = v423 ^ (2136735463 as u64);
    prefix_write_sized::<8>(ctx, v421, v424);
    let mut v426: u64 = v10
        .wrapping_add(18446744073709551376 as u64);
    let mut v427: u64 = prefix_read_sized::<4>(ctx, v426);
    let mut v428: u64 = v427 & (4273470926 as u64);
    prefix_write_sized::<4>(ctx, v426, v428);
    let mut v430: u32 = v261 ^ 2063235071u32;
    let mut v431: u64 = v430 as u64;
    prefix_write_sized::<8>(ctx, v53, v431);
    let mut v433: u32 = v261 << 1 as u64;
    let mut v434: u32 = v433 & 4126470142u32;
    let mut v435: u64 = v434 as u64;
    prefix_write_sized::<4>(ctx, v88, v435);
    let mut v437: u32 = v339.wrapping_add(3620693653u32);
    let mut v438: u32 = v437.wrapping_sub(v342);
    let mut v439: u64 = v438 as u64;
    prefix_write_sized::<4>(ctx, v82, v439);
    let mut v441: u32 = v408.wrapping_add(18051890u32);
    let mut v442: u32 = v441 & 29314540u32;
    let mut v443: u32 = v349 ^ 3835078655u32;
    let mut v444: u64 = v443 as u64;
    let mut v445: u32 = v349 << 1 as u64;
    let mut v446: u32 = v445 & 3375190014u32;
    let mut v447: u64 = v446 as u64;
    let mut v448: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v363 as u64
    } else {
        (v363 as u64)
            << (12 as u64 & 31 as u64)
            | v363 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v449: u64 = prefix_read_sized::<8>(ctx, v180);
    let mut v450: u32 = v449 as u32;
    let mut v451: u32 = v448.wrapping_add(v450);
    let mut v452: u64 = v451 as u64;
    let mut v453: u32 = v404.wrapping_add(1525999486u32);
    let mut v454: u32 = v453.wrapping_sub(v406);
    let mut v455: u64 = v454 as u64;
    prefix_write_sized::<8>(ctx, v79, v455);
    let mut v457: u32 = v407.wrapping_add(1036414825u32);
    let mut v458: u32 = v457.wrapping_sub(v410);
    let mut v459: u64 = v458 as u64;
    let mut v460: u8 = ((v395 == v397) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v461: u64 = v460 as u64;
    let mut v462: u64 = (if v460 as i32 != 0 {
        85 as u64
    } else {
        4294967295 as u64
    }) as u64;
    let mut v463: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v464: u64 = prefix_read_sized::<4>(ctx, v463);
    let mut v465: u64 = v464.wrapping_add(v462);
    let mut v466: u64 = v465 & (4294967295 as u64);
    let mut v467: u64 = v464.wrapping_add(v461);
    let mut v468: u32 = v451.wrapping_add(3733450583u32);
    let mut v469: u64 = v468 as u64;
    let mut v470: u32 = v377.wrapping_add(3312017551u32);
    let mut v471: u32 = v470.wrapping_sub(v442);
    let mut v472: u64 = v471 as u64;
    let mut v473: u64 = v467 << 32 as u64;
    let mut v474: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v475: u64 = (v473 as i64 >> 30 as u64)
        as u64;
    let mut v476: u64 = v475.wrapping_add(v474);
    let mut v477: u64 = prefix_read_sized::<4>(ctx, v476);
    let mut v478: u64 = v477 << 32 as u64;
    let mut v479: u64 = (v478 as i64 >> 32 as u64)
        as u64;
    let mut v480: u64 = p1
        .wrapping_add(2502998 as u64);
    let mut v481: u64 = v479.wrapping_add(v480);
    let mut v482: u8 = ((v481 < v479) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v483: u64 = (18446744073707048617 as u64)
        .wrapping_sub(p1);
    let mut v484: u64 = v483 ^ v479;
    let mut v485: u64 = v481 ^ v479;
    let mut v486: u64 = v485 & v484;
    let mut v487: u8 = ((v481 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v488: u8 = v481 as u8;
    let mut v489: u8 = (v488 as u64 >> 4 as u64)
        as u8;
    let mut v490: u8 = v489 ^ v488;
    let mut v491: u8 = (v490 as u64 >> 2 as u64)
        as u8;
    let mut v492: u8 = v491 ^ v490;
    let mut v493: u8 = (v492 as u64 >> 1 as u64)
        as u8;
    let mut v494: u8 = v493 ^ v492;
    *p0 = v481;
    *v1 = v474;
    *v2 = v472;
    *v3 = v393;
    *v5 = v480;
    *v7 = v449;
    *v9 = v10;
    *v11 = v12;
    *v13 = v452;
    *v15 = v444;
    *v16 = v383;
    *v17 = v447;
    *v19 = v376;
    *v21 = v469;
    *v23 = v466;
    *v24 = v459;
    let mut v511: u8 = v494 << 2 as u64;
    let mut v512: u8 = v511 & 4u8;
    let mut v513: u8 = v482;
    let mut v514: u8 = v512 | v513;
    let mut v515: u8 = v514 ^ 4u8;
    let mut v516: u64 = v515 as u64;
    let mut v517: u64 = (if v487 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v518: u64 = v481 >> 56 as u64;
    let mut v519: u64 = v518 & (128 as u64);
    let mut v520: u64 = v486 >> 52 as u64;
    let mut v521: u64 = v520 & (2048 as u64);
    let mut v522: u64 = v519 | v517;
    let mut v523: u64 = v522 | v521;
    let mut v524: u64 = v523 | v516;
    *v26 = v524;
    *v27 = 2245 as u64;
    let mut v527: u64 = v481.wrapping_sub(p1);
    return v527;
}
pub(crate) unsafe fn temari_spc_prefix_material_263864(ctx: *mut super::prefix_context, 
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
    let mut v32: u32 = v19 as u32;
    let mut v33: u32 = v5 as u32;
    let mut v34: u32 = v32.wrapping_add(v33);
    let mut v35: u32 = v34 << 1 as u64;
    let mut v36: u32 = v35.wrapping_add(274067284u32);
    let mut v37: u32 = v36 & 1690005934u32;
    let mut v38: u32 = v34.wrapping_add(2055778433u32);
    let mut v39: u32 = v38.wrapping_sub(v37);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v27 << 32 as u64;
    let mut v42: u64 = v27
        .wrapping_add(4294967215 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v11
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<4>(ctx, v44, v43);
    let mut v46: u64 = (v41 as i64 >> 30 as u64)
        as u64;
    let mut v47: u64 = v46.wrapping_add(v1);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(2504804 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073707046811 as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v50;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = v64 ^ v63;
    let mut v66: u64 = v52.wrapping_sub(p1);
    *p0 = v52;
    *v0 = v1;
    *v2 = v3;
    *v4 = v40;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v40;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v43;
    *v28 = v29;
    let mut v83: u8 = v65 << 2 as u64;
    let mut v84: u8 = v83 & 4u8;
    let mut v85: u8 = v53;
    let mut v86: u8 = v84 | v85;
    let mut v87: u8 = v86 ^ 4u8;
    let mut v88: u64 = v87 as u64;
    let mut v89: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v90: u64 = v52 >> 56 as u64;
    let mut v91: u64 = v90 & (128 as u64);
    let mut v92: u64 = v57 >> 52 as u64;
    let mut v93: u64 = v92 & (2048 as u64);
    let mut v94: u64 = v91 | v89;
    let mut v95: u64 = v94 | v93;
    let mut v96: u64 = v95 | v88;
    *v30 = v96;
    *v31 = 2245 as u64;
    return v66;
}
