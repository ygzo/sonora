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
pub(crate) unsafe fn temari_spc_key_setup_2e525b(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v0
        .wrapping_add(4294967288 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v27
        .wrapping_add(685338973 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v11
        .wrapping_add(18446744073709546248 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v25
        .wrapping_add(91016298 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v11
        .wrapping_add(18446744073709546232 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v11
        .wrapping_add(18446744073709549552 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(936408174 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v47);
    let mut v49: u64 = v21
        .wrapping_add(20870154 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v11
        .wrapping_add(18446744073709546288 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v11
        .wrapping_add(18446744073709547120 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(147310409 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v56);
    let mut v58: u64 = v11
        .wrapping_add(18446744073709549544 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(1554994840 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v23
        .wrapping_add(169775505 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v11
        .wrapping_add(18446744073709550488 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v11
        .wrapping_add(18446744073709549496 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v68
        .wrapping_add(1328884221 as u64);
    let mut v70: u64 = v69 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v67, v70);
    let mut v72: u64 = v11
        .wrapping_add(18446744073709550368 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v73
        .wrapping_add(1371213930 as u64);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v72, v75);
    let mut v77: u64 = v11
        .wrapping_add(18446744073709549304 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v78
        .wrapping_add(1525557890 as u64);
    let mut v80: u64 = v79 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v77, v80);
    let mut v82: u64 = v11
        .wrapping_add(18446744073709549296 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(247013626 as u64);
    let mut v85: u64 = v84 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v82, v85);
    let mut v87: u64 = v11
        .wrapping_add(18446744073709549632 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v88
        .wrapping_add(71096886 as u64);
    let mut v90: u64 = v89 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v87, v90);
    let mut v92: u64 = v11
        .wrapping_add(18446744073709549672 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v93
        .wrapping_add(1439535670 as u64);
    let mut v95: u64 = v94 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v92, v95);
    let mut v97: u64 = v11
        .wrapping_add(18446744073709549616 as u64);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v97);
    let mut v99: u64 = v98
        .wrapping_add(1964757903 as u64);
    let mut v100: u64 = v99 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v97, v100);
    let mut v102: u64 = v11
        .wrapping_add(18446744073709550592 as u64);
    let mut v103: u64 = prefix_read_sized::<8>(ctx, v102);
    let mut v104: u64 = v103
        .wrapping_add(1185754748 as u64);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v102, v105);
    let mut v107: u64 = v11
        .wrapping_add(18446744073709549472 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v108
        .wrapping_add(59878462 as u64);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v107, v110);
    let mut v112: u64 = v11
        .wrapping_add(18446744073709549336 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113
        .wrapping_add(812787313 as u64);
    let mut v115: u64 = v114 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v112, v115);
    let mut v117: u64 = v11
        .wrapping_add(18446744073709546320 as u64);
    let mut v118: u64 = prefix_read_sized::<8>(ctx, v117);
    let mut v119: u64 = v118
        .wrapping_add(102259609 as u64);
    let mut v120: u64 = v119 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v117, v120);
    let mut v122: u64 = v11
        .wrapping_add(18446744073709546296 as u64);
    let mut v123: u64 = prefix_read_sized::<8>(ctx, v122);
    let mut v124: u64 = v123
        .wrapping_add(1730077239 as u64);
    let mut v125: u64 = v124 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v122, v125);
    let mut v127: u64 = v17 & (2051884032 as u64);
    let mut v128: u64 = v11
        .wrapping_add(18446744073709542976 as u64);
    let mut v129: u64 = prefix_read_sized::<8>(ctx, v128);
    let mut v130: u64 = v129.wrapping_sub(v15);
    let mut v131: u64 = v130
        .wrapping_add(3546841118 as u64);
    let mut v132: u64 = v131 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v128, v132);
    let mut v134: u64 = v11
        .wrapping_add(18446744073709551080 as u64);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v135 & (1370677946 as u64);
    prefix_write_sized::<4>(ctx, v134, v136);
    let mut v138: u64 = v11
        .wrapping_add(18446744073709551016 as u64);
    let mut v139: u64 = prefix_read_sized::<4>(ctx, v138);
    let mut v140: u64 = v139 & (182032596 as u64);
    prefix_write_sized::<4>(ctx, v138, v140);
    let mut v142: u64 = v11
        .wrapping_add(18446744073709551056 as u64);
    let mut v143: u64 = prefix_read_sized::<4>(ctx, v142);
    let mut v144: u64 = v143 & (1872816348 as u64);
    prefix_write_sized::<4>(ctx, v142, v144);
    let mut v146: u64 = v11
        .wrapping_add(18446744073709551088 as u64);
    let mut v147: u64 = prefix_read_sized::<4>(ctx, v146);
    let mut v148: u64 = v147 & (41740308 as u64);
    prefix_write_sized::<4>(ctx, v146, v148);
    let mut v150: u64 = v11
        .wrapping_add(18446744073709551208 as u64);
    let mut v151: u64 = prefix_read_sized::<4>(ctx, v150);
    let mut v152: u64 = v151 & (294620672 as u64);
    prefix_write_sized::<4>(ctx, v150, v152);
    let mut v154: u64 = v11
        .wrapping_add(18446744073709551184 as u64);
    let mut v155: u64 = prefix_read_sized::<4>(ctx, v154);
    let mut v156: u64 = v155 & (3109989680 as u64);
    prefix_write_sized::<4>(ctx, v154, v156);
    let mut v158: u64 = v11
        .wrapping_add(18446744073709551064 as u64);
    let mut v159: u64 = prefix_read_sized::<4>(ctx, v158);
    let mut v160: u64 = v159 & (339551010 as u64);
    prefix_write_sized::<4>(ctx, v158, v160);
    let mut v162: u64 = v11
        .wrapping_add(18446744073709551104 as u64);
    let mut v163: u64 = prefix_read_sized::<4>(ctx, v162);
    let mut v164: u64 = v163 & (2657768442 as u64);
    prefix_write_sized::<4>(ctx, v162, v164);
    let mut v166: u64 = v11
        .wrapping_add(18446744073709551048 as u64);
    let mut v167: u64 = prefix_read_sized::<4>(ctx, v166);
    let mut v168: u64 = v167 & (2742427860 as u64);
    prefix_write_sized::<4>(ctx, v166, v168);
    let mut v170: u64 = v11
        .wrapping_add(18446744073709550944 as u64);
    let mut v171: u64 = prefix_read_sized::<4>(ctx, v170);
    let mut v172: u64 = v171 & (3051115780 as u64);
    prefix_write_sized::<4>(ctx, v170, v172);
    let mut v174: u64 = v11
        .wrapping_add(18446744073709551040 as u64);
    let mut v175: u64 = prefix_read_sized::<4>(ctx, v174);
    let mut v176: u64 = v175 & (494027252 as u64);
    prefix_write_sized::<4>(ctx, v174, v176);
    let mut v178: u64 = v11
        .wrapping_add(18446744073709551176 as u64);
    let mut v179: u64 = prefix_read_sized::<4>(ctx, v178);
    let mut v180: u64 = v179 & (142193772 as u64);
    prefix_write_sized::<4>(ctx, v178, v180);
    let mut v182: u64 = v11
        .wrapping_add(18446744073709551168 as u64);
    let mut v183: u64 = prefix_read_sized::<4>(ctx, v182);
    let mut v184: u64 = v183 & (2879071340 as u64);
    prefix_write_sized::<4>(ctx, v182, v184);
    let mut v186: u64 = v11
        .wrapping_add(18446744073709550576 as u64);
    let mut v187: u64 = prefix_read_sized::<4>(ctx, v186);
    let mut v188: u64 = v187 & (3929515806 as u64);
    prefix_write_sized::<4>(ctx, v186, v188);
    let mut v190: u64 = v11
        .wrapping_add(18446744073709551232 as u64);
    let mut v191: u64 = prefix_read_sized::<4>(ctx, v190);
    let mut v192: u64 = v191 & (2371509496 as u64);
    prefix_write_sized::<4>(ctx, v190, v192);
    let mut v194: u64 = v11
        .wrapping_add(18446744073709551200 as u64);
    let mut v195: u64 = prefix_read_sized::<4>(ctx, v194);
    let mut v196: u64 = v195 & (119756924 as u64);
    prefix_write_sized::<4>(ctx, v194, v196);
    let mut v198: u64 = v11
        .wrapping_add(18446744073709551224 as u64);
    let mut v199: u64 = prefix_read_sized::<4>(ctx, v198);
    let mut v200: u64 = v199 & (1625574626 as u64);
    prefix_write_sized::<4>(ctx, v198, v200);
    let mut v202: u64 = v11
        .wrapping_add(18446744073709551192 as u64);
    let mut v203: u64 = prefix_read_sized::<4>(ctx, v202);
    let mut v204: u64 = v203 & (204519218 as u64);
    prefix_write_sized::<4>(ctx, v202, v204);
    let mut v206: u64 = v11
        .wrapping_add(18446744073709551072 as u64);
    let mut v207: u64 = prefix_read_sized::<4>(ctx, v206);
    let mut v208: u64 = v207 & (3460154478 as u64);
    prefix_write_sized::<4>(ctx, v206, v208);
    let mut v210: u64 = v29.wrapping_sub(v127);
    let mut v211: u64 = v210
        .wrapping_add(1025942040 as u64);
    let mut v212: u64 = v211 & (4294967295 as u64);
    let mut v213: u64 = v11
        .wrapping_add(18446744073709534520 as u64);
    prefix_write_sized::<8>(ctx, v213, v212);
    let mut v215: u64 = v0 << 32 as u64;
    let mut v216: u64 = (v215 as i64 >> 30 as u64)
        as u64;
    let mut v217: u64 = v19.wrapping_add(v216);
    let mut v218: u64 = prefix_read_sized::<4>(ctx, v217);
    let mut v219: u64 = v218 << 32 as u64;
    let mut v220: u64 = (v219 as i64 >> 32 as u64)
        as u64;
    let mut v221: u64 = p1
        .wrapping_add(3035739 as u64);
    let mut v222: u64 = v220.wrapping_add(v221);
    let mut v223: u8 = ((v222 < v221) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v224: u64 = (18446744073706515876 as u64)
        .wrapping_sub(p1);
    let mut v225: u64 = v224 ^ v220;
    let mut v226: u64 = v222 ^ v221;
    let mut v227: u64 = v226 & v225;
    let mut v228: u8 = ((v222 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v229: u8 = v222 as u8;
    let mut v230: u8 = (v229 as u64 >> 4 as u64)
        as u8;
    let mut v231: u8 = v230 ^ v229;
    let mut v232: u8 = (v231 as u64 >> 2 as u64)
        as u8;
    let mut v233: u8 = v232 ^ v231;
    let mut v234: u8 = (v233 as u64 >> 1 as u64)
        as u8;
    let mut v235: u8 = v234 ^ v233;
    let mut v236: u64 = v11
        .wrapping_add(18446744073709551280 as u64);
    let mut v237: u64 = prefix_read_sized::<8>(ctx, v236);
    let mut v238: u64 = v222.wrapping_sub(p1);
    *p0 = v220;
    *v1 = v2;
    *v3 = v222;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v237;
    *v16 = v127;
    *v18 = v19;
    *v20 = v50;
    *v22 = 1568647171 as u64;
    *v24 = v41;
    *v26 = v37;
    *v28 = v212;
    let mut v255: u8 = v235 << 2 as u64;
    let mut v256: u8 = v255 & 4u8;
    let mut v257: u8 = v223;
    let mut v258: u8 = v256 | v257;
    let mut v259: u8 = v258 ^ 4u8;
    let mut v260: u64 = v259 as u64;
    let mut v261: u64 = (if v228 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v262: u64 = v222 >> 56 as u64;
    let mut v263: u64 = v262 & (128 as u64);
    let mut v264: u64 = v227 >> 52 as u64;
    let mut v265: u64 = v264 & (2048 as u64);
    let mut v266: u64 = v263 | v261;
    let mut v267: u64 = v266 | v265;
    let mut v268: u64 = v267 | v260;
    *v30 = v268;
    *v31 = 2245 as u64;
    return v238;
}
pub(crate) unsafe fn temari_spc_key_setup_2e54e0(ctx: *mut super::prefix_context, 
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v7 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(228304357u32);
    let mut v11: u64 = v10 as u64;
    let mut v12: u64 = v11
        .wrapping_mul(2859588109 as u64);
    let mut v13: u64 = v12 >> 44 as u64;
    let mut v14: u32 = v13 as u32;
    let mut v15: u32 = v14.wrapping_mul(4294961144u32);
    let mut v16: u32 = v15.wrapping_add(v10);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v19: u64 = prefix_read_sized::<8>(ctx, v18);
    let mut v20: u64 = v19.wrapping_add(v17);
    let mut v21: u64 = prefix_read_sized::<1>(ctx, v20);
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22 & 255u32;
    let mut v24: u32 = v23 ^ 2070918093u32;
    let mut v25: u32 = v23 << 1 as u64;
    let mut v26: u32 = v25 ^ 100u32;
    let mut v27: u32 = v26.wrapping_add(v24);
    let mut v28: u32 = v27.wrapping_mul(6419u32);
    let mut v29: u32 = v28.wrapping_add(4049583105u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v30
        .wrapping_mul(125400505 as u64);
    let mut v32: u64 = v31 >> 40 as u64;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33.wrapping_mul(4294958528u32);
    let mut v35: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u32 = v34.wrapping_add(v29);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v38 << 2 as u64;
    let mut v40: u64 = v39.wrapping_add(v36);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(4165 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(3141 as u64);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v49 & (255 as u64);
    let mut v51: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v5
        .wrapping_add(3687 as u64);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(5007 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u64 = v58 & (255 as u64);
    let mut v60: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u32 = v41 as u32;
    let mut v63: u32 = v62 & 255u32;
    let mut v64: u32 = v63 ^ 81u32;
    let mut v65: u32 = v64 << 1 as u64;
    let mut v66: u32 = v65 & 56u32;
    let mut v67: u32 = v64.wrapping_add(928982044u32);
    let mut v68: u32 = v67.wrapping_sub(v66);
    let mut v69: u32 = v68 ^ 394735132u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = (v62 as u64 >> 8 as u64)
        as u32;
    let mut v72: u32 = v71 & 255u32;
    let mut v73: u32 = v70 & 16785348u32;
    let mut v74: u32 = v72 ^ 138u32;
    let mut v75: u32 = v74 << 1 as u64;
    let mut v76: u32 = v75 & 124u32;
    let mut v77: u32 = v74.wrapping_add(77758782u32);
    let mut v78: u32 = v77.wrapping_sub(v76);
    let mut v79: u32 = v78 ^ 176198014u32;
    let mut v80: u32 = v69.wrapping_add(78032866u32);
    let mut v81: u32 = v80.wrapping_sub(v73);
    let mut v82: u32 = v79 << 1 as u64;
    let mut v83: u32 = v82 & 402680508u32;
    let mut v84: u32 = v79.wrapping_add(202454366u32);
    let mut v85: u32 = v84.wrapping_sub(v83);
    let mut v86: u32 = (v62 as u64 >> 16 as u64)
        as u32;
    let mut v87: u32 = v86 & 255u32;
    let mut v88: u32 = v87 ^ 204u32;
    let mut v89: u32 = v85 ^ 36906315u32;
    let mut v90: u32 = v88 << 1 as u64;
    let mut v91: u32 = v90 & 242u32;
    let mut v92: u32 = v81 ^ 612279687u32;
    let mut v93: u32 = v88.wrapping_add(526185849u32);
    let mut v94: u32 = v93.wrapping_sub(v91);
    let mut v95: u32 = v94 ^ 257488218u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v89.wrapping_mul(5621u32);
    let mut v98: u32 = v96 & 537396914u32;
    let mut v99: u32 = v95.wrapping_add(1430653785u32);
    let mut v100: u32 = v99.wrapping_sub(v98);
    let mut v101: u32 = v92.wrapping_mul(5621u32);
    let mut v102: u32 = v101 ^ 3168794623u32;
    let mut v103: u32 = v92.wrapping_mul(11242u32);
    let mut v104: u32 = v103 & 2042621950u32;
    let mut v105: u32 = v102.wrapping_add(1158201131u32);
    let mut v106: u32 = v105.wrapping_add(v104);
    let mut v107: u32 = (v62 as u64 >> 24 as u64)
        as u32;
    let mut v108: u32 = v107 ^ 77u32;
    let mut v109: u32 = v108.wrapping_mul(5621u32);
    let mut v110: u32 = v109 ^ 2543681454u32;
    let mut v111: u32 = v89.wrapping_mul(11242u32);
    let mut v112: u32 = v108.wrapping_mul(11242u32);
    let mut v113: u32 = v112 & 3866460u32;
    let mut v114: u32 = v110.wrapping_add(1783314300u32);
    let mut v115: u32 = v114.wrapping_add(v113);
    let mut v116: u32 = v97 ^ 4036231155u32;
    let mut v117: u64 = v115 as u64;
    let mut v118: u64 = v117
        .wrapping_mul(2859588109 as u64);
    let mut v119: u64 = v118 >> 44 as u64;
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = v120.wrapping_mul(4294961144u32);
    let mut v122: u32 = v111 & 1630011366u32;
    let mut v123: u32 = v121.wrapping_add(v115);
    let mut v124: u64 = v123 as u64;
    let mut v125: u32 = v100 ^ 1161956185u32;
    let mut v126: u32 = v125.wrapping_mul(5621u32);
    let mut v127: u32 = v116.wrapping_add(290764599u32);
    let mut v128: u32 = v127.wrapping_add(v122);
    let mut v129: u32 = v126 ^ 1375076351u32;
    let mut v130: u32 = v125.wrapping_mul(11242u32);
    let mut v131: u32 = v130 & 602669054u32;
    let mut v132: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v133: u64 = prefix_read_sized::<8>(ctx, v132);
    let mut v134: u64 = v133
        .wrapping_add(3763 as u64);
    let mut v135: u64 = prefix_read_sized::<1>(ctx, v134);
    let mut v136: u32 = v129.wrapping_add(2951919403u32);
    let mut v137: u32 = v136.wrapping_add(v131);
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = v138
        .wrapping_mul(2859588109 as u64);
    let mut v140: u64 = v139 >> 44 as u64;
    let mut v141: u64 = v19.wrapping_add(v124);
    let mut v142: u64 = prefix_read_sized::<1>(ctx, v141);
    let mut v143: u32 = v142 as u32;
    let mut v144: u32 = v143 & 255u32;
    let mut v145: u32 = v140 as u32;
    let mut v146: u32 = v145.wrapping_mul(4294961144u32);
    let mut v147: u32 = v146.wrapping_add(v137);
    let mut v148: u64 = v147 as u64;
    let mut v149: u32 = v144 ^ 50u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 358u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u64 = v128 as u64;
    let mut v154: u64 = v153
        .wrapping_mul(2859588109 as u64);
    let mut v155: u64 = v154 >> 44 as u64;
    let mut v156: u32 = v155 as u32;
    let mut v157: u32 = v156.wrapping_mul(4294961144u32);
    let mut v158: u64 = v19.wrapping_add(v148);
    let mut v159: u64 = prefix_read_sized::<1>(ctx, v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160 & 255u32;
    let mut v162: u32 = v161 ^ 50u32;
    let mut v163: u32 = v157.wrapping_add(v128);
    let mut v164: u64 = v163 as u64;
    let mut v165: u32 = v162 << 1 as u64;
    let mut v166: u32 = v165 & 220u32;
    let mut v167: u32 = v162.wrapping_sub(v166);
    let mut v168: u32 = v152 << 16 as u64;
    let mut v169: u32 = v167 << 8 as u64;
    let mut v170: u32 = v168.wrapping_add(364052480u32);
    let mut v171: u32 = v170 ^ 364052480u32;
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172 & 1367080960u32;
    let mut v174: u32 = v169.wrapping_add(2807918080u32);
    let mut v175: u32 = v171.wrapping_add(683547780u32);
    let mut v176: u32 = v175.wrapping_sub(v173);
    let mut v177: u32 = v174 ^ 2807918080u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 878214144u32;
    let mut v180: u32 = v177.wrapping_add(439107081u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u64 = v106 as u64;
    let mut v183: u64 = v182
        .wrapping_mul(2859588109 as u64);
    let mut v184: u64 = v183 >> 44 as u64;
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185.wrapping_mul(4294961144u32);
    let mut v187: u64 = v19.wrapping_add(v164);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u32 = v188 as u32;
    let mut v190: u32 = v189 & 255u32;
    let mut v191: u32 = v176 ^ 683547780u32;
    let mut v192: u32 = v181 ^ 439107081u32;
    let mut v193: u32 = v186.wrapping_add(v106);
    let mut v194: u64 = v193 as u64;
    let mut v195: u32 = v192 | v191;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 884552094u32;
    let mut v198: u32 = v195.wrapping_add(1516017871u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v190 ^ 50u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v203: u64 = prefix_read_sized::<8>(ctx, v202);
    let mut v204: u64 = v203
        .wrapping_add(2443 as u64);
    let mut v205: u64 = prefix_read_sized::<1>(ctx, v204);
    let mut v206: u32 = v201 & 368u32;
    let mut v207: u32 = v200.wrapping_add(2064620984u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u64 = v19
        .wrapping_add(4294 as u64);
    let mut v210: u64 = prefix_read_sized::<1>(ctx, v209);
    let mut v211: u32 = v199 ^ 1516017871u32;
    let mut v212: u32 = v208 ^ 2064620984u32;
    let mut v213: u32 = v211 | v212;
    let mut v214: u64 = v19.wrapping_add(v194);
    let mut v215: u64 = prefix_read_sized::<1>(ctx, v214);
    let mut v216: u32 = v215 as u32;
    let mut v217: u32 = v216 & 255u32;
    let mut v218: u32 = v213 << 1 as u64;
    let mut v219: u32 = v218 & 9182234u32;
    let mut v220: u32 = v213.wrapping_sub(v219);
    let mut v221: u32 = v220 << 8 as u64;
    let mut v222: u32 = v221.wrapping_add(1175325952u32);
    let mut v223: u32 = v222 ^ 1175325952u32;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 194418176u32;
    let mut v226: u32 = v223.wrapping_add(97209206u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u32 = v217 ^ 50u32;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 406u32;
    let mut v231: u32 = v228.wrapping_add(80320459u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u32 = v227 ^ 97209206u32;
    let mut v234: u32 = v232 ^ 80320459u32;
    let mut v235: u32 = v8.wrapping_mul(6419u32);
    let mut v236: u32 = v235.wrapping_add(2588334469u32);
    let mut v237: u32 = v233 | v234;
    let mut v238: u64 = v236 as u64;
    let mut v239: u64 = v238
        .wrapping_mul(125400505 as u64);
    let mut v240: u64 = v239 >> 40 as u64;
    let mut v241: u32 = v240 as u32;
    let mut v242: u32 = v241.wrapping_mul(4294958528u32);
    let mut v243: u32 = v242.wrapping_add(v236);
    let mut v244: u64 = v243 as u64;
    let mut v245: u32 = v237 << 1 as u64;
    let mut v246: u32 = v245 & 2615131752u32;
    let mut v247: u32 = v237.wrapping_add(1307565876u32);
    let mut v248: u32 = v247.wrapping_sub(v246);
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = v5
        .wrapping_add(4180 as u64);
    let mut v251: u64 = prefix_read_sized::<1>(ctx, v250);
    let mut v252: u64 = v244 << 2 as u64;
    let mut v253: u64 = v252.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v253, v249);
    let mut v255: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v256: u64 = prefix_read_sized::<8>(ctx, v255);
    let mut v257: u64 = v7 & (4294967295 as u64);
    let mut v258: u8 = ((v257 == (1568647426 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v259: u64 = v7.wrapping_add(1 as u64);
    let mut v260: u64 = v259 & (4294967295 as u64);
    let mut v261: u64 = v251 & (255 as u64);
    let mut v262: u64 = v210 & (255 as u64);
    let mut v263: u64 = v205 & (255 as u64);
    let mut v264: u64 = v135 & (255 as u64);
    let mut v265: u64 = v54 & (255 as u64);
    let mut v266: u64 = v45 & (255 as u64);
    let mut v267: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v268: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v269: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v270: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v271: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v272: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v277: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v278: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v279: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v280: u64 = (if v258 as i32 != 0 {
        9 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v281: u64 = v256.wrapping_add(v280);
    let mut v282: u64 = v281 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v255, v282);
    let mut v284: u64 = v258 as u64;
    let mut v285: u64 = v256.wrapping_add(v284);
    let mut v286: u64 = v285 << 32 as u64;
    let mut v287: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v288: u64 = (v286 as i64 >> 30 as u64)
        as u64;
    let mut v289: u64 = v287.wrapping_add(v288);
    let mut v290: u64 = prefix_read_sized::<4>(ctx, v289);
    let mut v291: u64 = v290 << 32 as u64;
    let mut v292: u64 = (v291 as i64 >> 32 as u64)
        as u64;
    let mut v293: u64 = p1
        .wrapping_add(3036384 as u64);
    let mut v294: u64 = v292.wrapping_add(v293);
    let mut v295: u8 = ((v294 < v292) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v296: u64 = (18446744073706515231 as u64)
        .wrapping_sub(p1);
    let mut v297: u64 = v296 ^ v292;
    let mut v298: u64 = v294 ^ v292;
    let mut v299: u64 = v298 & v297;
    let mut v300: u8 = ((v294 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v301: u8 = v294 as u8;
    let mut v302: u8 = (v301 as u64 >> 4 as u64)
        as u8;
    let mut v303: u8 = v302 ^ v301;
    let mut v304: u8 = (v303 as u64 >> 2 as u64)
        as u8;
    let mut v305: u8 = v304 ^ v303;
    let mut v306: u8 = (v305 as u64 >> 1 as u64)
        as u8;
    let mut v307: u8 = v306 ^ v305;
    *p0 = v294;
    *v279 = v203;
    *v278 = v293;
    *v277 = v264;
    *v276 = v282;
    *v275 = v19;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v274 = v263;
    *v273 = v36;
    *v272 = v261;
    *v6 = v260;
    *v271 = v265;
    *v270 = v262;
    *v269 = v266;
    let mut v324: u8 = v307 << 2 as u64;
    let mut v325: u8 = v324 & 4u8;
    let mut v326: u8 = v295;
    let mut v327: u8 = v325 | v326;
    let mut v328: u8 = v327 ^ 4u8;
    let mut v329: u64 = v328 as u64;
    let mut v330: u64 = (if v300 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v331: u64 = v294 >> 56 as u64;
    let mut v332: u64 = v331 & (128 as u64);
    let mut v333: u64 = v299 >> 52 as u64;
    let mut v334: u64 = v333 & (2048 as u64);
    let mut v335: u64 = v332 | v330;
    let mut v336: u64 = v335 | v334;
    let mut v337: u64 = v336 | v329;
    *v268 = v337;
    *v267 = 2245 as u64;
    let mut v340: u64 = v294.wrapping_sub(p1);
    return v340;
}
pub(crate) unsafe fn temari_spc_key_setup_2e58a1(ctx: *mut super::prefix_context, 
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
    let mut v3: u64 = *v2;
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
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v26, v6);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709546248 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709551080 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709546232 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709551016 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709549552 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709551056 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = v8
        .wrapping_add(18446744073709546288 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v8
        .wrapping_add(18446744073709551088 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709547120 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v57.wrapping_sub(v59);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709549544 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v68);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709550488 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v70, v75);
    let mut v77: u64 = v8
        .wrapping_add(18446744073709549496 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v78.wrapping_sub(v80);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v77, v82);
    let mut v84: u64 = v8
        .wrapping_add(18446744073709550368 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v85.wrapping_sub(v87);
    let mut v89: u64 = v88 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v84, v89);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709549304 as u64);
    let mut v92: u64 = prefix_read_sized::<8>(ctx, v91);
    let mut v93: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v92.wrapping_sub(v94);
    let mut v96: u64 = v95 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v91, v96);
    let mut v98: u64 = v8
        .wrapping_add(18446744073709549296 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v99.wrapping_sub(v101);
    let mut v103: u64 = v102 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v103);
    let mut v105: u64 = v8
        .wrapping_add(18446744073709549632 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u64 = v8
        .wrapping_add(18446744073709551176 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v106.wrapping_sub(v108);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v105, v110);
    let mut v112: u64 = v8
        .wrapping_add(18446744073709549672 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v113.wrapping_sub(v115);
    let mut v117: u64 = v116 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v112, v117);
    let mut v119: u64 = v8
        .wrapping_add(18446744073709549616 as u64);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v121: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v122: u64 = prefix_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v120.wrapping_sub(v122);
    let mut v124: u64 = v123 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v119, v124);
    let mut v126: u64 = v8
        .wrapping_add(18446744073709550592 as u64);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v126);
    let mut v128: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v129: u64 = prefix_read_sized::<4>(ctx, v128);
    let mut v130: u64 = v127.wrapping_sub(v129);
    let mut v131: u64 = v130 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v126, v131);
    let mut v133: u64 = v8
        .wrapping_add(18446744073709549472 as u64);
    let mut v134: u64 = prefix_read_sized::<8>(ctx, v133);
    let mut v135: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v136: u64 = prefix_read_sized::<4>(ctx, v135);
    let mut v137: u64 = v134.wrapping_sub(v136);
    let mut v138: u64 = v137 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v133, v138);
    let mut v140: u64 = v8
        .wrapping_add(18446744073709549336 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v143: u64 = prefix_read_sized::<4>(ctx, v142);
    let mut v144: u64 = v141.wrapping_sub(v143);
    let mut v145: u64 = v144 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v140, v145);
    let mut v147: u64 = v8
        .wrapping_add(18446744073709546320 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v150: u64 = prefix_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v148.wrapping_sub(v150);
    let mut v152: u64 = v151 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v147, v152);
    let mut v154: u64 = v8
        .wrapping_add(18446744073709546296 as u64);
    let mut v155: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v156: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v157: u64 = prefix_read_sized::<4>(ctx, v156);
    let mut v158: u64 = v155.wrapping_sub(v157);
    let mut v159: u64 = v158 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v154, v159);
    let mut v161: u32 = v21 as u32;
    let mut v162: u32 = v161 ^ 50u32;
    let mut v163: u32 = v162 << 1 as u64;
    let mut v164: u32 = v163 & 260u32;
    let mut v165: u32 = v162.wrapping_sub(v164);
    let mut v166: u32 = v165 << 16 as u64;
    let mut v167: u32 = v19 as u32;
    let mut v168: u32 = v167 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 246u32;
    let mut v171: u32 = v168.wrapping_sub(v170);
    let mut v172: u32 = v171 << 8 as u64;
    let mut v173: u32 = v166.wrapping_add(662831104u32);
    let mut v174: u32 = v173 ^ 662831104u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 3594256384u32;
    let mut v177: u32 = v174.wrapping_add(1797149940u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v172.wrapping_add(131234560u32);
    let mut v180: u32 = v179 ^ 131234560u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 3397037056u32;
    let mut v183: u32 = v180.wrapping_add(1698518690u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u32 = v178 ^ 1797149940u32;
    let mut v186: u32 = v184 ^ 1698518690u32;
    let mut v187: u32 = v185 | v186;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 744065688u32;
    let mut v190: u32 = v187.wrapping_add(372032844u32);
    let mut v191: u32 = v190.wrapping_sub(v189);
    let mut v192: u32 = v23 as u32;
    let mut v193: u32 = v192 ^ 50u32;
    let mut v194: u32 = v193 << 1 as u64;
    let mut v195: u32 = v194 & 232u32;
    let mut v196: u32 = v193.wrapping_add(533264500u32);
    let mut v197: u32 = v196.wrapping_sub(v195);
    let mut v198: u32 = v191 ^ 372032844u32;
    let mut v199: u32 = v197 ^ 533264500u32;
    let mut v200: u32 = v198 | v199;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 6873088u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203 << 8 as u64;
    let mut v205: u32 = v204.wrapping_add(879755264u32);
    let mut v206: u32 = v205 ^ 879755264u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 2774448640u32;
    let mut v209: u32 = v206.wrapping_add(1387224557u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v212: u64 = prefix_read_sized::<8>(ctx, v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213 ^ 50u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 150u32;
    let mut v217: u32 = v214.wrapping_add(1639713099u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u32 = v210 ^ 1387224557u32;
    let mut v220: u32 = v218 ^ 1639713099u32;
    let mut v221: u32 = v220 | v219;
    let mut v222: u64 = v221 as u64;
    let mut v223: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v224: u64 = prefix_read_sized::<8>(ctx, v223);
    let mut v225: u32 = v224 as u32;
    let mut v226: u32 = v225 ^ 50u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 378u32;
    let mut v229: u32 = v226.wrapping_sub(v228);
    let mut v230: u32 = v229 << 16 as u64;
    let mut v231: u64 = v3 ^ (50 as u64);
    let mut v232: u64 = v3 << 1 as u64;
    let mut v233: u64 = v232 & (16777088 as u64);
    let mut v234: u64 = v231.wrapping_sub(v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 << 8 as u64;
    let mut v237: u32 = v230.wrapping_add(3787259904u32);
    let mut v238: u32 = v237 ^ 3787259904u32;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 3559915520u32;
    let mut v241: u32 = v238.wrapping_add(1779983141u32);
    let mut v242: u32 = v241.wrapping_sub(v240);
    let mut v243: u32 = v236.wrapping_add(1241038848u32);
    let mut v244: u32 = v243 ^ 1241038848u32;
    let mut v245: u32 = v244 << 1 as u64;
    let mut v246: u32 = v245 & 1768964608u32;
    let mut v247: u32 = v244.wrapping_add(884482491u32);
    let mut v248: u32 = v247.wrapping_sub(v246);
    let mut v249: u32 = v242 ^ 1779983141u32;
    let mut v250: u32 = v248 ^ 884482491u32;
    let mut v251: u32 = v249 | v250;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 346726066u32;
    let mut v254: u32 = v251.wrapping_add(173363033u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u32 = v13 as u32;
    let mut v257: u32 = v256 ^ 50u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 4294967204u32;
    let mut v260: u32 = v257.wrapping_add(1282363602u32);
    let mut v261: u32 = v260.wrapping_sub(v259);
    let mut v262: u32 = v255 ^ 173363033u32;
    let mut v263: u32 = v261 ^ 1282363602u32;
    let mut v264: u32 = v262 | v263;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 5654984u32;
    let mut v267: u32 = v264.wrapping_sub(v266);
    let mut v268: u32 = v267 << 8 as u64;
    let mut v269: u32 = v268.wrapping_add(723837952u32);
    let mut v270: u32 = v269 ^ 723837952u32;
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 296568320u32;
    let mut v273: u32 = v270.wrapping_add(148284292u32);
    let mut v274: u32 = v273.wrapping_sub(v272);
    let mut v275: u32 = v16 as u32;
    let mut v276: u32 = v275 ^ 50u32;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 120u32;
    let mut v279: u32 = v276.wrapping_add(536961084u32);
    let mut v280: u32 = v279.wrapping_sub(v278);
    let mut v281: u32 = v274 ^ 148284292u32;
    let mut v282: u32 = v280 ^ 536961084u32;
    let mut v283: u32 = v281 | v282;
    let mut v284: u64 = v283 as u64;
    let mut v285: u64 = v8
        .wrapping_add(18446744073709547096 as u64);
    prefix_write_sized::<8>(ctx, v285, v284);
    let mut v287: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v288: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v289: u64 = v288
        .wrapping_add(1601 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = v291 & 255u32;
    let mut v293: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v294: u64 = prefix_read_sized::<8>(ctx, v293);
    let mut v295: u64 = v294
        .wrapping_add(1965 as u64);
    let mut v296: u64 = prefix_read_sized::<1>(ctx, v295);
    let mut v297: u64 = v296 & (255 as u64);
    let mut v298: u64 = v297 ^ (50 as u64);
    let mut v299: u64 = v296 << 1 as u64;
    let mut v300: u64 = v299 & (138 as u64);
    let mut v301: u64 = v298.wrapping_sub(v300);
    let mut v302: u32 = v301 as u32;
    let mut v303: u32 = v302 << 8 as u64;
    let mut v304: u64 = v8
        .wrapping_add(18446744073709550880 as u64);
    let mut v305: u64 = prefix_read_sized::<8>(ctx, v304);
    let mut v306: u64 = v305
        .wrapping_add(3247 as u64);
    let mut v307: u64 = prefix_read_sized::<1>(ctx, v306);
    let mut v308: u32 = v307 as u32;
    let mut v309: u32 = v308 & 255u32;
    let mut v310: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v311: u64 = prefix_read_sized::<8>(ctx, v310);
    let mut v312: u64 = v311
        .wrapping_add(4643 as u64);
    let mut v313: u64 = prefix_read_sized::<1>(ctx, v312);
    let mut v314: u32 = v313 as u32;
    let mut v315: u32 = v314 & 255u32;
    let mut v316: u32 = v315 ^ 50u32;
    let mut v317: u32 = v316 << 1 as u64;
    let mut v318: u32 = v317 & 54u32;
    let mut v319: u32 = v316.wrapping_sub(v318);
    let mut v320: u32 = v319 << 16 as u64;
    let mut v321: u32 = v320.wrapping_add(4128964608u32);
    let mut v322: u32 = v321 ^ 4128964608u32;
    let mut v323: u32 = v322 << 1 as u64;
    let mut v324: u32 = v323 & 557842432u32;
    let mut v325: u32 = v322.wrapping_add(1352666190u32);
    let mut v326: u32 = v325.wrapping_sub(v324);
    let mut v327: u32 = v303.wrapping_add(927483136u32);
    let mut v328: u32 = v327 ^ 927483136u32;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 1430261760u32;
    let mut v331: u32 = v328.wrapping_add(1788872715u32);
    let mut v332: u32 = v331.wrapping_sub(v330);
    let mut v333: u32 = v326 ^ 1352666190u32;
    let mut v334: u32 = v332 ^ 1788872715u32;
    let mut v335: u32 = v333 | v334;
    let mut v336: u32 = v335 << 1 as u64;
    let mut v337: u32 = v336 & 1953243320u32;
    let mut v338: u32 = v335.wrapping_add(976621660u32);
    let mut v339: u32 = v338.wrapping_sub(v337);
    let mut v340: u32 = v309 ^ 50u32;
    let mut v341: u32 = v340 << 1 as u64;
    let mut v342: u32 = v341 & 110u32;
    let mut v343: u32 = v340.wrapping_add(595588663u32);
    let mut v344: u32 = v343.wrapping_sub(v342);
    let mut v345: u32 = v339 ^ 976621660u32;
    let mut v346: u32 = v344 ^ 595588663u32;
    let mut v347: u32 = v345 | v346;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 11166752u32;
    let mut v350: u32 = v347.wrapping_sub(v349);
    let mut v351: u32 = v350 << 8 as u64;
    let mut v352: u32 = v351.wrapping_add(1429344256u32);
    let mut v353: u32 = v352 ^ 1429344256u32;
    let mut v354: u32 = v353 << 1 as u64;
    let mut v355: u32 = v354 & 4353024u32;
    let mut v356: u32 = v353.wrapping_add(2176658u32);
    let mut v357: u32 = v356.wrapping_sub(v355);
    let mut v358: u32 = v292 ^ 50u32;
    let mut v359: u32 = v358 << 1 as u64;
    let mut v360: u32 = v359 & 82u32;
    let mut v361: u32 = v358.wrapping_add(929424425u32);
    let mut v362: u32 = v361.wrapping_sub(v360);
    let mut v363: u32 = v357 ^ 2176658u32;
    let mut v364: u32 = v362 ^ 929424425u32;
    let mut v365: u32 = v363 | v364;
    let mut v366: u64 = v365 as u64;
    let mut v367: u64 = v8
        .wrapping_add(18446744073709546264 as u64);
    prefix_write_sized::<8>(ctx, v367, v366);
    let mut v369: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v370: u64 = prefix_read_sized::<8>(ctx, v369);
    let mut v371: u64 = v370
        .wrapping_add(5007 as u64);
    let mut v372: u64 = prefix_read_sized::<1>(ctx, v371);
    let mut v373: u64 = v372 & (255 as u64);
    let mut v374: u64 = v373 ^ (50 as u64);
    let mut v375: u64 = v374 << 1 as u64;
    let mut v376: u64 = v375 & (122 as u64);
    let mut v377: u64 = v374.wrapping_sub(v376);
    let mut v378: u32 = v377 as u32;
    let mut v379: u32 = v378.wrapping_add(101426749u32);
    let mut v380: u64 = v311
        .wrapping_add(2936 as u64);
    let mut v381: u64 = prefix_read_sized::<1>(ctx, v380);
    let mut v382: u32 = v381 as u32;
    let mut v383: u32 = v382 & 255u32;
    let mut v384: u64 = v311
        .wrapping_add(2261 as u64);
    let mut v385: u64 = prefix_read_sized::<1>(ctx, v384);
    let mut v386: u32 = v385 as u32;
    let mut v387: u32 = v386 & 255u32;
    let mut v388: u32 = v387 ^ 50u32;
    let mut v389: u32 = v388 << 1 as u64;
    let mut v390: u32 = v389 & 270u32;
    let mut v391: u32 = v388.wrapping_sub(v390);
    let mut v392: u32 = v391 << 16 as u64;
    let mut v393: u32 = v392.wrapping_add(1938227200u32);
    let mut v394: u32 = v393 ^ 1938227200u32;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 = v395 & 2113142784u32;
    let mut v397: u32 = v394.wrapping_add(1056617950u32);
    let mut v398: u32 = v397.wrapping_sub(v396);
    let mut v399: u32 = v379 << 8 as u64;
    let mut v400: u32 = v399 ^ 195443968u32;
    let mut v401: u32 = v400 << 1 as u64;
    let mut v402: u32 = v401 & 985705984u32;
    let mut v403: u32 = v400.wrapping_add(1566595012u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u32 = v398 ^ 1056617950u32;
    let mut v406: u32 = v404 ^ 1566595012u32;
    let mut v407: u32 = v405 | v406;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 2226328844u32;
    let mut v410: u32 = v407.wrapping_add(1113164422u32);
    let mut v411: u32 = v410.wrapping_sub(v409);
    let mut v412: u32 = v383 ^ 50u32;
    let mut v413: u32 = v412 << 1 as u64;
    let mut v414: u32 = v413 & 502u32;
    let mut v415: u32 = v412.wrapping_add(1552675579u32);
    let mut v416: u32 = v415.wrapping_sub(v414);
    let mut v417: u32 = v411 ^ 1113164422u32;
    let mut v418: u32 = v416 ^ 1552675579u32;
    let mut v419: u32 = v417 | v418;
    let mut v420: u32 = v419 << 1 as u64;
    let mut v421: u32 = v420 & 3310520u32;
    let mut v422: u32 = v419.wrapping_sub(v421);
    let mut v423: u32 = v422 << 8 as u64;
    let mut v424: u32 = v423.wrapping_add(2571230208u32);
    let mut v425: u32 = v424 ^ 2571230208u32;
    let mut v426: u32 = v425 << 1 as u64;
    let mut v427: u32 = v426 & 3631452672u32;
    let mut v428: u32 = v425.wrapping_add(1815726505u32);
    let mut v429: u32 = v428.wrapping_sub(v427);
    let mut v430: u32 = v429 ^ 1815726505u32;
    let mut v431: u32 = v379 ^ 101426749u32;
    let mut v432: u32 = v430 | v431;
    let mut v433: u64 = v432 as u64;
    let mut v434: u64 = v8
        .wrapping_add(18446744073709551384 as u64);
    let mut v435: u64 = prefix_read_sized::<8>(ctx, v434);
    let mut v436: u64 = v435
        .wrapping_add(4734 as u64);
    let mut v437: u64 = prefix_read_sized::<1>(ctx, v436);
    let mut v438: u64 = v437 & (255 as u64);
    let mut v439: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v440: u64 = prefix_read_sized::<8>(ctx, v439);
    let mut v441: u64 = v440
        .wrapping_add(1290 as u64);
    let mut v442: u64 = prefix_read_sized::<1>(ctx, v441);
    let mut v443: u32 = v442 as u32;
    let mut v444: u32 = v443 & 255u32;
    let mut v445: u64 = v311
        .wrapping_add(5705 as u64);
    let mut v446: u64 = prefix_read_sized::<1>(ctx, v445);
    let mut v447: u32 = v446 as u32;
    let mut v448: u32 = v447 & 255u32;
    let mut v449: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v450: u64 = prefix_read_sized::<8>(ctx, v449);
    let mut v451: u64 = v450
        .wrapping_add(2701 as u64);
    let mut v452: u64 = prefix_read_sized::<1>(ctx, v451);
    let mut v453: u32 = v452 as u32;
    let mut v454: u32 = v453 & 255u32;
    let mut v455: u32 = v448 ^ 50u32;
    let mut v456: u32 = v455 << 1 as u64;
    let mut v457: u32 = v456 & 480u32;
    let mut v458: u32 = v455.wrapping_sub(v457);
    let mut v459: u32 = v458 << 16 as u64;
    let mut v460: u32 = v444 ^ 50u32;
    let mut v461: u32 = v460 << 1 as u64;
    let mut v462: u32 = v461 & 100u32;
    let mut v463: u32 = v460.wrapping_sub(v462);
    let mut v464: u32 = v463 << 8 as u64;
    let mut v465: u32 = v459.wrapping_add(2062548992u32);
    let mut v466: u32 = v465 ^ 2062548992u32;
    let mut v467: u32 = v466 << 1 as u64;
    let mut v468: u32 = v467 & 1715208192u32;
    let mut v469: u32 = v466.wrapping_add(1931346980u32);
    let mut v470: u32 = v469.wrapping_sub(v468);
    let mut v471: u32 = v464.wrapping_add(3234738688u32);
    let mut v472: u32 = v471 ^ 3234738688u32;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 13801984u32;
    let mut v475: u32 = v472.wrapping_add(6901212u32);
    let mut v476: u32 = v475.wrapping_sub(v474);
    let mut v477: u32 = v470 ^ 1931346980u32;
    let mut v478: u32 = v476 ^ 6901212u32;
    let mut v479: u32 = v477 | v478;
    let mut v480: u32 = v479 << 1 as u64;
    let mut v481: u32 = v480 & 230241612u32;
    let mut v482: u32 = v479.wrapping_add(115120806u32);
    let mut v483: u32 = v482.wrapping_sub(v481);
    let mut v484: u32 = v454 ^ 50u32;
    let mut v485: u32 = v484 << 1 as u64;
    let mut v486: u32 = v485 & 326u32;
    let mut v487: u32 = v484.wrapping_add(584540579u32);
    let mut v488: u32 = v487.wrapping_sub(v486);
    let mut v489: u32 = v483 ^ 115120806u32;
    let mut v490: u32 = v488 ^ 584540579u32;
    let mut v491: u32 = v489 | v490;
    let mut v492: u32 = v491 << 1 as u64;
    let mut v493: u32 = v492 & 10394738u32;
    let mut v494: u32 = v491.wrapping_sub(v493);
    let mut v495: u32 = v494 << 8 as u64;
    let mut v496: u32 = v495.wrapping_add(1330526464u32);
    let mut v497: u32 = v496 ^ 1330526464u32;
    let mut v498: u32 = v497 << 1 as u64;
    let mut v499: u32 = v498 & 3138690048u32;
    let mut v500: u32 = v497.wrapping_sub(v499);
    let mut v501: u32 = v500.wrapping_add(1569345262u32);
    let mut v502: u64 = v501 as u64;
    let mut v503: u64 = v438 ^ (50 as u64);
    let mut v504: u64 = v503 << 1 as u64;
    let mut v505: u64 = v504 & (378 as u64);
    let mut v506: u64 = v503.wrapping_sub(v505);
    let mut v507: u32 = v506 as u32;
    let mut v508: u32 = v507.wrapping_add(1494931133u32);
    let mut v509: u64 = v8
        .wrapping_add(18446744073709541704 as u64);
    prefix_write_sized::<4>(ctx, v509, v502);
    let mut v511: u32 = v501 ^ 1569345262u32;
    let mut v512: u32 = v508 ^ 1494931133u32;
    let mut v513: u32 = v511 | v512;
    let mut v514: u64 = v513 as u64;
    let mut v515: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v516: u64 = prefix_read_sized::<8>(ctx, v515);
    let mut v517: u64 = v516
        .wrapping_add(3338 as u64);
    let mut v518: u64 = prefix_read_sized::<1>(ctx, v517);
    let mut v519: u64 = v518 & (255 as u64);
    let mut v520: u64 = v8
        .wrapping_add(18446744073709551416 as u64);
    let mut v521: u64 = prefix_read_sized::<8>(ctx, v520);
    let mut v522: u64 = v521
        .wrapping_add(3065 as u64);
    let mut v523: u64 = prefix_read_sized::<1>(ctx, v522);
    let mut v524: u32 = v523 as u32;
    let mut v525: u32 = v524 & 255u32;
    let mut v526: u64 = v370
        .wrapping_add(2481 as u64);
    let mut v527: u64 = prefix_read_sized::<1>(ctx, v526);
    let mut v528: u32 = v527 as u32;
    let mut v529: u32 = v528 & 255u32;
    let mut v530: u32 = v529 ^ 50u32;
    let mut v531: u32 = v530 << 1 as u64;
    let mut v532: u32 = v531 & 94u32;
    let mut v533: u32 = v530.wrapping_sub(v532);
    let mut v534: u32 = v533 << 16 as u64;
    let mut v535: u64 = v8
        .wrapping_add(18446744073709550920 as u64);
    let mut v536: u64 = prefix_read_sized::<8>(ctx, v535);
    let mut v537: u64 = v536
        .wrapping_add(1950 as u64);
    let mut v538: u64 = prefix_read_sized::<1>(ctx, v537);
    let mut v539: u32 = v538 as u32;
    let mut v540: u32 = v539 & 255u32;
    let mut v541: u32 = v540 ^ 50u32;
    let mut v542: u32 = v541 << 1 as u64;
    let mut v543: u32 = v542 & 500u32;
    let mut v544: u32 = v541.wrapping_sub(v543);
    let mut v545: u32 = v544 << 8 as u64;
    let mut v546: u32 = v534.wrapping_add(1429143552u32);
    let mut v547: u32 = v546 ^ 1429143552u32;
    let mut v548: u32 = v547 << 1 as u64;
    let mut v549: u32 = v548 & 365559808u32;
    let mut v550: u32 = v547.wrapping_add(1256533837u32);
    let mut v551: u32 = v550.wrapping_sub(v549);
    let mut v552: u32 = v545.wrapping_add(1436350976u32);
    let mut v553: u32 = v552 ^ 1436350976u32;
    let mut v554: u32 = v553 << 1 as u64;
    let mut v555: u32 = v554 & 243610624u32;
    let mut v556: u32 = v553.wrapping_add(1195547195u32);
    let mut v557: u32 = v556.wrapping_sub(v555);
    let mut v558: u32 = v551 ^ 1256533837u32;
    let mut v559: u32 = v557 ^ 1195547195u32;
    let mut v560: u32 = v559 | v558;
    let mut v561: u32 = v560 << 1 as u64;
    let mut v562: u32 = v561 & 1167318766u32;
    let mut v563: u32 = v560.wrapping_add(583659383u32);
    let mut v564: u32 = v563.wrapping_sub(v562);
    let mut v565: u32 = v525 ^ 50u32;
    let mut v566: u32 = v565 << 1 as u64;
    let mut v567: u32 = v566 & 158u32;
    let mut v568: u32 = v565.wrapping_add(1800113999u32);
    let mut v569: u32 = v568.wrapping_sub(v567);
    let mut v570: u32 = v564 ^ 583659383u32;
    let mut v571: u32 = v569 ^ 1800113999u32;
    let mut v572: u32 = v570 | v571;
    let mut v573: u32 = v572 << 1 as u64;
    let mut v574: u32 = v573 & 14575224u32;
    let mut v575: u32 = v572.wrapping_sub(v574);
    let mut v576: u32 = v575 << 8 as u64;
    let mut v577: u32 = v576.wrapping_add(1865628672u32);
    let mut v578: u32 = v577 ^ 1865628672u32;
    let mut v579: u32 = v578 << 1 as u64;
    let mut v580: u32 = v579 & 697033216u32;
    let mut v581: u32 = v578.wrapping_add(348516612u32);
    let mut v582: u32 = v581.wrapping_sub(v580);
    let mut v583: u64 = v519 ^ (50 as u64);
    let mut v584: u64 = v519 << 1 as u64;
    let mut v585: u64 = v584 & (26 as u64);
    let mut v586: u64 = v583.wrapping_sub(v585);
    let mut v587: u32 = v586 as u32;
    let mut v588: u32 = v587.wrapping_add(1267597069u32);
    let mut v589: u32 = v582 ^ 348516612u32;
    let mut v590: u32 = v588 ^ 1267597069u32;
    let mut v591: u32 = v589 | v590;
    let mut v592: u64 = v591 as u64;
    let mut v593: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v594: u64 = prefix_read_sized::<8>(ctx, v593);
    let mut v595: u64 = v594
        .wrapping_add(4089 as u64);
    let mut v596: u64 = prefix_read_sized::<1>(ctx, v595);
    let mut v597: u32 = v596 as u32;
    let mut v598: u32 = v597 & 255u32;
    let mut v599: u64 = v516
        .wrapping_add(5667 as u64);
    let mut v600: u64 = prefix_read_sized::<1>(ctx, v599);
    let mut v601: u32 = v600 as u32;
    let mut v602: u32 = v601 & 255u32;
    let mut v603: u32 = v602 ^ 50u32;
    let mut v604: u32 = v603 << 1 as u64;
    let mut v605: u32 = v604 & 190u32;
    let mut v606: u32 = v603.wrapping_add(1485695583u32);
    let mut v607: u32 = v606.wrapping_sub(v605);
    let mut v608: u32 = v598 ^ 50u32;
    let mut v609: u32 = v608 << 1 as u64;
    let mut v610: u32 = v609 & 132u32;
    let mut v611: u32 = v608.wrapping_add(1977418050u32);
    let mut v612: u32 = v611.wrapping_sub(v610);
    let mut v613: u64 = v311
        .wrapping_add(2974 as u64);
    let mut v614: u64 = prefix_read_sized::<1>(ctx, v613);
    let mut v615: u32 = v614 as u32;
    let mut v616: u32 = v615 & 255u32;
    let mut v617: u32 = v616 ^ 50u32;
    let mut v618: u32 = v617 << 1 as u64;
    let mut v619: u32 = v618 & 260u32;
    let mut v620: u32 = v617.wrapping_sub(v619);
    let mut v621: u64 = v521
        .wrapping_add(2898 as u64);
    let mut v622: u64 = prefix_read_sized::<1>(ctx, v621);
    let mut v623: u32 = v622 as u32;
    let mut v624: u32 = v623 & 255u32;
    let mut v625: u32 = v624 ^ 50u32;
    let mut v626: u32 = v625 << 1 as u64;
    let mut v627: u32 = v626 & 210u32;
    let mut v628: u32 = v625.wrapping_sub(v627);
    let mut v629: u32 = v620 << 16 as u64;
    let mut v630: u32 = v629.wrapping_add(1501691904u32);
    let mut v631: u32 = v630 ^ 1501691904u32;
    let mut v632: u32 = v631 << 1 as u64;
    let mut v633: u32 = v632 & 168034304u32;
    let mut v634: u32 = v631.wrapping_add(84032769u32);
    let mut v635: u32 = v634.wrapping_sub(v633);
    let mut v636: u32 = v628 << 8 as u64;
    let mut v637: u32 = v636.wrapping_add(192899328u32);
    let mut v638: u32 = v637 ^ 192899328u32;
    let mut v639: u32 = v638 << 1 as u64;
    let mut v640: u32 = v639 & 1048726528u32;
    let mut v641: u32 = 0u32.wrapping_sub(v640);
    let mut v642: u64 = v641 as u64;
    let mut v643: u32 = v638.wrapping_add(1598105199u32);
    let mut v644: u32 = v643.wrapping_sub(v640);
    let mut v645: u32 = v635 ^ 84032769u32;
    let mut v646: u32 = v644 ^ 1598105199u32;
    let mut v647: u32 = v646 | v645;
    let mut v648: u32 = v647 << 1 as u64;
    let mut v649: u32 = v648 & 485615348u32;
    let mut v650: u32 = v647.wrapping_add(1316549498u32);
    let mut v651: u32 = v650.wrapping_sub(v649);
    let mut v652: u32 = v651 ^ 1316549498u32;
    let mut v653: u32 = v612 ^ 1977418050u32;
    let mut v654: u32 = v652 | v653;
    let mut v655: u32 = v654 << 1 as u64;
    let mut v656: u32 = v655 & 11646354u32;
    let mut v657: u32 = v654.wrapping_sub(v656);
    let mut v658: u32 = v657 << 8 as u64;
    let mut v659: u32 = v658.wrapping_add(3638216960u32);
    let mut v660: u32 = v659 ^ 3638216960u32;
    let mut v661: u32 = v660 << 1 as u64;
    let mut v662: u32 = v661 & 1642382848u32;
    let mut v663: u32 = v660.wrapping_add(821191432u32);
    let mut v664: u32 = v663.wrapping_sub(v662);
    let mut v665: u32 = v664 ^ 821191432u32;
    let mut v666: u32 = v607 ^ 1485695583u32;
    let mut v667: u32 = v665 | v666;
    let mut v668: u64 = v667 as u64;
    let mut v669: u64 = v440
        .wrapping_add(2572 as u64);
    let mut v670: u64 = prefix_read_sized::<1>(ctx, v669);
    let mut v671: u32 = v670 as u32;
    let mut v672: u32 = v671 & 255u32;
    let mut v673: u32 = v672 ^ 50u32;
    let mut v674: u32 = v673 << 1 as u64;
    let mut v675: u32 = v674 & 310u32;
    let mut v676: u32 = v673.wrapping_sub(v675);
    let mut v677: u32 = v508 << 16 as u64;
    let mut v678: u32 = v677 ^ 3602710528u32;
    let mut v679: u32 = v677 & 131072u32;
    let mut v680: u32 = v678 & 32702464u32;
    let mut v681: u32 = v680 ^ v679;
    let mut v682: u32 = v676 << 8 as u64;
    let mut v683: u32 = v678.wrapping_add(1240549843u32);
    let mut v684: u32 = v681 << 1 as u64;
    let mut v685: u32 = v683.wrapping_sub(v684);
    let mut v686: u32 = v682.wrapping_add(1828559616u32);
    let mut v687: u32 = v686 ^ 1828559616u32;
    let mut v688: u32 = v687 << 1 as u64;
    let mut v689: u32 = v688 & 2066888192u32;
    let mut v690: u32 = v687.wrapping_add(1033444108u32);
    let mut v691: u32 = v690.wrapping_sub(v689);
    let mut v692: u64 = v440
        .wrapping_add(3649 as u64);
    let mut v693: u64 = prefix_read_sized::<1>(ctx, v692);
    let mut v694: u64 = v693 & (255 as u64);
    let mut v695: u32 = v685 ^ 1240549843u32;
    let mut v696: u32 = v691 ^ 1033444108u32;
    let mut v697: u32 = v696 | v695;
    let mut v698: u32 = v697 << 1 as u64;
    let mut v699: u32 = v698 & 776097974u32;
    let mut v700: u32 = v697.wrapping_add(1461790811u32);
    let mut v701: u32 = v700.wrapping_sub(v699);
    let mut v702: u32 = v701 ^ 1461790811u32;
    let mut v703: u32 = v702 | v571;
    let mut v704: u32 = v703 << 1 as u64;
    let mut v705: u32 = v704 & 824608u32;
    let mut v706: u32 = v703.wrapping_sub(v705);
    let mut v707: u32 = v706 << 8 as u64;
    let mut v708: u32 = v707.wrapping_add(2253033472u32);
    let mut v709: u32 = v708 ^ 2253033472u32;
    let mut v710: u32 = v709 << 1 as u64;
    let mut v711: u32 = v710 & 2939902976u32;
    let mut v712: u32 = v709.wrapping_add(1469951560u32);
    let mut v713: u32 = v712.wrapping_sub(v711);
    let mut v714: u64 = v694 ^ (50 as u64);
    let mut v715: u64 = v694 << 1 as u64;
    let mut v716: u64 = v715 & (386 as u64);
    let mut v717: u64 = v714.wrapping_sub(v716);
    let mut v718: u32 = v717 as u32;
    let mut v719: u32 = v718.wrapping_add(1746131649u32);
    let mut v720: u32 = v713 ^ 1469951560u32;
    let mut v721: u32 = v719 ^ 1746131649u32;
    let mut v722: u32 = v720 | v721;
    let mut v723: u64 = v722 as u64;
    let mut v724: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v725: u64 = prefix_read_sized::<8>(ctx, v724);
    let mut v726: u64 = v725
        .wrapping_add(3232 as u64);
    let mut v727: u64 = prefix_read_sized::<1>(ctx, v726);
    let mut v728: u32 = v727 as u32;
    let mut v729: u32 = v728 & 255u32;
    let mut v730: u32 = v729 ^ 50u32;
    let mut v731: u32 = v729 << 1 as u64;
    let mut v732: u32 = v731 & 272u32;
    let mut v733: u32 = v730.wrapping_sub(v732);
    let mut v734: u32 = v733 << 16 as u64;
    let mut v735: u64 = v725
        .wrapping_add(3634 as u64);
    let mut v736: u64 = prefix_read_sized::<1>(ctx, v735);
    let mut v737: u64 = v736 & (255 as u64);
    let mut v738: u64 = v737 ^ (50 as u64);
    let mut v739: u64 = v736 << 1 as u64;
    let mut v740: u64 = v739 & (146 as u64);
    let mut v741: u64 = v738.wrapping_sub(v740);
    let mut v742: u32 = v741 as u32;
    let mut v743: u32 = v742 << 8 as u64;
    let mut v744: u32 = v734.wrapping_add(3465019392u32);
    let mut v745: u32 = v744 ^ 3465019392u32;
    let mut v746: u32 = v745 << 1 as u64;
    let mut v747: u32 = v746 & 1131544576u32;
    let mut v748: u32 = v745.wrapping_add(1639538554u32);
    let mut v749: u32 = v748.wrapping_sub(v747);
    let mut v750: u32 = v743.wrapping_add(691161344u32);
    let mut v751: u32 = v750 ^ 691161344u32;
    let mut v752: u32 = v751 << 1 as u64;
    let mut v753: u32 = v752 & 1897595392u32;
    let mut v754: u32 = v751.wrapping_add(948797940u32);
    let mut v755: u32 = v754.wrapping_sub(v753);
    let mut v756: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v757: u64 = v756
        .wrapping_add(5553 as u64);
    let mut v758: u64 = prefix_read_sized::<1>(ctx, v757);
    let mut v759: u32 = v758 as u32;
    let mut v760: u32 = v759 & 255u32;
    let mut v761: u32 = v749 ^ 1639538554u32;
    let mut v762: u32 = v755 ^ 948797940u32;
    let mut v763: u32 = v762 | v761;
    let mut v764: u32 = v763 << 1 as u64;
    let mut v765: u32 = v764 & 1058902844u32;
    let mut v766: u32 = v763.wrapping_add(1603193246u32);
    let mut v767: u32 = v766.wrapping_sub(v765);
    let mut v768: u32 = v760 ^ 50u32;
    let mut v769: u32 = v768 << 1 as u64;
    let mut v770: u32 = v769 & 230u32;
    let mut v771: u32 = v768.wrapping_add(500101747u32);
    let mut v772: u32 = v771.wrapping_sub(v770);
    let mut v773: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v774: u64 = prefix_read_sized::<8>(ctx, v773);
    let mut v775: u64 = v774
        .wrapping_add(4180 as u64);
    let mut v776: u64 = prefix_read_sized::<1>(ctx, v775);
    let mut v777: u32 = v776 as u32;
    let mut v778: u32 = v777 & 255u32;
    let mut v779: u32 = v767 ^ 1603193246u32;
    let mut v780: u32 = v772 ^ 500101747u32;
    let mut v781: u32 = v779 | v780;
    let mut v782: u32 = v781 << 1 as u64;
    let mut v783: u32 = v782 & 12772240u32;
    let mut v784: u32 = v781.wrapping_sub(v783);
    let mut v785: u32 = v784 << 8 as u64;
    let mut v786: u32 = v785.wrapping_add(1634846720u32);
    let mut v787: u32 = v786 ^ 1634846720u32;
    let mut v788: u32 = v787 << 1 as u64;
    let mut v789: u32 = v788 & 1159755776u32;
    let mut v790: u32 = v787.wrapping_add(579878118u32);
    let mut v791: u32 = v790.wrapping_sub(v789);
    let mut v792: u32 = v778 ^ 50u32;
    let mut v793: u32 = v792 << 1 as u64;
    let mut v794: u32 = v793 & 424u32;
    let mut v795: u32 = v792.wrapping_add(65419732u32);
    let mut v796: u32 = v795.wrapping_sub(v794);
    let mut v797: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v798: u64 = prefix_read_sized::<8>(ctx, v797);
    let mut v799: u64 = v798
        .wrapping_add(1 as u64);
    let mut v800: u64 = v799 & (4294967295 as u64);
    let mut v801: u32 = v791 ^ 579878118u32;
    let mut v802: u32 = v796 ^ 65419732u32;
    let mut v803: u32 = v801 | v802;
    let mut v804: u64 = v803 as u64;
    let mut v805: u64 = v798 << 32 as u64;
    let mut v806: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v807: u64 = (v805 as i64 >> 30 as u64)
        as u64;
    let mut v808: u64 = v807.wrapping_add(v806);
    let mut v809: u64 = prefix_read_sized::<4>(ctx, v808);
    let mut v810: u64 = v809 << 32 as u64;
    let mut v811: u64 = (v810 as i64 >> 32 as u64)
        as u64;
    let mut v812: u64 = p1
        .wrapping_add(3037345 as u64);
    let mut v813: u64 = v812.wrapping_add(v811);
    let mut v814: u64 = v8
        .wrapping_add(18446744073709542976 as u64);
    let mut v815: u64 = prefix_read_sized::<8>(ctx, v814);
    let mut v816: u32 = v815 as u32;
    let mut v817: u32 = v816.wrapping_add(32u32);
    let mut v818: u8 = ((v816 > 4294967263 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v819: u32 = v816 ^ 4294967295u32;
    let mut v820: u32 = v817 & v819;
    let mut v821: u8 = ((v817 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v822: u8 = v817 as u8;
    let mut v823: u8 = (v822 as u64 >> 4 as u64)
        as u8;
    let mut v824: u8 = v823 ^ v822;
    let mut v825: u8 = (v824 as u64 >> 2 as u64)
        as u8;
    let mut v826: u8 = v825 ^ v824;
    let mut v827: u8 = (v826 as u64 >> 1 as u64)
        as u8;
    let mut v828: u8 = v827 ^ v826;
    let mut v829: u64 = v817 as u64;
    let mut v830: u64 = v8
        .wrapping_add(18446744073709534528 as u64);
    prefix_write_sized::<8>(ctx, v830, v829);
    let mut v832: u64 = v8
        .wrapping_add(18446744073709545440 as u64);
    prefix_write_sized::<8>(ctx, v832, v222);
    let mut v834: u32 = v221 << 1 as u64;
    let mut v835: u64 = v834 as u64;
    prefix_write_sized::<4>(ctx, v93, v835);
    let mut v837: u64 = prefix_read_sized::<8>(ctx, v285);
    let mut v838: u64 = v837 << 1 as u64;
    let mut v839: u64 = v838 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v100, v839);
    let mut v841: u64 = prefix_read_sized::<8>(ctx, v367);
    let mut v842: u64 = v841 << 1 as u64;
    let mut v843: u64 = v842 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v107, v843);
    let mut v845: u32 = v432 << 1 as u64;
    let mut v846: u64 = v845 as u64;
    prefix_write_sized::<4>(ctx, v114, v846);
    prefix_write_sized::<8>(ctx, v149, v514);
    let mut v849: u32 = v513 << 1 as u64;
    let mut v850: u64 = v849 as u64;
    let mut v851: u64 = v8
        .wrapping_add(18446744073709545464 as u64);
    prefix_write_sized::<8>(ctx, v851, v850);
    let mut v853: u32 = v591 << 1 as u64;
    let mut v854: u64 = v853 as u64;
    prefix_write_sized::<4>(ctx, v121, v854);
    let mut v856: u32 = v667 << 1 as u64;
    let mut v857: u64 = v856 as u64;
    prefix_write_sized::<4>(ctx, v128, v857);
    let mut v859: u32 = v722 << 1 as u64;
    let mut v860: u64 = v859 as u64;
    prefix_write_sized::<4>(ctx, v135, v860);
    let mut v862: u64 = v8
        .wrapping_add(18446744073709545448 as u64);
    prefix_write_sized::<8>(ctx, v862, v804);
    let mut v864: u32 = v803 << 1 as u64;
    let mut v865: u64 = v864 as u64;
    prefix_write_sized::<4>(ctx, v142, v865);
    let mut v867: u64 = p1
        .wrapping_add(3040368 as u64);
    let mut v868: u64 = v813.wrapping_sub(p1);
    *p0 = v800;
    *v0 = v642;
    *v1 = 426760080 as u64;
    *v2 = v804;
    *v4 = v813;
    *v5 = v806;
    *v7 = v8;
    *v9 = v10;
    *v11 = v867;
    *v12 = v806;
    *v14 = v592;
    *v15 = v723;
    *v17 = v837;
    *v18 = v668;
    *v20 = v433;
    *v22 = v841;
    let mut v885: u8 = v828 << 2 as u64;
    let mut v886: u8 = v885 & 4u8;
    let mut v887: u8 = v818;
    let mut v888: u8 = v886 | v887;
    let mut v889: u8 = v888 ^ 4u8;
    let mut v890: u64 = v889 as u64;
    let mut v891: u64 = (if v821 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v892: u32 = (v817 as u64 >> 24 as u64)
        as u32;
    let mut v893: u32 = v892 & 128u32;
    let mut v894: u64 = v893 as u64;
    let mut v895: u32 = (v820 as u64 >> 20 as u64)
        as u32;
    let mut v896: u32 = v895 & 2048u32;
    let mut v897: u64 = v896 as u64;
    let mut v898: u64 = v891 | v894;
    let mut v899: u64 = v898 | v897;
    let mut v900: u64 = v899 | v890;
    *v24 = v900;
    *v25 = 2245 as u64;
    return v868;
}
pub(crate) unsafe fn temari_spc_key_setup_2e6470(ctx: *mut super::prefix_context, 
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
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u64 = *v3;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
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
    let mut v23: u32 = v2 as u32;
    let mut v24: u32 = v23.wrapping_mul(6419u32);
    let mut v25: u32 = v24.wrapping_add(852397326u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v32 << 2 as u64;
    let mut v36: u64 = v34.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u32 = v24.wrapping_add(870575934u32);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v40
        .wrapping_mul(125400505 as u64);
    let mut v42: u64 = v41 >> 40 as u64;
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43.wrapping_mul(4294958528u32);
    let mut v45: u32 = v39.wrapping_add(v44);
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v46 << 2 as u64;
    let mut v48: u64 = v34.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v48, v38);
    let mut v50: u64 = v2 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (426760335 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v2.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v0 & (4294967295 as u64);
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: u64 = (if v51 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v61.wrapping_add(v0);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v51 as u64;
    let mut v65: u64 = v0.wrapping_add(v64);
    let mut v66: u64 = v65 << 32 as u64;
    let mut v67: u64 = (v66 as i64 >> 30 as u64)
        as u64;
    let mut v68: u64 = v67.wrapping_add(v10);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 32 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v8);
    let mut v73: u8 = ((v72 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v74: u64 = v8 ^ v71;
    let mut v75: u64 = v74
        ^ (18446744073709551615 as u64);
    let mut v76: u64 = v72 ^ v71;
    let mut v77: u64 = v76 & v75;
    let mut v78: u8 = ((v72 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v79: u8 = v72 as u8;
    let mut v80: u8 = (v79 as u64 >> 4 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 2 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 1 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    *p0 = v63;
    *v60 = v34;
    *v1 = v53;
    *v59 = v72;
    *v58 = v54;
    *v57 = v38;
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
    let mut v102: u8 = v85 << 2 as u64;
    let mut v103: u8 = v102 & 4u8;
    let mut v104: u8 = v73;
    let mut v105: u8 = v103 | v104;
    let mut v106: u8 = v105 ^ 4u8;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = (if v78 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v109: u64 = v72 >> 56 as u64;
    let mut v110: u64 = v109 & (128 as u64);
    let mut v111: u64 = v77 >> 52 as u64;
    let mut v112: u64 = v111 & (2048 as u64);
    let mut v113: u64 = v110 | v108;
    let mut v114: u64 = v113 | v112;
    let mut v115: u64 = v114 | v107;
    *v56 = v115;
    *v55 = 2245 as u64;
    let mut v118: u64 = v72.wrapping_sub(p1);
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2e64e8(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v0
        .wrapping_add(4294967294 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v11
        .wrapping_add(18446744073709545440 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(1828127889 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v38);
    let mut v40: u64 = v22
        .wrapping_add(2088189336 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v11
        .wrapping_add(18446744073709547096 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v28
        .wrapping_add(848962988 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v11
        .wrapping_add(18446744073709546264 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v26
        .wrapping_add(1463699558 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v11
        .wrapping_add(18446744073709541320 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v11
        .wrapping_add(18446744073709545464 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53 & (3183466104 as u64);
    prefix_write_sized::<8>(ctx, v52, v54);
    let mut v56: u64 = v18
        .wrapping_add(2145162154 as u64);
    let mut v57: u64 = v56 & (4294967295 as u64);
    let mut v58: u64 = v11
        .wrapping_add(18446744073709541408 as u64);
    prefix_write_sized::<8>(ctx, v58, v57);
    let mut v60: u64 = v24
        .wrapping_add(38188979 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    let mut v62: u64 = v11
        .wrapping_add(18446744073709541424 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v20
        .wrapping_add(1711484899 as u64);
    let mut v65: u64 = v64 & (4294967295 as u64);
    let mut v66: u64 = v11
        .wrapping_add(18446744073709541168 as u64);
    prefix_write_sized::<8>(ctx, v66, v65);
    let mut v68: u64 = v11
        .wrapping_add(18446744073709545448 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(1508307082 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v71);
    let mut v73: u64 = v11
        .wrapping_add(18446744073709550944 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 & (3656255778 as u64);
    prefix_write_sized::<4>(ctx, v73, v75);
    let mut v77: u64 = v11
        .wrapping_add(18446744073709551040 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v78 & (4176378672 as u64);
    prefix_write_sized::<4>(ctx, v77, v79);
    let mut v81: u64 = v11
        .wrapping_add(18446744073709551176 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 & (1697925976 as u64);
    prefix_write_sized::<4>(ctx, v81, v83);
    let mut v85: u64 = v11
        .wrapping_add(18446744073709551168 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 & (2927399116 as u64);
    prefix_write_sized::<4>(ctx, v85, v87);
    let mut v89: u64 = v11
        .wrapping_add(18446744073709551192 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v90 & (4294967295 as u64);
    let mut v92: u64 = v91 ^ (1591733052 as u64);
    prefix_write_sized::<8>(ctx, v89, v92);
    let mut v94: u64 = v11
        .wrapping_add(18446744073709550576 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (4290324308 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v11
        .wrapping_add(18446744073709551232 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 & (76377958 as u64);
    prefix_write_sized::<4>(ctx, v98, v100);
    let mut v102: u64 = v11
        .wrapping_add(18446744073709551200 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 & (3422969798 as u64);
    prefix_write_sized::<4>(ctx, v102, v104);
    let mut v106: u64 = v11
        .wrapping_add(18446744073709551224 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, v106);
    let mut v108: u64 = v107 & (3016614164 as u64);
    prefix_write_sized::<4>(ctx, v106, v108);
    let mut v110: u64 = v0 << 32 as u64;
    let mut v111: u64 = (v110 as i64 >> 30 as u64)
        as u64;
    let mut v112: u64 = v16.wrapping_add(v111);
    let mut v113: u64 = prefix_read_sized::<4>(ctx, v112);
    let mut v114: u64 = v113 << 32 as u64;
    let mut v115: u64 = (v114 as i64 >> 32 as u64)
        as u64;
    let mut v116: u64 = p1
        .wrapping_add(3040488 as u64);
    let mut v117: u64 = v115.wrapping_add(v116);
    let mut v118: u8 = ((v117 < v116) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v119: u64 = (18446744073706511127 as u64)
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
        .wrapping_add(18446744073709551472 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v117.wrapping_sub(p1);
    *p0 = v115;
    *v1 = v2;
    *v3 = v117;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = 859830534 as u64;
    *v15 = v132;
    *v17 = v57;
    *v19 = v65;
    *v21 = v41;
    *v23 = v61;
    *v25 = v49;
    *v27 = v45;
    let mut v150: u8 = v130 << 2 as u64;
    let mut v151: u8 = v150 & 4u8;
    let mut v152: u8 = v118;
    let mut v153: u8 = v151 | v152;
    let mut v154: u8 = v153 ^ 4u8;
    let mut v155: u64 = v154 as u64;
    let mut v156: u64 = (if v123 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v157: u64 = v117 >> 56 as u64;
    let mut v158: u64 = v157 & (128 as u64);
    let mut v159: u64 = v122 >> 52 as u64;
    let mut v160: u64 = v159 & (2048 as u64);
    let mut v161: u64 = v158 | v156;
    let mut v162: u64 = v161 | v160;
    let mut v163: u64 = v162 | v155;
    *v29 = v163;
    *v30 = 2245 as u64;
    return v133;
}
pub(crate) unsafe fn temari_spc_key_setup_2e6610(ctx: *mut super::prefix_context, 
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
    let mut v8: u32 = v5 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(3051937542u32);
    let mut v11: u64 = v10 as u64;
    let mut v12: u64 = v11
        .wrapping_mul(2859588109 as u64);
    let mut v13: u64 = v12 >> 44 as u64;
    let mut v14: u32 = v13 as u32;
    let mut v15: u32 = v14.wrapping_mul(4294961144u32);
    let mut v16: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u32 = v15.wrapping_add(v10);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v17.wrapping_add(v19);
    let mut v21: u64 = prefix_read_sized::<1>(ctx, v20);
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22 & 255u32;
    let mut v24: u32 = v23 ^ 3212825673u32;
    let mut v25: u32 = v22 << 1 as u64;
    let mut v26: u32 = v25 & 246u32;
    let mut v27: u32 = v26 ^ 100u32;
    let mut v28: u32 = v27.wrapping_add(v24);
    let mut v29: u32 = v28.wrapping_mul(6419u32);
    let mut v30: u32 = v29.wrapping_add(1309582085u32);
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v31
        .wrapping_mul(125400505 as u64);
    let mut v33: u64 = v32 >> 40 as u64;
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34.wrapping_mul(4294958528u32);
    let mut v36: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u32 = v35.wrapping_add(v30);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v41 << 2 as u64;
    let mut v43: u64 = v42.wrapping_add(v37);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v7
        .wrapping_add(4112 as u64);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v46 & (255 as u64);
    let mut v48: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u32 = v44 as u32;
    let mut v51: u32 = v50 & 255u32;
    let mut v52: u32 = (v50 as u64 >> 8 as u64)
        as u32;
    let mut v53: u32 = v52 & 255u32;
    let mut v54: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v55
        .wrapping_add(3892 as u64);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(1146 as u64);
    let mut v61: u64 = prefix_read_sized::<1>(ctx, v60);
    let mut v62: u64 = v55
        .wrapping_add(1343 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u32 = v51 ^ 129u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 110u32;
    let mut v70: u32 = v67.wrapping_add(1711219767u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v71 ^ 554593283u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 2281741434u32;
    let mut v75: u32 = v72.wrapping_add(1174687293u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u32 = v76 ^ 49612476u32;
    let mut v78: u32 = v77.wrapping_mul(5621u32);
    let mut v79: u32 = v53 ^ 141u32;
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v77.wrapping_mul(11242u32);
    let mut v82: u32 = v80 & 470u32;
    let mut v83: u32 = v79.wrapping_add(117612267u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u32 = v78 ^ 1856417789u32;
    let mut v86: u32 = v84 ^ 50495673u32;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 15304u32;
    let mut v89: u32 = v81 & 1565351930u32;
    let mut v90: u32 = v86.wrapping_add(854736356u32);
    let mut v91: u32 = v90.wrapping_sub(v88);
    let mut v92: u32 = v91 ^ 921838564u32;
    let mut v93: u32 = v85.wrapping_add(2470577965u32);
    let mut v94: u32 = v93.wrapping_add(v89);
    let mut v95: u32 = v92.wrapping_mul(5621u32);
    let mut v96: u32 = (v50 as u64 >> 16 as u64)
        as u32;
    let mut v97: u32 = v96 & 255u32;
    let mut v98: u32 = v97 ^ 210u32;
    let mut v99: u32 = v92.wrapping_mul(11242u32);
    let mut v100: u32 = v98 << 1 as u64;
    let mut v101: u32 = v100 & 184u32;
    let mut v102: u32 = v95 ^ 4019912659u32;
    let mut v103: u32 = v98.wrapping_add(1006834012u32);
    let mut v104: u32 = v103.wrapping_sub(v101);
    let mut v105: u32 = v104 ^ 1544770400u32;
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v99 & 1597374374u32;
    let mut v108: u32 = v106 & 1075876816u32;
    let mut v109: u32 = v105.wrapping_add(848579048u32);
    let mut v110: u32 = v109.wrapping_sub(v108);
    let mut v111: u32 = v102.wrapping_add(307083095u32);
    let mut v112: u32 = v111.wrapping_add(v107);
    let mut v113: u32 = v110 ^ 1384385513u32;
    let mut v114: u32 = v113.wrapping_mul(5621u32);
    let mut v115: u32 = v113.wrapping_mul(11242u32);
    let mut v116: u32 = v114 ^ 2943350271u32;
    let mut v117: u32 = (v50 as u64 >> 24 as u64)
        as u32;
    let mut v118: u32 = v117 ^ 77u32;
    let mut v119: u32 = v118.wrapping_mul(5621u32);
    let mut v120: u32 = v119 ^ 3053035453u32;
    let mut v121: u32 = v115 & 1591733246u32;
    let mut v122: u32 = v118.wrapping_mul(11242u32);
    let mut v123: u32 = v122 & 3358586u32;
    let mut v124: u32 = v123.wrapping_add(1273960301u32);
    let mut v125: u32 = v124.wrapping_add(v120);
    let mut v126: u64 = v125 as u64;
    let mut v127: u64 = v126
        .wrapping_mul(2859588109 as u64);
    let mut v128: u64 = v127 >> 44 as u64;
    let mut v129: u32 = v128 as u32;
    let mut v130: u32 = v129.wrapping_mul(4294961144u32);
    let mut v131: u32 = v130.wrapping_add(v125);
    let mut v132: u64 = v131 as u64;
    let mut v133: u64 = v7
        .wrapping_add(4878 as u64);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u32 = v121.wrapping_add(1383645483u32);
    let mut v136: u32 = v135.wrapping_add(v116);
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = v137
        .wrapping_mul(2859588109 as u64);
    let mut v139: u64 = v138 >> 44 as u64;
    let mut v140: u64 = v17.wrapping_add(v132);
    let mut v141: u64 = prefix_read_sized::<1>(ctx, v140);
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142 & 255u32;
    let mut v144: u32 = v139 as u32;
    let mut v145: u32 = v144.wrapping_mul(4294961144u32);
    let mut v146: u32 = v145.wrapping_add(v136);
    let mut v147: u64 = v146 as u64;
    let mut v148: u32 = v143 ^ 50u32;
    let mut v149: u32 = v148 << 1 as u64;
    let mut v150: u32 = v149 & 364u32;
    let mut v151: u32 = v148.wrapping_sub(v150);
    let mut v152: u64 = v112 as u64;
    let mut v153: u64 = v152
        .wrapping_mul(2859588109 as u64);
    let mut v154: u64 = v153 >> 44 as u64;
    let mut v155: u32 = v154 as u32;
    let mut v156: u32 = v155.wrapping_mul(6152u32);
    let mut v157: u64 = v17.wrapping_add(v147);
    let mut v158: u64 = prefix_read_sized::<1>(ctx, v157);
    let mut v159: u32 = v158 as u32;
    let mut v160: u32 = v159 & 255u32;
    let mut v161: u32 = v160 ^ 50u32;
    let mut v162: u32 = v112.wrapping_sub(v156);
    let mut v163: u64 = v162 as u64;
    let mut v164: u32 = v161 << 1 as u64;
    let mut v165: u32 = v164 & 380u32;
    let mut v166: u32 = v161.wrapping_sub(v165);
    let mut v167: u32 = v151 << 16 as u64;
    let mut v168: u32 = v166 << 8 as u64;
    let mut v169: u32 = v167.wrapping_add(364249088u32);
    let mut v170: u32 = v169 ^ 364249088u32;
    let mut v171: u32 = v170 << 1 as u64;
    let mut v172: u32 = v171 & 2106589184u32;
    let mut v173: u32 = v168.wrapping_add(1145617920u32);
    let mut v174: u32 = v170.wrapping_add(2127043530u32);
    let mut v175: u32 = v174.wrapping_sub(v172);
    let mut v176: u32 = v173 ^ 1145617920u32;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 1722314240u32;
    let mut v179: u32 = v176.wrapping_add(861157355u32);
    let mut v180: u32 = v179.wrapping_sub(v178);
    let mut v181: u64 = v94 as u64;
    let mut v182: u64 = v181
        .wrapping_mul(2859588109 as u64);
    let mut v183: u64 = v182 >> 44 as u64;
    let mut v184: u32 = v183 as u32;
    let mut v185: u32 = v184.wrapping_mul(4294961144u32);
    let mut v186: u64 = v17.wrapping_add(v163);
    let mut v187: u64 = prefix_read_sized::<1>(ctx, v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = v188 & 255u32;
    let mut v190: u32 = v175 ^ 2127043530u32;
    let mut v191: u32 = v180 ^ 861157355u32;
    let mut v192: u32 = v185.wrapping_add(v94);
    let mut v193: u64 = v192 as u64;
    let mut v194: u32 = v191 | v190;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 1584328246u32;
    let mut v197: u32 = v194.wrapping_add(792164123u32);
    let mut v198: u32 = v197.wrapping_sub(v196);
    let mut v199: u32 = v189 ^ 50u32;
    let mut v200: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v200);
    let mut v202: u64 = v201
        .wrapping_add(3050 as u64);
    let mut v203: u64 = prefix_read_sized::<1>(ctx, v202);
    let mut v204: u32 = v199 << 1 as u64;
    let mut v205: u32 = v204 & 178u32;
    let mut v206: u32 = v199.wrapping_add(470472537u32);
    let mut v207: u32 = v206.wrapping_sub(v205);
    let mut v208: u64 = v17
        .wrapping_add(5864 as u64);
    let mut v209: u64 = prefix_read_sized::<1>(ctx, v208);
    let mut v210: u32 = v198 ^ 792164123u32;
    let mut v211: u32 = v207 ^ 470472537u32;
    let mut v212: u32 = v210 | v211;
    let mut v213: u64 = v17.wrapping_add(v193);
    let mut v214: u64 = prefix_read_sized::<1>(ctx, v213);
    let mut v215: u32 = v214 as u32;
    let mut v216: u32 = v215 & 255u32;
    let mut v217: u32 = v212 << 1 as u64;
    let mut v218: u32 = v217 & 11313338u32;
    let mut v219: u32 = v212.wrapping_sub(v218);
    let mut v220: u32 = v219 << 8 as u64;
    let mut v221: u32 = v220.wrapping_add(3595590912u32);
    let mut v222: u32 = v221 ^ 3595590912u32;
    let mut v223: u32 = v222 << 1 as u64;
    let mut v224: u32 = v223 & 3409353728u32;
    let mut v225: u32 = v222.wrapping_add(1704677044u32);
    let mut v226: u32 = v225.wrapping_sub(v224);
    let mut v227: u32 = v216 ^ 50u32;
    let mut v228: u32 = v216 << 1 as u64;
    let mut v229: u32 = v228 & 18u32;
    let mut v230: u32 = v227.wrapping_add(1246467593u32);
    let mut v231: u32 = v230.wrapping_sub(v229);
    let mut v232: u32 = v226 ^ 1704677044u32;
    let mut v233: u32 = v231 ^ 1246467593u32;
    let mut v234: u32 = v8.wrapping_mul(6419u32);
    let mut v235: u32 = v234.wrapping_add(4111960908u32);
    let mut v236: u32 = v232 | v233;
    let mut v237: u64 = v235 as u64;
    let mut v238: u64 = v237
        .wrapping_mul(125400505 as u64);
    let mut v239: u64 = v238 >> 40 as u64;
    let mut v240: u32 = v239 as u32;
    let mut v241: u32 = v240.wrapping_mul(4294958528u32);
    let mut v242: u32 = v241.wrapping_add(v235);
    let mut v243: u64 = v242 as u64;
    let mut v244: u32 = v236 << 1 as u64;
    let mut v245: u32 = v244 & 2615131752u32;
    let mut v246: u32 = v236.wrapping_add(1307565876u32);
    let mut v247: u32 = v246.wrapping_sub(v245);
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = v7
        .wrapping_add(706 as u64);
    let mut v250: u64 = prefix_read_sized::<1>(ctx, v249);
    let mut v251: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v252: u64 = v243 << 2 as u64;
    let mut v253: u64 = v251.wrapping_add(v252);
    prefix_write_sized::<4>(ctx, v253, v248);
    let mut v255: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v256: u64 = prefix_read_sized::<8>(ctx, v255);
    let mut v257: u64 = v5 & (4294967295 as u64);
    let mut v258: u8 = ((v257 == (859830789 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v259: u64 = v5.wrapping_add(1 as u64);
    let mut v260: u64 = v259 & (4294967295 as u64);
    let mut v261: u64 = v250 & (255 as u64);
    let mut v262: u64 = v209 & (255 as u64);
    let mut v263: u64 = v203 & (255 as u64);
    let mut v264: u64 = v156 as u64;
    let mut v265: u64 = v134 & (255 as u64);
    let mut v266: u64 = v61 & (255 as u64);
    let mut v267: u64 = v57 & (255 as u64);
    let mut v268: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v269: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v270: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v271: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v272: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v277: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v278: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v279: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v280: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v281: u64 = (if v258 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v282: u64 = v256.wrapping_add(v281);
    let mut v283: u64 = v282 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v255, v283);
    let mut v285: u64 = v258 as u64;
    let mut v286: u64 = v256.wrapping_add(v285);
    let mut v287: u64 = v286 << 32 as u64;
    let mut v288: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v289: u64 = (v287 as i64 >> 30 as u64)
        as u64;
    let mut v290: u64 = v288.wrapping_add(v289);
    let mut v291: u64 = prefix_read_sized::<4>(ctx, v290);
    let mut v292: u64 = v291 << 32 as u64;
    let mut v293: u64 = (v292 as i64 >> 32 as u64)
        as u64;
    let mut v294: u64 = p1
        .wrapping_add(3040784 as u64);
    let mut v295: u64 = v293.wrapping_add(v294);
    let mut v296: u8 = ((v295 < v293) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v297: u64 = (18446744073706510831 as u64)
        .wrapping_sub(p1);
    let mut v298: u64 = v297 ^ v293;
    let mut v299: u64 = v295 ^ v293;
    let mut v300: u64 = v299 & v298;
    let mut v301: u8 = ((v295 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v302: u8 = v295 as u8;
    let mut v303: u8 = (v302 as u64 >> 4 as u64)
        as u8;
    let mut v304: u8 = v303 ^ v302;
    let mut v305: u8 = (v304 as u64 >> 2 as u64)
        as u8;
    let mut v306: u8 = v305 ^ v304;
    let mut v307: u8 = (v306 as u64 >> 1 as u64)
        as u8;
    let mut v308: u8 = v307 ^ v306;
    *p0 = v295;
    *v280 = v264;
    *v279 = v294;
    *v278 = v283;
    *v277 = v17;
    *v276 = v201;
    *v0 = v1;
    *v2 = v3;
    *v4 = v260;
    *v6 = v7;
    *v275 = v267;
    *v274 = v266;
    *v273 = v261;
    *v272 = v262;
    *v271 = v265;
    *v270 = v263;
    let mut v325: u8 = v308 << 2 as u64;
    let mut v326: u8 = v325 & 4u8;
    let mut v327: u8 = v296;
    let mut v328: u8 = v326 | v327;
    let mut v329: u8 = v328 ^ 4u8;
    let mut v330: u64 = v329 as u64;
    let mut v331: u64 = (if v301 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v332: u64 = v295 >> 56 as u64;
    let mut v333: u64 = v332 & (128 as u64);
    let mut v334: u64 = v300 >> 52 as u64;
    let mut v335: u64 = v334 & (2048 as u64);
    let mut v336: u64 = v333 | v331;
    let mut v337: u64 = v336 | v335;
    let mut v338: u64 = v337 | v330;
    *v269 = v338;
    *v268 = 2245 as u64;
    let mut v341: u64 = v295.wrapping_sub(p1);
    return v341;
}
pub(crate) unsafe fn temari_spc_key_setup_2e69dd(ctx: *mut super::prefix_context, 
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
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v7
        .wrapping_add(18446744073709534504 as u64);
    prefix_write_sized::<8>(ctx, v26, v4);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709545440 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709550944 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709547096 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = v7
        .wrapping_add(18446744073709546264 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = v7
        .wrapping_add(18446744073709541320 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709545464 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v59.wrapping_add(v57);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = v7
        .wrapping_add(18446744073709541408 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v68);
    let mut v70: u64 = v7
        .wrapping_add(18446744073709541424 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v70, v75);
    let mut v77: u64 = v7
        .wrapping_add(18446744073709541168 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v78.wrapping_sub(v80);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v77, v82);
    let mut v84: u64 = v7
        .wrapping_add(18446744073709545448 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v85.wrapping_sub(v87);
    let mut v89: u64 = v88 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v84, v89);
    let mut v91: u32 = v13 as u32;
    let mut v92: u32 = v91 ^ 50u32;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 234u32;
    let mut v95: u32 = v92.wrapping_sub(v94);
    let mut v96: u32 = v95 << 8 as u64;
    let mut v97: u32 = v15 as u32;
    let mut v98: u32 = v97 ^ 50u32;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 174u32;
    let mut v101: u32 = v98.wrapping_sub(v100);
    let mut v102: u32 = v101 << 16 as u64;
    let mut v103: u64 = v19 & (4294967295 as u64);
    let mut v104: u64 = v103 ^ (50 as u64);
    let mut v105: u64 = v104 << 1 as u64;
    let mut v106: u64 = v105 & (54 as u64);
    let mut v107: u64 = v104.wrapping_sub(v106);
    let mut v108: u32 = v107 as u32;
    let mut v109: u32 = v108.wrapping_add(1327138075u32);
    let mut v110: u32 = v102.wrapping_add(928448512u32);
    let mut v111: u32 = v110 ^ 928448512u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 408944640u32;
    let mut v114: u32 = v111.wrapping_add(204524066u32);
    let mut v115: u32 = v114.wrapping_sub(v113);
    let mut v116: u32 = v96.wrapping_add(3715855616u32);
    let mut v117: u32 = v116 ^ 3715855616u32;
    let mut v118: u32 = v117 << 1 as u64;
    let mut v119: u32 = v118 & 2451162112u32;
    let mut v120: u32 = v117.wrapping_add(1225581173u32);
    let mut v121: u32 = v120.wrapping_sub(v119);
    let mut v122: u32 = v115 ^ 204524066u32;
    let mut v123: u32 = v121 ^ 1225581173u32;
    let mut v124: u32 = v122 | v123;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 2010240172u32;
    let mut v127: u32 = v124.wrapping_add(1005120086u32);
    let mut v128: u32 = v127.wrapping_sub(v126);
    let mut v129: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v130: u64 = prefix_read_sized::<8>(ctx, v129);
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = v131 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 4294967286u32;
    let mut v135: u32 = v132.wrapping_add(25384187u32);
    let mut v136: u32 = v135.wrapping_sub(v134);
    let mut v137: u32 = v128 ^ 1005120086u32;
    let mut v138: u32 = v136 ^ 25384187u32;
    let mut v139: u32 = v138 | v137;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 14570688u32;
    let mut v142: u32 = v139.wrapping_sub(v141);
    let mut v143: u32 = v142 << 8 as u64;
    let mut v144: u32 = v143.wrapping_add(1865048064u32);
    let mut v145: u32 = v144 ^ 1865048064u32;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 1134892544u32;
    let mut v148: u32 = v145.wrapping_add(567446347u32);
    let mut v149: u32 = v148.wrapping_sub(v147);
    let mut v150: u32 = v149 ^ 567446347u32;
    let mut v151: u32 = v109 ^ 1327138075u32;
    let mut v152: u32 = v150 | v151;
    let mut v153: u64 = v152 as u64;
    let mut v154: u64 = v7
        .wrapping_add(18446744073709549416 as u64);
    prefix_write_sized::<8>(ctx, v154, v153);
    let mut v156: u32 = v21 as u32;
    let mut v157: u32 = v156 ^ 50u32;
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 210u32;
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u32 = v160 << 8 as u64;
    let mut v162: u32 = v23 as u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 65438u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u32 = v166 << 16 as u64;
    let mut v168: u32 = v167.wrapping_add(2832138240u32);
    let mut v169: u32 = v168 ^ 2832138240u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 3190554624u32;
    let mut v172: u32 = v169.wrapping_add(1595319482u32);
    let mut v173: u32 = v172.wrapping_sub(v171);
    let mut v174: u32 = v161.wrapping_add(1602447616u32);
    let mut v175: u32 = v174 ^ 1602447616u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 5236736u32;
    let mut v178: u32 = v175.wrapping_add(2618576u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v173 ^ 1595319482u32;
    let mut v181: u32 = v179 ^ 2618576u32;
    let mut v182: u32 = v180 | v181;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 1524275474u32;
    let mut v185: u32 = v182.wrapping_add(762137737u32);
    let mut v186: u32 = v185.wrapping_sub(v184);
    let mut v187: u32 = v17 as u32;
    let mut v188: u32 = v187 ^ 50u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 68u32;
    let mut v191: u32 = v188.wrapping_add(1434658u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u32 = v186 ^ 762137737u32;
    let mut v194: u32 = v192 ^ 1434658u32;
    let mut v195: u32 = v193 | v194;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 11393132u32;
    let mut v198: u32 = v195.wrapping_sub(v197);
    let mut v199: u32 = v198 << 8 as u64;
    let mut v200: u32 = v199.wrapping_add(1458320896u32);
    let mut v201: u32 = v200 ^ 1458320896u32;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 757949952u32;
    let mut v204: u32 = v201.wrapping_add(378975096u32);
    let mut v205: u32 = v204.wrapping_sub(v203);
    let mut v206: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u64 = v207 & (4294967295 as u64);
    let mut v209: u64 = v208 ^ (50 as u64);
    let mut v210: u64 = v209 << 1 as u64;
    let mut v211: u64 = v210 & (4294967198 as u64);
    let mut v212: u64 = v209.wrapping_sub(v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213.wrapping_add(422901967u32);
    let mut v215: u32 = v205 ^ 378975096u32;
    let mut v216: u32 = v214 ^ 422901967u32;
    let mut v217: u32 = v216 | v215;
    let mut v218: u64 = v217 as u64;
    let mut v219: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    let mut v220: u64 = prefix_read_sized::<8>(ctx, v219);
    let mut v221: u64 = v220
        .wrapping_add(2079 as u64);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v221);
    let mut v223: u64 = v222 & (255 as u64);
    let mut v224: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v225: u64 = prefix_read_sized::<8>(ctx, v224);
    let mut v226: u64 = v225
        .wrapping_add(4514 as u64);
    let mut v227: u64 = prefix_read_sized::<1>(ctx, v226);
    let mut v228: u32 = v227 as u32;
    let mut v229: u32 = v228 & 255u32;
    let mut v230: u64 = v225
        .wrapping_add(1343 as u64);
    let mut v231: u64 = prefix_read_sized::<1>(ctx, v230);
    let mut v232: u32 = v231 as u32;
    let mut v233: u32 = v232 & 255u32;
    let mut v234: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v235: u64 = prefix_read_sized::<8>(ctx, v234);
    let mut v236: u64 = v235
        .wrapping_add(3050 as u64);
    let mut v237: u64 = prefix_read_sized::<1>(ctx, v236);
    let mut v238: u32 = v237 as u32;
    let mut v239: u32 = v238 & 255u32;
    let mut v240: u32 = v239 ^ 50u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 430u32;
    let mut v243: u32 = v240.wrapping_sub(v242);
    let mut v244: u32 = v243 << 16 as u64;
    let mut v245: u32 = v233 ^ 50u32;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 166u32;
    let mut v248: u32 = v245.wrapping_sub(v247);
    let mut v249: u32 = v248 << 8 as u64;
    let mut v250: u32 = v244.wrapping_add(3839295488u32);
    let mut v251: u32 = v250 ^ 3839295488u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 1329594368u32;
    let mut v254: u32 = v251.wrapping_add(664819615u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u32 = v249.wrapping_add(1287934720u32);
    let mut v257: u32 = v256 ^ 1287934720u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 1509542912u32;
    let mut v260: u32 = v257.wrapping_add(1828513529u32);
    let mut v261: u32 = v260.wrapping_sub(v259);
    let mut v262: u32 = v255 ^ 664819615u32;
    let mut v263: u32 = v261 ^ 1828513529u32;
    let mut v264: u32 = v262 | v263;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 1342790158u32;
    let mut v267: u32 = v264.wrapping_add(671395079u32);
    let mut v268: u32 = v267.wrapping_sub(v266);
    let mut v269: u32 = v229 ^ 50u32;
    let mut v270: u32 = v229 << 1 as u64;
    let mut v271: u32 = v270 & 408u32;
    let mut v272: u32 = v269.wrapping_add(1824925644u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u32 = v268 ^ 671395079u32;
    let mut v275: u32 = v273 ^ 1824925644u32;
    let mut v276: u32 = v274 | v275;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 10426816u32;
    let mut v279: u32 = v276.wrapping_sub(v278);
    let mut v280: u32 = v279 << 8 as u64;
    let mut v281: u32 = v280.wrapping_add(3482116096u32);
    let mut v282: u32 = v281 ^ 3482116096u32;
    let mut v283: u32 = v282 << 1 as u64;
    let mut v284: u32 = v283 & 3792839168u32;
    let mut v285: u32 = v282.wrapping_add(1896419715u32);
    let mut v286: u32 = v285.wrapping_sub(v284);
    let mut v287: u64 = v223 ^ (50 as u64);
    let mut v288: u64 = v287 << 1 as u64;
    let mut v289: u64 = v288 & (488 as u64);
    let mut v290: u64 = v287.wrapping_sub(v289);
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = v291.wrapping_add(482407924u32);
    let mut v293: u32 = v286 ^ 1896419715u32;
    let mut v294: u32 = v292 ^ 482407924u32;
    let mut v295: u32 = v293 | v294;
    let mut v296: u64 = v295 as u64;
    let mut v297: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v298: u64 = prefix_read_sized::<8>(ctx, v297);
    let mut v299: u64 = v298
        .wrapping_add(1032 as u64);
    let mut v300: u64 = prefix_read_sized::<1>(ctx, v299);
    let mut v301: u32 = v300 as u32;
    let mut v302: u32 = v301 & 255u32;
    let mut v303: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v304: u64 = prefix_read_sized::<8>(ctx, v303);
    let mut v305: u64 = v304
        .wrapping_add(1859 as u64);
    let mut v306: u64 = prefix_read_sized::<1>(ctx, v305);
    let mut v307: u32 = v306 as u32;
    let mut v308: u32 = v307 & 255u32;
    let mut v309: u32 = v308 ^ 50u32;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 112u32;
    let mut v312: u32 = v309.wrapping_sub(v311);
    let mut v313: u32 = v312 << 8 as u64;
    let mut v314: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v315: u64 = prefix_read_sized::<8>(ctx, v314);
    let mut v316: u64 = v315
        .wrapping_add(2974 as u64);
    let mut v317: u64 = prefix_read_sized::<1>(ctx, v316);
    let mut v318: u32 = v317 as u32;
    let mut v319: u32 = v318 & 255u32;
    let mut v320: u32 = v319 ^ 50u32;
    let mut v321: u32 = v319 << 1 as u64;
    let mut v322: u32 = v321 & 266u32;
    let mut v323: u32 = v320.wrapping_sub(v322);
    let mut v324: u32 = v323 << 16 as u64;
    let mut v325: u32 = v324.wrapping_add(4152688640u32);
    let mut v326: u32 = v325 ^ 4152688640u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 1125122048u32;
    let mut v329: u32 = v326.wrapping_add(562576753u32);
    let mut v330: u32 = v329.wrapping_sub(v328);
    let mut v331: u32 = v313.wrapping_add(3939383296u32);
    let mut v332: u32 = v331 ^ 3939383296u32;
    let mut v333: u32 = v332 << 1 as u64;
    let mut v334: u32 = v333 & 946541056u32;
    let mut v335: u32 = v332.wrapping_add(1547012578u32);
    let mut v336: u32 = v335.wrapping_sub(v334);
    let mut v337: u32 = v330 ^ 562576753u32;
    let mut v338: u32 = v336 ^ 1547012578u32;
    let mut v339: u32 = v337 | v338;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 1974739162u32;
    let mut v342: u32 = v339.wrapping_add(2061111405u32);
    let mut v343: u32 = v342.wrapping_sub(v341);
    let mut v344: u32 = v302 ^ 50u32;
    let mut v345: u32 = v344 << 1 as u64;
    let mut v346: u32 = v345 & 134u32;
    let mut v347: u32 = v344.wrapping_add(441368899u32);
    let mut v348: u32 = v347.wrapping_sub(v346);
    let mut v349: u32 = v343 ^ 2061111405u32;
    let mut v350: u32 = v348 ^ 441368899u32;
    let mut v351: u32 = v349 | v350;
    let mut v352: u32 = v351 << 1 as u64;
    let mut v353: u32 = v352 & 3954090u32;
    let mut v354: u32 = v351.wrapping_sub(v353);
    let mut v355: u32 = v354 << 8 as u64;
    let mut v356: u32 = v355.wrapping_add(2653607168u32);
    let mut v357: u32 = v356 ^ 2653607168u32;
    let mut v358: u32 = v357 << 1 as u64;
    let mut v359: u32 = v358 & 3300790784u32;
    let mut v360: u32 = v357.wrapping_add(1650395595u32);
    let mut v361: u32 = v360.wrapping_sub(v359);
    let mut v362: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v363: u64 = prefix_read_sized::<8>(ctx, v362);
    let mut v364: u64 = v363
        .wrapping_add(926 as u64);
    let mut v365: u64 = prefix_read_sized::<1>(ctx, v364);
    let mut v366: u32 = v365 as u32;
    let mut v367: u32 = v366 & 255u32;
    let mut v368: u64 = v225
        .wrapping_add(683 as u64);
    let mut v369: u64 = prefix_read_sized::<1>(ctx, v368);
    let mut v370: u32 = v369 as u32;
    let mut v371: u32 = v370 & 255u32;
    let mut v372: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v373: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v374: u64 = v373
        .wrapping_add(2147 as u64);
    let mut v375: u64 = prefix_read_sized::<1>(ctx, v374);
    let mut v376: u32 = v375 as u32;
    let mut v377: u32 = v376 & 255u32;
    let mut v378: u32 = v371 ^ 50u32;
    let mut v379: u32 = v378 << 1 as u64;
    let mut v380: u32 = v379 & 462u32;
    let mut v381: u32 = v378.wrapping_sub(v380);
    let mut v382: u32 = v381 << 8 as u64;
    let mut v383: u32 = v367 ^ 50u32;
    let mut v384: u32 = v383 << 1 as u64;
    let mut v385: u32 = v384 & 230u32;
    let mut v386: u32 = v383.wrapping_add(778243187u32);
    let mut v387: u32 = v386.wrapping_sub(v385);
    let mut v388: u32 = v361 ^ 1650395595u32;
    let mut v389: u32 = v387 ^ 778243187u32;
    let mut v390: u32 = v388 | v389;
    let mut v391: u64 = v390 as u64;
    let mut v392: u64 = v304
        .wrapping_add(3763 as u64);
    let mut v393: u64 = prefix_read_sized::<1>(ctx, v392);
    let mut v394: u32 = v393 as u32;
    let mut v395: u32 = v394 & 255u32;
    let mut v396: u32 = v395 ^ 50u32;
    let mut v397: u32 = v396 << 1 as u64;
    let mut v398: u32 = v397 & 322u32;
    let mut v399: u32 = v396.wrapping_sub(v398);
    let mut v400: u32 = v399 << 16 as u64;
    let mut v401: u32 = v400.wrapping_add(698417152u32);
    let mut v402: u32 = v401 ^ 698417152u32;
    let mut v403: u32 = v401 & 1179648u32;
    let mut v404: u32 = v402 & 1543372800u32;
    let mut v405: u32 = v404 ^ v403;
    let mut v406: u32 = v402.wrapping_add(468462840u32);
    let mut v407: u32 = v405 << 1 as u64;
    let mut v408: u32 = v406.wrapping_sub(v407);
    let mut v409: u32 = v382.wrapping_add(2895701760u32);
    let mut v410: u32 = v409 ^ 2895701760u32;
    let mut v411: u32 = v410 << 1 as u64;
    let mut v412: u32 = v411 & 457893376u32;
    let mut v413: u32 = v410.wrapping_add(1302688555u32);
    let mut v414: u32 = v413.wrapping_sub(v412);
    let mut v415: u32 = v408 ^ 468462840u32;
    let mut v416: u32 = v414 ^ 1302688555u32;
    let mut v417: u32 = v415 | v416;
    let mut v418: u32 = v417 << 1 as u64;
    let mut v419: u32 = v418 & 451991156u32;
    let mut v420: u32 = v417.wrapping_add(1299737402u32);
    let mut v421: u32 = v420.wrapping_sub(v419);
    let mut v422: u32 = v377 ^ 50u32;
    let mut v423: u32 = v422 << 1 as u64;
    let mut v424: u32 = v423 & 278u32;
    let mut v425: u32 = v422.wrapping_add(1188606859u32);
    let mut v426: u32 = v425.wrapping_sub(v424);
    let mut v427: u32 = v421 ^ 1299737402u32;
    let mut v428: u32 = v426 ^ 1188606859u32;
    let mut v429: u32 = v427 | v428;
    let mut v430: u32 = v429 << 1 as u64;
    let mut v431: u32 = v430 & 10361636u32;
    let mut v432: u32 = v429.wrapping_sub(v431);
    let mut v433: u32 = v432 << 8 as u64;
    let mut v434: u32 = v433.wrapping_add(3473773056u32);
    let mut v435: u32 = v434 ^ 3473773056u32;
    let mut v436: u32 = v435 << 1 as u64;
    let mut v437: u32 = v436 & 2060265472u32;
    let mut v438: u32 = v435.wrapping_add(1030132785u32);
    let mut v439: u32 = v438.wrapping_sub(v437);
    let mut v440: u64 = v304
        .wrapping_add(5485 as u64);
    let mut v441: u64 = prefix_read_sized::<1>(ctx, v440);
    let mut v442: u32 = v441 as u32;
    let mut v443: u32 = v442 & 255u32;
    let mut v444: u32 = v443 ^ 50u32;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 = v445 & 462u32;
    let mut v447: u32 = v444.wrapping_sub(v446);
    let mut v448: u32 = v447.wrapping_add(1671593703u32);
    let mut v449: u32 = v439 ^ 1030132785u32;
    let mut v450: u32 = v448 ^ 1671593703u32;
    let mut v451: u32 = v449 | v450;
    let mut v452: u64 = v451 as u64;
    let mut v453: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v454: u64 = prefix_read_sized::<8>(ctx, v453);
    let mut v455: u64 = v454
        .wrapping_add(3012 as u64);
    let mut v456: u64 = prefix_read_sized::<1>(ctx, v455);
    let mut v457: u32 = v456 as u32;
    let mut v458: u32 = v457 & 255u32;
    let mut v459: u32 = v458 ^ 50u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 60u32;
    let mut v462: u32 = v459.wrapping_sub(v461);
    let mut v463: u32 = v462 << 8 as u64;
    let mut v464: u32 = v448 << 16 as u64;
    let mut v465: u32 = v464 ^ 2129068032u32;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 1241645056u32;
    let mut v468: u32 = v465.wrapping_add(620861864u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u32 = v463.wrapping_add(4214234624u32);
    let mut v471: u32 = v470 ^ 4214234624u32;
    let mut v472: u32 = v471 << 1 as u64;
    let mut v473: u32 = v472 & 1054188032u32;
    let mut v474: u32 = v471.wrapping_add(527094084u32);
    let mut v475: u32 = v474.wrapping_sub(v473);
    let mut v476: u32 = v469 ^ 620861864u32;
    let mut v477: u32 = v475 ^ 527094084u32;
    let mut v478: u32 = v477 | v476;
    let mut v479: u32 = v478 << 1 as u64;
    let mut v480: u32 = v479 & 1599672212u32;
    let mut v481: u32 = v478.wrapping_add(1873577930u32);
    let mut v482: u32 = v481.wrapping_sub(v480);
    let mut v483: u64 = v225
        .wrapping_add(4476 as u64);
    let mut v484: u64 = prefix_read_sized::<1>(ctx, v483);
    let mut v485: u32 = v484 as u32;
    let mut v486: u32 = v485 & 255u32;
    let mut v487: u32 = v486 ^ 50u32;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 476u32;
    let mut v490: u32 = v487.wrapping_add(904008430u32);
    let mut v491: u32 = v490.wrapping_sub(v489);
    let mut v492: u32 = v482 ^ 1873577930u32;
    let mut v493: u32 = v491 ^ 904008430u32;
    let mut v494: u32 = v492 | v493;
    let mut v495: u32 = v494 << 1 as u64;
    let mut v496: u32 = v495 & 9091302u32;
    let mut v497: u32 = v494.wrapping_sub(v496);
    let mut v498: u32 = v497 << 8 as u64;
    let mut v499: u64 = v304
        .wrapping_add(2716 as u64);
    let mut v500: u64 = prefix_read_sized::<1>(ctx, v499);
    let mut v501: u64 = v500 & (255 as u64);
    let mut v502: u32 = v498.wrapping_add(1163686656u32);
    let mut v503: u32 = v502 ^ 1163686656u32;
    let mut v504: u32 = v503 << 1 as u64;
    let mut v505: u32 = v504 & 1906412544u32;
    let mut v506: u32 = v503.wrapping_add(953206303u32);
    let mut v507: u32 = v506.wrapping_sub(v505);
    let mut v508: u64 = v501 ^ (50 as u64);
    let mut v509: u64 = v501 << 1 as u64;
    let mut v510: u64 = v509 & (8 as u64);
    let mut v511: u64 = v508.wrapping_sub(v510);
    let mut v512: u32 = v511 as u32;
    let mut v513: u32 = v512.wrapping_add(557649412u32);
    let mut v514: u32 = v507 ^ 953206303u32;
    let mut v515: u32 = v513 ^ 557649412u32;
    let mut v516: u32 = v514 | v515;
    let mut v517: u64 = v516 as u64;
    let mut v518: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v519: u64 = prefix_read_sized::<8>(ctx, v518);
    let mut v520: u64 = v519
        .wrapping_add(501 as u64);
    let mut v521: u64 = prefix_read_sized::<1>(ctx, v520);
    let mut v522: u32 = v521 as u32;
    let mut v523: u32 = v522 & 255u32;
    let mut v524: u64 = v304
        .wrapping_add(5500 as u64);
    let mut v525: u64 = prefix_read_sized::<1>(ctx, v524);
    let mut v526: u32 = v525 as u32;
    let mut v527: u32 = v526 & 255u32;
    let mut v528: u64 = v304
        .wrapping_add(812 as u64);
    let mut v529: u64 = prefix_read_sized::<1>(ctx, v528);
    let mut v530: u64 = v529 & (255 as u64);
    let mut v531: u64 = v530 ^ (50 as u64);
    let mut v532: u64 = v529 << 1 as u64;
    let mut v533: u64 = v532 & (152 as u64);
    let mut v534: u64 = v531.wrapping_sub(v533);
    let mut v535: u32 = v534 as u32;
    let mut v536: u32 = v535 << 16 as u64;
    let mut v537: u32 = v527 ^ 50u32;
    let mut v538: u32 = v537 << 1 as u64;
    let mut v539: u32 = v538 & 94u32;
    let mut v540: u32 = v537.wrapping_sub(v539);
    let mut v541: u32 = v540 << 8 as u64;
    let mut v542: u32 = v536.wrapping_add(1816920064u32);
    let mut v543: u32 = v542 ^ 1816920064u32;
    let mut v544: u32 = v543 << 1 as u64;
    let mut v545: u32 = v544 & 2142502912u32;
    let mut v546: u32 = v543.wrapping_add(1037716958u32);
    let mut v547: u32 = v546.wrapping_sub(v545);
    let mut v548: u32 = v541.wrapping_add(1151545088u32);
    let mut v549: u32 = v548 ^ 1151545088u32;
    let mut v550: u32 = v549 << 1 as u64;
    let mut v551: u32 = v550 & 1015096832u32;
    let mut v552: u32 = v549.wrapping_add(507548645u32);
    let mut v553: u32 = v552.wrapping_sub(v551);
    let mut v554: u32 = v547 ^ 1037716958u32;
    let mut v555: u32 = v553 ^ 507548645u32;
    let mut v556: u32 = v555 | v554;
    let mut v557: u32 = v556 << 1 as u64;
    let mut v558: u32 = v557 & 2022645626u32;
    let mut v559: u32 = v556.wrapping_add(1011322813u32);
    let mut v560: u32 = v559.wrapping_sub(v558);
    let mut v561: u32 = v523 ^ 50u32;
    let mut v562: u32 = v561 << 1 as u64;
    let mut v563: u32 = v562 & 328u32;
    let mut v564: u32 = v561.wrapping_add(1203263652u32);
    let mut v565: u32 = v564.wrapping_sub(v563);
    let mut v566: u32 = v560 ^ 1011322813u32;
    let mut v567: u32 = v565 ^ 1203263652u32;
    let mut v568: u32 = v566 | v567;
    let mut v569: u32 = v568 << 1 as u64;
    let mut v570: u32 = v569 & 1840244u32;
    let mut v571: u32 = v568.wrapping_sub(v570);
    let mut v572: u32 = v571 << 8 as u64;
    let mut v573: u32 = v572.wrapping_add(235551232u32);
    let mut v574: u32 = v573 ^ 235551232u32;
    let mut v575: u32 = v574 << 1 as u64;
    let mut v576: u32 = v575 & 3977857024u32;
    let mut v577: u32 = v574.wrapping_add(1988928565u32);
    let mut v578: u32 = v577.wrapping_sub(v576);
    let mut v579: u64 = v304
        .wrapping_add(4218 as u64);
    let mut v580: u64 = prefix_read_sized::<1>(ctx, v579);
    let mut v581: u64 = v580 & (255 as u64);
    let mut v582: u64 = v581 ^ (50 as u64);
    let mut v583: u64 = v582 << 1 as u64;
    let mut v584: u64 = v583 & (468 as u64);
    let mut v585: u64 = v582.wrapping_sub(v584);
    let mut v586: u32 = v585 as u32;
    let mut v587: u32 = v586.wrapping_add(772733162u32);
    let mut v588: u32 = v578 ^ 1988928565u32;
    let mut v589: u32 = v587 ^ 772733162u32;
    let mut v590: u32 = v588 | v589;
    let mut v591: u64 = v590 as u64;
    let mut v592: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v593: u64 = prefix_read_sized::<8>(ctx, v592);
    let mut v594: u64 = v593
        .wrapping_add(3452 as u64);
    let mut v595: u64 = prefix_read_sized::<1>(ctx, v594);
    let mut v596: u32 = v595 as u32;
    let mut v597: u32 = v596 & 255u32;
    let mut v598: u64 = v225
        .wrapping_add(2701 as u64);
    let mut v599: u64 = prefix_read_sized::<1>(ctx, v598);
    let mut v600: u32 = v599 as u32;
    let mut v601: u32 = v600 & 255u32;
    let mut v602: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v603: u64 = prefix_read_sized::<8>(ctx, v602);
    let mut v604: u64 = v603
        .wrapping_add(5265 as u64);
    let mut v605: u64 = prefix_read_sized::<1>(ctx, v604);
    let mut v606: u32 = v605 as u32;
    let mut v607: u32 = v606 & 255u32;
    let mut v608: u64 = v304
        .wrapping_add(8 as u64);
    let mut v609: u64 = prefix_read_sized::<1>(ctx, v608);
    let mut v610: u32 = v609 as u32;
    let mut v611: u32 = v610 & 255u32;
    let mut v612: u32 = v611 ^ 50u32;
    let mut v613: u32 = v612 << 1 as u64;
    let mut v614: u32 = v613 & 310u32;
    let mut v615: u32 = v612.wrapping_sub(v614);
    let mut v616: u32 = v615 << 16 as u64;
    let mut v617: u32 = v601 ^ 50u32;
    let mut v618: u32 = v617 << 1 as u64;
    let mut v619: u32 = v618 & 418u32;
    let mut v620: u32 = v617.wrapping_sub(v619);
    let mut v621: u32 = v620 << 8 as u64;
    let mut v622: u32 = v616.wrapping_add(3566927872u32);
    let mut v623: u32 = v622 ^ 3566927872u32;
    let mut v624: u32 = v623 << 1 as u64;
    let mut v625: u32 = v624 & 1588461568u32;
    let mut v626: u32 = v623.wrapping_add(1867974890u32);
    let mut v627: u32 = v626.wrapping_sub(v625);
    let mut v628: u32 = v621.wrapping_add(422301952u32);
    let mut v629: u32 = v628 ^ 422301952u32;
    let mut v630: u32 = v629 << 1 as u64;
    let mut v631: u32 = v630 & 1413877760u32;
    let mut v632: u32 = v629.wrapping_add(706939022u32);
    let mut v633: u32 = v632.wrapping_sub(v631);
    let mut v634: u32 = v627 ^ 1867974890u32;
    let mut v635: u32 = v633 ^ 706939022u32;
    let mut v636: u32 = v634 | v635;
    let mut v637: u32 = v636 << 1 as u64;
    let mut v638: u32 = v637 & 1980617956u32;
    let mut v639: u32 = v636.wrapping_add(990308978u32);
    let mut v640: u32 = v639.wrapping_sub(v638);
    let mut v641: u32 = v607 ^ 50u32;
    let mut v642: u32 = v641 << 1 as u64;
    let mut v643: u32 = v642 & 6u32;
    let mut v644: u32 = v641.wrapping_add(336231683u32);
    let mut v645: u32 = v644.wrapping_sub(v643);
    let mut v646: u32 = v640 ^ 990308978u32;
    let mut v647: u32 = v645 ^ 336231683u32;
    let mut v648: u32 = v646 | v647;
    let mut v649: u32 = v648 << 1 as u64;
    let mut v650: u32 = v649 & 13480386u32;
    let mut v651: u32 = v648.wrapping_sub(v650);
    let mut v652: u32 = v651 << 8 as u64;
    let mut v653: u32 = v652.wrapping_add(1725489408u32);
    let mut v654: u32 = v653 ^ 1725489408u32;
    let mut v655: u32 = v654 << 1 as u64;
    let mut v656: u32 = v655 & 1421159424u32;
    let mut v657: u32 = v654.wrapping_add(710579957u32);
    let mut v658: u32 = v657.wrapping_sub(v656);
    let mut v659: u32 = v597 ^ 50u32;
    let mut v660: u32 = v659 << 1 as u64;
    let mut v661: u32 = v660 & 226u32;
    let mut v662: u32 = v659.wrapping_add(644852849u32);
    let mut v663: u32 = v662.wrapping_sub(v661);
    let mut v664: u64 = v315
        .wrapping_add(2261 as u64);
    let mut v665: u64 = prefix_read_sized::<1>(ctx, v664);
    let mut v666: u32 = v665 as u32;
    let mut v667: u32 = v666 & 255u32;
    let mut v668: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v669: u64 = prefix_read_sized::<8>(ctx, v668);
    let mut v670: u64 = v669
        .wrapping_add(5591 as u64);
    let mut v671: u64 = prefix_read_sized::<1>(ctx, v670);
    let mut v672: u32 = v671 as u32;
    let mut v673: u32 = v672 & 255u32;
    let mut v674: u32 = v667 ^ 50u32;
    let mut v675: u32 = v674 << 1 as u64;
    let mut v676: u32 = v675 & 454u32;
    let mut v677: u32 = v674.wrapping_sub(v676);
    let mut v678: u32 = v677.wrapping_add(2129048547u32);
    let mut v679: u32 = v673 ^ 50u32;
    let mut v680: u32 = v679 << 1 as u64;
    let mut v681: u32 = v680 & 224u32;
    let mut v682: u32 = v679.wrapping_sub(v681);
    let mut v683: u32 = v678 << 16 as u64;
    let mut v684: u32 = v683 ^ 3017998336u32;
    let mut v685: u32 = v684 << 1 as u64;
    let mut v686: u32 = v685 & 1874722816u32;
    let mut v687: u32 = v684.wrapping_add(937396328u32);
    let mut v688: u32 = v687.wrapping_sub(v686);
    let mut v689: u32 = v682 << 8 as u64;
    let mut v690: u32 = v689.wrapping_add(1648521216u32);
    let mut v691: u32 = v690 ^ 1648521216u32;
    let mut v692: u32 = v691 << 1 as u64;
    let mut v693: u32 = v692 & 2146930176u32;
    let mut v694: u32 = v691.wrapping_add(2147206972u32);
    let mut v695: u32 = v694.wrapping_sub(v693);
    let mut v696: u32 = v688 ^ 937396328u32;
    let mut v697: u32 = v695 ^ 2147206972u32;
    let mut v698: u32 = v697 | v696;
    let mut v699: u32 = v698 << 1 as u64;
    let mut v700: u32 = v699 & 558186146u32;
    let mut v701: u32 = v698.wrapping_add(1352834897u32);
    let mut v702: u32 = v701.wrapping_sub(v700);
    let mut v703: u32 = v702 ^ 1352834897u32;
    let mut v704: u32 = v678 ^ 2129048547u32;
    let mut v705: u32 = v703 | v704;
    let mut v706: u32 = v705 << 1 as u64;
    let mut v707: u32 = v706 & 6963050u32;
    let mut v708: u32 = v705.wrapping_sub(v707);
    let mut v709: u32 = v708 << 8 as u64;
    let mut v710: u32 = v709.wrapping_add(891270400u32);
    let mut v711: u32 = v710 ^ 891270400u32;
    let mut v712: u32 = v711 << 1 as u64;
    let mut v713: u32 = v712 & 3415400448u32;
    let mut v714: u32 = v711.wrapping_add(1707700244u32);
    let mut v715: u32 = v714.wrapping_sub(v713);
    let mut v716: u32 = v658 ^ 710579957u32;
    let mut v717: u32 = v663 ^ 644852849u32;
    let mut v718: u32 = v716 | v717;
    let mut v719: u64 = v718 as u64;
    let mut v720: u32 = v715 ^ 1707700244u32;
    let mut v721: u32 = v720 | v717;
    let mut v722: u64 = v721 as u64;
    let mut v723: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v724: u64 = prefix_read_sized::<8>(ctx, v723);
    let mut v725: u64 = v724
        .wrapping_add(5849 as u64);
    let mut v726: u64 = prefix_read_sized::<1>(ctx, v725);
    let mut v727: u32 = v726 as u32;
    let mut v728: u32 = v727 & 255u32;
    let mut v729: u32 = v728 ^ 50u32;
    let mut v730: u32 = v729 << 1 as u64;
    let mut v731: u32 = v730 & 260u32;
    let mut v732: u32 = v729.wrapping_sub(v731);
    let mut v733: u32 = v732 << 16 as u64;
    let mut v734: u32 = v733.wrapping_add(4001497088u32);
    let mut v735: u32 = v734 ^ 4001497088u32;
    let mut v736: u32 = v735 << 1 as u64;
    let mut v737: u32 = v736 & 1372848128u32;
    let mut v738: u32 = v735.wrapping_add(686455874u32);
    let mut v739: u32 = v738.wrapping_sub(v737);
    let mut v740: u32 = v689 & 1024u32;
    let mut v741: u32 = v691 & 244992u32;
    let mut v742: u32 = v741 ^ v740;
    let mut v743: u32 = v691.wrapping_add(474724850u32);
    let mut v744: u32 = v742 << 1 as u64;
    let mut v745: u32 = v743.wrapping_sub(v744);
    let mut v746: u64 = prefix_read_sized::<8>(ctx, v297);
    let mut v747: u64 = v746
        .wrapping_add(1328 as u64);
    let mut v748: u64 = prefix_read_sized::<1>(ctx, v747);
    let mut v749: u32 = v748 as u32;
    let mut v750: u32 = v749 & 255u32;
    let mut v751: u32 = v739 ^ 686455874u32;
    let mut v752: u32 = v745 ^ 474724850u32;
    let mut v753: u32 = v751 | v752;
    let mut v754: u32 = v753 << 1 as u64;
    let mut v755: u32 = v754 & 343527756u32;
    let mut v756: u32 = v753.wrapping_add(1245505702u32);
    let mut v757: u32 = v756.wrapping_sub(v755);
    let mut v758: u32 = v750 ^ 50u32;
    let mut v759: u32 = v758 << 1 as u64;
    let mut v760: u32 = v759 & 468u32;
    let mut v761: u32 = v758.wrapping_add(282945258u32);
    let mut v762: u32 = v761.wrapping_sub(v760);
    let mut v763: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v764: u64 = v763
        .wrapping_add(2496 as u64);
    let mut v765: u64 = prefix_read_sized::<1>(ctx, v764);
    let mut v766: u64 = v765 & (255 as u64);
    let mut v767: u32 = v757 ^ 1245505702u32;
    let mut v768: u32 = v762 ^ 282945258u32;
    let mut v769: u32 = v767 | v768;
    let mut v770: u32 = v769 << 1 as u64;
    let mut v771: u32 = v770 & 1776352u32;
    let mut v772: u32 = v769.wrapping_sub(v771);
    let mut v773: u32 = v772 << 8 as u64;
    let mut v774: u32 = v773.wrapping_add(2374856704u32);
    let mut v775: u32 = v774 ^ 2374856704u32;
    let mut v776: u32 = v775 << 1 as u64;
    let mut v777: u32 = v776 & 553651712u32;
    let mut v778: u32 = v775.wrapping_add(276825999u32);
    let mut v779: u32 = v778.wrapping_sub(v777);
    let mut v780: u64 = v766 ^ (50 as u64);
    let mut v781: u64 = v780 << 1 as u64;
    let mut v782: u64 = v781 & (390 as u64);
    let mut v783: u64 = v780.wrapping_sub(v782);
    let mut v784: u32 = v783 as u32;
    let mut v785: u32 = v784.wrapping_add(2129960131u32);
    let mut v786: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v787: u64 = prefix_read_sized::<8>(ctx, v786);
    let mut v788: u64 = v787
        .wrapping_add(1 as u64);
    let mut v789: u64 = v788 & (4294967295 as u64);
    let mut v790: u32 = v779 ^ 276825999u32;
    let mut v791: u32 = v785 ^ 2129960131u32;
    let mut v792: u32 = v790 | v791;
    let mut v793: u64 = v792 as u64;
    let mut v794: u64 = v787 << 32 as u64;
    let mut v795: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v796: u64 = (v794 as i64 >> 30 as u64)
        as u64;
    let mut v797: u64 = v796.wrapping_add(v795);
    let mut v798: u64 = prefix_read_sized::<4>(ctx, v797);
    let mut v799: u64 = v798 << 32 as u64;
    let mut v800: u64 = (v799 as i64 >> 32 as u64)
        as u64;
    let mut v801: u64 = p1
        .wrapping_add(3041757 as u64);
    let mut v802: u64 = v801.wrapping_add(v800);
    let mut v803: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v804: u32 = v803 as u32;
    let mut v805: u32 = v804 << 1 as u64;
    let mut v806: u32 = v805 ^ v804;
    let mut v807: u8 = ((v805 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v808: u8 = v805 as u8;
    let mut v809: u8 = (v808 as u64 >> 4 as u64)
        as u8;
    let mut v810: u8 = v809 ^ v808;
    let mut v811: u8 = (v810 as u64 >> 2 as u64)
        as u8;
    let mut v812: u8 = v811 ^ v810;
    let mut v813: u8 = (v812 as u64 >> 1 as u64)
        as u8;
    let mut v814: u8 = v813 ^ v812;
    let mut v815: u64 = v805 as u64;
    prefix_write_sized::<4>(ctx, v51, v815);
    let mut v817: u32 = v217 << 1 as u64;
    let mut v818: u64 = v817 as u64;
    prefix_write_sized::<4>(ctx, v65, v818);
    let mut v820: u64 = v7
        .wrapping_add(18446744073709546368 as u64);
    prefix_write_sized::<8>(ctx, v820, v296);
    let mut v822: u32 = v295 << 1 as u64;
    let mut v823: u64 = v822 as u64;
    prefix_write_sized::<4>(ctx, v72, v823);
    let mut v825: u32 = v390 << 1 as u64;
    let mut v826: u64 = v825 as u64;
    prefix_write_sized::<4>(ctx, v79, v826);
    let mut v828: u64 = v7
        .wrapping_add(18446744073709546408 as u64);
    prefix_write_sized::<8>(ctx, v828, v452);
    let mut v830: u32 = v451 << 1 as u64;
    let mut v831: u64 = v830 as u64;
    prefix_write_sized::<4>(ctx, v86, v831);
    let mut v833: u64 = v7
        .wrapping_add(18446744073709546392 as u64);
    prefix_write_sized::<8>(ctx, v833, v517);
    let mut v835: u32 = v516 << 1 as u64;
    let mut v836: u64 = v835 as u64;
    prefix_write_sized::<4>(ctx, v58, v836);
    let mut v838: u32 = v590 << 1 as u64;
    let mut v839: u64 = v838 as u64;
    prefix_write_sized::<4>(ctx, v129, v839);
    let mut v841: u32 = v718 << 1 as u64;
    let mut v842: u64 = v841 as u64;
    prefix_write_sized::<4>(ctx, v206, v842);
    let mut v844: u32 = v721 << 1 as u64;
    let mut v845: u64 = v844 as u64;
    let mut v846: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<4>(ctx, v846, v845);
    let mut v848: u64 = v7
        .wrapping_add(18446744073709544192 as u64);
    prefix_write_sized::<8>(ctx, v848, v793);
    let mut v850: u32 = v792 << 1 as u64;
    let mut v851: u64 = v850 as u64;
    prefix_write_sized::<4>(ctx, v786, v851);
    let mut v853: u64 = p1
        .wrapping_add(3044784 as u64);
    let mut v854: u64 = v802.wrapping_sub(p1);
    *p0 = 804510332 as u64;
    *v0 = v793;
    *v1 = v795;
    *v2 = v789;
    *v3 = v802;
    *v5 = v722;
    *v6 = v7;
    *v8 = v9;
    *v10 = v853;
    *v11 = v719;
    *v12 = v795;
    *v14 = v591;
    *v16 = v517;
    *v18 = v218;
    *v20 = v722;
    *v22 = v391;
    let mut v871: u64 = v803 >> 31 as u64;
    let mut v872: u64 = v871 & (1 as u64);
    let mut v873: u8 = v814 << 2 as u64;
    let mut v874: u8 = v873 & 4u8;
    let mut v875: u8 = v874 ^ 4u8;
    let mut v876: u64 = v875 as u64;
    let mut v877: u64 = (if v807 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v878: u32 = (v805 as u64 >> 24 as u64)
        as u32;
    let mut v879: u32 = v878 & 128u32;
    let mut v880: u64 = v879 as u64;
    let mut v881: u32 = (v806 as u64 >> 20 as u64)
        as u32;
    let mut v882: u32 = v881 & 2048u32;
    let mut v883: u64 = v882 as u64;
    let mut v884: u64 = v877 | v872;
    let mut v885: u64 = v884 | v880;
    let mut v886: u64 = v885 | v883;
    let mut v887: u64 = v886 | v876;
    *v24 = v887;
    *v25 = 2245 as u64;
    return v854;
}
pub(crate) unsafe fn temari_spc_key_setup_2e75b0(ctx: *mut super::prefix_context, 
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
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u64 = *v3;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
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
    let mut v24: u32 = v23.wrapping_mul(6419u32);
    let mut v25: u32 = v24.wrapping_add(2730051978u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v32 << 2 as u64;
    let mut v36: u64 = v34.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u32 = v24.wrapping_add(2698778610u32);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v40
        .wrapping_mul(125400505 as u64);
    let mut v42: u64 = v41 >> 40 as u64;
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43.wrapping_mul(4294958528u32);
    let mut v45: u32 = v39.wrapping_add(v44);
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v46 << 2 as u64;
    let mut v48: u64 = v34.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v48, v38);
    let mut v50: u64 = v0 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (804510587 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: u64 = (if v51 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v61: u64 = v51 as u64;
    let mut v62: u64 = v2.wrapping_add(v61);
    let mut v63: u64 = v60 << 1 as u64;
    let mut v64: u64 = v63.wrapping_add(v2);
    let mut v65: u64 = v64 & (4294967295 as u64);
    let mut v66: u64 = v62 << 32 as u64;
    let mut v67: u64 = (v66 as i64 >> 30 as u64)
        as u64;
    let mut v68: u64 = v12.wrapping_add(v67);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 32 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v8);
    let mut v73: u8 = ((v72 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v74: u64 = v8 ^ v71;
    let mut v75: u64 = v74
        ^ (18446744073709551615 as u64);
    let mut v76: u64 = v72 ^ v71;
    let mut v77: u64 = v76 & v75;
    let mut v78: u8 = ((v72 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v79: u8 = v72 as u8;
    let mut v80: u8 = (v79 as u64 >> 4 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 2 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 1 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    *p0 = v53;
    *v59 = v34;
    *v58 = v72;
    *v1 = v65;
    *v57 = v60;
    *v56 = v38;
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
    let mut v102: u8 = v85 << 2 as u64;
    let mut v103: u8 = v102 & 4u8;
    let mut v104: u8 = v73;
    let mut v105: u8 = v103 | v104;
    let mut v106: u8 = v105 ^ 4u8;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = (if v78 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v109: u64 = v72 >> 56 as u64;
    let mut v110: u64 = v109 & (128 as u64);
    let mut v111: u64 = v77 >> 52 as u64;
    let mut v112: u64 = v111 & (2048 as u64);
    let mut v113: u64 = v110 | v108;
    let mut v114: u64 = v113 | v112;
    let mut v115: u64 = v114 | v107;
    *v55 = v115;
    *v54 = 2245 as u64;
    let mut v118: u64 = v72.wrapping_sub(p1);
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2e762b(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v5.wrapping_add(3 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709549416 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(64537654 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v35);
    let mut v37: u64 = v23
        .wrapping_add(682663444 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709541328 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709546368 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(969578429 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v27
        .wrapping_add(1544661143 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709541288 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709546408 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(588310463 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v53);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709546392 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(1857660027 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v58);
    let mut v60: u64 = v20
        .wrapping_add(1762234520 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    let mut v62: u64 = v10
        .wrapping_add(18446744073709541192 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v16
        .wrapping_add(645025048 as u64);
    let mut v65: u64 = v64 & (4294967295 as u64);
    let mut v66: u64 = v10
        .wrapping_add(18446744073709541240 as u64);
    prefix_write_sized::<8>(ctx, v66, v65);
    let mut v68: u64 = v25
        .wrapping_add(2124678844 as u64);
    let mut v69: u64 = v68 & (4294967295 as u64);
    let mut v70: u64 = v10
        .wrapping_add(18446744073709546352 as u64);
    prefix_write_sized::<8>(ctx, v70, v69);
    let mut v72: u64 = v10
        .wrapping_add(18446744073709544192 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v73
        .wrapping_add(334067753 as u64);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v72, v75);
    let mut v77: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v78 & (129075308 as u64);
    prefix_write_sized::<4>(ctx, v77, v79);
    let mut v81: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 & (1365326888 as u64);
    prefix_write_sized::<4>(ctx, v81, v83);
    let mut v85: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 & (1939156858 as u64);
    prefix_write_sized::<4>(ctx, v85, v87);
    let mut v89: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v90 & (3089322286 as u64);
    prefix_write_sized::<4>(ctx, v89, v91);
    let mut v93: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v94 & (1176620926 as u64);
    prefix_write_sized::<4>(ctx, v93, v95);
    let mut v97: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v98: u64 = prefix_read_sized::<4>(ctx, v97);
    let mut v99: u64 = v98 & (3715320054 as u64);
    prefix_write_sized::<4>(ctx, v97, v99);
    let mut v101: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 & (3524469040 as u64);
    prefix_write_sized::<4>(ctx, v101, v103);
    let mut v105: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v106: u64 = prefix_read_sized::<4>(ctx, v105);
    let mut v107: u64 = v106 & (1290050096 as u64);
    prefix_write_sized::<4>(ctx, v105, v107);
    let mut v109: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v110: u64 = prefix_read_sized::<4>(ctx, v109);
    let mut v111: u64 = v110 & (4249357688 as u64);
    prefix_write_sized::<4>(ctx, v109, v111);
    let mut v113: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v114: u64 = prefix_read_sized::<4>(ctx, v113);
    let mut v115: u64 = v114 & (668135506 as u64);
    prefix_write_sized::<4>(ctx, v113, v115);
    let mut v117: u64 = v5 << 32 as u64;
    let mut v118: u64 = (v117 as i64 >> 30 as u64)
        as u64;
    let mut v119: u64 = v18.wrapping_add(v118);
    let mut v120: u64 = prefix_read_sized::<4>(ctx, v119);
    let mut v121: u64 = v120 << 32 as u64;
    let mut v122: u64 = (v121 as i64 >> 32 as u64)
        as u64;
    let mut v123: u64 = p1
        .wrapping_add(3044907 as u64);
    let mut v124: u64 = v122.wrapping_add(v123);
    let mut v125: u8 = ((v124 < v123) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v126: u64 = (18446744073706506708 as u64)
        .wrapping_sub(p1);
    let mut v127: u64 = v126 ^ v122;
    let mut v128: u64 = v124 ^ v123;
    let mut v129: u64 = v128 & v127;
    let mut v130: u8 = ((v124 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v131: u8 = v124 as u8;
    let mut v132: u8 = (v131 as u64 >> 4 as u64)
        as u8;
    let mut v133: u8 = v132 ^ v131;
    let mut v134: u8 = (v133 as u64 >> 2 as u64)
        as u8;
    let mut v135: u8 = v134 ^ v133;
    let mut v136: u8 = (v135 as u64 >> 1 as u64)
        as u8;
    let mut v137: u8 = v136 ^ v135;
    let mut v138: u64 = v10
        .wrapping_add(18446744073709550624 as u64);
    let mut v139: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v140: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v124.wrapping_sub(p1);
    *p0 = v122;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v124;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v65;
    *v17 = v139;
    *v19 = v61;
    *v21 = v31;
    *v22 = 279772987 as u64;
    *v24 = v141;
    *v26 = 2859588109 as u64;
    let mut v159: u8 = v137 << 2 as u64;
    let mut v160: u8 = v159 & 4u8;
    let mut v161: u8 = v125;
    let mut v162: u8 = v160 | v161;
    let mut v163: u8 = v162 ^ 4u8;
    let mut v164: u64 = v163 as u64;
    let mut v165: u64 = (if v130 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v166: u64 = v124 >> 56 as u64;
    let mut v167: u64 = v166 & (128 as u64);
    let mut v168: u64 = v129 >> 52 as u64;
    let mut v169: u64 = v168 & (2048 as u64);
    let mut v170: u64 = v167 | v165;
    let mut v171: u64 = v170 | v169;
    let mut v172: u64 = v171 | v164;
    *v28 = v172;
    *v29 = 2245 as u64;
    return v142;
}
pub(crate) unsafe fn temari_spc_key_setup_2e7770(ctx: *mut super::prefix_context, 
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
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: u32 = v9 as u32;
    let mut v15: u32 = v14.wrapping_mul(5621u32);
    let mut v16: u32 = v15.wrapping_add(3675231565u32);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v13.wrapping_mul(v17);
    let mut v19: u64 = v18 >> 44 as u64;
    let mut v20: u32 = v19 as u32;
    let mut v21: u32 = v20.wrapping_mul(4294961144u32);
    let mut v22: u32 = v21.wrapping_add(v16);
    let mut v23: u64 = v22 as u64;
    let mut v24: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25.wrapping_add(v23);
    let mut v27: u64 = prefix_read_sized::<1>(ctx, v26);
    let mut v28: u64 = v27 & (255 as u64);
    let mut v29: u64 = v28 ^ (1056945953 as u64);
    let mut v30: u64 = v27 << 1 as u64;
    let mut v31: u64 = v30 & (38 as u64);
    let mut v32: u64 = v31 ^ (36 as u64);
    let mut v33: u64 = v32.wrapping_add(v29);
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34.wrapping_mul(6419u32);
    let mut v36: u32 = v35.wrapping_add(1555166388u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u32 = v48 as u32;
    let mut v50: u32 = v49 & 255u32;
    let mut v51: u32 = (v49 as u64 >> 8 as u64)
        as u32;
    let mut v52: u32 = v51 & 255u32;
    let mut v53: u32 = v50 ^ 109u32;
    let mut v54: u32 = v53 << 1 as u64;
    let mut v55: u32 = v54 & 304u32;
    let mut v56: u32 = v52 ^ 45u32;
    let mut v57: u32 = v53.wrapping_add(869733528u32);
    let mut v58: u32 = v57.wrapping_sub(v55);
    let mut v59: u32 = v56 << 1 as u64;
    let mut v60: u32 = v59 & 492u32;
    let mut v61: u32 = v58 ^ 132452481u32;
    let mut v62: u32 = v56.wrapping_add(1302505206u32);
    let mut v63: u32 = v62.wrapping_sub(v60);
    let mut v64: u32 = v61 << 1 as u64;
    let mut v65: u32 = v64 & 1214515084u32;
    let mut v66: u32 = (v49 as u64 >> 16 as u64)
        as u32;
    let mut v67: u32 = v66 & 255u32;
    let mut v68: u32 = v67 ^ 252u32;
    let mut v69: u32 = v61.wrapping_add(762999750u32);
    let mut v70: u32 = v69.wrapping_sub(v65);
    let mut v71: u32 = v68 << 1 as u64;
    let mut v72: u32 = v71 & 146u32;
    let mut v73: u32 = v68.wrapping_add(3253583689u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u32 = v74 ^ 1173192011u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v63 ^ 495172118u32;
    let mut v78: u32 = v76 & 134299794u32;
    let mut v79: u32 = v75.wrapping_add(2517999689u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v77 << 1 as u64;
    let mut v82: u32 = v81 & 536878178u32;
    let mut v83: u32 = v77.wrapping_add(894193201u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u32 = (v49 as u64 >> 24 as u64)
        as u32;
    let mut v86: u32 = v85 ^ 77u32;
    let mut v87: u32 = v86.wrapping_mul(5621u32);
    let mut v88: u32 = v87 ^ 2009071319u32;
    let mut v89: u32 = v86.wrapping_mul(11242u32);
    let mut v90: u32 = v89 & 4193710u32;
    let mut v91: u32 = v90.wrapping_add(2317924435u32);
    let mut v92: u32 = v91.wrapping_add(v88);
    let mut v93: u64 = v92 as u64;
    let mut v94: u64 = v13.wrapping_mul(v93);
    let mut v95: u64 = v94 >> 44 as u64;
    let mut v96: u32 = v70 ^ 424179590u32;
    let mut v97: u32 = v95 as u32;
    let mut v98: u32 = v97.wrapping_mul(4294961144u32);
    let mut v99: u32 = v98.wrapping_add(v92);
    let mut v100: u64 = v99 as u64;
    let mut v101: u32 = v96.wrapping_mul(5621u32);
    let mut v102: u32 = v101 ^ 4275043551u32;
    let mut v103: u32 = v96.wrapping_mul(11242u32);
    let mut v104: u32 = v103 & 2107636158u32;
    let mut v105: u32 = v80 ^ 303391320u32;
    let mut v106: u32 = v104.wrapping_add(51952203u32);
    let mut v107: u32 = v106.wrapping_add(v102);
    let mut v108: u32 = v105.wrapping_mul(5621u32);
    let mut v109: u32 = v108 ^ 3556373387u32;
    let mut v110: u32 = v105.wrapping_mul(11242u32);
    let mut v111: u32 = v110 & 670295830u32;
    let mut v112: u32 = v109.wrapping_add(770622367u32);
    let mut v113: u32 = v112.wrapping_add(v111);
    let mut v114: u64 = v113 as u64;
    let mut v115: u64 = v13.wrapping_mul(v114);
    let mut v116: u64 = v115 >> 44 as u64;
    let mut v117: u32 = v84 ^ 1701663267u32;
    let mut v118: u32 = v116 as u32;
    let mut v119: u32 = v118.wrapping_mul(4294961144u32);
    let mut v120: u32 = v119.wrapping_add(v113);
    let mut v121: u64 = v120 as u64;
    let mut v122: u32 = v117.wrapping_mul(5621u32);
    let mut v123: u32 = v122 ^ 1592182655u32;
    let mut v124: u32 = v117.wrapping_mul(11242u32);
    let mut v125: u32 = v124 & 1036881662u32;
    let mut v126: u64 = v25.wrapping_add(v100);
    let mut v127: u64 = prefix_read_sized::<1>(ctx, v126);
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = v128 & 255u32;
    let mut v130: u32 = v125.wrapping_add(2734813099u32);
    let mut v131: u32 = v130.wrapping_add(v123);
    let mut v132: u32 = v129 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 172u32;
    let mut v135: u32 = v132.wrapping_sub(v134);
    let mut v136: u64 = v131 as u64;
    let mut v137: u64 = v13.wrapping_mul(v136);
    let mut v138: u64 = v137 >> 44 as u64;
    let mut v139: u32 = v138 as u32;
    let mut v140: u32 = v139.wrapping_mul(4294961144u32);
    let mut v141: u32 = v140.wrapping_add(v131);
    let mut v142: u64 = v141 as u64;
    let mut v143: u64 = v25.wrapping_add(v121);
    let mut v144: u64 = prefix_read_sized::<1>(ctx, v143);
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v145 & 255u32;
    let mut v147: u32 = v146 ^ 50u32;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v135 << 16 as u64;
    let mut v150: u32 = v148 & 376u32;
    let mut v151: u32 = v147.wrapping_sub(v150);
    let mut v152: u32 = v151 << 8 as u64;
    let mut v153: u32 = v149.wrapping_add(3897950208u32);
    let mut v154: u32 = v153 ^ 3897950208u32;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 867303424u32;
    let mut v157: u32 = v154.wrapping_add(1507446715u32);
    let mut v158: u32 = v157.wrapping_sub(v156);
    let mut v159: u32 = v152.wrapping_add(4133862400u32);
    let mut v160: u32 = v159 ^ 4133862400u32;
    let mut v161: u32 = v160 << 1 as u64;
    let mut v162: u32 = v161 & 2052622336u32;
    let mut v163: u32 = v160.wrapping_add(2100053082u32);
    let mut v164: u32 = v163.wrapping_sub(v162);
    let mut v165: u64 = v107 as u64;
    let mut v166: u64 = v13.wrapping_mul(v165);
    let mut v167: u64 = v166 >> 44 as u64;
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = v168.wrapping_mul(4294961144u32);
    let mut v170: u64 = v25.wrapping_add(v142);
    let mut v171: u64 = prefix_read_sized::<1>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = v172 & 255u32;
    let mut v174: u32 = v169.wrapping_add(v107);
    let mut v175: u64 = v174 as u64;
    let mut v176: u32 = v158 ^ 1507446715u32;
    let mut v177: u32 = v164 ^ 2100053082u32;
    let mut v178: u32 = v177 | v176;
    let mut v179: u32 = v178 << 1 as u64;
    let mut v180: u32 = v179 & 1563789662u32;
    let mut v181: u32 = v173 ^ 50u32;
    let mut v182: u32 = v178.wrapping_add(781894831u32);
    let mut v183: u32 = v182.wrapping_sub(v180);
    let mut v184: u32 = v181 << 1 as u64;
    let mut v185: u32 = v184 & 464u32;
    let mut v186: u64 = v11
        .wrapping_add(1108 as u64);
    let mut v187: u64 = prefix_read_sized::<1>(ctx, v186);
    let mut v188: u32 = v181.wrapping_add(733310696u32);
    let mut v189: u32 = v188.wrapping_sub(v185);
    let mut v190: u32 = v183 ^ 781894831u32;
    let mut v191: u32 = v189 ^ 733310696u32;
    let mut v192: u64 = v25.wrapping_add(v175);
    let mut v193: u64 = prefix_read_sized::<1>(ctx, v192);
    let mut v194: u64 = v193 & (255 as u64);
    let mut v195: u32 = v190 | v191;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 6387968u32;
    let mut v198: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v199: u64 = prefix_read_sized::<8>(ctx, v198);
    let mut v200: u64 = v199
        .wrapping_add(266 as u64);
    let mut v201: u64 = prefix_read_sized::<1>(ctx, v200);
    let mut v202: u32 = v195.wrapping_sub(v197);
    let mut v203: u32 = v202 << 8 as u64;
    let mut v204: u32 = v203.wrapping_add(817659904u32);
    let mut v205: u32 = v204 ^ 817659904u32;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 2407955968u32;
    let mut v208: u64 = v194 ^ (50 as u64);
    let mut v209: u64 = v208 << 1 as u64;
    let mut v210: u64 = v209 & (122 as u64);
    let mut v211: u32 = v205.wrapping_add(1203978229u32);
    let mut v212: u32 = v211.wrapping_sub(v207);
    let mut v213: u64 = v208.wrapping_sub(v210);
    let mut v214: u32 = v213 as u32;
    let mut v215: u32 = v214.wrapping_add(724874557u32);
    let mut v216: u32 = v212 ^ 1203978229u32;
    let mut v217: u32 = v215 ^ 724874557u32;
    let mut v218: u32 = v216 | v217;
    let mut v219: u32 = v218 << 1 as u64;
    let mut v220: u32 = v219 & 2615131752u32;
    let mut v221: u32 = v218.wrapping_add(1307565876u32);
    let mut v222: u32 = v221.wrapping_sub(v220);
    let mut v223: u64 = v222 as u64;
    let mut v224: u32 = v14.wrapping_mul(6419u32);
    let mut v225: u32 = v224.wrapping_add(3764709469u32);
    let mut v226: u64 = v225 as u64;
    let mut v227: u64 = v226
        .wrapping_mul(125400505 as u64);
    let mut v228: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v229: u64 = prefix_read_sized::<8>(ctx, v228);
    let mut v230: u64 = v229
        .wrapping_add(4218 as u64);
    let mut v231: u64 = prefix_read_sized::<1>(ctx, v230);
    let mut v232: u64 = v227 >> 40 as u64;
    let mut v233: u32 = v232 as u32;
    let mut v234: u32 = v233.wrapping_mul(4294958528u32);
    let mut v235: u32 = v234.wrapping_add(v225);
    let mut v236: u64 = v235 as u64;
    let mut v237: u64 = v5
        .wrapping_add(6031 as u64);
    let mut v238: u64 = prefix_read_sized::<1>(ctx, v237);
    let mut v239: u64 = v236 << 2 as u64;
    let mut v240: u64 = v239.wrapping_add(v45);
    prefix_write_sized::<4>(ctx, v240, v223);
    let mut v242: u64 = v9 & (4294967295 as u64);
    let mut v243: u8 = ((v242 == (279773242 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v244: u64 = v9.wrapping_add(1 as u64);
    let mut v245: u64 = v244 & (4294967295 as u64);
    let mut v246: u64 = v238 & (255 as u64);
    let mut v247: u64 = v231 & (255 as u64);
    let mut v248: u64 = v201 & (255 as u64);
    let mut v249: u64 = v187 & (255 as u64);
    let mut v250: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v251: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v252: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v253: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v254: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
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
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v261: u64 = v243 as u64;
    let mut v262: u64 = (if v243 as i32 != 0 {
        4294967289 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v263: u64 = v262.wrapping_add(v7);
    let mut v264: u64 = v263 & (4294967295 as u64);
    let mut v265: u64 = v7.wrapping_add(v261);
    let mut v266: u64 = v265 << 32 as u64;
    let mut v267: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v268: u64 = (v266 as i64 >> 30 as u64)
        as u64;
    let mut v269: u64 = v267.wrapping_add(v268);
    let mut v270: u64 = prefix_read_sized::<4>(ctx, v269);
    let mut v271: u64 = v270 << 32 as u64;
    let mut v272: u64 = (v271 as i64 >> 32 as u64)
        as u64;
    let mut v273: u64 = p1
        .wrapping_add(3045232 as u64);
    let mut v274: u64 = v272.wrapping_add(v273);
    let mut v275: u8 = ((v274 < v272) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v276: u64 = (18446744073706506383 as u64)
        .wrapping_sub(p1);
    let mut v277: u64 = v276 ^ v272;
    let mut v278: u64 = v274 ^ v272;
    let mut v279: u64 = v278 & v277;
    let mut v280: u8 = ((v274 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v281: u8 = v274 as u8;
    let mut v282: u8 = (v281 as u64 >> 4 as u64)
        as u8;
    let mut v283: u8 = v282 ^ v281;
    let mut v284: u8 = (v283 as u64 >> 2 as u64)
        as u8;
    let mut v285: u8 = v284 ^ v283;
    let mut v286: u8 = (v285 as u64 >> 1 as u64)
        as u8;
    let mut v287: u8 = v286 ^ v285;
    *p0 = v274;
    *v259 = v246;
    *v258 = v273;
    *v257 = v260;
    *v256 = v247;
    *v255 = v248;
    *v0 = v1;
    *v2 = v3;
    *v254 = v45;
    *v253 = v25;
    *v4 = v5;
    *v252 = v249;
    *v6 = v264;
    *v8 = v245;
    *v10 = v11;
    *v12 = v13;
    let mut v304: u8 = v287 << 2 as u64;
    let mut v305: u8 = v304 & 4u8;
    let mut v306: u8 = v275;
    let mut v307: u8 = v305 | v306;
    let mut v308: u8 = v307 ^ 4u8;
    let mut v309: u64 = v308 as u64;
    let mut v310: u64 = (if v280 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v311: u64 = v274 >> 56 as u64;
    let mut v312: u64 = v311 & (128 as u64);
    let mut v313: u64 = v279 >> 52 as u64;
    let mut v314: u64 = v313 & (2048 as u64);
    let mut v315: u64 = v312 | v310;
    let mut v316: u64 = v315 | v314;
    let mut v317: u64 = v316 | v309;
    *v251 = v317;
    *v250 = 2245 as u64;
    let mut v320: u64 = v274.wrapping_sub(p1);
    return v320;
}
pub(crate) unsafe fn temari_spc_key_setup_2e7ae3(ctx: *mut super::prefix_context, 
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
    let mut v5: u64 = *v4;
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
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v25: u64 = v9
        .wrapping_add(18446744073709549416 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709541328 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v33.wrapping_sub(v35);
    let mut v37: u64 = v36 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v37);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709546368 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v40.wrapping_sub(v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v44);
    let mut v46: u64 = v9
        .wrapping_add(18446744073709541288 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v47.wrapping_sub(v49);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v51);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709546408 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v54.wrapping_sub(v56);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v58);
    let mut v60: u64 = v9
        .wrapping_add(18446744073709546392 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v61.wrapping_sub(v63);
    let mut v65: u64 = v64 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v60, v65);
    let mut v67: u64 = v9
        .wrapping_add(18446744073709541192 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v68.wrapping_sub(v70);
    let mut v72: u64 = v71 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v67, v72);
    let mut v74: u64 = v18.wrapping_add(1 as u64);
    let mut v75: u64 = v74 & (4294967295 as u64);
    let mut v76: u64 = v9
        .wrapping_add(18446744073709541240 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v77.wrapping_sub(v79);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v76, v81);
    let mut v83: u64 = v9
        .wrapping_add(18446744073709546352 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v84.wrapping_sub(v86);
    let mut v88: u64 = v87 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v83, v88);
    let mut v90: u64 = v9
        .wrapping_add(18446744073709544192 as u64);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v90);
    let mut v92: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v93: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v94: u64 = v91.wrapping_sub(v93);
    let mut v95: u64 = v94 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v90, v95);
    let mut v97: u32 = v16 as u32;
    let mut v98: u32 = v97 ^ 50u32;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 350u32;
    let mut v101: u32 = v98.wrapping_sub(v100);
    let mut v102: u32 = v101 << 16 as u64;
    let mut v103: u32 = v7 as u32;
    let mut v104: u32 = v103 ^ 50u32;
    let mut v105: u32 = v104 << 1 as u64;
    let mut v106: u32 = v105 & 340u32;
    let mut v107: u32 = v104.wrapping_sub(v106);
    let mut v108: u32 = v107 << 8 as u64;
    let mut v109: u32 = v102.wrapping_add(649003008u32);
    let mut v110: u32 = v109 ^ 649003008u32;
    let mut v111: u32 = v110 << 1 as u64;
    let mut v112: u32 = v111 & 1061945344u32;
    let mut v113: u32 = v110.wrapping_add(530995831u32);
    let mut v114: u32 = v113.wrapping_sub(v112);
    let mut v115: u32 = v108.wrapping_add(826583552u32);
    let mut v116: u32 = v115 ^ 826583552u32;
    let mut v117: u32 = v115 & 1261568u32;
    let mut v118: u32 = v116 & 2132802816u32;
    let mut v119: u32 = v118 ^ v117;
    let mut v120: u32 = v116.wrapping_add(2131541254u32);
    let mut v121: u32 = v119 << 1 as u64;
    let mut v122: u32 = v120.wrapping_sub(v121);
    let mut v123: u32 = v114 ^ 530995831u32;
    let mut v124: u32 = v122 ^ 2131541254u32;
    let mut v125: u32 = v123 | v124;
    let mut v126: u32 = v125 << 1 as u64;
    let mut v127: u32 = v126 & 1780718274u32;
    let mut v128: u32 = v125.wrapping_add(890359137u32);
    let mut v129: u32 = v128.wrapping_sub(v127);
    let mut v130: u32 = v5 as u32;
    let mut v131: u32 = v130 ^ 50u32;
    let mut v132: u32 = v131 << 1 as u64;
    let mut v133: u32 = v132 & 164u32;
    let mut v134: u32 = v131.wrapping_add(176605010u32);
    let mut v135: u32 = v134.wrapping_sub(v133);
    let mut v136: u32 = v129 ^ 890359137u32;
    let mut v137: u32 = v135 ^ 176605010u32;
    let mut v138: u32 = v136 | v137;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 12730020u32;
    let mut v141: u32 = v138.wrapping_sub(v140);
    let mut v142: u32 = v141 << 8 as u64;
    let mut v143: u32 = v142.wrapping_add(1629442560u32);
    let mut v144: u32 = v143 ^ 1629442560u32;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 1796767744u32;
    let mut v147: u32 = v144.wrapping_add(898384049u32);
    let mut v148: u32 = v147.wrapping_sub(v146);
    let mut v149: u32 = v1 as u32;
    let mut v150: u32 = v149 ^ 50u32;
    let mut v151: u64 = v150 as u64;
    let mut v152: u32 = v150 << 1 as u64;
    let mut v153: u32 = v152 & 142u32;
    let mut v154: u32 = v150.wrapping_add(404758855u32);
    let mut v155: u32 = v154.wrapping_sub(v153);
    let mut v156: u32 = v148 ^ 898384049u32;
    let mut v157: u32 = v155 ^ 404758855u32;
    let mut v158: u32 = v156 | v157;
    let mut v159: u64 = v158 as u64;
    let mut v160: u32 = v158 << 1 as u64;
    let mut v161: u64 = v160 as u64;
    let mut v162: u64 = v9
        .wrapping_add(18446744073709551304 as u64);
    let mut v163: u64 = prefix_read_sized::<8>(ctx, v162);
    let mut v164: u64 = v163
        .wrapping_add(3960 as u64);
    let mut v165: u64 = prefix_read_sized::<1>(ctx, v164);
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 & 255u32;
    let mut v168: u64 = v9
        .wrapping_add(18446744073709551424 as u64);
    let mut v169: u64 = prefix_read_sized::<8>(ctx, v168);
    let mut v170: u64 = v169
        .wrapping_add(5462 as u64);
    let mut v171: u64 = prefix_read_sized::<1>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = v172 & 255u32;
    let mut v174: u32 = v167 ^ 50u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 352u32;
    let mut v177: u32 = v174.wrapping_sub(v176);
    let mut v178: u32 = v177 << 16 as u64;
    let mut v179: u64 = v9
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v179, v163);
    let mut v181: u64 = v163
        .wrapping_add(2276 as u64);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u32 = v184 ^ 50u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 54u32;
    let mut v188: u32 = v185.wrapping_sub(v187);
    let mut v189: u32 = v188 << 8 as u64;
    let mut v190: u32 = v178.wrapping_add(3903848448u32);
    let mut v191: u32 = v190 ^ 3903848448u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 365035520u32;
    let mut v194: u32 = v191.wrapping_add(719413682u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u32 = v189.wrapping_add(637672192u32);
    let mut v197: u32 = v196 ^ 637672192u32;
    let mut v198: u64 = v197 as u64;
    let mut v199: u32 = v197 << 1 as u64;
    let mut v200: u32 = v199 & 1381043200u32;
    let mut v201: u32 = v197.wrapping_add(690521639u32);
    let mut v202: u32 = v201.wrapping_sub(v200);
    let mut v203: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v204: u64 = prefix_read_sized::<8>(ctx, v203);
    let mut v205: u64 = v204
        .wrapping_add(5356 as u64);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v205);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207 & 255u32;
    let mut v209: u32 = v195 ^ 719413682u32;
    let mut v210: u32 = v202 ^ 690521639u32;
    let mut v211: u32 = v210 | v209;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 256687362u32;
    let mut v214: u32 = v211.wrapping_add(1202085505u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v208 ^ 50u32;
    let mut v217: u32 = v208 << 1 as u64;
    let mut v218: u32 = v217 & 410u32;
    let mut v219: u32 = v216.wrapping_add(1577245389u32);
    let mut v220: u32 = v219.wrapping_sub(v218);
    let mut v221: u32 = v215 ^ 1202085505u32;
    let mut v222: u32 = v220 ^ 1577245389u32;
    let mut v223: u32 = v221 | v222;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 15656318u32;
    let mut v226: u32 = v223.wrapping_sub(v225);
    let mut v227: u32 = v226 << 8 as u64;
    let mut v228: u32 = v227.wrapping_add(2004008704u32);
    let mut v229: u32 = v228 ^ 2004008704u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 2491750912u32;
    let mut v232: u32 = v229.wrapping_add(1245875458u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u32 = v173 ^ 50u32;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 182u32;
    let mut v237: u32 = v234.wrapping_add(1360225627u32);
    let mut v238: u32 = v237.wrapping_sub(v236);
    let mut v239: u32 = v233 ^ 1245875458u32;
    let mut v240: u32 = v238 ^ 1360225627u32;
    let mut v241: u32 = v239 | v240;
    let mut v242: u64 = v241 as u64;
    let mut v243: u32 = v241 << 1 as u64;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = v18 << 32 as u64;
    let mut v246: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v247: u64 = (v245 as i64 >> 30 as u64)
        as u64;
    let mut v248: u64 = v247.wrapping_add(v246);
    let mut v249: u64 = prefix_read_sized::<4>(ctx, v248);
    let mut v250: u64 = v249 << 32 as u64;
    let mut v251: u64 = (v250 as i64 >> 32 as u64)
        as u64;
    let mut v252: u64 = p1
        .wrapping_add(3046115 as u64);
    let mut v253: u64 = v251.wrapping_add(v252);
    let mut v254: u8 = ((v253 < v252) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v255: u64 = (18446744073706505500 as u64)
        .wrapping_sub(p1);
    let mut v256: u64 = v255 ^ v251;
    let mut v257: u64 = v253 ^ v252;
    let mut v258: u64 = v257 & v256;
    let mut v259: u8 = ((v253 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v260: u8 = v253 as u8;
    let mut v261: u8 = (v260 as u64 >> 4 as u64)
        as u8;
    let mut v262: u8 = v261 ^ v260;
    let mut v263: u8 = (v262 as u64 >> 2 as u64)
        as u8;
    let mut v264: u8 = v263 ^ v262;
    let mut v265: u8 = (v264 as u64 >> 1 as u64)
        as u8;
    let mut v266: u8 = v265 ^ v264;
    let mut v267: u64 = p1
        .wrapping_add(3046912 as u64);
    let mut v268: u64 = v253.wrapping_sub(p1);
    *p0 = v251;
    *v0 = v151;
    *v2 = 1673330958 as u64;
    *v3 = v267;
    *v4 = v253;
    *v6 = v198;
    *v8 = v9;
    *v10 = v11;
    *v12 = v75;
    *v13 = v246;
    *v14 = v242;
    *v15 = v159;
    *v17 = v18;
    *v19 = v20;
    *v21 = v161;
    *v22 = v244;
    let mut v285: u8 = v266 << 2 as u64;
    let mut v286: u8 = v285 & 4u8;
    let mut v287: u8 = v254;
    let mut v288: u8 = v286 | v287;
    let mut v289: u8 = v288 ^ 4u8;
    let mut v290: u64 = v289 as u64;
    let mut v291: u64 = (if v259 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v292: u64 = v253 >> 56 as u64;
    let mut v293: u64 = v292 & (128 as u64);
    let mut v294: u64 = v258 >> 52 as u64;
    let mut v295: u64 = v294 & (2048 as u64);
    let mut v296: u64 = v293 | v291;
    let mut v297: u64 = v296 | v295;
    let mut v298: u64 = v297 | v290;
    *v23 = v298;
    *v24 = 2245 as u64;
    return v268;
}
pub(crate) unsafe fn temari_spc_key_setup_2e7e00(ctx: *mut super::prefix_context, 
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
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
    let mut v26: u32 = v25.wrapping_add(638003892u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(125400505 as u64);
    let mut v29: u64 = v28 >> 40 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294958528u32);
    let mut v32: u32 = v26.wrapping_add(v31);
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = v25.wrapping_add(644609043u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u32 = v34.wrapping_add(v39);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v33 << 2 as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v41 << 2 as u64;
    let mut v49: u64 = v43.wrapping_add(v48);
    prefix_write_sized::<4>(ctx, v49, v47);
    let mut v51: u64 = v1 & (4294967295 as u64);
    let mut v52: u8 = ((v51 == (1673331213 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v1.wrapping_add(1 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u64 = v9 & (4294967295 as u64);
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
    let mut v61: u64 = (if v52 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v9.wrapping_add(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v52 as u64;
    let mut v65: u64 = v9.wrapping_add(v64);
    let mut v66: u64 = v65 << 32 as u64;
    let mut v67: u64 = (v66 as i64 >> 30 as u64)
        as u64;
    let mut v68: u64 = v67.wrapping_add(v11);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 32 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v3);
    let mut v73: u8 = ((v72 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v74: u64 = v3 ^ v71;
    let mut v75: u64 = v74
        ^ (18446744073709551615 as u64);
    let mut v76: u64 = v72 ^ v71;
    let mut v77: u64 = v76 & v75;
    let mut v78: u8 = ((v72 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v79: u8 = v72 as u8;
    let mut v80: u8 = (v79 as u64 >> 4 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 2 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 1 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    *p0 = v72;
    *v60 = v43;
    *v0 = v54;
    *v2 = v3;
    *v59 = v55;
    *v58 = v47;
    *v4 = v5;
    *v6 = v7;
    *v8 = v63;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v102: u8 = v85 << 2 as u64;
    let mut v103: u8 = v102 & 4u8;
    let mut v104: u8 = v73;
    let mut v105: u8 = v103 | v104;
    let mut v106: u8 = v105 ^ 4u8;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = (if v78 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v109: u64 = v72 >> 56 as u64;
    let mut v110: u64 = v109 & (128 as u64);
    let mut v111: u64 = v77 >> 52 as u64;
    let mut v112: u64 = v111 & (2048 as u64);
    let mut v113: u64 = v110 | v108;
    let mut v114: u64 = v113 | v112;
    let mut v115: u64 = v114 | v107;
    *v57 = v115;
    *v56 = 2245 as u64;
    let mut v118: u64 = v72.wrapping_sub(p1);
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2e7e7a(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2036926576 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709541448 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v18
        .wrapping_add(372334051 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709541312 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v26 & (4073853152 as u64);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<4>(ctx, v40, v39);
    let mut v42: u64 = v28 & (744668102 as u64);
    let mut v43: u64 = v10
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<4>(ctx, v43, v42);
    let mut v45: u64 = v14 << 32 as u64;
    let mut v46: u64 = v14.wrapping_add(2 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = (v45 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v16);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(3047034 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073706504581 as u64)
        .wrapping_sub(p1);
    let mut v57: u64 = v56 ^ v52;
    let mut v58: u64 = v54 ^ v53;
    let mut v59: u64 = v58 & v57;
    let mut v60: u8 = ((v54 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v61: u8 = v54 as u8;
    let mut v62: u8 = (v61 as u64 >> 4 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u8 = (v63 as u64 >> 2 as u64) as u8;
    let mut v65: u8 = v64 ^ v63;
    let mut v66: u8 = (v65 as u64 >> 1 as u64) as u8;
    let mut v67: u8 = v66 ^ v65;
    let mut v68: u64 = v54.wrapping_sub(p1);
    *p0 = v52;
    *v0 = v1;
    *v2 = v54;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v47;
    *v15 = v16;
    *v17 = 953789371 as u64;
    *v19 = v32;
    *v21 = v22;
    *v23 = v24;
    *v25 = v39;
    *v27 = v42;
    let mut v85: u8 = v67 << 2 as u64;
    let mut v86: u8 = v85 & 4u8;
    let mut v87: u8 = v55;
    let mut v88: u8 = v86 | v87;
    let mut v89: u8 = v88 ^ 4u8;
    let mut v90: u64 = v89 as u64;
    let mut v91: u64 = (if v60 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v92: u64 = v54 >> 56 as u64;
    let mut v93: u64 = v92 & (128 as u64);
    let mut v94: u64 = v59 >> 52 as u64;
    let mut v95: u64 = v94 & (2048 as u64);
    let mut v96: u64 = v93 | v91;
    let mut v97: u64 = v96 | v95;
    let mut v98: u64 = v97 | v90;
    *v29 = v98;
    *v30 = 2245 as u64;
    return v68;
}
pub(crate) unsafe fn temari_spc_key_setup_2e7ee0(ctx: *mut super::prefix_context, 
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
    let mut v8: u32 = v7 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(3190292173u32);
    let mut v11: u64 = v10 as u64;
    let mut v12: u64 = v11
        .wrapping_mul(2859588109 as u64);
    let mut v13: u64 = v12 >> 44 as u64;
    let mut v14: u32 = v13 as u32;
    let mut v15: u32 = v14.wrapping_mul(4294961144u32);
    let mut v16: u32 = v15.wrapping_add(v10);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v19: u64 = prefix_read_sized::<8>(ctx, v18);
    let mut v20: u64 = v19.wrapping_add(v17);
    let mut v21: u64 = prefix_read_sized::<1>(ctx, v20);
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22 & 255u32;
    let mut v24: u32 = v23 ^ 3351633797u32;
    let mut v25: u32 = v22 << 1 as u64;
    let mut v26: u32 = v25 & 366u32;
    let mut v27: u32 = v26 ^ 100u32;
    let mut v28: u32 = v27.wrapping_add(v24);
    let mut v29: u32 = v28.wrapping_mul(6419u32);
    let mut v30: u32 = v29.wrapping_add(3686348329u32);
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v31
        .wrapping_mul(125400505 as u64);
    let mut v33: u64 = v32 >> 40 as u64;
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34.wrapping_mul(4294958528u32);
    let mut v36: u32 = v35.wrapping_add(v30);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v37 << 2 as u64;
    let mut v43: u64 = v42.wrapping_add(v39);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(4658 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(615 as u64);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v55 & (255 as u64);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v53
        .wrapping_add(4825 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = v60 & (255 as u64);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v65
        .wrapping_add(3634 as u64);
    let mut v67: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v68: u64 = v67 & (255 as u64);
    let mut v69: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v69, v68);
    let mut v71: u32 = v44 as u32;
    let mut v72: u32 = v71 & 255u32;
    let mut v73: u32 = (v71 as u64 >> 8 as u64)
        as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v72 ^ 168u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 184u32;
    let mut v78: u32 = v75.wrapping_add(324770908u32);
    let mut v79: u32 = v78.wrapping_sub(v77);
    let mut v80: u32 = v79 ^ 54762568u32;
    let mut v81: u32 = (v71 as u64 >> 16 as u64)
        as u32;
    let mut v82: u32 = v81 & 255u32;
    let mut v83: u32 = v82 ^ 67u32;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v84 & 156u32;
    let mut v86: u32 = v83.wrapping_add(2153038u32);
    let mut v87: u32 = v86.wrapping_sub(v85);
    let mut v88: u32 = v80 << 1 as u64;
    let mut v89: u32 = v88 & 144u32;
    let mut v90: u32 = v87 ^ 374474u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 4884796u32;
    let mut v93: u32 = v90.wrapping_add(86332574u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v74 ^ 154u32;
    let mut v96: u32 = v80.wrapping_add(135240u32);
    let mut v97: u32 = v96.wrapping_sub(v89);
    let mut v98: u32 = v95 << 1 as u64;
    let mut v99: u32 = v98 & 280u32;
    let mut v100: u32 = v97 ^ 270143680u32;
    let mut v101: u32 = v95.wrapping_add(1143791756u32);
    let mut v102: u32 = v101.wrapping_sub(v99);
    let mut v103: u32 = v102 ^ 70108876u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v100.wrapping_mul(5621u32);
    let mut v106: u32 = v104 & 146116u32;
    let mut v107: u32 = v103.wrapping_add(15949154u32);
    let mut v108: u32 = v107.wrapping_sub(v106);
    let mut v109: u32 = v100.wrapping_mul(11242u32);
    let mut v110: u32 = v108 ^ 1089633127u32;
    let mut v111: u32 = (v71 as u64 >> 24 as u64)
        as u32;
    let mut v112: u32 = v111 ^ 77u32;
    let mut v113: u32 = v112.wrapping_mul(5621u32);
    let mut v114: u32 = v105 ^ 1073479167u32;
    let mut v115: u32 = v113 ^ 3752832959u32;
    let mut v116: u32 = v112.wrapping_mul(11242u32);
    let mut v117: u32 = v116 & 2056062u32;
    let mut v118: u32 = v109 & 2146958334u32;
    let mut v119: u32 = v115.wrapping_add(574162795u32);
    let mut v120: u32 = v119.wrapping_add(v117);
    let mut v121: u64 = v120 as u64;
    let mut v122: u64 = v121
        .wrapping_mul(2859588109 as u64);
    let mut v123: u64 = v122 >> 44 as u64;
    let mut v124: u32 = v114.wrapping_add(3253516587u32);
    let mut v125: u32 = v124.wrapping_add(v118);
    let mut v126: u32 = v123 as u32;
    let mut v127: u32 = v126.wrapping_mul(4294961144u32);
    let mut v128: u32 = v127.wrapping_add(v120);
    let mut v129: u64 = v128 as u64;
    let mut v130: u32 = v110.wrapping_mul(5621u32);
    let mut v131: u64 = v125 as u64;
    let mut v132: u64 = v131
        .wrapping_mul(2859588109 as u64);
    let mut v133: u32 = v130 ^ 3892051831u32;
    let mut v134: u32 = v110.wrapping_mul(11242u32);
    let mut v135: u32 = v134 & 1341652718u32;
    let mut v136: u64 = v132 >> 44 as u64;
    let mut v137: u32 = v94 ^ 83900598u32;
    let mut v138: u32 = v135.wrapping_add(434943923u32);
    let mut v139: u32 = v138.wrapping_add(v133);
    let mut v140: u32 = v137.wrapping_mul(5621u32);
    let mut v141: u32 = v136 as u32;
    let mut v142: u32 = v141.wrapping_mul(4294961144u32);
    let mut v143: u32 = v140 ^ 1073471483u32;
    let mut v144: u32 = v137.wrapping_mul(11242u32);
    let mut v145: u32 = v144 & 2146942966u32;
    let mut v146: u32 = v142.wrapping_add(v125);
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v139 as u64;
    let mut v149: u64 = v148
        .wrapping_mul(2859588109 as u64);
    let mut v150: u64 = v149 >> 44 as u64;
    let mut v151: u32 = v150 as u32;
    let mut v152: u32 = v151.wrapping_mul(4294961144u32);
    let mut v153: u32 = v152.wrapping_add(v139);
    let mut v154: u64 = v153 as u64;
    let mut v155: u64 = v19.wrapping_add(v129);
    let mut v156: u64 = prefix_read_sized::<1>(ctx, v155);
    let mut v157: u32 = v156 as u32;
    let mut v158: u32 = v157 & 255u32;
    let mut v159: u32 = v158 ^ 50u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 134u32;
    let mut v162: u32 = v159.wrapping_sub(v161);
    let mut v163: u32 = v145.wrapping_add(3253524271u32);
    let mut v164: u32 = v163.wrapping_add(v143);
    let mut v165: u64 = v164 as u64;
    let mut v166: u64 = v165
        .wrapping_mul(2859588109 as u64);
    let mut v167: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v167);
    let mut v169: u64 = v168
        .wrapping_add(3778 as u64);
    let mut v170: u64 = prefix_read_sized::<1>(ctx, v169);
    let mut v171: u64 = v170 & (255 as u64);
    let mut v172: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<4>(ctx, v172, v171);
    let mut v174: u64 = v166 >> 44 as u64;
    let mut v175: u32 = v174 as u32;
    let mut v176: u32 = v175.wrapping_mul(4294961144u32);
    let mut v177: u32 = v176.wrapping_add(v164);
    let mut v178: u64 = v177 as u64;
    let mut v179: u32 = v162 << 16 as u64;
    let mut v180: u64 = v19.wrapping_add(v178);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u32 = v181 as u32;
    let mut v183: u32 = v182 & 255u32;
    let mut v184: u32 = v183 ^ 50u32;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u64 = v19.wrapping_add(v147);
    let mut v187: u64 = prefix_read_sized::<1>(ctx, v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = v188 & 255u32;
    let mut v190: u32 = v185 & 446u32;
    let mut v191: u32 = v184.wrapping_sub(v190);
    let mut v192: u32 = v191 << 8 as u64;
    let mut v193: u64 = v19.wrapping_add(v154);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 & 255u32;
    let mut v197: u32 = v179.wrapping_add(1900216320u32);
    let mut v198: u32 = v197 ^ 1900216320u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 139198464u32;
    let mut v201: u32 = v192.wrapping_add(3875135232u32);
    let mut v202: u32 = v201 ^ 3875135232u32;
    let mut v203: u32 = v198.wrapping_add(1143399783u32);
    let mut v204: u32 = v203.wrapping_sub(v200);
    let mut v205: u32 = v202 << 1 as u64;
    let mut v206: u32 = v205 & 878149632u32;
    let mut v207: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v208: u64 = prefix_read_sized::<8>(ctx, v207);
    let mut v209: u64 = v208
        .wrapping_add(706 as u64);
    let mut v210: u64 = prefix_read_sized::<1>(ctx, v209);
    let mut v211: u32 = v202.wrapping_add(439074942u32);
    let mut v212: u32 = v211.wrapping_sub(v206);
    let mut v213: u32 = v204 ^ 1143399783u32;
    let mut v214: u32 = v212 ^ 439074942u32;
    let mut v215: u32 = v8.wrapping_mul(6419u32);
    let mut v216: u32 = v214 | v213;
    let mut v217: u32 = v216 << 1 as u64;
    let mut v218: u32 = v217 & 1866581134u32;
    let mut v219: u32 = v216.wrapping_add(933290567u32);
    let mut v220: u32 = v219.wrapping_sub(v218);
    let mut v221: u32 = v196 ^ 50u32;
    let mut v222: u32 = v215.wrapping_add(2285607645u32);
    let mut v223: u32 = v221 << 1 as u64;
    let mut v224: u32 = v223 & 242u32;
    let mut v225: u32 = v221.wrapping_add(563560057u32);
    let mut v226: u32 = v225.wrapping_sub(v224);
    let mut v227: u64 = v222 as u64;
    let mut v228: u64 = v227
        .wrapping_mul(125400505 as u64);
    let mut v229: u64 = v228 >> 40 as u64;
    let mut v230: u32 = v220 ^ 933290567u32;
    let mut v231: u32 = v226 ^ 563560057u32;
    let mut v232: u32 = v229 as u32;
    let mut v233: u32 = v232.wrapping_mul(4294958528u32);
    let mut v234: u32 = v230 | v231;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 15995904u32;
    let mut v237: u32 = v233.wrapping_add(v222);
    let mut v238: u64 = v237 as u64;
    let mut v239: u32 = v234.wrapping_sub(v236);
    let mut v240: u32 = v239 << 8 as u64;
    let mut v241: u32 = v240.wrapping_add(2047475712u32);
    let mut v242: u32 = v241 ^ 2047475712u32;
    let mut v243: u32 = v242 << 1 as u64;
    let mut v244: u32 = v243 & 2658289664u32;
    let mut v245: u32 = v242.wrapping_add(1329145068u32);
    let mut v246: u32 = v245.wrapping_sub(v244);
    let mut v247: u32 = v189 ^ 50u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 430u32;
    let mut v250: u64 = v53
        .wrapping_add(4605 as u64);
    let mut v251: u64 = prefix_read_sized::<1>(ctx, v250);
    let mut v252: u32 = v247.wrapping_add(1509463255u32);
    let mut v253: u32 = v252.wrapping_sub(v249);
    let mut v254: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v255: u64 = prefix_read_sized::<8>(ctx, v254);
    let mut v256: u64 = v255
        .wrapping_add(3452 as u64);
    let mut v257: u64 = prefix_read_sized::<1>(ctx, v256);
    let mut v258: u32 = v246 ^ 1329145068u32;
    let mut v259: u32 = v253 ^ 1509463255u32;
    let mut v260: u32 = v258 | v259;
    let mut v261: u32 = v260 << 1 as u64;
    let mut v262: u32 = v261 & 2615131752u32;
    let mut v263: u32 = v260.wrapping_add(1307565876u32);
    let mut v264: u32 = v263.wrapping_sub(v262);
    let mut v265: u64 = v264 as u64;
    let mut v266: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v267: u64 = prefix_read_sized::<8>(ctx, v266);
    let mut v268: u64 = v267
        .wrapping_add(5720 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u64 = v269 & (255 as u64);
    let mut v271: u64 = v1
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v271, v270);
    let mut v273: u64 = v65
        .wrapping_add(3740 as u64);
    let mut v274: u64 = prefix_read_sized::<1>(ctx, v273);
    let mut v275: u64 = v274 & (255 as u64);
    let mut v276: u64 = v1
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v276, v275);
    let mut v278: u64 = v267
        .wrapping_add(4491 as u64);
    let mut v279: u64 = prefix_read_sized::<1>(ctx, v278);
    let mut v280: u64 = v279 & (255 as u64);
    let mut v281: u64 = v1
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v281, v280);
    let mut v283: u64 = v208
        .wrapping_add(5629 as u64);
    let mut v284: u64 = prefix_read_sized::<1>(ctx, v283);
    let mut v285: u64 = v284 & (255 as u64);
    let mut v286: u64 = v1
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v286, v285);
    let mut v288: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v289: u64 = prefix_read_sized::<8>(ctx, v288);
    let mut v290: u64 = v289
        .wrapping_add(4476 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u64 = v291 & (255 as u64);
    let mut v293: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v293, v292);
    let mut v295: u64 = v289
        .wrapping_add(1237 as u64);
    let mut v296: u64 = prefix_read_sized::<1>(ctx, v295);
    let mut v297: u64 = v296 & (255 as u64);
    let mut v298: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v298, v297);
    let mut v300: u64 = v1
        .wrapping_add(18446744073709550528 as u64);
    let mut v301: u64 = prefix_read_sized::<8>(ctx, v300);
    let mut v302: u64 = v301
        .wrapping_add(2299 as u64);
    let mut v303: u64 = prefix_read_sized::<1>(ctx, v302);
    let mut v304: u64 = v303 & (255 as u64);
    let mut v305: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v305, v304);
    let mut v307: u64 = v267
        .wrapping_add(266 as u64);
    let mut v308: u64 = prefix_read_sized::<1>(ctx, v307);
    let mut v309: u64 = v308 & (255 as u64);
    let mut v310: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v310, v309);
    let mut v312: u64 = v65
        .wrapping_add(4036 as u64);
    let mut v313: u64 = prefix_read_sized::<1>(ctx, v312);
    let mut v314: u64 = v313 & (255 as u64);
    let mut v315: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v315, v314);
    let mut v317: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v318: u64 = prefix_read_sized::<8>(ctx, v317);
    let mut v319: u64 = v318
        .wrapping_add(2003 as u64);
    let mut v320: u64 = prefix_read_sized::<1>(ctx, v319);
    let mut v321: u64 = v320 & (255 as u64);
    let mut v322: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v322, v321);
    let mut v324: u64 = v1
        .wrapping_add(18446744073709551328 as u64);
    let mut v325: u64 = prefix_read_sized::<8>(ctx, v324);
    let mut v326: u64 = v325
        .wrapping_add(6107 as u64);
    let mut v327: u64 = prefix_read_sized::<1>(ctx, v326);
    let mut v328: u64 = v53
        .wrapping_add(4074 as u64);
    let mut v329: u64 = prefix_read_sized::<1>(ctx, v328);
    let mut v330: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v331: u64 = prefix_read_sized::<8>(ctx, v330);
    let mut v332: u64 = v331
        .wrapping_add(4089 as u64);
    let mut v333: u64 = prefix_read_sized::<1>(ctx, v332);
    let mut v334: u64 = v333 & (255 as u64);
    let mut v335: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v335, v334);
    let mut v337: u64 = v208
        .wrapping_add(2974 as u64);
    let mut v338: u64 = prefix_read_sized::<1>(ctx, v337);
    let mut v339: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v340: u64 = v238 << 2 as u64;
    let mut v341: u64 = v339.wrapping_add(v340);
    prefix_write_sized::<4>(ctx, v341, v265);
    let mut v343: u64 = v7 & (4294967295 as u64);
    let mut v344: u8 = ((v343 == (953789626 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v345: u64 = v7.wrapping_add(1 as u64);
    let mut v346: u64 = v345 & (4294967295 as u64);
    let mut v347: u64 = v338 & (255 as u64);
    let mut v348: u64 = v329 & (255 as u64);
    let mut v349: u64 = v327 & (255 as u64);
    let mut v350: u64 = v257 & (255 as u64);
    let mut v351: u64 = v251 & (255 as u64);
    let mut v352: u64 = v210 & (255 as u64);
    let mut v353: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v354: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v355: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v356: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v357: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v358: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v359: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v360: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v361: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v362: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v363: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v364: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v365: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v366: u64 = v344 as u64;
    let mut v367: u64 = (if v344 as i32 != 0 {
        7 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v368: u64 = v367.wrapping_add(v5);
    let mut v369: u64 = v368 & (4294967295 as u64);
    let mut v370: u64 = v5.wrapping_add(v366);
    let mut v371: u64 = v370 << 32 as u64;
    let mut v372: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v373: u64 = (v371 as i64 >> 30 as u64)
        as u64;
    let mut v374: u64 = v373.wrapping_add(v372);
    let mut v375: u64 = prefix_read_sized::<4>(ctx, v374);
    let mut v376: u64 = v375 << 32 as u64;
    let mut v377: u64 = (v376 as i64 >> 32 as u64)
        as u64;
    let mut v378: u64 = p1
        .wrapping_add(3047136 as u64);
    let mut v379: u64 = v377.wrapping_add(v378);
    let mut v380: u8 = ((v379 < v377) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v381: u64 = (18446744073706504479 as u64)
        .wrapping_sub(p1);
    let mut v382: u64 = v381 ^ v377;
    let mut v383: u64 = v379 ^ v377;
    let mut v384: u64 = v383 & v382;
    let mut v385: u8 = ((v379 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v386: u8 = v379 as u8;
    let mut v387: u8 = (v386 as u64 >> 4 as u64)
        as u8;
    let mut v388: u8 = v387 ^ v386;
    let mut v389: u8 = (v388 as u64 >> 2 as u64)
        as u8;
    let mut v390: u8 = v389 ^ v388;
    let mut v391: u8 = (v390 as u64 >> 1 as u64)
        as u8;
    let mut v392: u8 = v391 ^ v390;
    *p0 = v379;
    *v365 = v267;
    *v364 = v378;
    *v363 = v289;
    *v362 = v350;
    *v361 = v372;
    *v0 = v1;
    *v2 = v3;
    *v4 = v369;
    *v360 = v347;
    *v6 = v346;
    *v359 = v351;
    *v358 = v334;
    *v357 = v349;
    *v356 = v352;
    *v355 = v348;
    let mut v409: u8 = v392 << 2 as u64;
    let mut v410: u8 = v409 & 4u8;
    let mut v411: u8 = v380;
    let mut v412: u8 = v410 | v411;
    let mut v413: u8 = v412 ^ 4u8;
    let mut v414: u64 = v413 as u64;
    let mut v415: u64 = (if v385 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v416: u64 = v379 >> 56 as u64;
    let mut v417: u64 = v416 & (128 as u64);
    let mut v418: u64 = v384 >> 52 as u64;
    let mut v419: u64 = v418 & (2048 as u64);
    let mut v420: u64 = v417 | v415;
    let mut v421: u64 = v420 | v419;
    let mut v422: u64 = v421 | v414;
    *v354 = v422;
    *v353 = 2245 as u64;
    let mut v425: u64 = v379.wrapping_sub(p1);
    return v425;
}
