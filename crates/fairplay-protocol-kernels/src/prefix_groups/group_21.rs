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
pub(crate) unsafe fn temari_spc_key_setup_2c4c01(ctx: *mut super::prefix_context, 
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
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: u64 = v0.wrapping_add(6 as u64);
    let mut v24: u64 = v23 & (4294967295 as u64);
    let mut v25: u64 = v8
        .wrapping_add(18446744073709540704 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v26 << 1 as u64;
    let mut v28: u64 = v27 & (4294967294 as u64);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709543616 as u64);
    prefix_write_sized::<4>(ctx, v29, v28);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709545276 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32 >> 6 as u64;
    let mut v34: u64 = v17 & (845619200 as u64);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36.wrapping_sub(v34);
    let mut v38: u64 = v37 ^ (422810604 as u64);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v38 | v40;
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v42);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709550336 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1111390458 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709550464 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49
        .wrapping_add(1910533458 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v51);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709540560 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1826591639 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709540624 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(1864767639 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    let mut v61: u64 = v8
        .wrapping_add(18446744073709540584 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(463564635 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709540552 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v66
        .wrapping_add(1278256895 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    let mut v69: u64 = v26 & (4294967295 as u64);
    let mut v70: u64 = v69 ^ (1908127743 as u64);
    prefix_write_sized::<8>(ctx, v25, v70);
    let mut v72: u64 = v33 & (67108863 as u64);
    let mut v73: u64 = v72 ^ (2 as u64);
    let mut v74: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v75 & (2222780916 as u64);
    prefix_write_sized::<4>(ctx, v74, v76);
    let mut v78: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 & (3821066916 as u64);
    prefix_write_sized::<4>(ctx, v78, v80);
    let mut v82: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v83 & (3653183278 as u64);
    prefix_write_sized::<4>(ctx, v82, v84);
    let mut v86: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 & (3729535278 as u64);
    prefix_write_sized::<4>(ctx, v86, v88);
    let mut v90: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v91: u64 = prefix_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 & (927129270 as u64);
    prefix_write_sized::<4>(ctx, v90, v92);
    let mut v94: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (2556513790 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v0 << 32 as u64;
    let mut v99: u64 = (v98 as i64 >> 30 as u64)
        as u64;
    let mut v100: u64 = v15.wrapping_add(v99);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v101 << 32 as u64;
    let mut v103: u64 = (v102 as i64 >> 32 as u64)
        as u64;
    let mut v104: u64 = p1
        .wrapping_add(2903041 as u64);
    let mut v105: u64 = v103.wrapping_add(v104);
    let mut v106: u8 = ((v105 < v104) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v107: u64 = (18446744073706648574 as u64)
        .wrapping_sub(p1);
    let mut v108: u64 = v107 ^ v103;
    let mut v109: u64 = v105 ^ v104;
    let mut v110: u64 = v109 & v108;
    let mut v111: u8 = ((v105 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v112: u8 = v105 as u8;
    let mut v113: u8 = (v112 as u64 >> 4 as u64)
        as u8;
    let mut v114: u8 = v113 ^ v112;
    let mut v115: u8 = (v114 as u64 >> 2 as u64)
        as u8;
    let mut v116: u8 = v115 ^ v114;
    let mut v117: u8 = (v116 as u64 >> 1 as u64)
        as u8;
    let mut v118: u8 = v117 ^ v116;
    let mut v119: u64 = p1
        .wrapping_add(2903296 as u64);
    let mut v120: u64 = v105.wrapping_sub(p1);
    *p0 = 286677623 as u64;
    *v1 = v2;
    *v3 = v51;
    *v4 = v119;
    *v5 = v24;
    *v6 = v105;
    *v7 = v8;
    *v9 = v10;
    *v11 = 2859588109 as u64;
    *v12 = v68;
    *v13 = v56;
    *v14 = v15;
    *v16 = v47;
    *v18 = v73;
    *v19 = v64;
    *v20 = v60;
    let mut v137: u8 = v118 << 2 as u64;
    let mut v138: u8 = v137 & 4u8;
    let mut v139: u8 = v106;
    let mut v140: u8 = v138 | v139;
    let mut v141: u8 = v140 ^ 4u8;
    let mut v142: u64 = v141 as u64;
    let mut v143: u64 = (if v111 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v144: u64 = v105 >> 56 as u64;
    let mut v145: u64 = v144 & (128 as u64);
    let mut v146: u64 = v110 >> 52 as u64;
    let mut v147: u64 = v146 & (2048 as u64);
    let mut v148: u64 = v145 | v143;
    let mut v149: u64 = v148 | v147;
    let mut v150: u64 = v149 | v142;
    *v21 = v150;
    *v22 = 2245 as u64;
    return v120;
}
pub(crate) unsafe fn temari_spc_key_setup_2c4d00(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v25.wrapping_mul(5621u32);
    let mut v28: u32 = v26.wrapping_add(2393523945u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_mul(125400505 as u64);
    let mut v31: u64 = v30 >> 40 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294958528u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v27.wrapping_add(3505881343u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v10.wrapping_mul(v37);
    let mut v39: u64 = v38 >> 44 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294961144u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v35 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50.wrapping_add(v43);
    let mut v52: u64 = v48 & (255 as u64);
    let mut v53: u64 = v52 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v51, v53);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (286677878 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v0.wrapping_add(1 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v4 & (4294967295 as u64);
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u64 = (if v56 as i32 != 0 {
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v66: u64 = v56 as u64;
    let mut v67: u64 = (if v56 as i32 != 0 {
        4294967289 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v68: u64 = v67.wrapping_add(v4);
    let mut v69: u64 = v68 & (4294967295 as u64);
    let mut v70: u64 = v4.wrapping_add(v66);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v16.wrapping_add(v72);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = (v75 as i64 >> 32 as u64)
        as u64;
    let mut v77: u64 = v76.wrapping_add(v2);
    let mut v78: u8 = ((v77 < v76) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v79: u64 = v2 ^ v76;
    let mut v80: u64 = v79
        ^ (18446744073709551615 as u64);
    let mut v81: u64 = v77 ^ v76;
    let mut v82: u64 = v81 & v80;
    let mut v83: u8 = ((v77 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u8 = v77 as u8;
    let mut v85: u8 = (v84 as u64 >> 4 as u64) as u8;
    let mut v86: u8 = v85 ^ v84;
    let mut v87: u8 = (v86 as u64 >> 2 as u64) as u8;
    let mut v88: u8 = v87 ^ v86;
    let mut v89: u8 = (v88 as u64 >> 1 as u64) as u8;
    let mut v90: u8 = v89 ^ v88;
    *p0 = v58;
    *v64 = v65;
    *v63 = v77;
    *v1 = v2;
    *v3 = v69;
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
    let mut v107: u8 = v90 << 2 as u64;
    let mut v108: u8 = v107 & 4u8;
    let mut v109: u8 = v78;
    let mut v110: u8 = v108 | v109;
    let mut v111: u8 = v110 ^ 4u8;
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = (if v83 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v114: u64 = v77 >> 56 as u64;
    let mut v115: u64 = v114 & (128 as u64);
    let mut v116: u64 = v82 >> 52 as u64;
    let mut v117: u64 = v116 & (2048 as u64);
    let mut v118: u64 = v115 | v113;
    let mut v119: u64 = v118 | v117;
    let mut v120: u64 = v119 | v112;
    *v61 = v120;
    *v60 = 2245 as u64;
    let mut v123: u64 = v77.wrapping_sub(p1);
    return v123;
}
pub(crate) unsafe fn temari_spc_key_setup_2c4d83(ctx: *mut super::prefix_context, 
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: u64 = v3
        .wrapping_add(18446744073709543616 as u64);
    let mut v21: u64 = prefix_read_sized::<4>(ctx, v20);
    let mut v22: u64 = v21 & (3816255486 as u64);
    prefix_write_sized::<4>(ctx, v20, v22);
    let mut v24: u64 = v3
        .wrapping_add(18446744073709551440 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v1.wrapping_add(3 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v34: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v35: u64 = v15 << 62 as u64;
    let mut v36: u64 = v25 << 30 as u64;
    let mut v37: u64 = v36
        & (4611686014132420608 as u64);
    let mut v38: u64 = v37 | v35;
    let mut v39: u64 = v38 >> 32 as u64;
    let mut v40: u64 = v3
        .wrapping_add(18446744073709545276 as u64);
    prefix_write_sized::<4>(ctx, v40, v39);
    let mut v42: u64 = v3
        .wrapping_add(18446744073709551504 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v13.wrapping_sub(v43);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v3
        .wrapping_add(18446744073709550336 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v3
        .wrapping_add(18446744073709550464 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v3
        .wrapping_add(18446744073709551280 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v3
        .wrapping_add(18446744073709551512 as u64);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v9.wrapping_sub(v56);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v3
        .wrapping_add(18446744073709540560 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v3
        .wrapping_add(18446744073709551520 as u64);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v19.wrapping_sub(v62);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v3
        .wrapping_add(18446744073709540624 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v3
        .wrapping_add(18446744073709551528 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v17.wrapping_sub(v68);
    let mut v70: u64 = v69 & (4294967295 as u64);
    let mut v71: u64 = v3
        .wrapping_add(18446744073709540584 as u64);
    prefix_write_sized::<8>(ctx, v71, v70);
    let mut v73: u64 = v3
        .wrapping_add(18446744073709551536 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v7.wrapping_sub(v74);
    let mut v76: u64 = v75 & (4294967295 as u64);
    let mut v77: u64 = v3
        .wrapping_add(18446744073709540552 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v80
        .wrapping_add(683 as u64);
    let mut v82: u64 = prefix_read_sized::<1>(ctx, v81);
    let mut v83: u64 = v82 & (255 as u64);
    let mut v84: u64 = v83 ^ (50 as u64);
    let mut v85: u64 = v83 << 1 as u64;
    let mut v86: u64 = v85 & (410 as u64);
    let mut v87: u64 = v84.wrapping_sub(v86);
    let mut v88: u32 = v87 as u32;
    let mut v89: u32 = v88.wrapping_add(72542925u32);
    let mut v90: u64 = v80
        .wrapping_add(2170 as u64);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v90);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 & 255u32;
    let mut v94: u64 = v80
        .wrapping_add(3869 as u64);
    let mut v95: u64 = prefix_read_sized::<1>(ctx, v94);
    let mut v96: u32 = v95 as u32;
    let mut v97: u32 = v96 & 255u32;
    let mut v98: u64 = v80
        .wrapping_add(4476 as u64);
    let mut v99: u64 = prefix_read_sized::<1>(ctx, v98);
    let mut v100: u32 = v99 as u32;
    let mut v101: u32 = v100 & 255u32;
    let mut v102: u32 = v101 ^ 50u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 34u32;
    let mut v105: u32 = v102.wrapping_sub(v104);
    let mut v106: u32 = v105 << 16 as u64;
    let mut v107: u32 = v97 ^ 50u32;
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108 & 188u32;
    let mut v110: u32 = v107.wrapping_sub(v109);
    let mut v111: u32 = v110 << 8 as u64;
    let mut v112: u32 = v106.wrapping_add(2953904128u32);
    let mut v113: u32 = v112 ^ 2953904128u32;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 616693760u32;
    let mut v116: u32 = v113.wrapping_add(1382104116u32);
    let mut v117: u32 = v116.wrapping_sub(v115);
    let mut v118: u32 = v111.wrapping_add(3351076352u32);
    let mut v119: u32 = v118 ^ 3351076352u32;
    let mut v120: u32 = v119 << 1 as u64;
    let mut v121: u32 = v120 & 17980928u32;
    let mut v122: u32 = v119.wrapping_add(8990706u32);
    let mut v123: u32 = v122.wrapping_sub(v121);
    let mut v124: u32 = v117 ^ 1382104116u32;
    let mut v125: u32 = v123 ^ 8990706u32;
    let mut v126: u32 = v124 | v125;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 3510711688u32;
    let mut v129: u32 = v126.wrapping_add(1755355844u32);
    let mut v130: u32 = v129.wrapping_sub(v128);
    let mut v131: u32 = v93 ^ 50u32;
    let mut v132: u32 = v131 << 1 as u64;
    let mut v133: u32 = v132 & 450u32;
    let mut v134: u32 = v131.wrapping_add(63755489u32);
    let mut v135: u32 = v134.wrapping_sub(v133);
    let mut v136: u32 = v130 ^ 1755355844u32;
    let mut v137: u32 = v135 ^ 63755489u32;
    let mut v138: u32 = v136 | v137;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 15541362u32;
    let mut v141: u32 = v138.wrapping_sub(v140);
    let mut v142: u32 = v141 << 8 as u64;
    let mut v143: u32 = v142.wrapping_add(1989294336u32);
    let mut v144: u32 = v143 ^ 1989294336u32;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 1834458624u32;
    let mut v147: u32 = v144.wrapping_add(917229364u32);
    let mut v148: u32 = v147.wrapping_sub(v146);
    let mut v149: u32 = v148 ^ 917229364u32;
    let mut v150: u32 = v89 ^ 72542925u32;
    let mut v151: u32 = v149 | v150;
    let mut v152: u64 = v151 as u64;
    let mut v153: u64 = v3
        .wrapping_add(18446744073709550216 as u64);
    prefix_write_sized::<8>(ctx, v153, v152);
    let mut v155: u32 = v151 << 1 as u64;
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = v3
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<4>(ctx, v157, v156);
    let mut v159: u64 = v80
        .wrapping_add(1419 as u64);
    let mut v160: u64 = prefix_read_sized::<1>(ctx, v159);
    let mut v161: u32 = v160 as u32;
    let mut v162: u32 = v161 & 255u32;
    let mut v163: u64 = v80
        .wrapping_add(4165 as u64);
    let mut v164: u64 = prefix_read_sized::<1>(ctx, v163);
    let mut v165: u32 = v164 as u32;
    let mut v166: u32 = v165 & 255u32;
    let mut v167: u64 = v80
        .wrapping_add(3581 as u64);
    let mut v168: u64 = prefix_read_sized::<1>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169 & 255u32;
    let mut v171: u32 = v170 ^ 50u32;
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172 & 472u32;
    let mut v174: u32 = v171.wrapping_sub(v173);
    let mut v175: u32 = v174 << 8 as u64;
    let mut v176: u32 = v175.wrapping_add(1711008768u32);
    let mut v177: u32 = v176 ^ 1711008768u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 344104960u32;
    let mut v180: u32 = v177.wrapping_add(1245794425u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u32 = v166 ^ 50u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 366u32;
    let mut v185: u32 = v182.wrapping_add(677001911u32);
    let mut v186: u32 = v185.wrapping_sub(v184);
    let mut v187: u32 = v181 ^ 1245794425u32;
    let mut v188: u32 = v186 ^ 677001911u32;
    let mut v189: u32 = v187 | v188;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 41790u32;
    let mut v192: u32 = v189.wrapping_sub(v191);
    let mut v193: u32 = v192 << 16 as u64;
    let mut v194: u64 = v3
        .wrapping_add(18446744073709551472 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v195
        .wrapping_add(1123 as u64);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v196);
    let mut v198: u32 = v197 as u32;
    let mut v199: u32 = v198 & 255u32;
    let mut v200: u32 = v199 ^ 50u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 250u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203 << 8 as u64;
    let mut v205: u32 = v193.wrapping_add(3516858368u32);
    let mut v206: u32 = v205 ^ 3516858368u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 1201930240u32;
    let mut v209: u32 = v206.wrapping_add(601018187u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u32 = v204.wrapping_add(4118838528u32);
    let mut v212: u32 = v211 ^ 4118838528u32;
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u32 = v213 & 1491988480u32;
    let mut v215: u32 = v212.wrapping_add(745994313u32);
    let mut v216: u32 = v215.wrapping_sub(v214);
    let mut v217: u32 = v210 ^ 601018187u32;
    let mut v218: u32 = v216 ^ 745994313u32;
    let mut v219: u32 = v217 | v218;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 87966074u32;
    let mut v222: u32 = v219.wrapping_add(43983037u32);
    let mut v223: u32 = v222.wrapping_sub(v221);
    let mut v224: u32 = v162 ^ 50u32;
    let mut v225: u32 = v224 << 1 as u64;
    let mut v226: u32 = v225 & 148u32;
    let mut v227: u32 = v224.wrapping_add(783612234u32);
    let mut v228: u32 = v227.wrapping_sub(v226);
    let mut v229: u32 = v223 ^ 43983037u32;
    let mut v230: u32 = v228 ^ 783612234u32;
    let mut v231: u32 = v229 | v230;
    let mut v232: u64 = v231 as u64;
    let mut v233: u64 = v80
        .wrapping_add(3892 as u64);
    let mut v234: u64 = prefix_read_sized::<1>(ctx, v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 & 255u32;
    let mut v237: u64 = v3
        .wrapping_add(18446744073709551552 as u64);
    let mut v238: u64 = prefix_read_sized::<8>(ctx, v237);
    let mut v239: u64 = v238
        .wrapping_add(2716 as u64);
    let mut v240: u64 = prefix_read_sized::<1>(ctx, v239);
    let mut v241: u32 = v240 as u32;
    let mut v242: u32 = v241 & 255u32;
    let mut v243: u64 = v80
        .wrapping_add(1237 as u64);
    let mut v244: u64 = prefix_read_sized::<1>(ctx, v243);
    let mut v245: u32 = v244 as u32;
    let mut v246: u32 = v245 & 255u32;
    let mut v247: u32 = v236 ^ 50u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 374u32;
    let mut v250: u32 = v247.wrapping_sub(v249);
    let mut v251: u32 = v250 << 16 as u64;
    let mut v252: u64 = v80
        .wrapping_add(1343 as u64);
    let mut v253: u64 = prefix_read_sized::<1>(ctx, v252);
    let mut v254: u32 = v253 as u32;
    let mut v255: u32 = v254 & 255u32;
    let mut v256: u32 = v242 ^ 50u32;
    let mut v257: u32 = v256 << 1 as u64;
    let mut v258: u32 = v257 & 464u32;
    let mut v259: u32 = v256.wrapping_sub(v258);
    let mut v260: u32 = v259 << 8 as u64;
    let mut v261: u32 = v251.wrapping_add(867893248u32);
    let mut v262: u32 = v261 ^ 867893248u32;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 26607616u32;
    let mut v265: u32 = v262.wrapping_add(1087046065u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u32 = v260.wrapping_add(163178496u32);
    let mut v268: u32 = v267 ^ 163178496u32;
    let mut v269: u32 = v268 << 1 as u64;
    let mut v270: u32 = v269 & 829834752u32;
    let mut v271: u32 = v268.wrapping_add(414917416u32);
    let mut v272: u32 = v271.wrapping_sub(v270);
    let mut v273: u32 = v266 ^ 1087046065u32;
    let mut v274: u32 = v272 ^ 414917416u32;
    let mut v275: u32 = v274 | v273;
    let mut v276: u32 = v275 << 1 as u64;
    let mut v277: u32 = v276 & 3011182024u32;
    let mut v278: u32 = v275.wrapping_add(1505591012u32);
    let mut v279: u32 = v278.wrapping_sub(v277);
    let mut v280: u32 = v255 ^ 50u32;
    let mut v281: u32 = v280 << 1 as u64;
    let mut v282: u32 = v281 & 456u32;
    let mut v283: u32 = v280.wrapping_add(807910628u32);
    let mut v284: u32 = v283.wrapping_sub(v282);
    let mut v285: u32 = v279 ^ 1505591012u32;
    let mut v286: u32 = v284 ^ 807910628u32;
    let mut v287: u32 = v285 | v286;
    let mut v288: u32 = v287 << 1 as u64;
    let mut v289: u32 = v288 & 9992116u32;
    let mut v290: u32 = v287.wrapping_sub(v289);
    let mut v291: u32 = v290 << 8 as u64;
    let mut v292: u64 = v80
        .wrapping_add(994 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u32 = v293 as u32;
    let mut v295: u32 = v294 & 255u32;
    let mut v296: u64 = v80
        .wrapping_add(5993 as u64);
    let mut v297: u64 = prefix_read_sized::<1>(ctx, v296);
    let mut v298: u32 = v297 as u32;
    let mut v299: u32 = v298 & 255u32;
    let mut v300: u32 = v291.wrapping_add(3426474496u32);
    let mut v301: u32 = v300 ^ 3426474496u32;
    let mut v302: u32 = v301 << 1 as u64;
    let mut v303: u32 = v302 & 3872774656u32;
    let mut v304: u32 = v301.wrapping_add(1936387437u32);
    let mut v305: u32 = v304.wrapping_sub(v303);
    let mut v306: u32 = v299 ^ 50u32;
    let mut v307: u32 = v306 << 1 as u64;
    let mut v308: u32 = v307 & 356u32;
    let mut v309: u32 = v306.wrapping_add(1446897586u32);
    let mut v310: u32 = v309.wrapping_sub(v308);
    let mut v311: u32 = v310 ^ 1446897586u32;
    let mut v312: u32 = v311 | v187;
    let mut v313: u32 = v312 << 1 as u64;
    let mut v314: u32 = v313 & 34686u32;
    let mut v315: u32 = v312.wrapping_sub(v314);
    let mut v316: u32 = v315 << 16 as u64;
    let mut v317: u64 = v195
        .wrapping_add(2443 as u64);
    let mut v318: u64 = prefix_read_sized::<1>(ctx, v317);
    let mut v319: u32 = v318 as u32;
    let mut v320: u32 = v319 & 255u32;
    let mut v321: u32 = v295 ^ 50u32;
    let mut v322: u32 = v295 << 1 as u64;
    let mut v323: u32 = v322 & 8u32;
    let mut v324: u32 = v321.wrapping_sub(v323);
    let mut v325: u32 = v324 << 8 as u64;
    let mut v326: u32 = v320 ^ 50u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 114u32;
    let mut v329: u32 = v326.wrapping_sub(v328);
    let mut v330: u32 = v329 << 16 as u64;
    let mut v331: u64 = v238
        .wrapping_add(4825 as u64);
    let mut v332: u64 = prefix_read_sized::<1>(ctx, v331);
    let mut v333: u64 = v332 & (255 as u64);
    let mut v334: u64 = v333 ^ (50 as u64);
    let mut v335: u64 = v334 << 1 as u64;
    let mut v336: u64 = v335 & (254 as u64);
    let mut v337: u64 = v334.wrapping_sub(v336);
    let mut v338: u32 = v337 as u32;
    let mut v339: u32 = v338.wrapping_add(1802649471u32);
    let mut v340: u32 = v316.wrapping_add(1136590848u32);
    let mut v341: u32 = v340 ^ 1136590848u32;
    let mut v342: u32 = v341 << 1 as u64;
    let mut v343: u32 = v342 & 3326869504u32;
    let mut v344: u32 = v341.wrapping_add(1663456411u32);
    let mut v345: u32 = v344.wrapping_sub(v343);
    let mut v346: u32 = v325.wrapping_add(491783168u32);
    let mut v347: u32 = v346 ^ 491783168u32;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 676505088u32;
    let mut v350: u32 = v347.wrapping_add(1411994529u32);
    let mut v351: u32 = v350.wrapping_sub(v349);
    let mut v352: u32 = v345 ^ 1663456411u32;
    let mut v353: u32 = v351 ^ 1411994529u32;
    let mut v354: u32 = v352 | v353;
    let mut v355: u32 = v354 << 1 as u64;
    let mut v356: u32 = v355 & 3171181722u32;
    let mut v357: u32 = v354.wrapping_add(1585590861u32);
    let mut v358: u32 = v357.wrapping_sub(v356);
    let mut v359: u32 = v246 ^ 50u32;
    let mut v360: u32 = v359 << 1 as u64;
    let mut v361: u32 = v360 & 432u32;
    let mut v362: u32 = v359.wrapping_add(1043627992u32);
    let mut v363: u32 = v362.wrapping_sub(v361);
    let mut v364: u32 = v305 ^ 1936387437u32;
    let mut v365: u32 = v363 ^ 1043627992u32;
    let mut v366: u32 = v364 | v365;
    let mut v367: u64 = v366 as u64;
    let mut v368: u64 = v80
        .wrapping_add(2701 as u64);
    let mut v369: u64 = prefix_read_sized::<1>(ctx, v368);
    let mut v370: u32 = v369 as u32;
    let mut v371: u32 = v370 & 255u32;
    let mut v372: u64 = v80
        .wrapping_add(2807 as u64);
    let mut v373: u64 = prefix_read_sized::<1>(ctx, v372);
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = v374 & 255u32;
    let mut v376: u32 = v371 ^ 50u32;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 180u32;
    let mut v379: u32 = v376.wrapping_sub(v378);
    let mut v380: u32 = v358 ^ 1585590861u32;
    let mut v381: u32 = v339 ^ 1802649471u32;
    let mut v382: u32 = v380 | v381;
    let mut v383: u64 = v382 as u64;
    let mut v384: u32 = v375 ^ 50u32;
    let mut v385: u32 = v384 << 1 as u64;
    let mut v386: u32 = v385 & 422u32;
    let mut v387: u32 = v384.wrapping_sub(v386);
    let mut v388: u32 = v330.wrapping_add(3677945856u32);
    let mut v389: u32 = v388 ^ 3677945856u32;
    let mut v390: u32 = v389 << 1 as u64;
    let mut v391: u32 = v390 & 1991639040u32;
    let mut v392: u32 = v389.wrapping_add(2069588666u32);
    let mut v393: u32 = v392.wrapping_sub(v391);
    let mut v394: u32 = v339 << 8 as u64;
    let mut v395: u32 = v394 ^ 1916763904u32;
    let mut v396: u64 = v395 as u64;
    let mut v397: u32 = v395 << 1 as u64;
    let mut v398: u32 = v397 & 1966207488u32;
    let mut v399: u32 = v395.wrapping_add(2056845629u32);
    let mut v400: u32 = v399.wrapping_sub(v398);
    let mut v401: u64 = v3
        .wrapping_add(18446744073709540568 as u64);
    prefix_write_sized::<8>(ctx, v401, v232);
    let mut v403: u32 = v231 << 1 as u64;
    let mut v404: u64 = v403 as u64;
    prefix_write_sized::<4>(ctx, v73, v404);
    let mut v406: u32 = v379 << 16 as u64;
    let mut v407: u32 = v387 << 8 as u64;
    let mut v408: u32 = v393 ^ 2069588666u32;
    let mut v409: u32 = v400 ^ 2056845629u32;
    let mut v410: u32 = v409 | v408;
    let mut v411: u32 = v410 << 1 as u64;
    let mut v412: u32 = v411 & 1818701050u32;
    let mut v413: u32 = v410.wrapping_add(909350525u32);
    let mut v414: u32 = v413.wrapping_sub(v412);
    let mut v415: u32 = v406.wrapping_add(374996992u32);
    let mut v416: u32 = v415 ^ 374996992u32;
    let mut v417: u64 = v416 as u64;
    let mut v418: u32 = v416 << 1 as u64;
    let mut v419: u32 = v418 & 1941962752u32;
    let mut v420: u32 = v416.wrapping_add(971011328u32);
    let mut v421: u32 = v420.wrapping_sub(v419);
    let mut v422: u32 = v407.wrapping_add(3769291520u32);
    let mut v423: u32 = v422 ^ 3769291520u32;
    let mut v424: u32 = v423 << 1 as u64;
    let mut v425: u32 = v424 & 601854464u32;
    let mut v426: u32 = v423.wrapping_add(300927366u32);
    let mut v427: u32 = v426.wrapping_sub(v425);
    let mut v428: u64 = v238
        .wrapping_add(812 as u64);
    let mut v429: u64 = prefix_read_sized::<1>(ctx, v428);
    let mut v430: u32 = v429 as u32;
    let mut v431: u32 = v430 & 255u32;
    let mut v432: u32 = v421 ^ 971011328u32;
    let mut v433: u32 = v427 ^ 300927366u32;
    let mut v434: u32 = v433 | v432;
    let mut v435: u32 = v434 << 1 as u64;
    let mut v436: u32 = v435 & 699617504u32;
    let mut v437: u32 = v434.wrapping_add(1423550576u32);
    let mut v438: u32 = v437.wrapping_sub(v436);
    let mut v439: u32 = v431 ^ 50u32;
    let mut v440: u32 = v439 << 1 as u64;
    let mut v441: u32 = v440 & 362u32;
    let mut v442: u32 = v439.wrapping_add(1604663733u32);
    let mut v443: u32 = v442.wrapping_sub(v441);
    let mut v444: u64 = v80
        .wrapping_add(4514 as u64);
    let mut v445: u64 = prefix_read_sized::<1>(ctx, v444);
    let mut v446: u32 = v445 as u32;
    let mut v447: u32 = v446 & 255u32;
    let mut v448: u32 = v438 ^ 1423550576u32;
    let mut v449: u32 = v443 ^ 1604663733u32;
    let mut v450: u32 = v448 | v449;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 11767704u32;
    let mut v453: u32 = v450.wrapping_sub(v452);
    let mut v454: u32 = v453 << 8 as u64;
    let mut v455: u32 = v454.wrapping_add(3653749760u32);
    let mut v456: u32 = v455 ^ 3653749760u32;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 4165730304u32;
    let mut v459: u32 = v456.wrapping_add(2082865229u32);
    let mut v460: u32 = v459.wrapping_sub(v458);
    let mut v461: u32 = v447 ^ 50u32;
    let mut v462: u32 = v446 << 1 as u64;
    let mut v463: u32 = v462 & 146u32;
    let mut v464: u32 = v461.wrapping_sub(v463);
    let mut v465: u32 = v464.wrapping_add(1852668233u32);
    let mut v466: u64 = v80
        .wrapping_add(5682 as u64);
    let mut v467: u64 = prefix_read_sized::<1>(ctx, v466);
    let mut v468: u32 = v467 as u32;
    let mut v469: u32 = v468 & 255u32;
    let mut v470: u32 = v414 ^ 909350525u32;
    let mut v471: u32 = v465 ^ 1852668233u32;
    let mut v472: u32 = v470 | v471;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 4445242u32;
    let mut v475: u32 = v472.wrapping_sub(v474);
    let mut v476: u32 = v475 << 8 as u64;
    let mut v477: u32 = v469 ^ 50u32;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 132u32;
    let mut v480: u32 = v477.wrapping_add(1289494082u32);
    let mut v481: u32 = v480.wrapping_sub(v479);
    let mut v482: u32 = v460 ^ 2082865229u32;
    let mut v483: u32 = v481 ^ 1289494082u32;
    let mut v484: u32 = v482 | v483;
    let mut v485: u64 = v484 as u64;
    let mut v486: u32 = v476.wrapping_add(2716474624u32);
    let mut v487: u32 = v486 ^ 2716474624u32;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 3911991296u32;
    let mut v490: u32 = v487.wrapping_add(1955995740u32);
    let mut v491: u32 = v490.wrapping_sub(v489);
    let mut v492: u64 = v80
        .wrapping_add(1616 as u64);
    let mut v493: u64 = prefix_read_sized::<1>(ctx, v492);
    let mut v494: u32 = v493 as u32;
    let mut v495: u32 = v494 & 255u32;
    let mut v496: u32 = v495 ^ 50u32;
    let mut v497: u32 = v495 << 1 as u64;
    let mut v498: u32 = v497 & 8u32;
    let mut v499: u32 = v496.wrapping_add(624955140u32);
    let mut v500: u32 = v499.wrapping_sub(v498);
    let mut v501: u64 = v3
        .wrapping_add(18446744073709540720 as u64);
    prefix_write_sized::<8>(ctx, v501, v367);
    let mut v503: u32 = v366 << 1 as u64;
    let mut v504: u64 = v503 as u64;
    prefix_write_sized::<4>(ctx, v67, v504);
    let mut v506: u32 = v491 ^ 1955995740u32;
    let mut v507: u32 = v500 ^ 624955140u32;
    let mut v508: u32 = v506 | v507;
    let mut v509: u64 = v508 as u64;
    let mut v510: u64 = v1 << 32 as u64;
    let mut v511: u64 = (v510 as i64 >> 30 as u64)
        as u64;
    let mut v512: u64 = v11.wrapping_add(v511);
    let mut v513: u64 = prefix_read_sized::<4>(ctx, v512);
    let mut v514: u64 = v513 << 32 as u64;
    let mut v515: u64 = (v514 as i64 >> 32 as u64)
        as u64;
    let mut v516: u64 = p1
        .wrapping_add(2903427 as u64);
    let mut v517: u64 = v515.wrapping_add(v516);
    let mut v518: u8 = ((v517 < v516) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v519: u64 = (18446744073706648188 as u64)
        .wrapping_sub(p1);
    let mut v520: u64 = v519 ^ v515;
    let mut v521: u64 = v517 ^ v516;
    let mut v522: u64 = v521 & v520;
    let mut v523: u8 = ((v517 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v524: u8 = v517 as u8;
    let mut v525: u8 = (v524 as u64 >> 4 as u64)
        as u8;
    let mut v526: u8 = v525 ^ v524;
    let mut v527: u8 = (v526 as u64 >> 2 as u64)
        as u8;
    let mut v528: u8 = v527 ^ v526;
    let mut v529: u8 = (v528 as u64 >> 1 as u64)
        as u8;
    let mut v530: u8 = v529 ^ v528;
    let mut v531: u64 = v3
        .wrapping_add(18446744073709547680 as u64);
    prefix_write_sized::<8>(ctx, v531, v383);
    let mut v533: u32 = v382 << 1 as u64;
    let mut v534: u64 = v533 as u64;
    let mut v535: u64 = v3
        .wrapping_add(18446744073709540632 as u64);
    prefix_write_sized::<8>(ctx, v535, v485);
    let mut v537: u32 = v484 << 1 as u64;
    let mut v538: u64 = v537 as u64;
    let mut v539: u64 = v3
        .wrapping_add(18446744073709540576 as u64);
    prefix_write_sized::<8>(ctx, v539, v509);
    let mut v541: u32 = v508 << 1 as u64;
    let mut v542: u64 = v541 as u64;
    prefix_write_sized::<4>(ctx, v61, v542);
    let mut v544: u64 = p1
        .wrapping_add(2905216 as u64);
    let mut v545: u64 = p1
        .wrapping_add(2905439 as u64);
    prefix_write_sized::<8>(ctx, v24, v80);
    *p0 = v517;
    *v34 = v417;
    *v33 = 915870289 as u64;
    *v32 = v509;
    *v0 = v1;
    *v31 = v80;
    *v2 = v3;
    *v4 = v5;
    *v30 = v27;
    *v6 = v544;
    *v8 = 2859588109 as u64;
    *v10 = v396;
    *v12 = v80;
    *v14 = v545;
    *v16 = v538;
    *v18 = v534;
    let mut v563: u8 = v530 << 2 as u64;
    let mut v564: u8 = v563 & 4u8;
    let mut v565: u8 = v518;
    let mut v566: u8 = v564 | v565;
    let mut v567: u8 = v566 ^ 4u8;
    let mut v568: u64 = v567 as u64;
    let mut v569: u64 = (if v523 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v570: u64 = v517 >> 56 as u64;
    let mut v571: u64 = v570 & (128 as u64);
    let mut v572: u64 = v522 >> 52 as u64;
    let mut v573: u64 = v572 & (2048 as u64);
    let mut v574: u64 = v571 | v569;
    let mut v575: u64 = v574 | v573;
    let mut v576: u64 = v575 | v568;
    *v29 = v576;
    *v28 = 2245 as u64;
    let mut v579: u64 = v517.wrapping_sub(p1);
    return v579;
}
pub(crate) unsafe fn temari_spc_key_setup_2c5480(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v2 as u32;
    let mut v29: u32 = v28.wrapping_mul(5621u32);
    let mut v30: u32 = v28.wrapping_mul(6419u32);
    let mut v31: u32 = v29.wrapping_add(1585087295u32);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v16.wrapping_mul(v32);
    let mut v34: u64 = v33 >> 44 as u64;
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35.wrapping_mul(4294961144u32);
    let mut v37: u32 = v36.wrapping_add(v31);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u32 = v30.wrapping_add(875059131u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v42
        .wrapping_mul(125400505 as u64);
    let mut v44: u64 = v43 >> 40 as u64;
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_mul(4294958528u32);
    let mut v47: u32 = v46.wrapping_add(v41);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v40 << 7 as u64;
    let mut v50: u64 = v49 & (128 as u64);
    let mut v51: u8 = v40 as u8;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v49 as u8;
    let mut v54: u8 = v52 | v53;
    let mut v55: u8 = v54 ^ 25u8;
    let mut v56: u8 = (if 1 as u64
        & 7 as u64 == 0 as u64
    {
        v55 as u64
    } else {
        (v55 as u64)
            << (1 as u64 & 7 as u64)
            | v55 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        1 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v57: u32 = v56 as u32;
    let mut v58: u32 = v57 ^ 1539031013u32;
    let mut v59: u32 = v57 << 1 as u64;
    let mut v60: u32 = v59 & 458u32;
    let mut v61: u32 = v60.wrapping_add(v58);
    let mut v62: u32 = v61.wrapping_mul(5621u32);
    let mut v63: u32 = v62.wrapping_add(3496355607u32);
    let mut v64: u64 = v63 as u64;
    let mut v65: u64 = v16.wrapping_mul(v64);
    let mut v66: u64 = v65 >> 44 as u64;
    let mut v67: u32 = v66 as u32;
    let mut v68: u32 = v67.wrapping_mul(4294961144u32);
    let mut v69: u32 = v68.wrapping_add(v63);
    let mut v70: u64 = v69 as u64;
    let mut v71: u64 = v2.wrapping_add(1 as u64);
    let mut v72: u64 = v71 & (4294967295 as u64);
    let mut v73: u64 = v6.wrapping_add(v70);
    let mut v74: u64 = prefix_read_sized::<1>(ctx, v73);
    let mut v75: u32 = v74 as u32;
    let mut v76: u32 = v75 & 255u32;
    let mut v77: u32 = v76 ^ 50u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 104u32;
    let mut v80: u32 = v77.wrapping_add(1307565876u32);
    let mut v81: u32 = v80.wrapping_sub(v79);
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v48 << 2 as u64;
    let mut v86: u64 = v84.wrapping_add(v85);
    prefix_write_sized::<4>(ctx, v86, v82);
    let mut v88: u64 = v2 & (4294967295 as u64);
    let mut v89: u8 = ((v88 == (915870544 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v90: u8 = ((v89 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v89 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 << 2 as u64;
    let mut v95: u64 = (if v89 as i32 != 0 {
        11 as u64
    } else {
        1 as u64
    }) as u64;
    let mut v96: u64 = v95.wrapping_add(v12);
    let mut v97: u64 = v96.wrapping_add(v94);
    let mut v98: u64 = v97 & (4294967295 as u64);
    let mut v99: u64 = v89 as u64;
    let mut v100: u64 = v12.wrapping_add(v99);
    let mut v101: u64 = v100 << 32 as u64;
    let mut v102: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v103: u64 = (v101 as i64 >> 30 as u64)
        as u64;
    let mut v104: u64 = v103.wrapping_add(v102);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v105 << 32 as u64;
    let mut v107: u64 = (v106 as i64 >> 32 as u64)
        as u64;
    let mut v108: u64 = v107.wrapping_add(v14);
    let mut v109: u8 = ((v108 < v107) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v110: u64 = v14 ^ v107;
    let mut v111: u64 = v110
        ^ (18446744073709551615 as u64);
    let mut v112: u64 = v108 ^ v107;
    let mut v113: u64 = v112 & v111;
    let mut v114: u8 = ((v108 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v115: u8 = v108 as u8;
    let mut v116: u8 = (v115 as u64 >> 4 as u64)
        as u8;
    let mut v117: u8 = v116 ^ v115;
    let mut v118: u8 = (v117 as u64 >> 2 as u64)
        as u8;
    let mut v119: u8 = v118 ^ v117;
    let mut v120: u8 = (v119 as u64 >> 1 as u64)
        as u8;
    let mut v121: u8 = v120 ^ v119;
    *p0 = v98;
    *v0 = v50;
    *v1 = v72;
    *v3 = v108;
    *v4 = v102;
    *v5 = v93;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v38;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v138: u8 = v121 << 2 as u64;
    let mut v139: u8 = v138 & 4u8;
    let mut v140: u8 = v109;
    let mut v141: u8 = v139 | v140;
    let mut v142: u8 = v141 ^ 4u8;
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = (if v114 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v145: u64 = v108 >> 56 as u64;
    let mut v146: u64 = v145 & (128 as u64);
    let mut v147: u64 = v113 >> 52 as u64;
    let mut v148: u64 = v147 & (2048 as u64);
    let mut v149: u64 = v146 | v144;
    let mut v150: u64 = v149 | v148;
    let mut v151: u64 = v150 | v143;
    *v26 = v151;
    *v27 = 2245 as u64;
    let mut v154: u64 = v108.wrapping_sub(p1);
    return v154;
}
pub(crate) unsafe fn temari_spc_key_setup_2c555f(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v9
        .wrapping_add(18446744073709551304 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v0 << 32 as u64;
    let mut v32: u64 = v0
        .wrapping_add(4294967283 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v35: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v22);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = v22 ^ v39;
    let mut v43: u64 = v42
        ^ (18446744073709551615 as u64);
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
    *p0 = v33;
    *v1 = v2;
    *v3 = v4;
    *v5 = v40;
    *v6 = v34;
    *v7 = v30;
    *v8 = v9;
    *v10 = v11;
    *v12 = v33;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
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
    *v27 = v84;
    *v28 = 2245 as u64;
    return v54;
}
pub(crate) unsafe fn temari_spc_key_setup_2c5679(ctx: *mut super::prefix_context, 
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
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: u64 = v0
        .wrapping_add(4294967291 as u64);
    let mut v25: u64 = v24 & (4294967295 as u64);
    let mut v26: u64 = v9
        .wrapping_add(18446744073709550216 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27
        .wrapping_add(201522130 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v29);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709540568 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(1108729878 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709540720 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(551409116 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709547680 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(1305859557 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v42);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709540632 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1955135918 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709540576 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49
        .wrapping_add(2029860351 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v53 & (403044260 as u64);
    prefix_write_sized::<4>(ctx, v52, v54);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 & (2217459756 as u64);
    prefix_write_sized::<4>(ctx, v56, v58);
    let mut v60: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v61 & (1102818232 as u64);
    prefix_write_sized::<4>(ctx, v60, v62);
    let mut v64: u64 = v21 & (2611719114 as u64);
    let mut v65: u64 = v19 & (3910271836 as u64);
    let mut v66: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v67 & (4059720702 as u64);
    prefix_write_sized::<4>(ctx, v66, v68);
    let mut v70: u64 = v0 << 32 as u64;
    let mut v71: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v72: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v71);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = (v75 as i64 >> 32 as u64)
        as u64;
    let mut v77: u64 = p1
        .wrapping_add(2905721 as u64);
    let mut v78: u64 = v76.wrapping_add(v77);
    let mut v79: u8 = ((v78 < v77) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v80: u64 = (18446744073706645894 as u64)
        .wrapping_sub(p1);
    let mut v81: u64 = v80 ^ v76;
    let mut v82: u64 = v78 ^ v77;
    let mut v83: u64 = v82 & v81;
    let mut v84: u8 = ((v78 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u8 = v78 as u8;
    let mut v86: u8 = (v85 as u64 >> 4 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    let mut v88: u8 = (v87 as u64 >> 2 as u64) as u8;
    let mut v89: u8 = v88 ^ v87;
    let mut v90: u8 = (v89 as u64 >> 1 as u64) as u8;
    let mut v91: u8 = v90 ^ v89;
    let mut v92: u64 = p1
        .wrapping_add(2905920 as u64);
    let mut v93: u64 = v78.wrapping_sub(p1);
    *p0 = 1227369527 as u64;
    *v1 = v2;
    *v3 = v71;
    *v4 = v5;
    *v6 = v92;
    *v7 = v78;
    *v8 = v9;
    *v10 = v11;
    *v12 = 2859588109 as u64;
    *v13 = v34;
    *v14 = v51;
    *v15 = v38;
    *v16 = v25;
    *v17 = v47;
    *v18 = v65;
    *v20 = v64;
    let mut v110: u8 = v91 << 2 as u64;
    let mut v111: u8 = v110 & 4u8;
    let mut v112: u8 = v79;
    let mut v113: u8 = v111 | v112;
    let mut v114: u8 = v113 ^ 4u8;
    let mut v115: u64 = v114 as u64;
    let mut v116: u64 = (if v84 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v117: u64 = v78 >> 56 as u64;
    let mut v118: u64 = v117 & (128 as u64);
    let mut v119: u64 = v83 >> 52 as u64;
    let mut v120: u64 = v119 & (2048 as u64);
    let mut v121: u64 = v118 | v116;
    let mut v122: u64 = v121 | v120;
    let mut v123: u64 = v122 | v115;
    *v22 = v123;
    *v23 = 2245 as u64;
    return v93;
}
pub(crate) unsafe fn temari_spc_key_setup_2c5740(ctx: *mut super::prefix_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
    let mut v24: u32 = v23.wrapping_mul(5621u32);
    let mut v25: u32 = v23.wrapping_mul(6419u32);
    let mut v26: u32 = v24.wrapping_add(2998911645u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v8.wrapping_mul(v27);
    let mut v29: u64 = v28 >> 44 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294961144u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = v25.wrapping_add(2816210345u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u32 = v39.wrapping_add(v34);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v41 << 2 as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v4
        .wrapping_add(18446744073709551304 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48.wrapping_add(v33);
    let mut v50: u64 = v46 & (255 as u64);
    let mut v51: u64 = v50 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v49, v51);
    let mut v53: u64 = v0 & (4294967295 as u64);
    let mut v54: u8 = ((v53 == (1227369782 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u64 = v0.wrapping_add(1 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v16 & (4294967295 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = (if v54 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v65: u64 = v16.wrapping_add(v64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = v54 as u64;
    let mut v68: u64 = v16.wrapping_add(v67);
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
    let mut v76: u64 = v75.wrapping_add(v2);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = v2 ^ v75;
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
    *v63 = v48;
    *v62 = v70;
    *v61 = v76;
    *v1 = v2;
    *v60 = v57;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v66;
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
pub(crate) unsafe fn temari_spc_key_setup_2c57c2(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v8
        .wrapping_add(18446744073709550216 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v13.wrapping_sub(v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709540568 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v17.wrapping_sub(v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v8
        .wrapping_add(18446744073709540720 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v8
        .wrapping_add(18446744073709547680 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48.wrapping_sub(v25);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v50);
    let mut v52: u64 = v21.wrapping_sub(v23);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v8
        .wrapping_add(18446744073709540632 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v15.wrapping_sub(v57);
    let mut v59: u64 = v58 & (4294967295 as u64);
    let mut v60: u64 = v8
        .wrapping_add(18446744073709540576 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v19 << 32 as u64;
    let mut v65: u64 = v19.wrapping_add(1 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v68: u64 = (v64 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v67);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = p1
        .wrapping_add(2906050 as u64);
    let mut v74: u64 = v72.wrapping_add(v73);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = (18446744073706645565 as u64)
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
    let mut v88: u64 = p1
        .wrapping_add(2906192 as u64);
    let mut v89: u64 = v74.wrapping_sub(p1);
    *p0 = v72;
    *v0 = v63;
    *v1 = v67;
    *v2 = v74;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v88;
    *v12 = 2859588109 as u64;
    *v14 = 337827116 as u64;
    *v16 = v44;
    *v18 = v66;
    *v20 = v53;
    *v22 = v23;
    *v24 = v25;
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
    *v26 = v119;
    *v27 = 2245 as u64;
    return v89;
}
pub(crate) unsafe fn temari_spc_key_setup_2c5850(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v15 as u32;
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v26.wrapping_add(3770486952u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v13.wrapping_mul(v28);
    let mut v30: u64 = v29 >> 44 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294961144u32);
    let mut v33: u32 = v25.wrapping_mul(6419u32);
    let mut v34: u32 = v32.wrapping_add(v27);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v1.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v37 & (255 as u64);
    let mut v39: u64 = v38 ^ (1507814863 as u64);
    let mut v40: u64 = v37 << 1 as u64;
    let mut v41: u64 = v40 & (506 as u64);
    let mut v42: u64 = v41 ^ (96 as u64);
    let mut v43: u64 = v42.wrapping_add(v39);
    let mut v44: u32 = v33.wrapping_add(482442874u32);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v45
        .wrapping_mul(125400505 as u64);
    let mut v47: u64 = v46 >> 40 as u64;
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48.wrapping_mul(4294958528u32);
    let mut v50: u32 = v43 as u32;
    let mut v51: u32 = v50.wrapping_mul(5621u32);
    let mut v52: u32 = v49.wrapping_add(v44);
    let mut v53: u64 = v52 as u64;
    let mut v54: u32 = v51.wrapping_add(2849418075u32);
    let mut v55: u64 = v54 as u64;
    let mut v56: u64 = v13.wrapping_mul(v55);
    let mut v57: u64 = v56 >> 44 as u64;
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = v58.wrapping_mul(4294961144u32);
    let mut v60: u32 = v59.wrapping_add(v54);
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = v1.wrapping_add(v61);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v53 << 2 as u64;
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
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v84: u32 = v80.wrapping_add(1307565876u32);
    let mut v85: u32 = v84.wrapping_sub(v82);
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v67.wrapping_add(v83);
    prefix_write_sized::<4>(ctx, v87, v86);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v90: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v91: u64 = v64 ^ (50 as u64);
    let mut v92: u64 = v89
        .wrapping_add(4632 as u64);
    let mut v93: u64 = prefix_read_sized::<1>(ctx, v92);
    let mut v94: u64 = v90 ^ v93;
    let mut v95: u64 = v94 ^ (55 as u64);
    let mut v96: u64 = v91 & (2 as u64);
    let mut v97: u8 = ((v96 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v98: u64 = v90 ^ (5 as u64);
    let mut v99: u64 = if v97 as i32 != 0 { v98 } else { v95 };
    let mut v100: u32 = v99 as u32;
    let mut v101: u32 = v100 & 255u32;
    let mut v102: u32 = v101 ^ 49u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 104u32;
    let mut v105: u32 = v102.wrapping_add(1307565876u32);
    let mut v106: u32 = v105.wrapping_sub(v104);
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v109: u64 = v108.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v109, v107);
    let mut v111: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v112: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v113: u64 = v111
        .wrapping_add(4101 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u64 = v112 ^ v114;
    let mut v116: u64 = v115 ^ (55 as u64);
    let mut v117: u64 = v112 ^ (5 as u64);
    let mut v118: u64 = v63 & (4 as u64);
    let mut v119: u8 = ((v118 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v120: u64 = if v119 as i32 != 0 { v117 } else { v116 };
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 & 255u32;
    let mut v123: u32 = v122 ^ 49u32;
    let mut v124: u32 = v123 << 1 as u64;
    let mut v125: u32 = v124 & 104u32;
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v127: u32 = v123.wrapping_add(1307565876u32);
    let mut v128: u32 = v127.wrapping_sub(v125);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v126.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v130, v129);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v133: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v134: u64 = v132
        .wrapping_add(3570 as u64);
    let mut v135: u64 = prefix_read_sized::<1>(ctx, v134);
    let mut v136: u64 = v133 ^ v135;
    let mut v137: u64 = v136 ^ (55 as u64);
    let mut v138: u64 = v133 ^ (5 as u64);
    let mut v139: u8 = v74 & 8u8;
    let mut v140: u8 = ((v139 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v141: u64 = if v140 as i32 != 0 { v138 } else { v137 };
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142 & 255u32;
    let mut v144: u32 = v143 ^ 49u32;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 104u32;
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v148: u32 = v144.wrapping_add(1307565876u32);
    let mut v149: u32 = v148.wrapping_sub(v146);
    let mut v150: u64 = v149 as u64;
    let mut v151: u64 = v147.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v151, v150);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v155: u64 = v153
        .wrapping_add(3039 as u64);
    let mut v156: u64 = prefix_read_sized::<1>(ctx, v155);
    let mut v157: u64 = v154 ^ v156;
    let mut v158: u64 = v157 ^ (55 as u64);
    let mut v159: u64 = v154 ^ (5 as u64);
    let mut v160: u8 = v91 as u8;
    let mut v161: u8 = v160 & 16u8;
    let mut v162: u8 = ((v161 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v163: u64 = if v162 as i32 != 0 { v159 } else { v158 };
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v164 & 255u32;
    let mut v166: u32 = v165 ^ 49u32;
    let mut v167: u32 = v166 << 1 as u64;
    let mut v168: u32 = v167 & 104u32;
    let mut v169: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v170: u32 = v166.wrapping_add(1307565876u32);
    let mut v171: u32 = v170.wrapping_sub(v168);
    let mut v172: u64 = v171 as u64;
    let mut v173: u64 = v169.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v173, v172);
    let mut v175: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v177: u64 = v175
        .wrapping_add(2508 as u64);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v177);
    let mut v179: u64 = v176 ^ v178;
    let mut v180: u64 = v179 ^ (55 as u64);
    let mut v181: u64 = v176 ^ (5 as u64);
    let mut v182: u8 = v160 & 32u8;
    let mut v183: u8 = ((v182 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v184: u64 = if v183 as i32 != 0 { v181 } else { v180 };
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185 & 255u32;
    let mut v187: u32 = v186 ^ 49u32;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 104u32;
    let mut v190: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v191: u32 = v187.wrapping_add(1307565876u32);
    let mut v192: u32 = v191.wrapping_sub(v189);
    let mut v193: u64 = v192 as u64;
    let mut v194: u64 = v190.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v194, v193);
    let mut v196: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v198: u64 = v196
        .wrapping_add(1977 as u64);
    let mut v199: u64 = prefix_read_sized::<1>(ctx, v198);
    let mut v200: u64 = v197 ^ v199;
    let mut v201: u64 = v200 ^ (55 as u64);
    let mut v202: u64 = v197 ^ (5 as u64);
    let mut v203: u64 = v63 | (191 as u64);
    let mut v204: u64 = v63 << 1 as u64;
    let mut v205: u64 = v204 & (128 as u64);
    let mut v206: u64 = v203.wrapping_sub(v205);
    let mut v207: u64 = v206 & (255 as u64);
    let mut v208: u8 = ((v207 == (191 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v209: u64 = if v208 as i32 != 0 { v202 } else { v201 };
    let mut v210: u32 = v209 as u32;
    let mut v211: u32 = v210 & 255u32;
    let mut v212: u32 = v211 ^ 49u32;
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u32 = v213 & 104u32;
    let mut v215: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v216: u32 = v212.wrapping_add(1307565876u32);
    let mut v217: u32 = v216.wrapping_sub(v214);
    let mut v218: u64 = v217 as u64;
    let mut v219: u64 = v215.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v219, v218);
    let mut v221: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v223: u64 = v221
        .wrapping_add(1446 as u64);
    let mut v224: u64 = prefix_read_sized::<1>(ctx, v223);
    let mut v225: u64 = v222 ^ v224;
    let mut v226: u64 = v225 ^ (55 as u64);
    let mut v227: u64 = v222 ^ (5 as u64);
    let mut v228: u8 = (((v74 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v229: u64 = if v228 as i32 != 0 { v226 } else { v227 };
    let mut v230: u32 = v229 as u32;
    let mut v231: u32 = v230 & 255u32;
    let mut v232: u32 = v231 ^ 49u32;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 104u32;
    let mut v235: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v236: u32 = v232.wrapping_add(1307565876u32);
    let mut v237: u32 = v236.wrapping_sub(v234);
    let mut v238: u64 = v237 as u64;
    let mut v239: u64 = v235.wrapping_add(v67);
    prefix_write_sized::<4>(ctx, v239, v238);
    let mut v241: u64 = v15 & (4294967295 as u64);
    let mut v242: u8 = ((v241 == (337827371 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v243: u64 = v15.wrapping_add(1 as u64);
    let mut v244: u64 = v243 & (4294967295 as u64);
    let mut v245: u32 = v18 as u32;
    let mut v246: u64 = v18 & (4294967295 as u64);
    let mut v247: u32 = (if v242 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v248: u64 = v242 as u64;
    let mut v249: u64 = v18.wrapping_add(v248);
    let mut v250: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v251: u64 = v249 << 32 as u64;
    let mut v252: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v253: u64 = (v251 as i64 >> 30 as u64)
        as u64;
    let mut v254: u64 = v253.wrapping_add(v252);
    let mut v255: u64 = prefix_read_sized::<4>(ctx, v254);
    let mut v256: u64 = v255 << 32 as u64;
    let mut v257: u64 = (v256 as i64 >> 32 as u64)
        as u64;
    let mut v258: u64 = v257.wrapping_add(v11);
    let mut v259: u32 = v247.wrapping_add(v245);
    let mut v260: u8 = ((v259 < v247) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v261: u32 = v245 ^ 4294967295u32;
    let mut v262: u32 = v259 & v261;
    let mut v263: u8 = ((v259 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v264: u8 = v259 as u8;
    let mut v265: u8 = (v264 as u64 >> 4 as u64)
        as u8;
    let mut v266: u8 = v265 ^ v264;
    let mut v267: u8 = (v266 as u64 >> 2 as u64)
        as u8;
    let mut v268: u8 = v267 ^ v266;
    let mut v269: u8 = (v268 as u64 >> 1 as u64)
        as u8;
    let mut v270: u8 = v269 ^ v268;
    let mut v271: u64 = v259 as u64;
    *p0 = v258;
    *v0 = v250;
    *v2 = v252;
    *v3 = v246;
    *v4 = v235;
    *v5 = v53;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v244;
    *v16 = v64;
    *v17 = v271;
    *v19 = v20;
    *v21 = v91;
    *v22 = v66;
    let mut v288: u8 = v270 << 2 as u64;
    let mut v289: u8 = v288 & 4u8;
    let mut v290: u8 = v260;
    let mut v291: u8 = v289 | v290;
    let mut v292: u8 = v291 ^ 4u8;
    let mut v293: u64 = v292 as u64;
    let mut v294: u64 = (if v263 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v295: u32 = (v259 as u64 >> 24 as u64)
        as u32;
    let mut v296: u32 = v295 & 128u32;
    let mut v297: u64 = v296 as u64;
    let mut v298: u32 = (v262 as u64 >> 20 as u64)
        as u32;
    let mut v299: u32 = v298 & 2048u32;
    let mut v300: u64 = v299 as u64;
    let mut v301: u64 = v294 | v297;
    let mut v302: u64 = v301 | v300;
    let mut v303: u64 = v302 | v293;
    *v23 = v303;
    *v24 = 2245 as u64;
    let mut v306: u64 = v258.wrapping_sub(p1);
    return v306;
}
pub(crate) unsafe fn temari_spc_key_setup_2c5b57(ctx: *mut super::prefix_context, 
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
    let mut v15: u64 = *v14;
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
    let mut v21: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v22
        .wrapping_add(5485 as u64);
    let mut v24: u64 = prefix_read_sized::<1>(ctx, v23);
    let mut v25: u64 = v15.wrapping_add(9 as u64);
    let mut v26: u64 = v25 & (4294967295 as u64);
    let mut v27: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28
        .wrapping_add(6084 as u64);
    let mut v30: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v30 & (255 as u64);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v28.wrapping_add(99 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 & (255 as u64);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v1.wrapping_add(797 as u64);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u32 = v40 as u32;
    let mut v42: u32 = v41 & 255u32;
    let mut v43: u64 = v1.wrapping_add(448 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v44 & (255 as u64);
    let mut v46: u64 = v1
        .wrapping_add(5242 as u64);
    let mut v47: u64 = prefix_read_sized::<1>(ctx, v46);
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48 & 255u32;
    let mut v50: u64 = v22
        .wrapping_add(4711 as u64);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v51 & (255 as u64);
    let mut v53: u64 = v1.wrapping_add(228 as u64);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55 & 255u32;
    let mut v57: u64 = v1.wrapping_add(281 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v59 & 255u32;
    let mut v61: u64 = v28
        .wrapping_add(4643 as u64);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u32 = v62 as u32;
    let mut v64: u32 = v63 & 255u32;
    let mut v65: u32 = v64 ^ 50u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v66 & 390u32;
    let mut v68: u32 = v65.wrapping_sub(v67);
    let mut v69: u32 = v68 << 16 as u64;
    let mut v70: u32 = v60 ^ 50u32;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 220u32;
    let mut v73: u32 = v70.wrapping_sub(v72);
    let mut v74: u32 = v73 << 8 as u64;
    let mut v75: u32 = v69.wrapping_add(2965569536u32);
    let mut v76: u32 = v75 ^ 2965569536u32;
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u32 = v77 & 775421952u32;
    let mut v79: u32 = v76.wrapping_add(387760620u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v74.wrapping_add(2730782208u32);
    let mut v82: u32 = v81 ^ 2730782208u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v83 & 1415925760u32;
    let mut v85: u32 = v82.wrapping_add(1781704834u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u64 = v1
        .wrapping_add(5265 as u64);
    let mut v88: u64 = prefix_read_sized::<1>(ctx, v87);
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v89 & 255u32;
    let mut v91: u32 = v80 ^ 387760620u32;
    let mut v92: u32 = v86 ^ 1781704834u32;
    let mut v93: u32 = v91 | v92;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 2921326864u32;
    let mut v96: u32 = v93.wrapping_add(1460663432u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = v90 ^ 50u32;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 174u32;
    let mut v101: u32 = v98.wrapping_add(316698199u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u64 = v1
        .wrapping_add(5151 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u64 = v104 & (255 as u64);
    let mut v106: u32 = v97 ^ 1460663432u32;
    let mut v107: u32 = v102 ^ 316698199u32;
    let mut v108: u32 = v106 | v107;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 12762482u32;
    let mut v111: u32 = v108.wrapping_sub(v110);
    let mut v112: u32 = v111 << 8 as u64;
    let mut v113: u8 = v24 as u8;
    let mut v114: u8 = (if 4 as u64
        & 7 as u64 == 0 as u64
    {
        v113 as u64
    } else {
        (v113 as u64)
            << (4 as u64 & 7 as u64)
            | v113 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        4 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v115: u8 = v114 ^ 35u8;
    let mut v116: u32 = v112.wrapping_add(1633597696u32);
    let mut v117: u32 = v116 ^ 1633597696u32;
    let mut v118: u32 = v117 << 1 as u64;
    let mut v119: u32 = v118 & 2241048064u32;
    let mut v120: u32 = v117.wrapping_add(1120524187u32);
    let mut v121: u32 = v120.wrapping_sub(v119);
    let mut v122: u8 = (if 4 as u64
        & 7 as u64 == 0 as u64
    {
        v115 as u64
    } else {
        (v115 as u64)
            << (4 as u64 & 7 as u64)
            | v115 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        4 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v123: u32 = v122 as u32;
    let mut v124: u32 = v123 << 1 as u64;
    let mut v125: u32 = v124 & 372u32;
    let mut v126: u32 = v123.wrapping_sub(v125);
    let mut v127: u64 = v105 ^ (50 as u64);
    let mut v128: u64 = v105 << 1 as u64;
    let mut v129: u64 = v128 & (410 as u64);
    let mut v130: u64 = v127.wrapping_sub(v129);
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = v131.wrapping_add(1683500749u32);
    let mut v133: u64 = v1
        .wrapping_add(3945 as u64);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = v135 & 255u32;
    let mut v137: u32 = v126 << 8 as u64;
    let mut v138: u32 = v121 ^ 1120524187u32;
    let mut v139: u32 = v132 ^ 1683500749u32;
    let mut v140: u32 = v138 | v139;
    let mut v141: u32 = v136 ^ 50u32;
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 = v142 & 212u32;
    let mut v144: u32 = v141.wrapping_sub(v143);
    let mut v145: u32 = v144 << 16 as u64;
    let mut v146: u32 = v145.wrapping_add(3328835584u32);
    let mut v147: u32 = v146 ^ 3328835584u32;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 1875771392u32;
    let mut v150: u32 = v147.wrapping_add(2011631367u32);
    let mut v151: u32 = v150.wrapping_sub(v149);
    let mut v152: u32 = v137.wrapping_add(192002560u32);
    let mut v153: u32 = v152 ^ 192002560u32;
    let mut v154: u32 = v153 << 1 as u64;
    let mut v155: u32 = v154 & 163991552u32;
    let mut v156: u32 = v153.wrapping_add(1155737808u32);
    let mut v157: u32 = v156.wrapping_sub(v155);
    let mut v158: u64 = v1
        .wrapping_add(395 as u64);
    let mut v159: u64 = prefix_read_sized::<1>(ctx, v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160 & 255u32;
    let mut v162: u32 = v151 ^ 2011631367u32;
    let mut v163: u32 = v157 ^ 1155737808u32;
    let mut v164: u32 = v162 | v163;
    let mut v165: u32 = v164 << 1 as u64;
    let mut v166: u32 = v165 & 822821282u32;
    let mut v167: u32 = v164.wrapping_add(1485152465u32);
    let mut v168: u32 = v167.wrapping_sub(v166);
    let mut v169: u32 = v161 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 246u32;
    let mut v172: u32 = v169.wrapping_add(705197435u32);
    let mut v173: u32 = v172.wrapping_sub(v171);
    let mut v174: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    prefix_write_sized::<8>(ctx, v174, v1);
    let mut v176: u64 = v1
        .wrapping_add(2921 as u64);
    let mut v177: u64 = prefix_read_sized::<1>(ctx, v176);
    let mut v178: u32 = v177 as u32;
    let mut v179: u32 = v178 & 255u32;
    let mut v180: u32 = v168 ^ 1485152465u32;
    let mut v181: u32 = v173 ^ 705197435u32;
    let mut v182: u32 = v180 | v181;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 5446382u32;
    let mut v185: u32 = v182.wrapping_sub(v184);
    let mut v186: u32 = v179 ^ 50u32;
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187 & 226u32;
    let mut v189: u32 = v186.wrapping_sub(v188);
    let mut v190: u32 = v189 << 8 as u64;
    let mut v191: u32 = v56 ^ 50u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 478u32;
    let mut v194: u32 = v191.wrapping_sub(v193);
    let mut v195: u32 = v194 << 16 as u64;
    let mut v196: u64 = v52 ^ (50 as u64);
    let mut v197: u64 = v196 << 1 as u64;
    let mut v198: u64 = v197 & (420 as u64);
    let mut v199: u64 = v196.wrapping_sub(v198);
    let mut v200: u32 = v199 as u32;
    let mut v201: u32 = v200.wrapping_add(374837202u32);
    let mut v202: u32 = v195.wrapping_add(955187200u32);
    let mut v203: u32 = v202 ^ 955187200u32;
    let mut v204: u32 = v203 << 1 as u64;
    let mut v205: u32 = v204 & 1549008896u32;
    let mut v206: u32 = v203.wrapping_add(774515556u32);
    let mut v207: u32 = v206.wrapping_sub(v205);
    let mut v208: u32 = v190.wrapping_add(3837489408u32);
    let mut v209: u32 = v208 ^ 3837489408u32;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v210 & 634795520u32;
    let mut v212: u32 = v209.wrapping_add(1391139605u32);
    let mut v213: u32 = v212.wrapping_sub(v211);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v215: u64 = v214
        .wrapping_add(1692 as u64);
    let mut v216: u64 = prefix_read_sized::<1>(ctx, v215);
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = v217 & 255u32;
    let mut v219: u32 = v207 ^ 774515556u32;
    let mut v220: u32 = v213 ^ 1391139605u32;
    let mut v221: u32 = v220 | v219;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 1751326396u32;
    let mut v224: u32 = v221.wrapping_add(1949405022u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u32 = v218 ^ 50u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 348u32;
    let mut v229: u32 = 0u32.wrapping_sub(v228);
    let mut v230: u64 = v229 as u64;
    let mut v231: u32 = v226.wrapping_add(1209720750u32);
    let mut v232: u32 = v231.wrapping_sub(v228);
    let mut v233: u32 = v140 << 1 as u64;
    let mut v234: u64 = v233 as u64;
    let mut v235: u32 = v140.wrapping_add(1201935992u32);
    let mut v236: u64 = v235 as u64;
    let mut v237: u32 = v185 << 8 as u64;
    let mut v238: u32 = v225 ^ 1949405022u32;
    let mut v239: u32 = v232 ^ 1209720750u32;
    let mut v240: u32 = v238 | v239;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 3694410u32;
    let mut v243: u32 = v240.wrapping_sub(v242);
    let mut v244: u32 = v243 << 8 as u64;
    let mut v245: u32 = v49 ^ 50u32;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 210u32;
    let mut v248: u32 = v245.wrapping_sub(v247);
    let mut v249: u32 = v248 << 8 as u64;
    let mut v250: u32 = v244.wrapping_add(472884480u32);
    let mut v251: u32 = v250 ^ 472884480u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 3328521216u32;
    let mut v254: u32 = v251.wrapping_add(1664260779u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u64 = v45 ^ (50 as u64);
    let mut v257: u64 = v256 << 1 as u64;
    let mut v258: u64 = v257 & (482 as u64);
    let mut v259: u64 = v256.wrapping_sub(v258);
    let mut v260: u32 = v259 as u32;
    let mut v261: u32 = v260.wrapping_add(533557233u32);
    let mut v262: u32 = v237.wrapping_add(2844620544u32);
    let mut v263: u32 = v262 ^ 2844620544u32;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u32 = v264 & 4084171776u32;
    let mut v266: u32 = v263.wrapping_add(2042086099u32);
    let mut v267: u32 = v266.wrapping_sub(v265);
    let mut v268: u32 = v42 ^ 50u32;
    let mut v269: u32 = v268 << 1 as u64;
    let mut v270: u32 = v269 & 356u32;
    let mut v271: u32 = v268.wrapping_sub(v270);
    let mut v272: u32 = v271 << 16 as u64;
    let mut v273: u32 = v255 ^ 1664260779u32;
    let mut v274: u32 = v201 ^ 374837202u32;
    let mut v275: u32 = v273 | v274;
    let mut v276: u64 = v275 as u64;
    let mut v277: u64 = v7
        .wrapping_add(18446744073709547208 as u64);
    prefix_write_sized::<8>(ctx, v277, v276);
    let mut v279: u32 = v275 << 1 as u64;
    let mut v280: u64 = v279 as u64;
    let mut v281: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<4>(ctx, v281, v280);
    let mut v283: u32 = v272.wrapping_add(112328704u32);
    let mut v284: u32 = v283 ^ 112328704u32;
    let mut v285: u32 = v284 << 1 as u64;
    let mut v286: u32 = v285 & 383385600u32;
    let mut v287: u32 = v284.wrapping_add(191711443u32);
    let mut v288: u32 = v287.wrapping_sub(v286);
    let mut v289: u32 = v249.wrapping_add(711616768u32);
    let mut v290: u32 = v289 ^ 711616768u32;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 87179264u32;
    let mut v293: u32 = v290.wrapping_add(1117331565u32);
    let mut v294: u32 = v293.wrapping_sub(v292);
    let mut v295: u32 = v288 ^ 191711443u32;
    let mut v296: u32 = v294 ^ 1117331565u32;
    let mut v297: u32 = v296 | v295;
    let mut v298: u32 = v297 << 1 as u64;
    let mut v299: u32 = v298 & 161767548u32;
    let mut v300: u32 = v297.wrapping_add(80883774u32);
    let mut v301: u32 = v300.wrapping_sub(v299);
    let mut v302: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v303: u32 = v302 as u32;
    let mut v304: u32 = v303 ^ 50u32;
    let mut v305: u32 = v304 << 1 as u64;
    let mut v306: u32 = v305 & 4294967258u32;
    let mut v307: u32 = v304.wrapping_add(870228717u32);
    let mut v308: u32 = v307.wrapping_sub(v306);
    let mut v309: u32 = v301 ^ 80883774u32;
    let mut v310: u32 = v308 ^ 870228717u32;
    let mut v311: u32 = v310 | v309;
    let mut v312: u32 = v311 << 1 as u64;
    let mut v313: u32 = v312 & 1858332u32;
    let mut v314: u32 = v311.wrapping_sub(v313);
    let mut v315: u32 = v314 << 8 as u64;
    let mut v316: u32 = v315.wrapping_add(2385350144u32);
    let mut v317: u32 = v316 ^ 2385350144u32;
    let mut v318: u32 = v317 << 1 as u64;
    let mut v319: u32 = v318 & 4166331392u32;
    let mut v320: u32 = v317.wrapping_add(2083165710u32);
    let mut v321: u32 = v320.wrapping_sub(v319);
    let mut v322: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v323: u32 = v322 as u32;
    let mut v324: u32 = v323 ^ 50u32;
    let mut v325: u32 = v324 << 1 as u64;
    let mut v326: u32 = v325 & 376u32;
    let mut v327: u32 = v324.wrapping_add(209482428u32);
    let mut v328: u32 = v327.wrapping_sub(v326);
    let mut v329: u32 = v321 ^ 2083165710u32;
    let mut v330: u32 = v328 ^ 209482428u32;
    let mut v331: u32 = v329 | v330;
    let mut v332: u64 = v331 as u64;
    let mut v333: u32 = v331 << 1 as u64;
    let mut v334: u64 = v333 as u64;
    let mut v335: u32 = v267 ^ 2042086099u32;
    let mut v336: u32 = v261 ^ 533557233u32;
    let mut v337: u32 = v335 | v336;
    let mut v338: u64 = v337 as u64;
    let mut v339: u32 = v337 << 1 as u64;
    let mut v340: u64 = v339 as u64;
    let mut v341: u64 = v7
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<4>(ctx, v341, v340);
    let mut v343: u64 = v15 << 32 as u64;
    let mut v344: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v345: u64 = (v343 as i64 >> 30 as u64)
        as u64;
    let mut v346: u64 = v345.wrapping_add(v344);
    let mut v347: u64 = prefix_read_sized::<4>(ctx, v346);
    let mut v348: u64 = v347 << 32 as u64;
    let mut v349: u64 = (v348 as i64 >> 32 as u64)
        as u64;
    let mut v350: u64 = p1
        .wrapping_add(2906967 as u64);
    let mut v351: u64 = v349.wrapping_add(v350);
    let mut v352: u8 = ((v351 < v350) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v353: u64 = (18446744073706644648 as u64)
        .wrapping_sub(p1);
    let mut v354: u64 = v353 ^ v349;
    let mut v355: u64 = v351 ^ v350;
    let mut v356: u64 = v355 & v354;
    let mut v357: u8 = ((v351 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v358: u8 = v351 as u8;
    let mut v359: u8 = (v358 as u64 >> 4 as u64)
        as u8;
    let mut v360: u8 = v359 ^ v358;
    let mut v361: u8 = (v360 as u64 >> 2 as u64)
        as u8;
    let mut v362: u8 = v361 ^ v360;
    let mut v363: u8 = (v362 as u64 >> 1 as u64)
        as u8;
    let mut v364: u8 = v363 ^ v362;
    let mut v365: u64 = p1
        .wrapping_add(2908224 as u64);
    let mut v366: u64 = v351.wrapping_sub(p1);
    *p0 = v332;
    *v0 = v351;
    *v2 = v349;
    *v3 = v344;
    *v4 = v230;
    *v5 = 2009814785 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = 2859588109 as u64;
    *v11 = v365;
    *v12 = v26;
    *v13 = v234;
    *v14 = v15;
    *v16 = v236;
    *v17 = v338;
    *v18 = v334;
    let mut v383: u8 = v364 << 2 as u64;
    let mut v384: u8 = v383 & 4u8;
    let mut v385: u8 = v352;
    let mut v386: u8 = v384 | v385;
    let mut v387: u8 = v386 ^ 4u8;
    let mut v388: u64 = v387 as u64;
    let mut v389: u64 = (if v357 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v390: u64 = v351 >> 56 as u64;
    let mut v391: u64 = v390 & (128 as u64);
    let mut v392: u64 = v356 >> 52 as u64;
    let mut v393: u64 = v392 & (2048 as u64);
    let mut v394: u64 = v391 | v389;
    let mut v395: u64 = v394 | v393;
    let mut v396: u64 = v395 | v388;
    *v19 = v396;
    *v20 = 2245 as u64;
    return v366;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6040(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v6 as u32;
    let mut v30: u32 = v29.wrapping_mul(6419u32);
    let mut v31: u32 = v30.wrapping_add(1116868267u32);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v32
        .wrapping_mul(125400505 as u64);
    let mut v34: u64 = v33 >> 40 as u64;
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35.wrapping_mul(4294958528u32);
    let mut v37: u32 = v36.wrapping_add(v31);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v38 << 2 as u64;
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u32 = v29.wrapping_mul(5621u32);
    let mut v45: u64 = v6.wrapping_add(1 as u64);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u32 = v44.wrapping_add(2901628551u32);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v12.wrapping_mul(v48);
    let mut v50: u64 = v49 >> 44 as u64;
    let mut v51: u32 = v50 as u32;
    let mut v52: u32 = v51.wrapping_mul(4294961144u32);
    let mut v53: u32 = v52.wrapping_add(v47);
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56.wrapping_add(v54);
    let mut v58: u64 = v43 & (255 as u64);
    let mut v59: u64 = v58 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v57, v59);
    let mut v61: u64 = v6 & (4294967040 as u64);
    let mut v62: u8 = ((v61 == (2009814784 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v63: u64 = (if v62 as i32 != 0 {
        0 as u64
    } else {
        4294967294 as u64
    }) as u64;
    let mut v64: u64 = v62 as u64;
    let mut v65: u64 = v16.wrapping_add(v64);
    let mut v66: u64 = v16.wrapping_add(v63);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v65 << 32 as u64;
    let mut v69: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v70: u64 = (v68 as i64 >> 30 as u64)
        as u64;
    let mut v71: u64 = v70.wrapping_add(v69);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 << 32 as u64;
    let mut v74: u64 = (v73 as i64 >> 32 as u64)
        as u64;
    let mut v75: u64 = v74.wrapping_add(v14);
    let mut v76: u8 = ((v75 < v74) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v77: u64 = v14 ^ v74;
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
    *p0 = v0;
    *v1 = v46;
    *v2 = v75;
    *v3 = v69;
    *v4 = v56;
    *v5 = v46;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v67;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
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
    *v27 = v118;
    *v28 = 2245 as u64;
    let mut v121: u64 = v75.wrapping_sub(p1);
    return v121;
}
pub(crate) unsafe fn temari_spc_key_setup_2c60ce(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v20 & (2403871984 as u64);
    let mut v31: u64 = v23.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709534456 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709547208 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(746991009 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v38);
    let mut v40: u64 = v0
        .wrapping_add(1541149446 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709540616 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v25
        .wrapping_add(1393176134 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709540712 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709551376 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v49 & (1493982018 as u64);
    prefix_write_sized::<4>(ctx, v48, v50);
    let mut v52: u64 = v27 & (3082298892 as u64);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<4>(ctx, v53, v52);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709551368 as u64);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v56 & (2786352268 as u64);
    prefix_write_sized::<4>(ctx, v55, v57);
    let mut v59: u64 = v18 << 32 as u64;
    let mut v60: u64 = v18
        .wrapping_add(4294967294 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    let mut v62: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v63: u64 = (v59 as i64 >> 30 as u64)
        as u64;
    let mut v64: u64 = v63.wrapping_add(v62);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v65 << 32 as u64;
    let mut v67: u64 = (v66 as i64 >> 32 as u64)
        as u64;
    let mut v68: u64 = p1
        .wrapping_add(2908366 as u64);
    let mut v69: u64 = v67.wrapping_add(v68);
    let mut v70: u8 = ((v69 < v68) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v71: u64 = (18446744073706643249 as u64)
        .wrapping_sub(p1);
    let mut v72: u64 = v71 ^ v67;
    let mut v73: u64 = v69 ^ v68;
    let mut v74: u64 = v73 & v72;
    let mut v75: u8 = ((v69 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v76: u8 = v69 as u8;
    let mut v77: u8 = (v76 as u64 >> 4 as u64) as u8;
    let mut v78: u8 = v77 ^ v76;
    let mut v79: u8 = (v78 as u64 >> 2 as u64) as u8;
    let mut v80: u8 = v79 ^ v78;
    let mut v81: u8 = (v80 as u64 >> 1 as u64) as u8;
    let mut v82: u8 = v81 ^ v80;
    let mut v83: u64 = v69.wrapping_sub(p1);
    *p0 = v62;
    *v1 = v2;
    *v3 = v67;
    *v4 = v69;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v61;
    *v19 = v30;
    *v21 = 2859588109 as u64;
    *v22 = v32;
    *v24 = v45;
    *v26 = 56266568 as u64;
    let mut v100: u8 = v82 << 2 as u64;
    let mut v101: u8 = v100 & 4u8;
    let mut v102: u8 = v70;
    let mut v103: u8 = v101 | v102;
    let mut v104: u8 = v103 ^ 4u8;
    let mut v105: u64 = v104 as u64;
    let mut v106: u64 = (if v75 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v107: u64 = v69 >> 56 as u64;
    let mut v108: u64 = v107 & (128 as u64);
    let mut v109: u64 = v74 >> 52 as u64;
    let mut v110: u64 = v109 & (2048 as u64);
    let mut v111: u64 = v108 | v106;
    let mut v112: u64 = v111 | v110;
    let mut v113: u64 = v112 | v105;
    *v28 = v113;
    *v29 = 2245 as u64;
    return v83;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6160(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(1446 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2908528 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6170(ctx: *mut super::prefix_context, 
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
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: u32 = v3 as u32;
    let mut v27: u32 = v26 & 255u32;
    let mut v28: u32 = v27 ^ 51u32;
    let mut v29: u32 = v28 << 1 as u64;
    let mut v30: u32 = v29 & 104u32;
    let mut v31: u32 = v28.wrapping_add(1307565876u32);
    let mut v32: u32 = v31.wrapping_sub(v30);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v5 << 2 as u64;
    let mut v35: u64 = v7.wrapping_add(v34);
    prefix_write_sized::<4>(ctx, v35, v33);
    let mut v37: u64 = v25 & (4294967295 as u64);
    let mut v38: u8 = ((v37 == (56266823 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u64 = v25.wrapping_add(1 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v42: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v43: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v44: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v45: u32 = v17 as u32;
    let mut v46: u32 = v38 as u32;
    let mut v47: u32 = v45.wrapping_sub(v46);
    let mut v48: u64 = v47 as u64;
    let mut v49: u32 = v46.wrapping_add(v45);
    let mut v50: u64 = v49 as i32 as u64;
    let mut v51: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v52: u64 = v50 << 2 as u64;
    let mut v53: u64 = v51.wrapping_add(v52);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v54 << 32 as u64;
    let mut v56: u64 = (v55 as i64 >> 32 as u64)
        as u64;
    let mut v57: u64 = p1
        .wrapping_add(2908609 as u64);
    let mut v58: u64 = v56.wrapping_add(v57);
    let mut v59: u8 = ((v58 < v56) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v60: u64 = (18446744073706643006 as u64)
        .wrapping_sub(p1);
    let mut v61: u64 = v60 ^ v56;
    let mut v62: u64 = v58 ^ v56;
    let mut v63: u64 = v62 & v61;
    let mut v64: u8 = ((v58 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v65: u8 = v58 as u8;
    let mut v66: u8 = (v65 as u64 >> 4 as u64) as u8;
    let mut v67: u8 = v66 ^ v65;
    let mut v68: u8 = (v67 as u64 >> 2 as u64) as u8;
    let mut v69: u8 = v68 ^ v67;
    let mut v70: u8 = (v69 as u64 >> 1 as u64) as u8;
    let mut v71: u8 = v70 ^ v69;
    *p0 = v58;
    *v0 = v1;
    *v44 = v57;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v48;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v43 = v48;
    *v24 = v40;
    let mut v88: u8 = v71 << 2 as u64;
    let mut v89: u8 = v88 & 4u8;
    let mut v90: u8 = v59;
    let mut v91: u8 = v89 | v90;
    let mut v92: u8 = v91 ^ 4u8;
    let mut v93: u64 = v92 as u64;
    let mut v94: u64 = (if v64 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v95: u64 = v58 >> 56 as u64;
    let mut v96: u64 = v95 & (128 as u64);
    let mut v97: u64 = v63 >> 52 as u64;
    let mut v98: u64 = v97 & (2048 as u64);
    let mut v99: u64 = v96 | v94;
    let mut v100: u64 = v99 | v98;
    let mut v101: u64 = v100 | v93;
    *v42 = v101;
    *v41 = 2245 as u64;
    let mut v104: u64 = v58.wrapping_sub(p1);
    return v104;
}
pub(crate) unsafe fn temari_spc_key_setup_2c61c1(ctx: *mut super::prefix_context, 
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
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u32 = v9 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(1579395036u32);
    let mut v13: u64 = v12 as u64;
    let mut v14: u64 = v7.wrapping_mul(v13);
    let mut v15: u64 = v14 >> 44 as u64;
    let mut v16: u32 = v15 as u32;
    let mut v17: u32 = v16.wrapping_mul(4294961144u32);
    let mut v18: u32 = v17.wrapping_add(v12);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v21: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v22: u64 = v21.wrapping_add(v19);
    let mut v23: u64 = prefix_read_sized::<1>(ctx, v22);
    let mut v24: u64 = v23 & (255 as u64);
    let mut v25: u64 = v21
        .wrapping_add(5978 as u64);
    let mut v26: u64 = prefix_read_sized::<1>(ctx, v25);
    let mut v27: u64 = v26 & (255 as u64);
    let mut v28: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<8>(ctx, v28, v27);
    let mut v30: u64 = v21
        .wrapping_add(5887 as u64);
    let mut v31: u64 = prefix_read_sized::<1>(ctx, v30);
    let mut v32: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(3194 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 & (255 as u64);
    let mut v37: u64 = v1
        .wrapping_add(18446744073709551384 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(2572 as u64);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v21
        .wrapping_add(759 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v21
        .wrapping_add(774 as u64);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v21
        .wrapping_add(5136 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v21
        .wrapping_add(5849 as u64);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u64 = v53 & (255 as u64);
    let mut v55: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(2701 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = v60 & (255 as u64);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v24 ^ (1341781449 as u64);
    let mut v65: u64 = v23 << 1 as u64;
    let mut v66: u64 = v65 & (502 as u64);
    let mut v67: u64 = v66 ^ (100 as u64);
    let mut v68: u64 = v67.wrapping_add(v64);
    let mut v69: u32 = v10.wrapping_mul(6419u32);
    let mut v70: u32 = v69.wrapping_add(3933336166u32);
    let mut v71: u64 = v70 as u64;
    let mut v72: u64 = v71
        .wrapping_mul(125400505 as u64);
    let mut v73: u64 = v72 >> 40 as u64;
    let mut v74: u32 = v73 as u32;
    let mut v75: u32 = v74.wrapping_mul(4294958528u32);
    let mut v76: u32 = v75.wrapping_add(v70);
    let mut v77: u64 = v76 as u64;
    let mut v78: u32 = v68 as u32;
    let mut v79: u32 = v78.wrapping_mul(5621u32);
    let mut v80: u32 = v79.wrapping_add(4132844352u32);
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = v7.wrapping_mul(v81);
    let mut v83: u64 = v82 >> 44 as u64;
    let mut v84: u32 = v83 as u32;
    let mut v85: u32 = v84.wrapping_mul(4294961144u32);
    let mut v86: u32 = v85.wrapping_add(v80);
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = v21
        .wrapping_add(1563 as u64);
    let mut v89: u64 = prefix_read_sized::<1>(ctx, v88);
    let mut v90: u64 = v89 & (255 as u64);
    let mut v91: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<8>(ctx, v91, v90);
    let mut v93: u64 = v21.wrapping_add(v87);
    let mut v94: u64 = prefix_read_sized::<1>(ctx, v93);
    let mut v95: u64 = v58
        .wrapping_add(4514 as u64);
    let mut v96: u64 = prefix_read_sized::<1>(ctx, v95);
    let mut v97: u64 = v96 & (255 as u64);
    let mut v98: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v98, v97);
    let mut v100: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    prefix_write_sized::<8>(ctx, v100, v21);
    let mut v102: u64 = v21
        .wrapping_add(2830 as u64);
    let mut v103: u64 = prefix_read_sized::<1>(ctx, v102);
    let mut v104: u64 = v103 & (255 as u64);
    let mut v105: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v105, v104);
    let mut v107: u64 = v21
        .wrapping_add(1381 as u64);
    let mut v108: u64 = prefix_read_sized::<1>(ctx, v107);
    let mut v109: u64 = v108 & (255 as u64);
    let mut v110: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v110, v109);
    let mut v112: u64 = v21
        .wrapping_add(1548 as u64);
    let mut v113: u64 = prefix_read_sized::<1>(ctx, v112);
    let mut v114: u64 = v113 & (255 as u64);
    let mut v115: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<8>(ctx, v115, v114);
    let mut v117: u64 = v21
        .wrapping_add(4180 as u64);
    let mut v118: u64 = prefix_read_sized::<1>(ctx, v117);
    let mut v119: u64 = v118 & (255 as u64);
    let mut v120: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v120, v119);
    let mut v122: u64 = v21
        .wrapping_add(3687 as u64);
    let mut v123: u64 = prefix_read_sized::<1>(ctx, v122);
    let mut v124: u64 = v123 & (255 as u64);
    let mut v125: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v125, v124);
    let mut v127: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v128: u64 = prefix_read_sized::<8>(ctx, v127);
    let mut v129: u64 = v77 << 2 as u64;
    let mut v130: u64 = v128.wrapping_add(v129);
    prefix_write_sized::<4>(ctx, v130, 1307565876 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v127);
    let mut v133: u64 = v132.wrapping_add(v129);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u8 = v94 as u8;
    let mut v136: u8 = v135 & 1u8;
    let mut v137: u64 = v134 & (255 as u64);
    let mut v138: u64 = v94 & (255 as u64);
    let mut v139: u64 = v138 ^ (50 as u64);
    let mut v140: u64 = v46 & (255 as u64);
    let mut v141: u64 = v44 & (255 as u64);
    let mut v142: u64 = v42 & (255 as u64);
    let mut v143: u64 = v31 & (255 as u64);
    let mut v144: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v145: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v146: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v147: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v148: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v149: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v150: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v151: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v152: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v153: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v154: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v155: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v124;
    *v155 = v139;
    *v154 = v87;
    *v153 = v137;
    *v152 = v77;
    *v151 = v132;
    *v0 = v1;
    *v2 = v3;
    *v150 = v141;
    *v149 = v142;
    *v4 = v5;
    *v148 = v143;
    *v6 = v7;
    *v147 = v140;
    *v146 = v138;
    *v8 = v9;
    let mut v172: u8 = v136.wrapping_mul(68u8);
    let mut v173: u8 = v172 ^ 68u8;
    let mut v174: u64 = v173 as u64;
    *v145 = v174;
    *v144 = 2245 as u64;
    let mut v177: u8 = ((v136 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v178: u64 = (if v177 as i32 != 0 {
        2909008 as u64
    } else {
        2908985 as u64
    }) as u64;
    return v178;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6339(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909011 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6350(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909011 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6353(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v5 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 51u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v7 << 2 as u64;
    let mut v39: u64 = v9.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v1 & (2 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v37;
    *v0 = v1;
    *v2 = v3;
    *v4 = v47;
    *v6 = v7;
    *v8 = v42;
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
    let mut v66: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v66;
    *v48 = 2245 as u64;
    let mut v69: u64 = (if v46 as i32 != 0 {
        2909088 as u64
    } else {
        2909058 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6382(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909091 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c63a0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909091 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c63a3(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v5 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 51u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v7 << 2 as u64;
    let mut v39: u64 = v9.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v27 & (4 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v37;
    *v0 = v1;
    *v2 = v3;
    *v4 = v47;
    *v6 = v7;
    *v8 = v42;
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
    let mut v66: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v66;
    *v48 = 2245 as u64;
    let mut v69: u64 = (if v46 as i32 != 0 {
        2909168 as u64
    } else {
        2909139 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2c63d3(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909171 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c63f0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909171 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c63f3(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 51u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v5 << 2 as u64;
    let mut v37: u64 = v7.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v25 & (4294967048 as u64);
    let mut v44: u8 = v43 as u8;
    let mut v45: u64 = v43 << 1 as u64;
    let mut v46: u8 = v45 as u8;
    let mut v47: u8 = v44.wrapping_sub(v46);
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = ((v44 as i32 == v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = (((v44 as i32) < v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v45 & (4294966800 as u64);
    let mut v57: u64 = v42 & (255 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v43;
    *v0 = v1;
    *v60 = v56;
    *v2 = v57;
    *v4 = v5;
    *v6 = v40;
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
    let mut v77: u8 = v53 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v55;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u8 = v47 & 128u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v83 | v85;
    let mut v87: u64 = v86 | v82;
    *v59 = v87;
    *v58 = 2245 as u64;
    let mut v90: u64 = (if v54 as i32 != 0 {
        2909248 as u64
    } else {
        2909225 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6429(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(3570 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909251 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6440(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909251 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6443(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 51u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v5 << 2 as u64;
    let mut v37: u64 = v7.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v1 & (4294967056 as u64);
    let mut v44: u8 = v43 as u8;
    let mut v45: u64 = v43 << 1 as u64;
    let mut v46: u8 = v45 as u8;
    let mut v47: u8 = v44.wrapping_sub(v46);
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 | v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = ((v44 as i32 == v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = (((v44 as i32) < v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v45 & (4294966816 as u64);
    let mut v57: u64 = v42 & (255 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v43;
    *v0 = v1;
    *v60 = v56;
    *v2 = v57;
    *v4 = v5;
    *v6 = v40;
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
    let mut v77: u8 = v53 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v55;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u8 = v47 & 128u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v83 | v85;
    let mut v87: u64 = v86 | v82;
    *v59 = v87;
    *v58 = 2245 as u64;
    let mut v90: u64 = (if v54 as i32 != 0 {
        2909328 as u64
    } else {
        2909304 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6478(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(3039 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909331 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6490(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909331 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6493(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 51u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = 0u32.wrapping_sub(v32);
    let mut v34: u32 = v30.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v5 << 2 as u64;
    let mut v38: u64 = v7.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v1 & (32 as u64);
    let mut v45: u8 = ((v44 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u64 = v43 & (255 as u64);
    let mut v47: u64 = v33 as u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v36;
    *v0 = v1;
    *v50 = v47;
    *v2 = v46;
    *v4 = v5;
    *v6 = v41;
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
    let mut v67: u64 = (if v45 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v67;
    *v48 = 2245 as u64;
    let mut v70: u64 = (if v45 as i32 != 0 {
        2909408 as u64
    } else {
        2909378 as u64
    }) as u64;
    return v70;
}
pub(crate) unsafe fn temari_spc_key_setup_2c64c2(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(2508 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909411 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c64e0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909411 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c64e3(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 51u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v5 << 2 as u64;
    let mut v37: u64 = v7.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v25 & (4294967104 as u64);
    let mut v44: u8 = v43 as u8;
    let mut v45: u64 = v43 << 1 as u64;
    let mut v46: u8 = v45 as u8;
    let mut v47: u8 = v44.wrapping_sub(v46);
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 | v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = ((v44 as i32 == v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = v47 & v46;
    let mut v56: u8 = (((v44 as i32) < v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v45 & (4294966912 as u64);
    let mut v58: u64 = v42 & (255 as u64);
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v43;
    *v0 = v1;
    *v61 = v57;
    *v2 = v58;
    *v4 = v5;
    *v6 = v40;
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
    let mut v78: u8 = v53 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v56;
    let mut v81: u8 = v79 | v80;
    let mut v82: u8 = v81 ^ 4u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u8 = v47 & 128u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u8 = (v55 as u64 >> 7 as u64) as u8;
    let mut v88: u64 = v87 as u64;
    let mut v89: u64 = v88 << 11 as u64;
    let mut v90: u64 = v84 | v86;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v83;
    *v60 = v92;
    *v59 = 2245 as u64;
    let mut v95: u64 = (if v54 as i32 != 0 {
        2909488 as u64
    } else {
        2909465 as u64
    }) as u64;
    return v95;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6519(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(1977 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 53u8;
    let mut v39: u8 = ((v37 as i32
        == 53 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v48;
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
    return 2909491 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6530(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2909491 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6533(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 51u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = 0u32.wrapping_sub(v32);
    let mut v34: u32 = v30.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v5 << 2 as u64;
    let mut v38: u64 = v7.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u8 = v25 as u8;
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = ((v44 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v43 & (255 as u64);
    let mut v53: u64 = v33 as u64;
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v36;
    *v0 = v1;
    *v56 = v53;
    *v2 = v52;
    *v4 = v5;
    *v6 = v41;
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
    let mut v73: u8 = v50 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v74 ^ 4u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v25 & (128 as u64);
    let mut v79: u64 = v77 | v78;
    let mut v80: u64 = v79 | v76;
    *v55 = v80;
    *v54 = 2245 as u64;
    let mut v83: u8 = (((v44 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u64 = (if v83 as i32 != 0 {
        2908512 as u64
    } else {
        2909538 as u64
    }) as u64;
    return v84;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6562(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 7u8;
    let mut v6: u8 = ((v4 as i32
        == 7 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v7: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v5 ^ v7;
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
    return 2908528 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c656d(ctx: *mut super::prefix_context, 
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: u64 = v1
        .wrapping_add(18446744073709547208 as u64);
    let mut v15: u64 = prefix_read_sized::<8>(ctx, v14);
    let mut v16: u64 = v1
        .wrapping_add(18446744073709551376 as u64);
    let mut v17: u64 = prefix_read_sized::<4>(ctx, v16);
    let mut v18: u64 = v15.wrapping_sub(v17);
    let mut v19: u64 = v18 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v14, v19);
    let mut v21: u64 = v1
        .wrapping_add(18446744073709540616 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    let mut v24: u64 = prefix_read_sized::<4>(ctx, v23);
    let mut v25: u64 = v22.wrapping_sub(v24);
    let mut v26: u64 = v25 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v21, v26);
    let mut v28: u64 = v1
        .wrapping_add(18446744073709540712 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v1
        .wrapping_add(18446744073709551368 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v1
        .wrapping_add(18446744073709551384 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48 ^ (1865138118 as u64);
    let mut v50: u64 = v48 << 1 as u64;
    let mut v51: u64 = v50 & (4294967272 as u64);
    let mut v52: u64 = v51 ^ (96 as u64);
    let mut v53: u64 = v52.wrapping_add(v49);
    let mut v54: u8 = v53 as u8;
    let mut v55: u8 = v54.wrapping_add(12u8);
    let mut v56: u8 = v55 & 8u8;
    let mut v57: u8 = ((v56 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = v46 & (4294967295 as u64);
    let mut v59: u64 = v58 ^ (50 as u64);
    let mut v60: u64 = v59 << 1 as u64;
    let mut v61: u64 = v60 & (4294967270 as u64);
    let mut v62: u64 = v59.wrapping_sub(v61);
    let mut v63: u32 = v62 as u32;
    let mut v64: u32 = v63.wrapping_add(694240755u32);
    let mut v65: u32 = v64 ^ 694240755u32;
    let mut v66: u32 = v40 as u32;
    let mut v67: u32 = v66 ^ 50u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 252u32;
    let mut v70: u32 = v67.wrapping_add(126254718u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v71 ^ 126254718u32;
    let mut v73: u64 = v11 ^ (50 as u64);
    let mut v74: u64 = v11 << 1 as u64;
    let mut v75: u64 = v74 & (258 as u64);
    let mut v76: u64 = v73.wrapping_sub(v75);
    let mut v77: u32 = v76 as u32;
    let mut v78: u32 = v77 << 8 as u64;
    let mut v79: u32 = v78.wrapping_add(1426555136u32);
    let mut v80: u32 = v79 ^ 1426555136u32;
    let mut v81: u32 = v80 << 1 as u64;
    let mut v82: u32 = v81 & 1530421248u32;
    let mut v83: u32 = v80.wrapping_add(765210656u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u32 = v84 ^ 765210656u32;
    let mut v86: u32 = v7 as u32;
    let mut v87: u32 = v86 ^ 50u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 298u32;
    let mut v90: u32 = v87.wrapping_sub(v89);
    let mut v91: u32 = v90 << 16 as u64;
    let mut v92: u32 = v91.wrapping_add(513081344u32);
    let mut v93: u32 = v92 ^ 513081344u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 434241536u32;
    let mut v96: u32 = v93.wrapping_add(217182080u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = v97 ^ 217182080u32;
    let mut v99: u32 = v85 | v98;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v100 & 1351195128u32;
    let mut v102: u32 = v99.wrapping_add(675597564u32);
    let mut v103: u32 = v102.wrapping_sub(v101);
    let mut v104: u32 = v103 ^ 675597564u32;
    let mut v105: u32 = v72 | v104;
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v106 & 4037476u32;
    let mut v108: u32 = v105.wrapping_sub(v107);
    let mut v109: u32 = v108 << 8 as u64;
    let mut v110: u32 = v109.wrapping_add(516796928u32);
    let mut v111: u32 = v110 ^ 516796928u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 3322860032u32;
    let mut v114: u32 = v111.wrapping_add(1661430166u32);
    let mut v115: u32 = v114.wrapping_sub(v113);
    let mut v116: u32 = v115 ^ 1661430166u32;
    let mut v117: u32 = v116 | v65;
    let mut v118: u64 = v117 as u64;
    let mut v119: u32 = v44 as u32;
    let mut v120: u32 = v119 ^ 50u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 294u32;
    let mut v123: u32 = v120.wrapping_sub(v122);
    let mut v124: u32 = v123 << 16 as u64;
    let mut v125: u32 = v42 as u32;
    let mut v126: u32 = v125 ^ 50u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 68u32;
    let mut v129: u32 = v126.wrapping_sub(v128);
    let mut v130: u32 = v129 << 8 as u64;
    let mut v131: u32 = v38 as u32;
    let mut v132: u32 = v131 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 4294967260u32;
    let mut v135: u32 = v132.wrapping_add(906657006u32);
    let mut v136: u32 = v135.wrapping_sub(v134);
    let mut v137: u32 = v136 ^ 906657006u32;
    let mut v138: u32 = v36 as u32;
    let mut v139: u32 = v138 ^ 50u32;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 244u32;
    let mut v142: u32 = v139.wrapping_add(341138042u32);
    let mut v143: u32 = v142.wrapping_sub(v141);
    let mut v144: u32 = v143 ^ 341138042u32;
    let mut v145: u32 = v9 as u32;
    let mut v146: u32 = v145 ^ 50u32;
    let mut v147: u32 = v146 << 1 as u64;
    let mut v148: u32 = v147 & 162u32;
    let mut v149: u32 = v146.wrapping_sub(v148);
    let mut v150: u32 = v149 << 8 as u64;
    let mut v151: u32 = v150.wrapping_add(120541440u32);
    let mut v152: u32 = v151 ^ 120541440u32;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 3610651136u32;
    let mut v155: u32 = v152.wrapping_add(1805325571u32);
    let mut v156: u32 = v155.wrapping_sub(v154);
    let mut v157: u32 = v156 ^ 1805325571u32;
    let mut v158: u32 = v5 as u32;
    let mut v159: u32 = v158 ^ 50u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 218u32;
    let mut v162: u32 = v159.wrapping_sub(v161);
    let mut v163: u32 = v162 << 16 as u64;
    let mut v164: u32 = v163.wrapping_add(1064108032u32);
    let mut v165: u32 = v164 ^ 1064108032u32;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 1421869056u32;
    let mut v168: u32 = v165.wrapping_add(710978168u32);
    let mut v169: u32 = v168.wrapping_sub(v167);
    let mut v170: u32 = v169 ^ 710978168u32;
    let mut v171: u32 = v157 | v170;
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172 & 2479847946u32;
    let mut v174: u32 = v171.wrapping_add(1239923973u32);
    let mut v175: u32 = v174.wrapping_sub(v173);
    let mut v176: u32 = v175 ^ 1239923973u32;
    let mut v177: u32 = v144 | v176;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 16732566u32;
    let mut v180: u32 = v177.wrapping_sub(v179);
    let mut v181: u32 = v180 << 8 as u64;
    let mut v182: u32 = v181.wrapping_add(2141768448u32);
    let mut v183: u32 = v182 ^ 2141768448u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 3265337344u32;
    let mut v186: u32 = v183.wrapping_add(1632668691u32);
    let mut v187: u32 = v186.wrapping_sub(v185);
    let mut v188: u32 = v187 ^ 1632668691u32;
    let mut v189: u32 = v188 | v137;
    let mut v190: u32 = v189.wrapping_add(233154939u32);
    let mut v191: u64 = v190 as u64;
    let mut v192: u32 = v189 << 1 as u64;
    let mut v193: u64 = v192 as u64;
    let mut v194: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v195: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v196: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v197: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v198: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v199: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v200: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v201: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v202: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v203: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v204: u64 = (if v57 as i32 != 0 {
        51636 as u64
    } else {
        51876 as u64
    }) as u64;
    let mut v205: u64 = v204.wrapping_add(v53);
    let mut v206: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u64 = v207 ^ (50 as u64);
    let mut v209: u64 = v207 << 1 as u64;
    let mut v210: u64 = v209 & (16 as u64);
    let mut v211: u64 = v208.wrapping_sub(v210);
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 << 8 as u64;
    let mut v214: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v215: u64 = prefix_read_sized::<8>(ctx, v214);
    let mut v216: u32 = v215 as u32;
    let mut v217: u32 = v216 ^ 50u32;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 140u32;
    let mut v220: u32 = v217.wrapping_add(1844899142u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u32 = v205 as u32;
    let mut v223: u32 = v222.wrapping_add(56960u32);
    let mut v224: u32 = v223 << 16 as u64;
    let mut v225: u32 = v223 << 17 as u64;
    let mut v226: u32 = v225.wrapping_add(801112064u32);
    let mut v227: u32 = v226 & 4110024704u32;
    let mut v228: u32 = v213.wrapping_add(3872786432u32);
    let mut v229: u32 = v228 ^ 3872786432u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 3389025792u32;
    let mut v232: u32 = v229.wrapping_add(1694512939u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u64 = v13
        .wrapping_add(4294967294 as u64);
    let mut v235: u64 = v234 & (4294967295 as u64);
    let mut v236: u32 = v224.wrapping_add(308147018u32);
    let mut v237: u32 = v236.wrapping_sub(v227);
    let mut v238: u32 = v237 ^ 2055074634u32;
    let mut v239: u32 = v233 ^ 1694512939u32;
    let mut v240: u32 = v238 | v239;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 2636889210u32;
    let mut v243: u32 = v240.wrapping_add(1318444605u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u32 = v124.wrapping_add(3734175744u32);
    let mut v246: u32 = v245 ^ 3734175744u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 885260288u32;
    let mut v249: u32 = v246.wrapping_add(442692829u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v130.wrapping_add(2782929408u32);
    let mut v252: u32 = v251 ^ 2782929408u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 546900992u32;
    let mut v255: u32 = v252.wrapping_add(273450745u32);
    let mut v256: u32 = v255.wrapping_sub(v254);
    let mut v257: u32 = v117 << 1 as u64;
    let mut v258: u64 = v257 as u64;
    prefix_write_sized::<4>(ctx, v23, v258);
    let mut v260: u32 = v250 ^ 442692829u32;
    let mut v261: u32 = v256 ^ 273450745u32;
    let mut v262: u32 = v260 | v261;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 3856216492u32;
    let mut v265: u32 = v262.wrapping_add(1928108246u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u32 = v244 ^ 1318444605u32;
    let mut v268: u32 = v221 ^ 1844899142u32;
    let mut v269: u32 = v267 | v268;
    let mut v270: u32 = v269 << 1 as u64;
    let mut v271: u32 = v270 & 1205332u32;
    let mut v272: u32 = v269.wrapping_sub(v271);
    let mut v273: u32 = v272 << 8 as u64;
    let mut v274: u32 = v273.wrapping_add(154282496u32);
    let mut v275: u32 = v274 ^ 154282496u32;
    let mut v276: u32 = v275 << 1 as u64;
    let mut v277: u32 = v276 & 1639021568u32;
    let mut v278: u32 = v275.wrapping_add(819510962u32);
    let mut v279: u32 = v278.wrapping_sub(v277);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v281: u64 = prefix_read_sized::<8>(ctx, v280);
    let mut v282: u32 = v281 as u32;
    let mut v283: u32 = v282 ^ 50u32;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 42u32;
    let mut v286: u32 = v283.wrapping_add(162279957u32);
    let mut v287: u32 = v286.wrapping_sub(v285);
    let mut v288: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v289: u64 = prefix_read_sized::<8>(ctx, v288);
    let mut v290: u32 = v289 as u32;
    let mut v291: u32 = v290 ^ 50u32;
    let mut v292: u32 = v291 << 1 as u64;
    let mut v293: u32 = v292 & 214u32;
    let mut v294: u32 = v291.wrapping_add(1095115883u32);
    let mut v295: u32 = v294.wrapping_sub(v293);
    let mut v296: u32 = v279 ^ 819510962u32;
    let mut v297: u32 = v295 ^ 1095115883u32;
    let mut v298: u32 = v296 | v297;
    let mut v299: u64 = v298 as u64;
    let mut v300: u32 = v298 << 1 as u64;
    let mut v301: u64 = v300 as u64;
    let mut v302: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<4>(ctx, v302, v301);
    let mut v304: u32 = v266 ^ 1928108246u32;
    let mut v305: u64 = v304 as u64;
    let mut v306: u32 = v287 ^ 162279957u32;
    let mut v307: u32 = v304 | v306;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 7838720u32;
    let mut v310: u32 = v307.wrapping_sub(v309);
    let mut v311: u32 = v310 << 8 as u64;
    let mut v312: u32 = v311.wrapping_add(3150839808u32);
    let mut v313: u32 = v312 ^ 3150839808u32;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 50656256u32;
    let mut v316: u32 = v313.wrapping_add(25328191u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v319: u64 = prefix_read_sized::<8>(ctx, v318);
    let mut v320: u32 = v319 as u32;
    let mut v321: u32 = v320 ^ 50u32;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 178u32;
    let mut v324: u32 = v321.wrapping_add(167305049u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u32 = v317 ^ 25328191u32;
    let mut v327: u32 = v325 ^ 167305049u32;
    let mut v328: u32 = v326 | v327;
    let mut v329: u64 = v328 as u64;
    let mut v330: u64 = v1
        .wrapping_add(18446744073709550264 as u64);
    prefix_write_sized::<8>(ctx, v330, v329);
    let mut v332: u32 = v328 << 1 as u64;
    let mut v333: u64 = v332 as u64;
    let mut v334: u64 = v1
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<4>(ctx, v334, v333);
    let mut v336: u64 = v13 << 32 as u64;
    let mut v337: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v338: u64 = (v336 as i64 >> 30 as u64)
        as u64;
    let mut v339: u64 = v338.wrapping_add(v337);
    let mut v340: u64 = prefix_read_sized::<4>(ctx, v339);
    let mut v341: u64 = v340 << 32 as u64;
    let mut v342: u64 = (v341 as i64 >> 32 as u64)
        as u64;
    let mut v343: u64 = p1
        .wrapping_add(2909549 as u64);
    let mut v344: u64 = v342.wrapping_add(v343);
    let mut v345: u8 = ((v344 < v343) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v346: u64 = (18446744073706642066 as u64)
        .wrapping_sub(p1);
    let mut v347: u64 = v346 ^ v342;
    let mut v348: u64 = v344 ^ v343;
    let mut v349: u64 = v348 & v347;
    let mut v350: u8 = ((v344 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v351: u8 = v344 as u8;
    let mut v352: u8 = (v351 as u64 >> 4 as u64)
        as u8;
    let mut v353: u8 = v352 ^ v351;
    let mut v354: u8 = (v353 as u64 >> 2 as u64)
        as u8;
    let mut v355: u8 = v354 ^ v353;
    let mut v356: u8 = (v355 as u64 >> 1 as u64)
        as u8;
    let mut v357: u8 = v356 ^ v355;
    let mut v358: u64 = p1
        .wrapping_add(2910784 as u64);
    *p0 = v333;
    *v203 = v344;
    *v202 = v342;
    *v201 = 623907808 as u64;
    *v200 = v305;
    *v199 = v358;
    *v0 = v1;
    *v2 = v3;
    *v4 = v193;
    *v6 = 2859588109 as u64;
    *v198 = v337;
    *v8 = v235;
    *v197 = v118;
    *v10 = v191;
    *v12 = v13;
    *v196 = v299;
    let mut v375: u8 = v357 << 2 as u64;
    let mut v376: u8 = v375 & 4u8;
    let mut v377: u8 = v345;
    let mut v378: u8 = v376 | v377;
    let mut v379: u8 = v378 ^ 4u8;
    let mut v380: u64 = v379 as u64;
    let mut v381: u64 = (if v350 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v382: u64 = v344 >> 56 as u64;
    let mut v383: u64 = v382 & (128 as u64);
    let mut v384: u64 = v349 >> 52 as u64;
    let mut v385: u64 = v384 & (2048 as u64);
    let mut v386: u64 = v383 | v381;
    let mut v387: u64 = v386 | v385;
    let mut v388: u64 = v387 | v380;
    *v195 = v388;
    *v194 = 2245 as u64;
    let mut v391: u64 = v344.wrapping_sub(p1);
    return v391;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6a40(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v24.wrapping_mul(5621u32);
    let mut v27: u32 = v25.wrapping_add(2376483614u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(2031603223u32);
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
    let mut v45: u64 = v34 << 2 as u64;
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
    let mut v55: u8 = ((v54 == (623908063 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v1.wrapping_add(1 as u64);
    let mut v57: u64 = v56 & (4294967295 as u64);
    let mut v58: u64 = v15 & (4294967295 as u64);
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = (if v55 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v65: u64 = v55 as u64;
    let mut v66: u64 = v15.wrapping_add(v65);
    let mut v67: u64 = v64 << 1 as u64;
    let mut v68: u64 = v15.wrapping_add(v67);
    let mut v69: u64 = v68 & (4294967295 as u64);
    let mut v70: u64 = v66 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v13);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = v75.wrapping_add(v3);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = v3 ^ v75;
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
    *p0 = v76;
    *v63 = v42;
    *v62 = v58;
    *v0 = v57;
    *v61 = v64;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v69;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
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
    *v60 = v119;
    *v59 = 2245 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6abb(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v14 & (466309878 as u64);
    let mut v32: u64 = v24.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709534480 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v22
        .wrapping_add(1615285329 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709540728 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v28
        .wrapping_add(581846226 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709540648 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709550264 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1871058369 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v47);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709551408 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 & (3230570658 as u64);
    prefix_write_sized::<4>(ctx, v49, v51);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709551360 as u64);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v54 & (1163692452 as u64);
    prefix_write_sized::<4>(ctx, v53, v55);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 & (3742116738 as u64);
    prefix_write_sized::<4>(ctx, v57, v59);
    let mut v61: u64 = v20 << 32 as u64;
    let mut v62: u64 = v20.wrapping_add(8 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = (v61 as i64 >> 30 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v18);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 32 as u64)
        as u64;
    let mut v69: u64 = p1
        .wrapping_add(2910907 as u64);
    let mut v70: u64 = v68.wrapping_add(v69);
    let mut v71: u8 = ((v70 < v69) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v72: u64 = (18446744073706640708 as u64)
        .wrapping_sub(p1);
    let mut v73: u64 = v72 ^ v68;
    let mut v74: u64 = v70 ^ v69;
    let mut v75: u64 = v74 & v73;
    let mut v76: u8 = ((v70 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v77: u8 = v70 as u8;
    let mut v78: u8 = (v77 as u64 >> 4 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    let mut v80: u8 = (v79 as u64 >> 2 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 1 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u64 = v70.wrapping_sub(p1);
    *p0 = 1733673287 as u64;
    *v0 = v1;
    *v2 = v70;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v31;
    *v15 = v16;
    *v17 = v18;
    *v19 = v63;
    *v21 = v37;
    *v23 = v33;
    *v25 = v26;
    *v27 = v41;
    let mut v101: u8 = v83 << 2 as u64;
    let mut v102: u8 = v101 & 4u8;
    let mut v103: u8 = v71;
    let mut v104: u8 = v102 | v103;
    let mut v105: u8 = v104 ^ 4u8;
    let mut v106: u64 = v105 as u64;
    let mut v107: u64 = (if v76 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v108: u64 = v70 >> 56 as u64;
    let mut v109: u64 = v108 & (128 as u64);
    let mut v110: u64 = v75 >> 52 as u64;
    let mut v111: u64 = v110 & (2048 as u64);
    let mut v112: u64 = v109 | v107;
    let mut v113: u64 = v112 | v111;
    let mut v114: u64 = v113 | v106;
    *v29 = v114;
    *v30 = 2245 as u64;
    return v84;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6b40(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(1446 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v0
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v48;
    *v1 = v2;
    *v3 = v33;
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
    return 2911055 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6b4f(ctx: *mut super::prefix_context, 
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
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 12u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v16 as u32;
    let mut v37: u32 = v36 << 1 as u64;
    let mut v38: u32 = v37.wrapping_add(2u32);
    let mut v39: u32 = v38 & 3467346574u32;
    let mut v40: u32 = v36.wrapping_sub(v39);
    let mut v41: u32 = v40.wrapping_add(1733673288u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u32 = v41 ^ 1733673216u32;
    let mut v44: u64 = v43 as u64;
    let mut v45: u8 = ((v43 < 256 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u64 = *v17;
    let mut v47: u8 = ((v43 > 254 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = ((v41 != 1733673471 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = ((v48 & v47)
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = -(v49 as i32) as u64;
    let mut v51: u64 = v46.wrapping_add(v50);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u64 = v45 as u64;
    let mut v54: u64 = v46.wrapping_add(v53);
    let mut v55: u64 = v7 << 2 as u64;
    let mut v56: u64 = v55.wrapping_add(v2);
    prefix_write_sized::<4>(ctx, v56, v35);
    let mut v58: u64 = v54 << 32 as u64;
    let mut v59: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v60: u64 = (v58 as i64 >> 30 as u64)
        as u64;
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 32 as u64)
        as u64;
    let mut v65: u64 = p1
        .wrapping_add(2911169 as u64);
    let mut v66: u64 = v64.wrapping_add(v65);
    let mut v67: u8 = ((v66 < v64) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v68: u64 = (18446744073706640446 as u64)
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
    *p0 = v42;
    *v1 = v2;
    *v3 = v66;
    *v4 = v65;
    *v5 = v44;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v52;
    *v13 = v14;
    *v15 = v16;
    *v17 = v52;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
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
    *v26 = v109;
    *v27 = 2245 as u64;
    let mut v112: u64 = v66.wrapping_sub(p1);
    return v112;
}
