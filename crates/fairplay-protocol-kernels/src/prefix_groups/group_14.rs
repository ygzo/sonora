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
pub(crate) unsafe fn temari_spc_prefix_material_4bc11b(ctx: *mut super::prefix_context, 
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
    let mut v26: u64 = v21
        .wrapping_add(4294964047 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: u64 = v23.wrapping_add(28 as u64);
    let mut v29: u32 = v3 as u32;
    let mut v30: u64 = *v15;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_sub(v29);
    let mut v33: u32 = v32.wrapping_add(2554055604u32);
    let mut v34: u8 = ((v33 < 1853260180 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v35: u64 = v33 as u64;
    let mut v36: u8 = ((v29 < 1841718300 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = if v36 as i32 != 0 {
        v0
    } else {
        0 as u64
    };
    let mut v38: u64 = if v34 as i32 != 0 {
        v0
    } else {
        0 as u64
    };
    let mut v39: u64 = v3 & (4294967295 as u64);
    let mut v40: u64 = v35
        .wrapping_add(4669912691265286804 as u64);
    let mut v41: u64 = v40.wrapping_add(v38);
    let mut v42: u64 = v7
        .wrapping_add(14781980020380281048 as u64);
    let mut v43: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    prefix_write_sized::<8>(ctx, v43, v42);
    let mut v45: u64 = v39
        .wrapping_add(4636496695969009549 as u64);
    let mut v46: u64 = v45.wrapping_add(v37);
    let mut v47: u64 = v41 << 1 as u64;
    let mut v48: u64 = v47
        .wrapping_add(4495232669045069744 as u64);
    let mut v49: u64 = v48
        & (4149351892298411884 as u64);
    let mut v50: u64 = v41
        .wrapping_add(15851507326740210574 as u64);
    let mut v51: u64 = v50.wrapping_sub(v49);
    let mut v52: u64 = p1
        .wrapping_add(4951049 as u64);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709548192 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v21 << 32 as u64;
    let mut v56: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v57: u64 = (v55 as i64 >> 30 as u64)
        as u64;
    let mut v58: u64 = v57.wrapping_add(v56);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v59 << 32 as u64;
    let mut v61: u64 = (v60 as i64 >> 32 as u64)
        as u64;
    let mut v62: u64 = p1
        .wrapping_add(4964635 as u64);
    let mut v63: u64 = v61.wrapping_add(v62);
    let mut v64: u8 = ((v63 < v62) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v65: u64 = (18446744073704586980 as u64)
        .wrapping_sub(p1);
    let mut v66: u64 = v65 ^ v61;
    let mut v67: u64 = v63 ^ v62;
    let mut v68: u64 = v67 & v66;
    let mut v69: u8 = ((v63 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v70: u8 = v63 as u8;
    let mut v71: u8 = (v70 as u64 >> 4 as u64) as u8;
    let mut v72: u8 = v71 ^ v70;
    let mut v73: u8 = (v72 as u64 >> 2 as u64) as u8;
    let mut v74: u8 = v73 ^ v72;
    let mut v75: u8 = (v74 as u64 >> 1 as u64) as u8;
    let mut v76: u8 = v75 ^ v74;
    *p0 = v61;
    *v1 = v37;
    *v2 = v63;
    *v4 = v42;
    *v5 = 4149351892298411884 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v27;
    *v13 = v51;
    *v14 = v46;
    *v15 = v56;
    *v16 = v17;
    *v18 = v19;
    *v20 = v17;
    *v22 = v28;
    let mut v93: u8 = v76 << 2 as u64;
    let mut v94: u8 = v93 & 4u8;
    let mut v95: u8 = v64;
    let mut v96: u8 = v94 | v95;
    let mut v97: u8 = v96 ^ 4u8;
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = (if v69 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v100: u64 = v63 >> 56 as u64;
    let mut v101: u64 = v100 & (128 as u64);
    let mut v102: u64 = v68 >> 52 as u64;
    let mut v103: u64 = v102 & (2048 as u64);
    let mut v104: u64 = v101 | v99;
    let mut v105: u64 = v104 | v103;
    let mut v106: u64 = v105 | v98;
    *v24 = v106;
    *v25 = 2245 as u64;
    let mut v109: u64 = v63.wrapping_sub(p1);
    return v109;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8370(ctx: *mut super::prefix_context, 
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
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v12 & (4294967295 as u64);
    let mut v26: u64 = v25 ^ (2267186296 as u64);
    let mut v27: u64 = v12 << 1 as u64;
    let mut v28: u64 = v27 & (3671041948 as u64);
    let mut v29: u64 = v28 ^ (3498747660 as u64);
    let mut v30: u64 = v29.wrapping_add(v26);
    let mut v31: u64 = v30
        .wrapping_add(4294667832 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v30 & (4294967295 as u64);
    let mut v34: u8 = ((v33 == (1835520974 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v35: u64 = *v22;
    let mut v36: u64 = v35
        & (18446744073709551360 as u64);
    let mut v37: u8 = ((v34 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v36 | v38;
    let mut v40: u64 = v34 as u64;
    let mut v41: u64 = v10.wrapping_add(v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v44: u64 = (v42 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(4948848 as u64);
    let mut v50: u128 = (v48 as u128).wrapping_add(v49 as u128);
    let mut v51: u64 = v50 as u64;
    let mut v52: u8 = ((v50 >> 64 as i32 & 1 as u128) as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u64 = (18446744073704602767 as u64)
        .wrapping_sub(p1);
    let mut v54: u64 = v53 ^ v48;
    let mut v55: u64 = v51 ^ v48;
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
    *p0 = v32;
    *v0 = v29;
    *v1 = 0 as u64;
    *v2 = v49;
    *v3 = v51;
    *v4 = v40;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v26;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v39;
    let mut v81: u8 = v64 << 2 as u64;
    let mut v82: u8 = v81 & 4u8;
    let mut v83: u8 = v52;
    let mut v84: u8 = v82 | v83;
    let mut v85: u8 = v84 ^ 4u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = v51 >> 56 as u64;
    let mut v89: u64 = v88 & (128 as u64);
    let mut v90: u64 = v56 >> 52 as u64;
    let mut v91: u64 = v90 & (2048 as u64);
    let mut v92: u64 = v89 | v87;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 | v86;
    *v23 = v94;
    *v24 = 2245 as u64;
    let mut v97: u64 = v51.wrapping_sub(p1);
    return v97;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b83c3(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v26 & (255 as u64);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29
        .wrapping_add(13496291879560490917 as u64);
    prefix_write_sized::<8>(ctx, v28, v30);
    let mut v32: u64 = v14 & (1 as u64);
    let mut v33: u64 = v18
        .wrapping_add(2459446321 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v16
        .wrapping_add(13320581545583686664 as u64);
    let mut v36: u64 = v4 & (4294967040 as u64);
    let mut v37: u64 = v27 | v36;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294967293u32);
    let mut v40: u32 = v6 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294966501u32);
    let mut v42: u32 = v12 as u32;
    let mut v43: u32 = v41.wrapping_add(v42);
    let mut v44: u32 = v43.wrapping_add(v39);
    let mut v45: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: u64 = v32 ^ (1 as u64);
    let mut v50: u64 = v49.wrapping_mul(11 as u64);
    let mut v51: u64 = v32 << 1 as u64;
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u32 = v52 as u32;
    let mut v54: u32 = v44.wrapping_add(v53);
    let mut v55: u64 = v54 as u64;
    let mut v56: u32 = v49 as u32;
    let mut v57: u32 = v44.wrapping_add(v56);
    let mut v58: u64 = v57 as u64;
    let mut v59: u64 = v57 as i32 as u64;
    let mut v60: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v61: u64 = v59 << 2 as u64;
    let mut v62: u64 = v60.wrapping_add(v61);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v63 << 32 as u64;
    let mut v65: u64 = (v64 as i64 >> 32 as u64)
        as u64;
    let mut v66: u64 = p1
        .wrapping_add(4948931 as u64);
    let mut v67: u128 = (v65 as u128).wrapping_add(v66 as u128);
    let mut v68: u64 = v67 as u64;
    let mut v69: u8 = ((v67 >> 64 as i32 & 1 as u128) as u8
        as u64 & 1 as u64) as u8;
    let mut v70: u64 = (18446744073704602684 as u64)
        .wrapping_sub(p1);
    let mut v71: u64 = v70 ^ v65;
    let mut v72: u64 = v68 ^ v65;
    let mut v73: u64 = v72 & v71;
    let mut v74: u8 = ((v68 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v75: u8 = v68 as u8;
    let mut v76: u8 = (v75 as u64 >> 4 as u64) as u8;
    let mut v77: u8 = v76 ^ v75;
    let mut v78: u8 = (v77 as u64 >> 2 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    let mut v80: u8 = (v79 as u64 >> 1 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    *p0 = v0;
    *v1 = v2;
    *v3 = v68;
    *v48 = v66;
    *v47 = v58;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v32;
    *v15 = v35;
    *v17 = v34;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v55;
    let mut v98: u8 = v81 << 2 as u64;
    let mut v99: u8 = v98 & 4u8;
    let mut v100: u8 = v69;
    let mut v101: u8 = v99 | v100;
    let mut v102: u8 = v101 ^ 4u8;
    let mut v103: u64 = v102 as u64;
    let mut v104: u64 = (if v74 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v105: u64 = v68 >> 56 as u64;
    let mut v106: u64 = v105 & (128 as u64);
    let mut v107: u64 = v73 >> 52 as u64;
    let mut v108: u64 = v107 & (2048 as u64);
    let mut v109: u64 = v106 | v104;
    let mut v110: u64 = v109 | v108;
    let mut v111: u64 = v110 | v103;
    *v46 = v111;
    *v45 = 2245 as u64;
    let mut v114: u64 = v68.wrapping_sub(p1);
    return v114;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b842a(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = *p0;
    let mut v1: u32 = v0 as u32;
    let mut v2: u32 = v1.wrapping_add(4294967295u32);
    let mut v3: u8 = ((v2 < 1835221510 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v4: u64 = v2 as u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: u64 = v6.wrapping_add(9 as u64);
    let mut v8: u64 = v7 & (4294967295 as u64);
    let mut v9: u64 = v6 << 32 as u64;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v34: u64 = *v33;
    let mut v35: u64 = (if v3 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v36: u64 = v4
        .wrapping_add(489665828479915593 as u64);
    let mut v37: u64 = v36.wrapping_add(v35);
    let mut v38: u64 = v21.wrapping_add(v37);
    let mut v39: u64 = v38.wrapping_add(v15);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u64 = v28
        .wrapping_add(18446744073709551552 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v37);
    let mut v44: u64 = v43.wrapping_add(v17);
    let mut v45: u64 = v40 & (255 as u64);
    prefix_write_sized::<1>(ctx, v44, v45);
    let mut v47: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v48: u64 = (v9 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v47.wrapping_add(v48);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(4949034 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v52) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073704602581 as u64)
        .wrapping_sub(p1);
    let mut v57: u64 = v56 ^ v52;
    let mut v58: u64 = v54 ^ v52;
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
    *p0 = v4;
    *v33 = v34;
    *v32 = v54;
    *v31 = v53;
    *v30 = v43;
    *v29 = v38;
    *v27 = v28;
    *v25 = v26;
    *v23 = v24;
    *v22 = v8;
    *v20 = v21;
    *v18 = v19;
    *v16 = v17;
    *v14 = v15;
    *v12 = v13;
    *v5 = v8;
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
    *v11 = v97;
    *v10 = 2245 as u64;
    let mut v100: u64 = v54.wrapping_sub(p1);
    return v100;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8489(ctx: *mut super::prefix_context, 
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
    let mut v13: u64 = *v12;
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
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u32 = v2 as u32;
    let mut v30: u32 = v18 as u32;
    let mut v31: u32 = 0u32.wrapping_sub(v29);
    let mut v32: u8 = ((v30 == v31) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v33: u64 = (0 as u64).wrapping_sub(v2);
    let mut v34: u64 = v33 & (4294967040 as u64);
    let mut v35: u8 = ((v32 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v34 | v36;
    let mut v38: u64 = v32 as u64;
    let mut v39: u64 = v26.wrapping_add(v38);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v42: u64 = (v40 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(4949129 as u64);
    let mut v48: u128 = (v46 as u128).wrapping_add(v47 as u128);
    let mut v49: u64 = v48 as u64;
    let mut v50: u8 = ((v48 >> 64 as i32 & 1 as u128) as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u64 = (18446744073704602486 as u64)
        .wrapping_sub(p1);
    let mut v52: u64 = v51 ^ v46;
    let mut v53: u64 = v49 ^ v46;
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
    *p0 = v0;
    *v1 = v37;
    *v3 = v38;
    *v4 = v47;
    *v5 = v49;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = 0 as u64;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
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
    *v27 = v92;
    *v28 = 2245 as u64;
    let mut v95: u64 = v49.wrapping_sub(p1);
    return v95;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b84b7(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u64 = 4949175 as u64;
    let mut v1: u64 = *p0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v29: u64 = v16 & (4294967040 as u64);
    let mut v30: u64 = v3 & (255 as u64);
    let mut v31: u64 = v5.wrapping_add(v30);
    let mut v32: u64 = v31.wrapping_add(v29);
    let mut v33: u64 = v32
        .wrapping_mul(4294966493 as u64);
    let mut v34: u64 = v33.wrapping_add(v26);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v34 << 32 as u64;
    let mut v37: u64 = v36
        .wrapping_add(3457448673280 as u64);
    let mut v38: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v39: u64 = (v37 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v38);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1.wrapping_add(v0);
    let mut v45: u128 = (v43 as u128).wrapping_add(v44 as u128);
    let mut v46: u64 = v45 as u64;
    let mut v47: u8 = ((v45 >> 64 as i32 & 1 as u128) as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = (18446744073704602440 as u64)
        .wrapping_sub(p1);
    let mut v49: u64 = v48 ^ v43;
    let mut v50: u64 = v46 ^ v43;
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
    let mut v60: u64 = v0.wrapping_add(89 as u64);
    let mut v61: u64 = p1.wrapping_add(v60);
    let mut v62: u64 = v11
        .wrapping_add(18446744073709551552 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v46.wrapping_sub(p1);
    *p0 = v1;
    *v2 = v3;
    *v4 = v46;
    *v6 = v63;
    *v7 = v38;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v61;
    *v15 = 4294967296 as u64;
    *v17 = v18;
    *v19 = 489665828479915593 as u64;
    *v20 = v21;
    *v22 = v23;
    *v24 = v38;
    *v25 = v35;
    let mut v81: u8 = v59 << 2 as u64;
    let mut v82: u8 = v81 & 4u8;
    let mut v83: u8 = v47;
    let mut v84: u8 = v82 | v83;
    let mut v85: u8 = v84 ^ 4u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = v46 >> 56 as u64;
    let mut v89: u64 = v88 & (128 as u64);
    let mut v90: u64 = v51 >> 52 as u64;
    let mut v91: u64 = v90 & (2048 as u64);
    let mut v92: u64 = v89 | v87;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 | v86;
    *v27 = v94;
    *v28 = 2245 as u64;
    return v64;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8510(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: u32 = 1835221510 as u64 as u32;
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
    let mut v29: u64 = *p0;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_add(4294967295u32);
    let mut v32: u8 = ((v31 < v0) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v33: u64 = v31 as u64;
    let mut v34: u64 = v18.wrapping_add(v33);
    let mut v35: u64 = if v32 as i32 != 0 {
        v14
    } else {
        0 as u64
    };
    let mut v36: u64 = v34.wrapping_add(v35);
    let mut v37: u64 = v22.wrapping_add(v16);
    let mut v38: u64 = v37.wrapping_add(v36);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v39 & (255 as u64);
    let mut v41: u64 = v20.wrapping_add(v4);
    let mut v42: u64 = v41.wrapping_add(v36);
    prefix_write_sized::<1>(ctx, v42, v40);
    let mut v44: u32 = v30.wrapping_add(4294967294u32);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v18.wrapping_add(v45);
    let mut v47: u32 = v0.wrapping_add(2u32);
    let mut v48: u8 = ((v30 == v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v49: u8 = ((v44 < v0) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = if v49 as i32 != 0 {
        v14
    } else {
        0 as u64
    };
    let mut v51: u64 = v48 as u64;
    let mut v52: u64 = v46.wrapping_add(v50);
    let mut v53: u64 = v37.wrapping_add(v52);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u64 = v52.wrapping_add(v4);
    let mut v56: u64 = v55.wrapping_add(v20);
    let mut v57: u64 = v54 & (255 as u64);
    prefix_write_sized::<1>(ctx, v56, v57);
    let mut v59: u64 = v26.wrapping_add(v51);
    let mut v60: u64 = v59 << 32 as u64;
    let mut v61: u64 = v60
        .wrapping_add(3461743640576 as u64);
    let mut v62: u64 = (v61 as i64 >> 30 as u64)
        as u64;
    let mut v63: u64 = v62.wrapping_add(v24);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 << 32 as u64;
    let mut v66: u64 = (v65 as i64 >> 32 as u64)
        as u64;
    let mut v67: u128 = (v66 as u128).wrapping_add(v12 as u128);
    let mut v68: u64 = v67 as u64;
    let mut v69: u8 = ((v67 >> 64 as i32 & 1 as u128) as u8
        as u64 & 1 as u64) as u8;
    let mut v70: u64 = v12 ^ v66;
    let mut v71: u64 = v70
        ^ (18446744073709551615 as u64);
    let mut v72: u64 = v68 ^ v66;
    let mut v73: u64 = v72 & v71;
    let mut v74: u8 = ((v68 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v75: u8 = v68 as u8;
    let mut v76: u8 = (v75 as u64 >> 4 as u64) as u8;
    let mut v77: u8 = v76 ^ v75;
    let mut v78: u8 = (v77 as u64 >> 2 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    let mut v80: u8 = (v79 as u64 >> 1 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    *p0 = v45;
    *v1 = v40;
    *v2 = v68;
    *v3 = v4;
    *v5 = v51;
    *v6 = v55;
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
    let mut v98: u8 = v81 << 2 as u64;
    let mut v99: u8 = v98 & 4u8;
    let mut v100: u8 = v69;
    let mut v101: u8 = v99 | v100;
    let mut v102: u8 = v101 ^ 4u8;
    let mut v103: u64 = v102 as u64;
    let mut v104: u64 = (if v74 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v105: u64 = v68 >> 56 as u64;
    let mut v106: u64 = v105 & (128 as u64);
    let mut v107: u64 = v73 >> 52 as u64;
    let mut v108: u64 = v107 & (2048 as u64);
    let mut v109: u64 = v106 | v104;
    let mut v110: u64 = v109 | v108;
    let mut v111: u64 = v110 | v103;
    *v27 = v111;
    *v28 = 2245 as u64;
    let mut v114: u64 = v68.wrapping_sub(p1);
    return v114;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8581(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v28 as u32;
    let mut v32: u32 = v31.wrapping_add(808u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v32 as i32 as u64;
    let mut v35: u64 = v34 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v26);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(4949377 as u64);
    let mut v41: u128 = (v39 as u128).wrapping_add(v40 as u128);
    let mut v42: u64 = v41 as u64;
    let mut v43: u8 = ((v41 >> 64 as i32 & 1 as u128) as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073704602238 as u64)
        .wrapping_sub(p1);
    let mut v45: u64 = v44 ^ v39;
    let mut v46: u64 = v42 ^ v39;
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
    *p0 = v42;
    *v0 = v1;
    *v2 = v40;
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
    *v27 = v33;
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
    *v29 = v86;
    *v30 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_continuation_2bb69a(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = v15.wrapping_add(3 as u64);
    let mut v24: u64 = v23 & (4294967295 as u64);
    let mut v25: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v26
        .wrapping_add(2508 as u64);
    prefix_write_sized::<1>(ctx, v27, 154 as u64);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709537944 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u32 = v30 as u32;
    let mut v32: u64 = v30 & (4294967295 as u64);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709534448 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u32 = 1u32.wrapping_sub(v31);
    let mut v36: u32 = v35 & 4u32;
    let mut v37: u64 = v26
        .wrapping_add(4101 as u64);
    prefix_write_sized::<1>(ctx, v37, 245 as u64);
    let mut v39: u32 = v36 ^ 854350767u32;
    let mut v40: u64 = v39 as u64;
    let mut v41: u32 = v36 << 1 as u64;
    let mut v42: u32 = v41 | 2012732256u32;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v26
        .wrapping_add(1977 as u64);
    prefix_write_sized::<1>(ctx, v44, 17 as u64);
    let mut v46: u64 = v26
        .wrapping_add(1446 as u64);
    prefix_write_sized::<1>(ctx, v46, 114 as u64);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709543228 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v49 & (4294967291 as u64);
    let mut v51: u64 = v50 ^ (1487004753 as u64);
    let mut v52: u64 = v51 << 1 as u64;
    let mut v53: u64 = v52 & (85793894 as u64);
    let mut v54: u64 = v51
        .wrapping_add(42896947 as u64);
    let mut v55: u64 = v54.wrapping_sub(v53);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v56 ^ (145579066 as u64);
    let mut v58: u64 = v57 << 1 as u64;
    let mut v59: u64 = v58 & (2526506110 as u64);
    let mut v60: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<4>(ctx, v60, v59);
    let mut v62: u64 = v26
        .wrapping_add(3039 as u64);
    prefix_write_sized::<1>(ctx, v62, 123 as u64);
    let mut v64: u64 = v26
        .wrapping_add(4632 as u64);
    prefix_write_sized::<1>(ctx, v64, 246 as u64);
    let mut v66: u64 = v26
        .wrapping_add(5163 as u64);
    prefix_write_sized::<1>(ctx, v66, 92 as u64);
    let mut v68: u64 = v26
        .wrapping_add(3570 as u64);
    prefix_write_sized::<1>(ctx, v68, 102 as u64);
    let mut v70: u64 = v15 << 32 as u64;
    let mut v71: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v72: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v71.wrapping_add(v72);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = (v75 as i64 >> 32 as u64)
        as u64;
    let mut v77: u64 = p1
        .wrapping_add(2864794 as u64);
    let mut v78: u64 = v76.wrapping_add(v77);
    let mut v79: u8 = ((v78 < v77) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v80: u64 = (18446744073706686821 as u64)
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
        .wrapping_add(2865056 as u64);
    let mut v93: u64 = p1
        .wrapping_add(2865296 as u64);
    let mut v94: u64 = v8
        .wrapping_add(18446744073709550368 as u64);
    prefix_write_sized::<8>(ctx, v94, v26);
    let mut v96: u64 = v78.wrapping_sub(p1);
    *p0 = v76;
    *v0 = v1;
    *v2 = v78;
    *v3 = v4;
    *v5 = v26;
    *v6 = 64025556 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v40;
    *v12 = v57;
    *v13 = v93;
    *v14 = 2859588109 as u64;
    *v16 = v17;
    *v18 = v24;
    *v19 = v43;
    *v20 = v92;
    let mut v113: u8 = v91 << 2 as u64;
    let mut v114: u8 = v113 & 4u8;
    let mut v115: u8 = v79;
    let mut v116: u8 = v114 | v115;
    let mut v117: u8 = v116 ^ 4u8;
    let mut v118: u64 = v117 as u64;
    let mut v119: u64 = (if v84 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v120: u64 = v78 >> 56 as u64;
    let mut v121: u64 = v120 & (128 as u64);
    let mut v122: u64 = v83 >> 52 as u64;
    let mut v123: u64 = v122 & (2048 as u64);
    let mut v124: u64 = v121 | v119;
    let mut v125: u64 = v124 | v123;
    let mut v126: u64 = v125 | v118;
    *v21 = v126;
    *v22 = 2245 as u64;
    return v96;
}
pub(crate) unsafe fn temari_spc_prefix_continuation_2bb7a0(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v6
        .wrapping_add(18446744073645526060 as u64);
    let mut v30: u64 = v29.wrapping_add(v20);
    let mut v31: u64 = prefix_read_sized::<1>(ctx, v30);
    let mut v32: u64 = v31 & (255 as u64);
    let mut v33: u64 = v32 ^ (52 as u64);
    let mut v34: u64 = v33.wrapping_mul(3 as u64);
    let mut v35: u64 = v34 ^ (4 as u64);
    let mut v36: u64 = v35 << 1 as u64;
    let mut v37: u64 = v34 & (768 as u64);
    let mut v38: u64 = v36 & (254 as u64);
    let mut v39: u64 = v38 | v37;
    let mut v40: u64 = (12 as u64)
        .wrapping_sub(v36);
    let mut v41: u64 = v40 | (243 as u64);
    let mut v42: u64 = v35.wrapping_add(1 as u64);
    let mut v43: u64 = v42 & (7 as u64);
    let mut v44: u64 = v41.wrapping_add(v43);
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_add(63u32);
    let mut v47: u32 = v46 & 255u32;
    let mut v48: u32 = v47 ^ 4275462001u32;
    let mut v49: u32 = v46 << 1 as u64;
    let mut v50: u32 = v49 & 158u32;
    let mut v51: u32 = v50 ^ 28u32;
    let mut v52: u32 = v51.wrapping_add(v48);
    let mut v53: u32 = v52.wrapping_mul(5621u32);
    let mut v54: u64 = v6.wrapping_add(1 as u64);
    let mut v55: u8 = v31 as u8;
    let mut v56: u8 = (v55 as u64 >> 3 as u64) as u8;
    let mut v57: u8 = v56 ^ 6u8;
    let mut v58: u8 = v57.wrapping_mul(3u8);
    let mut v59: u8 = v58.wrapping_add(5u8);
    let mut v60: u8 = v59 & 7u8;
    let mut v61: u32 = v60 as u32;
    let mut v62: u32 = v61 ^ 1801124767u32;
    let mut v63: u8 = v60 << 1 as u64;
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v62.wrapping_add(v64);
    let mut v66: u32 = v65.wrapping_mul(5621u32);
    let mut v67: u32 = v53.wrapping_add(2278307008u32);
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = v18.wrapping_mul(v68);
    let mut v70: u64 = v69 >> 44 as u64;
    let mut v71: u32 = v70 as u32;
    let mut v72: u32 = v71.wrapping_mul(4294961144u32);
    let mut v73: u32 = v72.wrapping_add(v67);
    let mut v74: u64 = v73 as u64;
    let mut v75: u32 = v66.wrapping_add(3423603760u32);
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = v18.wrapping_mul(v76);
    let mut v78: u64 = v77 >> 44 as u64;
    let mut v79: u32 = v78 as u32;
    let mut v80: u32 = v79.wrapping_mul(4294961144u32);
    let mut v81: u32 = v80.wrapping_add(v75);
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = v4.wrapping_add(v74);
    let mut v84: u64 = prefix_read_sized::<1>(ctx, v83);
    let mut v85: u64 = v4.wrapping_add(v82);
    let mut v86: u64 = prefix_read_sized::<1>(ctx, v85);
    let mut v87: u64 = v86 ^ v84;
    let mut v88: u64 = v87 & (255 as u64);
    let mut v89: u64 = v88 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v83, v89);
    let mut v91: u8 = ((v6 == (64025683 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v92: u64 = (if v91 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v91 as u64;
    let mut v94: u64 = v22.wrapping_add(v93);
    let mut v95: u64 = (if v91 as i32 != 0 {
        4294967292 as u64
    } else {
        4294967290 as u64
    }) as u64;
    let mut v96: u64 = v95.wrapping_add(v22);
    let mut v97: u64 = v96 & (4294967295 as u64);
    let mut v98: u64 = v94 << 32 as u64;
    let mut v99: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v100: u64 = (v98 as i64 >> 30 as u64)
        as u64;
    let mut v101: u64 = v100.wrapping_add(v99);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 << 32 as u64;
    let mut v104: u64 = (v103 as i64 >> 32 as u64)
        as u64;
    let mut v105: u64 = v104.wrapping_add(v26);
    let mut v106: u8 = ((v105 < v104) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v107: u64 = v26 ^ v104;
    let mut v108: u64 = v107
        ^ (18446744073709551615 as u64);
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
    *p0 = v105;
    *v0 = v39;
    *v1 = v99;
    *v2 = v92;
    *v3 = v4;
    *v5 = v54;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v97;
    *v23 = v24;
    *v25 = v26;
    let mut v135: u8 = v118 << 2 as u64;
    let mut v136: u8 = v135 & 4u8;
    let mut v137: u8 = v106;
    let mut v138: u8 = v136 | v137;
    let mut v139: u8 = v138 ^ 4u8;
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = (if v111 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v142: u64 = v105 >> 56 as u64;
    let mut v143: u64 = v142 & (128 as u64);
    let mut v144: u64 = v110 >> 52 as u64;
    let mut v145: u64 = v144 & (2048 as u64);
    let mut v146: u64 = v143 | v141;
    let mut v147: u64 = v146 | v145;
    let mut v148: u64 = v147 | v140;
    *v27 = v148;
    *v28 = 2245 as u64;
    let mut v151: u64 = v105.wrapping_sub(p1);
    return v151;
}
pub(crate) unsafe fn temari_spc_prefix_continuation_2bb890(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551304 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v23 << 32 as u64;
    let mut v33: u64 = v23.wrapping_add(6 as u64);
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
    let mut v41: u64 = v40.wrapping_add(v17);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = v17 ^ v40;
    let mut v44: u64 = v43
        ^ (18446744073709551615 as u64);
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
    *p0 = v41;
    *v0 = v1;
    *v2 = v35;
    *v3 = v4;
    *v5 = v31;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v34;
    *v24 = v25;
    *v26 = v27;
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
    *v28 = v85;
    *v29 = 2245 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_continuation_2bdd0b(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551536 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v16
        .wrapping_add(1263253055 as u64);
    let mut v32: u64 = v31.wrapping_sub(v30);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709550152 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v24 ^ (2908239575 as u64);
    let mut v37: u64 = v14
        .wrapping_add(331024677 as u64);
    let mut v38: u64 = v37.wrapping_add(v36);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<4>(ctx, v40, v39);
    let mut v42: u64 = v22 << 32 as u64;
    let mut v43: u64 = v22.wrapping_add(13 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v46: u64 = (v42 as i64 >> 30 as u64)
        as u64;
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(2874635 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v51) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073706676980 as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v51;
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
    let mut v66: u64 = p1
        .wrapping_add(2874736 as u64);
    let mut v67: u64 = v52.wrapping_sub(p1);
    *p0 = v50;
    *v0 = v1;
    *v2 = v52;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = 2859588109 as u64;
    *v15 = v45;
    *v17 = v66;
    *v18 = 50 as u64;
    *v19 = v20;
    *v21 = v44;
    *v23 = 171865896 as u64;
    *v25 = v26;
    let mut v84: u8 = v65 << 2 as u64;
    let mut v85: u8 = v84 & 4u8;
    let mut v86: u8 = v53;
    let mut v87: u8 = v85 | v86;
    let mut v88: u8 = v87 ^ 4u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v91: u64 = v52 >> 56 as u64;
    let mut v92: u64 = v91 & (128 as u64);
    let mut v93: u64 = v57 >> 52 as u64;
    let mut v94: u64 = v93 & (2048 as u64);
    let mut v95: u64 = v92 | v90;
    let mut v96: u64 = v95 | v94;
    let mut v97: u64 = v96 | v89;
    *v27 = v97;
    *v28 = 2245 as u64;
    return v67;
}
pub(crate) unsafe fn temari_spc_prefix_continuation_2bdd70(ctx: *mut super::prefix_context, 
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u32 = v22 as u32;
    let mut v27: u32 = v26.wrapping_mul(5621u32);
    let mut v28: u32 = v27.wrapping_add(341468642u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v10.wrapping_mul(v29);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v35);
    prefix_write_sized::<1>(ctx, v38, 50 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v41: u64 = v40
        .wrapping_add(5163 as u64);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u32 = v42 as u32;
    let mut v44: u64 = v22 & (1 as u64);
    let mut v45: u8 = ((v44 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u32 = v16 as u32;
    let mut v47: u32 = if v45 as i32 != 0 { v46 } else { v43 };
    let mut v48: u32 = v47 & 255u32;
    let mut v49: u64 = v48 as u64;
    prefix_write_sized::<1>(ctx, v38, v49);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v52: u64 = v51
        .wrapping_add(4632 as u64);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u32 = v53 as u32;
    let mut v55: u64 = v22 & (2 as u64);
    let mut v56: u8 = ((v55 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u32 = if v56 as i32 != 0 { v46 } else { v54 };
    let mut v58: u32 = v26.wrapping_add(4123101400u32);
    let mut v59: u64 = v58 as u64;
    let mut v60: u32 = v57 ^ v47;
    let mut v61: u32 = v60 & 255u32;
    let mut v62: u32 = v61 ^ 50u32;
    let mut v63: u64 = v62 as u64;
    prefix_write_sized::<1>(ctx, v38, v63);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v66: u64 = v65
        .wrapping_add(4101 as u64);
    let mut v67: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u64 = v22 & (4 as u64);
    let mut v70: u8 = ((v69 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v71: u32 = if v70 as i32 != 0 { v46 } else { v68 };
    let mut v72: u32 = v71 ^ v60;
    let mut v73: u32 = v72 & 255u32;
    let mut v74: u64 = v73 as u64;
    prefix_write_sized::<1>(ctx, v38, v74);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v77: u64 = v76
        .wrapping_add(3570 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u32 = v78 as u32;
    let mut v80: u32 = v58 & 8u32;
    let mut v81: u8 = ((v80 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v82: u32 = if v81 as i32 != 0 { v46 } else { v79 };
    let mut v83: u32 = v82 ^ v72;
    let mut v84: u32 = v83 & 255u32;
    let mut v85: u32 = v84 ^ 50u32;
    let mut v86: u64 = v85 as u64;
    prefix_write_sized::<1>(ctx, v38, v86);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v89: u64 = v88
        .wrapping_add(3039 as u64);
    let mut v90: u64 = prefix_read_sized::<1>(ctx, v89);
    let mut v91: u32 = v90 as u32;
    let mut v92: u32 = v58 & 16u32;
    let mut v93: u8 = ((v92 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v94: u32 = if v93 as i32 != 0 { v46 } else { v91 };
    let mut v95: u32 = v94 ^ v83;
    let mut v96: u32 = v95 & 255u32;
    let mut v97: u64 = v96 as u64;
    prefix_write_sized::<1>(ctx, v38, v97);
    let mut v99: u32 = v58 & 32u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v103: u64 = v102
        .wrapping_add(2508 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u8 = ((v99 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v107: u32 = if v106 as i32 != 0 { v46 } else { v105 };
    let mut v108: u32 = v107 ^ v95;
    let mut v109: u32 = v108 & 255u32;
    let mut v110: u32 = v109 ^ 50u32;
    let mut v111: u64 = v110 as u64;
    prefix_write_sized::<1>(ctx, v38, v111);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v114: u64 = v113
        .wrapping_add(1977 as u64);
    let mut v115: u64 = prefix_read_sized::<1>(ctx, v114);
    let mut v116: u32 = v115 as u32;
    let mut v117: u8 = v58 as u8;
    let mut v118: u8 = v117 & 64u8;
    let mut v119: u8 = ((v118 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v120: u32 = if v119 as i32 != 0 { v46 } else { v116 };
    let mut v121: u32 = v120 ^ v108;
    let mut v122: u32 = v121 & 255u32;
    let mut v123: u64 = v122 as u64;
    prefix_write_sized::<1>(ctx, v38, v123);
    let mut v125: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v126: u64 = v125
        .wrapping_add(1446 as u64);
    let mut v127: u64 = prefix_read_sized::<1>(ctx, v126);
    let mut v128: u32 = v127 as u32;
    let mut v129: u8 = (((v117 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v130: u32 = if v129 as i32 != 0 { v128 } else { v46 };
    let mut v131: u32 = v130 ^ v121;
    let mut v132: u32 = v131 & 255u32;
    let mut v133: u32 = v132 ^ 50u32;
    let mut v134: u64 = v133 as u64;
    prefix_write_sized::<1>(ctx, v38, v134);
    let mut v136: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v137: u64 = v136.wrapping_add(v35);
    let mut v138: u64 = prefix_read_sized::<1>(ctx, v137);
    let mut v139: u32 = v138 as u32;
    let mut v140: u32 = v139 & 255u32;
    let mut v141: u32 = v140 ^ 4246683469u32;
    let mut v142: u32 = v139 << 1 as u64;
    let mut v143: u32 = v142 & 254u32;
    let mut v144: u32 = v143 ^ 100u32;
    let mut v145: u32 = v144.wrapping_add(v141);
    let mut v146: u32 = v145.wrapping_mul(5621u32);
    let mut v147: u32 = v146.wrapping_add(846364729u32);
    let mut v148: u64 = v147 as u64;
    let mut v149: u64 = v10.wrapping_mul(v148);
    let mut v150: u64 = v149 >> 44 as u64;
    let mut v151: u32 = v150 as u32;
    let mut v152: u32 = v151.wrapping_mul(4294961144u32);
    let mut v153: u32 = v152.wrapping_add(v147);
    let mut v154: u64 = v153 as u64;
    let mut v155: u64 = v22 << 1 as u64;
    let mut v156: u64 = v155
        .wrapping_add(48 as u64);
    let mut v157: u64 = v156 & (100 as u64);
    let mut v158: u64 = v22
        .wrapping_add(10 as u64);
    let mut v159: u64 = v158.wrapping_sub(v157);
    let mut v160: u64 = v136.wrapping_add(v154);
    let mut v161: u64 = v159 & (255 as u64);
    prefix_write_sized::<1>(ctx, v160, v161);
    let mut v163: u64 = v22 & (4294967295 as u64);
    let mut v164: u8 = ((v163 == (171866151 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v165: u64 = v22.wrapping_add(1 as u64);
    let mut v166: u64 = v165 & (4294967295 as u64);
    let mut v167: u64 = v22 & (4294967040 as u64);
    let mut v168: u64 = v161 | v167;
    let mut v169: u64 = v155 & (4294967040 as u64);
    let mut v170: u64 = v157 | v169;
    let mut v171: u32 = (if v164 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v172: u64 = v171 as u64;
    let mut v173: u64 = v164 as u64;
    let mut v174: u32 = v20 as u32;
    let mut v175: u64 = v20.wrapping_add(v173);
    let mut v176: u32 = v174.wrapping_sub(v171);
    let mut v177: u64 = v176 as u64;
    let mut v178: u64 = v175 << 32 as u64;
    let mut v179: u64 = (v178 as i64 >> 30 as u64)
        as u64;
    let mut v180: u64 = v179.wrapping_add(v12);
    let mut v181: u64 = prefix_read_sized::<4>(ctx, v180);
    let mut v182: u64 = v181 << 32 as u64;
    let mut v183: u64 = (v182 as i64 >> 32 as u64)
        as u64;
    let mut v184: u64 = v183.wrapping_add(v14);
    let mut v185: u8 = ((v184 < v183) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v186: u64 = v14 ^ v183;
    let mut v187: u64 = v186
        ^ (18446744073709551615 as u64);
    let mut v188: u64 = v184 ^ v183;
    let mut v189: u64 = v188 & v187;
    let mut v190: u8 = ((v184 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v191: u8 = v184 as u8;
    let mut v192: u8 = (v191 as u64 >> 4 as u64)
        as u8;
    let mut v193: u8 = v192 ^ v191;
    let mut v194: u8 = (v193 as u64 >> 2 as u64)
        as u8;
    let mut v195: u8 = v194 ^ v193;
    let mut v196: u8 = (v195 as u64 >> 1 as u64)
        as u8;
    let mut v197: u8 = v196 ^ v195;
    *p0 = v184;
    *v0 = v168;
    *v1 = v172;
    *v2 = v170;
    *v3 = v35;
    *v4 = v101;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v177;
    *v21 = v166;
    *v23 = v59;
    let mut v214: u8 = v197 << 2 as u64;
    let mut v215: u8 = v214 & 4u8;
    let mut v216: u8 = v185;
    let mut v217: u8 = v215 | v216;
    let mut v218: u8 = v217 ^ 4u8;
    let mut v219: u64 = v218 as u64;
    let mut v220: u64 = (if v190 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v221: u64 = v184 >> 56 as u64;
    let mut v222: u64 = v221 & (128 as u64);
    let mut v223: u64 = v189 >> 52 as u64;
    let mut v224: u64 = v223 & (2048 as u64);
    let mut v225: u64 = v222 | v220;
    let mut v226: u64 = v225 | v224;
    let mut v227: u64 = v226 | v219;
    *v24 = v227;
    *v25 = 2245 as u64;
    let mut v230: u64 = v184.wrapping_sub(p1);
    return v230;
}
