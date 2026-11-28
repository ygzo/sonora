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
pub(crate) unsafe fn temari_spc_prefix_caller_26128e(ctx: *mut super::prefix_context, 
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
    let mut v123: u64 = v122 as u64;
    let mut v124: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v125: u64 = prefix_read_sized::<8>(ctx, v124);
    let mut v126: u32 = v125 as u32;
    let mut v127: u32 = v122 ^ v126;
    let mut v128: u32 = v127 ^ 1770073300u32;
    let mut v129: u32 = v117 << 1 as u64;
    let mut v130: u32 = v129 & 2141711358u32;
    let mut v131: u32 = v118.wrapping_add(3224111617u32);
    let mut v132: u32 = v131.wrapping_add(v130);
    let mut v133: u32 = v132.wrapping_add(v128);
    let mut v134: u32 = v133 ^ 3755794390u32;
    let mut v135: u32 = v133 << 1 as u64;
    let mut v136: u32 = v135 & 3216621484u32;
    let mut v137: u32 = v107 ^ 4167641214u32;
    let mut v138: u32 = v134.wrapping_add(v137);
    let mut v139: u32 = v138.wrapping_add(v136);
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140.wrapping_add(1078345812u32);
    let mut v142: u32 = v141 & 2349142966u32;
    let mut v143: u32 = v139.wrapping_add(1713744389u32);
    let mut v144: u32 = v143.wrapping_sub(v142);
    let mut v145: u32 = v77 ^ 690061189u32;
    let mut v146: u64 = v145 as u64;
    let mut v147: u32 = v144 ^ v84;
    let mut v148: u32 = v147 ^ 837726437u32;
    let mut v149: u32 = v148 & v145;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 1557954124u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u32 = v115 ^ 2060910559u32;
    let mut v154: u32 = v115 << 1 as u64;
    let mut v155: u32 = v154 & 4121821118u32;
    let mut v156: u32 = v91 ^ 2800469678u32;
    let mut v157: u32 = v156.wrapping_add(2234056737u32);
    let mut v158: u32 = v157.wrapping_add(v153);
    let mut v159: u32 = v158.wrapping_add(v155);
    let mut v160: u32 = v148.wrapping_add(v145);
    let mut v161: u32 = v159 ^ 4260363762u32;
    let mut v162: u32 = v159 << 1 as u64;
    let mut v163: u32 = v162 & 4225760228u32;
    let mut v164: u32 = v99.wrapping_add(1172548405u32);
    let mut v165: u64 = v164 as u64;
    let mut v166: u32 = v164 ^ 1347192471u32;
    let mut v167: u32 = v161.wrapping_add(v166);
    let mut v168: u32 = v167.wrapping_add(v163);
    let mut v169: u32 = v168.wrapping_add(34603534u32);
    let mut v170: u32 = v168 << 1 as u64;
    let mut v171: u32 = v170.wrapping_add(2098204u32);
    let mut v172: u32 = v171 & 12351294u32;
    let mut v173: u32 = v169.wrapping_sub(v172);
    let mut v174: u64 = v173 as u64;
    let mut v175: u32 = v173 << 1 as u64;
    let mut v176: u32 = v175.wrapping_add(12351294u32);
    let mut v177: u64 = v176 as u64;
    prefix_write_sized::<8>(ctx, v82, v177);
    let mut v179: u32 = v176 ^ 12351294u32;
    let mut v180: u64 = v179 as u64;
    let mut v181: u32 = v179 << 1 as u64;
    let mut v182: u32 = v181 & 376174216u32;
    let mut v183: u32 = v179.wrapping_sub(v182);
    let mut v184: u64 = v183 as u64;
    let mut v185: u32 = v183.wrapping_add(456522564u32);
    let mut v186: u64 = v185 as u64;
    let mut v187: u32 = v160 ^ 4227814367u32;
    let mut v188: u32 = v160 << 1 as u64;
    let mut v189: u32 = v188 & 4160661438u32;
    let mut v190: u32 = v152 << 1 as u64;
    let mut v191: u32 = v190.wrapping_add(3705437772u32);
    let mut v192: u32 = v191 ^ 589529522u32;
    let mut v193: u32 = v192.wrapping_add(2u32);
    let mut v194: u32 = v193 ^ 2682220349u32;
    let mut v195: u32 = v193 << 1 as u64;
    let mut v196: u32 = v195 & 1069473400u32;
    let mut v197: u32 = v91 ^ 2305619174u32;
    let mut v198: u32 = v197.wrapping_add(1u32);
    let mut v199: u32 = v198 ^ 2078277589u32;
    let mut v200: u32 = v198 << 1 as u64;
    let mut v201: u32 = v200 & 4156555178u32;
    let mut v202: u32 = v164 ^ 341422996u32;
    let mut v203: u32 = v201.wrapping_add(v199);
    let mut v204: u32 = v203.wrapping_add(v202);
    let mut v205: u32 = v204.wrapping_add(v187);
    let mut v206: u32 = v205.wrapping_add(v189);
    let mut v207: u32 = v206.wrapping_add(v194);
    let mut v208: u32 = v207.wrapping_add(v196);
    let mut v209: u32 = v208.wrapping_add(3896589583u32);
    let mut v210: u32 = v208 << 1 as u64;
    let mut v211: u32 = v210.wrapping_add(3498211870u32);
    let mut v212: u32 = v211 & 4150086646u32;
    let mut v213: u32 = v209.wrapping_sub(v212);
    let mut v214: u64 = v213 as u64;
    let mut v215: u32 = v121 ^ 270252470u32;
    let mut v216: u32 = v215.wrapping_add(1u32);
    let mut v217: u32 = v216 ^ 1609039734u32;
    let mut v218: u64 = v217 as u64;
    let mut v219: u32 = v216 & 3756523382u32;
    let mut v220: u8 = ((v219 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v221: u8 = v219 as u8;
    let mut v222: u8 = (v221 as u64 >> 4 as u64)
        as u8;
    let mut v223: u8 = v222 ^ v221;
    let mut v224: u8 = (v223 as u64 >> 2 as u64)
        as u8;
    let mut v225: u8 = v224 ^ v223;
    let mut v226: u8 = (v225 as u64 >> 1 as u64)
        as u8;
    let mut v227: u8 = v226 ^ v225;
    let mut v228: u32 = v219 << 1 as u64;
    let mut v229: u32 = v228.wrapping_add(v217);
    let mut v230: u64 = v229 as u64;
    *p0 = v230;
    *v0 = v174;
    *v1 = v180;
    *v2 = v123;
    *v3 = v218;
    *v4 = v214;
    *v6 = v7;
    *v8 = v9;
    *v10 = v146;
    *v12 = v120;
    *v14 = v81;
    *v16 = v186;
    *v18 = v165;
    *v20 = v92;
    *v21 = v184;
    *v23 = v45;
    let mut v247: u8 = v227 << 2 as u64;
    let mut v248: u8 = v247 & 4u8;
    let mut v249: u8 = v248 ^ 4u8;
    let mut v250: u64 = v249 as u64;
    let mut v251: u64 = (if v220 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v252: u32 = (v216 as u64 >> 24 as u64)
        as u32;
    let mut v253: u32 = v252 & 128u32;
    let mut v254: u64 = v253 as u64;
    let mut v255: u64 = v251 | v254;
    let mut v256: u64 = v255 | v250;
    *v24 = v256;
    *v25 = 2245 as u64;
    return 2495915 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2615ab(ctx: *mut super::prefix_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v10
        .wrapping_add(18446744073709550624 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u32 = v0 as u32;
    let mut v31: u32 = v29 as u32;
    let mut v32: u32 = v30.wrapping_add(2685927562u32);
    let mut v33: u32 = v32.wrapping_add(v31);
    let mut v34: u32 = v33 << 1 as u64;
    let mut v35: u32 = v34 & 2326063162u32;
    let mut v36: u32 = v2 as u32;
    let mut v37: u32 = v36.wrapping_add(6175647u32);
    let mut v38: u64 = v37 as u64;
    let mut v39: u32 = v8 as u32;
    let mut v40: u32 = v39.wrapping_add(2075043323u32);
    let mut v41: u32 = v40 ^ 2075043323u32;
    let mut v42: u32 = v37 ^ 1826924851u32;
    let mut v43: u32 = v41 & v42;
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v44 & 415442306u32;
    let mut v46: u32 = v43.wrapping_sub(v45);
    let mut v47: u32 = v22 as u32;
    let mut v48: u32 = v47 << 1 as u64;
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u32 = v48 ^ 2467047422u32;
    let mut v53: u32 = v52 << 1 as u64;
    let mut v54: u32 = v53 & 606708212u32;
    let mut v55: u32 = v52.wrapping_sub(v54);
    let mut v56: u32 = v55.wrapping_add(1913966843u32);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 ^ v5;
    let mut v60: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u32 = v61 as u32;
    let mut v63: u32 = v62 ^ 1308314749u32;
    let mut v64: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u32 = v65 as u32;
    let mut v67: u64 = v59 ^ v65;
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68 ^ 2829409254u32;
    let mut v70: u32 = v69.wrapping_add(v63);
    let mut v71: u32 = v70 ^ 2564813759u32;
    let mut v72: u32 = v70 << 1 as u64;
    let mut v73: u32 = v72 & 834660222u32;
    let mut v74: u32 = v16 as u32;
    let mut v75: u32 = v74 ^ 1354427314u32;
    let mut v76: u32 = v75.wrapping_add(1730153537u32);
    let mut v77: u32 = v76.wrapping_add(v71);
    let mut v78: u32 = v77.wrapping_add(v73);
    let mut v79: u32 = v46 << 1 as u64;
    let mut v80: u32 = v79.wrapping_add(415442306u32);
    let mut v81: u32 = v80 ^ 2797521535u32;
    let mut v82: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<4>(ctx, v82, v38);
    let mut v84: u32 = v37 ^ v40;
    let mut v85: u32 = v84 ^ 390728904u32;
    let mut v86: u32 = v46 << 2 as u64;
    let mut v87: u32 = v86.wrapping_add(830884612u32);
    let mut v88: u32 = v87 & 2096881656u32;
    let mut v89: u32 = v88 ^ 813845248u32;
    let mut v90: u32 = v85.wrapping_add(1099042819u32);
    let mut v91: u32 = v90.wrapping_add(v81);
    let mut v92: u32 = v91.wrapping_add(v89);
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 3170690956u32;
    let mut v95: u32 = v92.wrapping_sub(v94);
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<8>(ctx, v97, v96);
    let mut v99: u64 = v10
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v99, v22);
    let mut v101: u32 = v47 ^ 1233523711u32;
    let mut v102: u64 = v101 as u64;
    let mut v103: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v103, v102);
    let mut v105: u32 = v101.wrapping_add(377436114u32);
    let mut v106: u32 = v105 ^ 1744567295u32;
    let mut v107: u32 = v105 << 1 as u64;
    let mut v108: u32 = v107 & 3489134590u32;
    let mut v109: u32 = v108.wrapping_add(v106);
    let mut v110: u32 = v56 & 754872228u32;
    let mut v111: u32 = v110 ^ 679740581u32;
    let mut v112: u32 = v109.wrapping_add(v111);
    let mut v113: u32 = v56 << 1 as u64;
    let mut v114: u32 = v113 & 1222399808u32;
    let mut v115: u32 = v114 ^ 3220700863u32;
    let mut v116: u32 = v112.wrapping_add(v115);
    let mut v117: u32 = v116 << 1 as u64;
    let mut v118: u32 = v117.wrapping_add(518488058u32);
    let mut v119: u32 = v118 & 3577758816u32;
    let mut v120: u32 = v78 ^ 2145353582u32;
    let mut v121: u32 = v78 << 1 as u64;
    let mut v122: u32 = v121 & 4290707164u32;
    let mut v123: u64 = v10
        .wrapping_add(18446744073709551280 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v125 ^ 34250007u32;
    let mut v127: u32 = v126.wrapping_add(1u32);
    let mut v128: u32 = v127 ^ 4193205246u32;
    let mut v129: u32 = v127 << 1 as u64;
    let mut v130: u32 = v129 & 4091443196u32;
    let mut v131: u32 = v120.wrapping_add(v128);
    let mut v132: u32 = v131.wrapping_add(v130);
    let mut v133: u32 = v132.wrapping_add(v122);
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134.wrapping_add(207784232u32);
    let mut v136: u32 = v135 & 2570841334u32;
    let mut v137: u32 = v116.wrapping_add(4195607085u32);
    let mut v138: u32 = v137.wrapping_sub(v119);
    let mut v139: u32 = v133.wrapping_add(3536796431u32);
    let mut v140: u32 = v139.wrapping_sub(v136);
    let mut v141: u32 = v20 as u32;
    let mut v142: u32 = v37 ^ 4288791648u32;
    let mut v143: u32 = v138 ^ v141;
    let mut v144: u32 = v143 ^ v140;
    let mut v145: u32 = v144 ^ 3956577873u32;
    let mut v146: u32 = v18 as u32;
    let mut v147: u32 = v146 & 277146620u32;
    let mut v148: u32 = v147 ^ 3308983469u32;
    let mut v149: u32 = v24 as u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150.wrapping_add(913045128u32);
    let mut v152: u32 = v151 & 537515984u32;
    let mut v153: u32 = v152 ^ 537515648u32;
    let mut v154: u32 = v142.wrapping_add(2726136346u32);
    let mut v155: u32 = v154.wrapping_add(v148);
    let mut v156: u32 = v155.wrapping_add(v153);
    let mut v157: u32 = v156.wrapping_add(v145);
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 87597044u32;
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u64 = v160 as u64;
    let mut v162: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v162, v161);
    let mut v164: u32 = v47 & 3741484403u32;
    let mut v165: u32 = v164 ^ 1476428048u32;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 536938662u32;
    let mut v168: u32 = v165.wrapping_add(280333523u32);
    let mut v169: u32 = v168.wrapping_sub(v167);
    let mut v170: u32 = v169 ^ 9424571u32;
    let mut v171: u32 = v170 << 1 as u64;
    let mut v172: u32 = v171 & 910692920u32;
    let mut v173: u32 = v170.wrapping_add(467929372u32);
    let mut v174: u32 = v173.wrapping_sub(v172);
    let mut v175: u32 = v33.wrapping_add(1163031581u32);
    let mut v176: u32 = v175.wrapping_sub(v35);
    let mut v177: u32 = v62 ^ 1581507392u32;
    let mut v178: u32 = v177.wrapping_add(1u32);
    let mut v179: u32 = v178 ^ 1860173823u32;
    let mut v180: u64 = v10
        .wrapping_add(18446744073709551464 as u64);
    let mut v181: u64 = prefix_read_sized::<8>(ctx, v180);
    let mut v182: u32 = v181 as u32;
    let mut v183: u32 = v176 ^ v66;
    let mut v184: u32 = v183 ^ v182;
    let mut v185: u32 = v184 ^ 1403048481u32;
    let mut v186: u32 = v178 << 1 as u64;
    let mut v187: u32 = v186 & 3720347646u32;
    let mut v188: u32 = v179.wrapping_add(2434793473u32);
    let mut v189: u32 = v188.wrapping_add(v187);
    let mut v190: u32 = v189.wrapping_add(v185);
    let mut v191: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v193: u64 = v192 ^ (2602031231 as u64);
    let mut v194: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v193.wrapping_add(v195);
    let mut v197: u64 = v196 & (4294967295 as u64);
    let mut v198: u64 = v192 & (902902542 as u64);
    let mut v199: u64 = v198 ^ (2013241791 as u64);
    let mut v200: u64 = v10
        .wrapping_add(18446744073709551256 as u64);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v200);
    let mut v202: u64 = v201 & (1805795868 as u64);
    let mut v203: u64 = v202.wrapping_add(v199);
    let mut v204: u32 = v190 ^ 2146959357u32;
    let mut v205: u32 = v190 << 1 as u64;
    let mut v206: u32 = v205 & 4293918714u32;
    let mut v207: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    let mut v208: u64 = prefix_read_sized::<8>(ctx, v207);
    let mut v209: u32 = v208 as u32;
    let mut v210: u32 = v209 ^ 2069707444u32;
    let mut v211: u32 = v210.wrapping_add(1u32);
    let mut v212: u32 = v125 ^ 1876337594u32;
    let mut v213: u32 = v212.wrapping_add(1u32);
    let mut v214: u32 = v213 ^ 3606937165u32;
    let mut v215: u32 = v213 << 1 as u64;
    let mut v216: u32 = v215 & 2918907034u32;
    let mut v217: u32 = v214.wrapping_add(2217407559u32);
    let mut v218: u32 = v217.wrapping_add(v216);
    let mut v219: u32 = v218.wrapping_add(v204);
    let mut v220: u32 = v219.wrapping_add(v211);
    let mut v221: u32 = v220.wrapping_add(v206);
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222.wrapping_add(1237261022u32);
    let mut v224: u32 = v223 & 2160276220u32;
    let mut v225: u32 = v221.wrapping_add(1698768621u32);
    let mut v226: u32 = v225.wrapping_sub(v224);
    let mut v227: u32 = v226 ^ v174;
    let mut v228: u64 = v227 as u64;
    let mut v229: u32 = v62 << 1 as u64;
    let mut v230: u64 = v229 as u64;
    let mut v231: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<4>(ctx, v231, v230);
    let mut v233: u32 = v229 ^ 2286455216u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 95235720u32;
    let mut v236: u32 = v233.wrapping_add(2195101508u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u64 = v237 as u64;
    let mut v239: u32 = v182 ^ 889906128u32;
    let mut v240: u32 = v239.wrapping_add(1u32);
    let mut v241: u8 = ((v182 == 3405061167 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v242: u32 = v182 ^ 4294967295u32;
    let mut v243: u32 = v240 & v242;
    let mut v244: u8 = ((v240 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v245: u8 = v240 as u8;
    let mut v246: u8 = (v245 as u64 >> 4 as u64)
        as u8;
    let mut v247: u8 = v246 ^ v245;
    let mut v248: u8 = (v247 as u64 >> 2 as u64)
        as u8;
    let mut v249: u8 = v248 ^ v247;
    let mut v250: u8 = (v249 as u64 >> 1 as u64)
        as u8;
    let mut v251: u8 = v250 ^ v249;
    let mut v252: u64 = v240 as u64;
    *p0 = v203;
    *v1 = v181;
    *v3 = v252;
    *v4 = v228;
    *v6 = v252;
    *v7 = v238;
    *v9 = v10;
    *v11 = v12;
    *v13 = v61;
    *v14 = v208;
    *v15 = v124;
    *v17 = v65;
    *v19 = v20;
    *v21 = v22;
    *v23 = v201;
    *v25 = v197;
    let mut v269: u8 = v251 << 2 as u64;
    let mut v270: u8 = v269 & 4u8;
    let mut v271: u8 = v241;
    let mut v272: u8 = v270 | v271;
    let mut v273: u8 = v272 ^ 4u8;
    let mut v274: u64 = v273 as u64;
    let mut v275: u64 = (if v244 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v276: u32 = (v240 as u64 >> 24 as u64)
        as u32;
    let mut v277: u32 = v276 & 128u32;
    let mut v278: u64 = v277 as u64;
    let mut v279: u32 = (v243 as u64 >> 20 as u64)
        as u32;
    let mut v280: u32 = v279 & 2048u32;
    let mut v281: u64 = v280 as u64;
    let mut v282: u64 = v275 | v278;
    let mut v283: u64 = v282 | v281;
    let mut v284: u64 = v283 | v274;
    *v26 = v284;
    *v27 = 2245 as u64;
    return 2496755 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2618f3(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v7 ^ (3992936284 as u64);
    let mut v32: u32 = v23 as u32;
    let mut v33: u32 = v32 ^ 2553794347u32;
    let mut v34: u32 = v33.wrapping_add(1u32);
    let mut v35: u32 = v34 ^ 3656873983u32;
    let mut v36: u32 = v34 << 1 as u64;
    let mut v37: u32 = v36 & 3018780670u32;
    let mut v38: u32 = v5 as u32;
    let mut v39: u32 = v38 ^ 1522356841u32;
    let mut v40: u32 = v39.wrapping_add(638093313u32);
    let mut v41: u32 = v40.wrapping_add(v35);
    let mut v42: u32 = v41.wrapping_add(v37);
    let mut v43: u32 = v9 as u32;
    let mut v44: u32 = v43 & 1972353848u32;
    let mut v45: u32 = v44 ^ 2495555u32;
    let mut v46: u64 = v11
        .wrapping_add(18446744073709551248 as u64);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v43 << 1 as u64;
    let mut v50: u32 = v49 & 3927863408u32;
    let mut v51: u32 = v50 ^ 4294172671u32;
    let mut v52: u32 = v51.wrapping_add(v45);
    let mut v53: u32 = v52.wrapping_add(v48);
    let mut v54: u32 = v53 << 1 as u64;
    let mut v55: u32 = v54.wrapping_add(2312203464u32);
    let mut v56: u32 = v55 & 4162122668u32;
    let mut v57: u64 = v11
        .wrapping_add(18446744073709551512 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v3 << 1 as u64;
    let mut v60: u64 = v59 & (3690905272 as u64);
    let mut v61: u64 = v60.wrapping_add(v0);
    let mut v62: u64 = v61.wrapping_add(v31);
    let mut v63: u64 = v62.wrapping_add(v58);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v21 as u32;
    let mut v66: u32 = v65 ^ 2420013542u32;
    let mut v67: u32 = v66.wrapping_add(1u32);
    let mut v68: u32 = v67 ^ 3087003591u32;
    let mut v69: u32 = v67 << 1 as u64;
    let mut v70: u32 = v69 & 1879039886u32;
    let mut v71: u32 = v70.wrapping_add(v68);
    let mut v72: u32 = v71.wrapping_add(v64);
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73.wrapping_add(3288473148u32);
    let mut v75: u32 = v74 & 2223318802u32;
    let mut v76: u32 = v53.wrapping_add(1089679418u32);
    let mut v77: u32 = v76.wrapping_sub(v56);
    let mut v78: u32 = v72.wrapping_add(608412327u32);
    let mut v79: u32 = v78.wrapping_sub(v75);
    let mut v80: u32 = v77 ^ v79;
    let mut v81: u32 = v80 ^ 1044965983u32;
    let mut v82: u32 = v17 as u32;
    let mut v83: u32 = v82 ^ 895465086u32;
    let mut v84: u32 = v81.wrapping_add(v83);
    let mut v85: u32 = v19 as u32;
    let mut v86: u32 = v85 & 2959161883u32;
    let mut v87: u32 = v86 ^ 268426647u32;
    let mut v88: u32 = v84 ^ 503304651u32;
    let mut v89: u32 = v32 & 1580234259u32;
    let mut v90: u32 = v89 ^ 1477453314u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 807422978u32;
    let mut v93: u32 = v90.wrapping_add(961947621u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v94 ^ 292955860u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 199660626u32;
    let mut v98: u32 = v95.wrapping_add(100616745u32);
    let mut v99: u32 = v98.wrapping_sub(v97);
    let mut v100: u32 = v84 << 1 as u64;
    let mut v101: u32 = v100 & 1006609302u32;
    let mut v102: u32 = v85 << 1 as u64;
    let mut v103: u32 = v102 & 1623196720u32;
    let mut v104: u32 = v103 ^ 1610613776u32;
    let mut v105: u64 = v11
        .wrapping_add(18446744073709551536 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u32 = v106 as u32;
    let mut v108: u32 = v107 ^ 2324320322u32;
    let mut v109: u32 = v108.wrapping_add(1u32);
    let mut v110: u32 = v109 ^ 1962917119u32;
    let mut v111: u32 = v109 << 1 as u64;
    let mut v112: u32 = v111 & 3925834238u32;
    let mut v113: u32 = v104.wrapping_add(v87);
    let mut v114: u32 = v113.wrapping_add(v110);
    let mut v115: u32 = v114.wrapping_add(v112);
    let mut v116: u32 = v115.wrapping_add(v88);
    let mut v117: u32 = v116.wrapping_add(v101);
    let mut v118: u32 = v117 << 1 as u64;
    let mut v119: u32 = v118.wrapping_add(1510167348u32);
    let mut v120: u32 = v119 & 2482588314u32;
    let mut v121: u32 = v117.wrapping_add(4143861479u32);
    let mut v122: u32 = v121.wrapping_sub(v120);
    let mut v123: u64 = v11
        .wrapping_add(18446744073709551472 as u64);
    let mut v124: u64 = prefix_read_sized::<4>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u64 = v124 & (1546376872 as u64);
    let mut v127: u64 = v126 ^ (1509277671 as u64);
    let mut v128: u64 = v11
        .wrapping_add(18446744073709551520 as u64);
    let mut v129: u64 = prefix_read_sized::<8>(ctx, v128);
    let mut v130: u64 = v129 & (2958493776 as u64);
    let mut v131: u64 = v130 ^ (1310736 as u64);
    let mut v132: u64 = v131.wrapping_add(v127);
    let mut v133: u32 = v42 ^ 1969835636u32;
    let mut v134: u32 = v42 << 1 as u64;
    let mut v135: u32 = v134 & 3939671272u32;
    let mut v136: u32 = v135.wrapping_add(v133);
    let mut v137: u32 = v125 ^ 384438283u32;
    let mut v138: u32 = v137.wrapping_add(1u32);
    let mut v139: u32 = v138 ^ 3221209081u32;
    let mut v140: u32 = v136.wrapping_add(v139);
    let mut v141: u32 = v138 << 1 as u64;
    let mut v142: u32 = v141 & 2147450866u32;
    let mut v143: u32 = v140.wrapping_add(v142);
    let mut v144: u64 = v11
        .wrapping_add(18446744073709551440 as u64);
    let mut v145: u64 = prefix_read_sized::<8>(ctx, v144);
    let mut v146: u32 = v145 as u32;
    let mut v147: u32 = v146.wrapping_add(1585345478u32);
    let mut v148: u64 = v147 as u64;
    let mut v149: u64 = v11
        .wrapping_add(18446744073709551544 as u64);
    let mut v150: u64 = prefix_read_sized::<8>(ctx, v149);
    let mut v151: u32 = v150 as u32;
    let mut v152: u32 = v151.wrapping_add(43798522u32);
    let mut v153: u32 = v152 ^ v147;
    let mut v154: u64 = v153 as u64;
    let mut v155: u32 = v153 & 893305733u32;
    let mut v156: u32 = v155 ^ 2570712860u32;
    prefix_write_sized::<8>(ctx, v144, v148);
    let mut v158: u32 = v147 ^ 2236565489u32;
    let mut v159: u32 = v158.wrapping_add(1u32);
    let mut v160: u32 = v159 ^ 526353918u32;
    let mut v161: u32 = v153 << 1 as u64;
    let mut v162: u64 = v161 as u64;
    let mut v163: u64 = v11
        .wrapping_add(18446744073709550624 as u64);
    prefix_write_sized::<8>(ctx, v163, v162);
    prefix_write_sized::<8>(ctx, v149, v154);
    let mut v166: u32 = v161 & 1780286730u32;
    let mut v167: u32 = v166 ^ 3723426807u32;
    let mut v168: u32 = v159 << 1 as u64;
    let mut v169: u32 = v168 & 1052707836u32;
    let mut v170: u32 = v143.wrapping_add(v160);
    let mut v171: u32 = v170.wrapping_add(v156);
    let mut v172: u32 = v171.wrapping_add(v169);
    let mut v173: u32 = v172.wrapping_add(v167);
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174.wrapping_add(1175186684u32);
    let mut v176: u32 = v175 & 2317980214u32;
    let mut v177: u32 = v173.wrapping_sub(v176);
    let mut v178: u32 = v99 ^ v122;
    let mut v179: u32 = v178 ^ 2014571078u32;
    let mut v180: u32 = v132 as u32;
    let mut v181: u32 = v180.wrapping_add(2785038993u32);
    let mut v182: u32 = v181.wrapping_add(v179);
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 729254950u32;
    let mut v185: u64 = v11
        .wrapping_add(18446744073709551456 as u64);
    let mut v186: u64 = prefix_read_sized::<8>(ctx, v185);
    let mut v187: u64 = v186 << 2 as u64;
    let mut v188: u64 = v187 & (2588077160 as u64);
    let mut v189: u64 = v26
        .wrapping_add(1294038581 as u64);
    let mut v190: u64 = v189.wrapping_sub(v188);
    let mut v191: u64 = v190 & (4294967295 as u64);
    let mut v192: u32 = v182.wrapping_add(364627475u32);
    let mut v193: u32 = v192.wrapping_sub(v184);
    let mut v194: u32 = v153 ^ 2704612643u32;
    let mut v195: u32 = v147 ^ v193;
    let mut v196: u32 = v195 ^ 1470224088u32;
    let mut v197: u32 = v196.wrapping_add(v194);
    let mut v198: u64 = v197 as u64;
    let mut v199: u64 = v28 ^ (2054945791 as u64);
    let mut v200: u64 = v11
        .wrapping_add(18446744073709551464 as u64);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v200);
    let mut v202: u64 = v201 ^ (2878728380 as u64);
    let mut v203: u64 = v28 << 1 as u64;
    let mut v204: u64 = v203 & (4109891582 as u64);
    let mut v205: u64 = v204.wrapping_add(v199);
    let mut v206: u64 = v205.wrapping_add(v202);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208.wrapping_add(185075714u32);
    let mut v210: u32 = v209 & 2191236116u32;
    let mut v211: u32 = v207.wrapping_add(3335639563u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u64 = v11
        .wrapping_add(18446744073709551496 as u64);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v215: u32 = v214 as u32;
    let mut v216: u32 = v212 ^ v215;
    let mut v217: u32 = v216 ^ 4131449041u32;
    let mut v218: u32 = v15 as u32;
    let mut v219: u32 = v218 ^ 2783985758u32;
    let mut v220: u32 = v217.wrapping_add(v219);
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 4203464146u32;
    let mut v223: u32 = v220.wrapping_sub(v222);
    let mut v224: u64 = v223 as u64;
    let mut v225: u32 = v32 & 1221308680u32;
    let mut v226: u32 = v225 ^ 1212321800u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 2416050176u32;
    let mut v229: u32 = v226.wrapping_add(3725657824u32);
    let mut v230: u32 = v229.wrapping_sub(v228);
    let mut v231: u32 = v230 ^ 1410354052u32;
    let mut v232: u32 = v231 << 1 as u64;
    let mut v233: u32 = v232 & 345641048u32;
    let mut v234: u32 = 0u32.wrapping_sub(v233);
    let mut v235: u64 = v234 as u64;
    let mut v236: u32 = v231.wrapping_add(239929916u32);
    let mut v237: u32 = v236.wrapping_sub(v233);
    let mut v238: u64 = v237 as u64;
    let mut v239: u32 = v177.wrapping_add(1746583449u32);
    let mut v240: u8 = ((v177 > 2548383846 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v241: u32 = v177 ^ 4294967295u32;
    let mut v242: u32 = v239 & v241;
    let mut v243: u8 = ((v239 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v244: u8 = v239 as u8;
    let mut v245: u8 = (v244 as u64 >> 4 as u64)
        as u8;
    let mut v246: u8 = v245 ^ v244;
    let mut v247: u8 = (v246 as u64 >> 2 as u64)
        as u8;
    let mut v248: u8 = v247 ^ v246;
    let mut v249: u8 = (v248 as u64 >> 1 as u64)
        as u8;
    let mut v250: u8 = v249 ^ v248;
    let mut v251: u64 = v239 as u64;
    *p0 = v191;
    *v1 = v148;
    *v2 = v224;
    *v4 = v238;
    *v6 = v235;
    *v8 = v198;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v214;
    *v18 = v19;
    *v20 = v251;
    *v22 = v23;
    *v24 = v201;
    *v25 = v26;
    *v27 = v15;
    let mut v268: u8 = v250 << 2 as u64;
    let mut v269: u8 = v268 & 4u8;
    let mut v270: u8 = v240;
    let mut v271: u8 = v269 | v270;
    let mut v272: u8 = v271 ^ 4u8;
    let mut v273: u64 = v272 as u64;
    let mut v274: u64 = (if v243 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v275: u32 = (v239 as u64 >> 24 as u64)
        as u32;
    let mut v276: u32 = v275 & 128u32;
    let mut v277: u64 = v276 as u64;
    let mut v278: u32 = (v242 as u64 >> 20 as u64)
        as u32;
    let mut v279: u32 = v278 & 2048u32;
    let mut v280: u64 = v279 as u64;
    let mut v281: u64 = v274 | v277;
    let mut v282: u64 = v281 | v280;
    let mut v283: u64 = v282 | v273;
    *v29 = v283;
    *v30 = 2245 as u64;
    return 2497579 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_261c2b(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v18 as u32;
    let mut v29: u32 = v28 ^ 2458932586u32;
    let mut v30: u32 = v29.wrapping_add(1u32);
    let mut v31: u32 = v30 ^ 3723351517u32;
    let mut v32: u32 = v8 as u32;
    let mut v33: u32 = v31.wrapping_add(v32);
    let mut v34: u32 = v30 << 1 as u64;
    let mut v35: u32 = v34 & 3151735738u32;
    let mut v36: u32 = v33.wrapping_add(v35);
    let mut v37: u32 = v36 << 1 as u64;
    let mut v38: u32 = v37.wrapping_add(1143231558u32);
    let mut v39: u32 = v38 & 2678907480u32;
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551536 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42 & 4294967263u32;
    let mut v44: u32 = v43 ^ 1586113414u32;
    let mut v45: u32 = v44 << 1 as u64;
    let mut v46: u32 = v45 & 172109726u32;
    let mut v47: u32 = v44.wrapping_add(86054895u32);
    let mut v48: u32 = v47.wrapping_sub(v46);
    let mut v49: u32 = v48 ^ 287643638u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 454504696u32;
    let mut v52: u32 = v49.wrapping_add(227252348u32);
    let mut v53: u32 = v52.wrapping_sub(v51);
    let mut v54: u32 = v42 & 32u32;
    let mut v55: u32 = v54 ^ 69207218u32;
    let mut v56: u32 = v55.wrapping_add(774280827u32);
    let mut v57: u32 = v3 as u32;
    let mut v58: u32 = v57.wrapping_add(2101732073u32);
    let mut v59: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u32 = v60 as u32;
    let mut v62: u64 = v60 & (4294967295 as u64);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u32 = v64 as u32;
    let mut v66: u32 = v65 ^ v61;
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v68, v67);
    let mut v70: u32 = v58 ^ v66;
    let mut v71: u32 = v70 ^ 2282457163u32;
    let mut v72: u32 = v56 ^ v53;
    let mut v73: u32 = v72 ^ 3340419164u32;
    let mut v74: u32 = v73.wrapping_add(v71);
    let mut v75: u32 = v74 << 1 as u64;
    let mut v76: u32 = v75.wrapping_add(2u32);
    let mut v77: u32 = v76 & 4111297048u32;
    let mut v78: u32 = v74.wrapping_add(2055648525u32);
    let mut v79: u32 = v78.wrapping_sub(v77);
    let mut v80: u32 = v5 as u32;
    let mut v81: u32 = v0 as u32;
    let mut v82: u32 = v81 & 3648925440u32;
    let mut v83: u32 = v82 ^ 1658276591u32;
    let mut v84: u32 = v81 << 1 as u64;
    let mut v85: u32 = v84 & 317478912u32;
    let mut v86: u32 = v85 ^ 306202624u32;
    let mut v87: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v22 as u32;
    let mut v91: u32 = v90 ^ 444960260u32;
    let mut v92: u32 = v91.wrapping_add(1u32);
    let mut v93: u32 = v92 ^ 1971055207u32;
    let mut v94: u32 = v92 << 1 as u64;
    let mut v95: u32 = v94 & 3942110414u32;
    let mut v96: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v97: u64 = prefix_read_sized::<4>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = v15 as u32;
    let mut v100: u32 = v99 ^ 2514371767u32;
    let mut v101: u32 = v100.wrapping_add(1u32);
    let mut v102: u32 = v101 ^ 3489065879u32;
    let mut v103: u32 = v101 << 1 as u64;
    let mut v104: u32 = v103 & 2683164462u32;
    let mut v105: u32 = v25 as u32;
    let mut v106: u32 = v105 ^ 1567345917u32;
    let mut v107: u32 = v106.wrapping_add(1u32);
    let mut v108: u32 = v107 ^ 2375991263u32;
    let mut v109: u32 = v107 << 1 as u64;
    let mut v110: u32 = v109 & 457015230u32;
    let mut v111: u32 = v65 ^ 3979266706u32;
    let mut v112: u32 = v86.wrapping_add(v83);
    let mut v113: u32 = v112.wrapping_add(v102);
    let mut v114: u32 = v113.wrapping_add(v104);
    let mut v115: u32 = v114.wrapping_add(v93);
    let mut v116: u32 = v115.wrapping_add(v95);
    let mut v117: u32 = v116.wrapping_add(v108);
    let mut v118: u32 = v117.wrapping_add(v110);
    let mut v119: u32 = v118.wrapping_add(v111);
    let mut v120: u32 = v119.wrapping_sub(v89);
    let mut v121: u32 = v120.wrapping_add(v98);
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122.wrapping_add(678415208u32);
    let mut v124: u32 = v123 & 3716486216u32;
    let mut v125: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v126: u64 = prefix_read_sized::<4>(ctx, v125);
    let mut v127: u32 = v126 as u32;
    let mut v128: u64 = v126 & (4294967295 as u64);
    let mut v129: u32 = v127 ^ 1749430544u32;
    let mut v130: u32 = v129.wrapping_add(1u32);
    let mut v131: u32 = v130 ^ 2105467775u32;
    let mut v132: u32 = v130 << 1 as u64;
    let mut v133: u32 = v132 & 4210935550u32;
    let mut v134: u32 = v79 ^ v80;
    let mut v135: u32 = v134 ^ 4132160348u32;
    let mut v136: u32 = v131.wrapping_add(2189499521u32);
    let mut v137: u32 = v136.wrapping_add(v133);
    let mut v138: u32 = v137.wrapping_add(v135);
    let mut v139: u32 = v138 ^ 993509375u32;
    let mut v140: u32 = v138 << 1 as u64;
    let mut v141: u32 = v140 & 1987018750u32;
    let mut v142: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v143: u64 = prefix_read_sized::<8>(ctx, v142);
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144 ^ 3108220729u32;
    let mut v146: u32 = v145.wrapping_add(3301457921u32);
    let mut v147: u32 = v146.wrapping_add(v139);
    let mut v148: u32 = v147.wrapping_add(v141);
    let mut v149: u32 = v148 ^ 2112839407u32;
    let mut v150: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    let mut v151: u64 = prefix_read_sized::<8>(ctx, v150);
    let mut v152: u32 = v151 as u32;
    let mut v153: u32 = v152 ^ 1935547933u32;
    let mut v154: u32 = v148 << 1 as u64;
    let mut v155: u32 = v154 & 4225678814u32;
    let mut v156: u32 = v153.wrapping_add(2182127889u32);
    let mut v157: u32 = v156.wrapping_add(v149);
    let mut v158: u32 = v157.wrapping_add(v155);
    let mut v159: u64 = v10
        .wrapping_add(18446744073709551384 as u64);
    let mut v160: u64 = prefix_read_sized::<4>(ctx, v159);
    let mut v161: u64 = (45704 as u64)
        .wrapping_sub(v160);
    let mut v162: u64 = v161 & (4294967295 as u64);
    let mut v163: u32 = v158 ^ 1870163955u32;
    let mut v164: u32 = v158 << 1 as u64;
    let mut v165: u32 = v164 & 3740327910u32;
    let mut v166: u32 = v28 ^ 2860948635u32;
    let mut v167: u32 = v166.wrapping_add(1u32);
    let mut v168: u32 = v167 ^ 4013281004u32;
    let mut v169: u32 = v167 << 1 as u64;
    let mut v170: u32 = v169 & 3731594712u32;
    let mut v171: u32 = v36.wrapping_add(1911069519u32);
    let mut v172: u32 = v171.wrapping_sub(v39);
    let mut v173: u64 = v172 as u64;
    let mut v174: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v174, v173);
    let mut v176: u32 = v172 ^ 1708794217u32;
    let mut v177: u32 = v176.wrapping_add(1u32);
    let mut v178: u32 = v177 ^ 1341835707u32;
    let mut v179: u64 = v178 as u64;
    let mut v180: u32 = v177 << 1 as u64;
    let mut v181: u32 = v180 & 2683671414u32;
    let mut v182: u32 = v170.wrapping_add(v168);
    let mut v183: u32 = v182.wrapping_add(v178);
    let mut v184: u32 = v183.wrapping_add(v181);
    let mut v185: u32 = v184.wrapping_add(v163);
    let mut v186: u32 = v185.wrapping_add(v165);
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187.wrapping_add(581824204u32);
    let mut v189: u32 = v188 & 1018204608u32;
    let mut v190: u32 = v186.wrapping_sub(v189);
    let mut v191: u64 = v190 as u64;
    let mut v192: u32 = v121.wrapping_add(2197450712u32);
    let mut v193: u32 = v192.wrapping_sub(v124);
    let mut v194: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 ^ 950117053u32;
    let mut v197: u32 = v196.wrapping_add(1u32);
    let mut v198: u32 = v197 ^ 2671697790u32;
    let mut v199: u32 = v193 ^ v61;
    let mut v200: u32 = v199 ^ 3067070482u32;
    let mut v201: u32 = v197 << 1 as u64;
    let mut v202: u32 = v201 & 1048428284u32;
    let mut v203: u32 = v198.wrapping_add(1623269506u32);
    let mut v204: u32 = v203.wrapping_add(v202);
    let mut v205: u32 = v204.wrapping_add(v200);
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 2814106542u32;
    let mut v208: u32 = v205.wrapping_sub(v207);
    let mut v209: u64 = v208 as u64;
    let mut v210: u64 = v10
        .wrapping_add(18446744073709550624 as u64);
    let mut v211: u64 = prefix_read_sized::<8>(ctx, v210);
    let mut v212: u64 = v211 & (4294967295 as u64);
    let mut v213: u64 = v212 ^ (571673832 as u64);
    let mut v214: u64 = v213 << 1 as u64;
    let mut v215: u64 = v214 & (2370246652 as u64);
    let mut v216: u64 = v213
        .wrapping_add(1185123327 as u64);
    let mut v217: u64 = v216.wrapping_sub(v215);
    let mut v218: u64 = v217 & (4294967295 as u64);
    let mut v219: u32 = v90 & 4294934527u32;
    let mut v220: u32 = v219 ^ 2686657753u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 2960309744u32;
    let mut v223: u32 = v220.wrapping_sub(v222);
    let mut v224: u32 = v223.wrapping_add(3627671288u32);
    let mut v225: u32 = v224 ^ 70639355u32;
    let mut v226: u8 = ((v224 == 70639355 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v227: u8 = v225 as u8;
    let mut v228: u8 = (v227 as u64 >> 4 as u64)
        as u8;
    let mut v229: u8 = v228 ^ v227;
    let mut v230: u8 = (v229 as u64 >> 2 as u64)
        as u8;
    let mut v231: u8 = v230 ^ v229;
    let mut v232: u8 = (v231 as u64 >> 1 as u64)
        as u8;
    let mut v233: u8 = v232 ^ v231;
    let mut v234: u64 = v225 as u64;
    let mut v235: u32 = v225 << 1 as u64;
    let mut v236: u64 = v235 as u64;
    *p0 = v191;
    *v1 = v62;
    *v2 = v234;
    *v4 = v209;
    *v6 = v236;
    *v7 = v179;
    *v9 = v10;
    *v11 = v12;
    *v13 = v218;
    *v14 = v143;
    *v16 = v151;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v128;
    *v24 = v162;
    let mut v253: u8 = v233 << 2 as u64;
    let mut v254: u8 = v253 & 4u8;
    let mut v255: u8 = v254 ^ 4u8;
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = (if v226 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v258: u32 = (v224 as u64 >> 24 as u64)
        as u32;
    let mut v259: u32 = v258 & 128u32;
    let mut v260: u64 = v259 as u64;
    let mut v261: u64 = v257 | v260;
    let mut v262: u64 = v261 | v256;
    *v26 = v262;
    *v27 = 2245 as u64;
    return 2498370 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_261f42(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v30: u64 = v7 & (3236708302 as u64);
    let mut v31: u64 = v3
        .wrapping_add(1618354151 as u64);
    let mut v32: u64 = v31.wrapping_sub(v30);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u32 = v5 as u32;
    let mut v35: u32 = v34.wrapping_add(1407053271u32);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v36, v22);
    let mut v38: u64 = v25 ^ v22;
    let mut v39: u32 = v38 as u32;
    let mut v40: u64 = v38 & (4294967295 as u64);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u32 = v35 ^ v39;
    let mut v44: u32 = v43 ^ 4076893347u32;
    let mut v45: u32 = v16 as u32;
    let mut v46: u32 = v45 ^ 1726058432u32;
    let mut v47: u32 = v44.wrapping_add(v46);
    let mut v48: u32 = v47 ^ 927940575u32;
    let mut v49: u32 = v18 as u32;
    let mut v50: u32 = v49 ^ 910261354u32;
    let mut v51: u32 = v47 << 1 as u64;
    let mut v52: u32 = v51 & 1855881150u32;
    let mut v53: u32 = v50.wrapping_add(3367026721u32);
    let mut v54: u32 = v53.wrapping_add(v48);
    let mut v55: u32 = v54.wrapping_add(v52);
    let mut v56: u32 = v55 ^ 712243871u32;
    let mut v57: u32 = v55 << 1 as u64;
    let mut v58: u32 = v57 & 1424487742u32;
    let mut v59: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    prefix_write_sized::<8>(ctx, v59, v20);
    let mut v61: u32 = v20 as u32;
    let mut v62: u32 = v61 ^ 367480356u32;
    let mut v63: u32 = v56.wrapping_add(v62);
    let mut v64: u32 = v63.wrapping_add(v58);
    let mut v65: u32 = v64 << 1 as u64;
    let mut v66: u32 = v65.wrapping_add(186124994u32);
    let mut v67: u32 = v66 & 450827422u32;
    let mut v68: u64 = v10
        .wrapping_add(18446744073709551376 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u32 = v69 as u32;
    let mut v71: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v70 as u64
    } else {
        (v70 as u64)
            << (16 as u64 & 31 as u64)
            | v70 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v72: u64 = v71 as u64;
    prefix_write_sized::<8>(ctx, v68, v72);
    let mut v74: u64 = v18 & (4294967295 as u64);
    let mut v75: u64 = v74 ^ (2433320564 as u64);
    let mut v76: u64 = v75
        .wrapping_add(3951874355 as u64);
    let mut v77: u64 = v76 & (4294967295 as u64);
    let mut v78: u64 = v77 ^ (3212300279 as u64);
    let mut v79: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v79, v75);
    let mut v81: u64 = v75 << 1 as u64;
    let mut v82: u64 = v81
        .wrapping_add(1461297766 as u64);
    let mut v83: u64 = v82 & (2129633262 as u64);
    let mut v84: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v85 & (4246329317 as u64);
    let mut v87: u64 = v86 ^ (3422513946 as u64);
    let mut v88: u32 = v85 as u32;
    let mut v89: u32 = v88 << 1 as u64;
    let mut v90: u64 = v89 as u64;
    let mut v91: u64 = v10
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<4>(ctx, v91, v90);
    let mut v93: u32 = v89 & 4195495882u32;
    let mut v94: u32 = v93 ^ 1744841162u32;
    let mut v95: u64 = v94 as u64;
    let mut v96: u32 = v27 as u32;
    let mut v97: u32 = v96 & 32768u32;
    let mut v98: u32 = v97.wrapping_mul(3u32);
    let mut v99: u64 = v98 as u64;
    let mut v100: u64 = v0
        .wrapping_add(1873756230 as u64);
    let mut v101: u64 = v100 & (4294967295 as u64);
    let mut v102: u64 = v10
        .wrapping_add(18446744073709551384 as u64);
    prefix_write_sized::<8>(ctx, v102, v101);
    let mut v104: u64 = v14 & (3608781414 as u64);
    let mut v105: u64 = v104 ^ (1176569571 as u64);
    let mut v106: u64 = v14 << 1 as u64;
    let mut v107: u64 = v106 & (2922529988 as u64);
    let mut v108: u64 = v107 ^ (1946024763 as u64);
    let mut v109: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    let mut v110: u64 = prefix_read_sized::<8>(ctx, v109);
    let mut v111: u64 = v110 & (947306770 as u64);
    let mut v112: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113 & (1348731396 as u64);
    let mut v115: u64 = v114 ^ (1348469248 as u64);
    let mut v116: u32 = v64.wrapping_add(3808137136u32);
    let mut v117: u32 = v116.wrapping_sub(v67);
    let mut v118: u64 = v117 as u64;
    let mut v119: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<8>(ctx, v119, v118);
    let mut v121: u8 = ((v97 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v122: u32 = (v97 as u64 >> 14 as u64)
        as u32;
    let mut v123: u32 = (if v121 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v124: u32 = v123 | v122;
    let mut v125: u64 = v10
        .wrapping_add(18446744073709551032 as u64);
    let mut v126: u64 = prefix_read_sized::<4>(ctx, v125);
    let mut v127: u32 = v126 as u32;
    let mut v128: u32 = v124.wrapping_add(v127);
    let mut v129: u64 = v128 as u64;
    let mut v130: u32 = (v97 as u64 >> 15 as u64)
        as u32;
    let mut v131: u32 = v130 ^ 1u32;
    let mut v132: u32 = v131.wrapping_add(v127);
    let mut v133: u64 = v132 as i32 as u64;
    let mut v134: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v135: u64 = v133 << 2 as u64;
    let mut v136: u64 = v134.wrapping_add(v135);
    let mut v137: u64 = prefix_read_sized::<4>(ctx, v136);
    let mut v138: u64 = v137 << 32 as u64;
    let mut v139: u64 = (v138 as i64 >> 32 as u64)
        as u64;
    let mut v140: u64 = p1
        .wrapping_add(2495118 as u64);
    let mut v141: u64 = v139.wrapping_add(v140);
    let mut v142: u8 = ((v141 < v139) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v143: u64 = (18446744073707056497 as u64)
        .wrapping_sub(p1);
    let mut v144: u64 = v143 ^ v139;
    let mut v145: u64 = v141 ^ v139;
    let mut v146: u64 = v145 & v144;
    let mut v147: u8 = ((v141 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v148: u8 = v141 as u8;
    let mut v149: u8 = (v148 as u64 >> 4 as u64)
        as u8;
    let mut v150: u8 = v149 ^ v148;
    let mut v151: u8 = (v150 as u64 >> 2 as u64)
        as u8;
    let mut v152: u8 = v151 ^ v150;
    let mut v153: u8 = (v152 as u64 >> 1 as u64)
        as u8;
    let mut v154: u8 = v153 ^ v152;
    *p0 = v141;
    *v1 = v140;
    *v2 = v33;
    *v4 = v115;
    *v6 = v99;
    *v8 = v111;
    *v9 = v10;
    *v11 = v12;
    *v13 = v108;
    *v15 = v83;
    *v17 = v95;
    *v19 = 633274748 as u64;
    *v21 = v87;
    *v23 = v78;
    *v24 = v105;
    *v26 = v129;
    let mut v171: u8 = v154 << 2 as u64;
    let mut v172: u8 = v171 & 4u8;
    let mut v173: u8 = v142;
    let mut v174: u8 = v172 | v173;
    let mut v175: u8 = v174 ^ 4u8;
    let mut v176: u64 = v175 as u64;
    let mut v177: u64 = (if v147 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v178: u64 = v141 >> 56 as u64;
    let mut v179: u64 = v178 & (128 as u64);
    let mut v180: u64 = v146 >> 52 as u64;
    let mut v181: u64 = v180 & (2048 as u64);
    let mut v182: u64 = v179 | v177;
    let mut v183: u64 = v182 | v181;
    let mut v184: u64 = v183 | v176;
    *v28 = v184;
    *v29 = 2245 as u64;
    let mut v187: u64 = v141.wrapping_sub(p1);
    return v187;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2620f1(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v7 as u32;
    let mut v32: u32 = v31 ^ 1574892255u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = 233014252u32.wrapping_sub(v33);
    let mut v35: u32 = v34 & 270769164u32;
    let mut v36: u32 = v35 ^ 4292870133u32;
    let mut v37: u32 = v36.wrapping_sub(v32);
    let mut v38: u32 = v37.wrapping_add(2476707938u32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v28 << 32 as u64;
    let mut v41: u64 = v28
        .wrapping_add(4294967290 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v44: u64 = (v40 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(2498801 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073707052814 as u64)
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
    let mut v64: u64 = v50.wrapping_sub(p1);
    *p0 = v50;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v49;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v39;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v42;
    let mut v81: u8 = v63 << 2 as u64;
    let mut v82: u8 = v81 & 4u8;
    let mut v83: u8 = v51;
    let mut v84: u8 = v82 | v83;
    let mut v85: u8 = v84 ^ 4u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = v50 >> 56 as u64;
    let mut v89: u64 = v88 & (128 as u64);
    let mut v90: u64 = v55 >> 52 as u64;
    let mut v91: u64 = v90 & (2048 as u64);
    let mut v92: u64 = v89 | v87;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 | v86;
    *v29 = v94;
    *v30 = 2245 as u64;
    return v64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26213a(ctx: *mut super::prefix_context, 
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
    let mut v204: u64 = v203 as u64;
    let mut v205: u32 = v203.wrapping_add(82871373u32);
    let mut v206: u64 = v205 as u64;
    let mut v207: u32 = v168 & 1986383981u32;
    let mut v208: u32 = v207 ^ 572637225u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 2227208408u32;
    let mut v211: u32 = v208.wrapping_add(1256875518u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v212 ^ 242906619u32;
    let mut v214: u32 = v213 << 1 as u64;
    let mut v215: u32 = v214 & 310935834u32;
    let mut v216: u32 = v213.wrapping_add(155476111u32);
    let mut v217: u32 = v216.wrapping_sub(v215);
    let mut v218: u64 = v217 as u64;
    let mut v219: u32 = v98 ^ 1439549838u32;
    let mut v220: u32 = v219.wrapping_add(1u32);
    let mut v221: u32 = v220 ^ 4275565292u32;
    let mut v222: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v223: u64 = prefix_read_sized::<8>(ctx, v222);
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v188 ^ v224;
    let mut v226: u32 = v225 ^ 2481262089u32;
    let mut v227: u32 = v220 << 1 as u64;
    let mut v228: u32 = v227 & 4256163288u32;
    let mut v229: u32 = v228.wrapping_add(v221);
    let mut v230: u32 = v229.wrapping_add(v226);
    let mut v231: u32 = v230.wrapping_add(19402004u32);
    let mut v232: u32 = v230 << 1 as u64;
    let mut v233: u32 = v232.wrapping_add(38804008u32);
    let mut v234: u32 = v233 & 1431081816u32;
    let mut v235: u32 = v231.wrapping_sub(v234);
    let mut v236: u64 = v235 as u64;
    let mut v237: u32 = v198 ^ 2141388671u32;
    let mut v238: u64 = v9
        .wrapping_add(18446744073709551384 as u64);
    let mut v239: u64 = prefix_read_sized::<8>(ctx, v238);
    let mut v240: u32 = v239 as u32;
    let mut v241: u32 = v240 ^ 3056833181u32;
    let mut v242: u32 = v198 << 1 as u64;
    let mut v243: u32 = v242 & 4282777342u32;
    let mut v244: u32 = v241.wrapping_add(2153578625u32);
    let mut v245: u32 = v244.wrapping_add(v237);
    let mut v246: u32 = v245.wrapping_add(v243);
    let mut v247: u64 = v246 as u64;
    let mut v248: u32 = v240 ^ v191;
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v251: u64 = prefix_read_sized::<8>(ctx, v250);
    let mut v252: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v252, v249);
    let mut v254: u32 = v251 as u32;
    let mut v255: u32 = v248 ^ v254;
    let mut v256: u64 = v255 as u64;
    let mut v257: u32 = v246 ^ 4294803391u32;
    let mut v258: u8 = ((v246 == 4294803391 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v259: u8 = ((v246 as i32
        > 4294967295 as u64 as i32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v260: u8 = v257 as u8;
    let mut v261: u8 = (v260 as u64 >> 4 as u64)
        as u8;
    let mut v262: u8 = v261 ^ v260;
    let mut v263: u8 = (v262 as u64 >> 2 as u64)
        as u8;
    let mut v264: u8 = v263 ^ v262;
    let mut v265: u8 = (v264 as u64 >> 1 as u64)
        as u8;
    let mut v266: u8 = v265 ^ v264;
    let mut v267: u64 = v257 as u64;
    *p0 = v247;
    *v0 = v256;
    *v1 = v206;
    *v3 = v267;
    *v5 = v236;
    *v6 = v256;
    *v8 = v9;
    *v10 = v11;
    *v12 = v204;
    *v14 = v167;
    *v16 = v194;
    *v18 = v239;
    *v20 = v223;
    *v22 = v218;
    *v24 = v190;
    *v26 = v97;
    let mut v284: u8 = v266 << 2 as u64;
    let mut v285: u8 = v284 & 4u8;
    let mut v286: u8 = v285 ^ 4u8;
    let mut v287: u64 = v286 as u64;
    let mut v288: u64 = (if v258 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v289: u64 = (if v259 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v290: u64 = v289 | v288;
    let mut v291: u64 = v290 | v287;
    *v28 = v291;
    *v29 = 2245 as u64;
    return 2499660 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26244c(ctx: *mut super::prefix_context, 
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
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = v10 ^ (3271488246 as u64);
    let mut v33: u64 = v0 << 1 as u64;
    let mut v34: u64 = v33 & (4294639486 as u64);
    let mut v35: u64 = v6.wrapping_add(v34);
    let mut v36: u64 = v35.wrapping_add(v32);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37 << 1 as u64;
    let mut v39: u32 = v38.wrapping_add(327810u32);
    let mut v40: u32 = v39 & 3080558290u32;
    let mut v41: u64 = v12
        .wrapping_add(18446744073709551544 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43 & 1507071162u32;
    let mut v45: u32 = v44 ^ 1652390871u32;
    let mut v46: u64 = v12
        .wrapping_add(18446744073709550624 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48 & 2728929604u32;
    let mut v50: u32 = v49 ^ 570427456u32;
    let mut v51: u32 = v8 as u32;
    let mut v52: u32 = v51.wrapping_add(715540908u32);
    let mut v53: u64 = v12
        .wrapping_add(18446744073709551536 as u64);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u32 = v54 as u32;
    let mut v56: u64 = v12
        .wrapping_add(18446744073709551520 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = v52 ^ v55;
    let mut v60: u32 = v59 ^ v58;
    let mut v61: u32 = v60 ^ 2482755879u32;
    let mut v62: u64 = v12
        .wrapping_add(18446744073709551472 as u64);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64 ^ 790888010u32;
    let mut v66: u32 = v65.wrapping_add(v61);
    let mut v67: u32 = v66 << 1 as u64;
    let mut v68: u32 = v67 & 1217668246u32;
    let mut v69: u32 = v66.wrapping_add(608834123u32);
    let mut v70: u32 = v69.wrapping_sub(v68);
    let mut v71: u64 = v12
        .wrapping_add(18446744073709551032 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u32 = v72 as u32;
    let mut v74: u32 = v20 as u32;
    let mut v75: u32 = v74 ^ 1158990107u32;
    let mut v76: u32 = v70 ^ v73;
    let mut v77: u32 = v76 ^ 1459318580u32;
    let mut v78: u32 = v45.wrapping_add(2357362713u32);
    let mut v79: u32 = v78.wrapping_add(v50);
    let mut v80: u32 = v79.wrapping_add(v77);
    let mut v81: u32 = v80 ^ 4242208111u32;
    let mut v82: u32 = v80 << 1 as u64;
    let mut v83: u32 = v82 & 4189448926u32;
    let mut v84: u32 = v75.wrapping_add(4257572606u32);
    let mut v85: u32 = v84 ^ 104891392u32;
    let mut v86: u32 = v28 as u32;
    let mut v87: u32 = v86 & 487957459u32;
    let mut v88: u32 = v87 ^ 2968189590u32;
    let mut v89: u32 = v75 << 1 as u64;
    let mut v90: u32 = v89.wrapping_add(4220177916u32);
    let mut v91: u32 = v90 & 4085184510u32;
    let mut v92: u32 = v86 << 1 as u64;
    let mut v93: u32 = v92 & 975767332u32;
    let mut v94: u32 = v93 ^ 438829568u32;
    let mut v95: u32 = v4 as u32;
    let mut v96: u32 = v95 & 4220177916u32;
    let mut v97: u32 = v96 ^ 2112584690u32;
    let mut v98: u32 = v2 as u32;
    let mut v99: u64 = v2 & (4294967295 as u64);
    let mut v100: u64 = v99 ^ (1540258000 as u64);
    prefix_write_sized::<4>(ctx, v46, v100);
    let mut v102: u32 = v16 as u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103.wrapping_add(165742746u32);
    let mut v105: u32 = v104 & 4061502328u32;
    let mut v106: u32 = v105 ^ 67608u32;
    let mut v107: u32 = v37.wrapping_add(1540443050u32);
    let mut v108: u32 = v107.wrapping_sub(v40);
    let mut v109: u64 = v108 as u64;
    let mut v110: u32 = v22 as u32;
    let mut v111: u32 = v110 ^ 2663298756u32;
    let mut v112: u32 = v24 as u32;
    let mut v113: u32 = v112 ^ 312942084u32;
    let mut v114: u32 = v113.wrapping_add(1u32);
    let mut v115: u32 = v114 ^ 812580841u32;
    let mut v116: u64 = v12
        .wrapping_add(18446744073709551464 as u64);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v117 ^ v26;
    let mut v119: u32 = v118 as u32;
    let mut v120: u32 = v119 ^ 2012016765u32;
    let mut v121: u64 = v12
        .wrapping_add(18446744073709551400 as u64);
    let mut v122: u64 = prefix_read_sized::<8>(ctx, v121);
    let mut v123: u32 = v122 as u32;
    let mut v124: u32 = v123 ^ 2580671088u32;
    let mut v125: u32 = v124.wrapping_add(v120);
    let mut v126: u32 = v125 ^ 1607438763u32;
    let mut v127: u32 = v125 << 1 as u64;
    let mut v128: u32 = v127 & 3214877526u32;
    let mut v129: u32 = v114 << 1 as u64;
    let mut v130: u32 = v129 & 1625161682u32;
    let mut v131: u32 = v130.wrapping_add(v115);
    let mut v132: u32 = v131.wrapping_add(v126);
    let mut v133: u32 = v132.wrapping_add(v128);
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134.wrapping_add(528669912u32);
    let mut v136: u32 = v135 & 589838974u32;
    let mut v137: u32 = v133.wrapping_sub(v136);
    let mut v138: u32 = v137.wrapping_add(2169867179u32);
    let mut v139: u32 = v112 & 3933282721u32;
    let mut v140: u32 = v139 ^ 571548833u32;
    let mut v141: u64 = v140 as u64;
    let mut v142: u64 = v12
        .wrapping_add(18446744073709550528 as u64);
    let mut v143: u64 = prefix_read_sized::<4>(ctx, v142);
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144 & 3504358210u32;
    let mut v146: u32 = v145 ^ 3219111613u32;
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v12
        .wrapping_add(18446744073709551280 as u64);
    let mut v149: u64 = prefix_read_sized::<8>(ctx, v148);
    let mut v150: u32 = v149 as u32;
    let mut v151: u32 = v150 ^ 1157336038u32;
    let mut v152: u32 = v138 ^ 294919487u32;
    let mut v153: u32 = v152 & v151;
    let mut v154: u32 = v153 << 1 as u64;
    let mut v155: u32 = v154 & 1587258514u32;
    let mut v156: u32 = v153.wrapping_sub(v155);
    let mut v157: u32 = v156 << 1 as u64;
    let mut v158: u32 = v157.wrapping_add(1587258514u32);
    let mut v159: u32 = v158 ^ 3898438256u32;
    let mut v160: u32 = v158 << 1 as u64;
    let mut v161: u32 = v160 & 1838001604u32;
    let mut v162: u32 = v161 ^ 755304708u32;
    let mut v163: u64 = v12
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<8>(ctx, v163, v2);
    let mut v165: u32 = v98 ^ 174336883u32;
    let mut v166: u32 = v165.wrapping_add(3245976381u32);
    let mut v167: u32 = v166.wrapping_add(v97);
    let mut v168: u32 = v167.wrapping_add(v106);
    let mut v169: u32 = v168.wrapping_add(v111);
    let mut v170: u32 = v169.wrapping_add(v85);
    let mut v171: u32 = v170.wrapping_sub(v91);
    let mut v172: u32 = v171.wrapping_add(v88);
    let mut v173: u32 = v172.wrapping_add(v94);
    let mut v174: u32 = v173.wrapping_add(v81);
    let mut v175: u32 = v174.wrapping_add(v83);
    let mut v176: u64 = v12
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v176, v109);
    let mut v178: u32 = v108 ^ 2452575307u32;
    let mut v179: u32 = v178.wrapping_add(1u32);
    let mut v180: u32 = v123 ^ 275432998u32;
    let mut v181: u32 = v18 as u32;
    let mut v182: u32 = v181 ^ 1815925172u32;
    let mut v183: u32 = v180.wrapping_add(v182);
    let mut v184: u32 = v175 ^ 4202673560u32;
    let mut v185: u32 = v175 << 1 as u64;
    let mut v186: u32 = v185 & 4110379824u32;
    let mut v187: u32 = v179 ^ 4043010040u32;
    let mut v188: u32 = v179 & 4043010040u32;
    let mut v189: u64 = v188 as u64;
    prefix_write_sized::<8>(ctx, v142, v189);
    let mut v191: u32 = v184.wrapping_add(v187);
    let mut v192: u32 = v191.wrapping_add(v186);
    let mut v193: u64 = v192 as u64;
    prefix_write_sized::<8>(ctx, v71, v193);
    let mut v195: u32 = v183 ^ 2128214783u32;
    let mut v196: u64 = v195 as u64;
    let mut v197: u32 = v138 ^ v150;
    let mut v198: u32 = v197 ^ 1433376473u32;
    let mut v199: u32 = v198.wrapping_add(1228482846u32);
    let mut v200: u32 = v199.wrapping_add(v159);
    let mut v201: u32 = v200.wrapping_add(v162);
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 2178088700u32;
    let mut v204: u32 = v201.wrapping_add(1089044350u32);
    let mut v205: u32 = v204.wrapping_sub(v203);
    let mut v206: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207 ^ 985879018u32;
    let mut v209: u32 = v208.wrapping_add(1u32);
    let mut v210: u32 = v209 ^ 4015521695u32;
    let mut v211: u64 = v210 as u64;
    let mut v212: u32 = v209 & 4015521695u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u32 = v183 << 1 as u64;
    let mut v215: u32 = v214 & 4256429566u32;
    let mut v216: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = v217 ^ 3299674761u32;
    let mut v219: u32 = v218.wrapping_add(1u32);
    let mut v220: u32 = v219 ^ 2933317407u32;
    let mut v221: u32 = v195.wrapping_add(v140);
    let mut v222: u32 = v221.wrapping_add(v146);
    let mut v223: u32 = v222.wrapping_add(v215);
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224.wrapping_add(4266263044u32);
    let mut v226: u32 = v225 & 3121076968u32;
    let mut v227: u32 = v223.wrapping_add(3693670006u32);
    let mut v228: u32 = v227.wrapping_sub(v226);
    let mut v229: u64 = v228 as u64;
    let mut v230: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v231: u32 = v230 as u32;
    let mut v232: u32 = v205 ^ v231;
    let mut v233: u32 = v232 ^ 2100157084u32;
    let mut v234: u32 = v219 << 1 as u64;
    let mut v235: u32 = v234 & 1571667518u32;
    let mut v236: u32 = v220.wrapping_add(1361649889u32);
    let mut v237: u32 = v236.wrapping_add(v235);
    let mut v238: u32 = v237.wrapping_add(v233);
    let mut v239: u32 = v238 ^ 2130558841u32;
    let mut v240: u64 = v12
        .wrapping_add(18446744073709551440 as u64);
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v240);
    let mut v242: u32 = v241 as u32;
    let mut v243: u32 = v242 ^ 2455354792u32;
    let mut v244: u32 = v243.wrapping_add(1u32);
    let mut v245: u32 = v244 ^ 1274994687u32;
    let mut v246: u64 = v245 as u64;
    let mut v247: u32 = v244 & 3422478335u32;
    let mut v248: u64 = v247 as u64;
    let mut v249: u32 = v238 << 1 as u64;
    let mut v250: u32 = v249 & 4261117682u32;
    let mut v251: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v252: u32 = v251 as u32;
    let mut v253: u32 = v252 ^ 3681474483u32;
    let mut v254: u64 = v253 as u64;
    let mut v255: u32 = v212 << 1 as u64;
    let mut v256: u32 = v247 << 1 as u64;
    let mut v257: u32 = v255.wrapping_add(v210);
    let mut v258: u32 = v257.wrapping_add(v253);
    let mut v259: u32 = v258.wrapping_add(v245);
    let mut v260: u32 = v259.wrapping_add(v256);
    let mut v261: u32 = v260.wrapping_add(v239);
    let mut v262: u32 = v261.wrapping_add(v250);
    let mut v263: u32 = v262.wrapping_add(1168859369u32);
    let mut v264: u8 = ((v262 > 3126107926 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v265: u32 = v262 ^ 4294967295u32;
    let mut v266: u32 = v263 & v265;
    let mut v267: u8 = ((v263 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v268: u8 = v263 as u8;
    let mut v269: u8 = (v268 as u64 >> 4 as u64)
        as u8;
    let mut v270: u8 = v269 ^ v268;
    let mut v271: u8 = (v270 as u64 >> 2 as u64)
        as u8;
    let mut v272: u8 = v271 ^ v270;
    let mut v273: u8 = (v272 as u64 >> 1 as u64)
        as u8;
    let mut v274: u8 = v273 ^ v272;
    let mut v275: u64 = v263 as u64;
    *p0 = v275;
    *v1 = v196;
    *v3 = v213;
    *v5 = v254;
    *v7 = v248;
    *v9 = v246;
    *v11 = v12;
    *v13 = v14;
    *v15 = v141;
    *v17 = v229;
    *v19 = v211;
    *v21 = v22;
    *v23 = v24;
    *v25 = v147;
    *v27 = v149;
    *v29 = v109;
    let mut v292: u8 = v274 << 2 as u64;
    let mut v293: u8 = v292 & 4u8;
    let mut v294: u8 = v264;
    let mut v295: u8 = v293 | v294;
    let mut v296: u8 = v295 ^ 4u8;
    let mut v297: u64 = v296 as u64;
    let mut v298: u64 = (if v267 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v299: u32 = (v263 as u64 >> 24 as u64)
        as u32;
    let mut v300: u32 = v299 & 128u32;
    let mut v301: u64 = v300 as u64;
    let mut v302: u32 = (v266 as u64 >> 20 as u64)
        as u32;
    let mut v303: u32 = v302 & 2048u32;
    let mut v304: u64 = v303 as u64;
    let mut v305: u64 = v298 | v301;
    let mut v306: u64 = v305 | v304;
    let mut v307: u64 = v306 | v297;
    *v30 = v307;
    *v31 = 2245 as u64;
    return 2500510 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26279e(ctx: *mut super::prefix_context, 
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
    let mut v12: u64 = *v11;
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u32 = v0 as u32;
    let mut v27: u32 = v26 << 1 as u64;
    let mut v28: u32 = v27 & 868539356u32;
    let mut v29: u32 = v26.wrapping_add(434269678u32);
    let mut v30: u32 = v29.wrapping_sub(v28);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33 ^ 201820938u32;
    let mut v35: u32 = v34.wrapping_add(1u32);
    let mut v36: u32 = v35 ^ 3805730635u32;
    let mut v37: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v30 ^ v39;
    let mut v41: u32 = v40 ^ 1442721368u32;
    let mut v42: u32 = v35 << 1 as u64;
    let mut v43: u32 = v42 & 3316493974u32;
    let mut v44: u32 = v41.wrapping_add(489236661u32);
    let mut v45: u32 = v44.wrapping_add(v36);
    let mut v46: u32 = v45.wrapping_add(v43);
    let mut v47: u32 = v46 ^ 1269279327u32;
    let mut v48: u32 = v46 << 1 as u64;
    let mut v49: u32 = v48 & 2538558654u32;
    let mut v50: u32 = v49.wrapping_add(v47);
    let mut v51: u32 = v50.wrapping_add(72897953u32);
    let mut v52: u32 = v51 & 134217728u32;
    let mut v53: u64 = v52 as u64;
    let mut v54: u32 = v15 as u32;
    let mut v55: u32 = v54 ^ 239618080u32;
    let mut v56: u32 = v17 as u32;
    let mut v57: u32 = v56 & 2202971324u32;
    let mut v58: u32 = v57 ^ 4026061378u32;
    let mut v59: u64 = v58 as u64;
    let mut v60: u32 = v57 << 1 as u64;
    let mut v61: u32 = v60 ^ 809336u32;
    let mut v62: u64 = v61 as u64;
    let mut v63: u32 = v50.wrapping_add(3025687969u32);
    let mut v64: u32 = v63 & 4160749567u32;
    let mut v65: u32 = v63 << 1 as u64;
    let mut v66: u32 = v65 & 4017637814u32;
    let mut v67: u32 = v64.wrapping_add(2008818907u32);
    let mut v68: u32 = v67.wrapping_sub(v66);
    let mut v69: u64 = v68 as u64;
    let mut v70: u32 = v52 & v55;
    let mut v71: u8 = ((v70 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v72: u64 = v71 as u64;
    let mut v73: u32 = (v70 as u64 >> 27 as u64)
        as u32;
    let mut v74: u32 = v73 ^ 1u32;
    let mut v75: u32 = v74.wrapping_mul(101u32);
    let mut v76: u32 = (if v71 as i32 != 0 {
        0 as u64
    } else {
        8 as u64
    }) as u32;
    let mut v77: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u32 = v78 as u32;
    let mut v80: u32 = v76.wrapping_add(v79);
    let mut v81: u32 = v80.wrapping_add(v75);
    let mut v82: u64 = v81 as u64;
    let mut v83: u32 = v74.wrapping_add(v79);
    let mut v84: u64 = v83 as i32 as u64;
    let mut v85: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v86: u64 = v84 << 2 as u64;
    let mut v87: u64 = v86.wrapping_add(v85);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 << 32 as u64;
    let mut v90: u64 = (v89 as i64 >> 32 as u64)
        as u64;
    let mut v91: u64 = p1
        .wrapping_add(2498874 as u64);
    let mut v92: u64 = v90.wrapping_add(v91);
    let mut v93: u8 = ((v92 < v90) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v94: u64 = (18446744073707052741 as u64)
        .wrapping_sub(p1);
    let mut v95: u64 = v94 ^ v90;
    let mut v96: u64 = v92 ^ v90;
    let mut v97: u64 = v96 & v95;
    let mut v98: u8 = ((v92 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v99: u8 = v92 as u8;
    let mut v100: u8 = (v99 as u64 >> 4 as u64)
        as u8;
    let mut v101: u8 = v100 ^ v99;
    let mut v102: u8 = (v101 as u64 >> 2 as u64)
        as u8;
    let mut v103: u8 = v102 ^ v101;
    let mut v104: u8 = (v103 as u64 >> 1 as u64)
        as u8;
    let mut v105: u8 = v104 ^ v103;
    *p0 = v85;
    *v1 = v53;
    *v2 = v92;
    *v3 = v82;
    *v4 = v85;
    *v5 = v72;
    *v6 = v7;
    *v8 = v9;
    *v10 = v69;
    *v11 = v12;
    *v13 = v59;
    *v14 = v15;
    *v16 = v62;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v122: u8 = v105 << 2 as u64;
    let mut v123: u8 = v122 & 4u8;
    let mut v124: u8 = v93;
    let mut v125: u8 = v123 | v124;
    let mut v126: u8 = v125 ^ 4u8;
    let mut v127: u64 = v126 as u64;
    let mut v128: u64 = (if v98 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v129: u64 = v92 >> 56 as u64;
    let mut v130: u64 = v129 & (128 as u64);
    let mut v131: u64 = v97 >> 52 as u64;
    let mut v132: u64 = v131 & (2048 as u64);
    let mut v133: u64 = v130 | v128;
    let mut v134: u64 = v133 | v132;
    let mut v135: u64 = v134 | v127;
    *v24 = v135;
    *v25 = 2245 as u64;
    let mut v138: u64 = v92.wrapping_sub(p1);
    return v138;
}
pub(crate) unsafe fn temari_spc_prefix_caller_262882(ctx: *mut super::prefix_context, 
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
pub(crate) unsafe fn temari_spc_prefix_caller_2629a0(ctx: *mut super::prefix_context, 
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
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v0
        .wrapping_add(3571748583 as u64);
    let mut v28: u64 = v27.wrapping_add(v4);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    prefix_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709551536 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u64 = v35 & (1363908767 as u64);
    let mut v38: u64 = v37 ^ (25866271 as u64);
    let mut v39: u64 = v16 ^ v33;
    let mut v40: u64 = v39 ^ (2639338156 as u64);
    let mut v41: u64 = v8 & (579219518 as u64);
    let mut v42: u64 = v41 ^ (4261142465 as u64);
    let mut v43: u64 = v40.wrapping_add(v42);
    let mut v44: u64 = v43.wrapping_add(v38);
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_add(3212271489u32);
    let mut v47: u32 = v46 ^ 2000158708u32;
    let mut v48: u32 = v46 << 1 as u64;
    let mut v49: u32 = v48 & 4000317416u32;
    let mut v50: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u32 = v51 as u32;
    let mut v53: u32 = v52 & 1384356796u32;
    let mut v54: u32 = v53 ^ 1037592551u32;
    let mut v55: u32 = v52 << 1 as u64;
    let mut v56: u32 = v55 & 2684817696u32;
    let mut v57: u32 = v56 ^ 2147946528u32;
    let mut v58: u32 = v57.wrapping_add(v54);
    let mut v59: u32 = v58.wrapping_add(v47);
    let mut v60: u32 = v59.wrapping_add(v49);
    let mut v61: u32 = v60 << 1 as u64;
    let mut v62: u32 = v61.wrapping_add(383264370u32);
    let mut v63: u32 = v62 & 3796550268u32;
    let mut v64: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u32 = v65 as u32;
    let mut v67: u32 = v66 & 1437622241u32;
    let mut v68: u32 = v67 ^ 1150289665u32;
    let mut v69: u32 = v68 << 1 as u64;
    let mut v70: u32 = v69 & 39894658u32;
    let mut v71: u32 = v68.wrapping_add(695328601u32);
    let mut v72: u32 = v71.wrapping_sub(v70);
    let mut v73: u32 = v72 ^ 49536345u32;
    let mut v74: u32 = v73 << 1 as u64;
    let mut v75: u32 = v74 & 2651232644u32;
    let mut v76: u32 = v73.wrapping_add(1325616322u32);
    let mut v77: u32 = v76.wrapping_sub(v75);
    let mut v78: u64 = v10
        .wrapping_add(18446744073709550624 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 ^ v14;
    let mut v81: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    let mut v82: u64 = prefix_read_sized::<8>(ctx, v81);
    let mut v83: u64 = v80 ^ v82;
    let mut v84: u64 = v83 & (4294967295 as u64);
    let mut v85: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v85, v84);
    let mut v87: u32 = v60.wrapping_add(2089907319u32);
    let mut v88: u32 = v87.wrapping_sub(v63);
    let mut v89: u64 = v18.wrapping_add(v6);
    let mut v90: u64 = v89.wrapping_add(v21);
    let mut v91: u32 = v90 as u32;
    let mut v92: u32 = v91.wrapping_add(268501250u32);
    let mut v93: u32 = v92 ^ 2147422811u32;
    let mut v94: u64 = v10
        .wrapping_add(18446744073709551280 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u32 = v95 as u32;
    let mut v97: u32 = v96 ^ 2961181247u32;
    let mut v98: u32 = v92 << 1 as u64;
    let mut v99: u32 = v98 & 4294845622u32;
    let mut v100: u32 = v93.wrapping_add(2147544485u32);
    let mut v101: u32 = v100.wrapping_add(v99);
    let mut v102: u32 = v101.wrapping_add(v97);
    let mut v103: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105 & 2201927544u32;
    let mut v107: u32 = v106 ^ 36052288u32;
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108 & 75307040u32;
    let mut v110: u32 = v107.wrapping_add(37735572u32);
    let mut v111: u32 = v110.wrapping_sub(v109);
    let mut v112: u32 = v111 ^ 79163087u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 474143970u32;
    let mut v115: u32 = v112.wrapping_add(237071989u32);
    let mut v116: u32 = v115.wrapping_sub(v114);
    let mut v117: u32 = v102 ^ 4009532173u32;
    let mut v118: u32 = v102 << 1 as u64;
    let mut v119: u32 = v118 & 3724097050u32;
    let mut v120: u32 = v36 ^ 1023507411u32;
    let mut v121: u32 = v120.wrapping_add(285435123u32);
    let mut v122: u32 = v121.wrapping_add(v117);
    let mut v123: u32 = v122.wrapping_add(v119);
    let mut v124: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    let mut v125: u64 = prefix_read_sized::<8>(ctx, v124);
    let mut v126: u32 = v125 as u32;
    let mut v127: u32 = v126 ^ 4241139853u32;
    let mut v128: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v129: u64 = prefix_read_sized::<8>(ctx, v128);
    let mut v130: u32 = v129 as u32;
    let mut v131: u32 = v88 ^ v130;
    let mut v132: u32 = v131 ^ v105;
    let mut v133: u32 = v132 ^ 2713106807u32;
    let mut v134: u32 = v133.wrapping_add(v127);
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 1975607792u32;
    let mut v137: u32 = v123 ^ 4227782551u32;
    let mut v138: u32 = v134.wrapping_add(987803896u32);
    let mut v139: u32 = v138.wrapping_sub(v136);
    let mut v140: u32 = v52 ^ 1382055164u32;
    let mut v141: u32 = v140.wrapping_add(1u32);
    let mut v142: u32 = v123 << 1 as u64;
    let mut v143: u32 = v142 & 4160597806u32;
    let mut v144: u32 = v141 ^ 4169068031u32;
    let mut v145: u32 = v141 << 1 as u64;
    let mut v146: u32 = v145 & 4043168766u32;
    let mut v147: u32 = v146.wrapping_add(v144);
    let mut v148: u32 = v147.wrapping_add(v137);
    let mut v149: u32 = v148.wrapping_add(v143);
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150.wrapping_add(386168020u32);
    let mut v152: u32 = v151 & 2649187066u32;
    let mut v153: u32 = v149.wrapping_add(1517677543u32);
    let mut v154: u32 = v153.wrapping_sub(v152);
    let mut v155: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v156: u64 = prefix_read_sized::<8>(ctx, v155);
    let mut v157: u32 = v156 as u32;
    let mut v158: u32 = v157 ^ 3034486310u32;
    let mut v159: u32 = v158.wrapping_add(1u32);
    let mut v160: u32 = v159 ^ 3753893725u32;
    let mut v161: u32 = v77 ^ v139;
    let mut v162: u32 = v161 ^ 1608626234u32;
    let mut v163: u32 = v159 << 1 as u64;
    let mut v164: u32 = v163 & 3212820154u32;
    let mut v165: u32 = v160.wrapping_add(541073571u32);
    let mut v166: u32 = v165.wrapping_add(v164);
    let mut v167: u32 = v166.wrapping_add(v162);
    let mut v168: u32 = v167 ^ 1342012411u32;
    let mut v169: u32 = v52 ^ 639502808u32;
    let mut v170: u32 = v169.wrapping_add(1u32);
    let mut v171: u32 = v170 ^ 2884630290u32;
    let mut v172: u32 = v36 ^ v96;
    let mut v173: u32 = v172 ^ 3937517636u32;
    let mut v174: u32 = v173.wrapping_add(v171);
    let mut v175: u64 = v174 as u64;
    let mut v176: u32 = v130 & 3566852454u32;
    let mut v177: u32 = v170 << 1 as u64;
    let mut v178: u32 = v177 & 1474293284u32;
    let mut v179: u32 = v178.wrapping_add(1410337006u32);
    let mut v180: u32 = v179.wrapping_add(v174);
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 728625310u32;
    let mut v183: u32 = v180.wrapping_add(364312655u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u32 = v176 ^ v184;
    let mut v186: u32 = v185 ^ v105;
    let mut v187: u64 = v186 as u64;
    let mut v188: u64 = v10
        .wrapping_add(18446744073709551384 as u64);
    let mut v189: u64 = prefix_read_sized::<8>(ctx, v188);
    let mut v190: u32 = v189 as u32;
    let mut v191: u32 = v190 ^ 137955116u32;
    let mut v192: u32 = v167 << 1 as u64;
    let mut v193: u32 = v192 & 2684024822u32;
    let mut v194: u32 = v191.wrapping_add(2952954885u32);
    let mut v195: u32 = v194.wrapping_add(v168);
    let mut v196: u32 = v195.wrapping_add(v193);
    let mut v197: u32 = v196 ^ 2129384375u32;
    let mut v198: u32 = v130 ^ 329912307u32;
    let mut v199: u32 = v198.wrapping_add(1u32);
    let mut v200: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v200);
    let mut v202: u32 = v201 as u32;
    let mut v203: u32 = v202 ^ 3501344927u32;
    let mut v204: u32 = v199 ^ 2075750271u32;
    let mut v205: u32 = v196 << 1 as u64;
    let mut v206: u32 = v205 & 4258768750u32;
    let mut v207: u32 = v203.wrapping_add(2165582921u32);
    let mut v208: u32 = v207.wrapping_add(v197);
    let mut v209: u32 = v208.wrapping_add(v206);
    let mut v210: u32 = v209 ^ 2813324027u32;
    let mut v211: u64 = v210 as u64;
    let mut v212: u32 = v209 & 665840379u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u32 = v116 ^ v154;
    let mut v215: u32 = v214 ^ 1147329291u32;
    let mut v216: u32 = v199 << 1 as u64;
    let mut v217: u32 = v216 & 4151500542u32;
    let mut v218: u32 = v204.wrapping_add(2219217025u32);
    let mut v219: u32 = v218.wrapping_add(v217);
    let mut v220: u32 = v219.wrapping_add(v215);
    let mut v221: u32 = v220 ^ 3556738571u32;
    let mut v222: u32 = v126 ^ 2518266114u32;
    let mut v223: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224 ^ 991429703u32;
    let mut v226: u32 = v225.wrapping_add(1u32);
    let mut v227: u32 = v220 << 1 as u64;
    let mut v228: u32 = v227 & 2818509846u32;
    let mut v229: u32 = v222.wrapping_add(738228725u32);
    let mut v230: u32 = v229.wrapping_add(v221);
    let mut v231: u32 = v230.wrapping_add(v228);
    let mut v232: u64 = v231 as u64;
    let mut v233: u32 = v226 ^ 3464445939u32;
    let mut v234: u64 = v233 as u64;
    let mut v235: u32 = v226 & 3464445939u32;
    let mut v236: u8 = ((v235 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v237: u8 = v235 as u8;
    let mut v238: u8 = (v237 as u64 >> 4 as u64)
        as u8;
    let mut v239: u8 = v238 ^ v237;
    let mut v240: u8 = (v239 as u64 >> 2 as u64)
        as u8;
    let mut v241: u8 = v240 ^ v239;
    let mut v242: u8 = (v241 as u64 >> 1 as u64)
        as u8;
    let mut v243: u8 = v242 ^ v241;
    let mut v244: u64 = v235 as u64;
    let mut v245: u32 = v212 << 1 as u64;
    let mut v246: u32 = v245.wrapping_add(v210);
    let mut v247: u64 = v246 as u64;
    *p0 = v247;
    *v1 = v175;
    *v2 = v213;
    *v3 = v244;
    *v5 = v211;
    *v7 = v232;
    *v9 = v10;
    *v11 = v12;
    *v13 = v189;
    *v15 = v51;
    *v17 = v129;
    *v19 = v187;
    *v20 = v223;
    *v22 = v82;
    *v23 = v234;
    *v24 = v35;
    let mut v264: u8 = v243 << 2 as u64;
    let mut v265: u8 = v264 & 4u8;
    let mut v266: u8 = v265 ^ 4u8;
    let mut v267: u64 = v266 as u64;
    let mut v268: u64 = (if v236 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v269: u32 = (v226 as u64 >> 24 as u64)
        as u32;
    let mut v270: u32 = v269 & 128u32;
    let mut v271: u64 = v270 as u64;
    let mut v272: u64 = v268 | v271;
    let mut v273: u64 = v272 | v267;
    *v25 = v273;
    *v26 = 2245 as u64;
    return 2501870 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_262cee(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v23 ^ (3891950121 as u64);
    let mut v31: u64 = v30.wrapping_add(v0);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_add(1481643269u32);
    let mut v34: u32 = v15 as u32;
    let mut v35: u32 = v34 ^ 1482909971u32;
    let mut v36: u32 = v35.wrapping_add(1u32);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38 ^ v27;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v36 ^ 4121952247u32;
    let mut v42: u32 = v40 ^ 1705558469u32;
    let mut v43: u32 = v36 << 1 as u64;
    let mut v44: u32 = v43 & 3948937198u32;
    let mut v45: u32 = v44.wrapping_add(v41);
    let mut v46: u32 = v45.wrapping_add(v42);
    let mut v47: u64 = v7 ^ (1071054583 as u64);
    let mut v48: u32 = v46 << 1 as u64;
    let mut v49: u32 = v48.wrapping_add(346030098u32);
    let mut v50: u32 = v49 & 2335151970u32;
    let mut v51: u32 = v33 ^ 1517591621u32;
    let mut v52: u64 = v51 as u64;
    prefix_write_sized::<8>(ctx, v37, v52);
    let mut v54: u32 = v33 & 3665075269u32;
    let mut v55: u64 = v54 as u64;
    let mut v56: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u32 = v46.wrapping_add(1340591034u32);
    let mut v59: u32 = v58.wrapping_sub(v50);
    let mut v60: u64 = v7 << 1 as u64;
    let mut v61: u64 = v60 & (2142109166 as u64);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64 ^ 2570658591u32;
    let mut v66: u32 = v65.wrapping_add(1u32);
    let mut v67: u32 = v66 ^ 4118544383u32;
    let mut v68: u64 = v4 << 1 as u64;
    let mut v69: u64 = v47.wrapping_add(v68);
    let mut v70: u64 = v69.wrapping_add(v61);
    let mut v71: u64 = v70.wrapping_add(v25);
    let mut v72: u32 = v71 as u32;
    let mut v73: u32 = v17 as u32;
    let mut v74: u32 = v73 ^ 2422432075u32;
    let mut v75: u32 = v74.wrapping_add(1u32);
    let mut v76: u32 = v13 as u32;
    let mut v77: u32 = v76 ^ 2678174732u32;
    let mut v78: u32 = v66 << 1 as u64;
    let mut v79: u32 = v78 & 3942121470u32;
    let mut v80: u32 = v77.wrapping_add(4230856983u32);
    let mut v81: u32 = v80.wrapping_add(v72);
    let mut v82: u32 = v81.wrapping_add(v67);
    let mut v83: u32 = v82.wrapping_add(v79);
    let mut v84: u32 = v83 ^ 2109718271u32;
    let mut v85: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u32 = v86 as u32;
    let mut v88: u32 = v87 ^ 589881114u32;
    let mut v89: u32 = v75 ^ 3154050927u32;
    let mut v90: u32 = v83 << 1 as u64;
    let mut v91: u32 = v90 & 4219436542u32;
    let mut v92: u32 = v88.wrapping_add(2185249026u32);
    let mut v93: u32 = v92.wrapping_add(v84);
    let mut v94: u32 = v93.wrapping_add(v91);
    let mut v95: u32 = v94 ^ 2142605054u32;
    let mut v96: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v97: u64 = prefix_read_sized::<4>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u64 = v97 & (4294967295 as u64);
    let mut v100: u32 = v59 ^ v98;
    let mut v101: u32 = v100 ^ 4252417062u32;
    let mut v102: u32 = v87 << 1 as u64;
    let mut v103: u32 = v102 ^ 3115205066u32;
    let mut v104: u32 = v103.wrapping_add(2u32);
    let mut v105: u32 = v75 << 1 as u64;
    let mut v106: u32 = v105 & 2013134558u32;
    let mut v107: u32 = v89.wrapping_add(1140916369u32);
    let mut v108: u32 = v107.wrapping_add(v106);
    let mut v109: u32 = v108.wrapping_add(v101);
    let mut v110: u32 = v109 << 1 as u64;
    let mut v111: u32 = v110 & 2391304246u32;
    let mut v112: u32 = v104 ^ 4014365675u32;
    let mut v113: u32 = v109.wrapping_add(1195652123u32);
    let mut v114: u32 = v113.wrapping_sub(v111);
    let mut v115: u32 = v104 << 1 as u64;
    let mut v116: u32 = v115 & 3733764052u32;
    let mut v117: u32 = v21 as u32;
    let mut v118: u32 = v117 ^ 4232291118u32;
    let mut v119: u32 = v118.wrapping_add(1u32);
    let mut v120: u32 = v119 ^ 2138941103u32;
    let mut v121: u32 = v94 << 1 as u64;
    let mut v122: u32 = v121 & 4285210108u32;
    let mut v123: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v125 ^ 3908442456u32;
    let mut v127: u32 = v126.wrapping_add(2432963863u32);
    let mut v128: u32 = v127.wrapping_add(v112);
    let mut v129: u32 = v128.wrapping_add(v116);
    let mut v130: u32 = v129.wrapping_add(v95);
    let mut v131: u32 = v130.wrapping_add(v122);
    let mut v132: u32 = v131 ^ 1610593983u32;
    let mut v133: u64 = v132 as u64;
    let mut v134: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v134, v133);
    let mut v136: u32 = v131 & 3758077631u32;
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v139: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v140: u32 = v139 as u32;
    let mut v141: u32 = v114 ^ v140;
    let mut v142: u32 = v141 ^ 92088602u32;
    let mut v143: u32 = v119 << 1 as u64;
    let mut v144: u32 = v143 & 4277882206u32;
    let mut v145: u32 = v120.wrapping_add(2156026193u32);
    let mut v146: u32 = v145.wrapping_add(v144);
    let mut v147: u32 = v146.wrapping_add(v142);
    let mut v148: u32 = v117 ^ 3178478907u32;
    let mut v149: u32 = v148.wrapping_add(1u32);
    let mut v150: u32 = v19 as u32;
    let mut v151: u32 = v150 ^ 245585099u32;
    let mut v152: u32 = v140 ^ 1141030765u32;
    let mut v153: u32 = v152.wrapping_add(v151);
    let mut v154: u32 = v153 ^ 2076180203u32;
    let mut v155: u32 = v153 << 1 as u64;
    let mut v156: u32 = v155 & 4152360406u32;
    let mut v157: u32 = v149 ^ 2738745951u32;
    let mut v158: u32 = v147 ^ 502747126u32;
    let mut v159: u32 = v149 << 1 as u64;
    let mut v160: u32 = v159 & 1182524606u32;
    let mut v161: u32 = v157.wrapping_add(3775008438u32);
    let mut v162: u32 = v161.wrapping_add(v160);
    let mut v163: u32 = v162.wrapping_add(v154);
    let mut v164: u32 = v163.wrapping_add(v156);
    let mut v165: u64 = v164 as u64;
    let mut v166: u32 = v64 ^ 3582300273u32;
    let mut v167: u32 = v166.wrapping_add(1u32);
    let mut v168: u32 = v147 << 1 as u64;
    let mut v169: u32 = v168 & 1005494252u32;
    let mut v170: u32 = v167 ^ 1941961906u32;
    let mut v171: u64 = v9
        .wrapping_add(18446744073709551384 as u64);
    let mut v172: u64 = prefix_read_sized::<8>(ctx, v171);
    let mut v173: u32 = v167 << 1 as u64;
    let mut v174: u32 = v173 & 3883923812u32;
    let mut v175: u32 = v172 as u32;
    let mut v176: u32 = v175 ^ 2287796884u32;
    let mut v177: u32 = v170.wrapping_add(1850258264u32);
    let mut v178: u32 = v177.wrapping_add(v174);
    let mut v179: u32 = v178.wrapping_add(v176);
    let mut v180: u32 = v179.wrapping_add(v158);
    let mut v181: u32 = v180.wrapping_add(v169);
    let mut v182: u32 = v181 ^ 267382745u32;
    let mut v183: u32 = v87 ^ 1124701619u32;
    let mut v184: u32 = v182.wrapping_add(v183);
    let mut v185: u32 = v181 << 1 as u64;
    let mut v186: u32 = v185 & 534765490u32;
    let mut v187: u32 = v184.wrapping_add(v186);
    let mut v188: u64 = v187 as u64;
    let mut v189: u32 = v187.wrapping_add(4027584551u32);
    let mut v190: u64 = v189 as u64;
    let mut v191: u64 = v9
        .wrapping_add(18446744073709551280 as u64);
    prefix_write_sized::<8>(ctx, v191, v190);
    let mut v193: u32 = v34 ^ 2089711384u32;
    let mut v194: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v195: u64 = prefix_read_sized::<4>(ctx, v194);
    let mut v196: u32 = v195 as u32;
    let mut v197: u32 = v193.wrapping_add(v196);
    let mut v198: u32 = v197 ^ 2138961642u32;
    let mut v199: u32 = v197 & 4286445290u32;
    let mut v200: u64 = v199 as u64;
    let mut v201: u32 = v98 ^ 729301447u32;
    let mut v202: u32 = v199 << 1 as u64;
    let mut v203: u32 = v201.wrapping_add(2156005654u32);
    let mut v204: u32 = v203.wrapping_add(v198);
    let mut v205: u32 = v204.wrapping_add(v202);
    let mut v206: u64 = v9
        .wrapping_add(18446744073709551440 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u32 = v207 as u32;
    let mut v209: u32 = v208 ^ 23591009u32;
    let mut v210: u32 = v209.wrapping_add(1u32);
    let mut v211: u32 = v210 ^ 4005458937u32;
    let mut v212: u64 = v211 as u64;
    let mut v213: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v215: u32 = v214 as u32;
    let mut v216: u32 = v215 ^ 1212369935u32;
    let mut v217: u32 = v211.wrapping_add(v216);
    let mut v218: u32 = v210 << 1 as u64;
    let mut v219: u32 = v218 & 3715950578u32;
    let mut v220: u32 = v217.wrapping_add(v219);
    let mut v221: u32 = v220.wrapping_add(289508359u32);
    let mut v222: u32 = v205 ^ 1865367005u32;
    let mut v223: u32 = v220 << 1 as u64;
    let mut v224: u32 = v223.wrapping_add(579016718u32);
    let mut v225: u32 = v224 & 1967735282u32;
    let mut v226: u32 = v221.wrapping_sub(v225);
    let mut v227: u64 = v226 as u64;
    let mut v228: u32 = v208 ^ 986639009u32;
    let mut v229: u32 = v228.wrapping_add(1u32);
    let mut v230: u32 = v205 << 1 as u64;
    let mut v231: u32 = v230 & 3730734010u32;
    let mut v232: u32 = v229 ^ 2078929151u32;
    let mut v233: u32 = v222.wrapping_add(v232);
    let mut v234: u32 = v233.wrapping_add(v231);
    let mut v235: u64 = v234 as u64;
    let mut v236: u64 = v124 & (524288 as u64);
    let mut v237: u32 = v229 << 1 as u64;
    let mut v238: u32 = v237 & 4157858302u32;
    let mut v239: u32 = v234.wrapping_add(v238);
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240.wrapping_add(701342280u32);
    let mut v242: u32 = v241 & 674525458u32;
    let mut v243: u32 = v239.wrapping_sub(v242);
    let mut v244: u64 = v243 as u64;
    let mut v245: u32 = v125 & 504459791u32;
    let mut v246: u8 = ((v245 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v247: u8 = v245 as u8;
    let mut v248: u8 = (v247 as u64 >> 2 as u64)
        as u8;
    let mut v249: u8 = v248 ^ v247;
    let mut v250: u8 = (v249 as u64 >> 1 as u64)
        as u8;
    let mut v251: u8 = v250 ^ v249;
    let mut v252: u64 = v124 & (504459791 as u64);
    let mut v253: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<4>(ctx, v253, v252);
    let mut v255: u64 = v124 << 1 as u64;
    let mut v256: u64 = v255 & (4294967294 as u64);
    *p0 = v256;
    *v1 = v207;
    *v2 = v235;
    *v3 = v244;
    *v5 = v212;
    *v6 = v236;
    *v8 = v9;
    *v10 = v11;
    *v12 = v124;
    *v14 = v200;
    *v16 = v124;
    *v18 = v188;
    *v20 = v165;
    *v22 = v227;
    *v24 = v99;
    *v26 = v137;
    let mut v273: u8 = v251 << 2 as u64;
    let mut v274: u8 = v273 & 4u8;
    let mut v275: u8 = v274 ^ 4u8;
    let mut v276: u64 = v275 as u64;
    let mut v277: u64 = (if v246 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v278: u64 = v277 | v276;
    *v28 = v278;
    *v29 = 2245 as u64;
    return 2502715 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26303b(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = v0 & (472048666 as u64);
    let mut v26: u64 = v6
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<4>(ctx, v26, v25);
    let mut v28: u64 = v4 & (4294967295 as u64);
    let mut v29: u8 = ((v28 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v30: u32 = v4 as u32;
    let mut v31: u32 = (v30 as u64 >> 19 as u64)
        as u32;
    let mut v32: u64 = v2
        .wrapping_add(687933869 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v20
        .wrapping_add(983867641 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v37: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v38: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v39: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v40: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v41: u32 = v31.wrapping_mul(7u32);
    let mut v42: u32 = v29 as u32;
    let mut v43: u32 = (if v29 as i32 != 0 {
        96 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v44: u32 = v41 | v43;
    let mut v45: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = v44.wrapping_add(v47);
    let mut v49: u64 = v48 as u64;
    let mut v50: u32 = v47.wrapping_add(v42);
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v16 << 1 as u64;
    let mut v53: u64 = v52
        .wrapping_add(3760201806 as u64);
    let mut v54: u64 = v53 & (4294967294 as u64);
    let mut v55: u64 = v6
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<4>(ctx, v55, v54);
    let mut v57: u64 = v50 as i32 as u64;
    let mut v58: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v59: u64 = v57 << 2 as u64;
    let mut v60: u64 = v59.wrapping_add(v58);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v61 << 32 as u64;
    let mut v63: u64 = (v62 as i64 >> 32 as u64)
        as u64;
    let mut v64: u64 = p1
        .wrapping_add(2501024 as u64);
    let mut v65: u64 = v63.wrapping_add(v64);
    let mut v66: u8 = ((v65 < v63) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v67: u64 = (18446744073707050591 as u64)
        .wrapping_sub(p1);
    let mut v68: u64 = v67 ^ v63;
    let mut v69: u64 = v65 ^ v63;
    let mut v70: u64 = v69 & v68;
    let mut v71: u8 = ((v65 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v72: u8 = v65 as u8;
    let mut v73: u8 = (v72 as u64 >> 4 as u64) as u8;
    let mut v74: u8 = v73 ^ v72;
    let mut v75: u8 = (v74 as u64 >> 2 as u64) as u8;
    let mut v76: u8 = v75 ^ v74;
    let mut v77: u8 = (v76 as u64 >> 1 as u64) as u8;
    let mut v78: u8 = v77 ^ v76;
    *p0 = v65;
    *v40 = v49;
    *v39 = v64;
    *v1 = v33;
    *v38 = v51;
    *v3 = v58;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v35;
    *v21 = v22;
    *v23 = v24;
    let mut v95: u8 = v78 << 2 as u64;
    let mut v96: u8 = v95 & 4u8;
    let mut v97: u8 = v66;
    let mut v98: u8 = v96 | v97;
    let mut v99: u8 = v98 ^ 4u8;
    let mut v100: u64 = v99 as u64;
    let mut v101: u64 = (if v71 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v102: u64 = v65 >> 56 as u64;
    let mut v103: u64 = v102 & (128 as u64);
    let mut v104: u64 = v70 >> 52 as u64;
    let mut v105: u64 = v104 & (2048 as u64);
    let mut v106: u64 = v103 | v101;
    let mut v107: u64 = v106 | v105;
    let mut v108: u64 = v107 | v100;
    *v37 = v108;
    *v36 = 2245 as u64;
    let mut v111: u64 = v65.wrapping_sub(p1);
    return v111;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2630a5(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2146435072 as u64);
    let mut v33: u64 = v32 & (1908568000 as u64);
    let mut v34: u64 = v30
        .wrapping_add(953759712 as u64);
    let mut v35: u64 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v1 << 32 as u64;
    let mut v38: u64 = v1
        .wrapping_add(4294967209 as u64);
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
        .wrapping_add(2502821 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v46) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073707048794 as u64)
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
pub(crate) unsafe fn temari_spc_prefix_caller_263100(ctx: *mut super::prefix_context, 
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
pub(crate) unsafe fn temari_spc_prefix_caller_263156(ctx: *mut super::prefix_context, 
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
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u64 = v160 as u64;
    let mut v162: u32 = v81 ^ 2847244400u32;
    let mut v163: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v164: u64 = prefix_read_sized::<4>(ctx, v163);
    let mut v165: u32 = v164 as u32;
    let mut v166: u32 = v162.wrapping_add(v165);
    let mut v167: u32 = v166 << 1 as u64;
    let mut v168: u32 = v167 & 145085608u32;
    let mut v169: u32 = v166.wrapping_sub(v168);
    let mut v170: u64 = v169 as u64;
    let mut v171: u32 = v94 ^ 835366713u32;
    let mut v172: u32 = v171.wrapping_add(1u32);
    let mut v173: u32 = v172 ^ 1609517694u32;
    let mut v174: u64 = v77 ^ v22;
    let mut v175: u64 = v174 ^ v80;
    let mut v176: u64 = v175 ^ v54;
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v177 ^ 4204737942u32;
    let mut v179: u32 = v173.wrapping_add(v178);
    let mut v180: u64 = v179 as u64;
    let mut v181: u32 = v179.wrapping_add(2685449602u32);
    let mut v182: u32 = v172 << 1 as u64;
    let mut v183: u32 = v182 & 3219035388u32;
    let mut v184: u32 = v181.wrapping_add(v183);
    let mut v185: u64 = v184 as u64;
    let mut v186: u64 = v10
        .wrapping_add(18446744073709551424 as u64);
    let mut v187: u64 = prefix_read_sized::<8>(ctx, v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189.wrapping_add(1368662016u32);
    let mut v191: u32 = v190 & 4283646272u32;
    let mut v192: u32 = v188.wrapping_add(678670496u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u64 = v10
        .wrapping_add(18446744073709551360 as u64);
    let mut v195: u64 = prefix_read_sized::<4>(ctx, v194);
    let mut v196: u32 = v195 as u32;
    let mut v197: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    let mut v198: u64 = prefix_read_sized::<8>(ctx, v197);
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = v199.wrapping_add(3297360282u32);
    let mut v201: u64 = v200 as u64;
    let mut v202: u32 = v193 ^ v196;
    let mut v203: u32 = v202 ^ v200;
    let mut v204: u32 = v203 ^ 857112463u32;
    let mut v205: u32 = v204 << 1 as u64;
    let mut v206: u32 = v205 & 3202326946u32;
    let mut v207: u32 = v204.wrapping_add(1601163473u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u64 = v208 as u64;
    let mut v210: u32 = v94 & 1204898512u32;
    let mut v211: u32 = v210 ^ 125911184u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 102798464u32;
    let mut v214: u32 = v211.wrapping_add(456322889u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v215 ^ 166915660u32;
    let mut v217: u32 = v216 << 1 as u64;
    let mut v218: u32 = v217 & 1690724610u32;
    let mut v219: u32 = v216.wrapping_sub(v218);
    let mut v220: u32 = v219.wrapping_add(845362345u32);
    let mut v221: u64 = v220 as u64;
    let mut v222: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v223: u64 = prefix_read_sized::<4>(ctx, v222);
    let mut v224: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v225: u64 = v224 ^ v223;
    let mut v226: u32 = v225 as u32;
    let mut v227: u32 = v145.wrapping_add(3848460149u32);
    let mut v228: u32 = v227.wrapping_sub(v148);
    let mut v229: u64 = prefix_read_sized::<4>(ctx, v137);
    let mut v230: u32 = v229 as u32;
    let mut v231: u32 = v228 ^ v226;
    let mut v232: u32 = v231 ^ v230;
    let mut v233: u32 = v232 ^ 1169548965u32;
    let mut v234: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 ^ 1773931818u32;
    let mut v237: u32 = v233.wrapping_add(v236);
    let mut v238: u32 = v237 ^ 935034773u32;
    let mut v239: u32 = v237 << 1 as u64;
    let mut v240: u32 = v239 & 1870069546u32;
    let mut v241: u32 = v90 ^ 3124854355u32;
    let mut v242: u32 = v241.wrapping_add(1u32);
    let mut v243: u32 = v242 ^ 4235981310u32;
    let mut v244: u32 = v242 << 1 as u64;
    let mut v245: u32 = v244 & 4176995324u32;
    let mut v246: u32 = v245.wrapping_add(v243);
    let mut v247: u32 = v246.wrapping_add(v238);
    let mut v248: u32 = v247.wrapping_add(v240);
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249.wrapping_add(2542869722u32);
    let mut v251: u32 = v250 & 2673580732u32;
    let mut v252: u32 = v248.wrapping_add(460741579u32);
    let mut v253: u32 = v252.wrapping_sub(v251);
    let mut v254: u32 = v253 ^ v220;
    let mut v255: u64 = v254 as u64;
    let mut v256: u32 = v60 & 3331041961u32;
    let mut v257: u32 = v256 ^ 67242024u32;
    let mut v258: u8 = ((v256 == 67242024 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v259: u8 = v257 as u8;
    let mut v260: u8 = (v259 as u64 >> 4 as u64)
        as u8;
    let mut v261: u8 = v260 ^ v259;
    let mut v262: u8 = (v261 as u64 >> 2 as u64)
        as u8;
    let mut v263: u8 = v262 ^ v261;
    let mut v264: u8 = (v263 as u64 >> 1 as u64)
        as u8;
    let mut v265: u8 = v264 ^ v263;
    let mut v266: u64 = v257 as u64;
    let mut v267: u32 = v257 << 1 as u64;
    let mut v268: u64 = v267 as u64;
    *p0 = v170;
    *v1 = v209;
    *v2 = v161;
    *v3 = v255;
    *v5 = v266;
    *v7 = v268;
    *v9 = v10;
    *v11 = v12;
    *v13 = v89;
    *v15 = v234;
    *v16 = v80;
    *v17 = v221;
    *v19 = v185;
    *v21 = v180;
    *v23 = v14;
    *v24 = v201;
    let mut v285: u8 = v265 << 2 as u64;
    let mut v286: u8 = v285 & 4u8;
    let mut v287: u8 = v286 ^ 4u8;
    let mut v288: u64 = v287 as u64;
    let mut v289: u64 = (if v258 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v290: u64 = v14 >> 24 as u64;
    let mut v291: u64 = v290 & (128 as u64);
    let mut v292: u64 = v289 | v291;
    let mut v293: u64 = v292 | v288;
    *v26 = v293;
    *v27 = 2245 as u64;
    return 2503826 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_263492(ctx: *mut super::prefix_context, 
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
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v31: u32 = v10 as u32;
    let mut v32: u32 = v31 & 2281981202u32;
    let mut v33: u32 = v8 as u32;
    let mut v34: u32 = v33.wrapping_add(2084709325u32);
    let mut v35: u32 = v34.wrapping_sub(v32);
    let mut v36: u32 = v35 ^ 818557404u32;
    let mut v37: u32 = v36 << 1 as u64;
    let mut v38: u32 = v37 & 148795254u32;
    let mut v39: u32 = v36.wrapping_add(91174843u32);
    let mut v40: u32 = v39.wrapping_sub(v38);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v12
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<4>(ctx, v42, v41);
    let mut v44: u32 = v6 as u32;
    let mut v45: u32 = v44 ^ 685683378u32;
    let mut v46: u32 = v26 as u32;
    let mut v47: u32 = v46 ^ 4075806125u32;
    let mut v48: u32 = v47.wrapping_add(v45);
    let mut v49: u32 = v4 as u32;
    let mut v50: u32 = v49.wrapping_add(1988284413u32);
    let mut v51: u32 = v20 as u32;
    let mut v52: u32 = v50 ^ v51;
    let mut v53: u32 = v52 ^ 3496724222u32;
    let mut v54: u32 = v18 as u32;
    let mut v55: u32 = v54 ^ 3483296310u32;
    let mut v56: u32 = v53.wrapping_add(v55);
    let mut v57: u32 = v16 as u32;
    let mut v58: u32 = v57 ^ 881221483u32;
    let mut v59: u32 = v0 as u32;
    let mut v60: u32 = v59.wrapping_add(72542804u32);
    let mut v61: u32 = v60 ^ v54;
    let mut v62: u32 = v61 ^ 292485140u32;
    let mut v63: u32 = v62.wrapping_add(v58);
    let mut v64: u32 = v63 ^ 1839184857u32;
    let mut v65: u64 = v12
        .wrapping_add(18446744073709551528 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u32 = v66 as u32;
    let mut v68: u32 = v67 ^ 2442503572u32;
    let mut v69: u32 = v68.wrapping_add(1u32);
    let mut v70: u32 = v69 ^ 3547310395u32;
    let mut v71: u32 = v69 << 1 as u64;
    let mut v72: u32 = v71 & 2799653494u32;
    let mut v73: u32 = v63 << 1 as u64;
    let mut v74: u32 = v73 & 3678369714u32;
    let mut v75: u32 = v46 ^ 3770635840u32;
    let mut v76: u32 = v75.wrapping_add(1u32);
    let mut v77: u32 = v76 ^ 1977021439u32;
    let mut v78: u32 = v76 << 1 as u64;
    let mut v79: u32 = v78 & 3954042878u32;
    let mut v80: u32 = v74.wrapping_add(v64);
    let mut v81: u32 = v80.wrapping_add(v77);
    let mut v82: u32 = v81.wrapping_add(v79);
    let mut v83: u32 = v82.wrapping_add(v70);
    let mut v84: u32 = v83.wrapping_add(v72);
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v23 ^ (2981297901 as u64);
    let mut v87: u64 = v23 << 1 as u64;
    let mut v88: u64 = v87 & (1667628506 as u64);
    let mut v89: u64 = v88.wrapping_add(v86);
    let mut v90: u32 = v89 as u32;
    let mut v91: u32 = v46 ^ 973161634u32;
    let mut v92: u32 = v91.wrapping_add(1313669395u32);
    let mut v93: u32 = v92.wrapping_add(v90);
    let mut v94: u32 = v93 ^ 4013785039u32;
    let mut v95: u32 = v93 << 1 as u64;
    let mut v96: u32 = v95 & 3732602782u32;
    let mut v97: u32 = v94.wrapping_add(2010836672u32);
    let mut v98: u32 = v97.wrapping_add(v96);
    let mut v99: u64 = v98 as u64;
    let mut v100: u64 = v12
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<8>(ctx, v100, v99);
    let mut v102: u32 = v2 as u32;
    let mut v103: u32 = v102 ^ 1601163473u32;
    let mut v104: u64 = v12
        .wrapping_add(18446744073709551424 as u64);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u32 = v105 as u32;
    let mut v107: u32 = v103.wrapping_sub(v106);
    let mut v108: u32 = v107.wrapping_add(1463152639u32);
    let mut v109: u32 = v108 ^ 1809480318u32;
    let mut v110: u32 = v108 << 1 as u64;
    let mut v111: u32 = v110 & 3618960636u32;
    let mut v112: u32 = v46 ^ 64292001u32;
    let mut v113: u32 = v112.wrapping_add(1u32);
    let mut v114: u32 = v113 ^ 2333777877u32;
    let mut v115: u32 = v67 ^ 1884404469u32;
    let mut v116: u32 = v113 << 1 as u64;
    let mut v117: u32 = v116 & 372588458u32;
    let mut v118: u32 = v114.wrapping_add(1961189419u32);
    let mut v119: u32 = v118.wrapping_add(v115);
    let mut v120: u32 = v119.wrapping_add(v117);
    let mut v121: u32 = v120 ^ 4289423351u32;
    let mut v122: u32 = v120 << 1 as u64;
    let mut v123: u32 = v122 & 4283879406u32;
    let mut v124: u32 = v123.wrapping_add(v121);
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = v12
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v126, v125);
    let mut v128: u32 = v67 ^ 4278107441u32;
    let mut v129: u32 = v128.wrapping_add(1u32);
    let mut v130: u32 = v129 ^ 736750463u32;
    let mut v131: u32 = v57 ^ 509102304u32;
    let mut v132: u32 = v130.wrapping_add(v131);
    let mut v133: u32 = v129 << 1 as u64;
    let mut v134: u32 = v133 & 1473500926u32;
    let mut v135: u32 = v132.wrapping_add(v134);
    let mut v136: u32 = v135 << 1 as u64;
    let mut v137: u32 = v136.wrapping_add(2894082u32);
    let mut v138: u32 = v137 & 124953640u32;
    let mut v139: u32 = v56 ^ 3212776103u32;
    let mut v140: u32 = v56 << 1 as u64;
    let mut v141: u32 = v140 & 2130584910u32;
    let mut v142: u32 = v57 ^ 1416945446u32;
    let mut v143: u32 = v142.wrapping_add(1082191193u32);
    let mut v144: u32 = v143.wrapping_add(v139);
    let mut v145: u32 = v144.wrapping_add(v141);
    let mut v146: u64 = v145 as u64;
    let mut v147: u32 = v54 ^ 1339453740u32;
    let mut v148: u32 = v57 ^ 529748000u32;
    let mut v149: u32 = v147 & v148;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 481658118u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u64 = v12
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<8>(ctx, v153, v85);
    let mut v155: u64 = v12
        .wrapping_add(18446744073709551312 as u64);
    let mut v156: u64 = prefix_read_sized::<8>(ctx, v155);
    let mut v157: u32 = v156 as u32;
    let mut v158: u32 = v109.wrapping_add(3396984588u32);
    let mut v159: u32 = v158.wrapping_add(v157);
    let mut v160: u32 = v159.wrapping_add(v111);
    let mut v161: u32 = v160.wrapping_add(v84);
    let mut v162: u64 = v161 as u64;
    let mut v163: u32 = v152 << 1 as u64;
    let mut v164: u32 = v163.wrapping_add(2629141766u32);
    let mut v165: u32 = v164 ^ 3812778865u32;
    let mut v166: u64 = v12
        .wrapping_add(18446744073709551392 as u64);
    let mut v167: u64 = prefix_read_sized::<8>(ctx, v166);
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = v168 ^ 3494191372u32;
    let mut v170: u32 = v164 << 1 as u64;
    let mut v171: u32 = v170 & 4293905644u32;
    let mut v172: u32 = v171 ^ 963315724u32;
    let mut v173: u32 = v165.wrapping_add(2148014473u32);
    let mut v174: u32 = v173.wrapping_add(v172);
    let mut v175: u32 = v174.wrapping_add(v169);
    let mut v176: u64 = v12
        .wrapping_add(18446744073709551496 as u64);
    let mut v177: u64 = prefix_read_sized::<8>(ctx, v176);
    let mut v178: u32 = v177 as u32;
    let mut v179: u32 = v178.wrapping_add(26u32);
    let mut v180: u32 = v179 & 16u32;
    let mut v181: u32 = v180 ^ 938862719u32;
    let mut v182: u32 = v180 << 1 as u64;
    let mut v183: u32 = v181.wrapping_add(v182);
    let mut v184: u64 = v183 as u64;
    let mut v185: u32 = v183.wrapping_add(3356104577u32);
    let mut v186: u64 = v12
        .wrapping_add(18446744073709551408 as u64);
    let mut v187: u64 = prefix_read_sized::<8>(ctx, v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = v188.wrapping_add(4294967295u32);
    let mut v190: u32 = v189 ^ 2145329111u32;
    let mut v191: u32 = v189 << 1 as u64;
    let mut v192: u32 = v191 & 4290658222u32;
    let mut v193: u32 = v192.wrapping_add(v190);
    let mut v194: u64 = v193 as u64;
    let mut v195: u32 = v193.wrapping_add(2149638185u32);
    let mut v196: u32 = v195 & v185;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 3231795456u32;
    let mut v199: u32 = v196.wrapping_add(3166018238u32);
    let mut v200: u32 = v199.wrapping_sub(v198);
    let mut v201: u64 = v200 as u64;
    let mut v202: u32 = v175 ^ 2138398719u32;
    let mut v203: u32 = v67 ^ 1948181124u32;
    let mut v204: u32 = v175 << 1 as u64;
    let mut v205: u32 = v204 & 4276797438u32;
    let mut v206: u32 = v203.wrapping_add(2156568577u32);
    let mut v207: u32 = v206.wrapping_add(v202);
    let mut v208: u32 = v207.wrapping_add(v205);
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 3051998972u32;
    let mut v211: u32 = v208.wrapping_sub(v210);
    let mut v212: u64 = v211 as u64;
    let mut v213: u32 = v28 as u32;
    let mut v214: u32 = v213 & 4294967279u32;
    let mut v215: u32 = v178 << 1 as u64;
    let mut v216: u32 = v215.wrapping_add(152269620u32);
    let mut v217: u32 = v216 & 2072829650u32;
    let mut v218: u32 = v214.wrapping_sub(v217);
    let mut v219: u64 = v218 as u64;
    let mut v220: u64 = v12
        .wrapping_add(18446744073709551464 as u64);
    let mut v221: u64 = prefix_read_sized::<4>(ctx, v220);
    let mut v222: u64 = v221 & (4294967295 as u64);
    let mut v223: u64 = v222 ^ (3563044036 as u64);
    prefix_write_sized::<4>(ctx, v220, v223);
    let mut v225: u64 = v12
        .wrapping_add(18446744073709551400 as u64);
    let mut v226: u64 = prefix_read_sized::<4>(ctx, v225);
    let mut v227: u64 = v226 & (4294967295 as u64);
    let mut v228: u64 = v227 ^ (335578130 as u64);
    prefix_write_sized::<4>(ctx, v225, v228);
    let mut v230: u64 = v12
        .wrapping_add(18446744073709551280 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u64 = v231 & (4294967295 as u64);
    let mut v233: u64 = v232 ^ (2136735463 as u64);
    prefix_write_sized::<8>(ctx, v230, v233);
    let mut v235: u64 = v12
        .wrapping_add(18446744073709551376 as u64);
    let mut v236: u64 = prefix_read_sized::<4>(ctx, v235);
    let mut v237: u64 = v236 & (4273470926 as u64);
    prefix_write_sized::<4>(ctx, v235, v237);
    let mut v239: u32 = v48 ^ 2063235071u32;
    let mut v240: u64 = v239 as u64;
    prefix_write_sized::<8>(ctx, v166, v240);
    let mut v242: u32 = v48 << 1 as u64;
    let mut v243: u32 = v242 & 4126470142u32;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = v12
        .wrapping_add(18446744073709551384 as u64);
    prefix_write_sized::<4>(ctx, v245, v244);
    let mut v247: u32 = v135.wrapping_add(3620693653u32);
    let mut v248: u32 = v247.wrapping_sub(v138);
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = v12
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<4>(ctx, v250, v249);
    let mut v252: u32 = v215.wrapping_add(18051890u32);
    let mut v253: u32 = v252 & 29314540u32;
    let mut v254: u32 = 0u32.wrapping_sub(v253);
    let mut v255: u64 = v254 as u64;
    let mut v256: u32 = v145 ^ 3835078655u32;
    let mut v257: u8 = ((v145 == 3835078655 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v258: u8 = ((v145 as i32
        > 4294967295 as u64 as i32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v259: u8 = v256 as u8;
    let mut v260: u8 = (v259 as u64 >> 4 as u64)
        as u8;
    let mut v261: u8 = v260 ^ v259;
    let mut v262: u8 = (v261 as u64 >> 2 as u64)
        as u8;
    let mut v263: u8 = v262 ^ v261;
    let mut v264: u8 = (v263 as u64 >> 1 as u64)
        as u8;
    let mut v265: u8 = v264 ^ v263;
    let mut v266: u64 = v256 as u64;
    *p0 = v255;
    *v1 = v212;
    *v3 = v162;
    *v5 = v194;
    *v7 = v201;
    *v9 = v177;
    *v11 = v12;
    *v13 = v14;
    *v15 = v177;
    *v17 = v266;
    *v19 = v184;
    *v21 = v146;
    *v22 = v177;
    *v24 = v244;
    *v25 = v66;
    *v27 = v219;
    let mut v283: u8 = v265 << 2 as u64;
    let mut v284: u8 = v283 & 4u8;
    let mut v285: u8 = v284 ^ 4u8;
    let mut v286: u64 = v285 as u64;
    let mut v287: u64 = (if v257 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v288: u64 = (if v258 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v289: u64 = v288 | v287;
    let mut v290: u64 = v289 | v286;
    *v29 = v290;
    *v30 = 2245 as u64;
    return 2504674 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2637e2(ctx: *mut super::prefix_context, 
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v29: u64 = v20 << 1 as u64;
    let mut v30: u64 = v29 & (3375190014 as u64);
    let mut v31: u32 = v4 as u32;
    let mut v32: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v31 as u64
    } else {
        (v31 as u64)
            << (12 as u64 & 31 as u64)
            | v31 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v33: u64 = v11
        .wrapping_add(18446744073709551424 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v32.wrapping_add(v35);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v2
        .wrapping_add(1525999486 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v11
        .wrapping_add(18446744073709551416 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v26
        .wrapping_add(1036414825 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v8 & (4294967295 as u64);
    let mut v45: u8 = ((v44 == (3166018238 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = (if v45 as i32 != 0 {
        85 as u64
    } else {
        4294967295 as u64
    }) as u64;
    let mut v48: u64 = v11
        .wrapping_add(18446744073709551224 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v49.wrapping_add(v47);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v49.wrapping_add(v46);
    let mut v53: u32 = v36.wrapping_add(3733450583u32);
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v0
        .wrapping_add(3312017551 as u64);
    let mut v56: u64 = v55.wrapping_add(v22);
    let mut v57: u64 = v56 & (4294967295 as u64);
    let mut v58: u64 = v52 << 32 as u64;
    let mut v59: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v60: u64 = (v58 as i64 >> 30 as u64)
        as u64;
    let mut v61: u64 = v60.wrapping_add(v59);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 32 as u64)
        as u64;
    let mut v65: u64 = p1
        .wrapping_add(2502998 as u64);
    let mut v66: u64 = v64.wrapping_add(v65);
    let mut v67: u8 = ((v66 < v64) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v68: u64 = (18446744073707048617 as u64)
        .wrapping_sub(p1);
    let mut v69: u64 = v68 ^ v64;
    let mut v70: u64 = v66 ^ v64;
    let mut v71: u64 = v70 & v69;
    let mut v72: u8 = ((v66 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v73: u8 = v66 as u8;
    let mut v74: u8 = (v73 as u64 >> 4 as u64) as u8;
    let mut v75: u8 = v74 ^ v73;
    let mut v76: u8 = (v75 as u64 >> 2 as u64) as u8;
    let mut v77: u8 = v76 ^ v75;
    let mut v78: u8 = (v77 as u64 >> 1 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    *p0 = v66;
    *v1 = v59;
    *v3 = v57;
    *v5 = v6;
    *v7 = v65;
    *v9 = v34;
    *v10 = v11;
    *v12 = v13;
    *v14 = v37;
    *v15 = v16;
    *v17 = v18;
    *v19 = v30;
    *v21 = v22;
    *v23 = v54;
    *v24 = v51;
    *v25 = v43;
    let mut v96: u8 = v79 << 2 as u64;
    let mut v97: u8 = v96 & 4u8;
    let mut v98: u8 = v67;
    let mut v99: u8 = v97 | v98;
    let mut v100: u8 = v99 ^ 4u8;
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = (if v72 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v103: u64 = v66 >> 56 as u64;
    let mut v104: u64 = v103 & (128 as u64);
    let mut v105: u64 = v71 >> 52 as u64;
    let mut v106: u64 = v105 & (2048 as u64);
    let mut v107: u64 = v104 | v102;
    let mut v108: u64 = v107 | v106;
    let mut v109: u64 = v108 | v101;
    *v27 = v109;
    *v28 = 2245 as u64;
    let mut v112: u64 = v66.wrapping_sub(p1);
    return v112;
}
pub(crate) unsafe fn temari_spc_prefix_caller_263864(ctx: *mut super::prefix_context, 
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
pub(crate) unsafe fn temari_spc_prefix_caller_2638b0(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v5 as u32;
    let mut v32: u32 = v18 as u32;
    let mut v33: u32 = v31.wrapping_sub(v32);
    let mut v34: u32 = v33 << 1 as u64;
    let mut v35: u32 = v34.wrapping_add(1882034512u32);
    let mut v36: u32 = v35 & 1690005934u32;
    let mut v37: u32 = v33.wrapping_add(3933503871u32);
    let mut v38: u32 = v37.wrapping_sub(v36);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v26 << 32 as u64;
    let mut v41: u64 = v26.wrapping_add(5 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v10
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<4>(ctx, v43, v42);
    let mut v45: u64 = (v40 as i64 >> 30 as u64)
        as u64;
    let mut v46: u64 = v45.wrapping_add(v1);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 32 as u64)
        as u64;
    let mut v50: u64 = p1
        .wrapping_add(2504880 as u64);
    let mut v51: u64 = v49.wrapping_add(v50);
    let mut v52: u8 = ((v51 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u64 = (18446744073707046735 as u64)
        .wrapping_sub(p1);
    let mut v54: u64 = v53 ^ v49;
    let mut v55: u64 = v51 ^ v49;
    let mut v56: u64 = v55 & v54;
    let mut v57: u8 = ((v51 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u8 = v51 as u8;
    let mut v59: u8 = (v58 as u64 >> 4 as u64) as u8;
    let mut v60: u8 = v59 ^ v58;
    let mut v61: u8 = (v60 as u64 >> 2 as u64) as u8;
    let mut v62: u8 = v61 ^ v60;
    let mut v63: u8 = (v62 as u64 >> 1 as u64) as u8;
    let mut v64: u8 = v63 ^ v62;
    let mut v65: u64 = v51.wrapping_sub(p1);
    *p0 = v51;
    *v0 = v1;
    *v2 = v3;
    *v4 = v39;
    *v6 = v50;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v42;
    *v27 = v28;
    let mut v82: u8 = v64 << 2 as u64;
    let mut v83: u8 = v82 & 4u8;
    let mut v84: u8 = v52;
    let mut v85: u8 = v83 | v84;
    let mut v86: u8 = v85 ^ 4u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v51 >> 56 as u64;
    let mut v90: u64 = v89 & (128 as u64);
    let mut v91: u64 = v56 >> 52 as u64;
    let mut v92: u64 = v91 & (2048 as u64);
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v29 = v95;
    *v30 = 2245 as u64;
    return v65;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2638e8(ctx: *mut super::prefix_context, 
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
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v23 ^ v4;
    let mut v27: u32 = v26 as u32;
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30 ^ 2373788231u32;
    let mut v32: u32 = v14 as u32;
    let mut v33: u32 = v17 as u32;
    let mut v34: u32 = v33.wrapping_add(v32);
    let mut v35: u32 = v34.wrapping_add(v31);
    let mut v36: u32 = v35 << 1 as u64;
    let mut v37: u32 = v36.wrapping_add(919777282u32);
    let mut v38: u32 = v37 & 661774290u32;
    let mut v39: u32 = v35.wrapping_add(790775786u32);
    let mut v40: u32 = v39.wrapping_sub(v38);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v40 ^ v43;
    let mut v45: u64 = v44 as u64;
    prefix_write_sized::<4>(ctx, v28, v45);
    let mut v47: u32 = v27 ^ 4033095745u32;
    let mut v48: u32 = v20 as u32;
    let mut v49: u32 = v47.wrapping_add(v48);
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50.wrapping_add(344211798u32);
    let mut v52: u32 = v51 & 1119665900u32;
    let mut v53: u32 = v49.wrapping_add(3953164321u32);
    let mut v54: u32 = v53.wrapping_sub(v52);
    let mut v55: u64 = v8
        .wrapping_add(18446744073709551360 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u32 = v56 as u32;
    let mut v58: u32 = v54 ^ v57;
    let mut v59: u32 = v58 ^ 1843495001u32;
    let mut v60: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u32 = v61 as u32;
    let mut v63: u32 = v62.wrapping_add(2777375677u32);
    let mut v64: u32 = v63.wrapping_add(v59);
    let mut v65: u32 = v64 ^ 2338021358u32;
    let mut v66: u64 = v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v64 << 1 as u64;
    let mut v70: u32 = v69 & 381075420u32;
    let mut v71: u32 = v68.wrapping_add(2818310656u32);
    let mut v72: u32 = v71.wrapping_add(v65);
    let mut v73: u32 = v72.wrapping_add(v70);
    let mut v74: u32 = v12 as u32;
    let mut v75: u32 = v74.wrapping_add(2831814657u32);
    let mut v76: u32 = v2 as u32;
    let mut v77: u32 = v75 ^ v76;
    let mut v78: u32 = v77 ^ 14657270u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 2322410996u32;
    let mut v81: u32 = v78.wrapping_add(1161205498u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v73 as u64
    } else {
        (v73 as u64)
            << (31 as u64 & 31 as u64)
            | v73 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v84: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u32 = v85 as u32;
    let mut v87: u32 = v83.wrapping_add(v86);
    let mut v88: u32 = v87 ^ 1853874111u32;
    let mut v89: u32 = v87 << 1 as u64;
    let mut v90: u32 = v89 & 3707748222u32;
    let mut v91: u32 = v90.wrapping_add(v88);
    let mut v92: u64 = v91 as u64;
    let mut v93: u32 = v91 << 1 as u64;
    let mut v94: u32 = v93.wrapping_add(587219072u32);
    let mut v95: u32 = v94 & 4169664642u32;
    let mut v96: u32 = v91.wrapping_add(2441093185u32);
    let mut v97: u32 = v82 ^ v96;
    let mut v98: u32 = v97 ^ 1161205498u32;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 935864414u32;
    let mut v101: u32 = v98.wrapping_add(467932207u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u32 = v102 ^ 467932207u32;
    let mut v104: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v105: u64 = prefix_read_sized::<8>(ctx, v104);
    let mut v106: u32 = v105 as u32;
    let mut v107: u32 = v103.wrapping_sub(v106);
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108.wrapping_add(116165836u32);
    let mut v110: u32 = v109 & 158330544u32;
    let mut v111: u32 = v107.wrapping_add(1076772286u32);
    let mut v112: u32 = v111.wrapping_sub(v110);
    let mut v113: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u32 = v114 as u32;
    let mut v116: u32 = v115.wrapping_add(2684373313u32);
    let mut v117: u32 = v112 ^ v116;
    let mut v118: u32 = v117 ^ 79165272u32;
    let mut v119: u32 = v118 << 1 as u64;
    let mut v120: u32 = v119 & 1435173492u32;
    let mut v121: u32 = v118.wrapping_add(717586746u32);
    let mut v122: u32 = v121.wrapping_sub(v120);
    let mut v123: u32 = v112 ^ 79165272u32;
    let mut v124: u32 = v123 & v116;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 228614012u32;
    let mut v127: u32 = v124.wrapping_sub(v126);
    let mut v128: u32 = v127 << 1 as u64;
    let mut v129: u32 = v128.wrapping_add(228614012u32);
    let mut v130: u32 = v129 ^ 1918861715u32;
    let mut v131: u32 = v122 ^ 717586746u32;
    let mut v132: u32 = v127 << 2 as u64;
    let mut v133: u32 = v132.wrapping_add(457228024u32);
    let mut v134: u32 = v133 & 4294950364u32;
    let mut v135: u32 = v134 ^ 457227480u32;
    let mut v136: u32 = v131.wrapping_add(2147492113u32);
    let mut v137: u32 = v136.wrapping_add(v130);
    let mut v138: u32 = v137.wrapping_add(v135);
    let mut v139: u32 = v48 << 1 as u64;
    let mut v140: u32 = v139.wrapping_add(2491695442u32);
    let mut v141: u32 = v140 & 4040442142u32;
    let mut v142: u32 = v74.wrapping_add(557068431u32);
    let mut v143: u32 = v142.wrapping_sub(v141);
    let mut v144: u32 = v143 ^ v96;
    let mut v145: u32 = v144 ^ 2020221071u32;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 593192336u32;
    let mut v148: u32 = v145.wrapping_add(296596168u32);
    let mut v149: u32 = v148.wrapping_sub(v147);
    let mut v150: u32 = v138 ^ 4055605237u32;
    let mut v151: u32 = v138 << 1 as u64;
    let mut v152: u32 = v151 & 3816243178u32;
    let mut v153: u32 = v86.wrapping_add(3365241811u32);
    let mut v154: u32 = v153.wrapping_add(v150);
    let mut v155: u32 = v154.wrapping_add(v152);
    let mut v156: u32 = v91.wrapping_add(230958209u32);
    let mut v157: u32 = v156.wrapping_sub(v95);
    let mut v158: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v155 as u64
    } else {
        (v155 as u64)
            << (18 as u64 & 31 as u64)
            | v155 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v159: u32 = v158.wrapping_add(v106);
    let mut v160: u64 = v159 as u64;
    let mut v161: u32 = v159.wrapping_add(3297360282u32);
    let mut v162: u32 = v159.wrapping_add(521244800u32);
    let mut v163: u64 = v162 as u64;
    let mut v164: u32 = v149 ^ 296596168u32;
    let mut v165: u32 = v161.wrapping_add(v164);
    let mut v166: u32 = v165 ^ 4143968239u32;
    let mut v167: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v165 << 1 as u64;
    let mut v171: u32 = v170 & 3992969182u32;
    let mut v172: u32 = v106.wrapping_sub(v74);
    let mut v173: u32 = v172.wrapping_add(4011818815u32);
    let mut v174: u32 = v173.wrapping_add(v169);
    let mut v175: u32 = v174.wrapping_add(v166);
    let mut v176: u32 = v175.wrapping_add(v171);
    let mut v177: u32 = v157 ^ v161;
    let mut v178: u32 = v177 ^ 2084832321u32;
    let mut v179: u32 = v178 << 1 as u64;
    let mut v180: u32 = v179 & 117806870u32;
    let mut v181: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v176 as u64
    } else {
        (v176 as u64)
            << (23 as u64 & 31 as u64)
            | v176 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v182: u32 = v178.wrapping_add(58903435u32);
    let mut v183: u32 = v182.wrapping_sub(v180);
    let mut v184: u32 = v75.wrapping_add(v181);
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 2080723168u32;
    let mut v187: u32 = v184.wrapping_sub(v186);
    let mut v188: u64 = v187 as u64;
    let mut v189: u32 = v187.wrapping_add(1040361584u32);
    let mut v190: u64 = v189 as u64;
    let mut v191: u32 = v189 ^ 1040361584u32;
    let mut v192: u64 = v191 as u64;
    let mut v193: u32 = v183 ^ 4236063860u32;
    let mut v194: u32 = v193.wrapping_add(1u32);
    let mut v195: u32 = v194.wrapping_add(v191);
    let mut v196: u32 = v195 ^ 3053444822u32;
    let mut v197: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v198: u64 = prefix_read_sized::<4>(ctx, v197);
    let mut v199: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v200: u64 = prefix_read_sized::<4>(ctx, v199);
    let mut v201: u64 = v200 ^ v198;
    let mut v202: u32 = v201 as u32;
    let mut v203: u32 = v202 ^ 2908535840u32;
    let mut v204: u64 = v203 as u64;
    prefix_write_sized::<4>(ctx, v197, v204);
    let mut v206: u32 = v195 << 1 as u64;
    let mut v207: u32 = v206 & 1811922348u32;
    let mut v208: u32 = v203.wrapping_add(3095396585u32);
    let mut v209: u32 = v208.wrapping_sub(v91);
    let mut v210: u32 = v209.wrapping_add(v196);
    let mut v211: u32 = v210.wrapping_add(v207);
    let mut v212: u32 = v211 ^ 4252761570u32;
    let mut v213: u32 = v212.wrapping_add(v74);
    let mut v214: u32 = v211 << 1 as u64;
    let mut v215: u32 = v214 & 4210555844u32;
    let mut v216: u32 = v213.wrapping_add(v215);
    let mut v217: u32 = v216 << 1 as u64;
    let mut v218: u32 = v217.wrapping_add(871172802u32);
    let mut v219: u32 = v218 & 1391246974u32;
    let mut v220: u32 = v216.wrapping_sub(v219);
    let mut v221: u32 = v220.wrapping_add(2204951712u32);
    let mut v222: u64 = v221 as u64;
    let mut v223: u32 = v221 << 12 as u64;
    let mut v224: u32 = v223 ^ 1710485504u32;
    let mut v225: u64 = v224 as u64;
    let mut v226: u32 = v224 << 1 as u64;
    let mut v227: u64 = v226 as u64;
    let mut v228: u32 = v226 & 3152977920u32;
    let mut v229: u32 = v224.wrapping_sub(v228);
    let mut v230: u32 = v229.wrapping_add(1576491073u32);
    let mut v231: u64 = v230 as u64;
    let mut v232: u32 = v230 & 4227858432u32;
    let mut v233: u8 = ((v232 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v234: u64 = v232 as u64;
    *p0 = v163;
    *v0 = v225;
    *v1 = v231;
    *v3 = v234;
    *v5 = v222;
    *v6 = v227;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v160;
    *v15 = v92;
    *v16 = v190;
    *v18 = v61;
    *v19 = v192;
    *v21 = v114;
    *v22 = v188;
    let mut v251: u64 = (if v233 as i32 != 0 {
        68 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v252: u32 = (v230 as u64 >> 24 as u64)
        as u32;
    let mut v253: u32 = v252 & 128u32;
    let mut v254: u64 = v253 as u64;
    let mut v255: u64 = v251 | v254;
    *v24 = v255;
    *v25 = 2245 as u64;
    return 2505732 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_263c04(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v6 ^ (3556769792 as u64);
    let mut v29: u64 = v4 << 1 as u64;
    let mut v30: u64 = v29 & (268435456 as u64);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31
        .wrapping_add(187445720 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v33 ^ (62861660 as u64);
    let mut v35: u64 = v34 << 1 as u64;
    let mut v36: u64 = v35 & (268566536 as u64);
    let mut v37: u64 = v34.wrapping_sub(v36);
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_add(2282352503u32);
    let mut v40: u32 = v13 as u32;
    let mut v41: u32 = v40 << 1 as u64;
    let mut v42: u32 = v41.wrapping_add(152269618u32);
    let mut v43: u32 = v42 & 949344112u32;
    let mut v44: u32 = v0 as u32;
    let mut v45: u64 = v10 & (22200320 as u64);
    let mut v46: u64 = v2.wrapping_sub(v45);
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = v47.wrapping_add(44655711u32);
    let mut v49: u32 = v48 & 67104768u32;
    let mut v50: u32 = v49 ^ 24649728u32;
    let mut v51: u32 = v50 << 1 as u64;
    let mut v52: u32 = v51 & 36339712u32;
    let mut v53: u32 = v50.wrapping_add(622151559u32);
    let mut v54: u32 = v53.wrapping_sub(v52);
    let mut v55: u32 = v54 ^ 12927667u32;
    let mut v56: u32 = v55 << 1 as u64;
    let mut v57: u32 = v56 & 1738990184u32;
    let mut v58: u32 = v55.wrapping_add(1943237119u32);
    let mut v59: u32 = v58.wrapping_sub(v57);
    let mut v60: u32 = v39 ^ 144371699u32;
    let mut v61: u32 = v59 ^ 1439839435u32;
    let mut v62: u32 = v61 | v60;
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v63 & 3568514480u32;
    let mut v65: u32 = v62.wrapping_add(1784257240u32);
    let mut v66: u32 = v65.wrapping_sub(v64);
    let mut v67: u32 = v8 as u32;
    let mut v68: u32 = (v67 as u64 >> 20 as u64)
        as u32;
    let mut v69: u32 = v66 ^ 1784257240u32;
    let mut v70: u32 = v68 ^ 663u32;
    let mut v71: u32 = v69 | v70;
    let mut v72: u32 = v71 ^ 2684353211u32;
    let mut v73: u32 = v15 as u32;
    let mut v74: u32 = v72.wrapping_add(v73);
    let mut v75: u32 = v71 << 1 as u64;
    let mut v76: u32 = v75 & 1073739126u32;
    let mut v77: u32 = v74.wrapping_add(v76);
    let mut v78: u64 = v77 as u64;
    let mut v79: u32 = v77.wrapping_add(4051707270u32);
    let mut v80: u32 = v44.wrapping_add(3250787537u32);
    let mut v81: u32 = v80.wrapping_sub(v43);
    let mut v82: u32 = v17 as u32;
    let mut v83: u32 = v81 ^ v82;
    let mut v84: u32 = v83 ^ v79;
    let mut v85: u32 = v84 ^ 575161288u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 1379182554u32;
    let mut v88: u32 = v85.wrapping_add(689591277u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v89 ^ 689591277u32;
    let mut v91: u32 = v40.wrapping_add(3297360282u32);
    let mut v92: u32 = v91.wrapping_add(v90);
    let mut v93: u32 = v92 ^ 4277629855u32;
    let mut v94: u32 = v19 as u32;
    let mut v95: u32 = v92 << 1 as u64;
    let mut v96: u32 = v95 & 4260292414u32;
    let mut v97: u32 = v73.wrapping_add(2724244185u32);
    let mut v98: u32 = v97.wrapping_add(v94);
    let mut v99: u32 = v98.wrapping_add(v93);
    let mut v100: u32 = v99.wrapping_add(v96);
    let mut v101: u32 = v25 as u32;
    let mut v102: u32 = v101 << 1 as u64;
    let mut v103: u32 = v102 & 2u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v82 ^ 1040361585u32;
    let mut v106: u32 = v104.wrapping_add(v105);
    let mut v107: u32 = v103 ^ 4289721855u32;
    let mut v108: u32 = v106.wrapping_add(v107);
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109.wrapping_add(10490882u32);
    let mut v111: u32 = v110 & 3870469822u32;
    let mut v112: u32 = v77 << 1 as u64;
    let mut v113: u32 = 486520052u32.wrapping_sub(v112);
    let mut v114: u32 = v113 & 1269847442u32;
    let mut v115: u32 = v77.wrapping_add(v114);
    let mut v116: u32 = 878183747u32.wrapping_sub(v115);
    let mut v117: u32 = v108.wrapping_add(1940480352u32);
    let mut v118: u32 = v117.wrapping_sub(v111);
    let mut v119: u32 = v118 ^ v79;
    let mut v120: u32 = v119 ^ 1935234911u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 448764694u32;
    let mut v123: u32 = v120.wrapping_add(224382347u32);
    let mut v124: u32 = v123.wrapping_sub(v122);
    let mut v125: u32 = v112.wrapping_add(587221774u32);
    let mut v126: u32 = v125 & 589548918u32;
    let mut v127: u32 = v77.wrapping_add(51514434u32);
    let mut v128: u32 = v127.wrapping_sub(v126);
    let mut v129: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v100 as u64
    } else {
        (v100 as u64)
            << (31 as u64 & 31 as u64)
            | v100 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v130: u32 = v129.wrapping_add(v40);
    let mut v131: u32 = v130.wrapping_add(3297360282u32);
    let mut v132: u32 = v124 ^ 224382347u32;
    let mut v133: u32 = v130.wrapping_add(521244800u32);
    let mut v134: u64 = v133 as u64;
    let mut v135: u32 = v132.wrapping_add(2776115482u32);
    let mut v136: u32 = v135.wrapping_add(v133);
    let mut v137: u32 = v136 ^ 1037034215u32;
    let mut v138: u32 = v21 as u32;
    let mut v139: u32 = v136 << 1 as u64;
    let mut v140: u32 = v139 & 2074068430u32;
    let mut v141: u32 = v138.wrapping_add(3257933081u32);
    let mut v142: u32 = v141.wrapping_add(v137);
    let mut v143: u32 = v142.wrapping_add(v140);
    let mut v144: u32 = v130.wrapping_add(1110557741u32);
    let mut v145: u64 = v144 as u64;
    let mut v146: u32 = v133 << 1 as u64;
    let mut v147: u32 = v146.wrapping_add(1257263670u32);
    let mut v148: u32 = v147 & 4266503404u32;
    let mut v149: u32 = v144.wrapping_sub(v148);
    let mut v150: u32 = v128 ^ v131;
    let mut v151: u32 = v150 ^ 294774459u32;
    let mut v152: u32 = v151 << 1 as u64;
    let mut v153: u32 = v152 & 1514287306u32;
    let mut v154: u32 = v151.wrapping_sub(v153);
    let mut v155: u32 = v154.wrapping_add(757143653u32);
    let mut v156: u32 = v155 ^ 757143653u32;
    let mut v157: u32 = v116 ^ 634923721u32;
    let mut v158: u32 = v156 & v157;
    let mut v159: u32 = v158 << 1 as u64;
    let mut v160: u32 = v159 & 793248882u32;
    let mut v161: u32 = v158.wrapping_sub(v160);
    let mut v162: u32 = v143 ^ 1736302463u32;
    let mut v163: u64 = v19.wrapping_add(v13);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v143 & 3883786111u32;
    let mut v166: u64 = v165 as u64;
    let mut v167: u32 = v165 << 1 as u64;
    let mut v168: u32 = v164.wrapping_add(994572627u32);
    let mut v169: u32 = v168.wrapping_add(v162);
    let mut v170: u32 = v169.wrapping_add(v167);
    let mut v171: u32 = v161 << 1 as u64;
    let mut v172: u32 = v171.wrapping_add(2940732530u32);
    let mut v173: u32 = v172 ^ 2159525561u32;
    let mut v174: u32 = v116 ^ v155;
    let mut v175: u32 = v174 ^ 150549164u32;
    let mut v176: u32 = v172 << 1 as u64;
    let mut v177: u32 = v176 & 1610577300u32;
    let mut v178: u32 = v177 ^ 1586495620u32;
    let mut v179: u32 = v175.wrapping_add(3489678645u32);
    let mut v180: u32 = v179.wrapping_add(v173);
    let mut v181: u32 = v180.wrapping_add(v178);
    let mut v182: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v170 as u64
    } else {
        (v170 as u64)
            << (18 as u64 & 31 as u64)
            | v170 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v183: u32 = v181 ^ 4260744661u32;
    let mut v184: u32 = v182.wrapping_add(v138);
    let mut v185: u32 = v184 ^ 973078255u32;
    let mut v186: u64 = v185 as u64;
    let mut v187: u32 = v184 << 1 as u64;
    let mut v188: u32 = v187 & 1946156510u32;
    let mut v189: u32 = v188.wrapping_add(v185);
    let mut v190: u64 = v189 as u64;
    let mut v191: u32 = v23 as u32;
    let mut v192: u32 = v189.wrapping_add(v191);
    let mut v193: u64 = v192 as u64;
    let mut v194: u32 = v192.wrapping_add(v138);
    let mut v195: u32 = v194.wrapping_add(v183);
    let mut v196: u64 = v195 as u64;
    let mut v197: u32 = v195.wrapping_add(4056117429u32);
    let mut v198: u32 = v181 << 1 as u64;
    let mut v199: u32 = v198 & 4226522026u32;
    let mut v200: u32 = v197.wrapping_add(v199);
    let mut v201: u32 = v189.wrapping_add(3321889041u32);
    let mut v202: u32 = v149.wrapping_add(25086948u32);
    let mut v203: u64 = v202 as u64;
    let mut v204: u32 = v202 ^ v201;
    let mut v205: u32 = v204 ^ 2133251702u32;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 4201336222u32;
    let mut v208: u32 = v205.wrapping_add(2100668111u32);
    let mut v209: u32 = v208.wrapping_sub(v207);
    let mut v210: u64 = v209 as u64;
    let mut v211: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v200 as u64
    } else {
        (v200 as u64)
            << (23 as u64 & 31 as u64)
            | v200 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v212: u32 = v79.wrapping_add(v211);
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u32 = v213 & 1463275014u32;
    let mut v215: u64 = v214 as u64;
    let mut v216: u32 = v212.wrapping_sub(v214);
    let mut v217: u8 = ((v212 < v214) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v218: u32 = v216 ^ 4294967295u32;
    let mut v219: u32 = v212 & v218;
    let mut v220: u8 = ((v212 == v214) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v221: u8 = v216 as u8;
    let mut v222: u8 = (v221 as u64 >> 4 as u64)
        as u8;
    let mut v223: u8 = v222 ^ v221;
    let mut v224: u8 = (v223 as u64 >> 2 as u64)
        as u8;
    let mut v225: u8 = v224 ^ v223;
    let mut v226: u8 = (v225 as u64 >> 1 as u64)
        as u8;
    let mut v227: u8 = v226 ^ v225;
    let mut v228: u64 = v216 as u64;
    *p0 = v215;
    *v1 = v145;
    *v3 = v228;
    *v5 = v210;
    *v7 = v203;
    *v9 = v186;
    *v11 = v78;
    *v12 = v193;
    *v14 = v166;
    *v16 = v134;
    *v20 = v196;
    *v24 = v190;
    let mut v241: u8 = v227 << 2 as u64;
    let mut v242: u8 = v241 & 4u8;
    let mut v243: u8 = v217;
    let mut v244: u8 = v242 | v243;
    let mut v245: u8 = v244 ^ 4u8;
    let mut v246: u64 = v245 as u64;
    let mut v247: u64 = (if v220 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v248: u32 = (v216 as u64 >> 24 as u64)
        as u32;
    let mut v249: u32 = v248 & 128u32;
    let mut v250: u64 = v249 as u64;
    let mut v251: u32 = (v219 as u64 >> 20 as u64)
        as u32;
    let mut v252: u32 = v251 & 2048u32;
    let mut v253: u64 = v252 as u64;
    let mut v254: u64 = v247 | v250;
    let mut v255: u64 = v254 | v253;
    let mut v256: u64 = v255 | v246;
    *v26 = v256;
    *v27 = 2245 as u64;
    return 2506529 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_263f21(ctx: *mut super::prefix_context, 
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
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u32 = v24 as u32;
    let mut v28: u32 = v27 << 1 as u64;
    let mut v29: u32 = v28.wrapping_add(2348810784u32);
    let mut v30: u32 = v29 & 2208211616u32;
    let mut v31: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u32 = v32 as u32;
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551384 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v13 as u32;
    let mut v38: u32 = v3 as u32;
    let mut v39: u32 = v38.wrapping_add(731637507u32);
    let mut v40: u32 = v39 ^ 731637507u32;
    let mut v41: u64 = v40 as u64;
    let mut v42: u32 = v5 as u32;
    let mut v43: u32 = v42 ^ 2100668111u32;
    let mut v44: u32 = v43.wrapping_add(v40);
    let mut v45: u32 = v44 ^ 1543465713u32;
    let mut v46: u32 = v1 as u32;
    let mut v47: u32 = v44 << 1 as u64;
    let mut v48: u32 = v47 & 3086931426u32;
    let mut v49: u32 = v46.wrapping_add(2766304071u32);
    let mut v50: u32 = v49.wrapping_add(v37);
    let mut v51: u32 = v50.wrapping_add(v45);
    let mut v52: u32 = v51.wrapping_add(v48);
    let mut v53: u32 = v52.wrapping_add(v33);
    let mut v54: u32 = v53.wrapping_add(v36);
    let mut v55: u32 = v15 as u32;
    let mut v56: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v54 as u64
    } else {
        (v54 as u64)
            << (12 as u64 & 31 as u64)
            | v54 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v57: u32 = v27.wrapping_add(131027552u32);
    let mut v58: u32 = v57.wrapping_sub(v30);
    let mut v59: u32 = v39 ^ v58;
    let mut v60: u32 = v59 ^ 2511030700u32;
    let mut v61: u32 = v18 as u32;
    let mut v62: u32 = v56.wrapping_add(v61);
    let mut v63: u32 = v62.wrapping_add(589312941u32);
    let mut v64: u64 = v63 as u64;
    let mut v65: u32 = v60.wrapping_add(2186802542u32);
    let mut v66: u32 = v65.wrapping_add(v63);
    let mut v67: u32 = v66 ^ 4208982247u32;
    let mut v68: u32 = v66 << 1 as u64;
    let mut v69: u32 = v68 & 4122997198u32;
    let mut v70: u32 = v46.wrapping_add(1045496461u32);
    let mut v71: u32 = v70.wrapping_add(v55);
    let mut v72: u32 = v71.wrapping_add(v67);
    let mut v73: u32 = v72.wrapping_add(v69);
    let mut v74: u32 = v62.wrapping_add(2776115483u32);
    let mut v75: u32 = v62.wrapping_add(2776115482u32);
    let mut v76: u32 = v39 ^ 3563329788u32;
    let mut v77: u32 = v75 & v76;
    let mut v78: u32 = v77 ^ 3238723736u32;
    let mut v79: u32 = v77 << 1 as u64;
    let mut v80: u32 = v79 & 2112487118u32;
    let mut v81: u32 = v78.wrapping_sub(v80);
    let mut v82: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v73 as u64
    } else {
        (v73 as u64)
            << (31 as u64 & 31 as u64)
            | v73 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v83: u64 = v82 as u64;
    let mut v84: u32 = v82.wrapping_add(v27);
    let mut v85: u64 = v84 as u64;
    let mut v86: u32 = v84.wrapping_add(v81);
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87.wrapping_add(166330610u32);
    let mut v89: u32 = v88 & 444015972u32;
    let mut v90: u32 = v86.wrapping_add(305173291u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u32 = v39 ^ v91;
    let mut v93: u32 = v92 ^ 648050097u32;
    let mut v94: u64 = v9
        .wrapping_add(18446744073709551328 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u32 = v95 as u32;
    let mut v97: u32 = v96.wrapping_add(344250992u32);
    let mut v98: u32 = v97.wrapping_add(v93);
    let mut v99: u32 = v98 ^ 3550330619u32;
    let mut v100: u32 = v99.wrapping_add(v27);
    let mut v101: u32 = v98 << 1 as u64;
    let mut v102: u32 = v101 & 2805693942u32;
    let mut v103: u32 = v100.wrapping_add(v102);
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104.wrapping_add(1775293312u32);
    let mut v106: u32 = v105 & 1655443820u32;
    let mut v107: u32 = v103.wrapping_sub(v106);
    let mut v108: u32 = v107.wrapping_add(641626742u32);
    let mut v109: u32 = v108 << 18 as u64;
    let mut v110: u32 = v109 ^ 584581120u32;
    let mut v111: u32 = v110 << 1 as u64;
    let mut v112: u32 = v111 & 1572864u32;
    let mut v113: u32 = v110.wrapping_sub(v112);
    let mut v114: u32 = v113.wrapping_add(2019946u32);
    let mut v115: u32 = v114 & 1835008u32;
    let mut v116: u32 = v113 << 1 as u64;
    let mut v117: u32 = v116.wrapping_add(4039892u32);
    let mut v118: u32 = v117 & 2621440u32;
    let mut v119: u32 = v115.wrapping_add(884304366u32);
    let mut v120: u32 = v119.wrapping_sub(v118);
    let mut v121: u32 = v120 ^ 18905870u32;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 733094336u32;
    let mut v124: u32 = v121.wrapping_add(1473876450u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u32 = v84 << 1 as u64;
    let mut v127: u32 = v126.wrapping_add(2348810784u32);
    let mut v128: u32 = v127 & 3359664764u32;
    let mut v129: u32 = v108 << 19 as u64;
    let mut v130: u32 = v129 & 2550136832u32;
    let mut v131: u32 = v110.wrapping_sub(v130);
    let mut v132: u32 = v131.wrapping_add(1275214111u32);
    let mut v133: u32 = v132 & 4292870144u32;
    let mut v134: u32 = v133 ^ 3070230528u32;
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 2680160256u32;
    let mut v137: u32 = v134.wrapping_add(3489375230u32);
    let mut v138: u32 = v137.wrapping_sub(v136);
    let mut v139: u32 = v138 ^ 1744606078u32;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 4207804672u32;
    let mut v142: u32 = v139.wrapping_add(2104430016u32);
    let mut v143: u32 = v142.wrapping_sub(v141);
    let mut v144: u32 = v143 ^ 778583360u32;
    let mut v145: u32 = v125 ^ 1649443586u32;
    let mut v146: u32 = v145 | v144;
    let mut v147: u32 = v146 << 1 as u64;
    let mut v148: u32 = v147 & 3304698186u32;
    let mut v149: u32 = v146.wrapping_add(1652349093u32);
    let mut v150: u32 = v149.wrapping_sub(v148);
    let mut v151: u32 = (v108 as u64 >> 14 as u64)
        as u32;
    let mut v152: u32 = v150 ^ 1652349093u32;
    let mut v153: u32 = v151 ^ 50520u32;
    let mut v154: u32 = v152 | v153;
    let mut v155: u32 = v84.wrapping_add(3321889041u32);
    let mut v156: u64 = v155 as u64;
    let mut v157: u32 = v155 & v74;
    let mut v158: u32 = v157 ^ 75968649u32;
    let mut v159: u32 = v157 << 1 as u64;
    let mut v160: u32 = v159 & 4143029996u32;
    let mut v161: u32 = v154 ^ 4008442815u32;
    let mut v162: u32 = v154 << 1 as u64;
    let mut v163: u32 = v162 & 3721918334u32;
    let mut v164: u32 = v40.wrapping_add(286524481u32);
    let mut v165: u32 = v164.wrapping_add(v161);
    let mut v166: u32 = v165.wrapping_add(v163);
    let mut v167: u32 = v166 ^ 2052052955u32;
    let mut v168: u32 = v166 & 4199536603u32;
    let mut v169: u64 = v168 as u64;
    let mut v170: u32 = v168 << 1 as u64;
    let mut v171: u32 = v170.wrapping_add(v167);
    let mut v172: u64 = v171 as u64;
    let mut v173: u32 = v158.wrapping_add(2166945692u32);
    let mut v174: u32 = v173.wrapping_sub(v160);
    let mut v175: u32 = v174.wrapping_add(v171);
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 1446025976u32;
    let mut v178: u32 = v175.wrapping_add(723012988u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v75 ^ v179;
    let mut v181: u32 = v180 ^ 723012988u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 2606579210u32;
    let mut v184: u32 = v181.wrapping_add(1303289605u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v171 << 1 as u64;
    let mut v187: u32 = v186.wrapping_add(190861384u32);
    let mut v188: u32 = v187 & 1521965636u32;
    let mut v189: u32 = v171.wrapping_sub(v188);
    let mut v190: u64 = v189 as u64;
    let mut v191: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193 ^ 1540279145u32;
    let mut v195: u64 = v194 as u64;
    let mut v196: u32 = v185 ^ 1303289605u32;
    let mut v197: u32 = v196.wrapping_add(v194);
    let mut v198: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    prefix_write_sized::<8>(ctx, v198, v195);
    let mut v200: u32 = v197 ^ 1056937951u32;
    let mut v201: u32 = v200.wrapping_add(v40);
    let mut v202: u64 = v201 as u64;
    let mut v203: u32 = v197 << 1 as u64;
    let mut v204: u32 = v203 & 2113875902u32;
    let mut v205: u32 = v204.wrapping_add(522568420u32);
    let mut v206: u32 = v205.wrapping_add(v201);
    let mut v207: u64 = v206 as u64;
    let mut v208: u32 = v171.wrapping_add(2242914341u32);
    let mut v209: u32 = v84.wrapping_add(706754126u32);
    let mut v210: u32 = v209.wrapping_sub(v128);
    let mut v211: u32 = v210 ^ v208;
    let mut v212: u32 = v211 ^ 1679832382u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u32 = v212 << 1 as u64;
    let mut v215: u32 = v214 & 3318097374u32;
    let mut v216: u8 = ((v215 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v217: u8 = v215 as u8;
    let mut v218: u8 = (v217 as u64 >> 4 as u64)
        as u8;
    let mut v219: u8 = v218 ^ v217;
    let mut v220: u8 = (v219 as u64 >> 2 as u64)
        as u8;
    let mut v221: u8 = v220 ^ v219;
    let mut v222: u8 = (v221 as u64 >> 1 as u64)
        as u8;
    let mut v223: u8 = v222 ^ v221;
    let mut v224: u64 = v215 as u64;
    *p0 = v190;
    *v0 = v169;
    *v2 = v224;
    *v4 = v213;
    *v6 = v207;
    *v7 = v202;
    *v8 = v9;
    *v10 = v11;
    *v12 = v195;
    *v14 = v64;
    *v16 = v41;
    *v17 = v172;
    *v19 = v83;
    *v20 = v21;
    *v22 = v85;
    *v23 = v156;
    let mut v241: u8 = v223 << 2 as u64;
    let mut v242: u8 = v241 & 4u8;
    let mut v243: u8 = v242 ^ 4u8;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = (if v216 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v246: u32 = (v214 as u64 >> 24 as u64)
        as u32;
    let mut v247: u32 = v246 & 128u32;
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = v245 | v248;
    let mut v250: u64 = v249 | v244;
    *v25 = v250;
    *v26 = 2245 as u64;
    return 2507305 as u64;
}
