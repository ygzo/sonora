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
pub(crate) unsafe fn temari_spc_key_setup_2f9420(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3118115 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9423(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v6 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 62u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v0 << 2 as u64;
    let mut v38: u64 = v8.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v28
        & (18446744073709551392 as u64);
    let mut v45: u8 = v44 as u8;
    let mut v46: u64 = v28 << 1 as u64;
    let mut v47: u64 = v46 & (4294966848 as u64);
    let mut v48: u8 = v47 as u8;
    let mut v49: u8 = v45.wrapping_sub(v48);
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 | v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = ((v45 as i32 == v48 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = (((v45 as i32) < v48 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = v43 & (255 as u64);
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v58;
    *v7 = v41;
    *v61 = v47;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v44;
    let mut v78: u8 = v55 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v57;
    let mut v81: u8 = v79 | v80;
    let mut v82: u8 = v81 ^ 4u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u8 = v49 & 128u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v84 | v86;
    let mut v88: u64 = v87 | v83;
    *v60 = v88;
    *v59 = 2245 as u64;
    let mut v91: u64 = (if v56 as i32 != 0 {
        3118192 as u64
    } else {
        3118167 as u64
    }) as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9457(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
    *v7 = v8;
    *v9 = v33;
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
    return 3118195 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9470(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3118195 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9473(ctx: *mut super::prefix_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
    let mut v27: u32 = v4 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 62u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v0 << 2 as u64;
    let mut v36: u64 = v6.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v20 & (4294967104 as u64);
    let mut v43: u8 = v42 as u8;
    let mut v44: u64 = v42 << 1 as u64;
    let mut v45: u8 = v44 as u8;
    let mut v46: u8 = v43.wrapping_sub(v45);
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 | v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = ((v43 as i32 == v45 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u8 = v46 & v45;
    let mut v55: u8 = (((v43 as i32) < v45 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v44 & (4294966912 as u64);
    let mut v57: u64 = v41 & (255 as u64);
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
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v61 = v56;
    *v1 = v2;
    *v3 = v57;
    *v5 = v39;
    *v60 = v42;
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
    let mut v78: u8 = v52 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v55;
    let mut v81: u8 = v79 | v80;
    let mut v82: u8 = v81 ^ 4u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v53 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u8 = v46 & 128u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u8 = (v54 as u64 >> 7 as u64) as u8;
    let mut v88: u64 = v87 as u64;
    let mut v89: u64 = v88 << 11 as u64;
    let mut v90: u64 = v84 | v86;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v83;
    *v59 = v92;
    *v58 = 2245 as u64;
    let mut v95: u64 = (if v53 as i32 != 0 {
        3118272 as u64
    } else {
        3118249 as u64
    }) as u64;
    return v95;
}
pub(crate) unsafe fn temari_spc_key_setup_2f94a9(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
    *v7 = v8;
    *v9 = v33;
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
    return 3118275 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f94c0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3118275 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f94c3(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v6 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 62u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u8 = v22 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = v46 ^ v45;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = ((v45 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v44 & (255 as u64);
    let mut v54: u64 = v34 as u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v53;
    *v7 = v42;
    *v57 = v54;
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
    let mut v74: u8 = v51 << 2 as u64;
    let mut v75: u8 = v74 & 4u8;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v22 & (128 as u64);
    let mut v80: u64 = v78 | v79;
    let mut v81: u64 = v80 | v77;
    *v56 = v81;
    *v55 = 2245 as u64;
    let mut v84: u8 = (((v45 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u64 = (if v84 as i32 != 0 {
        3117248 as u64
    } else {
        3118323 as u64
    }) as u64;
    return v85;
}
pub(crate) unsafe fn temari_spc_key_setup_2f94f3(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3117264 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f94fe(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551048 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24 ^ 50u32;
    let mut v26: u32 = v25 << 1 as u64;
    let mut v27: u32 = v26 & 78u32;
    let mut v28: u32 = v25.wrapping_add(1237866023u32);
    let mut v29: u32 = v28.wrapping_sub(v27);
    let mut v30: u32 = v13 as u32;
    let mut v31: u32 = v30 ^ 50u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 292u32;
    let mut v34: u32 = v31.wrapping_sub(v33);
    let mut v35: u32 = v11 as u32;
    let mut v36: u32 = v35 ^ 50u32;
    let mut v37: u32 = v36 << 1 as u64;
    let mut v38: u32 = v37 & 186u32;
    let mut v39: u32 = v36.wrapping_sub(v38);
    let mut v40: u32 = v34 << 16 as u64;
    let mut v41: u32 = v40.wrapping_add(4002545664u32);
    let mut v42: u32 = v41 ^ 4002545664u32;
    let mut v43: u32 = v42 << 1 as u64;
    let mut v44: u32 = v43 & 651821056u32;
    let mut v45: u32 = v42.wrapping_add(325961504u32);
    let mut v46: u32 = v45.wrapping_sub(v44);
    let mut v47: u32 = v39 << 8 as u64;
    let mut v48: u32 = v47.wrapping_add(22109440u32);
    let mut v49: u32 = v48 ^ 22109440u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 4142179328u32;
    let mut v52: u32 = v49.wrapping_add(2071089863u32);
    let mut v53: u32 = v52.wrapping_sub(v51);
    let mut v54: u32 = v46 ^ 325961504u32;
    let mut v55: u32 = v53 ^ 2071089863u32;
    let mut v56: u32 = v54 | v55;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 2258224642u32;
    let mut v59: u32 = v56.wrapping_add(1129112321u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v60 ^ 1129112321u32;
    let mut v62: u32 = v29 ^ 1237866023u32;
    let mut v63: u32 = v61 | v62;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 1824250u32;
    let mut v66: u32 = v63.wrapping_sub(v65);
    let mut v67: u32 = v66 << 8 as u64;
    let mut v68: u32 = v67.wrapping_add(2380987648u32);
    let mut v69: u32 = v68 ^ 2380987648u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 110984704u32;
    let mut v72: u32 = v69.wrapping_add(55492528u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u32 = v75 as u32;
    let mut v77: u32 = v76 ^ 50u32;
    let mut v78: u32 = v73 ^ 55492528u32;
    let mut v79: u32 = v78 | v77;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<8>(ctx, v81, v80);
    let mut v83: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u32 = v84 as u32;
    let mut v86: u32 = v85 ^ 50u32;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 38u32;
    let mut v89: u32 = v86.wrapping_sub(v88);
    let mut v90: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v90);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 ^ 50u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 80u32;
    let mut v96: u32 = v93.wrapping_sub(v95);
    let mut v97: u32 = v96 << 16 as u64;
    let mut v98: u32 = v97.wrapping_add(2066219008u32);
    let mut v99: u32 = v98 ^ 2066219008u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v100 & 1665138688u32;
    let mut v102: u32 = v99.wrapping_add(832615082u32);
    let mut v103: u32 = v102.wrapping_sub(v101);
    let mut v104: u32 = v89 << 8 as u64;
    let mut v105: u32 = v104.wrapping_add(2053182208u32);
    let mut v106: u32 = v105 ^ 2053182208u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 333025792u32;
    let mut v109: u32 = v106.wrapping_add(166513083u32);
    let mut v110: u32 = v109.wrapping_sub(v108);
    let mut v111: u32 = v103 ^ 832615082u32;
    let mut v112: u32 = v110 ^ 166513083u32;
    let mut v113: u32 = v111 | v112;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 1847494370u32;
    let mut v116: u32 = v113.wrapping_add(923747185u32);
    let mut v117: u32 = v116.wrapping_sub(v115);
    let mut v118: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = v120 ^ 50u32;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 334u32;
    let mut v124: u32 = v121.wrapping_add(834800551u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u32 = v117 ^ 923747185u32;
    let mut v127: u32 = v125 ^ 834800551u32;
    let mut v128: u32 = v126 | v127;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 7264276u32;
    let mut v131: u32 = v128.wrapping_sub(v130);
    let mut v132: u32 = v131 << 8 as u64;
    let mut v133: u32 = v132.wrapping_add(3077310976u32);
    let mut v134: u32 = v133 ^ 3077310976u32;
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 1854485504u32;
    let mut v137: u32 = v134.wrapping_add(927242791u32);
    let mut v138: u32 = v137.wrapping_sub(v136);
    let mut v139: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v140: u64 = prefix_read_sized::<8>(ctx, v139);
    let mut v141: u64 = v140
        .wrapping_add(759 as u64);
    let mut v142: u64 = prefix_read_sized::<1>(ctx, v141);
    let mut v143: u32 = v138 ^ 927242791u32;
    let mut v144: u32 = v143 | v127;
    let mut v145: u64 = v144 as u64;
    let mut v146: u64 = v7
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v146, v145);
    let mut v148: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v149: u64 = prefix_read_sized::<8>(ctx, v148);
    let mut v150: u32 = v149 as u32;
    let mut v151: u32 = v150 ^ 50u32;
    let mut v152: u32 = v151 << 1 as u64;
    let mut v153: u32 = v152 & 65510u32;
    let mut v154: u32 = v151.wrapping_sub(v153);
    let mut v155: u32 = v154 << 16 as u64;
    let mut v156: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u32 = v157 as u32;
    let mut v159: u32 = v158 ^ 50u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 16777202u32;
    let mut v162: u32 = v159.wrapping_sub(v161);
    let mut v163: u32 = v162 << 8 as u64;
    let mut v164: u32 = v155.wrapping_add(1408434176u32);
    let mut v165: u32 = v164 ^ 1408434176u32;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 343801856u32;
    let mut v168: u32 = v165.wrapping_add(171937814u32);
    let mut v169: u32 = v168.wrapping_sub(v167);
    let mut v170: u32 = v163.wrapping_add(1696594176u32);
    let mut v171: u32 = v170 ^ 1696594176u32;
    let mut v172: u32 = v171 << 1 as u64;
    let mut v173: u32 = v172 & 2007691264u32;
    let mut v174: u32 = v171.wrapping_add(1003845754u32);
    let mut v175: u32 = v174.wrapping_sub(v173);
    let mut v176: u64 = v0
        .wrapping_add(4294967294 as u64);
    let mut v177: u64 = v176 & (4294967295 as u64);
    let mut v178: u32 = v169 ^ 171937814u32;
    let mut v179: u32 = v175 ^ 1003845754u32;
    let mut v180: u32 = v179 | v178;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 2765810340u32;
    let mut v183: u32 = v180.wrapping_add(1382905170u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v186: u64 = prefix_read_sized::<8>(ctx, v185);
    let mut v187: u32 = v186 as u32;
    let mut v188: u32 = v187 ^ 50u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 298u32;
    let mut v191: u32 = v188.wrapping_add(1125756565u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v194: u64 = prefix_read_sized::<8>(ctx, v193);
    let mut v195: u64 = v194
        .wrapping_add(539 as u64);
    let mut v196: u64 = prefix_read_sized::<1>(ctx, v195);
    let mut v197: u32 = v196 as u32;
    let mut v198: u32 = v197 & 255u32;
    let mut v199: u32 = v184 ^ 1382905170u32;
    let mut v200: u32 = v192 ^ 1125756565u32;
    let mut v201: u32 = v199 | v200;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 14140972u32;
    let mut v204: u32 = v201.wrapping_sub(v203);
    let mut v205: u32 = v204 << 8 as u64;
    let mut v206: u32 = v205.wrapping_add(3957528064u32);
    let mut v207: u32 = v206 ^ 3957528064u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 3285438976u32;
    let mut v210: u32 = v207.wrapping_add(1642719740u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v213: u64 = prefix_read_sized::<8>(ctx, v212);
    let mut v214: u64 = v213 & (4294967295 as u64);
    let mut v215: u64 = v214 ^ (50 as u64);
    let mut v216: u64 = v215 << 1 as u64;
    let mut v217: u64 = v216 & (366 as u64);
    let mut v218: u64 = v215.wrapping_sub(v217);
    let mut v219: u32 = v218 as u32;
    let mut v220: u32 = v219.wrapping_add(339730359u32);
    let mut v221: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v222: u64 = prefix_read_sized::<8>(ctx, v221);
    let mut v223: u64 = v222
        .wrapping_add(1214 as u64);
    let mut v224: u64 = prefix_read_sized::<1>(ctx, v223);
    let mut v225: u64 = v224 & (255 as u64);
    prefix_write_sized::<8>(ctx, v212, v225);
    let mut v227: u32 = v211 ^ 1642719740u32;
    let mut v228: u32 = v220 ^ 339730359u32;
    let mut v229: u32 = v227 | v228;
    let mut v230: u64 = v229 as u64;
    let mut v231: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v232: u64 = prefix_read_sized::<8>(ctx, v231);
    let mut v233: u32 = v232 as u32;
    let mut v234: u32 = v233 ^ 50u32;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 6u32;
    let mut v237: u32 = v234.wrapping_sub(v236);
    let mut v238: u32 = v237 << 16 as u64;
    let mut v239: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v240: u64 = prefix_read_sized::<8>(ctx, v239);
    let mut v241: u32 = v240 as u32;
    let mut v242: u32 = v241 ^ 50u32;
    let mut v243: u32 = v242 << 1 as u64;
    let mut v244: u32 = v243 & 140u32;
    let mut v245: u32 = v242.wrapping_sub(v244);
    let mut v246: u32 = v245 << 8 as u64;
    let mut v247: u32 = v238.wrapping_add(2080571392u32);
    let mut v248: u32 = v247 ^ 2080571392u32;
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249 & 2585001984u32;
    let mut v251: u32 = v248.wrapping_add(1292554430u32);
    let mut v252: u32 = v251.wrapping_sub(v250);
    let mut v253: u32 = v246.wrapping_add(2631026176u32);
    let mut v254: u32 = v253 ^ 2631026176u32;
    let mut v255: u32 = v254 << 1 as u64;
    let mut v256: u32 = v255 & 547953152u32;
    let mut v257: u32 = v254.wrapping_add(273976638u32);
    let mut v258: u32 = v257.wrapping_sub(v256);
    let mut v259: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v260: u64 = prefix_read_sized::<8>(ctx, v259);
    let mut v261: u64 = v260
        .wrapping_add(4643 as u64);
    let mut v262: u64 = prefix_read_sized::<1>(ctx, v261);
    let mut v263: u32 = v262 as u32;
    let mut v264: u32 = v263 & 255u32;
    let mut v265: u32 = v252 ^ 1292554430u32;
    let mut v266: u32 = v258 ^ 273976638u32;
    let mut v267: u32 = v266 | v265;
    let mut v268: u32 = v267 << 1 as u64;
    let mut v269: u32 = v268 & 3113018346u32;
    let mut v270: u32 = v267.wrapping_add(1556509173u32);
    let mut v271: u32 = v270.wrapping_sub(v269);
    let mut v272: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v273: u64 = prefix_read_sized::<8>(ctx, v272);
    let mut v274: u32 = v273 as u32;
    let mut v275: u32 = v274 ^ 50u32;
    let mut v276: u32 = v275 << 1 as u64;
    let mut v277: u32 = v276 & 164u32;
    let mut v278: u32 = v275.wrapping_add(517796434u32);
    let mut v279: u32 = v278.wrapping_sub(v277);
    let mut v280: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v281: u64 = prefix_read_sized::<8>(ctx, v280);
    let mut v282: u64 = v281
        .wrapping_add(1328 as u64);
    let mut v283: u64 = prefix_read_sized::<1>(ctx, v282);
    let mut v284: u32 = v283 as u32;
    let mut v285: u32 = v284 & 255u32;
    let mut v286: u32 = v271 ^ 1556509173u32;
    let mut v287: u32 = v279 ^ 517796434u32;
    let mut v288: u32 = v286 | v287;
    let mut v289: u32 = v288 << 1 as u64;
    let mut v290: u32 = v289 & 8410986u32;
    let mut v291: u32 = v288.wrapping_sub(v290);
    let mut v292: u32 = v291 << 8 as u64;
    let mut v293: u32 = v292.wrapping_add(3224089856u32);
    let mut v294: u32 = v293 ^ 3224089856u32;
    let mut v295: u32 = v294 << 1 as u64;
    let mut v296: u32 = v295 & 208652288u32;
    let mut v297: u32 = v294.wrapping_add(104326334u32);
    let mut v298: u32 = v297.wrapping_sub(v296);
    let mut v299: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v300: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v301: u32 = v300 as u32;
    let mut v302: u32 = v301 ^ 50u32;
    let mut v303: u32 = v302 << 1 as u64;
    let mut v304: u32 = v303 & 190u32;
    let mut v305: u32 = v302.wrapping_add(1053284959u32);
    let mut v306: u32 = v305.wrapping_sub(v304);
    let mut v307: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v308: u64 = prefix_read_sized::<8>(ctx, v307);
    let mut v309: u64 = v308
        .wrapping_add(3376 as u64);
    let mut v310: u64 = prefix_read_sized::<1>(ctx, v309);
    let mut v311: u32 = v310 as u32;
    let mut v312: u32 = v311 & 255u32;
    let mut v313: u32 = v298 ^ 104326334u32;
    let mut v314: u32 = v306 ^ 1053284959u32;
    let mut v315: u32 = v313 | v314;
    let mut v316: u64 = v315 as u64;
    let mut v317: u32 = v312 ^ 50u32;
    let mut v318: u32 = v317 << 1 as u64;
    let mut v319: u32 = v318 & 150u32;
    let mut v320: u32 = v317.wrapping_add(2096006731u32);
    let mut v321: u32 = v320.wrapping_sub(v319);
    let mut v322: u32 = v285 ^ 50u32;
    let mut v323: u32 = v322 << 1 as u64;
    let mut v324: u32 = v323 & 228u32;
    let mut v325: u32 = v322.wrapping_sub(v324);
    let mut v326: u32 = v325 << 16 as u64;
    let mut v327: u32 = v264 ^ 50u32;
    let mut v328: u32 = v327 << 1 as u64;
    let mut v329: u32 = v328 & 66u32;
    let mut v330: u32 = v327.wrapping_sub(v329);
    let mut v331: u32 = v330 << 8 as u64;
    let mut v332: u32 = v326.wrapping_add(1399980032u32);
    let mut v333: u32 = v332 ^ 1399980032u32;
    let mut v334: u32 = v333 << 1 as u64;
    let mut v335: u32 = v334 & 1378091008u32;
    let mut v336: u32 = v333.wrapping_add(689047211u32);
    let mut v337: u32 = v336.wrapping_sub(v335);
    let mut v338: u32 = v331.wrapping_add(3785695488u32);
    let mut v339: u32 = v338 ^ 3785695488u32;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 1927555584u32;
    let mut v342: u32 = v339.wrapping_add(2037519641u32);
    let mut v343: u32 = v342.wrapping_sub(v341);
    let mut v344: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v345: u64 = prefix_read_sized::<8>(ctx, v344);
    let mut v346: u64 = v345
        .wrapping_add(5902 as u64);
    let mut v347: u64 = prefix_read_sized::<1>(ctx, v346);
    let mut v348: u32 = v347 as u32;
    let mut v349: u32 = v348 & 255u32;
    let mut v350: u32 = v337 ^ 689047211u32;
    let mut v351: u32 = v343 ^ 2037519641u32;
    let mut v352: u32 = v350 | v351;
    let mut v353: u32 = v352 << 1 as u64;
    let mut v354: u32 = v353 & 1051327370u32;
    let mut v355: u32 = v352.wrapping_add(1599405509u32);
    let mut v356: u32 = v355.wrapping_sub(v354);
    let mut v357: u64 = v7
        .wrapping_add(18446744073709551008 as u64);
    let mut v358: u64 = prefix_read_sized::<8>(ctx, v357);
    let mut v359: u64 = v358
        .wrapping_add(2314 as u64);
    let mut v360: u64 = prefix_read_sized::<1>(ctx, v359);
    let mut v361: u64 = v360 & (255 as u64);
    let mut v362: u32 = v356 ^ 1599405509u32;
    let mut v363: u32 = v321 ^ 2096006731u32;
    let mut v364: u32 = v362 | v363;
    let mut v365: u32 = v364 << 1 as u64;
    let mut v366: u32 = v365 & 4350786u32;
    let mut v367: u32 = v364.wrapping_sub(v366);
    let mut v368: u32 = v367 << 8 as u64;
    let mut v369: u32 = v368.wrapping_add(2704384256u32);
    let mut v370: u32 = v369 ^ 2704384256u32;
    let mut v371: u32 = v370 << 1 as u64;
    let mut v372: u32 = v371 & 1236492288u32;
    let mut v373: u32 = v370.wrapping_add(618246160u32);
    let mut v374: u32 = v373.wrapping_sub(v372);
    let mut v375: u64 = v361 ^ (50 as u64);
    let mut v376: u64 = v375 << 1 as u64;
    let mut v377: u64 = v376 & (366 as u64);
    let mut v378: u64 = v375.wrapping_sub(v377);
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = v379.wrapping_add(2141247671u32);
    let mut v381: u32 = v374 ^ 618246160u32;
    let mut v382: u32 = v380 ^ 2141247671u32;
    let mut v383: u32 = v381 | v382;
    let mut v384: u64 = v383 as u64;
    let mut v385: u32 = v349 ^ 50u32;
    let mut v386: u32 = v385 << 1 as u64;
    let mut v387: u32 = v386 & 232u32;
    let mut v388: u8 = v142 as u8;
    let mut v389: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v388 as u64
    } else {
        (v388 as u64)
            << (6 as u64 & 7 as u64)
            | v388 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v390: u8 = v389 ^ 140u8;
    let mut v391: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v390 as u64
    } else {
        (v390 as u64)
            << (2 as u64 & 7 as u64)
            | v390 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v392: u32 = v385.wrapping_sub(v387);
    let mut v393: u32 = v391 as u32;
    let mut v394: u32 = v393 << 1 as u64;
    let mut v395: u32 = v394 & 16u32;
    let mut v396: u32 = v393.wrapping_sub(v395);
    let mut v397: u32 = v396 << 16 as u64;
    let mut v398: u32 = v397.wrapping_add(84410368u32);
    let mut v399: u32 = v398 ^ 84410368u32;
    let mut v400: u32 = v399 & 2101280768u32;
    let mut v401: u32 = v397 & 393216u32;
    let mut v402: u32 = v400 ^ v401;
    let mut v403: u64 = v308
        .wrapping_add(2610 as u64);
    let mut v404: u64 = prefix_read_sized::<1>(ctx, v403);
    let mut v405: u32 = v404 as u32;
    let mut v406: u32 = v405 & 255u32;
    let mut v407: u32 = v392 << 8 as u64;
    let mut v408: u32 = v399.wrapping_add(2100911524u32);
    let mut v409: u32 = v402 << 1 as u64;
    let mut v410: u32 = v408.wrapping_sub(v409);
    let mut v411: u32 = v407.wrapping_add(2062840832u32);
    let mut v412: u32 = v411 ^ 2062840832u32;
    let mut v413: u32 = v412 << 1 as u64;
    let mut v414: u32 = v413 & 458977280u32;
    let mut v415: u32 = v412.wrapping_add(1303230594u32);
    let mut v416: u32 = v415.wrapping_sub(v414);
    let mut v417: u64 = v281
        .wrapping_add(4734 as u64);
    let mut v418: u64 = prefix_read_sized::<1>(ctx, v417);
    let mut v419: u32 = v418 as u32;
    let mut v420: u32 = v419 & 255u32;
    let mut v421: u32 = v410 ^ 2100911524u32;
    let mut v422: u32 = v416 ^ 1303230594u32;
    let mut v423: u32 = v422 | v421;
    let mut v424: u32 = v423 << 1 as u64;
    let mut v425: u32 = v424 & 2499706470u32;
    let mut v426: u32 = v423.wrapping_add(1249853235u32);
    let mut v427: u32 = v426.wrapping_sub(v425);
    let mut v428: u32 = v420 ^ 50u32;
    let mut v429: u32 = v428 << 1 as u64;
    let mut v430: u32 = v429 & 74u32;
    let mut v431: u32 = v428.wrapping_add(366446885u32);
    let mut v432: u32 = v431.wrapping_sub(v430);
    let mut v433: u64 = v260
        .wrapping_add(2261 as u64);
    let mut v434: u64 = prefix_read_sized::<1>(ctx, v433);
    let mut v435: u32 = v434 as u32;
    let mut v436: u32 = v435 & 255u32;
    let mut v437: u32 = v427 ^ 1249853235u32;
    let mut v438: u32 = v432 ^ 366446885u32;
    let mut v439: u32 = v437 | v438;
    let mut v440: u32 = v439 << 1 as u64;
    let mut v441: u32 = v440 & 9045366u32;
    let mut v442: u32 = v439.wrapping_sub(v441);
    let mut v443: u32 = v442 << 8 as u64;
    let mut v444: u32 = v443.wrapping_add(1157806848u32);
    let mut v445: u32 = v444 ^ 1157806848u32;
    let mut v446: u32 = v445 << 1 as u64;
    let mut v447: u32 = v446 & 1556643840u32;
    let mut v448: u32 = v445.wrapping_add(778322118u32);
    let mut v449: u32 = v448.wrapping_sub(v447);
    let mut v450: u32 = v436 ^ 50u32;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 116u32;
    let mut v453: u32 = v450.wrapping_sub(v452);
    let mut v454: u32 = v453 << 16 as u64;
    let mut v455: u32 = v406 ^ 50u32;
    let mut v456: u32 = v455 << 1 as u64;
    let mut v457: u32 = v456 & 470u32;
    let mut v458: u32 = v455.wrapping_sub(v457);
    let mut v459: u32 = v458 << 8 as u64;
    let mut v460: u32 = v454.wrapping_add(3728343040u32);
    let mut v461: u32 = v460 ^ 3728343040u32;
    let mut v462: u32 = v461 << 1 as u64;
    let mut v463: u32 = v462 & 1941569536u32;
    let mut v464: u32 = v461.wrapping_add(970806595u32);
    let mut v465: u32 = v464.wrapping_sub(v463);
    let mut v466: u32 = v459.wrapping_add(3621579520u32);
    let mut v467: u32 = v466 ^ 3621579520u32;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 906668544u32;
    let mut v470: u32 = v467.wrapping_add(453334429u32);
    let mut v471: u32 = v470.wrapping_sub(v469);
    let mut v472: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    let mut v473: u64 = prefix_read_sized::<8>(ctx, v472);
    let mut v474: u64 = v473
        .wrapping_add(4294 as u64);
    let mut v475: u64 = prefix_read_sized::<1>(ctx, v474);
    let mut v476: u32 = v475 as u32;
    let mut v477: u32 = v476 & 255u32;
    let mut v478: u32 = v465 ^ 970806595u32;
    let mut v479: u32 = v471 ^ 453334429u32;
    let mut v480: u32 = v478 | v479;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 1781591358u32;
    let mut v483: u32 = v480.wrapping_add(890795679u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u32 = v477 ^ 50u32;
    let mut v486: u32 = v485 << 1 as u64;
    let mut v487: u32 = v486 & 294u32;
    let mut v488: u32 = v485.wrapping_add(1080743059u32);
    let mut v489: u32 = v488.wrapping_sub(v487);
    let mut v490: u64 = v260
        .wrapping_add(4112 as u64);
    let mut v491: u64 = prefix_read_sized::<1>(ctx, v490);
    let mut v492: u64 = v491 & (255 as u64);
    let mut v493: u32 = v484 ^ 890795679u32;
    let mut v494: u32 = v489 ^ 1080743059u32;
    let mut v495: u32 = v493 | v494;
    let mut v496: u32 = v495 << 1 as u64;
    let mut v497: u32 = v496 & 13933234u32;
    let mut v498: u32 = v495.wrapping_sub(v497);
    let mut v499: u32 = v498 << 8 as u64;
    let mut v500: u32 = v499.wrapping_add(1783453952u32);
    let mut v501: u32 = v500 ^ 1783453952u32;
    let mut v502: u32 = v501 << 1 as u64;
    let mut v503: u32 = v502 & 3926298112u32;
    let mut v504: u32 = v501.wrapping_add(1963149289u32);
    let mut v505: u32 = v504.wrapping_sub(v503);
    let mut v506: u64 = v492 ^ (50 as u64);
    let mut v507: u64 = v506 << 1 as u64;
    let mut v508: u64 = v507 & (296 as u64);
    let mut v509: u64 = v506.wrapping_sub(v508);
    let mut v510: u32 = v509 as u32;
    let mut v511: u32 = v510.wrapping_add(1644327316u32);
    let mut v512: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v513: u64 = prefix_read_sized::<8>(ctx, v512);
    let mut v514: u64 = v513
        .wrapping_add(4825 as u64);
    let mut v515: u64 = prefix_read_sized::<1>(ctx, v514);
    let mut v516: u32 = v515 as u32;
    let mut v517: u32 = v516 & 255u32;
    let mut v518: u32 = v505 ^ 1963149289u32;
    let mut v519: u32 = v511 ^ 1644327316u32;
    let mut v520: u32 = v518 | v519;
    let mut v521: u64 = v520 as u64;
    let mut v522: u32 = v517 ^ 50u32;
    let mut v523: u32 = v522 << 1 as u64;
    let mut v524: u32 = v523 & 504u32;
    let mut v525: u32 = v522.wrapping_add(331050492u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u64 = prefix_read_sized::<8>(ctx, v212);
    let mut v528: u32 = v527 as u32;
    let mut v529: u32 = v528 ^ 50u32;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 68u32;
    let mut v532: u32 = v529.wrapping_add(1690662946u32);
    let mut v533: u32 = v532.wrapping_sub(v531);
    let mut v534: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v535: u64 = prefix_read_sized::<8>(ctx, v534);
    let mut v536: u64 = v535
        .wrapping_add(4256 as u64);
    let mut v537: u64 = prefix_read_sized::<1>(ctx, v536);
    let mut v538: u32 = v537 as u32;
    let mut v539: u32 = v538 & 255u32;
    let mut v540: u32 = v449 ^ 778322118u32;
    let mut v541: u32 = v533 ^ 1690662946u32;
    let mut v542: u32 = v540 | v541;
    let mut v543: u64 = v542 as u64;
    let mut v544: u32 = v539 ^ 50u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 270u32;
    let mut v547: u32 = v544.wrapping_sub(v546);
    let mut v548: u32 = v547 << 8 as u64;
    let mut v549: u32 = v198 ^ 50u32;
    let mut v550: u32 = v549 << 1 as u64;
    let mut v551: u32 = v550 & 158u32;
    let mut v552: u32 = v549.wrapping_sub(v551);
    let mut v553: u32 = v552 << 16 as u64;
    let mut v554: u32 = v553.wrapping_add(1011810304u32);
    let mut v555: u32 = v554 ^ 1011810304u32;
    let mut v556: u32 = v555 << 1 as u64;
    let mut v557: u32 = v556 & 1831337984u32;
    let mut v558: u32 = v555.wrapping_add(1989454931u32);
    let mut v559: u32 = v558.wrapping_sub(v557);
    let mut v560: u32 = v548.wrapping_add(2330101504u32);
    let mut v561: u32 = v560 ^ 2330101504u32;
    let mut v562: u32 = v561 << 1 as u64;
    let mut v563: u32 = v562 & 490458112u32;
    let mut v564: u32 = v561.wrapping_add(1318970951u32);
    let mut v565: u32 = v564.wrapping_sub(v563);
    let mut v566: u64 = v260
        .wrapping_add(5796 as u64);
    let mut v567: u64 = prefix_read_sized::<1>(ctx, v566);
    let mut v568: u32 = v567 as u32;
    let mut v569: u32 = v568 & 255u32;
    let mut v570: u32 = v559 ^ 1989454931u32;
    let mut v571: u32 = v565 ^ 1318970951u32;
    let mut v572: u32 = v571 | v570;
    let mut v573: u32 = v572 << 1 as u64;
    let mut v574: u32 = v573 & 27624216u32;
    let mut v575: u32 = v572.wrapping_add(13812108u32);
    let mut v576: u32 = v575.wrapping_sub(v574);
    let mut v577: u64 = prefix_read_sized::<8>(ctx, v81);
    let mut v578: u64 = v577 << 1 as u64;
    let mut v579: u64 = v578 & (4294967294 as u64);
    let mut v580: u64 = v7
        .wrapping_add(18446744073709544504 as u64);
    prefix_write_sized::<4>(ctx, v580, v579);
    let mut v582: u32 = v576 ^ 13812108u32;
    let mut v583: u32 = v526 ^ 331050492u32;
    let mut v584: u32 = v582 | v583;
    let mut v585: u32 = v584 << 1 as u64;
    let mut v586: u32 = v585 & 12699048u32;
    let mut v587: u32 = v584.wrapping_sub(v586);
    let mut v588: u32 = v587 << 8 as u64;
    let mut v589: u32 = v588.wrapping_add(1625478144u32);
    let mut v590: u32 = v589 ^ 1625478144u32;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 591291904u32;
    let mut v593: u32 = v590.wrapping_add(295646198u32);
    let mut v594: u32 = v593.wrapping_sub(v592);
    let mut v595: u32 = v569 ^ 50u32;
    let mut v596: u32 = v595 << 1 as u64;
    let mut v597: u32 = v596 & 458u32;
    let mut v598: u32 = v595.wrapping_add(222906853u32);
    let mut v599: u32 = v598.wrapping_sub(v597);
    let mut v600: u64 = prefix_read_sized::<8>(ctx, v146);
    let mut v601: u64 = v600 << 1 as u64;
    let mut v602: u64 = v601 & (4294967294 as u64);
    let mut v603: u64 = v7
        .wrapping_add(18446744073709544512 as u64);
    prefix_write_sized::<4>(ctx, v603, v602);
    let mut v605: u32 = v594 ^ 295646198u32;
    let mut v606: u64 = v605 as u64;
    let mut v607: u32 = v599 ^ 222906853u32;
    let mut v608: u32 = v605 | v607;
    let mut v609: u64 = v608 as u64;
    let mut v610: u64 = v0 << 32 as u64;
    let mut v611: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v612: u64 = (v610 as i64 >> 30 as u64)
        as u64;
    let mut v613: u64 = v612.wrapping_add(v611);
    let mut v614: u64 = prefix_read_sized::<4>(ctx, v613);
    let mut v615: u64 = v614 << 32 as u64;
    let mut v616: u64 = (v615 as i64 >> 32 as u64)
        as u64;
    let mut v617: u64 = p1
        .wrapping_add(3118334 as u64);
    let mut v618: u64 = v616.wrapping_add(v617);
    let mut v619: u8 = ((v618 < v617) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v620: u64 = (18446744073706433281 as u64)
        .wrapping_sub(p1);
    let mut v621: u64 = v620 ^ v616;
    let mut v622: u64 = v618 ^ v617;
    let mut v623: u64 = v622 & v621;
    let mut v624: u8 = ((v618 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v625: u8 = v618 as u8;
    let mut v626: u8 = (v625 as u64 >> 4 as u64)
        as u8;
    let mut v627: u8 = v626 ^ v625;
    let mut v628: u8 = (v627 as u64 >> 2 as u64)
        as u8;
    let mut v629: u8 = v628 ^ v627;
    let mut v630: u8 = (v629 as u64 >> 1 as u64)
        as u8;
    let mut v631: u8 = v630 ^ v629;
    let mut v632: u64 = v7
        .wrapping_add(18446744073709544424 as u64);
    prefix_write_sized::<8>(ctx, v632, v230);
    let mut v634: u32 = v229 << 1 as u64;
    let mut v635: u64 = v634 as u64;
    let mut v636: u64 = v7
        .wrapping_add(18446744073709543032 as u64);
    prefix_write_sized::<4>(ctx, v636, v635);
    let mut v638: u64 = v7
        .wrapping_add(18446744073709544376 as u64);
    prefix_write_sized::<8>(ctx, v638, v316);
    let mut v640: u32 = v315 << 1 as u64;
    let mut v641: u64 = v640 as u64;
    let mut v642: u64 = v7
        .wrapping_add(18446744073709544520 as u64);
    prefix_write_sized::<4>(ctx, v642, v641);
    let mut v644: u64 = v7
        .wrapping_add(18446744073709544480 as u64);
    prefix_write_sized::<8>(ctx, v644, v384);
    let mut v646: u32 = v383 << 1 as u64;
    let mut v647: u64 = v646 as u64;
    let mut v648: u64 = v7
        .wrapping_add(18446744073709544528 as u64);
    prefix_write_sized::<4>(ctx, v648, v647);
    let mut v650: u32 = v520 << 1 as u64;
    let mut v651: u64 = v650 as u64;
    let mut v652: u64 = v7
        .wrapping_add(18446744073709543008 as u64);
    prefix_write_sized::<4>(ctx, v652, v651);
    let mut v654: u64 = v7
        .wrapping_add(18446744073709544416 as u64);
    prefix_write_sized::<8>(ctx, v654, v543);
    let mut v656: u32 = v542 << 1 as u64;
    let mut v657: u64 = v656 as u64;
    let mut v658: u64 = v7
        .wrapping_add(18446744073709543016 as u64);
    prefix_write_sized::<4>(ctx, v658, v657);
    let mut v660: u64 = v7
        .wrapping_add(18446744073709544408 as u64);
    prefix_write_sized::<8>(ctx, v660, v609);
    let mut v662: u32 = v608 << 1 as u64;
    let mut v663: u64 = v662 as u64;
    let mut v664: u64 = v7
        .wrapping_add(18446744073709543024 as u64);
    prefix_write_sized::<4>(ctx, v664, v663);
    let mut v666: u64 = p1
        .wrapping_add(3120752 as u64);
    let mut v667: u64 = v618.wrapping_sub(p1);
    *p0 = 275522027 as u64;
    *v1 = v543;
    *v2 = v609;
    *v3 = v606;
    *v4 = v666;
    *v5 = v618;
    *v6 = v7;
    *v8 = v9;
    *v10 = 4025513552 as u64;
    *v12 = 2859588109 as u64;
    *v14 = v611;
    *v15 = v308;
    *v16 = v521;
    *v17 = v177;
    *v18 = v230;
    *v19 = v281;
    let mut v684: u8 = v631 << 2 as u64;
    let mut v685: u8 = v684 & 4u8;
    let mut v686: u8 = v619;
    let mut v687: u8 = v685 | v686;
    let mut v688: u8 = v687 ^ 4u8;
    let mut v689: u64 = v688 as u64;
    let mut v690: u64 = (if v624 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v691: u64 = v618 >> 56 as u64;
    let mut v692: u64 = v691 & (128 as u64);
    let mut v693: u64 = v623 >> 52 as u64;
    let mut v694: u64 = v693 & (2048 as u64);
    let mut v695: u64 = v692 | v690;
    let mut v696: u64 = v695 | v694;
    let mut v697: u64 = v696 | v689;
    *v20 = v697;
    *v21 = 2245 as u64;
    return v667;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9e70(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v21 & (4294967295 as u64);
    let mut v29: u64 = *p0;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(6419u32);
    let mut v32: u32 = v31.wrapping_add(986850637u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 41 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294949760u32);
    let mut v38: u32 = v37.wrapping_add(v32);
    let mut v39: u32 = v38 ^ 1503653823u32;
    let mut v40: u32 = v38 << 1 as u64;
    let mut v41: u32 = v40 & 57214u32;
    let mut v42: u32 = v41.wrapping_add(v39);
    let mut v43: u32 = v42.wrapping_add(2791313473u32);
    let mut v44: u8 = ((v43 < 8768 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u32 = v11 as u32;
    let mut v46: u32 = (if v44 as i32 != 0 {
        v45 as u64
    } else {
        4025504784 as u64
    }) as u32;
    let mut v47: u32 = v42.wrapping_add(3060767217u32);
    let mut v48: u32 = v47.wrapping_add(v46);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v49 << 2 as u64;
    let mut v53: u64 = v52.wrapping_add(v51);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u32 = v30.wrapping_mul(5621u32);
    let mut v56: u32 = v55.wrapping_add(1797139787u32);
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v13.wrapping_mul(v57);
    let mut v59: u64 = v58 >> 44 as u64;
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = v60.wrapping_mul(4294961144u32);
    let mut v62: u32 = v61.wrapping_add(v56);
    let mut v63: u64 = v62 as u64;
    let mut v64: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v65.wrapping_add(v63);
    let mut v67: u64 = v54 & (255 as u64);
    let mut v68: u64 = v67 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v66, v68);
    let mut v70: u64 = v29 & (4294967295 as u64);
    let mut v71: u8 = ((v70 == (275522282 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v72: u64 = v29.wrapping_add(1 as u64);
    let mut v73: u64 = v72 & (4294967295 as u64);
    let mut v74: u64 = (if v71 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v75: u64 = v74.wrapping_add(v21);
    let mut v76: u64 = v75 & (4294967295 as u64);
    let mut v77: u64 = v71 as u64;
    let mut v78: u64 = v21.wrapping_add(v77);
    let mut v79: u64 = v78 << 32 as u64;
    let mut v80: u64 = (v79 as i64 >> 30 as u64)
        as u64;
    let mut v81: u64 = v80.wrapping_add(v15);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 << 32 as u64;
    let mut v84: u64 = (v83 as i64 >> 32 as u64)
        as u64;
    let mut v85: u64 = v84.wrapping_add(v4);
    let mut v86: u8 = ((v85 < v84) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v87: u64 = v4 ^ v84;
    let mut v88: u64 = v87
        ^ (18446744073709551615 as u64);
    let mut v89: u64 = v85 ^ v84;
    let mut v90: u64 = v89 & v88;
    let mut v91: u8 = ((v85 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v92: u8 = v85 as u8;
    let mut v93: u8 = (v92 as u64 >> 4 as u64) as u8;
    let mut v94: u8 = v93 ^ v92;
    let mut v95: u8 = (v94 as u64 >> 2 as u64) as u8;
    let mut v96: u8 = v95 ^ v94;
    let mut v97: u8 = (v96 as u64 >> 1 as u64) as u8;
    let mut v98: u8 = v97 ^ v96;
    *p0 = v73;
    *v0 = v63;
    *v1 = v85;
    *v2 = v65;
    *v3 = v4;
    *v5 = v28;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v76;
    *v22 = v23;
    *v24 = v25;
    let mut v115: u8 = v98 << 2 as u64;
    let mut v116: u8 = v115 & 4u8;
    let mut v117: u8 = v86;
    let mut v118: u8 = v116 | v117;
    let mut v119: u8 = v118 ^ 4u8;
    let mut v120: u64 = v119 as u64;
    let mut v121: u64 = (if v91 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v122: u64 = v85 >> 56 as u64;
    let mut v123: u64 = v122 & (128 as u64);
    let mut v124: u64 = v90 >> 52 as u64;
    let mut v125: u64 = v124 & (2048 as u64);
    let mut v126: u64 = v123 | v121;
    let mut v127: u64 = v126 | v125;
    let mut v128: u64 = v127 | v120;
    *v26 = v128;
    *v27 = 2245 as u64;
    let mut v131: u64 = v85.wrapping_sub(p1);
    return v131;
}
