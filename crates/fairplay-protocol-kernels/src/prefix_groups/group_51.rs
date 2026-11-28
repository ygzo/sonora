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
pub(crate) unsafe fn temari_spc_key_setup_2f44de(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v3
        .wrapping_add(4294967294 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v26
        .wrapping_add(712016529 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709545472 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709550656 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38
        .wrapping_add(1311160654 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v40);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709544304 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(492595065 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v45);
    let mut v47: u64 = v24
        .wrapping_add(1877919699 as u64);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709544216 as u64);
    prefix_write_sized::<8>(ctx, v49, v48);
    let mut v51: u64 = v28
        .wrapping_add(814561594 as u64);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709545488 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709550896 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(105696391 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v58);
    let mut v60: u64 = v10
        .wrapping_add(18446744073709544312 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(733170409 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v60, v63);
    let mut v65: u64 = v20
        .wrapping_add(721652052 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = v10
        .wrapping_add(18446744073709544320 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v10
        .wrapping_add(18446744073709550952 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(195360023 as u64);
    let mut v72: u64 = v71 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v72);
    let mut v74: u64 = v10
        .wrapping_add(18446744073709550864 as u64);
    let mut v75: u64 = prefix_read_sized::<8>(ctx, v74);
    let mut v76: u64 = v75
        .wrapping_add(1575849030 as u64);
    let mut v77: u64 = v76 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v74, v77);
    let mut v79: u64 = v10
        .wrapping_add(18446744073709550352 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v80
        .wrapping_add(1465495211 as u64);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v79, v82);
    let mut v84: u64 = v10
        .wrapping_add(18446744073709550320 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v85
        .wrapping_add(525317857 as u64);
    let mut v87: u64 = v86 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v84, v87);
    let mut v89: u64 = v10
        .wrapping_add(18446744073709550824 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v90
        .wrapping_add(960096798 as u64);
    let mut v92: u64 = v91 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v89, v92);
    let mut v94: u64 = v10
        .wrapping_add(18446744073709550704 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u64 = v95
        .wrapping_add(1008376329 as u64);
    let mut v97: u64 = v96 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v94, v97);
    let mut v99: u64 = v10
        .wrapping_add(18446744073709550800 as u64);
    let mut v100: u64 = prefix_read_sized::<8>(ctx, v99);
    let mut v101: u64 = v100
        .wrapping_add(1518166312 as u64);
    let mut v102: u64 = v101 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v99, v102);
    let mut v104: u64 = v18
        .wrapping_add(1262722800 as u64);
    let mut v105: u64 = v104 & (4294967295 as u64);
    let mut v106: u64 = v10
        .wrapping_add(18446744073709541552 as u64);
    prefix_write_sized::<8>(ctx, v106, v105);
    let mut v108: u64 = v10
        .wrapping_add(18446744073709544368 as u64);
    let mut v109: u64 = prefix_read_sized::<8>(ctx, v108);
    let mut v110: u64 = v109
        .wrapping_add(763633573 as u64);
    let mut v111: u64 = v110 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v108, v111);
    let mut v113: u64 = v10
        .wrapping_add(18446744073709544288 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u64 = v114
        .wrapping_add(137924866 as u64);
    let mut v116: u64 = v115 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v113, v116);
    let mut v118: u64 = v22
        .wrapping_add(496979880 as u64);
    let mut v119: u64 = v118 & (4294967295 as u64);
    let mut v120: u64 = v10
        .wrapping_add(18446744073709541584 as u64);
    prefix_write_sized::<8>(ctx, v120, v119);
    let mut v122: u64 = v14
        .wrapping_add(898348273 as u64);
    let mut v123: u64 = v122 & (4294967295 as u64);
    let mut v124: u64 = v10
        .wrapping_add(18446744073709541544 as u64);
    prefix_write_sized::<8>(ctx, v124, v123);
    let mut v126: u64 = v10
        .wrapping_add(18446744073709551000 as u64);
    let mut v127: u64 = prefix_read_sized::<4>(ctx, v126);
    let mut v128: u64 = v127 & (1424033058 as u64);
    prefix_write_sized::<4>(ctx, v126, v128);
    let mut v130: u64 = v10
        .wrapping_add(18446744073709550960 as u64);
    let mut v131: u64 = prefix_read_sized::<4>(ctx, v130);
    let mut v132: u64 = v131 & (2622321308 as u64);
    prefix_write_sized::<4>(ctx, v130, v132);
    let mut v134: u64 = v10
        .wrapping_add(18446744073709551024 as u64);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v135 & (985190130 as u64);
    prefix_write_sized::<4>(ctx, v134, v136);
    let mut v138: u64 = v10
        .wrapping_add(18446744073709551080 as u64);
    let mut v139: u64 = prefix_read_sized::<4>(ctx, v138);
    let mut v140: u64 = v139 & (3755839398 as u64);
    prefix_write_sized::<4>(ctx, v138, v140);
    let mut v142: u64 = v10
        .wrapping_add(18446744073709551016 as u64);
    let mut v143: u64 = prefix_read_sized::<4>(ctx, v142);
    let mut v144: u64 = v143 & (1629123188 as u64);
    prefix_write_sized::<4>(ctx, v142, v144);
    let mut v146: u64 = v10
        .wrapping_add(18446744073709551056 as u64);
    let mut v147: u64 = prefix_read_sized::<4>(ctx, v146);
    let mut v148: u64 = v147 & (211392782 as u64);
    prefix_write_sized::<4>(ctx, v146, v148);
    let mut v150: u64 = v10
        .wrapping_add(18446744073709551088 as u64);
    let mut v151: u64 = prefix_read_sized::<4>(ctx, v150);
    let mut v152: u64 = v151 & (1466340352 as u64);
    prefix_write_sized::<4>(ctx, v150, v152);
    let mut v154: u64 = v10
        .wrapping_add(18446744073709551208 as u64);
    let mut v155: u64 = prefix_read_sized::<4>(ctx, v154);
    let mut v156: u64 = v155 & (131752 as u64);
    prefix_write_sized::<4>(ctx, v154, v156);
    let mut v158: u64 = v10
        .wrapping_add(18446744073709551184 as u64);
    let mut v159: u64 = prefix_read_sized::<4>(ctx, v158);
    let mut v160: u64 = v159 & (390720046 as u64);
    prefix_write_sized::<4>(ctx, v158, v160);
    let mut v162: u64 = v10
        .wrapping_add(18446744073709551064 as u64);
    let mut v163: u64 = prefix_read_sized::<4>(ctx, v162);
    let mut v164: u64 = v163 & (3151698060 as u64);
    prefix_write_sized::<4>(ctx, v162, v164);
    let mut v166: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    let mut v167: u64 = prefix_read_sized::<4>(ctx, v166);
    let mut v168: u64 = v167 & (2930990422 as u64);
    prefix_write_sized::<4>(ctx, v166, v168);
    let mut v170: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    let mut v171: u64 = prefix_read_sized::<4>(ctx, v170);
    let mut v172: u64 = v171 & (1050635714 as u64);
    prefix_write_sized::<4>(ctx, v170, v172);
    let mut v174: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    let mut v175: u64 = prefix_read_sized::<4>(ctx, v174);
    let mut v176: u64 = v175 & (1920193596 as u64);
    prefix_write_sized::<4>(ctx, v174, v176);
    let mut v178: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    let mut v179: u64 = prefix_read_sized::<4>(ctx, v178);
    let mut v180: u64 = v179 & (2016752658 as u64);
    prefix_write_sized::<4>(ctx, v178, v180);
    let mut v182: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v183: u64 = prefix_read_sized::<4>(ctx, v182);
    let mut v184: u64 = v183 & (3036332624 as u64);
    prefix_write_sized::<4>(ctx, v182, v184);
    let mut v186: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v187: u64 = prefix_read_sized::<4>(ctx, v186);
    let mut v188: u64 = v187 & (2525445600 as u64);
    prefix_write_sized::<4>(ctx, v186, v188);
    let mut v190: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v191: u64 = prefix_read_sized::<4>(ctx, v190);
    let mut v192: u64 = v191 & (1527267146 as u64);
    prefix_write_sized::<4>(ctx, v190, v192);
    let mut v194: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v195: u64 = prefix_read_sized::<4>(ctx, v194);
    let mut v196: u64 = v195 & (275849732 as u64);
    prefix_write_sized::<4>(ctx, v194, v196);
    let mut v198: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v199: u64 = prefix_read_sized::<4>(ctx, v198);
    let mut v200: u64 = v199 & (993959760 as u64);
    prefix_write_sized::<4>(ctx, v198, v200);
    let mut v202: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v203: u64 = prefix_read_sized::<4>(ctx, v202);
    let mut v204: u64 = v203 & (1796696546 as u64);
    prefix_write_sized::<4>(ctx, v202, v204);
    let mut v206: u64 = v3 << 32 as u64;
    let mut v207: u64 = (v206 as i64 >> 30 as u64)
        as u64;
    let mut v208: u64 = v16.wrapping_add(v207);
    let mut v209: u64 = prefix_read_sized::<4>(ctx, v208);
    let mut v210: u64 = v209 << 32 as u64;
    let mut v211: u64 = (v210 as i64 >> 32 as u64)
        as u64;
    let mut v212: u64 = p1
        .wrapping_add(3097822 as u64);
    let mut v213: u64 = v211.wrapping_add(v212);
    let mut v214: u8 = ((v213 < v212) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v215: u64 = (18446744073706453793 as u64)
        .wrapping_sub(p1);
    let mut v216: u64 = v215 ^ v211;
    let mut v217: u64 = v213 ^ v212;
    let mut v218: u64 = v217 & v216;
    let mut v219: u8 = ((v213 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v220: u8 = v213 as u8;
    let mut v221: u8 = (v220 as u64 >> 4 as u64)
        as u8;
    let mut v222: u8 = v221 ^ v220;
    let mut v223: u8 = (v222 as u64 >> 2 as u64)
        as u8;
    let mut v224: u8 = v223 ^ v222;
    let mut v225: u8 = (v224 as u64 >> 1 as u64)
        as u8;
    let mut v226: u8 = v225 ^ v224;
    let mut v227: u64 = v213.wrapping_sub(p1);
    *p0 = v211;
    *v0 = v1;
    *v2 = v213;
    *v4 = v5;
    *v6 = v32;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = 1892825428 as u64;
    *v15 = v16;
    *v17 = v105;
    *v19 = v66;
    *v21 = v119;
    *v23 = v48;
    *v25 = v34;
    *v27 = v52;
    let mut v244: u8 = v226 << 2 as u64;
    let mut v245: u8 = v244 & 4u8;
    let mut v246: u8 = v214;
    let mut v247: u8 = v245 | v246;
    let mut v248: u8 = v247 ^ 4u8;
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = (if v219 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v251: u64 = v213 >> 56 as u64;
    let mut v252: u64 = v251 & (128 as u64);
    let mut v253: u64 = v218 >> 52 as u64;
    let mut v254: u64 = v253 & (2048 as u64);
    let mut v255: u64 = v252 | v250;
    let mut v256: u64 = v255 | v254;
    let mut v257: u64 = v256 | v249;
    *v29 = v257;
    *v30 = 2245 as u64;
    return v227;
}
pub(crate) unsafe fn temari_spc_key_setup_2f4720(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u64 = v3
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v8, v1);
    let mut v10: u32 = v7 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(3383422560u32);
    let mut v13: u64 = v12 as u64;
    let mut v14: u64 = v13
        .wrapping_mul(2859588109 as u64);
    let mut v15: u64 = v14 >> 44 as u64;
    let mut v16: u32 = v15 as u32;
    let mut v17: u32 = v16.wrapping_mul(4294961144u32);
    let mut v18: u32 = v17.wrapping_add(v12);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v21: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v22: u64 = v21.wrapping_add(v19);
    let mut v23: u64 = prefix_read_sized::<1>(ctx, v22);
    let mut v24: u64 = v23 & (255 as u64);
    let mut v25: u64 = v24 ^ (2147180489 as u64);
    let mut v26: u64 = v23 << 1 as u64;
    let mut v27: u64 = v26 & (502 as u64);
    let mut v28: u64 = v27 ^ (100 as u64);
    let mut v29: u64 = v28.wrapping_add(v25);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(6419u32);
    let mut v32: u32 = v31.wrapping_add(4112872325u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 40 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294958528u32);
    let mut v38: u32 = v37.wrapping_add(v32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v3
        .wrapping_add(18446744073709551520 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        .wrapping_add(1912 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v39 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v3
        .wrapping_add(18446744073709551408 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50
        .wrapping_add(3854 as u64);
    let mut v52: u64 = prefix_read_sized::<1>(ctx, v51);
    let mut v53: u64 = v52 & (255 as u64);
    let mut v54: u64 = v3
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v3
        .wrapping_add(18446744073709551464 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(1965 as u64);
    let mut v59: u64 = prefix_read_sized::<1>(ctx, v58);
    let mut v60: u64 = v59 & (255 as u64);
    let mut v61: u64 = v3
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v61, v60);
    let mut v63: u64 = v3
        .wrapping_add(18446744073709551440 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(5993 as u64);
    let mut v66: u64 = prefix_read_sized::<1>(ctx, v65);
    let mut v67: u64 = v66 & (255 as u64);
    let mut v68: u64 = v3
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v68, v67);
    let mut v70: u32 = v48 as u32;
    let mut v71: u32 = v70 & 255u32;
    let mut v72: u32 = v71 ^ 56u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 294u32;
    let mut v75: u32 = v72.wrapping_add(2836447123u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u32 = v76 ^ 672183967u32;
    let mut v78: u32 = (v70 as u64 >> 8 as u64)
        as u32;
    let mut v79: u32 = v78 & 255u32;
    let mut v80: u32 = v77 << 1 as u64;
    let mut v81: u32 = v79 ^ 202u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 458u32;
    let mut v84: u32 = v80 & 42568u32;
    let mut v85: u32 = v81.wrapping_add(5087973u32);
    let mut v86: u32 = v85.wrapping_sub(v83);
    let mut v87: u32 = v86 ^ 9274081u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 270u32;
    let mut v90: u32 = v77.wrapping_add(4041626404u32);
    let mut v91: u32 = v90.wrapping_sub(v84);
    let mut v92: u32 = v87.wrapping_add(992608391u32);
    let mut v93: u32 = v92.wrapping_sub(v89);
    let mut v94: u32 = (v70 as u64 >> 16 as u64)
        as u32;
    let mut v95: u32 = v94 & 255u32;
    let mut v96: u32 = v95 ^ 178u32;
    let mut v97: u32 = v91 ^ 1910921764u32;
    let mut v98: u32 = v96 << 1 as u64;
    let mut v99: u32 = v98 & 62u32;
    let mut v100: u32 = v97.wrapping_mul(5621u32);
    let mut v101: u32 = v96.wrapping_add(275209759u32);
    let mut v102: u32 = v101.wrapping_sub(v99);
    let mut v103: u32 = v102 ^ 134700566u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v97.wrapping_mul(11242u32);
    let mut v106: u32 = v104 & 545259980u32;
    let mut v107: u32 = v103.wrapping_add(1985480934u32);
    let mut v108: u32 = v107.wrapping_sub(v106);
    let mut v109: u32 = v100 ^ 4108285951u32;
    let mut v110: u64 = v48 >> 24 as u64;
    let mut v111: u32 = v93 ^ 1005199510u32;
    let mut v112: u32 = v111.wrapping_mul(5621u32);
    let mut v113: u32 = v105 & 3921604606u32;
    let mut v114: u32 = v112 ^ 3143496703u32;
    let mut v115: u32 = v111.wrapping_mul(11242u32);
    let mut v116: u32 = v115 & 1992026110u32;
    let mut v117: u32 = v116.wrapping_add(1183499051u32);
    let mut v118: u32 = v117.wrapping_add(v114);
    let mut v119: u32 = v109.wrapping_add(218709803u32);
    let mut v120: u32 = v119.wrapping_add(v113);
    let mut v121: u32 = v108 ^ 1849166002u32;
    let mut v122: u32 = v121.wrapping_mul(5621u32);
    let mut v123: u32 = v122 ^ 4025995763u32;
    let mut v124: u32 = v121.wrapping_mul(11242u32);
    let mut v125: u32 = v124 & 1609540582u32;
    let mut v126: u32 = v123.wrapping_add(300999991u32);
    let mut v127: u32 = v126.wrapping_add(v125);
    let mut v128: u64 = v127 as u64;
    let mut v129: u64 = v128
        .wrapping_mul(2859588109 as u64);
    let mut v130: u64 = v129 >> 44 as u64;
    let mut v131: u64 = v110 & (255 as u64);
    let mut v132: u64 = v131 ^ (77 as u64);
    let mut v133: u64 = v132
        .wrapping_mul(5621 as u64);
    let mut v134: u32 = v130 as u32;
    let mut v135: u32 = v134.wrapping_mul(4294961144u32);
    let mut v136: u64 = v133 ^ (1601678047 as u64);
    let mut v137: u64 = v132
        .wrapping_mul(11242 as u64);
    let mut v138: u64 = v137 & (3102142 as u64);
    let mut v139: u32 = v135.wrapping_add(v127);
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = v138.wrapping_add(v136);
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142.wrapping_add(2725317707u32);
    let mut v144: u64 = v143 as u64;
    let mut v145: u64 = v144
        .wrapping_mul(2859588109 as u64);
    let mut v146: u64 = v145 >> 44 as u64;
    let mut v147: u64 = v3
        .wrapping_add(18446744073709551544 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v148
        .wrapping_add(3118 as u64);
    let mut v150: u64 = prefix_read_sized::<1>(ctx, v149);
    let mut v151: u32 = v146 as u32;
    let mut v152: u32 = v151.wrapping_mul(4294961144u32);
    let mut v153: u32 = v152.wrapping_add(v143);
    let mut v154: u64 = v153 as u64;
    let mut v155: u64 = v118 as u64;
    let mut v156: u64 = v155
        .wrapping_mul(2859588109 as u64);
    let mut v157: u64 = v156 >> 44 as u64;
    let mut v158: u32 = v157 as u32;
    let mut v159: u32 = v158.wrapping_mul(4294961144u32);
    let mut v160: u64 = v21.wrapping_add(v154);
    let mut v161: u64 = prefix_read_sized::<1>(ctx, v160);
    let mut v162: u32 = v161 as u32;
    let mut v163: u32 = v162 & 255u32;
    let mut v164: u32 = v163 ^ 50u32;
    let mut v165: u32 = v159.wrapping_add(v118);
    let mut v166: u64 = v165 as u64;
    let mut v167: u32 = v164 << 1 as u64;
    let mut v168: u32 = v167 & 78u32;
    let mut v169: u32 = v164.wrapping_sub(v168);
    let mut v170: u64 = v120 as u64;
    let mut v171: u64 = v170
        .wrapping_mul(2859588109 as u64);
    let mut v172: u64 = v171 >> 44 as u64;
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173.wrapping_mul(4294961144u32);
    let mut v175: u64 = v21.wrapping_add(v140);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v175);
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v177 & 255u32;
    let mut v179: u32 = v174.wrapping_add(v120);
    let mut v180: u64 = v179 as u64;
    let mut v181: u32 = v169 << 16 as u64;
    let mut v182: u32 = v178 ^ 50u32;
    let mut v183: u64 = v21.wrapping_add(v166);
    let mut v184: u64 = prefix_read_sized::<1>(ctx, v183);
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185 & 255u32;
    let mut v187: u32 = v182 << 1 as u64;
    let mut v188: u32 = v187 & 180u32;
    let mut v189: u32 = v182.wrapping_sub(v188);
    let mut v190: u32 = v189 << 8 as u64;
    let mut v191: u64 = v21.wrapping_add(v180);
    let mut v192: u64 = prefix_read_sized::<1>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193 & 255u32;
    let mut v195: u32 = v181.wrapping_add(2082930688u32);
    let mut v196: u32 = v195 ^ 2082930688u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 980680704u32;
    let mut v199: u32 = v190.wrapping_add(310663680u32);
    let mut v200: u32 = v199 ^ 310663680u32;
    let mut v201: u32 = v196.wrapping_add(1564118580u32);
    let mut v202: u32 = v201.wrapping_sub(v198);
    let mut v203: u32 = v200 << 1 as u64;
    let mut v204: u32 = v203 & 614158336u32;
    let mut v205: u64 = v3
        .wrapping_add(18446744073709551512 as u64);
    let mut v206: u64 = prefix_read_sized::<8>(ctx, v205);
    let mut v207: u64 = v206
        .wrapping_add(539 as u64);
    let mut v208: u64 = prefix_read_sized::<1>(ctx, v207);
    let mut v209: u32 = v200.wrapping_add(1380821205u32);
    let mut v210: u32 = v209.wrapping_sub(v204);
    let mut v211: u32 = v202 ^ 1564118580u32;
    let mut v212: u32 = v210 ^ 1380821205u32;
    let mut v213: u64 = v3
        .wrapping_add(18446744073709551552 as u64);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v215: u64 = v214
        .wrapping_add(5227 as u64);
    let mut v216: u64 = prefix_read_sized::<1>(ctx, v215);
    let mut v217: u32 = v212 | v211;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 1958770828u32;
    let mut v220: u32 = v217.wrapping_add(979385414u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u32 = v186 ^ 50u32;
    let mut v223: u32 = v222 << 1 as u64;
    let mut v224: u32 = v194 ^ 50u32;
    let mut v225: u32 = v223 & 110u32;
    let mut v226: u32 = v222.wrapping_add(1375755063u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u32 = v221 ^ 979385414u32;
    let mut v229: u32 = v227 ^ 1375755063u32;
    let mut v230: u32 = v228 | v229;
    let mut v231: u32 = v224 << 1 as u64;
    let mut v232: u32 = v231 & 192u32;
    let mut v233: u32 = 0u32.wrapping_sub(v232);
    let mut v234: u32 = v230 << 1 as u64;
    let mut v235: u32 = v234 & 2878446u32;
    let mut v236: u32 = v230.wrapping_sub(v235);
    let mut v237: u32 = v10.wrapping_mul(6419u32);
    let mut v238: u32 = v236 << 8 as u64;
    let mut v239: u32 = v238.wrapping_add(368441088u32);
    let mut v240: u32 = v224.wrapping_add(1267805792u32);
    let mut v241: u32 = v240.wrapping_sub(v232);
    let mut v242: u32 = v239 ^ 368441088u32;
    let mut v243: u32 = v242 << 1 as u64;
    let mut v244: u32 = v243 & 949061632u32;
    let mut v245: u32 = v242.wrapping_add(474531025u32);
    let mut v246: u32 = v245.wrapping_sub(v244);
    let mut v247: u32 = v246 ^ 474531025u32;
    let mut v248: u32 = v241 ^ 1267805792u32;
    let mut v249: u32 = v247 | v248;
    let mut v250: u32 = v249 << 1 as u64;
    let mut v251: u32 = v250 & 2615131752u32;
    let mut v252: u32 = v249.wrapping_add(1307565876u32);
    let mut v253: u32 = v252.wrapping_sub(v251);
    let mut v254: u64 = v253 as u64;
    let mut v255: u32 = v237.wrapping_add(452274050u32);
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = v256
        .wrapping_mul(125400505 as u64);
    let mut v258: u64 = v257 >> 40 as u64;
    let mut v259: u64 = v64
        .wrapping_add(4165 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u32 = v258 as u32;
    let mut v262: u32 = v261.wrapping_mul(4294958528u32);
    let mut v263: u32 = v262.wrapping_add(v255);
    let mut v264: u64 = v263 as u64;
    let mut v265: u64 = v3
        .wrapping_add(18446744073709551536 as u64);
    let mut v266: u64 = prefix_read_sized::<8>(ctx, v265);
    let mut v267: u64 = v266
        .wrapping_add(5538 as u64);
    let mut v268: u64 = prefix_read_sized::<1>(ctx, v267);
    let mut v269: u64 = v3
        .wrapping_add(18446744073709551280 as u64);
    let mut v270: u64 = prefix_read_sized::<8>(ctx, v269);
    let mut v271: u64 = v270
        .wrapping_add(4180 as u64);
    let mut v272: u64 = prefix_read_sized::<1>(ctx, v271);
    let mut v273: u64 = v3
        .wrapping_add(18446744073709551368 as u64);
    let mut v274: u64 = prefix_read_sized::<8>(ctx, v273);
    let mut v275: u64 = v274
        .wrapping_add(2405 as u64);
    let mut v276: u64 = prefix_read_sized::<1>(ctx, v275);
    let mut v277: u64 = v264 << 2 as u64;
    let mut v278: u64 = v277.wrapping_add(v45);
    prefix_write_sized::<4>(ctx, v278, v254);
    let mut v280: u64 = prefix_read_sized::<8>(ctx, v8);
    let mut v281: u64 = v7 & (4294967295 as u64);
    let mut v282: u8 = ((v281 == (1892825683 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v283: u64 = v7.wrapping_add(1 as u64);
    let mut v284: u64 = v283 & (4294967295 as u64);
    let mut v285: u64 = v276 & (255 as u64);
    let mut v286: u64 = v272 & (255 as u64);
    let mut v287: u64 = v268 & (255 as u64);
    let mut v288: u64 = v260 & (255 as u64);
    let mut v289: u64 = v233 as u64;
    let mut v290: u64 = v216 & (255 as u64);
    let mut v291: u64 = v208 & (255 as u64);
    let mut v292: u64 = v150 & (255 as u64);
    let mut v293: u64 = v43 & (255 as u64);
    let mut v294: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v295: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v296: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v297: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v298: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v299: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v300: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v301: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v302: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v303: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v304: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v305: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v306: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v307: u64 = (if v282 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v308: u64 = v280.wrapping_add(v307);
    let mut v309: u64 = v308 & (4294967295 as u64);
    let mut v310: u64 = v282 as u64;
    let mut v311: u64 = v280.wrapping_add(v310);
    let mut v312: u64 = v311 << 32 as u64;
    let mut v313: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v314: u64 = (v312 as i64 >> 30 as u64)
        as u64;
    let mut v315: u64 = v313.wrapping_add(v314);
    let mut v316: u64 = prefix_read_sized::<4>(ctx, v315);
    let mut v317: u64 = v316 << 32 as u64;
    let mut v318: u64 = (v317 as i64 >> 32 as u64)
        as u64;
    let mut v319: u64 = p1
        .wrapping_add(3098400 as u64);
    let mut v320: u64 = v318.wrapping_add(v319);
    let mut v321: u8 = ((v320 < v318) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v322: u64 = (18446744073706453215 as u64)
        .wrapping_sub(p1);
    let mut v323: u64 = v322 ^ v318;
    let mut v324: u64 = v320 ^ v318;
    let mut v325: u64 = v324 & v323;
    let mut v326: u8 = ((v320 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v327: u8 = v320 as u8;
    let mut v328: u8 = (v327 as u64 >> 4 as u64)
        as u8;
    let mut v329: u8 = v328 ^ v327;
    let mut v330: u8 = (v329 as u64 >> 2 as u64)
        as u8;
    let mut v331: u8 = v330 ^ v329;
    let mut v332: u8 = (v331 as u64 >> 1 as u64)
        as u8;
    let mut v333: u8 = v332 ^ v331;
    *p0 = v320;
    *v306 = v285;
    *v305 = v319;
    *v304 = v288;
    *v0 = v309;
    *v303 = v289;
    *v2 = v3;
    *v4 = v5;
    *v6 = v284;
    *v302 = v293;
    *v301 = v290;
    *v300 = v292;
    *v299 = v45;
    *v298 = v286;
    *v297 = v291;
    *v296 = v287;
    let mut v350: u8 = v333 << 2 as u64;
    let mut v351: u8 = v350 & 4u8;
    let mut v352: u8 = v321;
    let mut v353: u8 = v351 | v352;
    let mut v354: u8 = v353 ^ 4u8;
    let mut v355: u64 = v354 as u64;
    let mut v356: u64 = (if v326 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v357: u64 = v320 >> 56 as u64;
    let mut v358: u64 = v357 & (128 as u64);
    let mut v359: u64 = v325 >> 52 as u64;
    let mut v360: u64 = v359 & (2048 as u64);
    let mut v361: u64 = v358 | v356;
    let mut v362: u64 = v361 | v360;
    let mut v363: u64 = v362 | v355;
    *v295 = v363;
    *v294 = 2245 as u64;
    let mut v366: u64 = v320.wrapping_sub(p1);
    return v366;
}
pub(crate) unsafe fn temari_spc_key_setup_2f4b1b(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v9
        .wrapping_add(18446744073709545472 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551000 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709550656 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709550960 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709544304 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709551024 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = v9
        .wrapping_add(18446744073709544216 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709551080 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709545488 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v9
        .wrapping_add(18446744073709551016 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v57.wrapping_sub(v59);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = v9
        .wrapping_add(18446744073709550896 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v9
        .wrapping_add(18446744073709551056 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v68);
    let mut v70: u64 = v9
        .wrapping_add(18446744073709544312 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v9
        .wrapping_add(18446744073709551088 as u64);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v70, v75);
    let mut v77: u64 = v9
        .wrapping_add(18446744073709544320 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v9
        .wrapping_add(18446744073709551208 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v78.wrapping_sub(v80);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v77, v82);
    let mut v84: u64 = v9
        .wrapping_add(18446744073709550952 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v9
        .wrapping_add(18446744073709551184 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v85.wrapping_sub(v87);
    let mut v89: u64 = v88 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v84, v89);
    let mut v91: u64 = v9
        .wrapping_add(18446744073709550864 as u64);
    let mut v92: u64 = prefix_read_sized::<8>(ctx, v91);
    let mut v93: u64 = v9
        .wrapping_add(18446744073709551064 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v92.wrapping_sub(v94);
    let mut v96: u64 = v95 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v91, v96);
    let mut v98: u64 = v9
        .wrapping_add(18446744073709550352 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v9
        .wrapping_add(18446744073709551104 as u64);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v99.wrapping_sub(v101);
    let mut v103: u64 = v102 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v103);
    let mut v105: u64 = v9
        .wrapping_add(18446744073709550320 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u64 = v9
        .wrapping_add(18446744073709551048 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v106.wrapping_sub(v108);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v105, v110);
    let mut v112: u64 = v9
        .wrapping_add(18446744073709550824 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v113.wrapping_sub(v115);
    let mut v117: u64 = v116 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v112, v117);
    let mut v119: u64 = v9
        .wrapping_add(18446744073709550704 as u64);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v121: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v122: u64 = prefix_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v120.wrapping_sub(v122);
    let mut v124: u64 = v123 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v119, v124);
    let mut v126: u64 = v9
        .wrapping_add(18446744073709550800 as u64);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v126);
    let mut v128: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v129: u64 = prefix_read_sized::<4>(ctx, v128);
    let mut v130: u64 = v127.wrapping_sub(v129);
    let mut v131: u64 = v130 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v126, v131);
    let mut v133: u64 = v9
        .wrapping_add(18446744073709541552 as u64);
    let mut v134: u64 = prefix_read_sized::<8>(ctx, v133);
    let mut v135: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v136: u64 = prefix_read_sized::<4>(ctx, v135);
    let mut v137: u64 = v134.wrapping_sub(v136);
    let mut v138: u64 = v137 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v133, v138);
    let mut v140: u64 = v9
        .wrapping_add(18446744073709544368 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v143: u64 = prefix_read_sized::<4>(ctx, v142);
    let mut v144: u64 = v141.wrapping_sub(v143);
    let mut v145: u64 = v144 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v140, v145);
    let mut v147: u64 = v9
        .wrapping_add(18446744073709544288 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v150: u64 = prefix_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v148.wrapping_sub(v150);
    let mut v152: u64 = v151 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v147, v152);
    let mut v154: u64 = v9
        .wrapping_add(18446744073709541584 as u64);
    let mut v155: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v156: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v157: u64 = prefix_read_sized::<4>(ctx, v156);
    let mut v158: u64 = v155.wrapping_sub(v157);
    let mut v159: u64 = v158 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v154, v159);
    let mut v161: u64 = v9
        .wrapping_add(18446744073709541544 as u64);
    let mut v162: u64 = prefix_read_sized::<8>(ctx, v161);
    let mut v163: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v164: u64 = prefix_read_sized::<4>(ctx, v163);
    let mut v165: u64 = v162.wrapping_sub(v164);
    let mut v166: u64 = v165 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v161, v166);
    let mut v168: u32 = v14 as u32;
    let mut v169: u32 = v168 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 354u32;
    let mut v172: u32 = v169.wrapping_sub(v171);
    let mut v173: u32 = v172 << 16 as u64;
    let mut v174: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v175: u64 = prefix_read_sized::<8>(ctx, v174);
    let mut v176: u32 = v175 as u32;
    let mut v177: u32 = v176 ^ 50u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 16777158u32;
    let mut v180: u32 = v177.wrapping_sub(v179);
    let mut v181: u32 = v180 << 8 as u64;
    let mut v182: u32 = v173.wrapping_add(2612068352u32);
    let mut v183: u32 = v182 ^ 2612068352u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 1227096064u32;
    let mut v186: u32 = v183.wrapping_add(613584025u32);
    let mut v187: u32 = v186.wrapping_sub(v185);
    let mut v188: u32 = v181.wrapping_add(934535936u32);
    let mut v189: u32 = v188 ^ 934535936u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 1954927104u32;
    let mut v192: u32 = v189.wrapping_add(977463580u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v187 ^ 613584025u32;
    let mut v195: u32 = v193 ^ 977463580u32;
    let mut v196: u32 = v195 | v194;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 758412474u32;
    let mut v199: u32 = v196.wrapping_add(379206237u32);
    let mut v200: u32 = v199.wrapping_sub(v198);
    let mut v201: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v202: u64 = prefix_read_sized::<8>(ctx, v201);
    let mut v203: u32 = v202 as u32;
    let mut v204: u32 = v203 ^ 50u32;
    let mut v205: u32 = v204 << 1 as u64;
    let mut v206: u32 = v205 & 242u32;
    let mut v207: u32 = v204.wrapping_add(409342841u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u32 = v200 ^ 379206237u32;
    let mut v210: u32 = v208 ^ 409342841u32;
    let mut v211: u32 = v209 | v210;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 592748u32;
    let mut v214: u32 = v211.wrapping_sub(v213);
    let mut v215: u32 = v214 << 8 as u64;
    let mut v216: u32 = v215.wrapping_add(75871744u32);
    let mut v217: u32 = v216 ^ 75871744u32;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 653376512u32;
    let mut v220: u32 = v217.wrapping_add(326688369u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v223: u64 = prefix_read_sized::<8>(ctx, v222);
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224 ^ 50u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 240u32;
    let mut v228: u32 = v225.wrapping_add(858687608u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u64 = v6
        .wrapping_add(4294967294 as u64);
    let mut v231: u64 = v230 & (4294967295 as u64);
    let mut v232: u32 = v221 ^ 326688369u32;
    let mut v233: u32 = v229 ^ 858687608u32;
    let mut v234: u32 = v232 | v233;
    let mut v235: u64 = v234 as u64;
    let mut v236: u64 = v9
        .wrapping_add(18446744073709550672 as u64);
    prefix_write_sized::<8>(ctx, v236, v235);
    let mut v238: u32 = v16 as u32;
    let mut v239: u32 = v238 ^ 50u32;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 132u32;
    let mut v242: u32 = v239.wrapping_sub(v241);
    let mut v243: u32 = v242 << 16 as u64;
    let mut v244: u64 = v18 & (4294967295 as u64);
    let mut v245: u64 = v244 ^ (50 as u64);
    let mut v246: u64 = v245 << 1 as u64;
    let mut v247: u64 = v246 & (4294967190 as u64);
    let mut v248: u64 = v245.wrapping_sub(v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249.wrapping_add(30898891u32);
    let mut v251: u32 = v4 as u32;
    let mut v252: u32 = v251 ^ 50u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 322u32;
    let mut v255: u32 = v252.wrapping_sub(v254);
    let mut v256: u32 = v255 << 8 as u64;
    let mut v257: u32 = v243.wrapping_add(3695312896u32);
    let mut v258: u32 = v257 ^ 3695312896u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 773718016u32;
    let mut v261: u32 = v258.wrapping_add(386921909u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v256.wrapping_add(4628736u32);
    let mut v264: u32 = v263 ^ 4628736u32;
    let mut v265: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v265, v6);
    let mut v267: u32 = v264 << 1 as u64;
    let mut v268: u32 = v267 & 233722880u32;
    let mut v269: u32 = v264.wrapping_add(116861507u32);
    let mut v270: u32 = v269.wrapping_sub(v268);
    let mut v271: u32 = v262 ^ 386921909u32;
    let mut v272: u32 = v270 ^ 116861507u32;
    let mut v273: u32 = v271 | v272;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 3889893362u32;
    let mut v276: u32 = v273.wrapping_add(1944946681u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v23 as u32;
    let mut v279: u32 = v278 ^ 50u32;
    let mut v280: u32 = v278 << 1 as u64;
    let mut v281: u32 = v280 & 256u32;
    let mut v282: u32 = v279.wrapping_add(897801344u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    let mut v284: u32 = v277 ^ 1944946681u32;
    let mut v285: u32 = v283 ^ 897801344u32;
    let mut v286: u32 = v284 | v285;
    let mut v287: u32 = v286 << 1 as u64;
    let mut v288: u32 = v287 & 15998608u32;
    let mut v289: u32 = v286.wrapping_sub(v288);
    let mut v290: u32 = v289 << 8 as u64;
    let mut v291: u32 = v21 as u32;
    let mut v292: u32 = v291 ^ 50u32;
    let mut v293: u32 = v292 << 1 as u64;
    let mut v294: u32 = v293 & 65428u32;
    let mut v295: u32 = v292.wrapping_sub(v294);
    let mut v296: u32 = v295 << 16 as u64;
    let mut v297: u32 = v296.wrapping_add(2076835840u32);
    let mut v298: u32 = v297 ^ 2076835840u32;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 151912448u32;
    let mut v301: u32 = v298.wrapping_add(75974565u32);
    let mut v302: u32 = v301.wrapping_sub(v300);
    let mut v303: u32 = v190 & 2068448256u32;
    let mut v304: u32 = v189.wrapping_add(1034224232u32);
    let mut v305: u32 = v304.wrapping_sub(v303);
    let mut v306: u32 = v302 ^ 75974565u32;
    let mut v307: u32 = v305 ^ 1034224232u32;
    let mut v308: u32 = v307 | v306;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 3326510020u32;
    let mut v311: u32 = v308.wrapping_add(1663255010u32);
    let mut v312: u32 = v311.wrapping_sub(v310);
    let mut v313: u32 = v25 as u32;
    let mut v314: u32 = v313 ^ 50u32;
    let mut v315: u32 = v314 << 1 as u64;
    let mut v316: u32 = v315 & 4294967188u32;
    let mut v317: u32 = v314.wrapping_add(2060544970u32);
    let mut v318: u32 = v317.wrapping_sub(v316);
    let mut v319: u32 = v312 ^ 1663255010u32;
    let mut v320: u32 = v318 ^ 2060544970u32;
    let mut v321: u32 = v319 | v320;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 12356190u32;
    let mut v324: u32 = v321.wrapping_sub(v323);
    let mut v325: u32 = v324 << 8 as u64;
    let mut v326: u32 = v290.wrapping_add(2047821824u32);
    let mut v327: u32 = v326 ^ 2047821824u32;
    let mut v328: u32 = v327 << 1 as u64;
    let mut v329: u32 = v328 & 3807115776u32;
    let mut v330: u32 = v327.wrapping_add(1903558066u32);
    let mut v331: u32 = v330.wrapping_sub(v329);
    let mut v332: u32 = v325.wrapping_add(3729075968u32);
    let mut v333: u32 = v332 ^ 3729075968u32;
    let mut v334: u32 = v333 << 1 as u64;
    let mut v335: u32 = v334 & 3907185152u32;
    let mut v336: u32 = v333.wrapping_add(1953592818u32);
    let mut v337: u32 = v336.wrapping_sub(v335);
    let mut v338: u32 = v331 ^ 1903558066u32;
    let mut v339: u32 = v250 ^ 30898891u32;
    let mut v340: u32 = v338 | v339;
    let mut v341: u64 = v340 as u64;
    let mut v342: u64 = v9
        .wrapping_add(18446744073709544224 as u64);
    prefix_write_sized::<8>(ctx, v342, v341);
    let mut v344: u32 = v1 as u32;
    let mut v345: u32 = v344 ^ 50u32;
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346 & 324u32;
    let mut v348: u32 = v345.wrapping_add(641883810u32);
    let mut v349: u32 = v348.wrapping_sub(v347);
    let mut v350: u32 = v337 ^ 1953592818u32;
    let mut v351: u32 = v349 ^ 641883810u32;
    let mut v352: u32 = v350 | v351;
    let mut v353: u64 = v352 as u64;
    let mut v354: u64 = v9
        .wrapping_add(18446744073709550664 as u64);
    prefix_write_sized::<8>(ctx, v354, v353);
    let mut v356: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v357: u64 = prefix_read_sized::<8>(ctx, v356);
    let mut v358: u64 = v357
        .wrapping_add(4620 as u64);
    let mut v359: u64 = prefix_read_sized::<1>(ctx, v358);
    let mut v360: u32 = v359 as u32;
    let mut v361: u32 = v360 & 255u32;
    let mut v362: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v363: u64 = prefix_read_sized::<8>(ctx, v362);
    let mut v364: u64 = v363
        .wrapping_add(1525 as u64);
    let mut v365: u64 = prefix_read_sized::<1>(ctx, v364);
    let mut v366: u64 = v365 & (255 as u64);
    let mut v367: u64 = v9
        .wrapping_add(18446744073709551440 as u64);
    let mut v368: u64 = prefix_read_sized::<8>(ctx, v367);
    let mut v369: u64 = v368
        .wrapping_add(3892 as u64);
    let mut v370: u64 = prefix_read_sized::<1>(ctx, v369);
    let mut v371: u32 = v370 as u32;
    let mut v372: u32 = v371 & 255u32;
    let mut v373: u32 = v372 ^ 50u32;
    let mut v374: u32 = v373 << 1 as u64;
    let mut v375: u32 = v374 & 40u32;
    let mut v376: u32 = v373.wrapping_add(1964814100u32);
    let mut v377: u32 = v376.wrapping_sub(v375);
    let mut v378: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v379: u64 = prefix_read_sized::<8>(ctx, v378);
    let mut v380: u64 = v379
        .wrapping_add(228 as u64);
    let mut v381: u64 = prefix_read_sized::<1>(ctx, v380);
    let mut v382: u32 = v381 as u32;
    let mut v383: u32 = v382 & 255u32;
    let mut v384: u32 = v383 ^ 50u32;
    let mut v385: u32 = v384 << 1 as u64;
    let mut v386: u32 = v385 & 204u32;
    let mut v387: u32 = v384.wrapping_sub(v386);
    let mut v388: u32 = v387 << 16 as u64;
    let mut v389: u32 = v361 ^ 50u32;
    let mut v390: u32 = v389 << 1 as u64;
    let mut v391: u32 = v390 & 60u32;
    let mut v392: u32 = v389.wrapping_sub(v391);
    let mut v393: u32 = v392 << 8 as u64;
    let mut v394: u32 = v388.wrapping_add(761659392u32);
    let mut v395: u32 = v394 ^ 761659392u32;
    let mut v396: u32 = v395 << 1 as u64;
    let mut v397: u32 = v396 & 197656576u32;
    let mut v398: u32 = v395.wrapping_add(98842663u32);
    let mut v399: u32 = v398.wrapping_sub(v397);
    let mut v400: u32 = v393.wrapping_add(2342395392u32);
    let mut v401: u32 = v400 ^ 2342395392u32;
    let mut v402: u32 = v401 << 1 as u64;
    let mut v403: u32 = v402 & 2043826176u32;
    let mut v404: u32 = v401.wrapping_add(1021913104u32);
    let mut v405: u32 = v404.wrapping_sub(v403);
    let mut v406: u32 = v399 ^ 98842663u32;
    let mut v407: u32 = v405 ^ 1021913104u32;
    let mut v408: u32 = v406 | v407;
    let mut v409: u32 = v408 << 1 as u64;
    let mut v410: u32 = v409 & 1666849562u32;
    let mut v411: u32 = v408.wrapping_add(833424781u32);
    let mut v412: u32 = v411.wrapping_sub(v410);
    let mut v413: u32 = v412 ^ 833424781u32;
    let mut v414: u32 = v377 ^ 1964814100u32;
    let mut v415: u32 = v413 | v414;
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 13536746u32;
    let mut v418: u32 = v415.wrapping_sub(v417);
    let mut v419: u32 = v418 << 8 as u64;
    let mut v420: u64 = v9
        .wrapping_add(18446744073709550624 as u64);
    let mut v421: u64 = prefix_read_sized::<8>(ctx, v420);
    let mut v422: u64 = v421
        .wrapping_add(6031 as u64);
    let mut v423: u64 = prefix_read_sized::<1>(ctx, v422);
    let mut v424: u64 = v423 & (255 as u64);
    let mut v425: u32 = v419.wrapping_add(1732703488u32);
    let mut v426: u32 = v425 ^ 1732703488u32;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 3976966656u32;
    let mut v429: u32 = v426.wrapping_add(1988483515u32);
    let mut v430: u32 = v429.wrapping_sub(v428);
    let mut v431: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v432: u64 = prefix_read_sized::<8>(ctx, v431);
    let mut v433: u64 = v432
        .wrapping_add(1017 as u64);
    let mut v434: u64 = prefix_read_sized::<1>(ctx, v433);
    let mut v435: u32 = v434 as u32;
    let mut v436: u32 = v435 & 255u32;
    let mut v437: u64 = v363
        .wrapping_add(2352 as u64);
    let mut v438: u64 = prefix_read_sized::<1>(ctx, v437);
    let mut v439: u32 = v438 as u32;
    let mut v440: u32 = v439 & 255u32;
    let mut v441: u32 = v436 ^ 50u32;
    let mut v442: u32 = v441 << 1 as u64;
    let mut v443: u32 = v442 & 170u32;
    let mut v444: u32 = v441.wrapping_sub(v443);
    let mut v445: u32 = v444 << 16 as u64;
    let mut v446: u32 = v440 ^ 50u32;
    let mut v447: u32 = v440 << 1 as u64;
    let mut v448: u32 = v447 & 264u32;
    let mut v449: u32 = v446.wrapping_sub(v448);
    let mut v450: u32 = v449 << 8 as u64;
    let mut v451: u32 = v445.wrapping_add(777322496u32);
    let mut v452: u32 = v451 ^ 777322496u32;
    let mut v453: u32 = v452 << 1 as u64;
    let mut v454: u32 = v453 & 311033856u32;
    let mut v455: u32 = v452.wrapping_add(1229299450u32);
    let mut v456: u32 = v455.wrapping_sub(v454);
    let mut v457: u32 = v450.wrapping_add(3131933696u32);
    let mut v458: u32 = v457 ^ 3131933696u32;
    let mut v459: u32 = v458 << 1 as u64;
    let mut v460: u32 = v459 & 104964608u32;
    let mut v461: u32 = v458.wrapping_add(52482460u32);
    let mut v462: u32 = v461.wrapping_sub(v460);
    let mut v463: u32 = v456 ^ 1229299450u32;
    let mut v464: u32 = v462 ^ 52482460u32;
    let mut v465: u32 = v464 | v463;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 898782162u32;
    let mut v468: u32 = v465.wrapping_add(449391081u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v471: u64 = prefix_read_sized::<8>(ctx, v470);
    let mut v472: u64 = v471
        .wrapping_add(3361 as u64);
    let mut v473: u64 = prefix_read_sized::<1>(ctx, v472);
    let mut v474: u32 = v473 as u32;
    let mut v475: u32 = v474 & 255u32;
    let mut v476: u32 = v475 ^ 50u32;
    let mut v477: u32 = v476 << 1 as u64;
    let mut v478: u32 = v477 & 298u32;
    let mut v479: u32 = v476.wrapping_add(610117781u32);
    let mut v480: u32 = v479.wrapping_sub(v478);
    let mut v481: u32 = v469 ^ 449391081u32;
    let mut v482: u32 = v480 ^ 610117781u32;
    let mut v483: u32 = v481 | v482;
    let mut v484: u32 = v483 << 1 as u64;
    let mut v485: u32 = v484 & 4443462u32;
    let mut v486: u32 = v483.wrapping_sub(v485);
    let mut v487: u32 = v486 << 8 as u64;
    let mut v488: u32 = v487.wrapping_add(568763136u32);
    let mut v489: u32 = v488 ^ 568763136u32;
    let mut v490: u32 = v489 & 1739029760u32;
    let mut v491: u32 = v488 & 4096u32;
    let mut v492: u32 = v490 ^ v491;
    let mut v493: u32 = v489.wrapping_add(1739025715u32);
    let mut v494: u32 = v492 << 1 as u64;
    let mut v495: u32 = v493.wrapping_sub(v494);
    let mut v496: u64 = v366 ^ (50 as u64);
    let mut v497: u64 = v496 << 1 as u64;
    let mut v498: u64 = v497 & (94 as u64);
    let mut v499: u64 = v496.wrapping_sub(v498);
    let mut v500: u32 = v499 as u32;
    let mut v501: u32 = v500.wrapping_add(1659155759u32);
    let mut v502: u32 = v430 ^ 1988483515u32;
    let mut v503: u32 = v501 ^ 1659155759u32;
    let mut v504: u32 = v502 | v503;
    let mut v505: u64 = v504 as u64;
    let mut v506: u64 = v424 ^ (50 as u64);
    let mut v507: u64 = v506 << 1 as u64;
    let mut v508: u64 = v507 & (454 as u64);
    let mut v509: u64 = v506.wrapping_sub(v508);
    let mut v510: u32 = v509 as u32;
    let mut v511: u32 = v510.wrapping_add(1131729379u32);
    let mut v512: u32 = v495 ^ 1739025715u32;
    let mut v513: u32 = v511 ^ 1131729379u32;
    let mut v514: u32 = v512 | v513;
    let mut v515: u64 = v514 as u64;
    let mut v516: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v517: u64 = prefix_read_sized::<8>(ctx, v516);
    let mut v518: u64 = v517
        .wrapping_add(3998 as u64);
    let mut v519: u64 = prefix_read_sized::<1>(ctx, v518);
    let mut v520: u64 = v519 & (255 as u64);
    let mut v521: u64 = v517
        .wrapping_add(4643 as u64);
    let mut v522: u64 = prefix_read_sized::<1>(ctx, v521);
    let mut v523: u32 = v522 as u32;
    let mut v524: u32 = v523 & 255u32;
    let mut v525: u64 = v421
        .wrapping_add(2185 as u64);
    let mut v526: u64 = prefix_read_sized::<1>(ctx, v525);
    let mut v527: u32 = v526 as u32;
    let mut v528: u32 = v527 & 255u32;
    let mut v529: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v530: u64 = prefix_read_sized::<8>(ctx, v529);
    let mut v531: u64 = v530
        .wrapping_add(2147 as u64);
    let mut v532: u64 = prefix_read_sized::<1>(ctx, v531);
    let mut v533: u32 = v532 as u32;
    let mut v534: u32 = v533 & 255u32;
    let mut v535: u32 = v524 ^ 50u32;
    let mut v536: u32 = v524 << 1 as u64;
    let mut v537: u32 = v536 & 274u32;
    let mut v538: u32 = v535.wrapping_sub(v537);
    let mut v539: u32 = v538 << 16 as u64;
    let mut v540: u32 = v534 ^ 50u32;
    let mut v541: u32 = v540 << 1 as u64;
    let mut v542: u32 = v541 & 54u32;
    let mut v543: u32 = v540.wrapping_sub(v542);
    let mut v544: u32 = v543 << 8 as u64;
    let mut v545: u32 = v539.wrapping_add(4203282432u32);
    let mut v546: u32 = v545 ^ 4203282432u32;
    let mut v547: u32 = v546 << 1 as u64;
    let mut v548: u32 = v547 & 988413952u32;
    let mut v549: u32 = v546.wrapping_add(494271053u32);
    let mut v550: u32 = v549.wrapping_sub(v548);
    let mut v551: u32 = v544.wrapping_add(1941314304u32);
    let mut v552: u32 = v551 ^ 1941314304u32;
    let mut v553: u32 = v552 << 1 as u64;
    let mut v554: u32 = v553 & 46744064u32;
    let mut v555: u32 = v552.wrapping_add(23372048u32);
    let mut v556: u32 = v555.wrapping_sub(v554);
    let mut v557: u32 = v550 ^ 494271053u32;
    let mut v558: u32 = v556 ^ 23372048u32;
    let mut v559: u32 = v558 | v557;
    let mut v560: u32 = v559 << 1 as u64;
    let mut v561: u32 = v560 & 1196317602u32;
    let mut v562: u32 = v559.wrapping_add(1671900625u32);
    let mut v563: u32 = v562.wrapping_sub(v561);
    let mut v564: u32 = v528 ^ 50u32;
    let mut v565: u32 = v564 << 1 as u64;
    let mut v566: u32 = v565 & 204u32;
    let mut v567: u32 = v564.wrapping_add(775879782u32);
    let mut v568: u32 = v567.wrapping_sub(v566);
    let mut v569: u32 = v563 ^ 1671900625u32;
    let mut v570: u32 = v568 ^ 775879782u32;
    let mut v571: u32 = v569 | v570;
    let mut v572: u32 = v571 << 1 as u64;
    let mut v573: u32 = v572 & 14936176u32;
    let mut v574: u32 = v571.wrapping_sub(v573);
    let mut v575: u32 = v574 << 8 as u64;
    let mut v576: u32 = v575.wrapping_add(1911830528u32);
    let mut v577: u32 = v576 ^ 1911830528u32;
    let mut v578: u32 = v577 << 1 as u64;
    let mut v579: u32 = v578 & 1823396864u32;
    let mut v580: u32 = v577.wrapping_add(911698627u32);
    let mut v581: u32 = v580.wrapping_sub(v579);
    let mut v582: u64 = v520 ^ (50 as u64);
    let mut v583: u64 = v520 << 1 as u64;
    let mut v584: u64 = v583 & (272 as u64);
    let mut v585: u64 = v582.wrapping_sub(v584);
    let mut v586: u32 = v585 as u32;
    let mut v587: u32 = v586.wrapping_add(1164466568u32);
    let mut v588: u32 = v581 ^ 911698627u32;
    let mut v589: u32 = v587 ^ 1164466568u32;
    let mut v590: u32 = v588 | v589;
    let mut v591: u64 = v590 as u64;
    let mut v592: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v593: u64 = prefix_read_sized::<8>(ctx, v592);
    let mut v594: u64 = v593
        .wrapping_add(5174 as u64);
    let mut v595: u64 = prefix_read_sized::<1>(ctx, v594);
    let mut v596: u64 = v595 & (255 as u64);
    let mut v597: u64 = v596 ^ (50 as u64);
    let mut v598: u64 = v597 << 1 as u64;
    let mut v599: u64 = v598 & (126 as u64);
    let mut v600: u64 = v597.wrapping_sub(v599);
    let mut v601: u32 = v600 as u32;
    let mut v602: u32 = v601.wrapping_add(271678271u32);
    let mut v603: u64 = v9
        .wrapping_add(18446744073709551008 as u64);
    let mut v604: u64 = prefix_read_sized::<8>(ctx, v603);
    let mut v605: u64 = v604
        .wrapping_add(2314 as u64);
    let mut v606: u64 = prefix_read_sized::<1>(ctx, v605);
    let mut v607: u32 = v606 as u32;
    let mut v608: u32 = v607 & 255u32;
    let mut v609: u64 = v357
        .wrapping_add(979 as u64);
    let mut v610: u64 = prefix_read_sized::<1>(ctx, v609);
    let mut v611: u32 = v610 as u32;
    let mut v612: u32 = v611 & 255u32;
    let mut v613: u32 = v612 ^ 50u32;
    let mut v614: u32 = v613 << 1 as u64;
    let mut v615: u32 = v614 & 216u32;
    let mut v616: u32 = v613.wrapping_sub(v615);
    let mut v617: u32 = v616 << 8 as u64;
    let mut v618: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    let mut v619: u64 = prefix_read_sized::<8>(ctx, v618);
    let mut v620: u64 = v619
        .wrapping_add(1290 as u64);
    let mut v621: u64 = prefix_read_sized::<1>(ctx, v620);
    let mut v622: u32 = v621 as u32;
    let mut v623: u32 = v622 & 255u32;
    let mut v624: u32 = v623 ^ 50u32;
    let mut v625: u32 = v624 << 1 as u64;
    let mut v626: u32 = v625 & 106u32;
    let mut v627: u32 = v624.wrapping_sub(v626);
    let mut v628: u32 = v627 << 16 as u64;
    let mut v629: u32 = v628.wrapping_add(942997504u32);
    let mut v630: u32 = v629 ^ 942997504u32;
    let mut v631: u32 = v630 << 1 as u64;
    let mut v632: u32 = v631 & 2005401600u32;
    let mut v633: u32 = v630.wrapping_add(2076490837u32);
    let mut v634: u32 = v633.wrapping_sub(v632);
    let mut v635: u32 = v617.wrapping_add(2052877312u32);
    let mut v636: u32 = v635 ^ 2052877312u32;
    let mut v637: u32 = v636 << 1 as u64;
    let mut v638: u32 = v637 & 1494040064u32;
    let mut v639: u32 = v636.wrapping_add(1820761909u32);
    let mut v640: u32 = v639.wrapping_sub(v638);
    let mut v641: u32 = v634 ^ 2076490837u32;
    let mut v642: u32 = v640 ^ 1820761909u32;
    let mut v643: u32 = v641 | v642;
    let mut v644: u32 = v643 << 1 as u64;
    let mut v645: u32 = v644 & 2618199382u32;
    let mut v646: u32 = v643.wrapping_add(1309099691u32);
    let mut v647: u32 = v646.wrapping_sub(v645);
    let mut v648: u32 = v608 ^ 50u32;
    let mut v649: u32 = v608 << 1 as u64;
    let mut v650: u32 = v649 & 392u32;
    let mut v651: u32 = v648.wrapping_add(889840836u32);
    let mut v652: u32 = v651.wrapping_sub(v650);
    let mut v653: u32 = v647 ^ 1309099691u32;
    let mut v654: u32 = v652 ^ 889840836u32;
    let mut v655: u32 = v653 | v654;
    let mut v656: u32 = v655 << 1 as u64;
    let mut v657: u32 = v656 & 1060888u32;
    let mut v658: u32 = v655.wrapping_sub(v657);
    let mut v659: u32 = v658 << 8 as u64;
    let mut v660: u32 = v659.wrapping_add(2283277312u32);
    let mut v661: u32 = v660 ^ 2283277312u32;
    let mut v662: u32 = v661 << 1 as u64;
    let mut v663: u32 = v662 & 2574200320u32;
    let mut v664: u32 = v661.wrapping_add(1287100391u32);
    let mut v665: u32 = v664.wrapping_sub(v663);
    let mut v666: u64 = v9
        .wrapping_add(18446744073709551280 as u64);
    let mut v667: u64 = prefix_read_sized::<8>(ctx, v666);
    let mut v668: u64 = v667
        .wrapping_add(5849 as u64);
    let mut v669: u64 = prefix_read_sized::<1>(ctx, v668);
    let mut v670: u64 = v517
        .wrapping_add(4127 as u64);
    let mut v671: u64 = prefix_read_sized::<1>(ctx, v670);
    let mut v672: u32 = v671 as u32;
    let mut v673: u32 = v672 & 255u32;
    let mut v674: u32 = v669 as u32;
    let mut v675: u32 = v674 << 16 as u64;
    let mut v676: u32 = v675 & 16711680u32;
    let mut v677: u32 = v676 ^ 4291624960u32;
    let mut v678: u32 = v673 ^ 50u32;
    let mut v679: u32 = v678 << 1 as u64;
    let mut v680: u32 = v679 & 422u32;
    let mut v681: u32 = v678.wrapping_sub(v680);
    let mut v682: u32 = v681 << 8 as u64;
    let mut v683: u32 = v677.wrapping_add(721420288u32);
    let mut v684: u32 = v683 ^ 721354752u32;
    let mut v685: u32 = v684 << 1 as u64;
    let mut v686: u32 = v685 & 28573696u32;
    let mut v687: u32 = v684.wrapping_add(601516202u32);
    let mut v688: u32 = v687.wrapping_sub(v686);
    let mut v689: u32 = v682.wrapping_add(2966147840u32);
    let mut v690: u32 = v689 ^ 2966147840u32;
    let mut v691: u32 = v690 << 1 as u64;
    let mut v692: u32 = v691 & 162253312u32;
    let mut v693: u32 = v690.wrapping_add(81126836u32);
    let mut v694: u32 = v693.wrapping_sub(v692);
    let mut v695: u32 = v688 ^ 601516202u32;
    let mut v696: u32 = v694 ^ 81126836u32;
    let mut v697: u32 = v696 | v695;
    let mut v698: u32 = v697 << 1 as u64;
    let mut v699: u32 = v698 & 708717908u32;
    let mut v700: u32 = v697.wrapping_add(1428100778u32);
    let mut v701: u32 = v700.wrapping_sub(v699);
    let mut v702: u64 = v530
        .wrapping_add(46 as u64);
    let mut v703: u64 = prefix_read_sized::<1>(ctx, v702);
    let mut v704: u32 = v703 as u32;
    let mut v705: u32 = v704 & 255u32;
    let mut v706: u32 = v705 ^ 50u32;
    let mut v707: u32 = v706 << 1 as u64;
    let mut v708: u32 = v707 & 92u32;
    let mut v709: u32 = v706.wrapping_add(629123118u32);
    let mut v710: u32 = v709.wrapping_sub(v708);
    let mut v711: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v712: u64 = prefix_read_sized::<8>(ctx, v711);
    let mut v713: u64 = v712
        .wrapping_add(4256 as u64);
    let mut v714: u64 = prefix_read_sized::<1>(ctx, v713);
    let mut v715: u64 = v714 & (255 as u64);
    let mut v716: u32 = v701 ^ 1428100778u32;
    let mut v717: u32 = v710 ^ 629123118u32;
    let mut v718: u32 = v716 | v717;
    let mut v719: u32 = v718 << 1 as u64;
    let mut v720: u32 = v719 & 913662u32;
    let mut v721: u32 = v718.wrapping_sub(v720);
    let mut v722: u32 = v721 << 8 as u64;
    let mut v723: u32 = v665 ^ 1287100391u32;
    let mut v724: u32 = v602 ^ 271678271u32;
    let mut v725: u32 = v723 | v724;
    let mut v726: u64 = v725 as u64;
    let mut v727: u32 = v722.wrapping_add(116948736u32);
    let mut v728: u32 = v727 ^ 116948736u32;
    let mut v729: u32 = v728 << 1 as u64;
    let mut v730: u32 = v729 & 4151801856u32;
    let mut v731: u32 = v728.wrapping_add(2075901012u32);
    let mut v732: u32 = v731.wrapping_sub(v730);
    let mut v733: u64 = v715 ^ (50 as u64);
    let mut v734: u64 = v733 << 1 as u64;
    let mut v735: u64 = v734 & (318 as u64);
    let mut v736: u64 = v733.wrapping_sub(v735);
    let mut v737: u32 = v736 as u32;
    let mut v738: u32 = v737.wrapping_add(1065531807u32);
    let mut v739: u32 = v732 ^ 2075901012u32;
    let mut v740: u32 = v738 ^ 1065531807u32;
    let mut v741: u32 = v739 | v740;
    let mut v742: u64 = v741 as u64;
    let mut v743: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v744: u64 = prefix_read_sized::<8>(ctx, v743);
    let mut v745: u64 = v744
        .wrapping_add(1639 as u64);
    let mut v746: u64 = prefix_read_sized::<1>(ctx, v745);
    let mut v747: u32 = v746 as u32;
    let mut v748: u32 = v747 & 255u32;
    let mut v749: u32 = v748 ^ 50u32;
    let mut v750: u32 = v749 << 1 as u64;
    let mut v751: u32 = v750 & 6u32;
    let mut v752: u32 = v749.wrapping_sub(v751);
    let mut v753: u32 = v752 << 16 as u64;
    let mut v754: u64 = v619
        .wrapping_add(3596 as u64);
    let mut v755: u64 = prefix_read_sized::<1>(ctx, v754);
    let mut v756: u32 = v755 as u32;
    let mut v757: u32 = v756 & 255u32;
    let mut v758: u32 = v757 ^ 50u32;
    let mut v759: u32 = v758 << 1 as u64;
    let mut v760: u32 = v759 & 120u32;
    let mut v761: u32 = v758.wrapping_sub(v760);
    let mut v762: u32 = v761 << 8 as u64;
    let mut v763: u32 = v753.wrapping_add(2147680256u32);
    let mut v764: u32 = v763 ^ 2147680256u32;
    let mut v765: u32 = v763 << 1 as u64;
    let mut v766: u32 = v765 & 477102080u32;
    let mut v767: u32 = v762.wrapping_add(1584872448u32);
    let mut v768: u32 = v767 ^ 1584872448u32;
    let mut v769: u32 = v768 << 1 as u64;
    let mut v770: u32 = v769 & 1782614016u32;
    let mut v771: u32 = v768.wrapping_add(891307262u32);
    let mut v772: u32 = v771.wrapping_sub(v770);
    let mut v773: u64 = prefix_read_sized::<8>(ctx, v362);
    let mut v774: u64 = v773
        .wrapping_add(1510 as u64);
    let mut v775: u64 = prefix_read_sized::<1>(ctx, v774);
    let mut v776: u32 = v775 as u32;
    let mut v777: u32 = v776 & 255u32;
    let mut v778: u32 = v764.wrapping_add(238613883u32);
    let mut v779: u32 = v778.wrapping_sub(v766);
    let mut v780: u32 = v779 ^ 238613883u32;
    let mut v781: u32 = v772 ^ 891307262u32;
    let mut v782: u32 = v781 | v780;
    let mut v783: u32 = v782 << 1 as u64;
    let mut v784: u32 = v783 & 1732237820u32;
    let mut v785: u32 = v782.wrapping_add(866118910u32);
    let mut v786: u32 = v785.wrapping_sub(v784);
    let mut v787: u32 = v777 ^ 50u32;
    let mut v788: u32 = v787 << 1 as u64;
    let mut v789: u32 = v788 & 226u32;
    let mut v790: u32 = v787.wrapping_add(2114366577u32);
    let mut v791: u32 = v790.wrapping_sub(v789);
    let mut v792: u64 = v9
        .wrapping_add(18446744073709551416 as u64);
    let mut v793: u64 = prefix_read_sized::<8>(ctx, v792);
    let mut v794: u64 = v793
        .wrapping_add(3065 as u64);
    let mut v795: u64 = prefix_read_sized::<1>(ctx, v794);
    let mut v796: u64 = v795 & (255 as u64);
    let mut v797: u64 = v796 ^ (50 as u64);
    let mut v798: u32 = v786 ^ 866118910u32;
    let mut v799: u32 = v791 ^ 2114366577u32;
    let mut v800: u32 = v798 | v799;
    let mut v801: u32 = v800 << 1 as u64;
    let mut v802: u32 = v801 & 6507946u32;
    let mut v803: u32 = v800.wrapping_sub(v802);
    let mut v804: u32 = v803 << 8 as u64;
    let mut v805: u32 = v804.wrapping_add(833017088u32);
    let mut v806: u32 = v805 ^ 833017088u32;
    let mut v807: u64 = v806 as u64;
    let mut v808: u64 = prefix_read_sized::<4>(ctx, v265);
    let mut v809: u64 = v808 << 32 as u64;
    let mut v810: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v811: u64 = (v809 as i64 >> 30 as u64)
        as u64;
    let mut v812: u64 = v811.wrapping_add(v810);
    let mut v813: u64 = prefix_read_sized::<4>(ctx, v812);
    let mut v814: u64 = v813 << 32 as u64;
    let mut v815: u64 = (v814 as i64 >> 32 as u64)
        as u64;
    let mut v816: u64 = p1
        .wrapping_add(3099419 as u64);
    let mut v817: u64 = v816.wrapping_add(v815);
    let mut v818: u64 = v9
        .wrapping_add(18446744073709542984 as u64);
    prefix_write_sized::<8>(ctx, v818, v807);
    let mut v820: u32 = v806 << 1 as u64;
    let mut v821: u32 = v820 & 832692736u32;
    let mut v822: u64 = v821 as u64;
    let mut v823: u64 = prefix_read_sized::<8>(ctx, v236);
    let mut v824: u32 = v823 as u32;
    let mut v825: u32 = v824 << 1 as u64;
    let mut v826: u32 = v825 ^ v824;
    let mut v827: u8 = ((v825 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v828: u8 = v825 as u8;
    let mut v829: u8 = (v828 as u64 >> 4 as u64)
        as u8;
    let mut v830: u8 = v829 ^ v828;
    let mut v831: u8 = (v830 as u64 >> 2 as u64)
        as u8;
    let mut v832: u8 = v831 ^ v830;
    let mut v833: u8 = (v832 as u64 >> 1 as u64)
        as u8;
    let mut v834: u8 = v833 ^ v832;
    let mut v835: u64 = v825 as u64;
    prefix_write_sized::<4>(ctx, v58, v835);
    let mut v837: u64 = prefix_read_sized::<8>(ctx, v342);
    let mut v838: u64 = v837 << 1 as u64;
    let mut v839: u64 = v838 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v65, v839);
    let mut v841: u64 = prefix_read_sized::<8>(ctx, v354);
    let mut v842: u64 = v841 << 1 as u64;
    let mut v843: u64 = v842 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v72, v843);
    let mut v845: u64 = v9
        .wrapping_add(18446744073709544400 as u64);
    prefix_write_sized::<8>(ctx, v845, v505);
    let mut v847: u32 = v504 << 1 as u64;
    let mut v848: u64 = v847 as u64;
    prefix_write_sized::<4>(ctx, v79, v848);
    let mut v850: u32 = v514 << 1 as u64;
    let mut v851: u64 = v850 as u64;
    prefix_write_sized::<4>(ctx, v86, v851);
    let mut v853: u64 = v9
        .wrapping_add(18446744073709544384 as u64);
    prefix_write_sized::<8>(ctx, v853, v591);
    let mut v855: u32 = v590 << 1 as u64;
    let mut v856: u64 = v855 as u64;
    prefix_write_sized::<4>(ctx, v93, v856);
    let mut v858: u64 = v9
        .wrapping_add(18446744073709544296 as u64);
    prefix_write_sized::<8>(ctx, v858, v726);
    let mut v860: u32 = v725 << 1 as u64;
    let mut v861: u64 = v860 as u64;
    prefix_write_sized::<4>(ctx, v100, v861);
    let mut v863: u64 = v9
        .wrapping_add(18446744073709544240 as u64);
    prefix_write_sized::<8>(ctx, v863, v742);
    let mut v865: u32 = v741 << 1 as u64;
    let mut v866: u64 = v865 as u64;
    prefix_write_sized::<4>(ctx, v107, v866);
    let mut v868: u64 = v9
        .wrapping_add(18446744073709544336 as u64);
    prefix_write_sized::<8>(ctx, v868, v797);
    let mut v870: u64 = v797 << 1 as u64;
    let mut v871: u64 = p1
        .wrapping_add(3102432 as u64);
    let mut v872: u64 = v817.wrapping_sub(p1);
    *p0 = 1048242072 as u64;
    *v0 = v817;
    *v2 = v231;
    *v3 = v797;
    *v5 = v807;
    *v7 = v742;
    *v8 = v9;
    *v10 = v11;
    *v12 = v822;
    *v13 = v870;
    *v15 = v871;
    *v17 = v810;
    *v19 = v515;
    *v20 = v837;
    *v22 = v591;
    *v24 = v593;
    let mut v889: u64 = v823 >> 31 as u64;
    let mut v890: u64 = v889 & (1 as u64);
    let mut v891: u8 = v834 << 2 as u64;
    let mut v892: u8 = v891 & 4u8;
    let mut v893: u8 = v892 ^ 4u8;
    let mut v894: u64 = v893 as u64;
    let mut v895: u64 = (if v827 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v896: u32 = (v825 as u64 >> 24 as u64)
        as u32;
    let mut v897: u32 = v896 & 128u32;
    let mut v898: u64 = v897 as u64;
    let mut v899: u32 = (v826 as u64 >> 20 as u64)
        as u32;
    let mut v900: u32 = v899 & 2048u32;
    let mut v901: u64 = v900 as u64;
    let mut v902: u64 = v895 | v890;
    let mut v903: u64 = v902 | v898;
    let mut v904: u64 = v903 | v901;
    let mut v905: u64 = v904 | v894;
    *v26 = v905;
    *v27 = 2245 as u64;
    return v872;
}
pub(crate) unsafe fn temari_spc_key_setup_2f56e0(ctx: *mut super::prefix_context, 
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
    let mut v23: u32 = v0 as u32;
    let mut v24: u32 = v23.wrapping_mul(6419u32);
    let mut v25: u32 = v24.wrapping_add(1584108662u32);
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
    let mut v39: u32 = v24.wrapping_add(1567624670u32);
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
    let mut v51: u8 = ((v50 == (1048242327 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v24 as u64;
    let mut v55: u64 = v2 & (4294967295 as u64);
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: u64 = (if v51 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v2);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v51 as u64;
    let mut v66: u64 = v2.wrapping_add(v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v14.wrapping_add(v68);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v12);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v12 ^ v72;
    let mut v76: u64 = v75
        ^ (18446744073709551615 as u64);
    let mut v77: u64 = v73 ^ v72;
    let mut v78: u64 = v77 & v76;
    let mut v79: u8 = ((v73 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v80: u8 = v73 as u8;
    let mut v81: u8 = (v80 as u64 >> 4 as u64) as u8;
    let mut v82: u8 = v81 ^ v80;
    let mut v83: u8 = (v82 as u64 >> 2 as u64) as u8;
    let mut v84: u8 = v83 ^ v82;
    let mut v85: u8 = (v84 as u64 >> 1 as u64) as u8;
    let mut v86: u8 = v85 ^ v84;
    *p0 = v53;
    *v61 = v55;
    *v1 = v64;
    *v60 = v73;
    *v59 = v34;
    *v58 = v54;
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
    let mut v103: u8 = v86 << 2 as u64;
    let mut v104: u8 = v103 & 4u8;
    let mut v105: u8 = v74;
    let mut v106: u8 = v104 | v105;
    let mut v107: u8 = v106 ^ 4u8;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = (if v79 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v110: u64 = v73 >> 56 as u64;
    let mut v111: u64 = v110 & (128 as u64);
    let mut v112: u64 = v78 >> 52 as u64;
    let mut v113: u64 = v112 & (2048 as u64);
    let mut v114: u64 = v111 | v109;
    let mut v115: u64 = v114 | v113;
    let mut v116: u64 = v115 | v108;
    *v57 = v116;
    *v56 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2f575a(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4294967288 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709550672 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(984073462 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v35);
    let mut v37: u64 = v24
        .wrapping_add(132537765 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709544224 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709550664 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(2127678941 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709544400 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(1531718695 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v49);
    let mut v51: u64 = v22
        .wrapping_add(1943346403 as u64);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709541496 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709544384 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(1298455686 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v58);
    let mut v60: u64 = v10
        .wrapping_add(18446744073709544296 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(1603332001 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v60, v63);
    let mut v65: u64 = v10
        .wrapping_add(18446744073709544240 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v66
        .wrapping_add(3324451 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v65, v68);
    let mut v70: u64 = v16 & (42 as u64);
    let mut v71: u64 = v10
        .wrapping_add(18446744073709544336 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v10
        .wrapping_add(18446744073709542984 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74.wrapping_sub(v14);
    let mut v76: u64 = v75
        .wrapping_add(3016302051 as u64);
    let mut v77: u64 = v76 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v77);
    let mut v79: u64 = v10
        .wrapping_add(18446744073709551016 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & (1968146924 as u64);
    prefix_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709551056 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & (265075530 as u64);
    prefix_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v10
        .wrapping_add(18446744073709551088 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (4255357882 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v10
        .wrapping_add(18446744073709551208 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v92 & (3063437390 as u64);
    prefix_write_sized::<4>(ctx, v91, v93);
    let mut v95: u64 = v10
        .wrapping_add(18446744073709551184 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v96 & (3886692806 as u64);
    prefix_write_sized::<4>(ctx, v95, v97);
    let mut v99: u64 = v10
        .wrapping_add(18446744073709551064 as u64);
    let mut v100: u64 = prefix_read_sized::<4>(ctx, v99);
    let mut v101: u64 = v100 & (2596911372 as u64);
    prefix_write_sized::<4>(ctx, v99, v101);
    let mut v103: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v105: u64 = v104 & (3206664002 as u64);
    prefix_write_sized::<4>(ctx, v103, v105);
    let mut v107: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108 & (6648902 as u64);
    prefix_write_sized::<4>(ctx, v107, v109);
    let mut v111: u64 = v72.wrapping_sub(v70);
    let mut v112: u64 = v111
        .wrapping_add(549364757 as u64);
    let mut v113: u64 = v112 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v113);
    let mut v115: u64 = v3 << 32 as u64;
    let mut v116: u64 = (v115 as i64 >> 30 as u64)
        as u64;
    let mut v117: u64 = v20.wrapping_add(v116);
    let mut v118: u64 = prefix_read_sized::<4>(ctx, v117);
    let mut v119: u64 = v118 << 32 as u64;
    let mut v120: u64 = (v119 as i64 >> 32 as u64)
        as u64;
    let mut v121: u64 = p1
        .wrapping_add(3102554 as u64);
    let mut v122: u64 = v120.wrapping_add(v121);
    let mut v123: u8 = ((v122 < v121) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v124: u64 = (18446744073706449061 as u64)
        .wrapping_sub(p1);
    let mut v125: u64 = v124 ^ v120;
    let mut v126: u64 = v122 ^ v121;
    let mut v127: u64 = v126 & v125;
    let mut v128: u8 = ((v122 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v129: u8 = v122 as u8;
    let mut v130: u8 = (v129 as u64 >> 4 as u64)
        as u8;
    let mut v131: u8 = v130 ^ v129;
    let mut v132: u8 = (v131 as u64 >> 2 as u64)
        as u8;
    let mut v133: u8 = v132 ^ v131;
    let mut v134: u8 = (v133 as u64 >> 1 as u64)
        as u8;
    let mut v135: u8 = v134 ^ v133;
    let mut v136: u64 = v122.wrapping_sub(p1);
    *p0 = v68;
    *v0 = v1;
    *v2 = v120;
    *v4 = v122;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = 139276722 as u64;
    *v15 = v70;
    *v17 = v18;
    *v19 = v20;
    *v21 = v113;
    *v23 = v77;
    *v25 = v31;
    *v26 = v27;
    let mut v153: u8 = v135 << 2 as u64;
    let mut v154: u8 = v153 & 4u8;
    let mut v155: u8 = v123;
    let mut v156: u8 = v154 | v155;
    let mut v157: u8 = v156 ^ 4u8;
    let mut v158: u64 = v157 as u64;
    let mut v159: u64 = (if v128 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v160: u64 = v122 >> 56 as u64;
    let mut v161: u64 = v160 & (128 as u64);
    let mut v162: u64 = v127 >> 52 as u64;
    let mut v163: u64 = v162 & (2048 as u64);
    let mut v164: u64 = v161 | v159;
    let mut v165: u64 = v164 | v163;
    let mut v166: u64 = v165 | v158;
    *v28 = v166;
    *v29 = 2245 as u64;
    return v136;
}
pub(crate) unsafe fn temari_spc_key_setup_2f5890(ctx: *mut super::prefix_context, 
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
    let mut v10: u64 = *v9;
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
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u32 = v10 as u32;
    let mut v23: u32 = v22.wrapping_mul(5621u32);
    let mut v24: u32 = v23.wrapping_add(3130754666u32);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v25
        .wrapping_mul(2859588109 as u64);
    let mut v27: u64 = v26 >> 44 as u64;
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28.wrapping_mul(4294961144u32);
    let mut v30: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u32 = v29.wrapping_add(v24);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v31.wrapping_add(v33);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36 & 255u32;
    let mut v38: u32 = v37 ^ 3738171341u32;
    let mut v39: u32 = v37 << 1 as u64;
    let mut v40: u32 = v39 ^ 100u32;
    let mut v41: u32 = v40.wrapping_add(v38);
    let mut v42: u32 = v41.wrapping_mul(5621u32);
    let mut v43: u32 = v42.wrapping_add(3029582262u32);
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v44
        .wrapping_mul(2859588109 as u64);
    let mut v46: u64 = v45 >> 44 as u64;
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = v47.wrapping_mul(4294961144u32);
    let mut v49: u32 = v22.wrapping_mul(6419u32);
    let mut v50: u32 = v49.wrapping_add(3667102344u32);
    let mut v51: u32 = v48.wrapping_add(v43);
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v50 as u64;
    let mut v54: u64 = v53
        .wrapping_mul(125400505 as u64);
    let mut v55: u64 = v54 >> 40 as u64;
    let mut v56: u32 = v55 as u32;
    let mut v57: u32 = v56.wrapping_mul(4294958528u32);
    let mut v58: u64 = v31.wrapping_add(v52);
    let mut v59: u64 = prefix_read_sized::<1>(ctx, v58);
    let mut v60: u64 = v59 & (255 as u64);
    let mut v61: u32 = v57.wrapping_add(v50);
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v62 << 2 as u64;
    let mut v66: u64 = v65.wrapping_add(v64);
    prefix_write_sized::<4>(ctx, v66, 1307565876 as u64);
    let mut v68: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(4203 as u64);
    let mut v71: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v72: u64 = v71 & (255 as u64);
    let mut v73: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u64 = v6
        .wrapping_add(18446744073709551416 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v76
        .wrapping_add(2898 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u64 = v78 & (255 as u64);
    let mut v80: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v80, v79);
    let mut v82: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(3596 as u64);
    let mut v85: u64 = prefix_read_sized::<1>(ctx, v84);
    let mut v86: u64 = v85 & (255 as u64);
    let mut v87: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v87, v86);
    let mut v89: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v90.wrapping_add(99 as u64);
    let mut v92: u64 = prefix_read_sized::<1>(ctx, v91);
    let mut v93: u64 = v92 & (255 as u64);
    let mut v94: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v94, v93);
    let mut v96: u64 = v6
        .wrapping_add(18446744073709551400 as u64);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v98: u64 = v97
        .wrapping_add(2390 as u64);
    let mut v99: u64 = prefix_read_sized::<1>(ctx, v98);
    let mut v100: u64 = v99 & (255 as u64);
    let mut v101: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v101, v100);
    let mut v103: u64 = v19
        .wrapping_add(5902 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u64 = v104 & (255 as u64);
    let mut v106: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v106, v105);
    let mut v108: u8 = v59 as u8;
    let mut v109: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v110: u64 = v109
        .wrapping_add(5163 as u64);
    let mut v111: u64 = prefix_read_sized::<1>(ctx, v110);
    let mut v112: u64 = v59 & (1 as u64);
    let mut v113: u8 = ((v112 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v114: u64 = v83
        .wrapping_add(2716 as u64);
    let mut v115: u64 = prefix_read_sized::<1>(ctx, v114);
    let mut v116: u64 = v115 & (255 as u64);
    let mut v117: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v117, v116);
    let mut v119: u32 = v111 as u32;
    let mut v120: u32 = v119 & 255u32;
    let mut v121: u32 = v120 ^ 50u32;
    let mut v122: u32 = (if v113 as i32 != 0 {
        0 as u64
    } else {
        v121 as u64
    }) as u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 104u32;
    let mut v125: u32 = v122.wrapping_add(1307565876u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u64 = v126 as u64;
    let mut v128: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v129: u64 = prefix_read_sized::<8>(ctx, v128);
    let mut v130: u64 = v129
        .wrapping_add(5022 as u64);
    let mut v131: u64 = prefix_read_sized::<1>(ctx, v130);
    let mut v132: u64 = v131 & (255 as u64);
    let mut v133: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v133, v132);
    let mut v135: u64 = v83
        .wrapping_add(3103 as u64);
    let mut v136: u64 = prefix_read_sized::<1>(ctx, v135);
    let mut v137: u64 = v136 & (255 as u64);
    let mut v138: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v138, v137);
    let mut v140: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v141
        .wrapping_add(1146 as u64);
    let mut v143: u64 = prefix_read_sized::<1>(ctx, v142);
    let mut v144: u64 = v143 & (255 as u64);
    let mut v145: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v145, v144);
    let mut v147: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v148
        .wrapping_add(1419 as u64);
    let mut v150: u64 = prefix_read_sized::<1>(ctx, v149);
    let mut v151: u64 = v150 & (255 as u64);
    let mut v152: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v152, v151);
    let mut v154: u64 = v90
        .wrapping_add(1457 as u64);
    let mut v155: u64 = prefix_read_sized::<1>(ctx, v154);
    let mut v156: u64 = v155 & (255 as u64);
    let mut v157: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v157, v156);
    let mut v159: u64 = v129
        .wrapping_add(5318 as u64);
    let mut v160: u64 = prefix_read_sized::<1>(ctx, v159);
    let mut v161: u64 = v160 & (255 as u64);
    let mut v162: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v163: u64 = prefix_read_sized::<8>(ctx, v162);
    let mut v164: u64 = v163
        .wrapping_add(5538 as u64);
    let mut v165: u64 = prefix_read_sized::<1>(ctx, v164);
    let mut v166: u64 = v165 & (255 as u64);
    let mut v167: u64 = v6
        .wrapping_add(18446744073709551424 as u64);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v167);
    let mut v169: u64 = v168
        .wrapping_add(5462 as u64);
    let mut v170: u64 = prefix_read_sized::<1>(ctx, v169);
    let mut v171: u64 = v170 & (255 as u64);
    let mut v172: u64 = v19
        .wrapping_add(4916 as u64);
    let mut v173: u64 = prefix_read_sized::<1>(ctx, v172);
    let mut v174: u64 = v173 & (255 as u64);
    let mut v175: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v176: u64 = v175.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v176, v127);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v179: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v180: u64 = v179
        .wrapping_add(4632 as u64);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u8 = v108 ^ 50u8;
    let mut v183: u64 = v178 ^ v181;
    let mut v184: u64 = v183 ^ (47 as u64);
    let mut v185: u64 = v178 ^ (29 as u64);
    let mut v186: u8 = v182 & 2u8;
    let mut v187: u8 = ((v186 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v188: u64 = if v187 as i32 != 0 { v185 } else { v184 };
    let mut v189: u32 = v188 as u32;
    let mut v190: u32 = v189 & 255u32;
    let mut v191: u32 = v190 ^ 41u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 104u32;
    let mut v194: u32 = v191.wrapping_add(1307565876u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u64 = v195 as u64;
    let mut v197: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v198: u64 = v197.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v198, v196);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v202: u64 = v201
        .wrapping_add(4101 as u64);
    let mut v203: u64 = prefix_read_sized::<1>(ctx, v202);
    let mut v204: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v205: u64 = prefix_read_sized::<8>(ctx, v204);
    let mut v206: u64 = v200 ^ v203;
    let mut v207: u64 = v206 ^ (47 as u64);
    let mut v208: u64 = v200 ^ (29 as u64);
    let mut v209: u8 = v108 & 4u8;
    let mut v210: u8 = ((v209 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v211: u64 = if v210 as i32 != 0 { v208 } else { v207 };
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 & 255u32;
    let mut v214: u32 = v213 ^ 41u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 104u32;
    let mut v217: u32 = v214.wrapping_add(1307565876u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u64 = v218 as u64;
    let mut v220: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v221: u64 = v220.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v221, v219);
    let mut v223: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v224: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v225: u64 = v224
        .wrapping_add(3570 as u64);
    let mut v226: u64 = prefix_read_sized::<1>(ctx, v225);
    let mut v227: u64 = v223 ^ v226;
    let mut v228: u64 = v227 ^ (47 as u64);
    let mut v229: u64 = v223 ^ (29 as u64);
    let mut v230: u8 = v108 & 8u8;
    let mut v231: u8 = ((v230 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v232: u64 = if v231 as i32 != 0 { v229 } else { v228 };
    let mut v233: u32 = v232 as u32;
    let mut v234: u32 = v233 & 255u32;
    let mut v235: u32 = v234 ^ 41u32;
    let mut v236: u32 = v235 << 1 as u64;
    let mut v237: u32 = v236 & 104u32;
    let mut v238: u32 = v235.wrapping_add(1307565876u32);
    let mut v239: u32 = v238.wrapping_sub(v237);
    let mut v240: u64 = v239 as u64;
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v242: u64 = v241.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v242, v240);
    let mut v244: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v245: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v246: u64 = v245
        .wrapping_add(3039 as u64);
    let mut v247: u64 = prefix_read_sized::<1>(ctx, v246);
    let mut v248: u64 = v244 ^ v247;
    let mut v249: u64 = v248 ^ (47 as u64);
    let mut v250: u64 = v244 ^ (29 as u64);
    let mut v251: u8 = v182 & 16u8;
    let mut v252: u8 = ((v251 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v253: u64 = if v252 as i32 != 0 { v250 } else { v249 };
    let mut v254: u32 = v253 as u32;
    let mut v255: u32 = v254 & 255u32;
    let mut v256: u32 = v255 ^ 41u32;
    let mut v257: u32 = v256 << 1 as u64;
    let mut v258: u32 = v257 & 104u32;
    let mut v259: u32 = v256.wrapping_add(1307565876u32);
    let mut v260: u32 = v259.wrapping_sub(v258);
    let mut v261: u64 = v260 as u64;
    let mut v262: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v263: u64 = v262.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v263, v261);
    let mut v265: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v266: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v267: u64 = v266
        .wrapping_add(2508 as u64);
    let mut v268: u64 = prefix_read_sized::<1>(ctx, v267);
    let mut v269: u64 = v265 ^ v268;
    let mut v270: u64 = v269 ^ (47 as u64);
    let mut v271: u64 = v265 ^ (29 as u64);
    let mut v272: u8 = v182 & 32u8;
    let mut v273: u8 = ((v272 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v274: u64 = if v273 as i32 != 0 { v271 } else { v270 };
    let mut v275: u32 = v274 as u32;
    let mut v276: u32 = v275 & 255u32;
    let mut v277: u32 = v276 ^ 41u32;
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 104u32;
    let mut v280: u32 = v277.wrapping_add(1307565876u32);
    let mut v281: u32 = v280.wrapping_sub(v279);
    let mut v282: u64 = v281 as u64;
    let mut v283: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v284: u64 = v283.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v284, v282);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v287: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v288: u64 = v287
        .wrapping_add(1977 as u64);
    let mut v289: u64 = prefix_read_sized::<1>(ctx, v288);
    let mut v290: u64 = v286 & (255 as u64);
    let mut v291: u64 = v290 ^ (29 as u64);
    let mut v292: u8 = v108 & 64u8;
    let mut v293: u8 = v292.wrapping_mul(3u8);
    let mut v294: u64 = v293 as u64;
    let mut v295: u8 = ((v292 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v296: u64 = v286 ^ v289;
    let mut v297: u64 = v296 ^ (47 as u64);
    let mut v298: u64 = if v295 as i32 != 0 { v291 } else { v297 };
    let mut v299: u32 = v298 as u32;
    let mut v300: u32 = v299 & 255u32;
    let mut v301: u32 = v300 ^ 41u32;
    let mut v302: u32 = v301 << 1 as u64;
    let mut v303: u32 = v302 & 104u32;
    let mut v304: u32 = v301.wrapping_add(1307565876u32);
    let mut v305: u32 = v304.wrapping_sub(v303);
    let mut v306: u64 = v305 as u64;
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v308: u64 = v307.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v308, v306);
    let mut v310: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v311: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v312: u64 = v311
        .wrapping_add(1446 as u64);
    let mut v313: u64 = prefix_read_sized::<1>(ctx, v312);
    let mut v314: u64 = v310 ^ v313;
    let mut v315: u64 = v314 ^ (47 as u64);
    let mut v316: u64 = v310 ^ (29 as u64);
    let mut v317: u8 = (((v108 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v318: u64 = if v317 as i32 != 0 { v315 } else { v316 };
    let mut v319: u32 = v318 as u32;
    let mut v320: u32 = v319 & 255u32;
    let mut v321: u32 = v320 ^ 41u32;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 104u32;
    let mut v324: u32 = v321.wrapping_add(1307565876u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u64 = v325 as u64;
    let mut v327: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v328: u64 = v327.wrapping_add(v65);
    prefix_write_sized::<4>(ctx, v328, v326);
    let mut v330: u64 = v10 & (4294967295 as u64);
    let mut v331: u8 = ((v330 == (139276977 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v332: u64 = v10.wrapping_add(1 as u64);
    let mut v333: u64 = v332 & (4294967295 as u64);
    let mut v334: u64 = v331 as u64;
    let mut v335: u64 = (if v331 as i32 != 0 {
        17 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v336: u64 = v335.wrapping_add(v17);
    let mut v337: u64 = v336 & (4294967295 as u64);
    let mut v338: u64 = v17.wrapping_add(v334);
    let mut v339: u64 = v338 << 32 as u64;
    let mut v340: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v341: u64 = (v339 as i64 >> 30 as u64)
        as u64;
    let mut v342: u64 = v340.wrapping_add(v341);
    let mut v343: u64 = prefix_read_sized::<4>(ctx, v342);
    let mut v344: u64 = v343 << 32 as u64;
    let mut v345: u64 = (v344 as i64 >> 32 as u64)
        as u64;
    let mut v346: u64 = p1
        .wrapping_add(3102864 as u64);
    let mut v347: u64 = v345.wrapping_add(v346);
    let mut v348: u8 = ((v347 < v345) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v349: u64 = (18446744073706448751 as u64)
        .wrapping_sub(p1);
    let mut v350: u64 = v349 ^ v345;
    let mut v351: u64 = v347 ^ v345;
    let mut v352: u64 = v351 & v350;
    let mut v353: u8 = ((v347 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v354: u8 = v347 as u8;
    let mut v355: u8 = (v354 as u64 >> 4 as u64)
        as u8;
    let mut v356: u8 = v355 ^ v354;
    let mut v357: u8 = (v356 as u64 >> 2 as u64)
        as u8;
    let mut v358: u8 = v357 ^ v356;
    let mut v359: u8 = (v358 as u64 >> 1 as u64)
        as u8;
    let mut v360: u8 = v359 ^ v358;
    *p0 = v347;
    *v0 = v291;
    *v1 = v346;
    *v2 = v327;
    *v3 = v311;
    *v4 = v294;
    *v5 = v6;
    *v7 = v8;
    *v9 = v333;
    *v11 = v171;
    *v12 = v166;
    *v13 = v161;
    *v14 = v60;
    *v15 = v174;
    *v16 = v337;
    *v18 = v205;
    let mut v377: u8 = v360 << 2 as u64;
    let mut v378: u8 = v377 & 4u8;
    let mut v379: u8 = v348;
    let mut v380: u8 = v378 | v379;
    let mut v381: u8 = v380 ^ 4u8;
    let mut v382: u64 = v381 as u64;
    let mut v383: u64 = (if v353 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v384: u64 = v347 >> 56 as u64;
    let mut v385: u64 = v384 & (128 as u64);
    let mut v386: u64 = v352 >> 52 as u64;
    let mut v387: u64 = v386 & (2048 as u64);
    let mut v388: u64 = v385 | v383;
    let mut v389: u64 = v388 | v387;
    let mut v390: u64 = v389 | v382;
    *v20 = v390;
    *v21 = 2245 as u64;
    let mut v393: u64 = v347.wrapping_sub(p1);
    return v393;
}
pub(crate) unsafe fn temari_spc_key_setup_2f5c7c(ctx: *mut super::prefix_context, 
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v6
        .wrapping_add(18446744073709550672 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v6
        .wrapping_add(18446744073709551016 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v6
        .wrapping_add(18446744073709544224 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v6
        .wrapping_add(18446744073709551056 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v33.wrapping_sub(v35);
    let mut v37: u64 = v36 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v37);
    let mut v39: u64 = v6
        .wrapping_add(18446744073709550664 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v6
        .wrapping_add(18446744073709551088 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v40.wrapping_sub(v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v44);
    let mut v46: u64 = v6
        .wrapping_add(18446744073709544400 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v6
        .wrapping_add(18446744073709551208 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v47.wrapping_sub(v49);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v51);
    let mut v53: u64 = v6
        .wrapping_add(18446744073709541496 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v6
        .wrapping_add(18446744073709551184 as u64);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v54.wrapping_sub(v56);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v58);
    let mut v60: u64 = v6
        .wrapping_add(18446744073709544384 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v6
        .wrapping_add(18446744073709551064 as u64);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v61.wrapping_sub(v63);
    let mut v65: u64 = v64 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v60, v65);
    let mut v67: u64 = v6
        .wrapping_add(18446744073709544296 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v6
        .wrapping_add(18446744073709551104 as u64);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v68.wrapping_sub(v70);
    let mut v72: u64 = v71 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v67, v72);
    let mut v74: u64 = v6
        .wrapping_add(18446744073709544240 as u64);
    let mut v75: u64 = prefix_read_sized::<8>(ctx, v74);
    let mut v76: u64 = v6
        .wrapping_add(18446744073709551048 as u64);
    let mut v77: u64 = prefix_read_sized::<4>(ctx, v76);
    let mut v78: u64 = v75.wrapping_sub(v77);
    let mut v79: u64 = v78 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v74, v79);
    let mut v81: u32 = v15 as u32;
    let mut v82: u32 = v81 ^ 50u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v83 & 76u32;
    let mut v85: u32 = v82.wrapping_sub(v84);
    let mut v86: u32 = v13 as u32;
    let mut v87: u32 = v86 ^ 50u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 80u32;
    let mut v90: u32 = v87.wrapping_sub(v89);
    let mut v91: u32 = v85 << 16 as u64;
    let mut v92: u32 = v91.wrapping_add(2921725952u32);
    let mut v93: u32 = v92 ^ 2921725952u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 2815557632u32;
    let mut v96: u32 = v93.wrapping_add(1407817166u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = v90 << 8 as u64;
    let mut v99: u32 = v98.wrapping_add(3943770112u32);
    let mut v100: u32 = v99 ^ 3943770112u32;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 2027557888u32;
    let mut v103: u32 = v100.wrapping_add(1013779162u32);
    let mut v104: u32 = v103.wrapping_sub(v102);
    let mut v105: u32 = v97 ^ 1407817166u32;
    let mut v106: u32 = v104 ^ 1013779162u32;
    let mut v107: u32 = v105 | v106;
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108 & 4013898428u32;
    let mut v110: u32 = v107.wrapping_add(2006949214u32);
    let mut v111: u32 = v110.wrapping_sub(v109);
    let mut v112: u32 = v11 as u32;
    let mut v113: u32 = v112 ^ 50u32;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 122u32;
    let mut v116: u32 = v113.wrapping_add(976607805u32);
    let mut v117: u32 = v116.wrapping_sub(v115);
    let mut v118: u32 = v111 ^ 2006949214u32;
    let mut v119: u32 = v117 ^ 976607805u32;
    let mut v120: u32 = v118 | v119;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 9941296u32;
    let mut v123: u32 = v120.wrapping_sub(v122);
    let mut v124: u32 = v123 << 8 as u64;
    let mut v125: u32 = v124.wrapping_add(3419969536u32);
    let mut v126: u32 = v125 ^ 3419969536u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 57105920u32;
    let mut v129: u32 = v126.wrapping_add(28553180u32);
    let mut v130: u32 = v129.wrapping_sub(v128);
    let mut v131: u32 = v18 as u32;
    let mut v132: u32 = v131 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 4294967210u32;
    let mut v135: u32 = v132.wrapping_add(1136051413u32);
    let mut v136: u32 = v135.wrapping_sub(v134);
    let mut v137: u32 = v130 ^ 28553180u32;
    let mut v138: u32 = v136 ^ 1136051413u32;
    let mut v139: u32 = v137 | v138;
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = v6
        .wrapping_add(18446744073709544392 as u64);
    prefix_write_sized::<8>(ctx, v141, v140);
    let mut v143: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    let mut v144: u64 = prefix_read_sized::<8>(ctx, v143);
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v145 ^ 50u32;
    let mut v147: u32 = v146 << 1 as u64;
    let mut v148: u32 = v147 & 188u32;
    let mut v149: u32 = v146.wrapping_add(474161502u32);
    let mut v150: u32 = v149.wrapping_sub(v148);
    let mut v151: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    let mut v152: u64 = prefix_read_sized::<8>(ctx, v151);
    let mut v153: u32 = v152 as u32;
    let mut v154: u32 = v153 ^ 50u32;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 86u32;
    let mut v157: u32 = v154.wrapping_sub(v156);
    let mut v158: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v159: u64 = prefix_read_sized::<8>(ctx, v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160 ^ 50u32;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v162 & 90u32;
    let mut v164: u32 = v161.wrapping_sub(v163);
    let mut v165: u32 = v157 << 16 as u64;
    let mut v166: u32 = v165.wrapping_add(170590208u32);
    let mut v167: u32 = v166 ^ 170590208u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 2847932416u32;
    let mut v170: u32 = v167.wrapping_add(1423991711u32);
    let mut v171: u32 = v170.wrapping_sub(v169);
    let mut v172: u32 = v164 << 8 as u64;
    let mut v173: u32 = v172.wrapping_add(2425761024u32);
    let mut v174: u32 = v173 ^ 2425761024u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 1159858688u32;
    let mut v177: u32 = v174.wrapping_add(982582547u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v171 ^ 1423991711u32;
    let mut v180: u32 = v178 ^ 982582547u32;
    let mut v181: u32 = v180 | v179;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 618539334u32;
    let mut v184: u32 = v181.wrapping_add(309269667u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v185 ^ 309269667u32;
    let mut v187: u32 = v150 ^ 474161502u32;
    let mut v188: u32 = v186 | v187;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 6583124u32;
    let mut v191: u32 = v188.wrapping_sub(v190);
    let mut v192: u32 = v191 << 8 as u64;
    let mut v193: u32 = v192.wrapping_add(2990123520u32);
    let mut v194: u32 = v193 ^ 2990123520u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 2356820992u32;
    let mut v197: u32 = v194.wrapping_add(1178410559u32);
    let mut v198: u32 = v197.wrapping_sub(v196);
    let mut v199: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    let mut v200: u64 = prefix_read_sized::<8>(ctx, v199);
    let mut v201: u64 = v200 & (4294967295 as u64);
    let mut v202: u64 = v201 ^ (50 as u64);
    let mut v203: u64 = v202 << 1 as u64;
    let mut v204: u64 = v203 & (368 as u64);
    let mut v205: u64 = v202.wrapping_sub(v204);
    let mut v206: u32 = v205 as u32;
    let mut v207: u32 = v206.wrapping_add(1073143224u32);
    let mut v208: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    let mut v209: u64 = prefix_read_sized::<8>(ctx, v208);
    let mut v210: u32 = v209 as u32;
    let mut v211: u32 = v210 ^ 50u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 222u32;
    let mut v214: u32 = v211.wrapping_sub(v213);
    let mut v215: u32 = v214 << 16 as u64;
    let mut v216: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    let mut v217: u64 = prefix_read_sized::<8>(ctx, v216);
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = v218 ^ 50u32;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 16777162u32;
    let mut v222: u32 = v219.wrapping_sub(v221);
    let mut v223: u32 = v222 << 8 as u64;
    let mut v224: u32 = v215.wrapping_add(2842624000u32);
    let mut v225: u32 = v224 ^ 2842624000u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 3140878336u32;
    let mut v228: u32 = v225.wrapping_add(1570443954u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u32 = v223.wrapping_add(3153126656u32);
    let mut v231: u32 = v230 ^ 3153126656u32;
    let mut v232: u32 = v231 << 1 as u64;
    let mut v233: u32 = v232 & 3464108032u32;
    let mut v234: u32 = v231.wrapping_add(1732054269u32);
    let mut v235: u32 = v234.wrapping_sub(v233);
    let mut v236: u32 = v229 ^ 1570443954u32;
    let mut v237: u32 = v235 ^ 1732054269u32;
    let mut v238: u32 = v237 | v236;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 3478645058u32;
    let mut v241: u32 = v238.wrapping_add(1739322529u32);
    let mut v242: u32 = v241.wrapping_sub(v240);
    let mut v243: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    let mut v244: u64 = prefix_read_sized::<8>(ctx, v243);
    let mut v245: u32 = v244 as u32;
    let mut v246: u32 = v245 ^ 50u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 98u32;
    let mut v249: u32 = v246.wrapping_add(272566577u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v242 ^ 1739322529u32;
    let mut v252: u32 = v250 ^ 272566577u32;
    let mut v253: u32 = v251 | v252;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 12697640u32;
    let mut v256: u32 = v253.wrapping_sub(v255);
    let mut v257: u32 = v256 << 8 as u64;
    let mut v258: u32 = v257.wrapping_add(3772781568u32);
    let mut v259: u32 = v258 ^ 3772781568u32;
    let mut v260: u32 = v259 << 1 as u64;
    let mut v261: u32 = v260 & 2922092544u32;
    let mut v262: u32 = v259.wrapping_add(1461046481u32);
    let mut v263: u32 = v262.wrapping_sub(v261);
    let mut v264: u32 = v263 ^ 1461046481u32;
    let mut v265: u32 = v207 ^ 1073143224u32;
    let mut v266: u32 = v264 | v265;
    let mut v267: u64 = v266 as u64;
    let mut v268: u64 = v6
        .wrapping_add(18446744073709550728 as u64);
    prefix_write_sized::<8>(ctx, v268, v267);
    let mut v270: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v271: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v272: u32 = v271 as u32;
    let mut v273: u32 = v272 ^ 50u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 214u32;
    let mut v276: u32 = v273.wrapping_add(2074055019u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v198 ^ 1178410559u32;
    let mut v279: u32 = v277 ^ 2074055019u32;
    let mut v280: u32 = v278 | v279;
    let mut v281: u64 = v280 as u64;
    let mut v282: u64 = v6
        .wrapping_add(18446744073709550856 as u64);
    prefix_write_sized::<8>(ctx, v282, v281);
    let mut v284: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v285: u64 = prefix_read_sized::<8>(ctx, v284);
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = v286 ^ 50u32;
    let mut v288: u32 = v287 << 1 as u64;
    let mut v289: u32 = v288 & 52u32;
    let mut v290: u32 = v287.wrapping_sub(v289);
    let mut v291: u32 = v290 << 16 as u64;
    let mut v292: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v293: u64 = prefix_read_sized::<8>(ctx, v292);
    let mut v294: u32 = v293 as u32;
    let mut v295: u32 = v294 ^ 50u32;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 = v296 & 262u32;
    let mut v298: u32 = v295.wrapping_sub(v297);
    let mut v299: u32 = v298 << 8 as u64;
    let mut v300: u32 = v291.wrapping_add(1041891328u32);
    let mut v301: u32 = v300 ^ 1041891328u32;
    let mut v302: u32 = v301 & 2147352576u32;
    let mut v303: u32 = v300 & 1084489728u32;
    let mut v304: u32 = v302 ^ v303;
    let mut v305: u32 = v301.wrapping_add(1062910542u32);
    let mut v306: u32 = v304 << 1 as u64;
    let mut v307: u32 = v305.wrapping_sub(v306);
    let mut v308: u32 = v299.wrapping_add(2499838720u32);
    let mut v309: u32 = v308 ^ 2499838720u32;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 1939125760u32;
    let mut v312: u32 = v309.wrapping_add(969562962u32);
    let mut v313: u32 = v312.wrapping_sub(v311);
    let mut v314: u32 = v307 ^ 1062910542u32;
    let mut v315: u32 = v313 ^ 969562962u32;
    let mut v316: u32 = v315 | v314;
    let mut v317: u32 = v316 << 1 as u64;
    let mut v318: u32 = v317 & 4286839344u32;
    let mut v319: u32 = v316.wrapping_add(2143419672u32);
    let mut v320: u32 = v319.wrapping_sub(v318);
    let mut v321: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    let mut v322: u64 = prefix_read_sized::<8>(ctx, v321);
    let mut v323: u32 = v322 as u32;
    let mut v324: u32 = v323 ^ 50u32;
    let mut v325: u32 = v324 << 1 as u64;
    let mut v326: u32 = v325 & 126u32;
    let mut v327: u32 = v324.wrapping_add(2142204991u32);
    let mut v328: u32 = v327.wrapping_sub(v326);
    let mut v329: u32 = v320 ^ 2143419672u32;
    let mut v330: u32 = v328 ^ 2142204991u32;
    let mut v331: u32 = v329 | v330;
    let mut v332: u32 = v331 << 1 as u64;
    let mut v333: u32 = v332 & 10480524u32;
    let mut v334: u32 = v331.wrapping_sub(v333);
    let mut v335: u32 = v334 << 8 as u64;
    let mut v336: u32 = v335.wrapping_add(1341507072u32);
    let mut v337: u32 = v336 ^ 1341507072u32;
    let mut v338: u32 = v337 << 1 as u64;
    let mut v339: u32 = v338 & 274774528u32;
    let mut v340: u32 = v337.wrapping_add(137387375u32);
    let mut v341: u32 = v340.wrapping_sub(v339);
    let mut v342: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v343: u64 = prefix_read_sized::<8>(ctx, v342);
    let mut v344: u32 = v343 as u32;
    let mut v345: u32 = v344 ^ 50u32;
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346 & 210u32;
    let mut v348: u32 = v345.wrapping_add(1434258793u32);
    let mut v349: u32 = v348.wrapping_sub(v347);
    let mut v350: u32 = v341 ^ 137387375u32;
    let mut v351: u32 = v349 ^ 1434258793u32;
    let mut v352: u32 = v350 | v351;
    let mut v353: u64 = v352 as u64;
    let mut v354: u64 = v6
        .wrapping_add(18446744073709544264 as u64);
    prefix_write_sized::<8>(ctx, v354, v353);
    let mut v356: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v357: u64 = prefix_read_sized::<8>(ctx, v356);
    let mut v358: u64 = v357
        .wrapping_add(4218 as u64);
    let mut v359: u64 = prefix_read_sized::<1>(ctx, v358);
    let mut v360: u32 = v359 as u32;
    let mut v361: u32 = v360 & 255u32;
    let mut v362: u64 = v6
        .wrapping_add(18446744073709550232 as u64);
    let mut v363: u64 = prefix_read_sized::<8>(ctx, v362);
    let mut v364: u64 = v363
        .wrapping_add(4969 as u64);
    let mut v365: u64 = prefix_read_sized::<1>(ctx, v364);
    let mut v366: u32 = v365 as u32;
    let mut v367: u32 = v366 & 255u32;
    let mut v368: u32 = v367 ^ 50u32;
    let mut v369: u32 = v368 << 1 as u64;
    let mut v370: u32 = v369 & 236u32;
    let mut v371: u32 = v368.wrapping_sub(v370);
    let mut v372: u32 = v371 << 8 as u64;
    let mut v373: u64 = v6
        .wrapping_add(18446744073709551416 as u64);
    let mut v374: u64 = prefix_read_sized::<8>(ctx, v373);
    let mut v375: u64 = v374
        .wrapping_add(4567 as u64);
    let mut v376: u64 = prefix_read_sized::<1>(ctx, v375);
    let mut v377: u32 = v376 as u32;
    let mut v378: u32 = v377 & 255u32;
    let mut v379: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v380: u64 = prefix_read_sized::<8>(ctx, v379);
    let mut v381: u64 = v380
        .wrapping_add(850 as u64);
    let mut v382: u64 = prefix_read_sized::<1>(ctx, v381);
    let mut v383: u32 = v382 as u32;
    let mut v384: u32 = v383 & 255u32;
    let mut v385: u32 = v378 ^ 50u32;
    let mut v386: u32 = v385 << 1 as u64;
    let mut v387: u32 = v386 & 54u32;
    let mut v388: u32 = v385.wrapping_sub(v387);
    let mut v389: u32 = v388 << 16 as u64;
    let mut v390: u32 = v389.wrapping_add(689635328u32);
    let mut v391: u32 = v390 ^ 689635328u32;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 457441280u32;
    let mut v394: u32 = v391.wrapping_add(1302482928u32);
    let mut v395: u32 = v394.wrapping_sub(v393);
    let mut v396: u32 = v372.wrapping_add(3784537600u32);
    let mut v397: u32 = v396 ^ 3784537600u32;
    let mut v398: u32 = v397 << 1 as u64;
    let mut v399: u32 = v398 & 284485120u32;
    let mut v400: u32 = v397.wrapping_add(1215984462u32);
    let mut v401: u32 = v400.wrapping_sub(v399);
    let mut v402: u32 = v395 ^ 1302482928u32;
    let mut v403: u32 = v401 ^ 1215984462u32;
    let mut v404: u32 = v402 | v403;
    let mut v405: u32 = v404 << 1 as u64;
    let mut v406: u32 = v405 & 779579676u32;
    let mut v407: u32 = v404.wrapping_add(389789838u32);
    let mut v408: u32 = v407.wrapping_sub(v406);
    let mut v409: u32 = v384 ^ 50u32;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 240u32;
    let mut v412: u32 = v409.wrapping_add(1613320312u32);
    let mut v413: u32 = v412.wrapping_sub(v411);
    let mut v414: u32 = v408 ^ 389789838u32;
    let mut v415: u32 = v413 ^ 1613320312u32;
    let mut v416: u32 = v414 | v415;
    let mut v417: u32 = v416 << 1 as u64;
    let mut v418: u32 = v417 & 1206840u32;
    let mut v419: u32 = v416.wrapping_sub(v418);
    let mut v420: u32 = v419 << 8 as u64;
    let mut v421: u32 = v420.wrapping_add(154475520u32);
    let mut v422: u32 = v421 ^ 154475520u32;
    let mut v423: u32 = v422 << 1 as u64;
    let mut v424: u32 = v423 & 2389667840u32;
    let mut v425: u32 = v422.wrapping_add(1194833965u32);
    let mut v426: u32 = v425.wrapping_sub(v424);
    let mut v427: u32 = v361 ^ 50u32;
    let mut v428: u32 = v361 << 1 as u64;
    let mut v429: u32 = v428 & 402u32;
    let mut v430: u32 = v427.wrapping_add(2109115593u32);
    let mut v431: u32 = v430.wrapping_sub(v429);
    let mut v432: u32 = v426 ^ 1194833965u32;
    let mut v433: u32 = v431 ^ 2109115593u32;
    let mut v434: u32 = v432 | v433;
    let mut v435: u64 = v434 as u64;
    let mut v436: u64 = v6
        .wrapping_add(18446744073709550888 as u64);
    prefix_write_sized::<8>(ctx, v436, v435);
    let mut v438: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v439: u64 = prefix_read_sized::<8>(ctx, v438);
    let mut v440: u64 = v439
        .wrapping_add(1252 as u64);
    let mut v441: u64 = prefix_read_sized::<1>(ctx, v440);
    let mut v442: u32 = v441 as u32;
    let mut v443: u32 = v442 & 255u32;
    let mut v444: u64 = v357
        .wrapping_add(6122 as u64);
    let mut v445: u64 = prefix_read_sized::<1>(ctx, v444);
    let mut v446: u32 = v445 as u32;
    let mut v447: u32 = v446 & 255u32;
    let mut v448: u32 = v443 ^ 50u32;
    let mut v449: u32 = v448 << 1 as u64;
    let mut v450: u32 = v449 & 68u32;
    let mut v451: u32 = v448.wrapping_sub(v450);
    let mut v452: u32 = v451 << 16 as u64;
    let mut v453: u32 = v447 ^ 50u32;
    let mut v454: u32 = v453 << 1 as u64;
    let mut v455: u32 = v454 & 344u32;
    let mut v456: u32 = v453.wrapping_sub(v455);
    let mut v457: u32 = v456 << 8 as u64;
    let mut v458: u32 = v452.wrapping_add(3374448640u32);
    let mut v459: u32 = v458 ^ 3374448640u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 1446510592u32;
    let mut v462: u32 = v459.wrapping_add(1797049952u32);
    let mut v463: u32 = v462.wrapping_sub(v461);
    let mut v464: u32 = v457.wrapping_add(3692145664u32);
    let mut v465: u32 = v464 ^ 3692145664u32;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 1749353984u32;
    let mut v468: u32 = v465.wrapping_add(1948418901u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u32 = v463 ^ 1797049952u32;
    let mut v471: u32 = v469 ^ 1948418901u32;
    let mut v472: u32 = v471 | v470;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 1125400870u32;
    let mut v475: u32 = v472.wrapping_add(1636442259u32);
    let mut v476: u32 = v475.wrapping_sub(v474);
    let mut v477: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v478: u64 = prefix_read_sized::<8>(ctx, v477);
    let mut v479: u64 = v478
        .wrapping_add(4203 as u64);
    let mut v480: u64 = prefix_read_sized::<1>(ctx, v479);
    let mut v481: u64 = v480 & (255 as u64);
    let mut v482: u64 = v481 ^ (50 as u64);
    let mut v483: u64 = v482 << 1 as u64;
    let mut v484: u64 = v483 & (378 as u64);
    let mut v485: u64 = v482.wrapping_sub(v484);
    let mut v486: u32 = v485 as u32;
    let mut v487: u32 = v486.wrapping_add(1496710077u32);
    let mut v488: u32 = v476 ^ 1636442259u32;
    let mut v489: u32 = v487 ^ 1496710077u32;
    let mut v490: u32 = v488 | v489;
    let mut v491: u32 = v490 << 1 as u64;
    let mut v492: u32 = v491 & 11385912u32;
    let mut v493: u32 = v490.wrapping_sub(v492);
    let mut v494: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v495: u64 = prefix_read_sized::<8>(ctx, v494);
    let mut v496: u64 = v495
        .wrapping_add(2754 as u64);
    let mut v497: u64 = prefix_read_sized::<1>(ctx, v496);
    let mut v498: u32 = v497 as u32;
    let mut v499: u32 = v498 & 255u32;
    let mut v500: u64 = v6
        .wrapping_add(18446744073709551408 as u64);
    let mut v501: u64 = prefix_read_sized::<8>(ctx, v500);
    let mut v502: u64 = v501
        .wrapping_add(3854 as u64);
    let mut v503: u64 = prefix_read_sized::<1>(ctx, v502);
    let mut v504: u32 = v503 as u32;
    let mut v505: u32 = v504 & 255u32;
    let mut v506: u32 = v505 ^ 50u32;
    let mut v507: u32 = v506 << 1 as u64;
    let mut v508: u32 = v507 & 74u32;
    let mut v509: u32 = v506.wrapping_sub(v508);
    let mut v510: u32 = v509 << 16 as u64;
    let mut v511: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v512: u64 = prefix_read_sized::<8>(ctx, v511);
    let mut v513: u64 = v512
        .wrapping_add(1199 as u64);
    let mut v514: u64 = prefix_read_sized::<1>(ctx, v513);
    let mut v515: u32 = v514 as u32;
    let mut v516: u32 = v515 & 255u32;
    let mut v517: u64 = v6
        .wrapping_add(18446744073709551464 as u64);
    let mut v518: u64 = prefix_read_sized::<8>(ctx, v517);
    let mut v519: u64 = v518
        .wrapping_add(2519 as u64);
    let mut v520: u64 = prefix_read_sized::<1>(ctx, v519);
    let mut v521: u64 = v520 & (255 as u64);
    let mut v522: u64 = v521 ^ (50 as u64);
    let mut v523: u64 = v522 << 1 as u64;
    let mut v524: u64 = v523 & (348 as u64);
    let mut v525: u64 = v522.wrapping_sub(v524);
    let mut v526: u32 = v525 as u32;
    let mut v527: u32 = v526.wrapping_add(1886678446u32);
    let mut v528: u32 = v499 ^ 50u32;
    let mut v529: u32 = v528 << 1 as u64;
    let mut v530: u32 = v529 & 334u32;
    let mut v531: u32 = v528.wrapping_sub(v530);
    let mut v532: u32 = v531 << 8 as u64;
    let mut v533: u32 = v510.wrapping_add(2971992064u32);
    let mut v534: u32 = v533 ^ 2971992064u32;
    let mut v535: u32 = v534 << 1 as u64;
    let mut v536: u32 = v535 & 1952448512u32;
    let mut v537: u32 = v534.wrapping_add(2049979139u32);
    let mut v538: u32 = v537.wrapping_sub(v536);
    let mut v539: u32 = v532.wrapping_add(1493149440u32);
    let mut v540: u32 = v539 ^ 1493149440u32;
    let mut v541: u32 = v540 << 1 as u64;
    let mut v542: u32 = v541 & 1898094080u32;
    let mut v543: u32 = v540.wrapping_add(2022788880u32);
    let mut v544: u32 = v543.wrapping_sub(v542);
    let mut v545: u32 = v538 ^ 2049979139u32;
    let mut v546: u32 = v544 ^ 2022788880u32;
    let mut v547: u32 = v545 | v546;
    let mut v548: u32 = v547 << 1 as u64;
    let mut v549: u32 = v548 & 683039772u32;
    let mut v550: u32 = v547.wrapping_add(1415261710u32);
    let mut v551: u32 = v550.wrapping_sub(v549);
    let mut v552: u32 = v516 ^ 50u32;
    let mut v553: u32 = v552 << 1 as u64;
    let mut v554: u32 = v553 & 172u32;
    let mut v555: u32 = v552.wrapping_add(448107862u32);
    let mut v556: u32 = v555.wrapping_sub(v554);
    let mut v557: u32 = v551 ^ 1415261710u32;
    let mut v558: u32 = v556 ^ 448107862u32;
    let mut v559: u32 = v557 | v558;
    let mut v560: u32 = v559 << 1 as u64;
    let mut v561: u32 = v560 & 5056122u32;
    let mut v562: u32 = v559.wrapping_sub(v561);
    let mut v563: u32 = v562 << 8 as u64;
    let mut v564: u32 = v563.wrapping_add(647183616u32);
    let mut v565: u32 = v564 ^ 647183616u32;
    let mut v566: u32 = v565 << 1 as u64;
    let mut v567: u32 = v566 & 4026178048u32;
    let mut v568: u32 = v565.wrapping_add(2013089078u32);
    let mut v569: u32 = v568.wrapping_sub(v567);
    let mut v570: u64 = v357
        .wrapping_add(3672 as u64);
    let mut v571: u64 = prefix_read_sized::<1>(ctx, v570);
    let mut v572: u32 = v571 as u32;
    let mut v573: u32 = v572 & 255u32;
    let mut v574: u32 = v569 ^ 2013089078u32;
    let mut v575: u32 = v527 ^ 1886678446u32;
    let mut v576: u32 = v574 | v575;
    let mut v577: u64 = v576 as u64;
    let mut v578: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v579: u64 = prefix_read_sized::<8>(ctx, v578);
    let mut v580: u64 = v579
        .wrapping_add(395 as u64);
    let mut v581: u64 = prefix_read_sized::<1>(ctx, v580);
    let mut v582: u64 = v581 & (255 as u64);
    let mut v583: u64 = v512
        .wrapping_add(706 as u64);
    let mut v584: u64 = prefix_read_sized::<1>(ctx, v583);
    let mut v585: u32 = v584 as u32;
    let mut v586: u32 = v585 & 255u32;
    let mut v587: u64 = prefix_read_sized::<8>(ctx, v379);
    let mut v588: u64 = v587
        .wrapping_add(1601 as u64);
    let mut v589: u64 = prefix_read_sized::<1>(ctx, v588);
    let mut v590: u32 = v589 as u32;
    let mut v591: u32 = v590 & 255u32;
    let mut v592: u32 = v586 ^ 50u32;
    let mut v593: u32 = v592 << 1 as u64;
    let mut v594: u32 = v593 & 28u32;
    let mut v595: u32 = v592.wrapping_sub(v594);
    let mut v596: u32 = v595 << 16 as u64;
    let mut v597: u32 = v591 ^ 50u32;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 214u32;
    let mut v600: u32 = v597.wrapping_sub(v599);
    let mut v601: u32 = v600 << 8 as u64;
    let mut v602: u32 = v596.wrapping_add(3826122752u32);
    let mut v603: u32 = v602 ^ 3826122752u32;
    let mut v604: u32 = v603 << 1 as u64;
    let mut v605: u32 = v604 & 1592918016u32;
    let mut v606: u32 = v603.wrapping_add(796479626u32);
    let mut v607: u32 = v606.wrapping_sub(v605);
    let mut v608: u32 = v601.wrapping_add(15821568u32);
    let mut v609: u32 = v608 ^ 15821568u32;
    let mut v610: u32 = v609 << 1 as u64;
    let mut v611: u32 = v610 & 909428224u32;
    let mut v612: u32 = v609.wrapping_add(1528456064u32);
    let mut v613: u32 = v612.wrapping_sub(v611);
    let mut v614: u32 = v607 ^ 796479626u32;
    let mut v615: u32 = v613 ^ 1528456064u32;
    let mut v616: u32 = v615 | v614;
    let mut v617: u32 = v616 << 1 as u64;
    let mut v618: u32 = v617 & 1483180308u32;
    let mut v619: u32 = v616.wrapping_add(741590154u32);
    let mut v620: u32 = v619.wrapping_sub(v618);
    let mut v621: u32 = v573 ^ 50u32;
    let mut v622: u32 = v621 << 1 as u64;
    let mut v623: u32 = v622 & 268u32;
    let mut v624: u32 = v621.wrapping_add(1174009734u32);
    let mut v625: u32 = v624.wrapping_sub(v623);
    let mut v626: u32 = v620 ^ 741590154u32;
    let mut v627: u32 = v625 ^ 1174009734u32;
    let mut v628: u32 = v626 | v627;
    let mut v629: u32 = v628 << 1 as u64;
    let mut v630: u32 = v629 & 16633076u32;
    let mut v631: u32 = v628.wrapping_sub(v630);
    let mut v632: u32 = v631 << 8 as u64;
    let mut v633: u32 = v632.wrapping_add(4276517376u32);
    let mut v634: u32 = v633 ^ 4276517376u32;
    let mut v635: u32 = v634 << 1 as u64;
    let mut v636: u32 = v635 & 4021757440u32;
    let mut v637: u32 = v634.wrapping_add(2010878935u32);
    let mut v638: u32 = v637.wrapping_sub(v636);
    let mut v639: u64 = v582 ^ (50 as u64);
    let mut v640: u64 = v639 << 1 as u64;
    let mut v641: u64 = v640 & (38 as u64);
    let mut v642: u64 = v639.wrapping_sub(v641);
    let mut v643: u32 = v642 as u32;
    let mut v644: u32 = v643.wrapping_add(1372548883u32);
    let mut v645: u32 = v638 ^ 2010878935u32;
    let mut v646: u32 = v644 ^ 1372548883u32;
    let mut v647: u32 = v645 | v646;
    let mut v648: u64 = v647 as u64;
    let mut v649: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v650: u64 = prefix_read_sized::<8>(ctx, v649);
    let mut v651: u64 = v650
        .wrapping_add(1070 as u64);
    let mut v652: u64 = prefix_read_sized::<1>(ctx, v651);
    let mut v653: u32 = v652 as u32;
    let mut v654: u32 = v653 & 255u32;
    let mut v655: u64 = v22
        .wrapping_add(5902 as u64);
    let mut v656: u64 = prefix_read_sized::<1>(ctx, v655);
    let mut v657: u32 = v656 as u32;
    let mut v658: u32 = v657 & 255u32;
    let mut v659: u32 = v658 ^ 50u32;
    let mut v660: u32 = v659 << 1 as u64;
    let mut v661: u32 = v660 & 420u32;
    let mut v662: u32 = v659.wrapping_sub(v661);
    let mut v663: u32 = v662 << 16 as u64;
    let mut v664: u64 = v518
        .wrapping_add(1085 as u64);
    let mut v665: u64 = prefix_read_sized::<1>(ctx, v664);
    let mut v666: u32 = v665 as u32;
    let mut v667: u32 = v666 & 255u32;
    let mut v668: u32 = v667 ^ 50u32;
    let mut v669: u32 = v668 << 1 as u64;
    let mut v670: u32 = v669 & 374u32;
    let mut v671: u32 = v668.wrapping_sub(v670);
    let mut v672: u32 = v671 << 8 as u64;
    let mut v673: u32 = v663.wrapping_add(2681339904u32);
    let mut v674: u32 = v673 ^ 2681339904u32;
    let mut v675: u32 = v674 << 1 as u64;
    let mut v676: u32 = v675 & 108527616u32;
    let mut v677: u32 = v674.wrapping_add(54264536u32);
    let mut v678: u32 = v677.wrapping_sub(v676);
    let mut v679: u32 = v672.wrapping_add(787659520u32);
    let mut v680: u32 = v679 ^ 787659520u32;
    let mut v681: u32 = v680 << 1 as u64;
    let mut v682: u32 = v681 & 1845020672u32;
    let mut v683: u32 = v680.wrapping_add(1996252213u32);
    let mut v684: u32 = v683.wrapping_sub(v682);
    let mut v685: u32 = v678 ^ 54264536u32;
    let mut v686: u32 = v684 ^ 1996252213u32;
    let mut v687: u32 = v686 | v685;
    let mut v688: u32 = v687 << 1 as u64;
    let mut v689: u32 = v688 & 111240316u32;
    let mut v690: u32 = v687.wrapping_add(55620158u32);
    let mut v691: u32 = v690.wrapping_sub(v689);
    let mut v692: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v693: u64 = prefix_read_sized::<8>(ctx, v692);
    let mut v694: u64 = v693
        .wrapping_add(5849 as u64);
    let mut v695: u64 = prefix_read_sized::<1>(ctx, v694);
    let mut v696: u64 = v695 & (255 as u64);
    let mut v697: u32 = v654 ^ 50u32;
    let mut v698: u32 = v697 << 1 as u64;
    let mut v699: u32 = v698 & 326u32;
    let mut v700: u32 = v697.wrapping_add(98384803u32);
    let mut v701: u32 = v700.wrapping_sub(v699);
    let mut v702: u32 = v691 ^ 55620158u32;
    let mut v703: u32 = v701 ^ 98384803u32;
    let mut v704: u32 = v702 | v703;
    let mut v705: u32 = v704 << 1 as u64;
    let mut v706: u32 = v705 & 7711616u32;
    let mut v707: u32 = v704.wrapping_sub(v706);
    let mut v708: u32 = v707 << 8 as u64;
    let mut v709: u32 = v708.wrapping_add(987086848u32);
    let mut v710: u32 = v709 ^ 987086848u32;
    let mut v711: u32 = v710 << 1 as u64;
    let mut v712: u32 = v711 & 134794240u32;
    let mut v713: u32 = v710.wrapping_add(67397225u32);
    let mut v714: u32 = v713.wrapping_sub(v712);
    let mut v715: u64 = v696 ^ (50 as u64);
    let mut v716: u64 = v715 << 1 as u64;
    let mut v717: u64 = v716 & (448 as u64);
    let mut v718: u64 = v715.wrapping_sub(v717);
    let mut v719: u32 = v718 as u32;
    let mut v720: u32 = v719.wrapping_add(1390700768u32);
    let mut v721: u32 = v714 ^ 67397225u32;
    let mut v722: u32 = v720 ^ 1390700768u32;
    let mut v723: u32 = v721 | v722;
    let mut v724: u64 = v723 as u64;
    let mut v725: u64 = v495
        .wrapping_add(2481 as u64);
    let mut v726: u64 = prefix_read_sized::<1>(ctx, v725);
    let mut v727: u32 = v726 as u32;
    let mut v728: u32 = v727 & 255u32;
    let mut v729: u64 = v501
        .wrapping_add(888 as u64);
    let mut v730: u64 = prefix_read_sized::<1>(ctx, v729);
    let mut v731: u32 = v730 as u32;
    let mut v732: u32 = v731 & 255u32;
    let mut v733: u32 = v732 ^ 50u32;
    let mut v734: u32 = v732 << 1 as u64;
    let mut v735: u32 = v734 & 16u32;
    let mut v736: u32 = v733.wrapping_sub(v735);
    let mut v737: u32 = v736 << 16 as u64;
    let mut v738: u32 = v728 ^ 50u32;
    let mut v739: u32 = v738 << 1 as u64;
    let mut v740: u32 = v739 & 338u32;
    let mut v741: u32 = v738.wrapping_sub(v740);
    let mut v742: u32 = v741 << 8 as u64;
    let mut v743: u32 = v737.wrapping_add(2013790208u32);
    let mut v744: u32 = v743 ^ 2013790208u32;
    let mut v745: u32 = v744 << 1 as u64;
    let mut v746: u32 = v745 & 168820736u32;
    let mut v747: u32 = v744.wrapping_add(84433768u32);
    let mut v748: u32 = v747.wrapping_sub(v746);
    let mut v749: u32 = v742.wrapping_add(1030990080u32);
    let mut v750: u32 = v749 ^ 1030990080u32;
    let mut v751: u32 = v750 << 1 as u64;
    let mut v752: u32 = v751 & 855357952u32;
    let mut v753: u32 = v750.wrapping_add(1501420914u32);
    let mut v754: u32 = v753.wrapping_sub(v752);
    let mut v755: u64 = v579
        .wrapping_add(2921 as u64);
    let mut v756: u64 = prefix_read_sized::<1>(ctx, v755);
    let mut v757: u32 = v756 as u32;
    let mut v758: u32 = v757 & 255u32;
    let mut v759: u32 = v748 ^ 84433768u32;
    let mut v760: u32 = v754 ^ 1501420914u32;
    let mut v761: u32 = v760 | v759;
    let mut v762: u32 = v761 << 1 as u64;
    let mut v763: u32 = v762 & 1904393448u32;
    let mut v764: u32 = v761.wrapping_add(952196724u32);
    let mut v765: u32 = v764.wrapping_sub(v763);
    let mut v766: u32 = v758 ^ 50u32;
    let mut v767: u32 = v766 << 1 as u64;
    let mut v768: u32 = v767 & 466u32;
    let mut v769: u32 = v766.wrapping_add(804109289u32);
    let mut v770: u32 = v769.wrapping_sub(v768);
    let mut v771: u64 = v495
        .wrapping_add(4438 as u64);
    let mut v772: u64 = prefix_read_sized::<1>(ctx, v771);
    let mut v773: u64 = v772 & (255 as u64);
    let mut v774: u32 = v765 ^ 952196724u32;
    let mut v775: u32 = v770 ^ 804109289u32;
    let mut v776: u32 = v774 | v775;
    let mut v777: u32 = v776 << 1 as u64;
    let mut v778: u32 = v777 & 15900022u32;
    let mut v779: u32 = v776.wrapping_sub(v778);
    let mut v780: u32 = v779 << 8 as u64;
    let mut v781: u32 = v780.wrapping_add(4182686464u32);
    let mut v782: u32 = v781 ^ 4182686464u32;
    let mut v783: u32 = v782 << 1 as u64;
    let mut v784: u32 = v783 & 775109120u32;
    let mut v785: u32 = v782.wrapping_add(387554667u32);
    let mut v786: u32 = v785.wrapping_sub(v784);
    let mut v787: u64 = v773 ^ (50 as u64);
    let mut v788: u64 = v787 << 1 as u64;
    let mut v789: u64 = v788 & (378 as u64);
    let mut v790: u64 = v787.wrapping_sub(v789);
    let mut v791: u32 = v790 as u32;
    let mut v792: u32 = v791.wrapping_add(265460925u32);
    let mut v793: u64 = v20
        .wrapping_add(4294967288 as u64);
    let mut v794: u64 = v793 & (4294967295 as u64);
    let mut v795: u32 = v786 ^ 387554667u32;
    let mut v796: u32 = v792 ^ 265460925u32;
    let mut v797: u32 = v795 | v796;
    let mut v798: u64 = v797 as u64;
    let mut v799: u64 = v20 << 32 as u64;
    let mut v800: u64 = prefix_read_sized::<8>(ctx, v141);
    let mut v801: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v802: u64 = (v799 as i64 >> 30 as u64)
        as u64;
    let mut v803: u64 = v802.wrapping_add(v801);
    let mut v804: u64 = prefix_read_sized::<4>(ctx, v803);
    let mut v805: u64 = v804 << 32 as u64;
    let mut v806: u64 = (v805 as i64 >> 32 as u64)
        as u64;
    let mut v807: u64 = p1
        .wrapping_add(3103868 as u64);
    let mut v808: u64 = v807.wrapping_add(v806);
    let mut v809: u64 = prefix_read_sized::<8>(ctx, v477);
    let mut v810: u64 = v809
        .wrapping_add(539 as u64);
    let mut v811: u64 = prefix_read_sized::<1>(ctx, v810);
    let mut v812: u64 = v811 & (255 as u64);
    let mut v813: u32 = v493 << 8 as u64;
    let mut v814: u32 = v813.wrapping_add(1457396736u32);
    let mut v815: u32 = v814 ^ 1457396736u32;
    let mut v816: u64 = v815 as u64;
    let mut v817: u64 = v812 ^ (50 as u64);
    let mut v818: u64 = v6
        .wrapping_add(18446744073709542984 as u64);
    let mut v819: u64 = prefix_read_sized::<8>(ctx, v818);
    let mut v820: u32 = v819 as u32;
    let mut v821: u32 = v820.wrapping_add(1695011626u32);
    let mut v822: u8 = ((v820 > 2599955669 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v823: u32 = v820 ^ 4294967295u32;
    let mut v824: u32 = v821 & v823;
    let mut v825: u8 = ((v821 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v826: u8 = v821 as u8;
    let mut v827: u8 = (v826 as u64 >> 4 as u64)
        as u8;
    let mut v828: u8 = v827 ^ v826;
    let mut v829: u8 = (v828 as u64 >> 2 as u64)
        as u8;
    let mut v830: u8 = v829 ^ v828;
    let mut v831: u8 = (v830 as u64 >> 1 as u64)
        as u8;
    let mut v832: u8 = v831 ^ v830;
    let mut v833: u64 = v821 as u64;
    let mut v834: u64 = v6
        .wrapping_add(18446744073709534552 as u64);
    prefix_write_sized::<8>(ctx, v834, v833);
    let mut v836: u64 = v800 << 1 as u64;
    let mut v837: u64 = v836 & (4294967294 as u64);
    let mut v838: u64 = v6
        .wrapping_add(18446744073709549984 as u64);
    prefix_write_sized::<4>(ctx, v838, v837);
    let mut v840: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v841: u64 = v840 << 1 as u64;
    let mut v842: u64 = v841 & (4294967294 as u64);
    let mut v843: u64 = v6
        .wrapping_add(18446744073709550048 as u64);
    prefix_write_sized::<4>(ctx, v843, v842);
    let mut v845: u64 = prefix_read_sized::<8>(ctx, v282);
    let mut v846: u64 = v845 << 1 as u64;
    let mut v847: u64 = v846 & (4294967294 as u64);
    let mut v848: u64 = v6
        .wrapping_add(18446744073709550136 as u64);
    prefix_write_sized::<4>(ctx, v848, v847);
    let mut v850: u64 = prefix_read_sized::<8>(ctx, v354);
    let mut v851: u64 = v850 << 1 as u64;
    let mut v852: u64 = v851 & (4294967294 as u64);
    let mut v853: u64 = v6
        .wrapping_add(18446744073709550200 as u64);
    prefix_write_sized::<4>(ctx, v853, v852);
    let mut v855: u64 = prefix_read_sized::<8>(ctx, v436);
    let mut v856: u64 = v855 << 1 as u64;
    let mut v857: u64 = v856 & (4294967294 as u64);
    let mut v858: u64 = v6
        .wrapping_add(18446744073709550184 as u64);
    prefix_write_sized::<4>(ctx, v858, v857);
    let mut v860: u64 = v6
        .wrapping_add(18446744073709544432 as u64);
    prefix_write_sized::<8>(ctx, v860, v816);
    let mut v862: u32 = v815 << 1 as u64;
    let mut v863: u64 = v862 as u64;
    let mut v864: u64 = v6
        .wrapping_add(18446744073709550688 as u64);
    prefix_write_sized::<4>(ctx, v864, v863);
    let mut v866: u64 = v6
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<8>(ctx, v866, v817);
    let mut v868: u64 = v817 << 1 as u64;
    let mut v869: u64 = v6
        .wrapping_add(18446744073709550840 as u64);
    prefix_write_sized::<4>(ctx, v869, v868);
    let mut v871: u32 = v576 << 1 as u64;
    let mut v872: u64 = v871 as u64;
    let mut v873: u64 = v6
        .wrapping_add(18446744073709550776 as u64);
    prefix_write_sized::<4>(ctx, v873, v872);
    let mut v875: u32 = v647 << 1 as u64;
    let mut v876: u64 = v875 as u64;
    let mut v877: u64 = v6
        .wrapping_add(18446744073709550680 as u64);
    prefix_write_sized::<4>(ctx, v877, v876);
    let mut v879: u32 = v723 << 1 as u64;
    let mut v880: u64 = v879 as u64;
    let mut v881: u64 = v6
        .wrapping_add(18446744073709550792 as u64);
    prefix_write_sized::<4>(ctx, v881, v880);
    let mut v883: u32 = v797 << 1 as u64;
    let mut v884: u64 = v883 as u64;
    let mut v885: u64 = v6
        .wrapping_add(18446744073709550744 as u64);
    prefix_write_sized::<4>(ctx, v885, v884);
    let mut v887: u64 = p1
        .wrapping_add(3106944 as u64);
    let mut v888: u64 = v808.wrapping_sub(p1);
    *p0 = 2032875481 as u64;
    *v0 = v518;
    *v1 = v794;
    *v2 = v817;
    *v3 = v887;
    *v4 = v808;
    *v5 = v6;
    *v7 = v8;
    *v9 = 2859588109 as u64;
    *v10 = v577;
    *v12 = v801;
    *v14 = v798;
    *v16 = v850;
    *v17 = v648;
    *v19 = v800;
    *v21 = v724;
    let mut v905: u8 = v832 << 2 as u64;
    let mut v906: u8 = v905 & 4u8;
    let mut v907: u8 = v822;
    let mut v908: u8 = v906 | v907;
    let mut v909: u8 = v908 ^ 4u8;
    let mut v910: u64 = v909 as u64;
    let mut v911: u64 = (if v825 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v912: u32 = (v821 as u64 >> 24 as u64)
        as u32;
    let mut v913: u32 = v912 & 128u32;
    let mut v914: u64 = v913 as u64;
    let mut v915: u32 = (v824 as u64 >> 20 as u64)
        as u32;
    let mut v916: u32 = v915 & 2048u32;
    let mut v917: u64 = v916 as u64;
    let mut v918: u64 = v911 | v914;
    let mut v919: u64 = v918 | v917;
    let mut v920: u64 = v919 | v910;
    *v23 = v920;
    *v24 = 2245 as u64;
    return v888;
}
pub(crate) unsafe fn temari_spc_key_setup_2f6880(ctx: *mut super::prefix_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v25.wrapping_mul(6419u32);
    let mut v28: u32 = v26.wrapping_add(2130887700u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v10.wrapping_mul(v29);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v27.wrapping_add(3414116003u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50.wrapping_add(v35);
    let mut v52: u64 = v48 & (255 as u64);
    let mut v53: u64 = v52 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v51, v53);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (2032875736 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v0.wrapping_add(1 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v2 & (4294967295 as u64);
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u64 = (if v56 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v66: u64 = v65.wrapping_add(v2);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v56 as u64;
    let mut v69: u64 = v2.wrapping_add(v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v14.wrapping_add(v71);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = v75.wrapping_add(v4);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = v4 ^ v75;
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
    *v64 = v50;
    *v1 = v67;
    *v63 = v76;
    *v3 = v4;
    *v62 = v59;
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
pub(crate) unsafe fn temari_spc_key_setup_2f68fa(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v3
        .wrapping_add(4294967294 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v26
        .wrapping_add(2070608435 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v11
        .wrapping_add(18446744073709544392 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v11
        .wrapping_add(18446744073709550728 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(1593350319 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v42);
    let mut v44: u64 = v11
        .wrapping_add(18446744073709550856 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1626757540 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v47);
    let mut v49: u64 = v22
        .wrapping_add(975469610 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v11
        .wrapping_add(18446744073709544264 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v11
        .wrapping_add(18446744073709550888 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1475279530 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v56);
    let mut v58: u64 = v11
        .wrapping_add(18446744073709544432 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(1964385897 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v11
        .wrapping_add(18446744073709550976 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(1839081 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v66);
    let mut v68: u64 = v16
        .wrapping_add(118858712 as u64);
    let mut v69: u64 = v68 & (4294967295 as u64);
    let mut v70: u64 = v11
        .wrapping_add(18446744073709541608 as u64);
    prefix_write_sized::<8>(ctx, v70, v69);
    let mut v72: u64 = v24
        .wrapping_add(1728748626 as u64);
    let mut v73: u64 = v72 & (4294967295 as u64);
    let mut v74: u64 = v11
        .wrapping_add(18446744073709541504 as u64);
    prefix_write_sized::<8>(ctx, v74, v73);
    let mut v76: u64 = v28
        .wrapping_add(311324132 as u64);
    let mut v77: u64 = v76 & (4294967295 as u64);
    let mut v78: u64 = v11
        .wrapping_add(18446744073709541592 as u64);
    prefix_write_sized::<8>(ctx, v78, v77);
    let mut v80: u64 = v20
        .wrapping_add(1457752515 as u64);
    let mut v81: u64 = v80 & (4294967295 as u64);
    let mut v82: u64 = v11
        .wrapping_add(18446744073709541696 as u64);
    prefix_write_sized::<8>(ctx, v82, v81);
    let mut v84: u64 = v11
        .wrapping_add(18446744073709549984 as u64);
    let mut v85: u64 = prefix_read_sized::<4>(ctx, v84);
    let mut v86: u64 = v85 & (4141216870 as u64);
    prefix_write_sized::<4>(ctx, v84, v86);
    let mut v88: u64 = v11
        .wrapping_add(18446744073709550048 as u64);
    let mut v89: u64 = prefix_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v89 & (3186700638 as u64);
    prefix_write_sized::<4>(ctx, v88, v90);
    let mut v92: u64 = v11
        .wrapping_add(18446744073709550136 as u64);
    let mut v93: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v94: u64 = v93 & (3253515080 as u64);
    prefix_write_sized::<4>(ctx, v92, v94);
    let mut v96: u64 = v11
        .wrapping_add(18446744073709550200 as u64);
    let mut v97: u64 = prefix_read_sized::<4>(ctx, v96);
    let mut v98: u64 = v97 & (1950939220 as u64);
    prefix_write_sized::<4>(ctx, v96, v98);
    let mut v100: u64 = v11
        .wrapping_add(18446744073709550184 as u64);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v101 & (2950559060 as u64);
    prefix_write_sized::<4>(ctx, v100, v102);
    let mut v104: u64 = v11
        .wrapping_add(18446744073709550688 as u64);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v105 & (3928771584 as u64);
    prefix_write_sized::<4>(ctx, v104, v106);
    let mut v108: u64 = v11
        .wrapping_add(18446744073709550840 as u64);
    let mut v109: u64 = prefix_read_sized::<4>(ctx, v108);
    let mut v110: u64 = v109 & (4294967250 as u64);
    prefix_write_sized::<4>(ctx, v108, v110);
    let mut v112: u64 = v11
        .wrapping_add(18446744073709550776 as u64);
    let mut v113: u64 = prefix_read_sized::<4>(ctx, v112);
    let mut v114: u64 = v113 & (237717424 as u64);
    prefix_write_sized::<4>(ctx, v112, v114);
    let mut v116: u64 = v11
        .wrapping_add(18446744073709550680 as u64);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v117 & (3457497252 as u64);
    prefix_write_sized::<4>(ctx, v116, v118);
    let mut v120: u64 = v11
        .wrapping_add(18446744073709550792 as u64);
    let mut v121: u64 = prefix_read_sized::<4>(ctx, v120);
    let mut v122: u64 = v121 & (622648264 as u64);
    prefix_write_sized::<4>(ctx, v120, v122);
    let mut v124: u64 = v11
        .wrapping_add(18446744073709550744 as u64);
    let mut v125: u64 = prefix_read_sized::<4>(ctx, v124);
    let mut v126: u64 = v125 & (2915505030 as u64);
    prefix_write_sized::<4>(ctx, v124, v126);
    let mut v128: u64 = v3 << 32 as u64;
    let mut v129: u64 = (v128 as i64 >> 30 as u64)
        as u64;
    let mut v130: u64 = v18.wrapping_add(v129);
    let mut v131: u64 = prefix_read_sized::<4>(ctx, v130);
    let mut v132: u64 = v131 << 32 as u64;
    let mut v133: u64 = (v132 as i64 >> 32 as u64)
        as u64;
    let mut v134: u64 = p1
        .wrapping_add(3107066 as u64);
    let mut v135: u64 = v133.wrapping_add(v134);
    let mut v136: u8 = ((v135 < v134) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v137: u64 = (18446744073706444549 as u64)
        .wrapping_sub(p1);
    let mut v138: u64 = v137 ^ v133;
    let mut v139: u64 = v135 ^ v134;
    let mut v140: u64 = v139 & v138;
    let mut v141: u8 = ((v135 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v142: u8 = v135 as u8;
    let mut v143: u8 = (v142 as u64 >> 4 as u64)
        as u8;
    let mut v144: u8 = v143 ^ v142;
    let mut v145: u8 = (v144 as u64 >> 2 as u64)
        as u8;
    let mut v146: u8 = v145 ^ v144;
    let mut v147: u8 = (v146 as u64 >> 1 as u64)
        as u8;
    let mut v148: u8 = v147 ^ v146;
    let mut v149: u64 = v11
        .wrapping_add(18446744073709551528 as u64);
    let mut v150: u64 = prefix_read_sized::<8>(ctx, v149);
    let mut v151: u64 = v135.wrapping_sub(p1);
    *p0 = v133;
    *v0 = v1;
    *v2 = v135;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v150;
    *v15 = 1317516538 as u64;
    *v17 = v18;
    *v19 = v81;
    *v21 = v50;
    *v23 = v73;
    *v25 = v36;
    *v27 = v77;
    let mut v168: u8 = v148 << 2 as u64;
    let mut v169: u8 = v168 & 4u8;
    let mut v170: u8 = v136;
    let mut v171: u8 = v169 | v170;
    let mut v172: u8 = v171 ^ 4u8;
    let mut v173: u64 = v172 as u64;
    let mut v174: u64 = (if v141 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v175: u64 = v135 >> 56 as u64;
    let mut v176: u64 = v175 & (128 as u64);
    let mut v177: u64 = v140 >> 52 as u64;
    let mut v178: u64 = v177 & (2048 as u64);
    let mut v179: u64 = v176 | v174;
    let mut v180: u64 = v179 | v178;
    let mut v181: u64 = v180 | v173;
    *v29 = v181;
    *v30 = 2245 as u64;
    return v151;
}
pub(crate) unsafe fn temari_spc_key_setup_2f6a50(ctx: *mut super::prefix_context, 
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
    let mut v10: u64 = *v9;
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
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u32 = v12 as u32;
    let mut v22: u32 = v21.wrapping_mul(5621u32);
    let mut v23: u32 = v22.wrapping_add(3084319362u32);
    let mut v24: u64 = v23 as u64;
    let mut v25: u64 = v24
        .wrapping_mul(2859588109 as u64);
    let mut v26: u64 = v25 >> 44 as u64;
    let mut v27: u32 = v26 as u32;
    let mut v28: u32 = v27.wrapping_mul(4294961144u32);
    let mut v29: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u32 = v28.wrapping_add(v23);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v30.wrapping_add(v32);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35 & 255u32;
    let mut v37: u32 = v36 ^ 2403073993u32;
    let mut v38: u32 = v35 << 1 as u64;
    let mut v39: u32 = v38 & 502u32;
    let mut v40: u32 = v39 ^ 100u32;
    let mut v41: u32 = v40.wrapping_add(v37);
    let mut v42: u32 = v41.wrapping_mul(5621u32);
    let mut v43: u32 = v21.wrapping_mul(6419u32);
    let mut v44: u32 = v42.wrapping_add(4292256925u32);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v45
        .wrapping_mul(2859588109 as u64);
    let mut v47: u64 = v46 >> 44 as u64;
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48.wrapping_mul(4294961144u32);
    let mut v50: u32 = v49.wrapping_add(v44);
    let mut v51: u64 = v50 as u64;
    let mut v52: u32 = v43.wrapping_add(3983131696u32);
    let mut v53: u64 = v52 as u64;
    let mut v54: u64 = v53
        .wrapping_mul(125400505 as u64);
    let mut v55: u64 = v54 >> 40 as u64;
    let mut v56: u64 = v30.wrapping_add(v51);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u8 = v57 as u8;
    let mut v59: u32 = v55 as u32;
    let mut v60: u32 = v59.wrapping_mul(4294958528u32);
    let mut v61: u32 = v60.wrapping_add(v52);
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v62 << 2 as u64;
    let mut v66: u64 = v65.wrapping_add(v64);
    prefix_write_sized::<4>(ctx, v66, 1307565876 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v69: u64 = v68
        .wrapping_add(5163 as u64);
    let mut v70: u64 = prefix_read_sized::<1>(ctx, v69);
    let mut v71: u64 = v57 & (1 as u64);
    let mut v72: u8 = ((v71 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v73: u32 = v70 as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v74 ^ 50u32;
    let mut v76: u32 = (if v72 as i32 != 0 {
        0 as u64
    } else {
        v75 as u64
    }) as u32;
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u32 = v77 & 104u32;
    let mut v79: u32 = v76.wrapping_sub(v78);
    let mut v80: u32 = v79.wrapping_add(1307565876u32);
    let mut v81: u64 = v80 as u64;
    prefix_write_sized::<4>(ctx, v66, v81);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v84: u64 = v83
        .wrapping_add(4632 as u64);
    let mut v85: u64 = prefix_read_sized::<1>(ctx, v84);
    let mut v86: u8 = v58 ^ 50u8;
    let mut v87: u32 = v85 as u32;
    let mut v88: u32 = v80 ^ v87;
    let mut v89: u32 = v88 ^ 59u32;
    let mut v90: u8 = v86 & 2u8;
    let mut v91: u8 = ((v90 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v92: u32 = v80 ^ 9u32;
    let mut v93: u32 = if v91 as i32 != 0 { v92 } else { v89 };
    let mut v94: u32 = v93 & 255u32;
    let mut v95: u32 = v94 ^ 61u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 104u32;
    let mut v98: u32 = v95.wrapping_sub(v97);
    let mut v99: u32 = v98.wrapping_add(1307565876u32);
    let mut v100: u64 = v99 as u64;
    prefix_write_sized::<4>(ctx, v66, v100);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v103: u64 = v102
        .wrapping_add(4101 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v99 ^ v105;
    let mut v107: u32 = v106 ^ 59u32;
    let mut v108: u32 = v99 ^ 9u32;
    let mut v109: u8 = v58 & 4u8;
    let mut v110: u8 = ((v109 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v111: u32 = if v110 as i32 != 0 { v108 } else { v107 };
    let mut v112: u32 = v111 & 255u32;
    let mut v113: u32 = v112 ^ 61u32;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 104u32;
    let mut v116: u32 = v113.wrapping_sub(v115);
    let mut v117: u32 = v116.wrapping_add(1307565876u32);
    let mut v118: u64 = v117 as u64;
    prefix_write_sized::<4>(ctx, v66, v118);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v121: u64 = v120
        .wrapping_add(3570 as u64);
    let mut v122: u64 = prefix_read_sized::<1>(ctx, v121);
    let mut v123: u32 = v122 as u32;
    let mut v124: u32 = v117 ^ v123;
    let mut v125: u32 = v124 ^ 59u32;
    let mut v126: u64 = v57 & (8 as u64);
    let mut v127: u8 = ((v126 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v128: u32 = v117 ^ 9u32;
    let mut v129: u32 = if v127 as i32 != 0 { v128 } else { v125 };
    let mut v130: u32 = v129 & 255u32;
    let mut v131: u32 = v130 ^ 61u32;
    let mut v132: u32 = v131 << 1 as u64;
    let mut v133: u32 = v132 & 104u32;
    let mut v134: u32 = v131.wrapping_sub(v133);
    let mut v135: u32 = v134.wrapping_add(1307565876u32);
    let mut v136: u64 = v135 as u64;
    prefix_write_sized::<4>(ctx, v66, v136);
    let mut v138: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v139: u64 = v138
        .wrapping_add(3039 as u64);
    let mut v140: u64 = prefix_read_sized::<1>(ctx, v139);
    let mut v141: u32 = v140 as u32;
    let mut v142: u32 = v135 ^ v141;
    let mut v143: u32 = v142 ^ 59u32;
    let mut v144: u32 = v135 ^ 9u32;
    let mut v145: u8 = v86 & 16u8;
    let mut v146: u8 = ((v145 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v147: u32 = if v146 as i32 != 0 { v144 } else { v143 };
    let mut v148: u32 = v147 & 255u32;
    let mut v149: u32 = v148 ^ 61u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 104u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u32 = v152.wrapping_add(1307565876u32);
    let mut v154: u64 = v153 as u64;
    prefix_write_sized::<4>(ctx, v66, v154);
    let mut v156: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v157: u64 = v156
        .wrapping_add(2508 as u64);
    let mut v158: u64 = prefix_read_sized::<1>(ctx, v157);
    let mut v159: u32 = v158 as u32;
    let mut v160: u32 = v153 ^ v159;
    let mut v161: u32 = v160 ^ 59u32;
    let mut v162: u8 = v86 & 32u8;
    let mut v163: u8 = ((v162 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v164: u32 = v153 ^ 9u32;
    let mut v165: u32 = if v163 as i32 != 0 { v164 } else { v161 };
    let mut v166: u32 = v165 & 255u32;
    let mut v167: u32 = v166 ^ 61u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 104u32;
    let mut v170: u32 = v167.wrapping_sub(v169);
    let mut v171: u32 = v170.wrapping_add(1307565876u32);
    let mut v172: u64 = v171 as u64;
    prefix_write_sized::<4>(ctx, v66, v172);
    let mut v174: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v175: u64 = v174
        .wrapping_add(1977 as u64);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v175);
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v171 ^ v177;
    let mut v179: u32 = v178 ^ 59u32;
    let mut v180: u32 = v171 ^ 9u32;
    let mut v181: u64 = v57 & (64 as u64);
    let mut v182: u8 = ((v181 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v183: u32 = if v182 as i32 != 0 { v180 } else { v179 };
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u32 = v184 ^ 61u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 104u32;
    let mut v188: u32 = v185.wrapping_sub(v187);
    let mut v189: u32 = v188.wrapping_add(1307565876u32);
    let mut v190: u64 = v189 as u64;
    prefix_write_sized::<4>(ctx, v66, v190);
    let mut v192: u64 = v6
        .wrapping_add(18446744073709550528 as u64);
    let mut v193: u64 = prefix_read_sized::<8>(ctx, v192);
    let mut v194: u64 = v193
        .wrapping_add(2299 as u64);
    let mut v195: u64 = prefix_read_sized::<1>(ctx, v194);
    let mut v196: u64 = v195 & (255 as u64);
    let mut v197: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v198: u64 = prefix_read_sized::<8>(ctx, v197);
    let mut v199: u64 = v198
        .wrapping_add(1988 as u64);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v199);
    let mut v201: u64 = v200 & (255 as u64);
    let mut v202: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v203: u64 = prefix_read_sized::<8>(ctx, v202);
    let mut v204: u64 = v203
        .wrapping_add(228 as u64);
    let mut v205: u64 = prefix_read_sized::<1>(ctx, v204);
    let mut v206: u64 = v205 & (255 as u64);
    let mut v207: u64 = v6
        .wrapping_add(18446744073709551376 as u64);
    let mut v208: u64 = prefix_read_sized::<8>(ctx, v207);
    let mut v209: u64 = v208
        .wrapping_add(84 as u64);
    let mut v210: u64 = prefix_read_sized::<1>(ctx, v209);
    let mut v211: u64 = v210 & (255 as u64);
    let mut v212: u64 = v6
        .wrapping_add(18446744073709550992 as u64);
    prefix_write_sized::<8>(ctx, v212, v211);
    let mut v214: u64 = v6
        .wrapping_add(18446744073709551424 as u64);
    let mut v215: u64 = prefix_read_sized::<8>(ctx, v214);
    let mut v216: u64 = v215
        .wrapping_add(5462 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u64 = v217 & (255 as u64);
    let mut v219: u64 = v6
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<8>(ctx, v219, v218);
    let mut v221: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v222: u64 = prefix_read_sized::<8>(ctx, v221);
    let mut v223: u64 = v222
        .wrapping_add(5136 as u64);
    let mut v224: u64 = prefix_read_sized::<1>(ctx, v223);
    let mut v225: u64 = v224 & (255 as u64);
    let mut v226: u64 = v6
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<8>(ctx, v226, v225);
    let mut v228: u64 = v10
        .wrapping_add(5447 as u64);
    let mut v229: u64 = prefix_read_sized::<1>(ctx, v228);
    let mut v230: u64 = v229 & (255 as u64);
    let mut v231: u64 = v6
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<8>(ctx, v231, v230);
    let mut v233: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v234: u64 = v233
        .wrapping_add(1446 as u64);
    let mut v235: u64 = prefix_read_sized::<1>(ctx, v234);
    let mut v236: u64 = v198
        .wrapping_add(2147 as u64);
    let mut v237: u64 = prefix_read_sized::<1>(ctx, v236);
    let mut v238: u64 = v237 & (255 as u64);
    let mut v239: u64 = v6
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<8>(ctx, v239, v238);
    let mut v241: u32 = v235 as u32;
    let mut v242: u32 = v189 ^ v241;
    let mut v243: u32 = v242 ^ 59u32;
    let mut v244: u32 = v189 ^ 9u32;
    let mut v245: u8 = (((v58 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v246: u32 = if v245 as i32 != 0 { v243 } else { v244 };
    let mut v247: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v248: u64 = prefix_read_sized::<8>(ctx, v247);
    let mut v249: u64 = v248
        .wrapping_add(3232 as u64);
    let mut v250: u64 = prefix_read_sized::<1>(ctx, v249);
    let mut v251: u64 = v250 & (255 as u64);
    let mut v252: u64 = v6
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<8>(ctx, v252, v251);
    let mut v254: u32 = v246 & 255u32;
    let mut v255: u32 = v254 ^ 61u32;
    let mut v256: u32 = v255 << 1 as u64;
    let mut v257: u32 = v256 & 104u32;
    let mut v258: u32 = v255.wrapping_add(1307565876u32);
    let mut v259: u32 = v258.wrapping_sub(v257);
    let mut v260: u64 = v259 as u64;
    let mut v261: u64 = v6
        .wrapping_add(18446744073709551384 as u64);
    let mut v262: u64 = prefix_read_sized::<8>(ctx, v261);
    let mut v263: u64 = v262
        .wrapping_add(4734 as u64);
    let mut v264: u64 = prefix_read_sized::<1>(ctx, v263);
    let mut v265: u64 = v264 & (255 as u64);
    let mut v266: u64 = v6
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<8>(ctx, v266, v265);
    let mut v268: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v269: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v270: u64 = v269
        .wrapping_add(4165 as u64);
    let mut v271: u64 = prefix_read_sized::<1>(ctx, v270);
    let mut v272: u64 = v271 & (255 as u64);
    let mut v273: u64 = v6
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<8>(ctx, v273, v272);
    let mut v275: u64 = v10
        .wrapping_add(5098 as u64);
    let mut v276: u64 = prefix_read_sized::<1>(ctx, v275);
    let mut v277: u64 = v276 & (255 as u64);
    let mut v278: u64 = v6
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<8>(ctx, v278, v277);
    let mut v280: u64 = v248
        .wrapping_add(4256 as u64);
    let mut v281: u64 = prefix_read_sized::<1>(ctx, v280);
    let mut v282: u64 = v281 & (255 as u64);
    let mut v283: u64 = v6
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v283, v282);
    let mut v285: u64 = v203
        .wrapping_add(5265 as u64);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v285);
    let mut v287: u64 = v286 & (255 as u64);
    let mut v288: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v288, v287);
    let mut v290: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291
        .wrapping_add(4309 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u64 = v293 & (255 as u64);
    let mut v295: u64 = v6
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v295, v294);
    let mut v297: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v298: u64 = prefix_read_sized::<8>(ctx, v297);
    let mut v299: u64 = v298
        .wrapping_add(501 as u64);
    let mut v300: u64 = prefix_read_sized::<1>(ctx, v299);
    let mut v301: u64 = v300 & (255 as u64);
    let mut v302: u64 = v6
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v302, v301);
    let mut v304: u64 = v298
        .wrapping_add(5280 as u64);
    let mut v305: u64 = prefix_read_sized::<1>(ctx, v304);
    let mut v306: u64 = v305 & (255 as u64);
    let mut v307: u64 = v6
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v307, v306);
    let mut v309: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v310: u64 = prefix_read_sized::<8>(ctx, v309);
    let mut v311: u64 = v310
        .wrapping_add(3452 as u64);
    let mut v312: u64 = prefix_read_sized::<1>(ctx, v311);
    let mut v313: u64 = v312 & (255 as u64);
    let mut v314: u64 = v6
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v314, v313);
    let mut v316: u64 = v222
        .wrapping_add(4180 as u64);
    let mut v317: u64 = prefix_read_sized::<1>(ctx, v316);
    let mut v318: u64 = v317 & (255 as u64);
    let mut v319: u64 = v6
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v319, v318);
    let mut v321: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v322: u64 = prefix_read_sized::<8>(ctx, v321);
    let mut v323: u64 = v322
        .wrapping_add(2534 as u64);
    let mut v324: u64 = prefix_read_sized::<1>(ctx, v323);
    let mut v325: u64 = v324 & (255 as u64);
    let mut v326: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v326, v325);
    let mut v328: u64 = v6
        .wrapping_add(18446744073709551392 as u64);
    let mut v329: u64 = prefix_read_sized::<8>(ctx, v328);
    let mut v330: u64 = v329
        .wrapping_add(137 as u64);
    let mut v331: u64 = prefix_read_sized::<1>(ctx, v330);
    let mut v332: u64 = v331 & (255 as u64);
    let mut v333: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v333, v332);
    let mut v335: u64 = v298
        .wrapping_add(2003 as u64);
    let mut v336: u64 = prefix_read_sized::<1>(ctx, v335);
    let mut v337: u64 = v336 & (255 as u64);
    let mut v338: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v338, v337);
    let mut v340: u64 = v322
        .wrapping_add(3649 as u64);
    let mut v341: u64 = prefix_read_sized::<1>(ctx, v340);
    let mut v342: u64 = v341 & (255 as u64);
    let mut v343: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v343, v342);
    let mut v345: u64 = v269
        .wrapping_add(2170 as u64);
    let mut v346: u64 = prefix_read_sized::<1>(ctx, v345);
    let mut v347: u64 = v346 & (255 as u64);
    let mut v348: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v348, v347);
    let mut v350: u64 = v222
        .wrapping_add(5887 as u64);
    let mut v351: u64 = prefix_read_sized::<1>(ctx, v350);
    let mut v352: u64 = v351 & (255 as u64);
    let mut v353: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v353, v352);
    let mut v355: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v356: u64 = prefix_read_sized::<8>(ctx, v355);
    let mut v357: u64 = v356
        .wrapping_add(5189 as u64);
    let mut v358: u64 = prefix_read_sized::<1>(ctx, v357);
    let mut v359: u64 = v358 & (255 as u64);
    let mut v360: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v360, v359);
    let mut v362: u64 = v298
        .wrapping_add(5371 as u64);
    let mut v363: u64 = prefix_read_sized::<1>(ctx, v362);
    let mut v364: u64 = v363 & (255 as u64);
    let mut v365: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v365, v364);
    let mut v367: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v368: u64 = prefix_read_sized::<8>(ctx, v367);
    let mut v369: u64 = v368
        .wrapping_add(1108 as u64);
    let mut v370: u64 = prefix_read_sized::<1>(ctx, v369);
    let mut v371: u64 = v370 & (255 as u64);
    let mut v372: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v372, v371);
    let mut v374: u64 = v10
        .wrapping_add(486 as u64);
    let mut v375: u64 = prefix_read_sized::<1>(ctx, v374);
    let mut v376: u64 = v375 & (255 as u64);
    let mut v377: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v377, v376);
    prefix_write_sized::<4>(ctx, v66, v260);
    let mut v380: u64 = v12 & (4294967295 as u64);
    let mut v381: u8 = ((v380 == (1317516793 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v382: u64 = v12.wrapping_add(1 as u64);
    let mut v383: u64 = v382 & (4294967295 as u64);
    let mut v384: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v385: u64 = prefix_read_sized::<8>(ctx, v384);
    let mut v386: u32 = v385 as u32;
    let mut v387: u32 = v381 as u32;
    let mut v388: u32 = v386.wrapping_sub(v387);
    let mut v389: u64 = v388 as u64;
    prefix_write_sized::<8>(ctx, v384, v389);
    let mut v391: u32 = v386.wrapping_add(v387);
    let mut v392: u64 = v391 as i32 as u64;
    let mut v393: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v394: u64 = v392 << 2 as u64;
    let mut v395: u64 = v393.wrapping_add(v394);
    let mut v396: u64 = prefix_read_sized::<4>(ctx, v395);
    let mut v397: u64 = v396 << 32 as u64;
    let mut v398: u64 = (v397 as i64 >> 32 as u64)
        as u64;
    let mut v399: u64 = p1
        .wrapping_add(3107408 as u64);
    let mut v400: u64 = v398.wrapping_add(v399);
    let mut v401: u8 = ((v400 < v398) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v402: u64 = (18446744073706444207 as u64)
        .wrapping_sub(p1);
    let mut v403: u64 = v402 ^ v398;
    let mut v404: u64 = v400 ^ v398;
    let mut v405: u64 = v404 & v403;
    let mut v406: u8 = ((v400 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v407: u8 = v400 as u8;
    let mut v408: u8 = (v407 as u64 >> 4 as u64)
        as u8;
    let mut v409: u8 = v408 ^ v407;
    let mut v410: u8 = (v409 as u64 >> 2 as u64)
        as u8;
    let mut v411: u8 = v410 ^ v409;
    let mut v412: u8 = (v411 as u64 >> 1 as u64)
        as u8;
    let mut v413: u8 = v412 ^ v411;
    *p0 = v368;
    *v0 = v389;
    *v1 = v400;
    *v2 = v399;
    *v3 = v269;
    *v4 = v329;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v383;
    *v13 = v260;
    *v14 = v206;
    *v15 = v201;
    *v16 = v322;
    *v17 = v196;
    *v18 = v64;
    let mut v430: u8 = v413 << 2 as u64;
    let mut v431: u8 = v430 & 4u8;
    let mut v432: u8 = v401;
    let mut v433: u8 = v431 | v432;
    let mut v434: u8 = v433 ^ 4u8;
    let mut v435: u64 = v434 as u64;
    let mut v436: u64 = (if v406 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v437: u64 = v400 >> 56 as u64;
    let mut v438: u64 = v437 & (128 as u64);
    let mut v439: u64 = v405 >> 52 as u64;
    let mut v440: u64 = v439 & (2048 as u64);
    let mut v441: u64 = v438 | v436;
    let mut v442: u64 = v441 | v440;
    let mut v443: u64 = v442 | v435;
    *v19 = v443;
    *v20 = 2245 as u64;
    let mut v446: u64 = v400.wrapping_sub(p1);
    return v446;
}
pub(crate) unsafe fn temari_spc_key_setup_2f6ef4(ctx: *mut super::prefix_context, 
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
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v22: u64 = v6
        .wrapping_add(18446744073709544392 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v6
        .wrapping_add(18446744073709549984 as u64);
    let mut v25: u64 = prefix_read_sized::<4>(ctx, v24);
    let mut v26: u64 = v23.wrapping_sub(v25);
    let mut v27: u64 = v26 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v22, v27);
    let mut v29: u64 = v6
        .wrapping_add(18446744073709550728 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v6
        .wrapping_add(18446744073709550048 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v30.wrapping_sub(v32);
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v29, v34);
    let mut v36: u64 = v6
        .wrapping_add(18446744073709550856 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v6
        .wrapping_add(18446744073709550136 as u64);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v37.wrapping_sub(v39);
    let mut v41: u64 = v40 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v41);
    let mut v43: u64 = v6
        .wrapping_add(18446744073709544264 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v6
        .wrapping_add(18446744073709550200 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v43, v48);
    let mut v50: u64 = v6
        .wrapping_add(18446744073709550888 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v6
        .wrapping_add(18446744073709550184 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v55);
    let mut v57: u64 = v6
        .wrapping_add(18446744073709544432 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v6
        .wrapping_add(18446744073709550688 as u64);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v58.wrapping_sub(v60);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v57, v62);
    let mut v64: u64 = v6
        .wrapping_add(18446744073709550976 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v6
        .wrapping_add(18446744073709550840 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65.wrapping_sub(v67);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v69);
    let mut v71: u64 = v6
        .wrapping_add(18446744073709541608 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v6
        .wrapping_add(18446744073709550776 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v6
        .wrapping_add(18446744073709541504 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v6
        .wrapping_add(18446744073709550680 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v6
        .wrapping_add(18446744073709541592 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v6
        .wrapping_add(18446744073709550792 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v86.wrapping_sub(v88);
    let mut v90: u64 = v89 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v85, v90);
    let mut v92: u64 = v6
        .wrapping_add(18446744073709541696 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v6
        .wrapping_add(18446744073709550744 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v93.wrapping_sub(v95);
    let mut v97: u64 = v96 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v92, v97);
    let mut v99: u32 = v13 as u32;
    let mut v100: u32 = v99 ^ 50u32;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 88u32;
    let mut v103: u32 = v100.wrapping_sub(v102);
    let mut v104: u64 = v15 & (4294967295 as u64);
    let mut v105: u64 = v104 ^ (50 as u64);
    let mut v106: u64 = v105 << 1 as u64;
    let mut v107: u64 = v106 & (4294967180 as u64);
    let mut v108: u64 = v105.wrapping_sub(v107);
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = v109.wrapping_add(438039750u32);
    let mut v111: u64 = v18 & (4294967295 as u64);
    let mut v112: u64 = v111 ^ (50 as u64);
    let mut v113: u64 = v112 << 1 as u64;
    let mut v114: u64 = v113 & (56 as u64);
    let mut v115: u64 = v112.wrapping_sub(v114);
    let mut v116: u32 = v115 as u32;
    let mut v117: u32 = v116.wrapping_add(1397969948u32);
    let mut v118: u32 = v103 << 16 as u64;
    let mut v119: u32 = v118.wrapping_add(2955673600u32);
    let mut v120: u32 = v119 ^ 2955673600u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 1395654656u32;
    let mut v123: u32 = v120.wrapping_add(697853127u32);
    let mut v124: u32 = v123.wrapping_sub(v122);
    let mut v125: u32 = v110 << 8 as u64;
    let mut v126: u32 = v125 ^ 469026304u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 2338081280u32;
    let mut v129: u32 = v126.wrapping_add(1169040825u32);
    let mut v130: u32 = v129.wrapping_sub(v128);
    let mut v131: u32 = v124 ^ 697853127u32;
    let mut v132: u32 = v130 ^ 1169040825u32;
    let mut v133: u32 = v132 | v131;
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134 & 3621987166u32;
    let mut v136: u32 = v133.wrapping_add(1810993583u32);
    let mut v137: u32 = v136.wrapping_sub(v135);
    let mut v138: u64 = v6
        .wrapping_add(18446744073709550992 as u64);
    let mut v139: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v140: u64 = v139 & (4294967295 as u64);
    let mut v141: u64 = v140 ^ (50 as u64);
    let mut v142: u64 = v141 << 1 as u64;
    let mut v143: u64 = v142 & (310 as u64);
    let mut v144: u64 = v141.wrapping_sub(v143);
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v145.wrapping_add(746828187u32);
    let mut v147: u32 = v137 ^ 1810993583u32;
    let mut v148: u32 = v146 ^ 746828187u32;
    let mut v149: u32 = v148 | v147;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 16096310u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u32 = v152 << 8 as u64;
    let mut v154: u32 = v153.wrapping_add(4207811328u32);
    let mut v155: u32 = v154 ^ 4207811328u32;
    let mut v156: u32 = v155 << 1 as u64;
    let mut v157: u32 = v156 & 1162997248u32;
    let mut v158: u32 = v155.wrapping_add(581498678u32);
    let mut v159: u32 = v158.wrapping_sub(v157);
    let mut v160: u32 = v159 ^ 581498678u32;
    let mut v161: u32 = v117 ^ 1397969948u32;
    let mut v162: u32 = v160 | v161;
    let mut v163: u64 = v162 as u64;
    let mut v164: u64 = v6
        .wrapping_add(18446744073709551000 as u64);
    let mut v165: u64 = prefix_read_sized::<8>(ctx, v164);
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 ^ 50u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 65500u32;
    let mut v170: u32 = v167.wrapping_sub(v169);
    let mut v171: u64 = v6
        .wrapping_add(18446744073709550968 as u64);
    let mut v172: u64 = prefix_read_sized::<8>(ctx, v171);
    let mut v173: u64 = v172 ^ (50 as u64);
    let mut v174: u64 = v172 << 1 as u64;
    let mut v175: u64 = v174 & (146 as u64);
    let mut v176: u64 = v173.wrapping_sub(v175);
    let mut v177: u64 = v6
        .wrapping_add(18446744073709550936 as u64);
    let mut v178: u64 = prefix_read_sized::<8>(ctx, v177);
    let mut v179: u32 = v178 as u32;
    let mut v180: u32 = v179 ^ 50u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 38u32;
    let mut v183: u32 = v180.wrapping_add(111533587u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u32 = v170 << 16 as u64;
    let mut v186: u32 = v185.wrapping_add(3572367360u32);
    let mut v187: u32 = v186 ^ 3572367360u32;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 873332736u32;
    let mut v190: u32 = v187.wrapping_add(436673390u32);
    let mut v191: u32 = v190.wrapping_sub(v189);
    let mut v192: u64 = v176 << 8 as u64;
    let mut v193: u64 = v192
        .wrapping_add(727533824 as u64);
    let mut v194: u64 = v193 & (4294967040 as u64);
    let mut v195: u64 = v194 ^ (727533824 as u64);
    let mut v196: u64 = v195 << 1 as u64;
    let mut v197: u64 = v196 & (2161245184 as u64);
    let mut v198: u64 = v195.wrapping_sub(v197);
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = v199.wrapping_add(1080622712u32);
    let mut v201: u32 = v191 ^ 436673390u32;
    let mut v202: u32 = v200 ^ 1080622712u32;
    let mut v203: u32 = v202 | v201;
    let mut v204: u32 = v203 << 1 as u64;
    let mut v205: u32 = v204 & 1431689918u32;
    let mut v206: u32 = v203.wrapping_add(715844959u32);
    let mut v207: u32 = v206.wrapping_sub(v205);
    let mut v208: u32 = v207 ^ 715844959u32;
    let mut v209: u32 = v184 ^ 111533587u32;
    let mut v210: u32 = v208 | v209;
    let mut v211: u32 = v210 << 1 as u64;
    let mut v212: u32 = v211 & 16121034u32;
    let mut v213: u32 = v210.wrapping_sub(v212);
    let mut v214: u32 = v213 << 8 as u64;
    let mut v215: u32 = v214.wrapping_add(4210976000u32);
    let mut v216: u32 = v215 ^ 4210976000u32;
    let mut v217: u32 = v216 << 1 as u64;
    let mut v218: u32 = v217 & 3050761216u32;
    let mut v219: u32 = v216.wrapping_add(1525380617u32);
    let mut v220: u32 = v219.wrapping_sub(v218);
    let mut v221: u64 = v6
        .wrapping_add(18446744073709551080 as u64);
    let mut v222: u64 = prefix_read_sized::<8>(ctx, v221);
    let mut v223: u64 = v222 & (4294967295 as u64);
    let mut v224: u64 = v223 ^ (50 as u64);
    let mut v225: u64 = v224 << 1 as u64;
    let mut v226: u64 = v225 & (118 as u64);
    let mut v227: u64 = v224.wrapping_sub(v226);
    let mut v228: u32 = v227 as u32;
    let mut v229: u32 = v228.wrapping_add(1986380859u32);
    let mut v230: u32 = v220 ^ 1525380617u32;
    let mut v231: u32 = v229 ^ 1986380859u32;
    let mut v232: u32 = v230 | v231;
    let mut v233: u64 = v232 as u64;
    let mut v234: u64 = v6
        .wrapping_add(18446744073709550960 as u64);
    let mut v235: u64 = prefix_read_sized::<8>(ctx, v234);
    let mut v236: u64 = v235 ^ (50 as u64);
    let mut v237: u64 = v235 << 1 as u64;
    let mut v238: u64 = v237 & (274 as u64);
    let mut v239: u64 = v236.wrapping_sub(v238);
    let mut v240: u64 = v6
        .wrapping_add(18446744073709551024 as u64);
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v240);
    let mut v242: u32 = v241 as u32;
    let mut v243: u32 = v242 ^ 50u32;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 16777184u32;
    let mut v246: u32 = v243.wrapping_sub(v245);
    let mut v247: u32 = v239 as u32;
    let mut v248: u32 = v247 << 16 as u64;
    let mut v249: u32 = v248.wrapping_add(881393664u32);
    let mut v250: u32 = v249 ^ 881393664u32;
    let mut v251: u32 = v250 << 1 as u64;
    let mut v252: u32 = v251 & 1354366976u32;
    let mut v253: u32 = v250.wrapping_add(677235269u32);
    let mut v254: u32 = v253.wrapping_sub(v252);
    let mut v255: u32 = v246 << 8 as u64;
    let mut v256: u32 = v255.wrapping_add(3669684224u32);
    let mut v257: u32 = v256 ^ 3669684224u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 3825526784u32;
    let mut v260: u32 = v257.wrapping_add(1912763443u32);
    let mut v261: u32 = v260.wrapping_sub(v259);
    let mut v262: u32 = v254 ^ 677235269u32;
    let mut v263: u32 = v261 ^ 1912763443u32;
    let mut v264: u32 = v263 | v262;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 960192522u32;
    let mut v267: u32 = v264.wrapping_add(480096261u32);
    let mut v268: u32 = v267.wrapping_sub(v266);
    let mut v269: u64 = v6
        .wrapping_add(18446744073709551016 as u64);
    let mut v270: u64 = prefix_read_sized::<8>(ctx, v269);
    let mut v271: u32 = v270 as u32;
    let mut v272: u32 = v271 ^ 50u32;
    let mut v273: u32 = v272 << 1 as u64;
    let mut v274: u32 = v273 & 204u32;
    let mut v275: u32 = v272.wrapping_add(1077043046u32);
    let mut v276: u32 = v275.wrapping_sub(v274);
    let mut v277: u32 = v268 ^ 480096261u32;
    let mut v278: u32 = v276 ^ 1077043046u32;
    let mut v279: u32 = v277 | v278;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 4115604u32;
    let mut v282: u32 = v279.wrapping_sub(v281);
    let mut v283: u32 = v282 << 8 as u64;
    let mut v284: u32 = v283.wrapping_add(526797312u32);
    let mut v285: u32 = v284 ^ 526797312u32;
    let mut v286: u32 = v285 << 1 as u64;
    let mut v287: u32 = v286 & 2018458624u32;
    let mut v288: u32 = v285.wrapping_add(1009229355u32);
    let mut v289: u32 = v288.wrapping_sub(v287);
    let mut v290: u64 = v6
        .wrapping_add(18446744073709551056 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291 & (4294967295 as u64);
    let mut v293: u64 = v292 ^ (50 as u64);
    let mut v294: u64 = v293 << 1 as u64;
    let mut v295: u64 = v294 & (4294967222 as u64);
    let mut v296: u64 = v293.wrapping_sub(v295);
    let mut v297: u32 = v296 as u32;
    let mut v298: u32 = v297.wrapping_add(692967899u32);
    let mut v299: u32 = v289 ^ 1009229355u32;
    let mut v300: u32 = v298 ^ 692967899u32;
    let mut v301: u32 = v299 | v300;
    let mut v302: u64 = v301 as u64;
    let mut v303: u64 = v6
        .wrapping_add(18446744073709551088 as u64);
    let mut v304: u64 = prefix_read_sized::<8>(ctx, v303);
    let mut v305: u64 = v304 & (4294967295 as u64);
    let mut v306: u64 = v305 ^ (50 as u64);
    let mut v307: u64 = v306 << 1 as u64;
    let mut v308: u64 = v307 & (4294967196 as u64);
    let mut v309: u64 = v306.wrapping_sub(v308);
    let mut v310: u32 = v309 as u32;
    let mut v311: u32 = v310.wrapping_add(1560930510u32);
    let mut v312: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v313: u64 = prefix_read_sized::<8>(ctx, v312);
    let mut v314: u32 = v313 as u32;
    let mut v315: u32 = v314 ^ 50u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316 & 334u32;
    let mut v318: u32 = v315.wrapping_sub(v317);
    let mut v319: u32 = v146 << 16 as u64;
    let mut v320: u32 = v319 ^ 2979725312u32;
    let mut v321: u32 = v320 << 1 as u64;
    let mut v322: u32 = v321 & 315490304u32;
    let mut v323: u32 = v320.wrapping_add(157769006u32);
    let mut v324: u32 = v323.wrapping_sub(v322);
    let mut v325: u32 = v318 << 8 as u64;
    let mut v326: u32 = v325.wrapping_add(200058624u32);
    let mut v327: u32 = v326 ^ 200058624u32;
    let mut v328: u32 = v327 << 1 as u64;
    let mut v329: u32 = v328 & 4131393024u32;
    let mut v330: u32 = v327.wrapping_add(2065696624u32);
    let mut v331: u32 = v330.wrapping_sub(v329);
    let mut v332: u32 = v324 ^ 157769006u32;
    let mut v333: u32 = v331 ^ 2065696624u32;
    let mut v334: u32 = v333 | v332;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 3982069430u32;
    let mut v337: u32 = v334.wrapping_add(1991034715u32);
    let mut v338: u32 = v337.wrapping_sub(v336);
    let mut v339: u64 = v6
        .wrapping_add(18446744073709551208 as u64);
    let mut v340: u64 = prefix_read_sized::<8>(ctx, v339);
    let mut v341: u32 = v340 as u32;
    let mut v342: u32 = v341 ^ 50u32;
    let mut v343: u32 = v342 << 1 as u64;
    let mut v344: u32 = v343 & 170u32;
    let mut v345: u32 = v342.wrapping_add(499581781u32);
    let mut v346: u32 = v345.wrapping_sub(v344);
    let mut v347: u32 = v338 ^ 1991034715u32;
    let mut v348: u32 = v346 ^ 499581781u32;
    let mut v349: u32 = v347 | v348;
    let mut v350: u32 = v349 << 1 as u64;
    let mut v351: u32 = v350 & 11911544u32;
    let mut v352: u32 = v349.wrapping_sub(v351);
    let mut v353: u32 = v352 << 8 as u64;
    let mut v354: u32 = v353.wrapping_add(1524677632u32);
    let mut v355: u32 = v354 ^ 1524677632u32;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 1649445376u32;
    let mut v358: u32 = v355.wrapping_add(824722746u32);
    let mut v359: u32 = v358.wrapping_sub(v357);
    let mut v360: u32 = v359 ^ 824722746u32;
    let mut v361: u32 = v311 ^ 1560930510u32;
    let mut v362: u32 = v360 | v361;
    let mut v363: u64 = v362 as u64;
    let mut v364: u64 = v6
        .wrapping_add(18446744073709551184 as u64);
    let mut v365: u64 = prefix_read_sized::<8>(ctx, v364);
    let mut v366: u32 = v365 as u32;
    let mut v367: u32 = v366 ^ 50u32;
    let mut v368: u32 = v367 << 1 as u64;
    let mut v369: u32 = v368 & 74u32;
    let mut v370: u32 = v367.wrapping_sub(v369);
    let mut v371: u64 = v6
        .wrapping_add(18446744073709551064 as u64);
    let mut v372: u64 = prefix_read_sized::<8>(ctx, v371);
    let mut v373: u64 = v372 ^ (50 as u64);
    let mut v374: u64 = v372 << 1 as u64;
    let mut v375: u64 = v374 & (258 as u64);
    let mut v376: u64 = v373.wrapping_sub(v375);
    let mut v377: u32 = v370 << 16 as u64;
    let mut v378: u32 = v377.wrapping_add(1915027456u32);
    let mut v379: u32 = v378 ^ 1915027456u32;
    let mut v380: u32 = v379 << 1 as u64;
    let mut v381: u32 = v380 & 2177761280u32;
    let mut v382: u32 = v379.wrapping_add(1088895879u32);
    let mut v383: u32 = v382.wrapping_sub(v381);
    let mut v384: u32 = v376 as u32;
    let mut v385: u32 = v384 << 8 as u64;
    let mut v386: u32 = v385.wrapping_add(3567157504u32);
    let mut v387: u32 = v386 ^ 3567157504u32;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 3338399232u32;
    let mut v390: u32 = v387.wrapping_add(1669199711u32);
    let mut v391: u32 = v390.wrapping_sub(v389);
    let mut v392: u32 = v383 ^ 1088895879u32;
    let mut v393: u32 = v391 ^ 1669199711u32;
    let mut v394: u32 = v393 | v392;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 = v395 & 4116528624u32;
    let mut v397: u32 = v394.wrapping_add(2058264312u32);
    let mut v398: u32 = v397.wrapping_sub(v396);
    let mut v399: u64 = v6
        .wrapping_add(18446744073709551104 as u64);
    let mut v400: u64 = prefix_read_sized::<8>(ctx, v399);
    let mut v401: u32 = v400 as u32;
    let mut v402: u32 = v401 ^ 50u32;
    let mut v403: u32 = v402 << 1 as u64;
    let mut v404: u32 = v403 & 4294967206u32;
    let mut v405: u32 = v402.wrapping_add(2079682259u32);
    let mut v406: u32 = v405.wrapping_sub(v404);
    let mut v407: u32 = v398 ^ 2058264312u32;
    let mut v408: u32 = v406 ^ 2079682259u32;
    let mut v409: u32 = v407 | v408;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 8348732u32;
    let mut v412: u32 = v409.wrapping_sub(v411);
    let mut v413: u32 = v412 << 8 as u64;
    let mut v414: u32 = v413.wrapping_add(1068637696u32);
    let mut v415: u32 = v414 ^ 1068637696u32;
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 505885184u32;
    let mut v418: u32 = v415.wrapping_add(252942645u32);
    let mut v419: u32 = v418.wrapping_sub(v417);
    let mut v420: u64 = v6
        .wrapping_add(18446744073709551048 as u64);
    let mut v421: u64 = prefix_read_sized::<8>(ctx, v420);
    let mut v422: u64 = v421 ^ (50 as u64);
    let mut v423: u64 = v421 << 1 as u64;
    let mut v424: u64 = v423 & (24 as u64);
    let mut v425: u64 = v422.wrapping_sub(v424);
    let mut v426: u32 = v425 as u32;
    let mut v427: u32 = v426.wrapping_add(2093334028u32);
    let mut v428: u32 = v419 ^ 252942645u32;
    let mut v429: u32 = v427 ^ 2093334028u32;
    let mut v430: u32 = v428 | v429;
    let mut v431: u64 = v430 as u64;
    let mut v432: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    let mut v433: u64 = prefix_read_sized::<8>(ctx, v432);
    let mut v434: u32 = v433 as u32;
    let mut v435: u32 = v434 ^ 50u32;
    let mut v436: u32 = v435 << 1 as u64;
    let mut v437: u32 = v436 & 65444u32;
    let mut v438: u32 = v435.wrapping_sub(v437);
    let mut v439: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    let mut v440: u64 = prefix_read_sized::<8>(ctx, v439);
    let mut v441: u64 = v440 ^ (50 as u64);
    let mut v442: u64 = v440 << 1 as u64;
    let mut v443: u64 = v442 & (16777104 as u64);
    let mut v444: u64 = v441.wrapping_sub(v443);
    let mut v445: u32 = v438 << 16 as u64;
    let mut v446: u32 = v445.wrapping_add(1204944896u32);
    let mut v447: u32 = v446 ^ 1204944896u32;
    let mut v448: u32 = v447 << 1 as u64;
    let mut v449: u32 = v448 & 1825964032u32;
    let mut v450: u32 = v447.wrapping_add(913017088u32);
    let mut v451: u32 = v450.wrapping_sub(v449);
    let mut v452: u32 = v444 as u32;
    let mut v453: u32 = v452 << 8 as u64;
    let mut v454: u32 = v453.wrapping_add(1249101824u32);
    let mut v455: u32 = v454 ^ 1249101824u32;
    let mut v456: u32 = v455 & 1058798848u32;
    let mut v457: u32 = v454 & 536832u32;
    let mut v458: u32 = v456 ^ v457;
    let mut v459: u32 = v455.wrapping_add(1058262194u32);
    let mut v460: u32 = v458 << 1 as u64;
    let mut v461: u32 = v459.wrapping_sub(v460);
    let mut v462: u32 = v451 ^ 913017088u32;
    let mut v463: u32 = v461 ^ 1058262194u32;
    let mut v464: u32 = v463 | v462;
    let mut v465: u32 = v464 << 1 as u64;
    let mut v466: u32 = v465 & 2098873764u32;
    let mut v467: u32 = v464.wrapping_add(1049436882u32);
    let mut v468: u32 = v467.wrapping_sub(v466);
    let mut v469: u32 = v468 ^ 1049436882u32;
    let mut v470: u32 = v110 ^ 438039750u32;
    let mut v471: u32 = v469 | v470;
    let mut v472: u32 = v471 << 1 as u64;
    let mut v473: u32 = v472 & 14975824u32;
    let mut v474: u32 = v471.wrapping_sub(v473);
    let mut v475: u32 = v474 << 8 as u64;
    let mut v476: u32 = v475.wrapping_add(4064389120u32);
    let mut v477: u32 = v476 ^ 4064389120u32;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 1958863360u32;
    let mut v480: u32 = v477.wrapping_add(979431870u32);
    let mut v481: u32 = v480.wrapping_sub(v479);
    let mut v482: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v483: u64 = prefix_read_sized::<8>(ctx, v482);
    let mut v484: u32 = v483 as u32;
    let mut v485: u32 = v484 ^ 50u32;
    let mut v486: u32 = v485 << 1 as u64;
    let mut v487: u32 = v486 & 202u32;
    let mut v488: u32 = v485.wrapping_add(846181477u32);
    let mut v489: u32 = v488.wrapping_sub(v487);
    let mut v490: u32 = v481 ^ 979431870u32;
    let mut v491: u32 = v489 ^ 846181477u32;
    let mut v492: u32 = v490 | v491;
    let mut v493: u64 = v492 as u64;
    let mut v494: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    let mut v495: u64 = prefix_read_sized::<8>(ctx, v494);
    let mut v496: u32 = v495 as u32;
    let mut v497: u32 = v496 ^ 50u32;
    let mut v498: u32 = v497 << 1 as u64;
    let mut v499: u32 = v498 & 112u32;
    let mut v500: u32 = v497.wrapping_sub(v499);
    let mut v501: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    let mut v502: u64 = prefix_read_sized::<8>(ctx, v501);
    let mut v503: u32 = v502 as u32;
    let mut v504: u32 = v503 ^ 50u32;
    let mut v505: u32 = v504 << 1 as u64;
    let mut v506: u32 = v505 & 30u32;
    let mut v507: u32 = v504.wrapping_sub(v506);
    let mut v508: u32 = v507 << 16 as u64;
    let mut v509: u32 = v508.wrapping_add(1057947648u32);
    let mut v510: u32 = v509 ^ 1057947648u32;
    let mut v511: u32 = v510 << 1 as u64;
    let mut v512: u32 = v511 & 3659005952u32;
    let mut v513: u32 = v510.wrapping_add(1829530423u32);
    let mut v514: u32 = v513.wrapping_sub(v512);
    let mut v515: u32 = v500 << 8 as u64;
    let mut v516: u32 = v515.wrapping_add(3311417344u32);
    let mut v517: u32 = v516 ^ 3311417344u32;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 2621876736u32;
    let mut v520: u32 = v517.wrapping_add(1310938445u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u32 = v514 ^ 1829530423u32;
    let mut v523: u32 = v521 ^ 1310938445u32;
    let mut v524: u32 = v522 | v523;
    let mut v525: u32 = v524 << 1 as u64;
    let mut v526: u32 = v525 & 1298184246u32;
    let mut v527: u32 = v524.wrapping_add(649092123u32);
    let mut v528: u32 = v527.wrapping_sub(v526);
    let mut v529: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    let mut v530: u64 = prefix_read_sized::<8>(ctx, v529);
    let mut v531: u32 = v530 as u32;
    let mut v532: u32 = v531 ^ 50u32;
    let mut v533: u32 = v532 << 1 as u64;
    let mut v534: u32 = v533 & 226u32;
    let mut v535: u32 = v532.wrapping_add(1043474033u32);
    let mut v536: u32 = v535.wrapping_sub(v534);
    let mut v537: u32 = v528 ^ 649092123u32;
    let mut v538: u32 = v536 ^ 1043474033u32;
    let mut v539: u32 = v537 | v538;
    let mut v540: u32 = v539 << 1 as u64;
    let mut v541: u32 = v540 & 7869706u32;
    let mut v542: u32 = v539.wrapping_sub(v541);
    let mut v543: u32 = v542 << 8 as u64;
    let mut v544: u32 = v543.wrapping_add(1007322368u32);
    let mut v545: u32 = v544 ^ 1007322368u32;
    let mut v546: u32 = v545 << 1 as u64;
    let mut v547: u32 = v546 & 198982656u32;
    let mut v548: u32 = v545.wrapping_add(99491478u32);
    let mut v549: u32 = v548.wrapping_sub(v547);
    let mut v550: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    let mut v551: u64 = prefix_read_sized::<8>(ctx, v550);
    let mut v552: u64 = v551 & (4294967295 as u64);
    let mut v553: u64 = v552 ^ (50 as u64);
    let mut v554: u64 = v553 << 1 as u64;
    let mut v555: u64 = v554 & (54 as u64);
    let mut v556: u64 = v553.wrapping_sub(v555);
    let mut v557: u32 = v556 as u32;
    let mut v558: u32 = v557.wrapping_add(1487339547u32);
    let mut v559: u32 = v549 ^ 99491478u32;
    let mut v560: u32 = v558 ^ 1487339547u32;
    let mut v561: u32 = v559 | v560;
    let mut v562: u64 = v561 as u64;
    let mut v563: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v564: u64 = prefix_read_sized::<8>(ctx, v563);
    let mut v565: u32 = v564 as u32;
    let mut v566: u32 = v565 ^ 50u32;
    let mut v567: u32 = v566 << 1 as u64;
    let mut v568: u32 = v567 & 126u32;
    let mut v569: u32 = v566.wrapping_sub(v568);
    let mut v570: u32 = v569 << 16 as u64;
    let mut v571: u32 = v570.wrapping_add(540999680u32);
    let mut v572: u32 = v571 ^ 540999680u32;
    let mut v573: u32 = v572 << 1 as u64;
    let mut v574: u32 = v573 & 3201433600u32;
    let mut v575: u32 = v572.wrapping_add(1600760386u32);
    let mut v576: u32 = v575.wrapping_sub(v574);
    let mut v577: u32 = v328 & 2220619264u32;
    let mut v578: u32 = 0u32.wrapping_sub(v577);
    let mut v579: u64 = v578 as u64;
    let mut v580: u32 = v327.wrapping_add(1110309766u32);
    let mut v581: u32 = v580.wrapping_sub(v577);
    let mut v582: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v583: u64 = prefix_read_sized::<8>(ctx, v582);
    let mut v584: u64 = v583
        .wrapping_add(4 as u64);
    let mut v585: u64 = v584 & (4294967295 as u64);
    let mut v586: u32 = v576 ^ 1600760386u32;
    let mut v587: u32 = v581 ^ 1110309766u32;
    let mut v588: u32 = v586 | v587;
    let mut v589: u32 = v588 << 1 as u64;
    let mut v590: u32 = v589 & 3704286528u32;
    let mut v591: u32 = v588.wrapping_add(1852143264u32);
    let mut v592: u32 = v591.wrapping_sub(v590);
    let mut v593: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v594: u64 = prefix_read_sized::<8>(ctx, v593);
    let mut v595: u32 = v594 as u32;
    let mut v596: u32 = v595 ^ 50u32;
    let mut v597: u32 = v595 << 1 as u64;
    let mut v598: u32 = v597 & 152u32;
    let mut v599: u32 = v596.wrapping_add(1062894156u32);
    let mut v600: u32 = v599.wrapping_sub(v598);
    let mut v601: u64 = v6
        .wrapping_add(18446744073709544456 as u64);
    prefix_write_sized::<8>(ctx, v601, v163);
    let mut v603: u32 = v162 << 1 as u64;
    let mut v604: u64 = v603 as u64;
    prefix_write_sized::<4>(ctx, v593, v604);
    let mut v606: u32 = v592 ^ 1852143264u32;
    let mut v607: u32 = v600 ^ 1062894156u32;
    let mut v608: u32 = v606 | v607;
    let mut v609: u32 = v608 << 1 as u64;
    let mut v610: u32 = v609 & 9096764u32;
    let mut v611: u32 = v608.wrapping_sub(v610);
    let mut v612: u32 = v611 << 8 as u64;
    let mut v613: u32 = v612.wrapping_add(3311869440u32);
    let mut v614: u32 = v613 ^ 3311869440u32;
    let mut v615: u32 = v614 << 1 as u64;
    let mut v616: u32 = v615 & 1860595200u32;
    let mut v617: u32 = v614.wrapping_add(930297743u32);
    let mut v618: u32 = v617.wrapping_sub(v616);
    let mut v619: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    let mut v620: u64 = prefix_read_sized::<8>(ctx, v619);
    let mut v621: u32 = v620 as u32;
    let mut v622: u32 = v621 ^ 50u32;
    let mut v623: u32 = v622 << 1 as u64;
    let mut v624: u32 = v623 & 116u32;
    let mut v625: u32 = v622.wrapping_add(1707952698u32);
    let mut v626: u32 = v625.wrapping_sub(v624);
    let mut v627: u32 = v232 << 1 as u64;
    let mut v628: u64 = v627 as u64;
    prefix_write_sized::<4>(ctx, v619, v628);
    let mut v630: u32 = v618 ^ 930297743u32;
    let mut v631: u32 = v626 ^ 1707952698u32;
    let mut v632: u32 = v630 | v631;
    let mut v633: u64 = v632 as u64;
    let mut v634: u64 = v583 << 32 as u64;
    let mut v635: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v636: u64 = (v634 as i64 >> 30 as u64)
        as u64;
    let mut v637: u64 = v636.wrapping_add(v635);
    let mut v638: u64 = prefix_read_sized::<4>(ctx, v637);
    let mut v639: u64 = v638 << 32 as u64;
    let mut v640: u64 = (v639 as i64 >> 32 as u64)
        as u64;
    let mut v641: u64 = p1
        .wrapping_add(3108596 as u64);
    let mut v642: u64 = v640.wrapping_add(v641);
    let mut v643: u8 = ((v642 < v641) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v644: u64 = (18446744073706443019 as u64)
        .wrapping_sub(p1);
    let mut v645: u64 = v644 ^ v640;
    let mut v646: u64 = v642 ^ v641;
    let mut v647: u64 = v646 & v645;
    let mut v648: u8 = ((v642 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v649: u8 = v642 as u8;
    let mut v650: u8 = (v649 as u64 >> 4 as u64)
        as u8;
    let mut v651: u8 = v650 ^ v649;
    let mut v652: u8 = (v651 as u64 >> 2 as u64)
        as u8;
    let mut v653: u8 = v652 ^ v651;
    let mut v654: u8 = (v653 as u64 >> 1 as u64)
        as u8;
    let mut v655: u8 = v654 ^ v653;
    let mut v656: u64 = v6
        .wrapping_add(18446744073709544448 as u64);
    prefix_write_sized::<8>(ctx, v656, v302);
    let mut v658: u32 = v301 << 1 as u64;
    let mut v659: u64 = v658 as u64;
    prefix_write_sized::<4>(ctx, v494, v659);
    let mut v661: u32 = v362 << 1 as u64;
    let mut v662: u64 = v661 as u64;
    prefix_write_sized::<4>(ctx, v529, v662);
    let mut v664: u32 = v430 << 1 as u64;
    let mut v665: u64 = v664 as u64;
    prefix_write_sized::<4>(ctx, v550, v665);
    let mut v667: u32 = v492 << 1 as u64;
    let mut v668: u64 = v667 as u64;
    prefix_write_sized::<4>(ctx, v563, v668);
    let mut v670: u32 = v561 << 1 as u64;
    let mut v671: u64 = v670 as u64;
    prefix_write_sized::<4>(ctx, v312, v671);
    let mut v673: u64 = v6
        .wrapping_add(18446744073709544464 as u64);
    prefix_write_sized::<8>(ctx, v673, v633);
    let mut v675: u32 = v632 << 1 as u64;
    let mut v676: u64 = v675 as u64;
    prefix_write_sized::<4>(ctx, v582, v676);
    let mut v678: u64 = p1
        .wrapping_add(3111008 as u64);
    let mut v679: u64 = v642.wrapping_sub(p1);
    *p0 = 1575099326 as u64;
    *v0 = v579;
    *v1 = v633;
    *v2 = v678;
    *v3 = v642;
    *v4 = v585;
    *v5 = v6;
    *v7 = v8;
    *v9 = 2859588109 as u64;
    *v10 = v431;
    *v11 = v635;
    *v12 = v562;
    *v14 = v163;
    *v16 = v363;
    *v17 = v493;
    *v19 = v233;
    let mut v696: u8 = v655 << 2 as u64;
    let mut v697: u8 = v696 & 4u8;
    let mut v698: u8 = v643;
    let mut v699: u8 = v697 | v698;
    let mut v700: u8 = v699 ^ 4u8;
    let mut v701: u64 = v700 as u64;
    let mut v702: u64 = (if v648 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v703: u64 = v642 >> 56 as u64;
    let mut v704: u64 = v703 & (128 as u64);
    let mut v705: u64 = v647 >> 52 as u64;
    let mut v706: u64 = v705 & (2048 as u64);
    let mut v707: u64 = v704 | v702;
    let mut v708: u64 = v707 | v706;
    let mut v709: u64 = v708 | v701;
    *v20 = v709;
    *v21 = 2245 as u64;
    return v679;
}
