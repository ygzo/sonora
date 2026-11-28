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
use super::super::memory::{memset};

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
pub(crate) unsafe fn temari_spc_prefix_material_26583f(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v3 as u32;
    let mut v31: u32 = v27 as u32;
    let mut v32: u32 = v31.wrapping_add(v30);
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33.wrapping_add(3836005452u32);
    let mut v35: u32 = v34 & 2224833494u32;
    let mut v36: u32 = v32.wrapping_add(882935825u32);
    let mut v37: u32 = v36.wrapping_sub(v35);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v8 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 30 as u64)
        as u64;
    let mut v41: u64 = v40.wrapping_add(v1);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 32 as u64)
        as u64;
    let mut v45: u64 = p1
        .wrapping_add(2512959 as u64);
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u8 = ((v46 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = (18446744073707038656 as u64)
        .wrapping_sub(p1);
    let mut v49: u64 = v48 ^ v44;
    let mut v50: u64 = v46 ^ v44;
    let mut v51: u64 = v50 & v49;
    let mut v52: u8 = ((v46 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u8 = v46 as u8;
    let mut v54: u8 = (v53 as u64 >> 4 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (v55 as u64 >> 2 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    let mut v58: u8 = (v57 as u64 >> 1 as u64) as u8;
    let mut v59: u8 = v58 ^ v57;
    let mut v60: u64 = v10
        .wrapping_add(18446744073709551344 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = p1
        .wrapping_add(2489709 as u64);
    let mut v63: u64 = v46.wrapping_sub(p1);
    *p0 = v46;
    *v0 = v1;
    *v2 = v38;
    *v4 = v5;
    *v6 = v45;
    *v7 = v61;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v62;
    *v24 = v25;
    *v26 = v27;
    let mut v80: u8 = v59 << 2 as u64;
    let mut v81: u8 = v80 & 4u8;
    let mut v82: u8 = v47;
    let mut v83: u8 = v81 | v82;
    let mut v84: u8 = v83 ^ 4u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v46 >> 56 as u64;
    let mut v88: u64 = v87 & (128 as u64);
    let mut v89: u64 = v51 >> 52 as u64;
    let mut v90: u64 = v89 & (2048 as u64);
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v28 = v93;
    *v29 = 2245 as u64;
    return v63;
}
pub(crate) unsafe fn temari_spc_prefix_material_2658c3(ctx: *mut super::prefix_context, 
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
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v28: u32 = v17 as u32;
    let mut v29: u32 = v28 & 4290772991u32;
    let mut v30: u32 = v28 << 1 as u64;
    let mut v31: u32 = v30 & 158384176u32;
    let mut v32: u32 = v29.wrapping_add(79192088u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u32 = v2 as u32;
    let mut v35: u32 = v4 as u32;
    let mut v36: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v35 as u64
    } else {
        (v35 as u64)
            << (13 as u64 & 31 as u64)
            | v35 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v37: u32 = v33 ^ v34;
    let mut v38: u32 = v37 ^ 3104423436u32;
    let mut v39: u32 = v15 as u32;
    let mut v40: u32 = v36.wrapping_add(v39);
    let mut v41: u32 = v40.wrapping_add(2172652683u32);
    let mut v42: u32 = v41.wrapping_add(v38);
    let mut v43: u32 = v42 ^ 1576647678u32;
    let mut v44: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v25 as u32;
    let mut v48: u32 = v42 << 1 as u64;
    let mut v49: u32 = v48 & 3153295356u32;
    let mut v50: u32 = v39.wrapping_add(2247852726u32);
    let mut v51: u32 = v50.wrapping_add(v47);
    let mut v52: u32 = v51.wrapping_add(v46);
    let mut v53: u32 = v52.wrapping_add(v43);
    let mut v54: u32 = v53.wrapping_add(v49);
    let mut v55: u32 = v40.wrapping_add(2172652682u32);
    let mut v56: u32 = v23 as u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57.wrapping_add(4165444596u32);
    let mut v59: u32 = v58 & 3457834860u32;
    let mut v60: u32 = v56.wrapping_add(1664156080u32);
    let mut v61: u32 = v60.wrapping_sub(v59);
    let mut v62: u32 = v55 ^ v61;
    let mut v63: u32 = v62 ^ 1728917430u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 677077018u32;
    let mut v66: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v54 as u64
    } else {
        (v54 as u64)
            << (25 as u64 & 31 as u64)
            | v54 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v67: u32 = v63.wrapping_add(338538509u32);
    let mut v68: u32 = v67.wrapping_sub(v65);
    let mut v69: u32 = v66.wrapping_add(v47);
    let mut v70: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u32 = v71 as u32;
    let mut v73: u32 = v68 ^ 338538509u32;
    let mut v74: u32 = v69.wrapping_add(3964820369u32);
    let mut v75: u32 = v74.wrapping_add(v73);
    let mut v76: u32 = v75 ^ 3220168135u32;
    let mut v77: u32 = v75 << 1 as u64;
    let mut v78: u32 = v77 & 2145368974u32;
    let mut v79: u32 = v56.wrapping_add(1399119152u32);
    let mut v80: u32 = v79.wrapping_add(v47);
    let mut v81: u32 = v80.wrapping_add(v72);
    let mut v82: u32 = v81.wrapping_add(v76);
    let mut v83: u32 = v82.wrapping_add(v78);
    let mut v84: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v83 as u64
    } else {
        (v83 as u64)
            << (12 as u64 & 31 as u64)
            | v83 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v85: u32 = v84.wrapping_add(v28);
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 1295993588u32;
    let mut v88: u32 = v85.wrapping_sub(v87);
    let mut v89: u32 = v88.wrapping_add(647996794u32);
    let mut v90: u64 = v19 & (1295993588 as u64);
    let mut v91: u64 = (0 as u64)
        .wrapping_sub(v90);
    let mut v92: u64 = v91 & (4294967292 as u64);
    let mut v93: u64 = v9
        .wrapping_add(18446744073709551368 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v94.wrapping_sub(v90);
    let mut v96: u32 = v95 as u32;
    let mut v97: u32 = v96.wrapping_add(647996794u32);
    let mut v98: u32 = v89 ^ v97;
    let mut v99: u32 = v89 ^ 647996794u32;
    let mut v100: u32 = v94 as u32;
    let mut v101: u32 = v99 & v100;
    let mut v102: u32 = v101 ^ 536879110u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 2099372252u32;
    let mut v105: u32 = v102.wrapping_sub(v104);
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v106.wrapping_add(2099372252u32);
    let mut v108: u32 = v107 ^ 1268406308u32;
    let mut v109: u32 = v108.wrapping_add(v98);
    let mut v110: u64 = v109 as u64;
    let mut v111: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v112: u64 = prefix_read_sized::<4>(ctx, v111);
    let mut v113: u64 = v112.wrapping_add(v17);
    let mut v114: u64 = v113 & (4294967295 as u64);
    let mut v115: u64 = v9
        .wrapping_add(18446744073709551336 as u64);
    let mut v116: u64 = prefix_read_sized::<8>(ctx, v115);
    prefix_write_sized::<4>(ctx, v116, v114);
    let mut v118: u64 = v9
        .wrapping_add(18446744073709551216 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = v55.wrapping_add(v120);
    let mut v122: u64 = v121 as u64;
    let mut v123: u64 = v116
        .wrapping_add(4 as u64);
    prefix_write_sized::<4>(ctx, v123, v122);
    let mut v125: u64 = v9
        .wrapping_add(18446744073709551240 as u64);
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v125);
    let mut v127: u32 = v126 as u32;
    let mut v128: u32 = v74.wrapping_add(v127);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v116
        .wrapping_add(8 as u64);
    prefix_write_sized::<4>(ctx, v130, v129);
    let mut v132: u32 = v105 << 2 as u64;
    let mut v133: u32 = v132.wrapping_add(4198744504u32);
    let mut v134: u32 = v133 & 3984060904u32;
    let mut v135: u32 = v134 ^ 1749238176u32;
    let mut v136: u32 = v135.wrapping_add(v109);
    let mut v137: u32 = v136.wrapping_add(2302936844u32);
    let mut v138: u8 = ((v136 > 1992030451 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v139: u32 = 1992030451u32.wrapping_sub(v136);
    let mut v140: u32 = v139 & v136;
    let mut v141: u8 = ((v137 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v142: u8 = v137 as u8;
    let mut v143: u8 = (v142 as u64 >> 4 as u64)
        as u8;
    let mut v144: u8 = v143 ^ v142;
    let mut v145: u8 = (v144 as u64 >> 2 as u64)
        as u8;
    let mut v146: u8 = v145 ^ v144;
    let mut v147: u8 = (v146 as u64 >> 1 as u64)
        as u8;
    let mut v148: u8 = v147 ^ v146;
    let mut v149: u64 = v137 as u64;
    let mut v150: u64 = v116
        .wrapping_add(12 as u64);
    prefix_write_sized::<4>(ctx, v150, v149);
    let mut v152: u64 = v9
        .wrapping_add(18446744073709551432 as u64);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v152);
    let mut v154: u64 = v153 & (4294967295 as u64);
    let mut v155: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v156: u64 = v9
        .wrapping_add(18446744073709550920 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v159: u64 = prefix_read_sized::<8>(ctx, v158);
    let mut v160: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v160);
    let mut v162: u64 = p1
        .wrapping_add(2489664 as u64);
    let mut v163: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u64 = v164.wrapping_sub(p1);
    *p0 = 1710884770 as u64;
    *v0 = v162;
    *v1 = v154;
    *v3 = v110;
    *v5 = v116;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v161;
    *v13 = v159;
    *v14 = v15;
    *v16 = v155;
    *v18 = v92;
    *v20 = v21;
    *v22 = v153;
    *v24 = v157;
    let mut v182: u8 = v148 << 2 as u64;
    let mut v183: u8 = v182 & 4u8;
    let mut v184: u8 = v138;
    let mut v185: u8 = v183 | v184;
    let mut v186: u8 = v185 ^ 4u8;
    let mut v187: u64 = v186 as u64;
    let mut v188: u64 = (if v141 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v189: u32 = (v137 as u64 >> 24 as u64)
        as u32;
    let mut v190: u32 = v189 & 128u32;
    let mut v191: u64 = v190 as u64;
    let mut v192: u32 = (v140 as u64 >> 20 as u64)
        as u32;
    let mut v193: u32 = v192 & 2048u32;
    let mut v194: u64 = v193 as u64;
    let mut v195: u64 = v188 | v191;
    let mut v196: u64 = v195 | v194;
    let mut v197: u64 = v196 | v187;
    *v26 = v197;
    *v27 = 2245 as u64;
    return v165;
}
pub(crate) unsafe fn temari_spc_prefix_material_265cdb(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v7
        .wrapping_add(18446744073709534096 as u64);
    prefix_write_sized::<8>(ctx, v28, v13);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709551184 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709538152 as u64);
    let mut v33: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v32, v33);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709550960 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709533960 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v7
        .wrapping_add(18446744073709538316 as u64);
    let mut v40: u64 = v11 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v39, v40);
    let mut v42: u64 = v7
        .wrapping_add(18446744073709551024 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709533800 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v7
        .wrapping_add(18446744073709551016 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v7
        .wrapping_add(18446744073709531768 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709535696 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709531952 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v7
        .wrapping_add(18446744073709551208 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709533248 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v51);
    let mut v63: u64 = v51.wrapping_add(3 as u64);
    let mut v64: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v65: u64 = v64 & (255 as u64);
    prefix_write_sized::<1>(ctx, v51, v65);
    let mut v67: u64 = v62 & (255 as u64);
    prefix_write_sized::<1>(ctx, v63, v67);
    let mut v69: u64 = v51.wrapping_add(1 as u64);
    let mut v70: u64 = prefix_read_sized::<2>(ctx, v69);
    let mut v71: u16 = v70 as u16;
    let mut v72: u16 = v71.swap_bytes() as u16;
    let mut v73: u64 = v72 as u64;
    prefix_write_sized::<2>(ctx, v69, v73);
    let mut v75: u64 = v51.wrapping_add(4 as u64);
    let mut v76: u64 = prefix_read_sized::<1>(ctx, v75);
    let mut v77: u64 = v51.wrapping_add(7 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u64 = v78 & (255 as u64);
    prefix_write_sized::<1>(ctx, v75, v79);
    let mut v81: u64 = v76 & (255 as u64);
    prefix_write_sized::<1>(ctx, v77, v81);
    let mut v83: u64 = v51.wrapping_add(5 as u64);
    let mut v84: u64 = prefix_read_sized::<2>(ctx, v83);
    let mut v85: u16 = v84 as u16;
    let mut v86: u16 = v85.swap_bytes() as u16;
    let mut v87: u64 = v86 as u64;
    prefix_write_sized::<2>(ctx, v83, v87);
    let mut v89: u64 = v51.wrapping_add(8 as u64);
    let mut v90: u64 = prefix_read_sized::<1>(ctx, v89);
    let mut v91: u64 = v51.wrapping_add(11 as u64);
    let mut v92: u64 = prefix_read_sized::<1>(ctx, v91);
    let mut v93: u64 = v92 & (255 as u64);
    prefix_write_sized::<1>(ctx, v89, v93);
    let mut v95: u64 = v90 & (255 as u64);
    prefix_write_sized::<1>(ctx, v91, v95);
    let mut v97: u64 = v51.wrapping_add(9 as u64);
    let mut v98: u64 = prefix_read_sized::<2>(ctx, v97);
    let mut v99: u16 = v98 as u16;
    let mut v100: u16 = v99.swap_bytes() as u16;
    let mut v101: u64 = v100 as u64;
    prefix_write_sized::<2>(ctx, v97, v101);
    let mut v103: u64 = v51
        .wrapping_add(12 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u64 = v51
        .wrapping_add(15 as u64);
    let mut v106: u64 = prefix_read_sized::<1>(ctx, v105);
    let mut v107: u64 = v106 & (255 as u64);
    prefix_write_sized::<1>(ctx, v103, v107);
    let mut v109: u64 = v104 & (255 as u64);
    prefix_write_sized::<1>(ctx, v105, v109);
    let mut v111: u64 = v51
        .wrapping_add(13 as u64);
    let mut v112: u64 = prefix_read_sized::<2>(ctx, v111);
    let mut v113: u16 = v112 as u16;
    let mut v114: u16 = v113.swap_bytes() as u16;
    let mut v115: u64 = v114 as u64;
    prefix_write_sized::<2>(ctx, v111, v115);
    let mut v117: u64 = v64 << 1 as u64;
    let mut v118: u64 = v117 & (100 as u64);
    let mut v119: u64 = v64
        .wrapping_add(50 as u64);
    let mut v120: u64 = v119.wrapping_sub(v118);
    let mut v121: u64 = v120 & (255 as u64);
    prefix_write_sized::<1>(ctx, v47, v121);
    let mut v123: u64 = prefix_read_sized::<1>(ctx, v69);
    let mut v124: u64 = v123 << 1 as u64;
    let mut v125: u64 = v124 & (100 as u64);
    let mut v126: u64 = v123
        .wrapping_add(50 as u64);
    let mut v127: u64 = v126.wrapping_sub(v125);
    let mut v128: u64 = v47.wrapping_add(1 as u64);
    let mut v129: u64 = v127 & (255 as u64);
    prefix_write_sized::<1>(ctx, v128, v129);
    let mut v131: u64 = v51.wrapping_add(2 as u64);
    let mut v132: u64 = prefix_read_sized::<1>(ctx, v131);
    let mut v133: u64 = v132 << 1 as u64;
    let mut v134: u64 = v133 & (100 as u64);
    let mut v135: u64 = v132
        .wrapping_add(50 as u64);
    let mut v136: u64 = v135.wrapping_sub(v134);
    let mut v137: u64 = v47.wrapping_add(2 as u64);
    let mut v138: u64 = v136 & (255 as u64);
    prefix_write_sized::<1>(ctx, v137, v138);
    let mut v140: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v141: u64 = v140 << 1 as u64;
    let mut v142: u64 = v141 & (100 as u64);
    let mut v143: u64 = v140
        .wrapping_add(50 as u64);
    let mut v144: u64 = v143.wrapping_sub(v142);
    let mut v145: u64 = v47.wrapping_add(3 as u64);
    let mut v146: u64 = v144 & (255 as u64);
    prefix_write_sized::<1>(ctx, v145, v146);
    let mut v148: u64 = prefix_read_sized::<1>(ctx, v75);
    let mut v149: u64 = v148 << 1 as u64;
    let mut v150: u64 = v149 & (100 as u64);
    let mut v151: u64 = v148
        .wrapping_add(50 as u64);
    let mut v152: u64 = v151.wrapping_sub(v150);
    let mut v153: u64 = v47.wrapping_add(4 as u64);
    let mut v154: u64 = v152 & (255 as u64);
    prefix_write_sized::<1>(ctx, v153, v154);
    let mut v156: u64 = prefix_read_sized::<1>(ctx, v83);
    let mut v157: u64 = v156 << 1 as u64;
    let mut v158: u64 = v157 & (100 as u64);
    let mut v159: u64 = v156
        .wrapping_add(50 as u64);
    let mut v160: u64 = v159.wrapping_sub(v158);
    let mut v161: u64 = v47.wrapping_add(5 as u64);
    let mut v162: u64 = v160 & (255 as u64);
    prefix_write_sized::<1>(ctx, v161, v162);
    let mut v164: u64 = v51.wrapping_add(6 as u64);
    let mut v165: u64 = prefix_read_sized::<1>(ctx, v164);
    let mut v166: u64 = v165 << 1 as u64;
    let mut v167: u64 = v166 & (100 as u64);
    let mut v168: u64 = v165
        .wrapping_add(50 as u64);
    let mut v169: u64 = v168.wrapping_sub(v167);
    let mut v170: u64 = v47.wrapping_add(6 as u64);
    let mut v171: u64 = v169 & (255 as u64);
    prefix_write_sized::<1>(ctx, v170, v171);
    let mut v173: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v174: u64 = v173 << 1 as u64;
    let mut v175: u64 = v174 & (100 as u64);
    let mut v176: u64 = v173
        .wrapping_add(50 as u64);
    let mut v177: u64 = v176.wrapping_sub(v175);
    let mut v178: u64 = v47.wrapping_add(7 as u64);
    let mut v179: u64 = v177 & (255 as u64);
    prefix_write_sized::<1>(ctx, v178, v179);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v89);
    let mut v182: u64 = v181 << 1 as u64;
    let mut v183: u64 = v182 & (100 as u64);
    let mut v184: u64 = v181
        .wrapping_add(50 as u64);
    let mut v185: u64 = v184.wrapping_sub(v183);
    let mut v186: u64 = v47.wrapping_add(8 as u64);
    let mut v187: u64 = v185 & (255 as u64);
    prefix_write_sized::<1>(ctx, v186, v187);
    let mut v189: u64 = prefix_read_sized::<1>(ctx, v97);
    let mut v190: u64 = v189 << 1 as u64;
    let mut v191: u64 = v190 & (100 as u64);
    let mut v192: u64 = v189
        .wrapping_add(50 as u64);
    let mut v193: u64 = v192.wrapping_sub(v191);
    let mut v194: u64 = v47.wrapping_add(9 as u64);
    let mut v195: u64 = v193 & (255 as u64);
    prefix_write_sized::<1>(ctx, v194, v195);
    let mut v197: u64 = v51
        .wrapping_add(10 as u64);
    let mut v198: u64 = prefix_read_sized::<1>(ctx, v197);
    let mut v199: u64 = v198 << 1 as u64;
    let mut v200: u64 = v199 & (100 as u64);
    let mut v201: u64 = v198
        .wrapping_add(50 as u64);
    let mut v202: u64 = v201.wrapping_sub(v200);
    let mut v203: u64 = v47
        .wrapping_add(10 as u64);
    let mut v204: u64 = v202 & (255 as u64);
    prefix_write_sized::<1>(ctx, v203, v204);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v91);
    let mut v207: u64 = v206 << 1 as u64;
    let mut v208: u64 = v207 & (100 as u64);
    let mut v209: u64 = v206
        .wrapping_add(50 as u64);
    let mut v210: u64 = v209.wrapping_sub(v208);
    let mut v211: u64 = v47
        .wrapping_add(11 as u64);
    let mut v212: u64 = v210 & (255 as u64);
    prefix_write_sized::<1>(ctx, v211, v212);
    let mut v214: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v215: u64 = v214 << 1 as u64;
    let mut v216: u64 = v215 & (100 as u64);
    let mut v217: u64 = v214
        .wrapping_add(50 as u64);
    let mut v218: u64 = v217.wrapping_sub(v216);
    let mut v219: u64 = v47
        .wrapping_add(12 as u64);
    let mut v220: u64 = v218 & (255 as u64);
    prefix_write_sized::<1>(ctx, v219, v220);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v111);
    let mut v223: u64 = v222 << 1 as u64;
    let mut v224: u64 = v223 & (100 as u64);
    let mut v225: u64 = v222
        .wrapping_add(50 as u64);
    let mut v226: u64 = v225.wrapping_sub(v224);
    let mut v227: u64 = v47
        .wrapping_add(13 as u64);
    let mut v228: u64 = v226 & (255 as u64);
    prefix_write_sized::<1>(ctx, v227, v228);
    let mut v230: u64 = v51
        .wrapping_add(14 as u64);
    let mut v231: u64 = prefix_read_sized::<1>(ctx, v230);
    let mut v232: u64 = v231 << 1 as u64;
    let mut v233: u64 = v232 & (100 as u64);
    let mut v234: u64 = v231
        .wrapping_add(50 as u64);
    let mut v235: u64 = v234.wrapping_sub(v233);
    let mut v236: u64 = v47
        .wrapping_add(14 as u64);
    let mut v237: u64 = v235 & (255 as u64);
    prefix_write_sized::<1>(ctx, v236, v237);
    let mut v239: u64 = prefix_read_sized::<1>(ctx, v105);
    let mut v240: u64 = v239 << 1 as u64;
    let mut v241: u64 = v240 & (100 as u64);
    let mut v242: u64 = v239
        .wrapping_add(50 as u64);
    let mut v243: u64 = v242.wrapping_sub(v241);
    let mut v244: u64 = v47
        .wrapping_add(15 as u64);
    let mut v245: u64 = v243 & (255 as u64);
    prefix_write_sized::<1>(ctx, v244, v245);
    let mut v247: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v248: *mut u64 = (p0 as *mut u8)
        .offset((144 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    prefix_write_sized::<8>(ctx, v247, 0 as u64);
    let mut v250: u64 = v247
        .wrapping_add(8 as u64);
    prefix_write_sized::<8>(ctx, v250, 0 as u64);
    let mut v252: u64 = v247
        .wrapping_add(16 as u64);
    prefix_write_sized::<8>(ctx, v252, 9111210192106784101 as u64);
    let mut v254: u64 = v23 << 32 as u64;
    let mut v255: u64 = v254
        .wrapping_add(17265768529920 as u64);
    let mut v256: u64 = (v255 as i64 >> 30 as u64)
        as u64;
    let mut v257: u64 = v256.wrapping_add(v17);
    let mut v258: u64 = prefix_read_sized::<4>(ctx, v257);
    let mut v259: u64 = v258 << 32 as u64;
    let mut v260: u64 = (v259 as i64 >> 32 as u64)
        as u64;
    let mut v261: u64 = p1
        .wrapping_add(2514139 as u64);
    let mut v262: u64 = v260.wrapping_add(v261);
    let mut v263: u8 = ((v262 < v261) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v264: u64 = (18446744073707037476 as u64)
        .wrapping_sub(p1);
    let mut v265: u64 = v264 ^ v260;
    let mut v266: u64 = v262 ^ v261;
    let mut v267: u64 = v266 & v265;
    let mut v268: u8 = ((v262 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v269: u8 = v262 as u8;
    let mut v270: u8 = (v269 as u64 >> 4 as u64)
        as u8;
    let mut v271: u8 = v270 ^ v269;
    let mut v272: u8 = (v271 as u64 >> 2 as u64)
        as u8;
    let mut v273: u8 = v272 ^ v271;
    let mut v274: u8 = (v273 as u64 >> 1 as u64)
        as u8;
    let mut v275: u8 = v274 ^ v273;
    let mut v276: u64 = v23
        .wrapping_add(4028 as u64);
    let mut v277: u64 = v276 & (4294967295 as u64);
    let mut v278: u64 = v262.wrapping_sub(p1);
    *p0 = v247;
    *v0 = v5;
    *v1 = v260;
    *v2 = v277;
    *v3 = v262;
    *v4 = v51;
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
    let mut v295: u8 = v275 << 2 as u64;
    let mut v296: u8 = v295 & 4u8;
    let mut v297: u8 = v263;
    let mut v298: u8 = v296 | v297;
    let mut v299: u8 = v298 ^ 4u8;
    let mut v300: u64 = v299 as u64;
    let mut v301: u64 = (if v268 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v302: u64 = v262 >> 56 as u64;
    let mut v303: u64 = v302 & (128 as u64);
    let mut v304: u64 = v267 >> 52 as u64;
    let mut v305: u64 = v304 & (2048 as u64);
    let mut v306: u64 = v303 | v301;
    let mut v307: u64 = v306 | v305;
    let mut v308: u64 = v307 | v300;
    memset(
        v248 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    *v26 = v308;
    *v27 = 2245 as u64;
    return v278;
}
pub(crate) unsafe fn temari_spc_prefix_material_265ec9(ctx: *mut super::prefix_context, 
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
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((144 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((152 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = *v32;
    let mut v34: u64 = v0.wrapping_add(72 as u64);
    prefix_write_sized::<8>(ctx, v34, v31);
    let mut v36: u64 = v0.wrapping_add(80 as u64);
    prefix_write_sized::<8>(ctx, v36, v33);
    let mut v38: u64 = v0.wrapping_add(56 as u64);
    prefix_write_sized::<8>(ctx, v38, v31);
    let mut v40: u64 = v0.wrapping_add(64 as u64);
    prefix_write_sized::<8>(ctx, v40, v33);
    let mut v42: u64 = v0.wrapping_add(40 as u64);
    prefix_write_sized::<8>(ctx, v42, v31);
    let mut v44: u64 = v0.wrapping_add(48 as u64);
    prefix_write_sized::<8>(ctx, v44, v33);
    let mut v46: u64 = v0.wrapping_add(24 as u64);
    prefix_write_sized::<8>(ctx, v46, v31);
    let mut v48: u64 = v0.wrapping_add(32 as u64);
    prefix_write_sized::<8>(ctx, v48, v33);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709551000 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(3920491682 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v51 & (4294967295 as u64);
    let mut v55: u8 = ((v54 == (1076482095 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = ((v55 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v57: u32 = v56 as u32;
    let mut v58: u32 = v55 as u32;
    let mut v59: u32 = v57.wrapping_add(v58);
    let mut v60: u32 = v59.wrapping_mul(4294963268u32);
    let mut v61: u32 = v6 as u32;
    let mut v62: u32 = v60.wrapping_add(v61);
    let mut v63: u64 = v62 as u64;
    let mut v64: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    prefix_write_sized::<8>(ctx, v64, v63);
    let mut v66: u32 = v58.wrapping_add(v61);
    let mut v67: u64 = v66 as i32 as u64;
    let mut v68: u64 = v67 << 2 as u64;
    let mut v69: u64 = v68.wrapping_add(v19);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = p1
        .wrapping_add(2514633 as u64);
    let mut v74: u64 = v72.wrapping_add(v73);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = (18446744073707036982 as u64)
        .wrapping_sub(p1);
    let mut v77: u64 = v76 ^ v72;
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
    *p0 = v63;
    *v1 = v2;
    *v3 = v4;
    *v5 = v72;
    *v7 = v74;
    *v8 = v51;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v53;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v30 = v31;
    *v32 = v33;
    let mut v106: u8 = v87 << 2 as u64;
    let mut v107: u8 = v106 & 4u8;
    let mut v108: u8 = v75;
    let mut v109: u8 = v107 | v108;
    let mut v110: u8 = v109 ^ 4u8;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v113: u64 = v74 >> 56 as u64;
    let mut v114: u64 = v113 & (128 as u64);
    let mut v115: u64 = v79 >> 52 as u64;
    let mut v116: u64 = v115 & (2048 as u64);
    let mut v117: u64 = v114 | v112;
    let mut v118: u64 = v117 | v116;
    let mut v119: u64 = v118 | v111;
    *v28 = v119;
    *v29 = 2245 as u64;
    let mut v122: u64 = v74.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_prefix_material_265f21(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551552 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v26 << 32 as u64;
    let mut v28: u64 = v27
        .wrapping_add(17295833300992 as u64);
    let mut v29: u64 = (v28 as i64 >> 30 as u64)
        as u64;
    let mut v30: u64 = v29.wrapping_add(v18);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 << 32 as u64;
    let mut v33: u64 = (v32 as i64 >> 32 as u64)
        as u64;
    let mut v34: u64 = p1
        .wrapping_add(2514721 as u64);
    let mut v35: u64 = v33.wrapping_add(v34);
    let mut v36: u8 = ((v35 < v34) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v37: u64 = (18446744073707036894 as u64)
        .wrapping_sub(p1);
    let mut v38: u64 = v37 ^ v33;
    let mut v39: u64 = v35 ^ v34;
    let mut v40: u64 = v39 & v38;
    let mut v41: u8 = ((v35 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v42: u8 = v35 as u8;
    let mut v43: u8 = (v42 as u64 >> 4 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u8 = (v44 as u64 >> 2 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 1 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u64 = v9
        .wrapping_add(18446744073709540512 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709540520 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709551320 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v9
        .wrapping_add(18446744073709550968 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v35.wrapping_sub(p1);
    *p0 = v26;
    *v0 = v1;
    *v2 = v3;
    *v4 = 702006482 as u64;
    *v5 = v6;
    *v7 = v35;
    *v8 = v9;
    *v10 = v11;
    *v12 = v54;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v1;
    *v20 = v52;
    *v21 = v56;
    *v22 = v50;
    let mut v74: u8 = v48 << 2 as u64;
    let mut v75: u8 = v74 & 4u8;
    let mut v76: u8 = v36;
    let mut v77: u8 = v75 | v76;
    let mut v78: u8 = v77 ^ 4u8;
    let mut v79: u64 = v78 as u64;
    let mut v80: u64 = (if v41 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v81: u64 = v35 >> 56 as u64;
    let mut v82: u64 = v81 & (128 as u64);
    let mut v83: u64 = v40 >> 52 as u64;
    let mut v84: u64 = v83 & (2048 as u64);
    let mut v85: u64 = v82 | v80;
    let mut v86: u64 = v85 | v84;
    let mut v87: u64 = v86 | v79;
    *v23 = v87;
    *v24 = 2245 as u64;
    return v57;
}
pub(crate) unsafe fn temari_spc_prefix_material_265f70(ctx: *mut super::prefix_context, 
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
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u32 = v13 as u32;
    let mut v26: u8 = ((v25 < 702006481 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v27: u64 = *v2;
    let mut v28: u64 = v27
        .wrapping_add(3592960814 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v20
        .wrapping_add(8032528847229667628 as u64);
    let mut v31: u64 = v30.wrapping_add(v29);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v10);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = (v33 as i64 >> 32 as u64)
        as u64;
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v36: u64 = v34
        & (18446744072878375108 as u64);
    let mut v37: u64 = v36.wrapping_add(v35);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v31 ^ v38;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40 & 2147483647u32;
    let mut v42: u32 = v41.wrapping_mul(2776553895u32);
    let mut v43: u32 = (v42 as u64 >> 16 as u64)
        as u32;
    let mut v44: u32 = v43 ^ v42;
    let mut v45: u32 = v44.wrapping_mul(2776553895u32);
    let mut v46: u32 = (v45 as u64 >> 24 as u64)
        as u32;
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v18.wrapping_add(v47);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = prefix_read_sized::<1>(ctx, v31);
    let mut v51: u64 = v50 ^ v49;
    let mut v52: u64 = v47.wrapping_mul(3 as u64);
    let mut v53: u64 = v6
        .wrapping_add(18446744073709540464 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54.wrapping_add(1 as u64);
    let mut v56: u64 = v55.wrapping_add(v47);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u64 = v51 ^ v57;
    let mut v59: u64 = v22.wrapping_add(2 as u64);
    let mut v60: u64 = v59.wrapping_add(v47);
    let mut v61: u64 = prefix_read_sized::<1>(ctx, v60);
    let mut v62: u64 = v58 ^ v61;
    let mut v63: u64 = v62 & (255 as u64);
    let mut v64: u64 = v47.wrapping_mul(13 as u64);
    let mut v65: u64 = v45 as u64;
    let mut v66: u64 = v64 ^ v65;
    let mut v67: u64 = v66 ^ v62;
    let mut v68: u64 = v6
        .wrapping_add(18446744073709549568 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69.wrapping_add(v29);
    let mut v71: u64 = v67 & (255 as u64);
    prefix_write_sized::<1>(ctx, v70, v71);
    let mut v73: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v74: u32 = v27 as u32;
    let mut v75: u8 = ((v74 > 702006480 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v76: u8 = ((v26 ^ v75)
        as u64 & 1 as u64) as u8;
    let mut v77: u8 = ((v74 < v25) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u8 = ((if v76 as i32 != 0 {
        v77 as i32
    } else {
        v26 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v79: u64 = v78 as u64;
    let mut v80: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v81: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v82: u64 = (if v78 as i32 != 0 {
        4032 as u64
    } else {
        4031 as u64
    }) as u64;
    let mut v83: u64 = v82.wrapping_add(v81);
    let mut v84: u64 = v83 << 32 as u64;
    let mut v85: u64 = (v84 as i64 >> 30 as u64)
        as u64;
    let mut v86: u64 = v85.wrapping_add(v73);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 << 32 as u64;
    let mut v89: u64 = (v88 as i64 >> 32 as u64)
        as u64;
    let mut v90: u64 = p1
        .wrapping_add(2514800 as u64);
    let mut v91: u64 = v89.wrapping_add(v90);
    let mut v92: u32 = v74.wrapping_add(1u32);
    let mut v93: u8 = ((v74 == 4294967295 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v94: u32 = v74 ^ 4294967295u32;
    let mut v95: u32 = v92 & v94;
    let mut v96: u8 = ((v92 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v97: u8 = v92 as u8;
    let mut v98: u8 = (v97 as u64 >> 4 as u64) as u8;
    let mut v99: u8 = v98 ^ v97;
    let mut v100: u8 = (v99 as u64 >> 2 as u64)
        as u8;
    let mut v101: u8 = v100 ^ v99;
    let mut v102: u8 = (v101 as u64 >> 1 as u64)
        as u8;
    let mut v103: u8 = v102 ^ v101;
    let mut v104: u64 = v92 as u64;
    *p0 = v91;
    *v0 = v63;
    *v1 = v90;
    *v2 = v104;
    *v3 = v52;
    *v4 = v79;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v54;
    *v12 = v13;
    *v14 = v73;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    let mut v121: u8 = v103 << 2 as u64;
    let mut v122: u8 = v121 & 4u8;
    let mut v123: u8 = v93;
    let mut v124: u8 = v122 | v123;
    let mut v125: u8 = v124 ^ 4u8;
    let mut v126: u64 = v125 as u64;
    let mut v127: u64 = (if v96 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v128: u32 = (v92 as u64 >> 24 as u64)
        as u32;
    let mut v129: u32 = v128 & 128u32;
    let mut v130: u64 = v129 as u64;
    let mut v131: u32 = (v95 as u64 >> 20 as u64)
        as u32;
    let mut v132: u32 = v131 & 2048u32;
    let mut v133: u64 = v132 as u64;
    let mut v134: u64 = v127 | v130;
    let mut v135: u64 = v134 | v133;
    let mut v136: u64 = v135 | v126;
    *v23 = v136;
    *v24 = 2245 as u64;
    let mut v139: u64 = v91.wrapping_sub(p1);
    return v139;
}
pub(crate) unsafe fn temari_spc_prefix_material_26603c(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551552 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31 << 32 as u64;
    let mut v33: u64 = v32
        .wrapping_add(17308718202880 as u64);
    let mut v34: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v19);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(2515004 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073707036611 as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v39;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u64 = v9
        .wrapping_add(18446744073709551000 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v40.wrapping_sub(p1);
    *p0 = v38;
    *v0 = v1;
    *v2 = v40;
    *v3 = v4;
    *v5 = v6;
    *v7 = v55;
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
    let mut v73: u8 = v53 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v41;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v40 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v45 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v28 = v86;
    *v29 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_material_266061(ctx: *mut super::prefix_context, 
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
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
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: u64 = v7
        .wrapping_add(18446744073709549568 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v5
        .wrapping_add(3218485201 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: u64 = v25.wrapping_add(v27);
    prefix_write_sized::<1>(ctx, v28, 128 as u64);
    let mut v30: u32 = v5 as u32;
    let mut v31: u32 = v30.wrapping_add(3218485202u32);
    let mut v32: u8 = ((v31 < 48 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v31 as u64;
    let mut v34: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v35: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v36: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v37: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v38: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v39: u64 = v32 as u64;
    let mut v40: u64 = (if v32 as i32 != 0 {
        4048 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v41: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v40);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v42.wrapping_add(v39);
    let mut v46: u64 = v45 << 32 as u64;
    let mut v47: u64 = v46
        .wrapping_add(17287243366400 as u64);
    let mut v48: u64 = (v47 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v17);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(2515041 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073707036574 as u64)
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
    *p0 = v52;
    *v0 = v1;
    *v38 = v54;
    *v2 = v3;
    *v37 = v44;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v33;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v36 = v17;
    let mut v84: u8 = v67 << 2 as u64;
    let mut v85: u8 = v84 & 4u8;
    let mut v86: u8 = v55;
    let mut v87: u8 = v85 | v86;
    let mut v88: u8 = v87 ^ 4u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = (if v60 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v91: u64 = v54 >> 56 as u64;
    let mut v92: u64 = v91 & (128 as u64);
    let mut v93: u64 = v59 >> 52 as u64;
    let mut v94: u64 = v93 & (2048 as u64);
    let mut v95: u64 = v92 | v90;
    let mut v96: u64 = v95 | v94;
    let mut v97: u64 = v96 | v89;
    *v35 = v97;
    *v34 = 2245 as u64;
    let mut v100: u64 = v54.wrapping_sub(p1);
    return v100;
}
pub(crate) unsafe fn temari_spc_prefix_material_2660ab(ctx: *mut super::prefix_context, 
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
    let mut v22: u64 = *v21;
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
    let mut v27: u64 = v5 << 32 as u64;
    let mut v28: u64 = v5
        .wrapping_add(4294967290 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = (v27 as i64 >> 30 as u64)
        as u64;
    let mut v31: u64 = v24.wrapping_add(v30);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = (v33 as i64 >> 32 as u64)
        as u64;
    let mut v35: u64 = p1
        .wrapping_add(2515115 as u64);
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = v7 << 2 as u64;
    let mut v38: u64 = v37
        .wrapping_add(257474376 as u64);
    let mut v39: u64 = v38 & (4294967292 as u64);
    let mut v40: u64 = v7 << 1 as u64;
    let mut v41: u64 = v40
        .wrapping_add(2263301565 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v7
        .wrapping_add(4294967265 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v7.wrapping_mul(17 as u64);
    let mut v46: u8 = v45 as u8;
    let mut v47: u8 = v46.wrapping_add(242u8);
    let mut v48: u8 = ((v46 as i32
        > 13 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u64 = (13 as u64)
        .wrapping_sub(v45);
    let mut v50: u64 = v49 & v45;
    let mut v51: u8 = ((v47 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v53: u8 = v52 ^ v47;
    let mut v54: u8 = (v53 as u64 >> 2 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (v55 as u64 >> 1 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    let mut v58: u64 = v45 & (4294967040 as u64);
    let mut v59: u64 = v47 as u64;
    let mut v60: u64 = v58 | v59;
    let mut v61: u64 = p1
        .wrapping_add(2515184 as u64);
    let mut v62: u64 = v36.wrapping_sub(p1);
    *p0 = v7;
    *v0 = v36;
    *v1 = v44;
    *v2 = v3;
    *v4 = v29;
    *v6 = v60;
    *v8 = v9;
    *v10 = v11;
    *v12 = v39;
    *v13 = v61;
    *v14 = v42;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v79: u8 = v57 << 2 as u64;
    let mut v80: u8 = v79 & 4u8;
    let mut v81: u8 = v48;
    let mut v82: u8 = v80 | v81;
    let mut v83: u8 = v82 ^ 4u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u8 = v47 & 128u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = v50 << 4 as u64;
    let mut v89: u64 = v88 & (2048 as u64);
    let mut v90: u64 = v85 | v87;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v25 = v92;
    *v26 = 2245 as u64;
    return v62;
}
pub(crate) unsafe fn temari_spc_prefix_material_2660f0(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v13 & (48 as u64);
    let mut v30: u64 = v17.wrapping_sub(v29);
    let mut v31: u64 = v30 ^ (25 as u64);
    let mut v32: u64 = v31.wrapping_mul(v2);
    let mut v33: u8 = v7 as u8;
    let mut v34: u64 = v32.wrapping_add(v7);
    let mut v35: u64 = v34 << 1 as u64;
    let mut v36: u64 = v35 & (126 as u64);
    let mut v37: u64 = v34 ^ (191 as u64);
    let mut v38: u64 = v9
        .wrapping_add(18446744073709549568 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u32 = v19 as u32;
    let mut v41: u64 = v19 & (4294967295 as u64);
    let mut v42: u32 = v40.wrapping_add(1u32);
    let mut v43: u64 = v42 as u64;
    let mut v44: u8 = ((v42 < 48 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u32 = v40.wrapping_add(4294967249u32);
    let mut v46: u8 = ((v45 < 4294967248 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = (if v46 as i32 != 0 {
        4294963254 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v48: u64 = v47.wrapping_add(v5);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u32 = v5 as u32;
    let mut v51: u32 = v44 as u32;
    let mut v52: u32 = v51.wrapping_add(v50);
    let mut v53: u64 = v52 as u64;
    let mut v54: u64 = v37.wrapping_add(66 as u64);
    let mut v55: u64 = v54.wrapping_add(v36);
    let mut v56: u64 = v39.wrapping_add(v41);
    let mut v57: u64 = v55 & (255 as u64);
    prefix_write_sized::<1>(ctx, v56, v57);
    let mut v59: u64 = v52 as i32 as u64;
    let mut v60: u64 = v59 << 2 as u64;
    let mut v61: u64 = v60.wrapping_add(v26);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 32 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v15);
    let mut v66: u64 = v13.wrapping_add(4 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v17.wrapping_add(2 as u64);
    let mut v69: u64 = v68 & (4294967295 as u64);
    let mut v70: u64 = v2.wrapping_add(1 as u64);
    let mut v71: u64 = v2
        & (18446744073709551360 as u64);
    let mut v72: u64 = v70 & (255 as u64);
    let mut v73: u64 = v72 | v71;
    let mut v74: u8 = v33.wrapping_add(17u8);
    let mut v75: u8 = ((v33 as i32
        > 238 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v76: u8 = v33 ^ 255u8;
    let mut v77: u8 = v74 & v76;
    let mut v78: u8 = ((v74 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v79: u8 = (v74 as u64 >> 4 as u64) as u8;
    let mut v80: u8 = v79 ^ v74;
    let mut v81: u8 = (v80 as u64 >> 2 as u64) as u8;
    let mut v82: u8 = v81 ^ v80;
    let mut v83: u8 = (v82 as u64 >> 1 as u64) as u8;
    let mut v84: u8 = v83 ^ v82;
    let mut v85: u64 = v7
        & (18446744073709551360 as u64);
    let mut v86: u64 = v74 as u64;
    let mut v87: u64 = v85 | v86;
    *p0 = v65;
    *v0 = v53;
    *v1 = v73;
    *v3 = v41;
    *v4 = v49;
    *v6 = v87;
    *v8 = v9;
    *v10 = v11;
    *v12 = v67;
    *v14 = v15;
    *v16 = v69;
    *v18 = v43;
    *v20 = v21;
    *v22 = v23;
    *v24 = v39;
    *v25 = v26;
    let mut v104: u8 = v84 << 2 as u64;
    let mut v105: u8 = v104 & 4u8;
    let mut v106: u8 = v75;
    let mut v107: u8 = v105 | v106;
    let mut v108: u8 = v107 ^ 4u8;
    let mut v109: u64 = v108 as u64;
    let mut v110: u64 = (if v78 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v111: u8 = v74 & 128u8;
    let mut v112: u64 = v111 as u64;
    let mut v113: u8 = (v77 as u64 >> 7 as u64)
        as u8;
    let mut v114: u64 = v113 as u64;
    let mut v115: u64 = v114 << 11 as u64;
    let mut v116: u64 = v110 | v112;
    let mut v117: u64 = v116 | v115;
    let mut v118: u64 = v117 | v109;
    *v27 = v118;
    *v28 = 2245 as u64;
    let mut v121: u64 = v65.wrapping_sub(p1);
    return v121;
}
pub(crate) unsafe fn temari_spc_prefix_material_26615d(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v6 << 32 as u64;
    let mut v32: u64 = v31
        .wrapping_add(17381732646912 as u64);
    let mut v33: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v28.wrapping_add(v33);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(2515293 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073707036322 as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v37;
    let mut v43: u64 = v39 ^ v38;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u64 = v39.wrapping_sub(p1);
    *p0 = v37;
    *v0 = v1;
    *v2 = v39;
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
    let mut v70: u8 = v52 << 2 as u64;
    let mut v71: u8 = v70 & 4u8;
    let mut v72: u8 = v40;
    let mut v73: u8 = v71 | v72;
    let mut v74: u8 = v73 ^ 4u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v39 >> 56 as u64;
    let mut v78: u64 = v77 & (128 as u64);
    let mut v79: u64 = v44 >> 52 as u64;
    let mut v80: u64 = v79 & (2048 as u64);
    let mut v81: u64 = v78 | v76;
    let mut v82: u64 = v81 | v80;
    let mut v83: u64 = v82 | v75;
    *v29 = v83;
    *v30 = 2245 as u64;
    return v53;
}
pub(crate) unsafe fn temari_spc_prefix_material_266176(ctx: *mut super::prefix_context, 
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
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
        .wrapping_add(4035 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: u32 = v7 as u32;
    let mut v29: u32 = v28.wrapping_add(4024u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v10
        .wrapping_add(18446744073709534184 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(41336 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709533552 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = p1
        .wrapping_add(15760 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = p1
        .wrapping_add(15768 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v32
        .wrapping_add(41344 as u64);
    prefix_write_sized::<8>(ctx, v40, v37);
    let mut v42: u64 = v32
        .wrapping_add(41352 as u64);
    prefix_write_sized::<8>(ctx, v42, v39);
    let mut v44: u64 = v32
        .wrapping_add(41360 as u64);
    prefix_write_sized::<4>(ctx, v44, 3285377520 as u64);
    prefix_write_sized::<8>(ctx, v33, 0 as u64);
    let mut v47: u64 = v10
        .wrapping_add(18446744073709549568 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = p1
        .wrapping_add(2855174 as u64);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709542592 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v29 as i32 as u64;
    let mut v53: u64 = v52 << 2 as u64;
    let mut v54: u64 = v23.wrapping_add(v53);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 32 as u64)
        as u64;
    let mut v58: u64 = p1
        .wrapping_add(2515318 as u64);
    let mut v59: u64 = v58.wrapping_add(v57);
    let mut v60: u64 = v59.wrapping_sub(p1);
    *p0 = v57;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v30;
    *v8 = v59;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v33;
    *v16 = 0 as u64;
    *v17 = 1140922924 as u64;
    *v18 = v27;
    *v19 = v48;
    *v20 = v21;
    *v22 = v23;
    let mut v77: *mut u64 = (p0 as *mut u8)
        .offset((144 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *v77 = v37;
    let mut v79: *mut u64 = (p0 as *mut u8)
        .offset((152 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *v79 = v39;
    *v24 = 68 as u64;
    *v25 = 2245 as u64;
    return v60;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9106(ctx: *mut super::prefix_context, 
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
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v21
        .wrapping_add(4035 as u64);
    let mut v25: u64 = v24 & (4294967295 as u64);
    let mut v26: u64 = v7
        .wrapping_add(18446744073709548600 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709533744 as u64);
    prefix_write_sized::<8>(ctx, v28, v27);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709533552 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709543808 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v31.wrapping_add(4 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = (v36 as u64 >> 24 as u64)
        as u32;
    let mut v38: u32 = (v36 as u64 >> 23 as u64)
        as u32;
    let mut v39: u32 = v38 & 240u32;
    let mut v40: u64 = v7
        .wrapping_add(18446744073709545904 as u64);
    let mut v41: u32 = v37.wrapping_add(248u32);
    let mut v42: u32 = v41.wrapping_sub(v39);
    let mut v43: u32 = v42 & 255u32;
    let mut v44: u32 = v43 ^ 248u32;
    let mut v45: u64 = v44 as u64;
    prefix_write_sized::<1>(ctx, v40, v45);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = (v48 as u64 >> 16 as u64)
        as u32;
    let mut v50: u32 = (v48 as u64 >> 15 as u64)
        as u32;
    let mut v51: u32 = v50 & 240u32;
    let mut v52: u64 = v7
        .wrapping_add(18446744073709545905 as u64);
    let mut v53: u32 = v49.wrapping_add(248u32);
    let mut v54: u32 = v53.wrapping_sub(v51);
    let mut v55: u32 = v54 & 255u32;
    let mut v56: u32 = v55 ^ 248u32;
    let mut v57: u64 = v56 as u64;
    prefix_write_sized::<1>(ctx, v52, v57);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = (v60 as u64 >> 8 as u64)
        as u32;
    let mut v62: u32 = (v60 as u64 >> 7 as u64)
        as u32;
    let mut v63: u32 = v62 & 240u32;
    let mut v64: u64 = v7
        .wrapping_add(18446744073709545906 as u64);
    let mut v65: u32 = v61.wrapping_add(248u32);
    let mut v66: u32 = v65.wrapping_sub(v63);
    let mut v67: u32 = v66 & 255u32;
    let mut v68: u32 = v67 ^ 248u32;
    let mut v69: u64 = v68 as u64;
    prefix_write_sized::<1>(ctx, v64, v69);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v72: u64 = v71 << 1 as u64;
    let mut v73: u64 = v72 & (240 as u64);
    let mut v74: u64 = v71
        .wrapping_add(248 as u64);
    let mut v75: u64 = v74.wrapping_sub(v73);
    let mut v76: u64 = v7
        .wrapping_add(18446744073709545907 as u64);
    let mut v77: u64 = v75 & (255 as u64);
    let mut v78: u64 = v77 ^ (248 as u64);
    prefix_write_sized::<1>(ctx, v76, v78);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v81: u32 = v80 as u32;
    let mut v82: u32 = (v81 as u64 >> 24 as u64)
        as u32;
    let mut v83: u32 = (v81 as u64 >> 23 as u64)
        as u32;
    let mut v84: u32 = v83 & 240u32;
    let mut v85: u64 = v7
        .wrapping_add(18446744073709545908 as u64);
    let mut v86: u32 = v82.wrapping_add(248u32);
    let mut v87: u32 = v86.wrapping_sub(v84);
    let mut v88: u32 = v87 & 255u32;
    let mut v89: u32 = v88 ^ 248u32;
    let mut v90: u64 = v89 as u64;
    prefix_write_sized::<1>(ctx, v85, v90);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v93: u32 = v92 as u32;
    let mut v94: u32 = (v93 as u64 >> 16 as u64)
        as u32;
    let mut v95: u32 = (v93 as u64 >> 15 as u64)
        as u32;
    let mut v96: u32 = v95 & 240u32;
    let mut v97: u64 = v7
        .wrapping_add(18446744073709545909 as u64);
    let mut v98: u32 = v94.wrapping_add(248u32);
    let mut v99: u32 = v98.wrapping_sub(v96);
    let mut v100: u32 = v99 & 255u32;
    let mut v101: u32 = v100 ^ 248u32;
    let mut v102: u64 = v101 as u64;
    prefix_write_sized::<1>(ctx, v97, v102);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = (v105 as u64 >> 8 as u64)
        as u32;
    let mut v107: u32 = (v105 as u64 >> 7 as u64)
        as u32;
    let mut v108: u32 = v107 & 240u32;
    let mut v109: u64 = v7
        .wrapping_add(18446744073709545910 as u64);
    let mut v110: u32 = v106.wrapping_add(248u32);
    let mut v111: u32 = v110.wrapping_sub(v108);
    let mut v112: u32 = v111 & 255u32;
    let mut v113: u32 = v112 ^ 248u32;
    let mut v114: u64 = v113 as u64;
    prefix_write_sized::<1>(ctx, v109, v114);
    let mut v116: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v117: u32 = v116 as u32;
    let mut v118: u32 = v117 << 1 as u64;
    let mut v119: u32 = v118 & 240u32;
    let mut v120: u64 = v119 as u64;
    let mut v121: u64 = v7
        .wrapping_add(18446744073709545911 as u64);
    let mut v122: u32 = v117.wrapping_add(248u32);
    let mut v123: u32 = v122.wrapping_sub(v119);
    let mut v124: u32 = v123 & 255u32;
    let mut v125: u32 = v124 ^ 248u32;
    let mut v126: u64 = v125 as u64;
    prefix_write_sized::<1>(ctx, v121, v126);
    let mut v128: u64 = p1
        .wrapping_add(2855543 as u64);
    let mut v129: u64 = v7
        .wrapping_add(18446744073709542592 as u64);
    prefix_write_sized::<8>(ctx, v129, v128);
    let mut v131: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v132: u64 = v131 & (4294967295 as u64);
    let mut v133: u64 = v21 << 32 as u64;
    let mut v134: u64 = v133
        .wrapping_add(33672543600640 as u64);
    let mut v135: u64 = (v134 as i64 >> 30 as u64)
        as u64;
    let mut v136: u64 = v135.wrapping_add(v15);
    let mut v137: u64 = prefix_read_sized::<4>(ctx, v136);
    let mut v138: u64 = v137 << 32 as u64;
    let mut v139: u64 = (v138 as i64 >> 32 as u64)
        as u64;
    let mut v140: u64 = p1
        .wrapping_add(2855174 as u64);
    let mut v141: u64 = v140.wrapping_add(v139);
    let mut v142: u64 = v133
        .wrapping_add(3053721747456 as u64);
    let mut v143: u64 = (v142 as i64 >> 32 as u64)
        as u64;
    let mut v144: u64 = p1
        .wrapping_add(6880032 as u64);
    let mut v145: u64 = (v142 as i64 >> 29 as u64)
        as u64;
    let mut v146: u64 = v145.wrapping_add(v144);
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v146);
    let mut v148: u64 = v147
        .wrapping_add(18446744073658639910 as u64);
    let mut v149: u8 = ((v147 > (50911705 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v150: u64 = (50911705 as u64)
        .wrapping_sub(v147);
    let mut v151: u64 = v150 & v147;
    let mut v152: u8 = ((v148 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v153: u8 = v148 as u8;
    let mut v154: u8 = (v153 as u64 >> 4 as u64)
        as u8;
    let mut v155: u8 = v154 ^ v153;
    let mut v156: u8 = (v155 as u64 >> 2 as u64)
        as u8;
    let mut v157: u8 = v156 ^ v155;
    let mut v158: u8 = (v157 as u64 >> 1 as u64)
        as u8;
    let mut v159: u8 = v158 ^ v157;
    let mut v160: u64 = v141.wrapping_sub(p1);
    *p0 = v143;
    *v0 = v1;
    *v2 = v144;
    *v3 = v128;
    *v4 = v120;
    *v5 = v141;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v31;
    *v13 = v132;
    *v14 = 1140922877 as u64;
    *v16 = v25;
    *v17 = v148;
    *v18 = v19;
    *v20 = v21;
    let mut v177: u8 = v159 << 2 as u64;
    let mut v178: u8 = v177 & 4u8;
    let mut v179: u8 = v149;
    let mut v180: u8 = v178 | v179;
    let mut v181: u8 = v180 ^ 4u8;
    let mut v182: u64 = v181 as u64;
    let mut v183: u64 = (if v152 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v184: u64 = v148 >> 56 as u64;
    let mut v185: u64 = v184 & (128 as u64);
    let mut v186: u64 = v151 >> 52 as u64;
    let mut v187: u64 = v186 & (2048 as u64);
    let mut v188: u64 = v185 | v183;
    let mut v189: u64 = v188 | v187;
    let mut v190: u64 = v189 | v182;
    *v22 = v190;
    *v23 = 2245 as u64;
    return v160;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9277(ctx: *mut super::prefix_context, 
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
    let mut v22: u64 = *v21;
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
    let mut v27: u64 = v8
        .wrapping_add(18446744073709543808 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u32 = v29 as u32;
    let mut v31: u64 = v29 & (4294967295 as u64);
    let mut v32: u32 = v30 ^ 132143714u32;
    let mut v33: u32 = v32 & 2300505864u32;
    let mut v34: u32 = v32 << 1 as u64;
    let mut v35: u32 = v34 & 34898944u32;
    let mut v36: u32 = v33.wrapping_add(25838146u32);
    let mut v37: u32 = v36.wrapping_sub(v35);
    let mut v38: u32 = v32 & 2300505840u32;
    let mut v39: u32 = v38 ^ v37;
    let mut v40: u32 = v39 ^ 9046082u32;
    let mut v41: u32 = v40 << 1 as u64;
    let mut v42: u32 = v41 & 1758754992u32;
    let mut v43: u32 = v40.wrapping_sub(v42);
    let mut v44: u8 = ((v43 == 16792480 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u64 = v44 as u64;
    let mut v46: u32 = (if v44 as i32 != 0 {
        7829 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v47: u32 = (if v44 as i32 != 0 {
        0 as u64
    } else {
        7825 as u64
    }) as u32;
    let mut v48: u32 = v24 as u32;
    let mut v49: u32 = v47.wrapping_add(v48);
    let mut v50: u32 = v49.wrapping_add(v46);
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v24.wrapping_add(v45);
    let mut v53: u64 = v52 << 32 as u64;
    let mut v54: u64 = v53
        .wrapping_add(33612414058496 as u64);
    let mut v55: u64 = (v54 as i64 >> 30 as u64)
        as u64;
    let mut v56: u64 = v55.wrapping_add(v16);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = p1
        .wrapping_add(2855543 as u64);
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u8 = ((v61 < v59) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = (18446744073706696072 as u64)
        .wrapping_sub(p1);
    let mut v64: u64 = v63 ^ v59;
    let mut v65: u64 = v61 ^ v59;
    let mut v66: u64 = v65 & v64;
    let mut v67: u8 = ((v61 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v68: u8 = v61 as u8;
    let mut v69: u8 = (v68 as u64 >> 4 as u64) as u8;
    let mut v70: u8 = v69 ^ v68;
    let mut v71: u8 = (v70 as u64 >> 2 as u64) as u8;
    let mut v72: u8 = v71 ^ v70;
    let mut v73: u8 = (v72 as u64 >> 1 as u64) as u8;
    let mut v74: u8 = v73 ^ v72;
    let mut v75: u64 = v50 as i32 as u64;
    *p0 = v75;
    *v0 = v1;
    *v2 = v51;
    *v3 = v4;
    *v5 = v60;
    *v6 = v61;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v28;
    *v14 = v31;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v92: u8 = v74 << 2 as u64;
    let mut v93: u8 = v92 & 4u8;
    let mut v94: u8 = v62;
    let mut v95: u8 = v93 | v94;
    let mut v96: u8 = v95 ^ 4u8;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = (if v67 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v99: u64 = v61 >> 56 as u64;
    let mut v100: u64 = v99 & (128 as u64);
    let mut v101: u64 = v66 >> 52 as u64;
    let mut v102: u64 = v101 & (2048 as u64);
    let mut v103: u64 = v100 | v98;
    let mut v104: u64 = v103 | v102;
    let mut v105: u64 = v104 | v97;
    *v25 = v105;
    *v26 = 2245 as u64;
    let mut v108: u64 = v61.wrapping_sub(p1);
    return v108;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9300(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v0
        .wrapping_add(4294963502 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v10
        .wrapping_add(18446744073709545904 as u64);
    let mut v32: u64 = p1
        .wrapping_add(2856580 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709542592 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v0 << 2 as u64;
    let mut v36: u64 = v20.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(2855680 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073706695935 as u64)
        .wrapping_sub(p1);
    let mut v44: u64 = v43 ^ v39;
    let mut v45: u64 = v41 ^ v40;
    let mut v46: u64 = v45 & v44;
    let mut v47: u8 = ((v41 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = v41 as u8;
    let mut v49: u8 = (v48 as u64 >> 4 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 2 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 1 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u64 = v41.wrapping_sub(p1);
    *p0 = v39;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v32;
    *v8 = v41;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = 1140922884 as u64;
    *v21 = v30;
    *v22 = v31;
    *v23 = v24;
    *v25 = v26;
    let mut v72: u8 = v54 << 2 as u64;
    let mut v73: u8 = v72 & 4u8;
    let mut v74: u8 = v42;
    let mut v75: u8 = v73 | v74;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v47 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v41 >> 56 as u64;
    let mut v80: u64 = v79 & (128 as u64);
    let mut v81: u64 = v46 >> 52 as u64;
    let mut v82: u64 = v81 & (2048 as u64);
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v27 = v85;
    *v28 = 2245 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9333(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v0
        .wrapping_add(4294963506 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v10
        .wrapping_add(18446744073709542592 as u64);
    prefix_write_sized::<8>(ctx, v31, v7);
    let mut v33: u64 = v0 << 2 as u64;
    let mut v34: u64 = v20.wrapping_add(v33);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(2855731 as u64);
    let mut v39: u64 = v38.wrapping_add(v37);
    let mut v40: u64 = v0 << 32 as u64;
    let mut v41: u64 = v40
        .wrapping_add(18446714730492985344 as u64);
    let mut v42: u64 = (v41 as i64 >> 32 as u64)
        as u64;
    let mut v43: u64 = p1
        .wrapping_add(6880032 as u64);
    let mut v44: u64 = (v41 as i64 >> 29 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v43);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(18446744072103538826 as u64);
    let mut v48: u8 = ((v46 > (1606012789 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u64 = (1606012789 as u64)
        .wrapping_sub(v46);
    let mut v50: u64 = v49 & v46;
    let mut v51: u8 = ((v47 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = v47 as u8;
    let mut v53: u8 = (v52 as u64 >> 4 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 2 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u8 = (v56 as u64 >> 1 as u64) as u8;
    let mut v58: u8 = v57 ^ v56;
    let mut v59: u64 = v39.wrapping_sub(p1);
    *p0 = v42;
    *v1 = v2;
    *v3 = v43;
    *v4 = v5;
    *v6 = v37;
    *v8 = v39;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = 1140922877 as u64;
    *v21 = v30;
    *v22 = v47;
    *v23 = v24;
    *v25 = v26;
    let mut v76: u8 = v58 << 2 as u64;
    let mut v77: u8 = v76 & 4u8;
    let mut v78: u8 = v48;
    let mut v79: u8 = v77 | v78;
    let mut v80: u8 = v79 ^ 4u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v47 >> 56 as u64;
    let mut v84: u64 = v83 & (128 as u64);
    let mut v85: u64 = v50 >> 52 as u64;
    let mut v86: u64 = v85 & (2048 as u64);
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v27 = v89;
    *v28 = 2245 as u64;
    return v59;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9370(ctx: *mut super::prefix_context, 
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
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u32 = v13 as u32;
    let mut v25: u32 = (v24 as u64 >> 3 as u64)
        as u32;
    let mut v26: u32 = (v24 as u64 >> 2 as u64)
        as u32;
    let mut v27: u32 = v26 & 36u32;
    let mut v28: u32 = v25.wrapping_sub(v27);
    let mut v29: u32 = v28.wrapping_add(18u32);
    let mut v30: u32 = v29 & 63u32;
    let mut v31: u32 = v30 ^ 3701192295u32;
    let mut v32: u64 = v31 as u64;
    let mut v33: u32 = v28 << 1 as u64;
    let mut v34: u32 = v33.wrapping_add(36u32);
    let mut v35: u32 = v34 & 106u32;
    let mut v36: u32 = v35 ^ 32u32;
    let mut v37: u64 = v36 as u64;
    let mut v38: u32 = v15 as u32;
    let mut v39: u32 = v38 << 3 as u64;
    let mut v40: u32 = v39.wrapping_add(3757518880u32);
    let mut v41: u32 = v40 ^ 2080354111u32;
    let mut v42: u32 = v40 << 1 as u64;
    let mut v43: u32 = v42 & 4160708112u32;
    let mut v44: u32 = v43.wrapping_add(v41);
    let mut v45: u32 = v44.wrapping_add(2981567414u32);
    let mut v46: u32 = v45.wrapping_add(v24);
    let mut v47: u8 = ((v45 < 766954229 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u64 = v6
        .wrapping_add(18446744073709537396 as u64);
    let mut v49: u64 = v15 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v48, v49);
    let mut v51: u64 = v6
        .wrapping_add(18446744073709530536 as u64);
    prefix_write_sized::<8>(ctx, v51, v19);
    let mut v53: u64 = v6
        .wrapping_add(18446744073709534992 as u64);
    prefix_write_sized::<8>(ctx, v53, v11);
    let mut v55: u32 = v36.wrapping_add(v31);
    let mut v56: u64 = v55 as u64;
    let mut v57: u32 = v44.wrapping_add(v24);
    let mut v58: u32 = v57.wrapping_add(2214613185u32);
    let mut v59: u64 = v58 as u64;
    let mut v60: u8 = ((v46 > 766954228 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v61: u8 = ((v47 ^ v60)
        as u64 & 1 as u64) as u8;
    let mut v62: u8 = ((v46 < v45) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = v62 as u64;
    let mut v64: u8 = ((if v61 as i32 != 0 {
        v62 as i32
    } else {
        v47 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v65: u64 = v64 as u64;
    prefix_write_sized::<4>(ctx, v11, v59);
    let mut v67: u64 = (if v64 as i32 != 0 {
        9 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v68: u64 = (if v64 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v69: u64 = v68.wrapping_add(v17);
    let mut v70: u64 = v69.wrapping_add(v67);
    let mut v71: u64 = v70 & (4294967295 as u64);
    let mut v72: u64 = v17.wrapping_add(v65);
    let mut v73: u64 = v72 << 32 as u64;
    let mut v74: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v75: u64 = (v73 as i64 >> 30 as u64)
        as u64;
    let mut v76: u64 = v75.wrapping_add(v74);
    let mut v77: u64 = prefix_read_sized::<4>(ctx, v76);
    let mut v78: u64 = v77 << 32 as u64;
    let mut v79: u64 = (v78 as i64 >> 32 as u64)
        as u64;
    let mut v80: u64 = p1
        .wrapping_add(2855792 as u64);
    let mut v81: u64 = v79.wrapping_add(v80);
    let mut v82: u8 = ((v81 < v80) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v83: u64 = (18446744073706695823 as u64)
        .wrapping_sub(p1);
    let mut v84: u64 = v83 ^ v79;
    let mut v85: u64 = v81 ^ v80;
    let mut v86: u64 = v85 & v84;
    let mut v87: u8 = ((v81 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v88: u8 = v81 as u8;
    let mut v89: u8 = (v88 as u64 >> 4 as u64) as u8;
    let mut v90: u8 = v89 ^ v88;
    let mut v91: u8 = (v90 as u64 >> 2 as u64) as u8;
    let mut v92: u8 = v91 ^ v90;
    let mut v93: u8 = (v92 as u64 >> 1 as u64) as u8;
    let mut v94: u8 = v93 ^ v92;
    *p0 = v74;
    *v0 = v63;
    *v1 = v79;
    *v2 = v71;
    *v3 = v81;
    *v4 = v65;
    *v5 = v6;
    *v7 = v8;
    *v9 = v56;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v32;
    *v21 = v37;
    let mut v111: u8 = v94 << 2 as u64;
    let mut v112: u8 = v111 & 4u8;
    let mut v113: u8 = v82;
    let mut v114: u8 = v112 | v113;
    let mut v115: u8 = v114 ^ 4u8;
    let mut v116: u64 = v115 as u64;
    let mut v117: u64 = (if v87 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v118: u64 = v81 >> 56 as u64;
    let mut v119: u64 = v118 & (128 as u64);
    let mut v120: u64 = v86 >> 52 as u64;
    let mut v121: u64 = v120 & (2048 as u64);
    let mut v122: u64 = v119 | v117;
    let mut v123: u64 = v122 | v121;
    let mut v124: u64 = v123 | v116;
    *v22 = v124;
    *v23 = 2245 as u64;
    let mut v127: u64 = v81.wrapping_sub(p1);
    return v127;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9472(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v14.wrapping_add(4 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v4 << 32 as u64;
    let mut v33: u64 = v4
        .wrapping_add(4294967294 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v36: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v37: u64 = v36.wrapping_add(v35);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = p1
        .wrapping_add(2856050 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v41) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073706695565 as u64)
        .wrapping_sub(p1);
    let mut v45: u64 = v44 ^ v40;
    let mut v46: u64 = v42 ^ v41;
    let mut v47: u64 = v46 & v45;
    let mut v48: u8 = ((v42 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = v42 as u8;
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u64 = v42.wrapping_sub(p1);
    *p0 = v35;
    *v0 = v1;
    *v2 = v31;
    *v3 = v34;
    *v5 = v40;
    *v6 = v42;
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
    let mut v73: u8 = v55 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v43;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v42 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v47 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v27 = v86;
    *v28 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9494(ctx: *mut super::prefix_context, 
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
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v24
        .wrapping_add(939481484 as u64);
    let mut v30: u64 = v29.wrapping_add(v26);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v15.wrapping_add(4 as u64);
    let mut v33: u64 = v3 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v32, v33);
    let mut v35: u64 = v19.wrapping_add(v13);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_add(3747819407u32);
    let mut v38: u8 = ((v37 < 64 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u32 = v36.wrapping_add(3747819343u32);
    let mut v40: u8 = ((v39 < 4294967232 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = (if v38 as i32 != 0 {
        4294967293 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v43: u64 = (if v40 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v44: u64 = v43.wrapping_add(v5);
    let mut v45: u64 = v44.wrapping_add(v42);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v5.wrapping_add(v41);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v50: u64 = (v48 as i64 >> 30 as u64)
        as u64;
    let mut v51: u64 = v50.wrapping_add(v49);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v52 << 32 as u64;
    let mut v54: u64 = (v53 as i64 >> 32 as u64)
        as u64;
    let mut v55: u64 = p1
        .wrapping_add(2856084 as u64);
    let mut v56: u64 = v54.wrapping_add(v55);
    let mut v57: u8 = ((v56 < v55) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v58: u64 = (18446744073706695531 as u64)
        .wrapping_sub(p1);
    let mut v59: u64 = v58 ^ v54;
    let mut v60: u64 = v56 ^ v55;
    let mut v61: u64 = v60 & v59;
    let mut v62: u8 = ((v56 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v63: u8 = v56 as u8;
    let mut v64: u8 = (v63 as u64 >> 4 as u64) as u8;
    let mut v65: u8 = v64 ^ v63;
    let mut v66: u8 = (v65 as u64 >> 2 as u64) as u8;
    let mut v67: u8 = v66 ^ v65;
    let mut v68: u8 = (v67 as u64 >> 1 as u64) as u8;
    let mut v69: u8 = v68 ^ v67;
    *p0 = v0;
    *v1 = v41;
    *v2 = v46;
    *v4 = v54;
    *v6 = v56;
    *v7 = v31;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v49;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v86: u8 = v69 << 2 as u64;
    let mut v87: u8 = v86 & 4u8;
    let mut v88: u8 = v57;
    let mut v89: u8 = v87 | v88;
    let mut v90: u8 = v89 ^ 4u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v62 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v56 >> 56 as u64;
    let mut v94: u64 = v93 & (128 as u64);
    let mut v95: u64 = v61 >> 52 as u64;
    let mut v96: u64 = v95 & (2048 as u64);
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v27 = v99;
    *v28 = 2245 as u64;
    let mut v102: u64 = v56.wrapping_sub(p1);
    return v102;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b94e6(ctx: *mut super::prefix_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v2
        .wrapping_add(4294964054 as u64);
    let mut v24: u64 = v23 & (4294967295 as u64);
    let mut v25: u64 = v12.wrapping_add(28 as u64);
    let mut v26: u64 = *v5;
    let mut v27: u64 = *v10;
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = 1247943377u32.wrapping_sub(v28);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v7
        .wrapping_add(18446744073709537896 as u64);
    prefix_write_sized::<4>(ctx, v31, v30);
    let mut v33: u8 = ((v29 < 1841718300 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u32 = v26 as u32;
    let mut v35: u64 = v26 & (4294967295 as u64);
    let mut v36: u8 = ((v34 < 345706497 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = (if v36 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v38: u64 = (if v33 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v39: u64 = v38 | v30;
    let mut v40: u64 = v35
        .wrapping_add(4460786363488217099 as u64);
    let mut v41: u64 = v40.wrapping_add(v37);
    let mut v42: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v39 << 1 as u64;
    let mut v45: u64 = v44
        .wrapping_add(4611686014743951304 as u64);
    let mut v46: u64 = v45
        & (4149351892298411884 as u64);
    let mut v47: u64 = v39
        .wrapping_add(2074675944307487642 as u64);
    let mut v48: u64 = v47.wrapping_sub(v46);
    let mut v49: u64 = p1
        .wrapping_add(4951075 as u64);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709548192 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v2 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 30 as u64)
        as u64;
    let mut v54: u64 = v16.wrapping_add(v53);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 32 as u64)
        as u64;
    let mut v58: u64 = p1
        .wrapping_add(2856166 as u64);
    let mut v59: u64 = v57.wrapping_add(v58);
    let mut v60: u8 = ((v59 < v58) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v61: u64 = (18446744073706695449 as u64)
        .wrapping_sub(p1);
    let mut v62: u64 = v61 ^ v57;
    let mut v63: u64 = v59 ^ v58;
    let mut v64: u64 = v63 & v62;
    let mut v65: u8 = ((v59 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v66: u8 = v59 as u8;
    let mut v67: u8 = (v66 as u64 >> 4 as u64) as u8;
    let mut v68: u8 = v67 ^ v66;
    let mut v69: u8 = (v68 as u64 >> 2 as u64) as u8;
    let mut v70: u8 = v69 ^ v68;
    let mut v71: u8 = (v70 as u64 >> 1 as u64) as u8;
    let mut v72: u8 = v71 ^ v70;
    let mut v73: u64 = v7
        .wrapping_add(18446744073709551432 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    *p0 = v57;
    *v0 = v37;
    *v1 = v59;
    *v3 = v41;
    *v4 = 4149351892298411884 as u64;
    *v5 = v46;
    *v6 = v7;
    *v8 = v9;
    *v10 = v24;
    *v11 = v48;
    *v13 = 4636496697810727849 as u64;
    *v14 = v16;
    *v15 = v16;
    *v17 = v18;
    *v19 = v74;
    *v20 = v25;
    let mut v91: u8 = v72 << 2 as u64;
    let mut v92: u8 = v91 & 4u8;
    let mut v93: u8 = v60;
    let mut v94: u8 = v92 | v93;
    let mut v95: u8 = v94 ^ 4u8;
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = (if v65 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v98: u64 = v59 >> 56 as u64;
    let mut v99: u64 = v98 & (128 as u64);
    let mut v100: u64 = v64 >> 52 as u64;
    let mut v101: u64 = v100 & (2048 as u64);
    let mut v102: u64 = v99 | v97;
    let mut v103: u64 = v102 | v101;
    let mut v104: u64 = v103 | v96;
    *v21 = v104;
    *v22 = 2245 as u64;
    let mut v107: u64 = v59.wrapping_sub(p1);
    return v107;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b95b7(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: u32 = v1 as u32;
    let mut v3: u8 = ((v2 < 345706497 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4: u64 = v1 & (4294967295 as u64);
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: u64 = v6.wrapping_add(6 as u64);
    let mut v8: u64 = v7 & (4294967295 as u64);
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: u64 = (if v3 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v34: u64 = v33 | v4;
    let mut v35: u64 = v34
        .wrapping_add(8125550416817487667 as u64);
    let mut v36: u64 = v6 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 30 as u64)
        as u64;
    let mut v38: u64 = v16.wrapping_add(v37);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = (v40 as i64 >> 32 as u64)
        as u64;
    let mut v42: u64 = p1
        .wrapping_add(2856375 as u64);
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u8 = ((v43 < v42) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v45: u64 = (18446744073706695240 as u64)
        .wrapping_sub(p1);
    let mut v46: u64 = v45 ^ v41;
    let mut v47: u64 = v43 ^ v42;
    let mut v48: u64 = v47 & v46;
    let mut v49: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = v43 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u64 = v28
        .wrapping_add(18446744073709551432 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    *p0 = 4294967296 as u64;
    *v31 = v32;
    *v5 = 1841718300 as u64;
    *v30 = v43;
    *v29 = v34;
    *v0 = v35;
    *v27 = v28;
    *v25 = v26;
    *v23 = v24;
    *v21 = v22;
    *v19 = v20;
    *v17 = v18;
    *v15 = v58;
    *v13 = v14;
    *v12 = v8;
    *v11 = v22;
    let mut v75: u8 = v56 << 2 as u64;
    let mut v76: u8 = v75 & 4u8;
    let mut v77: u8 = v44;
    let mut v78: u8 = v76 | v77;
    let mut v79: u8 = v78 ^ 4u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v49 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v43 >> 56 as u64;
    let mut v83: u64 = v82 & (128 as u64);
    let mut v84: u64 = v48 >> 52 as u64;
    let mut v85: u64 = v84 & (2048 as u64);
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v10 = v88;
    *v9 = 2245 as u64;
    let mut v91: u64 = v43.wrapping_sub(p1);
    return v91;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9606(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v7
        .wrapping_add(4294959468 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v5 & (4294967295 as u64);
    let mut v32: u64 = v5 & (4294967292 as u64);
    let mut v33: u64 = v9
        .wrapping_add(18446744073709543808 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v32.wrapping_add(8 as u64);
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u8 = v0 as u8;
    let mut v40: u8 = v39.wrapping_mul(24u8);
    let mut v41: u8 = v40 & 24u8;
    let mut v42: u8 = v41 ^ 16u8;
    let mut v43: u8 = v42.wrapping_add(83u8);
    let mut v44: u8 = v43 ^ 75u8;
    let mut v45: u8 = v44 << 1 as u64;
    let mut v46: u8 = v45 & 16u8;
    let mut v47: u8 = v44.wrapping_add(13u8);
    let mut v48: u8 = v47.wrapping_sub(v46);
    let mut v49: u8 = v48 & 31u8;
    let mut v50: u8 = v49 ^ 21u8;
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v38 >> v51;
    let mut v53: u64 = v52 << 1 as u64;
    let mut v54: u64 = v53 & (174 as u64);
    let mut v55: u64 = v52.wrapping_sub(v54);
    let mut v56: u64 = v55 & (4294967040 as u64);
    let mut v57: u64 = v55.wrapping_add(87 as u64);
    let mut v58: u64 = v57 & (255 as u64);
    let mut v59: u64 = v58 | v56;
    let mut v60: u64 = v59 ^ (101 as u64);
    let mut v61: u64 = v9
        .wrapping_add(18446744073709533744 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62.wrapping_add(v31);
    let mut v64: u64 = v58 ^ (101 as u64);
    prefix_write_sized::<1>(ctx, v63, v64);
    let mut v66: u64 = v0.wrapping_add(1 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v7 << 2 as u64;
    let mut v69: u64 = v18.wrapping_add(v68);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = p1
        .wrapping_add(2856454 as u64);
    let mut v74: u64 = v72.wrapping_add(v73);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = (18446744073706695161 as u64)
        .wrapping_sub(p1);
    let mut v77: u64 = v76 ^ v72;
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
    let mut v88: u64 = v74.wrapping_sub(p1);
    *p0 = v67;
    *v1 = v60;
    *v2 = v72;
    *v3 = v74;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v30;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v105: u8 = v87 << 2 as u64;
    let mut v106: u8 = v105 & 4u8;
    let mut v107: u8 = v75;
    let mut v108: u8 = v106 | v107;
    let mut v109: u8 = v108 ^ 4u8;
    let mut v110: u64 = v109 as u64;
    let mut v111: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v112: u64 = v74 >> 56 as u64;
    let mut v113: u64 = v112 & (128 as u64);
    let mut v114: u64 = v79 >> 52 as u64;
    let mut v115: u64 = v114 & (2048 as u64);
    let mut v116: u64 = v113 | v111;
    let mut v117: u64 = v116 | v115;
    let mut v118: u64 = v117 | v110;
    *v27 = v118;
    *v28 = 2245 as u64;
    return v88;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9684(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v0 as u32;
    let mut v29: u32 = v28.wrapping_add(3041261085u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u8 = ((v29 < 20 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u32 = v28.wrapping_add(3041261065u32);
    let mut v33: u8 = ((v32 < 4294967276 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = v31 as u64;
    let mut v35: u32 = (if v31 as i32 != 0 {
        7828 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v36: u32 = (if v33 as i32 != 0 {
        7832 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v37: u32 = v11 as u32;
    let mut v38: u32 = v36.wrapping_add(v37);
    let mut v39: u32 = v38.wrapping_add(v35);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v11.wrapping_add(v34);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = v42
        .wrapping_add(33629593927680 as u64);
    let mut v44: u64 = (v43 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v17);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(2856580 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073706695035 as u64)
        .wrapping_sub(p1);
    let mut v53: u64 = v52 ^ v48;
    let mut v54: u64 = v50 ^ v49;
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
    let mut v64: u64 = v39 as i32 as u64;
    *p0 = v0;
    *v1 = v50;
    *v2 = v40;
    *v3 = v48;
    *v4 = v30;
    *v5 = v64;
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
    *v26 = v94;
    *v27 = 2245 as u64;
    let mut v97: u64 = v50.wrapping_sub(p1);
    return v97;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b96ce(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v7
        .wrapping_add(4294959492 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709543808 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31.wrapping_add(28 as u64);
    let mut v33: u64 = p1
        .wrapping_add(2856708 as u64);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709548752 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v7 << 2 as u64;
    let mut v37: u64 = v19.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = p1
        .wrapping_add(2856654 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v41) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073706694961 as u64)
        .wrapping_sub(p1);
    let mut v45: u64 = v44 ^ v40;
    let mut v46: u64 = v42 ^ v41;
    let mut v47: u64 = v46 & v45;
    let mut v48: u8 = ((v42 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = v42 as u8;
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u64 = v42.wrapping_sub(p1);
    *p0 = v40;
    *v0 = v1;
    *v2 = 507653795 as u64;
    *v3 = v42;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v32;
    *v23 = v29;
    *v24 = v25;
    let mut v73: u8 = v55 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v43;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v42 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v47 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v26 = v86;
    *v27 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9704(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v25
        .wrapping_add(10518 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709543808 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31.wrapping_add(8 as u64);
    let mut v33: u64 = p1
        .wrapping_add(2859786 as u64);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709548752 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v25 << 32 as u64;
    let mut v37: u64 = v36
        .wrapping_add(47536698032128 as u64);
    let mut v38: u64 = (v37 as i64 >> 30 as u64)
        as u64;
    let mut v39: u64 = v38.wrapping_add(v19);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 32 as u64)
        as u64;
    let mut v43: u64 = p1
        .wrapping_add(2856708 as u64);
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u8 = ((v44 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v46: u64 = (18446744073706694907 as u64)
        .wrapping_sub(p1);
    let mut v47: u64 = v46 ^ v42;
    let mut v48: u64 = v44 ^ v43;
    let mut v49: u64 = v48 & v47;
    let mut v50: u8 = ((v44 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u8 = v44 as u8;
    let mut v52: u8 = (v51 as u64 >> 4 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 2 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (v55 as u64 >> 1 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    let mut v58: u64 = v44.wrapping_sub(p1);
    *p0 = v42;
    *v0 = v1;
    *v2 = 507653751 as u64;
    *v3 = v44;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v32;
    *v23 = v29;
    *v24 = v25;
    let mut v75: u8 = v57 << 2 as u64;
    let mut v76: u8 = v75 & 4u8;
    let mut v77: u8 = v45;
    let mut v78: u8 = v76 | v77;
    let mut v79: u8 = v78 ^ 4u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v50 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v44 >> 56 as u64;
    let mut v83: u64 = v82 & (128 as u64);
    let mut v84: u64 = v49 >> 52 as u64;
    let mut v85: u64 = v84 & (2048 as u64);
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v26 = v88;
    *v27 = 2245 as u64;
    return v58;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9750(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v26 << 32 as u64;
    let mut v32: u64 = v26
        .wrapping_add(4294956813 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v20);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(2856784 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073706694831 as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v39;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u64 = v40.wrapping_sub(p1);
    *p0 = v38;
    *v0 = v1;
    *v2 = v3;
    *v4 = v40;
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
    *v25 = v33;
    *v27 = v28;
    let mut v71: u8 = v53 << 2 as u64;
    let mut v72: u8 = v71 & 4u8;
    let mut v73: u8 = v41;
    let mut v74: u8 = v72 | v73;
    let mut v75: u8 = v74 ^ 4u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v40 >> 56 as u64;
    let mut v79: u64 = v78 & (128 as u64);
    let mut v80: u64 = v45 >> 52 as u64;
    let mut v81: u64 = v80 & (2048 as u64);
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v29 = v84;
    *v30 = 2245 as u64;
    return v54;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b976a(ctx: *mut super::prefix_context, 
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
    let mut v22: u64 = *v21;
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
    let mut v27: u64 = v3
        .wrapping_add(18446744073201897885 as u64);
    let mut v28: u64 = v27 & (3 as u64);
    let mut v29: u64 = v27
        & (18446744073709551612 as u64);
    let mut v30: u64 = v29
        .wrapping_add(18446744073709551612 as u64);
    let mut v31: u8 = ((v30 < (60 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u8 = ((v30 > (58 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v31 as u64;
    let mut v34: u32 = (if v31 as i32 != 0 {
        11056 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = (if v32 as i32 != 0 {
        4294967294 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v37: u32 = v22 as u32;
    let mut v38: u64 = v22.wrapping_add(v33);
    let mut v39: u32 = v34.wrapping_add(v36);
    let mut v40: u32 = v39.wrapping_add(v37);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v38 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 30 as u64)
        as u64;
    let mut v44: u64 = v43.wrapping_add(v16);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 << 32 as u64;
    let mut v47: u64 = (v46 as i64 >> 32 as u64)
        as u64;
    let mut v48: u64 = p1
        .wrapping_add(2856810 as u64);
    let mut v49: u64 = v47.wrapping_add(v48);
    let mut v50: u8 = ((v49 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u64 = (18446744073706694805 as u64)
        .wrapping_sub(p1);
    let mut v52: u64 = v51 ^ v47;
    let mut v53: u64 = v49 ^ v47;
    let mut v54: u64 = v53 & v52;
    let mut v55: u8 = ((v49 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = v49 as u8;
    let mut v57: u8 = (v56 as u64 >> 4 as u64) as u8;
    let mut v58: u8 = v57 ^ v56;
    let mut v59: u8 = (v58 as u64 >> 2 as u64) as u8;
    let mut v60: u8 = v59 ^ v58;
    let mut v61: u8 = (v60 as u64 >> 1 as u64) as u8;
    let mut v62: u8 = v61 ^ v60;
    *p0 = v49;
    *v0 = v1;
    *v2 = v29;
    *v4 = v48;
    *v5 = v6;
    *v7 = v35;
    *v8 = v9;
    *v10 = v11;
    *v12 = 7141598869756679128 as u64;
    *v13 = v28;
    *v14 = v30;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v41;
    *v23 = v24;
    let mut v79: u8 = v62 << 2 as u64;
    let mut v80: u8 = v79 & 4u8;
    let mut v81: u8 = v50;
    let mut v82: u8 = v80 | v81;
    let mut v83: u8 = v82 ^ 4u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v55 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v49 >> 56 as u64;
    let mut v87: u64 = v86 & (128 as u64);
    let mut v88: u64 = v54 >> 52 as u64;
    let mut v89: u64 = v88 & (2048 as u64);
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v25 = v92;
    *v26 = 2245 as u64;
    let mut v95: u64 = v49.wrapping_sub(p1);
    return v95;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b97c1(ctx: *mut super::prefix_context, 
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
    let mut v14: u64 = *v13;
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    prefix_write_sized::<8>(ctx, v25, v12);
    let mut v27: u64 = v14 >> 2 as u64;
    let mut v28: u64 = v27.wrapping_add(1 as u64);
    let mut v29: u64 = v28
        & (9223372036854775792 as u64);
    let mut v30: u64 = v29 << 2 as u64;
    let mut v31: u64 = v27
        .wrapping_add(18446744073709551601 as u64);
    let mut v32: u64 = v31 >> 4 as u64;
    let mut v33: u64 = v32.wrapping_add(1 as u64);
    let mut v34: u64 = v33 & (3 as u64);
    let mut v35: u8 = ((v31 < (48 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v36: u8 = ((v31 > (31 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u8 = ((v32 != (2 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v38: u8 = ((v36 & v37)
        as u64 & 1 as u64) as u8;
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v35 as u64;
    let mut v41: u32 = v35 as u32;
    let mut v42: u64 = (if v35 as i32 != 0 {
        4294967263 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v43: u64 = (if v38 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v44: u64 = v43 << 1 as u64;
    let mut v45: u32 = v21 as u32;
    let mut v46: u64 = v42.wrapping_add(v21);
    let mut v47: u64 = v46.wrapping_add(v39);
    let mut v48: u64 = v47.wrapping_add(v44);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u32 = v45.wrapping_add(v41);
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v50 as i32 as u64;
    let mut v53: u64 = v52 << 2 as u64;
    let mut v54: u64 = v53.wrapping_add(v16);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 32 as u64)
        as u64;
    let mut v58: u64 = p1
        .wrapping_add(2856897 as u64);
    let mut v59: u64 = v58.wrapping_add(v57);
    *p0 = v59;
    *v0 = v29;
    *v1 = v2;
    *v3 = 0 as u64;
    *v4 = v43;
    *v5 = v40;
    *v6 = v7;
    *v8 = v9;
    *v10 = v30;
    *v11 = v34;
    *v13 = v28;
    *v15 = v16;
    *v17 = v49;
    *v18 = v19;
    *v20 = v51;
    *v22 = v33;
    *v23 = 68 as u64;
    *v24 = 2245 as u64;
    let mut v78: u64 = v59.wrapping_sub(p1);
    return v78;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9929(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: u8 = ((v3 != (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: u64 = (0 as u64).wrapping_sub(v6);
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: u64 = v4 as u64;
    let mut v32: u64 = v1.wrapping_add(v31);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = v33
        .wrapping_add(171798691840 as u64);
    let mut v35: u64 = (v34 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v35.wrapping_add(v16);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(2857257 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073706694358 as u64)
        .wrapping_sub(p1);
    let mut v44: u64 = v43 ^ v39;
    let mut v45: u64 = v41 ^ v39;
    let mut v46: u64 = v45 & v44;
    let mut v47: u8 = ((v41 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = v41 as u8;
    let mut v49: u8 = (v48 as u64 >> 4 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 2 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 1 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u64 = v22
        .wrapping_add(18446744073709551432 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    *p0 = v7;
    *v29 = v30;
    *v27 = v28;
    *v25 = v26;
    *v24 = v41;
    *v23 = v40;
    *v21 = v22;
    *v19 = v20;
    *v5 = v6;
    *v2 = v3;
    *v17 = v18;
    *v15 = v16;
    *v0 = v1;
    *v13 = v14;
    *v11 = v12;
    *v10 = v56;
    let mut v73: u8 = v54 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v42;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v47 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v41 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v46 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v9 = v86;
    *v8 = 2245 as u64;
    let mut v89: u64 = v41.wrapping_sub(p1);
    return v89;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9959(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v22 << 32 as u64;
    let mut v32: u64 = v31
        .wrapping_add(47622597378048 as u64);
    let mut v33: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v33.wrapping_add(v20);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(2857305 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073706694310 as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v37;
    let mut v43: u64 = v39 ^ v37;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u64 = p1
        .wrapping_add(2857344 as u64);
    let mut v54: u64 = v39.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v39;
    *v8 = v53;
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
    let mut v71: u8 = v52 << 2 as u64;
    let mut v72: u8 = v71 & 4u8;
    let mut v73: u8 = v40;
    let mut v74: u8 = v72 | v73;
    let mut v75: u8 = v74 ^ 4u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v39 >> 56 as u64;
    let mut v79: u64 = v78 & (128 as u64);
    let mut v80: u64 = v44 >> 52 as u64;
    let mut v81: u64 = v80 & (2048 as u64);
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v29 = v84;
    *v30 = 2245 as u64;
    return v54;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9980(ctx: *mut super::prefix_context, 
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
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((176 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((184 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: u64 = v6 << 2 as u64;
    let mut v34: u64 = v24.wrapping_add(v33);
    let mut v35: u64 = v34.wrapping_add(48 as u64);
    prefix_write_sized::<8>(ctx, v35, v30);
    let mut v37: u64 = v34.wrapping_add(56 as u64);
    prefix_write_sized::<8>(ctx, v37, v32);
    let mut v39: u64 = v34.wrapping_add(32 as u64);
    prefix_write_sized::<8>(ctx, v39, v30);
    let mut v41: u64 = v34.wrapping_add(40 as u64);
    prefix_write_sized::<8>(ctx, v41, v32);
    let mut v43: u64 = v34.wrapping_add(16 as u64);
    prefix_write_sized::<8>(ctx, v43, v30);
    let mut v45: u64 = v34.wrapping_add(24 as u64);
    prefix_write_sized::<8>(ctx, v45, v32);
    prefix_write_sized::<8>(ctx, v34, v30);
    let mut v48: u64 = v34.wrapping_add(8 as u64);
    prefix_write_sized::<8>(ctx, v48, v32);
    let mut v50: u64 = v16
        .wrapping_add(18446744073709551615 as u64);
    let mut v51: u8 = ((v50 != (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v6.wrapping_add(16 as u64);
    let mut v53: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: u64 = v51 as u64;
    let mut v57: u64 = v22.wrapping_add(v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = v58
        .wrapping_add(47601122541568 as u64);
    let mut v60: u64 = (v59 as i64 >> 30 as u64)
        as u64;
    let mut v61: u64 = v60.wrapping_add(v20);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 32 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v8);
    let mut v66: u8 = ((v65 < v64) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v67: u64 = v8 ^ v64;
    let mut v68: u64 = v67
        ^ (18446744073709551615 as u64);
    let mut v69: u64 = v65 ^ v64;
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v52;
    *v55 = v65;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v50;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    *v29 = v30;
    *v31 = v32;
    let mut v97: u8 = v78 << 2 as u64;
    let mut v98: u8 = v97 & 4u8;
    let mut v99: u8 = v66;
    let mut v100: u8 = v98 | v99;
    let mut v101: u8 = v100 ^ 4u8;
    let mut v102: u64 = v101 as u64;
    let mut v103: u64 = (if v71 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v104: u64 = v65 >> 56 as u64;
    let mut v105: u64 = v104 & (128 as u64);
    let mut v106: u64 = v70 >> 52 as u64;
    let mut v107: u64 = v106 & (2048 as u64);
    let mut v108: u64 = v105 | v103;
    let mut v109: u64 = v108 | v107;
    let mut v110: u64 = v109 | v102;
    *v54 = v110;
    *v53 = 2245 as u64;
    let mut v113: u64 = v65.wrapping_sub(p1);
    return v113;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b99c2(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v22 << 32 as u64;
    let mut v32: u64 = v31
        .wrapping_add(47614007443456 as u64);
    let mut v33: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v33.wrapping_add(v20);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(2857410 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073706694205 as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v37;
    let mut v43: u64 = v39 ^ v37;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u64 = v39.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v39;
    *v6 = v38;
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
    let mut v70: u8 = v52 << 2 as u64;
    let mut v71: u8 = v70 & 4u8;
    let mut v72: u8 = v40;
    let mut v73: u8 = v71 | v72;
    let mut v74: u8 = v73 ^ 4u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v39 >> 56 as u64;
    let mut v78: u64 = v77 & (128 as u64);
    let mut v79: u64 = v44 >> 52 as u64;
    let mut v80: u64 = v79 & (2048 as u64);
    let mut v81: u64 = v78 | v76;
    let mut v82: u64 = v81 | v80;
    let mut v83: u64 = v82 | v75;
    *v29 = v83;
    *v30 = 2245 as u64;
    return v53;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b99df(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v14
        .wrapping_add(7141598869756679128 as u64);
    let mut v30: u64 = v4.wrapping_add(v0);
    let mut v31: u8 = ((v17 == v2) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v32: u64 = (if v31 as i32 != 0 {
        0 as u64
    } else {
        11091 as u64
    }) as u64;
    let mut v33: u64 = v32.wrapping_add(v21);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v31 as u64;
    let mut v36: u64 = v21.wrapping_add(v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = v37
        .wrapping_add(180388626432 as u64);
    let mut v39: u64 = (v38 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v19);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(2857439 as u64);
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u8 = ((v45 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u64 = (18446744073706694176 as u64)
        .wrapping_sub(p1);
    let mut v48: u64 = v47 ^ v43;
    let mut v49: u64 = v45 ^ v43;
    let mut v50: u64 = v49 & v48;
    let mut v51: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = v45 as u8;
    let mut v53: u8 = (v52 as u64 >> 4 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 2 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u8 = (v56 as u64 >> 1 as u64) as u8;
    let mut v58: u8 = v57 ^ v56;
    let mut v59: u64 = v10
        .wrapping_add(18446744073709550608 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = p1
        .wrapping_add(2857568 as u64);
    let mut v62: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    *p0 = v45;
    *v1 = v61;
    *v3 = v30;
    *v5 = v44;
    *v6 = 11305145203952872488 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v29;
    *v15 = v63;
    *v16 = v17;
    *v18 = v19;
    *v20 = v60;
    *v22 = v23;
    *v24 = v34;
    *v25 = v26;
    let mut v80: u8 = v58 << 2 as u64;
    let mut v81: u8 = v80 & 4u8;
    let mut v82: u8 = v46;
    let mut v83: u8 = v81 | v82;
    let mut v84: u8 = v83 ^ 4u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v45 >> 56 as u64;
    let mut v88: u64 = v87 & (128 as u64);
    let mut v89: u64 = v50 >> 52 as u64;
    let mut v90: u64 = v89 & (2048 as u64);
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v27 = v93;
    *v28 = 2245 as u64;
    let mut v96: u64 = v45.wrapping_sub(p1);
    return v96;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9a3c(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v26 << 32 as u64;
    let mut v32: u64 = v26.wrapping_add(1 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v20);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(2857532 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073706694083 as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v38;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u64 = v40.wrapping_sub(p1);
    *p0 = v40;
    *v0 = v1;
    *v2 = v3;
    *v4 = v39;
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
    *v25 = v33;
    *v27 = v28;
    let mut v71: u8 = v53 << 2 as u64;
    let mut v72: u8 = v71 & 4u8;
    let mut v73: u8 = v41;
    let mut v74: u8 = v72 | v73;
    let mut v75: u8 = v74 ^ 4u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v40 >> 56 as u64;
    let mut v79: u64 = v78 & (128 as u64);
    let mut v80: u64 = v45 >> 52 as u64;
    let mut v81: u64 = v80 & (2048 as u64);
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v29 = v84;
    *v30 = 2245 as u64;
    return v54;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9a60(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v13.wrapping_add(v5);
    let mut v29: u64 = v28.wrapping_add(v23);
    prefix_write_sized::<4>(ctx, v29, 0 as u64);
    let mut v31: u64 = v3
        .wrapping_add(18446744073709551612 as u64);
    let mut v32: u8 = ((v31 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v13.wrapping_add(4 as u64);
    let mut v34: u32 = v25 as u32;
    let mut v35: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v36: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v37: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v38: u32 = v32 as u32;
    let mut v39: u64 = (if v32 as i32 != 0 {
        4294956204 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v40: u64 = v25.wrapping_add(v39);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u32 = v34.wrapping_add(v38);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v42 as i32 as u64;
    let mut v45: u64 = v44 << 2 as u64;
    let mut v46: u64 = v45.wrapping_add(v19);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 32 as u64)
        as u64;
    let mut v50: u64 = v49.wrapping_add(v1);
    let mut v51: u8 = ((v50 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = v1 ^ v49;
    let mut v53: u64 = v52
        ^ (18446744073709551615 as u64);
    let mut v54: u64 = v50 ^ v49;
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
    *p0 = v50;
    *v0 = v1;
    *v2 = v31;
    *v37 = v43;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v33;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v41;
    *v26 = v27;
    let mut v80: u8 = v63 << 2 as u64;
    let mut v81: u8 = v80 & 4u8;
    let mut v82: u8 = v51;
    let mut v83: u8 = v81 | v82;
    let mut v84: u8 = v83 ^ 4u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v50 >> 56 as u64;
    let mut v88: u64 = v87 & (128 as u64);
    let mut v89: u64 = v55 >> 52 as u64;
    let mut v90: u64 = v89 & (2048 as u64);
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v36 = v93;
    *v35 = 2245 as u64;
    let mut v96: u64 = v50.wrapping_sub(p1);
    return v96;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9a98(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v26 << 32 as u64;
    let mut v32: u64 = v31
        .wrapping_add(47648367181824 as u64);
    let mut v33: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v33.wrapping_add(v20);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(2857624 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073706693991 as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v37;
    let mut v43: u64 = v39 ^ v37;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u64 = v39.wrapping_sub(p1);
    *p0 = v39;
    *v0 = v1;
    *v2 = v38;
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
    let mut v70: u8 = v52 << 2 as u64;
    let mut v71: u8 = v70 & 4u8;
    let mut v72: u8 = v40;
    let mut v73: u8 = v71 | v72;
    let mut v74: u8 = v73 ^ 4u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v39 >> 56 as u64;
    let mut v78: u64 = v77 & (128 as u64);
    let mut v79: u64 = v44 >> 52 as u64;
    let mut v80: u64 = v79 & (2048 as u64);
    let mut v81: u64 = v78 | v76;
    let mut v82: u64 = v81 | v80;
    let mut v83: u64 = v82 | v75;
    *v29 = v83;
    *v30 = 2245 as u64;
    return v53;
}
pub(crate) unsafe fn temari_spc_prefix_material_2b9ab2(ctx: *mut super::prefix_context, 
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
    let mut v30: u8 = ((v15 != (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u64 = v3
        & (18446744073709551360 as u64);
    let mut v32: u64 = v30 as u64;
    let mut v33: u64 = v31 | v32;
    let mut v34: u64 = (if v30 as i32 != 0 {
        45 as u64
    } else {
        46 as u64
    }) as u64;
    let mut v35: u64 = v25.wrapping_add(v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 30 as u64)
        as u64;
    let mut v38: u64 = v37.wrapping_add(v19);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = (v40 as i64 >> 32 as u64)
        as u64;
    let mut v42: u64 = p1
        .wrapping_add(2857650 as u64);
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u8 = ((v43 < v41) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v45: u64 = (18446744073706693965 as u64)
        .wrapping_sub(p1);
    let mut v46: u64 = v45 ^ v41;
    let mut v47: u64 = v43 ^ v41;
    let mut v48: u64 = v47 & v46;
    let mut v49: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = v43 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    *p0 = 0 as u64;
    *v0 = v1;
    *v2 = v33;
    *v4 = v43;
    *v5 = v6;
    *v7 = v42;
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
    let mut v73: u8 = v56 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v44;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v49 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v43 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v48 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v28 = v86;
    *v29 = 2245 as u64;
    let mut v89: u64 = v43.wrapping_sub(p1);
    return v89;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba2ed(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: u64 = v26 & (4294967295 as u64);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709548752 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33.wrapping_sub(p1);
    *p0 = v31;
    *v0 = v1;
    *v2 = 1063932547 as u64;
    *v3 = 3332693301781181600 as u64;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v31;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v51: u64 = v28 & (2245 as u64);
    let mut v52: u64 = v30 & (2245 as u64);
    *v27 = v51;
    *v29 = v52;
    return v34;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba30a(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v25
        .wrapping_add(10518 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709543808 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = p1
        .wrapping_add(2859845 as u64);
    let mut v33: u64 = v9
        .wrapping_add(18446744073709548752 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v25 << 32 as u64;
    let mut v36: u64 = v35
        .wrapping_add(47549582934016 as u64);
    let mut v37: u64 = (v36 as i64 >> 30 as u64)
        as u64;
    let mut v38: u64 = v37.wrapping_add(v19);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = (v40 as i64 >> 32 as u64)
        as u64;
    let mut v42: u64 = p1
        .wrapping_add(2859786 as u64);
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u8 = ((v43 < v42) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v45: u64 = (18446744073706691829 as u64)
        .wrapping_sub(p1);
    let mut v46: u64 = v45 ^ v41;
    let mut v47: u64 = v43 ^ v42;
    let mut v48: u64 = v47 & v46;
    let mut v49: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = v43 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u64 = v43.wrapping_sub(p1);
    *p0 = v41;
    *v0 = v1;
    *v2 = 507653739 as u64;
    *v3 = v43;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v31;
    *v23 = v29;
    *v24 = v25;
    let mut v74: u8 = v56 << 2 as u64;
    let mut v75: u8 = v74 & 4u8;
    let mut v76: u8 = v44;
    let mut v77: u8 = v75 | v76;
    let mut v78: u8 = v77 ^ 4u8;
    let mut v79: u64 = v78 as u64;
    let mut v80: u64 = (if v49 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v81: u64 = v43 >> 56 as u64;
    let mut v82: u64 = v81 & (128 as u64);
    let mut v83: u64 = v48 >> 52 as u64;
    let mut v84: u64 = v83 & (2048 as u64);
    let mut v85: u64 = v82 | v80;
    let mut v86: u64 = v85 | v84;
    let mut v87: u64 = v86 | v79;
    *v26 = v87;
    *v27 = 2245 as u64;
    return v57;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba345(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v9
        .wrapping_add(18446744073709545904 as u64);
    let mut v29: u64 = v25
        .wrapping_add(10518 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = p1
        .wrapping_add(2861368 as u64);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709548752 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v25 << 32 as u64;
    let mut v35: u64 = v34
        .wrapping_add(47540992999424 as u64);
    let mut v36: u64 = (v35 as i64 >> 30 as u64)
        as u64;
    let mut v37: u64 = v36.wrapping_add(v19);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = p1
        .wrapping_add(2859845 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v41) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073706691770 as u64)
        .wrapping_sub(p1);
    let mut v45: u64 = v44 ^ v40;
    let mut v46: u64 = v42 ^ v41;
    let mut v47: u64 = v46 & v45;
    let mut v48: u8 = ((v42 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = v42 as u8;
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u64 = v42.wrapping_sub(p1);
    *p0 = v40;
    *v0 = v1;
    *v2 = 507653739 as u64;
    *v3 = v42;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v28;
    *v23 = v30;
    *v24 = v25;
    let mut v73: u8 = v55 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v43;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v42 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v47 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v26 = v86;
    *v27 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba820(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v18
        .wrapping_add(4294956224 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709548528 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v0 & (4294967295 as u64);
    let mut v34: u64 = v32.wrapping_add(v33);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ (3900612573 as u64);
    let mut v37: u64 = v36.wrapping_add(v3);
    let mut v38: u64 = v35 << 1 as u64;
    let mut v39: u64 = v38 & (478 as u64);
    let mut v40: u64 = v39 ^ (68 as u64);
    let mut v41: u64 = v37.wrapping_add(v40);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42.wrapping_add(2144858493u32);
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v43 << 2 as u64;
    let mut v46: u32 = v43.wrapping_mul(6u32);
    let mut v47: u32 = v46 & 6u32;
    let mut v48: u32 = v45 & 4u32;
    let mut v49: u32 = v47.wrapping_sub(v48);
    let mut v50: u32 = v49.wrapping_add(2360950243u32);
    let mut v51: u32 = v50 ^ 765015777u32;
    let mut v52: u64 = v51 as u64;
    let mut v53: u32 = v51 << 1 as u64;
    let mut v54: u32 = v53 & 33559604u32;
    let mut v55: u32 = v51.wrapping_add(126021275u32);
    let mut v56: u32 = v55.wrapping_sub(v54);
    let mut v57: u32 = v45.wrapping_add(68u32);
    let mut v58: u32 = v57 & 148u32;
    let mut v59: u32 = v44.wrapping_add(237u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v60 & 240u32;
    let mut v62: u32 = v61 ^ 160u32;
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v63 & 320u32;
    let mut v65: u32 = v62.wrapping_add(674889638u32);
    let mut v66: u32 = v65.wrapping_sub(v64);
    let mut v67: u32 = v66 ^ 191424390u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 1077787712u32;
    let mut v70: u32 = v67.wrapping_sub(v69);
    let mut v71: u32 = v70.wrapping_add(1757339176u32);
    let mut v72: u32 = v71 ^ 1274005088u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 164629350u32;
    let mut v75: u32 = v72.wrapping_add(1156056499u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u32 = v56 ^ 2795693467u32;
    let mut v78: u32 = v76 ^ 1156056499u32;
    let mut v79: u32 = v78 | v77;
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v80 & 78u32;
    let mut v82: u64 = v9
        .wrapping_add(18446744073709543872 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v3.wrapping_mul(11 as u64);
    let mut v85: u64 = v84
        .wrapping_add(108 as u64);
    let mut v86: u64 = v85 & (127 as u64);
    let mut v87: u64 = v83.wrapping_add(v86);
    let mut v88: u32 = v79.wrapping_add(39u32);
    let mut v89: u32 = v88.wrapping_sub(v81);
    let mut v90: u32 = v89 & 255u32;
    let mut v91: u32 = v90 ^ 19u32;
    let mut v92: u64 = v91 as u64;
    prefix_write_sized::<1>(ctx, v87, v92);
    let mut v94: u64 = v3.wrapping_add(1 as u64);
    let mut v95: u64 = v94 & (4294967295 as u64);
    let mut v96: u64 = v18 << 32 as u64;
    let mut v97: u64 = (v96 as i64 >> 30 as u64)
        as u64;
    let mut v98: u64 = v97.wrapping_add(v14);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 << 32 as u64;
    let mut v101: u64 = (v100 as i64 >> 32 as u64)
        as u64;
    let mut v102: u64 = p1
        .wrapping_add(2861088 as u64);
    let mut v103: u64 = v101.wrapping_add(v102);
    let mut v104: u8 = ((v103 < v102) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v105: u64 = (18446744073706690527 as u64)
        .wrapping_sub(p1);
    let mut v106: u64 = v105 ^ v101;
    let mut v107: u64 = v103 ^ v102;
    let mut v108: u64 = v107 & v106;
    let mut v109: u8 = ((v103 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v110: u8 = v103 as u8;
    let mut v111: u8 = (v110 as u64 >> 4 as u64)
        as u8;
    let mut v112: u8 = v111 ^ v110;
    let mut v113: u8 = (v112 as u64 >> 2 as u64)
        as u8;
    let mut v114: u8 = v113 ^ v112;
    let mut v115: u8 = (v114 as u64 >> 1 as u64)
        as u8;
    let mut v116: u8 = v115 ^ v114;
    let mut v117: u64 = v103.wrapping_sub(p1);
    *p0 = v101;
    *v1 = v52;
    *v2 = v95;
    *v4 = v103;
    *v5 = v6;
    *v7 = v86;
    *v8 = v9;
    *v10 = v11;
    *v12 = v30;
    *v13 = v14;
    *v15 = v16;
    *v17 = v14;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v134: u8 = v116 << 2 as u64;
    let mut v135: u8 = v134 & 4u8;
    let mut v136: u8 = v104;
    let mut v137: u8 = v135 | v136;
    let mut v138: u8 = v137 ^ 4u8;
    let mut v139: u64 = v138 as u64;
    let mut v140: u64 = (if v109 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v141: u64 = v103 >> 56 as u64;
    let mut v142: u64 = v141 & (128 as u64);
    let mut v143: u64 = v108 >> 52 as u64;
    let mut v144: u64 = v143 & (2048 as u64);
    let mut v145: u64 = v142 | v140;
    let mut v146: u64 = v145 | v144;
    let mut v147: u64 = v146 | v139;
    *v27 = v147;
    *v28 = 2245 as u64;
    return v117;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba938(ctx: *mut super::prefix_context, 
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
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27.wrapping_add(3231034749u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u8 = ((v28 < 16 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u32 = v27.wrapping_add(3231034733u32);
    let mut v32: u8 = ((v31 < 4294967280 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v30 as u64;
    let mut v34: u32 = (if v30 as i32 != 0 {
        11072 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = (if v32 as i32 != 0 {
        10686 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v37: u32 = v11 as u32;
    let mut v38: u32 = v36.wrapping_add(v37);
    let mut v39: u32 = v38.wrapping_add(v34);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v11.wrapping_add(v33);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = v42
        .wrapping_add(45904610459648 as u64);
    let mut v44: u64 = (v43 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v16);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(2861368 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073706690247 as u64)
        .wrapping_sub(p1);
    let mut v53: u64 = v52 ^ v48;
    let mut v54: u64 = v50 ^ v49;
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
    *p0 = v29;
    *v0 = v33;
    *v1 = v2;
    *v3 = v48;
    *v4 = v50;
    *v5 = v35;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v16;
    *v13 = v14;
    *v15 = v40;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v80: u8 = v63 << 2 as u64;
    let mut v81: u8 = v80 & 4u8;
    let mut v82: u8 = v51;
    let mut v83: u8 = v81 | v82;
    let mut v84: u8 = v83 ^ 4u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v50 >> 56 as u64;
    let mut v88: u64 = v87 & (128 as u64);
    let mut v89: u64 = v55 >> 52 as u64;
    let mut v90: u64 = v89 & (2048 as u64);
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v25 = v93;
    *v26 = 2245 as u64;
    let mut v96: u64 = v50.wrapping_sub(p1);
    return v96;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba984(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709543872 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v19 << 32 as u64;
    let mut v32: u64 = v19
        .wrapping_add(4294967294 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v15);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(2861444 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073706690171 as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v39;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u64 = p1
        .wrapping_add(2861488 as u64);
    let mut v55: u64 = v40.wrapping_sub(p1);
    *p0 = 1601548852 as u64;
    *v0 = v1;
    *v2 = v40;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v54;
    *v14 = v15;
    *v16 = v17;
    *v18 = v33;
    *v20 = v21;
    *v22 = v23;
    *v24 = v30;
    *v25 = v26;
    let mut v72: u8 = v53 << 2 as u64;
    let mut v73: u8 = v72 & 4u8;
    let mut v74: u8 = v41;
    let mut v75: u8 = v73 | v74;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v40 >> 56 as u64;
    let mut v80: u64 = v79 & (128 as u64);
    let mut v81: u64 = v45 >> 52 as u64;
    let mut v82: u64 = v81 & (2048 as u64);
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v27 = v85;
    *v28 = 2245 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_material_2ba9b0(ctx: *mut super::prefix_context, 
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
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: u64 = *v1;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u64 = *v3;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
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
    let mut v20: u64 = *v19;
    let mut v21: u64 = v2
        .wrapping_add(18446744073709548600 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v0
        .wrapping_add(18446744072108002764 as u64);
    let mut v24: u64 = v23.wrapping_add(v22);
    let mut v25: u64 = prefix_read_sized::<1>(ctx, v24);
    let mut v26: u8 = ((v0 == (1601548867 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v27: u64 = v0.wrapping_add(1 as u64);
    let mut v28: u32 = v25 as u32;
    let mut v29: u32 = v28 << 1 as u64;
    let mut v30: u32 = v29 & 442u32;
    let mut v31: u32 = v30 ^ 32u32;
    let mut v32: u32 = v28 ^ 4260919791u32;
    let mut v33: u32 = v0 as u32;
    let mut v34: u32 = v33.wrapping_mul(3u32);
    let mut v35: u32 = v32.wrapping_add(v34);
    let mut v36: u32 = v35.wrapping_add(v31);
    let mut v37: u32 = v36 << 1 as u64;
    let mut v38: u32 = v36 << 2 as u64;
    let mut v39: u32 = v38.wrapping_add(28u32);
    let mut v40: u32 = v39 & 52u32;
    let mut v41: u32 = v37.wrapping_add(8u32);
    let mut v42: u32 = v41.wrapping_sub(v40);
    let mut v43: u32 = v42 & 240u32;
    let mut v44: u32 = v43 ^ 208u32;
    let mut v45: u32 = v44 << 1 as u64;
    let mut v46: u32 = v45 & 320u32;
    let mut v47: u32 = v44.wrapping_add(264692651u32);
    let mut v48: u32 = v47.wrapping_sub(v46);
    let mut v49: u32 = v48 ^ 2191424491u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 402748512u32;
    let mut v52: u32 = 0u32.wrapping_sub(v51);
    let mut v53: u32 = v49.wrapping_add(2896542267u32);
    let mut v54: u32 = v53.wrapping_sub(v51);
    let mut v55: u32 = v54 & 4294967287u32;
    let mut v56: u32 = v55 ^ 570237499u32;
    let mut v57: u32 = v56.wrapping_add(1696574208u32);
    let mut v58: u32 = v57 ^ 1696574208u32;
    let mut v59: u32 = v36.wrapping_mul(6u32);
    let mut v60: u32 = v59 & 6u32;
    let mut v61: u32 = v60 ^ 1613112850u32;
    let mut v62: u32 = v61 << 1 as u64;
    let mut v63: u32 = v62 & 3225437188u32;
    let mut v64: u32 = v61.wrapping_add(2028511754u32);
    let mut v65: u32 = v64.wrapping_sub(v63);
    let mut v66: u32 = v65 ^ 416187422u32;
    let mut v67: u32 = v58 | v66;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 116u32;
    let mut v70: u32 = v67.wrapping_sub(v69);
    let mut v71: u32 = v70 & 4294967040u32;
    let mut v72: u32 = v70.wrapping_add(58u32);
    let mut v73: u32 = v72 & 255u32;
    let mut v74: u32 = v73 | v71;
    let mut v75: u32 = v74 ^ 14u32;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = v0.wrapping_mul(11 as u64);
    let mut v78: u64 = v77.wrapping_add(1 as u64);
    let mut v79: u64 = v78 & (127 as u64);
    let mut v80: u64 = v52 as u64;
    let mut v81: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v82: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v83: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v84: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v85: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v86: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v87: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v88: u32 = v12 as u32;
    let mut v89: u64 = v12 & (4294967295 as u64);
    let mut v90: u32 = v26 as u32;
    let mut v91: u32 = (if v26 as i32 != 0 {
        17 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v92: u32 = v88.wrapping_add(v90);
    let mut v93: u64 = v92 as u64;
    let mut v94: u64 = v18.wrapping_add(v79);
    let mut v95: u32 = v73 ^ 14u32;
    let mut v96: u64 = v95 as u64;
    prefix_write_sized::<1>(ctx, v94, v96);
    let mut v98: u64 = v92 as i32 as u64;
    let mut v99: u64 = v98 << 2 as u64;
    let mut v100: u64 = v99.wrapping_add(v8);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v101 << 32 as u64;
    let mut v103: u64 = (v102 as i64 >> 32 as u64)
        as u64;
    let mut v104: u64 = v103.wrapping_add(v6);
    let mut v105: u32 = v91.wrapping_add(v88);
    let mut v106: u8 = ((v105 < v91) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v107: u32 = v88 ^ 4294967295u32;
    let mut v108: u32 = v105 & v107;
    let mut v109: u8 = ((v105 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v110: u8 = v105 as u8;
    let mut v111: u8 = (v110 as u64 >> 4 as u64)
        as u8;
    let mut v112: u8 = v111 ^ v110;
    let mut v113: u8 = (v112 as u64 >> 2 as u64)
        as u8;
    let mut v114: u8 = v113 ^ v112;
    let mut v115: u8 = (v114 as u64 >> 1 as u64)
        as u8;
    let mut v116: u8 = v115 ^ v114;
    let mut v117: u64 = v105 as u64;
    *p0 = v27;
    *v87 = v76;
    *v86 = v104;
    *v85 = v93;
    *v84 = v89;
    *v83 = v80;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v117;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    let mut v134: u8 = v116 << 2 as u64;
    let mut v135: u8 = v134 & 4u8;
    let mut v136: u8 = v106;
    let mut v137: u8 = v135 | v136;
    let mut v138: u8 = v137 ^ 4u8;
    let mut v139: u64 = v138 as u64;
    let mut v140: u64 = (if v109 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v141: u32 = (v105 as u64 >> 24 as u64)
        as u32;
    let mut v142: u32 = v141 & 128u32;
    let mut v143: u64 = v142 as u64;
    let mut v144: u32 = (v108 as u64 >> 20 as u64)
        as u32;
    let mut v145: u32 = v144 & 2048u32;
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = v140 | v143;
    let mut v148: u64 = v147 | v146;
    let mut v149: u64 = v148 | v139;
    *v82 = v149;
    *v81 = 2245 as u64;
    let mut v152: u64 = v104.wrapping_sub(p1);
    return v152;
}
pub(crate) unsafe fn temari_spc_prefix_material_2baaab(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v9
        .wrapping_add(18446744073709535064 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v18 << 32 as u64;
    let mut v30: u64 = v18
        .wrapping_add(4294967294 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = (v29 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v32.wrapping_add(v15);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(2861739 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073706689876 as u64)
        .wrapping_sub(p1);
    let mut v41: u64 = v40 ^ v36;
    let mut v42: u64 = v38 ^ v37;
    let mut v43: u64 = v42 & v41;
    let mut v44: u8 = ((v38 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = v38 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = v46 ^ v45;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u64 = p1
        .wrapping_add(6880032 as u64);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709551344 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v38.wrapping_sub(p1);
    *p0 = v36;
    *v0 = v1;
    *v2 = v38;
    *v3 = 1409982824 as u64;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v28;
    *v17 = v31;
    *v19 = v54;
    *v20 = v21;
    *v22 = v23;
    *v24 = v52;
    let mut v72: u8 = v51 << 2 as u64;
    let mut v73: u8 = v72 & 4u8;
    let mut v74: u8 = v39;
    let mut v75: u8 = v73 | v74;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v38 >> 56 as u64;
    let mut v80: u64 = v79 & (128 as u64);
    let mut v81: u64 = v43 >> 52 as u64;
    let mut v82: u64 = v81 & (2048 as u64);
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v25 = v85;
    *v26 = 2245 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_material_2baae0(ctx: *mut super::prefix_context, 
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
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: u64 = v7.wrapping_add(v1);
    let mut v17: u64 = v3
        .wrapping_add(18446744073709551320 as u64);
    let mut v18: u64 = prefix_read_sized::<8>(ctx, v17);
    let mut v19: u64 = prefix_read_sized::<4>(ctx, v18);
    let mut v20: u64 = prefix_read_sized::<8>(ctx, v11);
    let mut v21: u64 = v19 & (1497964812 as u64);
    let mut v22: u64 = v16
        .wrapping_add(737500824 as u64);
    let mut v23: u64 = v20.wrapping_add(v21);
    let mut v24: u64 = prefix_read_sized::<4>(ctx, v23);
    let mut v25: u64 = v24 ^ v22;
    let mut v26: u32 = v25 as u32;
    let mut v27: u32 = v26 & 2147483647u32;
    let mut v28: u32 = v27.wrapping_mul(2776553895u32);
    let mut v29: u32 = (v28 as u64 >> 16 as u64)
        as u32;
    let mut v30: u32 = v29 ^ v28;
    let mut v31: u32 = v30.wrapping_mul(2776553895u32);
    let mut v32: u32 = (v31 as u64 >> 24 as u64)
        as u32;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v9 << 32 as u64;
    let mut v35: u64 = v34
        .wrapping_add(18446702365282140160 as u64);
    let mut v36: u64 = (v35 as i64 >> 29 as u64)
        as u64;
    let mut v37: u64 = v15.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38
        .wrapping_add(18446744073608458449 as u64);
    let mut v40: u64 = v39.wrapping_add(v33);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v34
        .wrapping_add(18446699655157776384 as u64);
    let mut v43: u64 = (v42 as i64 >> 29 as u64)
        as u64;
    let mut v44: u64 = v15.wrapping_add(v43);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v34
        .wrapping_add(18446699208481177600 as u64);
    let mut v47: u64 = (v46 as i64 >> 29 as u64)
        as u64;
    let mut v48: u64 = v15.wrapping_add(v47);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v16
        .wrapping_add(18446744072299568792 as u64);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v51 ^ v41;
    let mut v53: u64 = v45
        .wrapping_add(18446744073691760134 as u64);
    let mut v54: u64 = v53.wrapping_add(v33);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v52 ^ v55;
    let mut v57: u64 = v49
        .wrapping_add(18446744073640826990 as u64);
    let mut v58: u64 = v57.wrapping_add(v33);
    let mut v59: u64 = prefix_read_sized::<1>(ctx, v58);
    let mut v60: u64 = v56 ^ v59;
    let mut v61: u64 = v33
        .wrapping_mul(175 as u64);
    let mut v62: u64 = v31 as u64;
    let mut v63: u64 = v60 ^ v62;
    let mut v64: u64 = v63 ^ v61;
    let mut v65: u32 = v64 as u32;
    let mut v66: u32 = v65 ^ 2046795766u32;
    let mut v67: u32 = v1 as u32;
    let mut v68: u32 = v67.wrapping_mul(5u32);
    let mut v69: u64 = v68 as u64;
    let mut v70: u32 = v66.wrapping_add(v68);
    let mut v71: u32 = v65 << 1 as u64;
    let mut v72: u32 = v71 & 492u32;
    let mut v73: u32 = v70.wrapping_add(v72);
    let mut v74: u32 = v73 << 1 as u64;
    let mut v75: u32 = 2u32.wrapping_sub(v74);
    let mut v76: u32 = v75 & 6u32;
    let mut v77: u32 = v76 ^ 2u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 4u32;
    let mut v80: u32 = v77.wrapping_add(1993893146u32);
    let mut v81: u32 = v80.wrapping_sub(v79);
    let mut v82: u32 = v81 ^ 651703454u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v83 & 41436u32;
    let mut v85: u32 = v82.wrapping_add(659553006u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v73 << 2 as u64;
    let mut v88: u32 = v87.wrapping_add(136u32);
    let mut v89: u32 = v88 & 144u32;
    let mut v90: u32 = v74.wrapping_add(13u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u32 = v91 & 240u32;
    let mut v93: u32 = v92 ^ 4294967199u32;
    let mut v94: u32 = v93.wrapping_add(773305342u32);
    let mut v95: u32 = v94 ^ 2354491997u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 1073872928u32;
    let mut v98: u32 = v95.wrapping_add(2973067801u32);
    let mut v99: u32 = v98.wrapping_sub(v97);
    let mut v100: u32 = v99 & 4294967287u32;
    let mut v101: u32 = v100 ^ 326396697u32;
    let mut v102: u32 = v101 << 1 as u64;
    let mut v103: u32 = v102 & 680779618u32;
    let mut v104: u32 = v101.wrapping_add(1414131633u32);
    let mut v105: u32 = v104.wrapping_sub(v103);
    let mut v106: u32 = v86 ^ 2001709934u32;
    let mut v107: u32 = v105 ^ 1414131633u32;
    let mut v108: u32 = v107 | v106;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 90u32;
    let mut v111: u64 = v69 << 1 as u64;
    let mut v112: u64 = v1
        .wrapping_add(117 as u64);
    let mut v113: u64 = v112.wrapping_add(v111);
    let mut v114: u64 = v113 & (127 as u64);
    let mut v115: u64 = v13.wrapping_add(v114);
    let mut v116: u32 = v108.wrapping_add(45u32);
    let mut v117: u32 = v116.wrapping_sub(v110);
    let mut v118: u32 = v117 & 255u32;
    let mut v119: u32 = v118 ^ 25u32;
    let mut v120: u64 = v119 as u64;
    prefix_write_sized::<1>(ctx, v115, v120);
    let mut v122: u8 = ((v1 == (1409982839 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v123: u64 = v1.wrapping_add(1 as u64);
    let mut v124: u64 = v106 as u64;
    let mut v125: u64 = v82 as u64;
    let mut v126: u64 = v9 & (4294967295 as u64);
    let mut v127: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v128: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v129: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v130: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v131: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v132: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v133: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v134: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v135: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v136: u64 = v122 as u64;
    let mut v137: u64 = (if v122 as i32 != 0 {
        4294956597 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v138: u64 = v9.wrapping_add(v137);
    let mut v139: u64 = v138 & (4294967295 as u64);
    let mut v140: u64 = v9.wrapping_add(v136);
    let mut v141: u64 = v140 << 32 as u64;
    let mut v142: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v143: u64 = (v141 as i64 >> 30 as u64)
        as u64;
    let mut v144: u64 = v142.wrapping_add(v143);
    let mut v145: u64 = prefix_read_sized::<4>(ctx, v144);
    let mut v146: u64 = v145 << 32 as u64;
    let mut v147: u64 = (v146 as i64 >> 32 as u64)
        as u64;
    let mut v148: u64 = p1
        .wrapping_add(2861792 as u64);
    let mut v149: u64 = v147.wrapping_add(v148);
    let mut v150: u8 = ((v149 < v147) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v151: u64 = (18446744073706689823 as u64)
        .wrapping_sub(p1);
    let mut v152: u64 = v151 ^ v147;
    let mut v153: u64 = v149 ^ v147;
    let mut v154: u64 = v153 & v152;
    let mut v155: u8 = ((v149 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v156: u8 = v149 as u8;
    let mut v157: u8 = (v156 as u64 >> 4 as u64)
        as u8;
    let mut v158: u8 = v157 ^ v156;
    let mut v159: u8 = (v158 as u64 >> 2 as u64)
        as u8;
    let mut v160: u8 = v159 ^ v158;
    let mut v161: u8 = (v160 as u64 >> 1 as u64)
        as u8;
    let mut v162: u8 = v161 ^ v160;
    *p0 = v149;
    *v135 = v124;
    *v134 = v148;
    *v0 = v123;
    *v133 = v126;
    *v132 = v125;
    *v2 = v3;
    *v4 = v5;
    *v131 = v49;
    *v130 = v45;
    *v6 = v7;
    *v8 = v139;
    *v10 = v11;
    *v129 = v38;
    *v12 = v13;
    *v14 = v15;
    let mut v179: u8 = v162 << 2 as u64;
    let mut v180: u8 = v179 & 4u8;
    let mut v181: u8 = v150;
    let mut v182: u8 = v180 | v181;
    let mut v183: u8 = v182 ^ 4u8;
    let mut v184: u64 = v183 as u64;
    let mut v185: u64 = (if v155 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v186: u64 = v149 >> 56 as u64;
    let mut v187: u64 = v186 & (128 as u64);
    let mut v188: u64 = v154 >> 52 as u64;
    let mut v189: u64 = v188 & (2048 as u64);
    let mut v190: u64 = v187 | v185;
    let mut v191: u64 = v190 | v189;
    let mut v192: u64 = v191 | v184;
    *v128 = v192;
    *v127 = 2245 as u64;
    let mut v195: u64 = v149.wrapping_sub(p1);
    return v195;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bac78(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v22
        .wrapping_add(18446744073608458449 as u64);
    let mut v29: u64 = v16
        .wrapping_add(18446744073691760134 as u64);
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v14
        .wrapping_add(18446744073640826990 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v19 << 32 as u64;
    let mut v36: u64 = v35
        .wrapping_add(45938970198016 as u64);
    let mut v37: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v38: u64 = (v36 as i64 >> 30 as u64)
        as u64;
    let mut v39: u64 = v38.wrapping_add(v37);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 32 as u64)
        as u64;
    let mut v43: u64 = p1
        .wrapping_add(2862200 as u64);
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u8 = ((v44 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v46: u64 = (18446744073706689415 as u64)
        .wrapping_sub(p1);
    let mut v47: u64 = v46 ^ v42;
    let mut v48: u64 = v44 ^ v43;
    let mut v49: u64 = v48 & v47;
    let mut v50: u8 = ((v44 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u8 = v44 as u8;
    let mut v52: u8 = (v51 as u64 >> 4 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 2 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (v55 as u64 >> 1 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    let mut v58: u64 = p1
        .wrapping_add(2862304 as u64);
    let mut v59: u64 = v10
        .wrapping_add(18446744073709547672 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709547768 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709547776 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v44.wrapping_sub(p1);
    *p0 = 591890117 as u64;
    *v0 = v1;
    *v2 = v44;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v58;
    *v15 = v62;
    *v17 = v60;
    *v18 = v19;
    *v20 = v37;
    *v21 = v28;
    *v23 = v24;
    *v25 = v64;
    let mut v82: u8 = v57 << 2 as u64;
    let mut v83: u8 = v82 & 4u8;
    let mut v84: u8 = v45;
    let mut v85: u8 = v83 | v84;
    let mut v86: u8 = v85 ^ 4u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v50 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v44 >> 56 as u64;
    let mut v90: u64 = v89 & (128 as u64);
    let mut v91: u64 = v49 >> 52 as u64;
    let mut v92: u64 = v91 & (2048 as u64);
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v26 = v95;
    *v27 = 2245 as u64;
    return v65;
}
