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
pub(crate) unsafe fn temari_spc_key_setup_2d61f3(ctx: *mut super::prefix_context, 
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
    let mut v43: u64 = v12
        & (18446744073709551392 as u64);
    let mut v44: u8 = v43 as u8;
    let mut v45: u64 = v12 << 1 as u64;
    let mut v46: u64 = v45 & (4294966848 as u64);
    let mut v47: u8 = v46 as u8;
    let mut v48: u8 = v44.wrapping_sub(v47);
    let mut v49: u8 = (v48 as u64 >> 4 as u64) as u8;
    let mut v50: u8 = v49 | v48;
    let mut v51: u8 = (v50 as u64 >> 2 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 1 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = ((v44 as i32 == v47 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = (((v44 as i32) < v47 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v42 & (255 as u64);
    let mut v58: u64 = v32 as u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v57;
    *v3 = v40;
    *v5 = v6;
    *v62 = v46;
    *v61 = v58;
    *v7 = v8;
    *v9 = v10;
    *v11 = v43;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v79: u8 = v54 << 2 as u64;
    let mut v80: u8 = v79 & 4u8;
    let mut v81: u8 = v56;
    let mut v82: u8 = v80 | v81;
    let mut v83: u8 = v82 ^ 4u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v55 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u8 = v48 & 128u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = v85 | v87;
    let mut v89: u64 = v88 | v84;
    *v60 = v89;
    *v59 = 2245 as u64;
    let mut v92: u64 = (if v55 as i32 != 0 {
        2974272 as u64
    } else {
        2974247 as u64
    }) as u64;
    return v92;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6227(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2508 as u64);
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
    return 2974275 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6240(ctx: *mut super::prefix_context, 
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
    return 2974275 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6243(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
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
    let mut v43: u64 = v12 & (64 as u64);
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
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v45;
    *v3 = v40;
    *v5 = v6;
    *v51 = v35;
    *v50 = v46;
    *v7 = v8;
    *v9 = v10;
    *v49 = v26;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v68: u64 = (if v44 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v48 = v68;
    *v47 = 2245 as u64;
    let mut v71: u64 = (if v44 as i32 != 0 {
        2974352 as u64
    } else {
        2974328 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6278(ctx: *mut super::prefix_context, 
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
        .wrapping_add(1977 as u64);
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
    return 2974355 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6290(ctx: *mut super::prefix_context, 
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
    return 2974355 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6293(ctx: *mut super::prefix_context, 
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
    let mut v43: u8 = v14 as u8;
    let mut v44: u8 = (v43 as u64 >> 4 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u8 = (v45 as u64 >> 2 as u64) as u8;
    let mut v47: u8 = v46 ^ v45;
    let mut v48: u8 = (v47 as u64 >> 1 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = ((v43 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u64 = v42 & (255 as u64);
    let mut v52: u64 = v32 as u64;
    let mut v53: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v51;
    *v3 = v40;
    *v5 = v6;
    *v56 = v35;
    *v55 = v52;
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
    let mut v73: u8 = v49 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v74 ^ 4u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v50 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v14 & (128 as u64);
    let mut v79: u64 = v77 | v78;
    let mut v80: u64 = v79 | v76;
    *v54 = v80;
    *v53 = 2245 as u64;
    let mut v83: u8 = (((v43 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u64 = (if v83 as i32 != 0 {
        2973008 as u64
    } else {
        2974403 as u64
    }) as u64;
    return v84;
}
pub(crate) unsafe fn temari_spc_key_setup_2d62c3(ctx: *mut super::prefix_context, 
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
    return 2973024 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d62cc(ctx: *mut super::prefix_context, 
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
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v7
        .wrapping_add(18446744073709550064 as u64);
    let mut v24: u64 = prefix_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v7
        .wrapping_add(18446744073709551088 as u64);
    let mut v26: u64 = prefix_read_sized::<4>(ctx, v25);
    let mut v27: u64 = v24.wrapping_sub(v26);
    let mut v28: u64 = v27 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v23, v28);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709547056 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709540776 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v7
        .wrapping_add(18446744073709551016 as u64);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v42);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709540800 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v7
        .wrapping_add(18446744073709550960 as u64);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v45.wrapping_sub(v47);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v49);
    let mut v51: u64 = v7
        .wrapping_add(18446744073709540768 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v7
        .wrapping_add(18446744073709551024 as u64);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v52.wrapping_sub(v54);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v56);
    let mut v58: u64 = v7
        .wrapping_add(18446744073709540856 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709551080 as u64);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v59.wrapping_sub(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v63);
    let mut v65: u32 = v20 as u32;
    let mut v66: u32 = v65 ^ 50u32;
    let mut v67: u32 = v66 << 1 as u64;
    let mut v68: u32 = v67 & 278u32;
    let mut v69: u32 = v66.wrapping_sub(v68);
    let mut v70: u32 = v18 as u32;
    let mut v71: u32 = v70 ^ 50u32;
    let mut v72: u32 = v71 << 1 as u64;
    let mut v73: u32 = v72 & 54u32;
    let mut v74: u32 = v71.wrapping_sub(v73);
    let mut v75: u32 = v69 << 16 as u64;
    let mut v76: u32 = v75.wrapping_add(3716874240u32);
    let mut v77: u32 = v76 ^ 3716874240u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 3528720384u32;
    let mut v80: u32 = v77.wrapping_add(1764403359u32);
    let mut v81: u32 = v80.wrapping_sub(v79);
    let mut v82: u32 = v74 << 8 as u64;
    let mut v83: u32 = v82.wrapping_add(1810307840u32);
    let mut v84: u32 = v83 ^ 1810307840u32;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 2122045952u32;
    let mut v87: u32 = v84.wrapping_add(1061023193u32);
    let mut v88: u32 = v87.wrapping_sub(v86);
    let mut v89: u32 = v81 ^ 1764403359u32;
    let mut v90: u32 = v88 ^ 1061023193u32;
    let mut v91: u32 = v89 | v90;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 2645544714u32;
    let mut v94: u32 = v91.wrapping_add(1322772357u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u64 = v7
        .wrapping_add(18446744073709551184 as u64);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = v98 ^ 50u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v100 & 356u32;
    let mut v102: u32 = v99.wrapping_add(2080542642u32);
    let mut v103: u32 = v102.wrapping_sub(v101);
    let mut v104: u32 = v95 ^ 1322772357u32;
    let mut v105: u32 = v103 ^ 2080542642u32;
    let mut v106: u32 = v105 | v104;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 8019860u32;
    let mut v109: u32 = v106.wrapping_sub(v108);
    let mut v110: u32 = v109 << 8 as u64;
    let mut v111: u32 = v110.wrapping_add(1026542080u32);
    let mut v112: u32 = v111 ^ 1026542080u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 2390995456u32;
    let mut v115: u32 = v112.wrapping_add(1195497824u32);
    let mut v116: u32 = v115.wrapping_sub(v114);
    let mut v117: u64 = v7
        .wrapping_add(18446744073709551064 as u64);
    let mut v118: u64 = prefix_read_sized::<8>(ctx, v117);
    let mut v119: u32 = v118 as u32;
    let mut v120: u32 = v119 ^ 50u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 196u32;
    let mut v123: u32 = v120.wrapping_add(183301986u32);
    let mut v124: u32 = v123.wrapping_sub(v122);
    let mut v125: u32 = v116 ^ 1195497824u32;
    let mut v126: u32 = v124 ^ 183301986u32;
    let mut v127: u32 = v125 | v126;
    let mut v128: u64 = v127 as u64;
    let mut v129: u64 = v7
        .wrapping_add(18446744073709551104 as u64);
    let mut v130: u64 = prefix_read_sized::<8>(ctx, v129);
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = v131 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 65442u32;
    let mut v135: u32 = v132.wrapping_sub(v134);
    let mut v136: u64 = v7
        .wrapping_add(18446744073709551032 as u64);
    let mut v137: u64 = prefix_read_sized::<8>(ctx, v136);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138 ^ 50u32;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 16777196u32;
    let mut v142: u32 = v139.wrapping_sub(v141);
    let mut v143: u32 = v135 << 16 as u64;
    let mut v144: u32 = v143.wrapping_add(2664497152u32);
    let mut v145: u32 = v144 ^ 2664497152u32;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = 196608u32.wrapping_sub(v145);
    let mut v148: u32 = v147 & 196608u32;
    let mut v149: u32 = v148 ^ 70467616u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 294976u32;
    let mut v152: u32 = v149.wrapping_add(54940853u32);
    let mut v153: u32 = v152.wrapping_sub(v151);
    let mut v154: u32 = v142 << 8 as u64;
    let mut v155: u32 = v154.wrapping_add(517469696u32);
    let mut v156: u32 = v155 ^ 517469696u32;
    let mut v157: u32 = v156 << 1 as u64;
    let mut v158: u32 = v157 & 2240913408u32;
    let mut v159: u32 = v156.wrapping_add(1120456784u32);
    let mut v160: u32 = v159.wrapping_sub(v158);
    let mut v161: u32 = v153 ^ 125179029u32;
    let mut v162: u32 = v160 ^ 1120456784u32;
    let mut v163: u32 = v161 | v162;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 2960189966u32;
    let mut v166: u32 = v163.wrapping_add(1480094983u32);
    let mut v167: u32 = v166.wrapping_sub(v165);
    let mut v168: u32 = v146 & 655360u32;
    let mut v169: u32 = v145.wrapping_add(8761810u32);
    let mut v170: u32 = v169.wrapping_sub(v168);
    let mut v171: u32 = v170 & 16515072u32;
    let mut v172: u32 = v171 ^ 12582912u32;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 12058624u32;
    let mut v175: u32 = v172.wrapping_add(2271144033u32);
    let mut v176: u32 = v175.wrapping_sub(v174);
    let mut v177: u32 = v176 ^ 572385856u32;
    let mut v178: u32 = v177 << 1 as u64;
    let mut v179: u32 = v178 & 76809216u32;
    let mut v180: u32 = v177.wrapping_add(2185933652u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u32 = v167 ^ 1480094983u32;
    let mut v183: u32 = v181 ^ 659403125u32;
    let mut v184: u32 = v183 | v182;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 3851584142u32;
    let mut v187: u32 = v184.wrapping_add(1925792071u32);
    let mut v188: u32 = v187.wrapping_sub(v186);
    let mut v189: u64 = v7
        .wrapping_add(18446744073709551048 as u64);
    let mut v190: u64 = prefix_read_sized::<8>(ctx, v189);
    let mut v191: u32 = v190 as u32;
    let mut v192: u32 = v191 ^ 50u32;
    let mut v193: u32 = v192 << 1 as u64;
    let mut v194: u32 = v193 & 68u32;
    let mut v195: u32 = v192.wrapping_add(513962018u32);
    let mut v196: u32 = v195.wrapping_sub(v194);
    let mut v197: u32 = v188 ^ 1925792071u32;
    let mut v198: u32 = v196 ^ 513962018u32;
    let mut v199: u32 = v197 | v198;
    let mut v200: u32 = v199 << 1 as u64;
    let mut v201: u32 = v200 & 13952342u32;
    let mut v202: u32 = v199.wrapping_sub(v201);
    let mut v203: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v204: u64 = prefix_read_sized::<8>(ctx, v203);
    let mut v205: u32 = v204 as u32;
    let mut v206: u32 = v205 ^ 50u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 312u32;
    let mut v209: u32 = v206.wrapping_sub(v208);
    let mut v210: u64 = v7
        .wrapping_add(18446744073709550920 as u64);
    let mut v211: u64 = prefix_read_sized::<8>(ctx, v210);
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 ^ 50u32;
    let mut v214: u32 = v213 << 1 as u64;
    let mut v215: u32 = v214 & 132u32;
    let mut v216: u32 = v213.wrapping_sub(v215);
    let mut v217: u32 = v202 << 8 as u64;
    let mut v218: u32 = v217.wrapping_add(3933383424u32);
    let mut v219: u32 = v218 ^ 3933383424u32;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 185155072u32;
    let mut v222: u32 = v219.wrapping_add(92577644u32);
    let mut v223: u32 = v222.wrapping_sub(v221);
    let mut v224: u32 = v216 << 16 as u64;
    let mut v225: u32 = v224.wrapping_add(3158441984u32);
    let mut v226: u32 = v225 ^ 3158441984u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 468058112u32;
    let mut v229: u32 = v226.wrapping_add(234080159u32);
    let mut v230: u32 = v229.wrapping_sub(v228);
    let mut v231: u32 = v209 << 8 as u64;
    let mut v232: u32 = v231.wrapping_add(2061933568u32);
    let mut v233: u32 = v232 ^ 2061933568u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 4134721024u32;
    let mut v236: u32 = v233.wrapping_add(2067360566u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u32 = v230 ^ 234080159u32;
    let mut v239: u32 = v237 ^ 2067360566u32;
    let mut v240: u32 = v238 | v239;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 430357410u32;
    let mut v243: u32 = v240.wrapping_add(215178705u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u64 = v7
        .wrapping_add(18446744073709550944 as u64);
    let mut v246: u64 = prefix_read_sized::<8>(ctx, v245);
    let mut v247: u32 = v246 as u32;
    let mut v248: u32 = v247 ^ 50u32;
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249 & 300u32;
    let mut v251: u32 = v248.wrapping_add(1984748694u32);
    let mut v252: u32 = v251.wrapping_sub(v250);
    let mut v253: u32 = v244 ^ 215178705u32;
    let mut v254: u32 = v252 ^ 1984748694u32;
    let mut v255: u32 = v253 | v254;
    let mut v256: u32 = v255 << 1 as u64;
    let mut v257: u32 = v256 & 1371282u32;
    let mut v258: u32 = v255.wrapping_sub(v257);
    let mut v259: u32 = v258 << 8 as u64;
    let mut v260: u32 = v259.wrapping_add(175524096u32);
    let mut v261: u32 = v260 ^ 175524096u32;
    let mut v262: u32 = v261 << 1 as u64;
    let mut v263: u32 = v262 & 2734435840u32;
    let mut v264: u32 = v261.wrapping_add(1367217984u32);
    let mut v265: u32 = v264.wrapping_sub(v263);
    let mut v266: u64 = v7
        .wrapping_add(18446744073709550880 as u64);
    let mut v267: u64 = prefix_read_sized::<8>(ctx, v266);
    let mut v268: u32 = v267 as u32;
    let mut v269: u32 = v268 ^ 50u32;
    let mut v270: u32 = v269 << 1 as u64;
    let mut v271: u32 = v270 & 4294967264u32;
    let mut v272: u32 = v269.wrapping_add(1185315824u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u32 = v265 ^ 1367217984u32;
    let mut v275: u32 = v273 ^ 1185315824u32;
    let mut v276: u32 = v274 | v275;
    let mut v277: u64 = v276 as u64;
    let mut v278: u64 = v7
        .wrapping_add(18446744073709546856 as u64);
    prefix_write_sized::<8>(ctx, v278, v277);
    let mut v280: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v281: u64 = prefix_read_sized::<8>(ctx, v280);
    let mut v282: u32 = v281 as u32;
    let mut v283: u32 = v282 ^ 50u32;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 102u32;
    let mut v286: u32 = v283.wrapping_add(1839085363u32);
    let mut v287: u32 = v286.wrapping_sub(v285);
    let mut v288: u32 = v223 ^ 92577644u32;
    let mut v289: u32 = v287 ^ 1839085363u32;
    let mut v290: u32 = v288 | v289;
    let mut v291: u64 = v290 as u64;
    let mut v292: u64 = v7
        .wrapping_add(18446744073709549712 as u64);
    prefix_write_sized::<8>(ctx, v292, v291);
    let mut v294: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v295: u64 = prefix_read_sized::<8>(ctx, v294);
    let mut v296: u32 = v295 as u32;
    let mut v297: u32 = v296 ^ 50u32;
    let mut v298: u32 = v297 << 1 as u64;
    let mut v299: u32 = v298 & 338u32;
    let mut v300: u32 = v297.wrapping_sub(v299);
    let mut v301: u32 = v300.wrapping_add(1637540777u32);
    let mut v302: u32 = v301 << 16 as u64;
    let mut v303: u32 = v302 ^ 3819503616u32;
    let mut v304: u32 = v303 << 1 as u64;
    let mut v305: u32 = v304 & 4126670848u32;
    let mut v306: u32 = v303.wrapping_add(2063340833u32);
    let mut v307: u32 = v306.wrapping_sub(v305);
    let mut v308: u32 = v157 & 412119040u32;
    let mut v309: u32 = v156.wrapping_add(206059739u32);
    let mut v310: u32 = v309.wrapping_sub(v308);
    let mut v311: u32 = v307 ^ 2063340833u32;
    let mut v312: u32 = v310 ^ 206059739u32;
    let mut v313: u32 = v311 | v312;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 2043016692u32;
    let mut v316: u32 = v313.wrapping_add(1021508346u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v319: u64 = prefix_read_sized::<8>(ctx, v318);
    let mut v320: u32 = v319 as u32;
    let mut v321: u32 = v320 ^ 50u32;
    let mut v322: u32 = v320 << 1 as u64;
    let mut v323: u32 = v322 & 144u32;
    let mut v324: u32 = v321.wrapping_add(1313638984u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u32 = v317 ^ 1021508346u32;
    let mut v327: u32 = v325 ^ 1313638984u32;
    let mut v328: u32 = v326 | v327;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 5906296u32;
    let mut v331: u32 = v328.wrapping_sub(v330);
    let mut v332: u32 = v331 << 8 as u64;
    let mut v333: u32 = v332.wrapping_add(756005888u32);
    let mut v334: u32 = v333 ^ 756005888u32;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 951683584u32;
    let mut v337: u32 = v334.wrapping_add(475841833u32);
    let mut v338: u32 = v337.wrapping_sub(v336);
    let mut v339: u64 = v7
        .wrapping_add(18446744073709550528 as u64);
    let mut v340: u64 = prefix_read_sized::<8>(ctx, v339);
    let mut v341: u32 = v340 as u32;
    let mut v342: u32 = v341 ^ 50u32;
    let mut v343: u32 = v342 << 1 as u64;
    let mut v344: u32 = v343 & 220u32;
    let mut v345: u64 = v7
        .wrapping_add(18446744073709551208 as u64);
    let mut v346: u64 = prefix_read_sized::<8>(ctx, v345);
    let mut v347: u32 = v342.wrapping_add(1236871278u32);
    let mut v348: u32 = v347.wrapping_sub(v344);
    let mut v349: u32 = v338 ^ 475841833u32;
    let mut v350: u32 = v348 ^ 1236871278u32;
    let mut v351: u32 = v349 | v350;
    let mut v352: u64 = v351 as u64;
    let mut v353: u64 = v7
        .wrapping_add(18446744073709550720 as u64);
    prefix_write_sized::<8>(ctx, v353, v352);
    let mut v355: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v356: u64 = prefix_read_sized::<8>(ctx, v355);
    let mut v357: u32 = v356 as u32;
    let mut v358: u32 = v357 ^ 50u32;
    let mut v359: u32 = v358 << 1 as u64;
    let mut v360: u32 = v359 & 62u32;
    let mut v361: u32 = v358.wrapping_sub(v360);
    let mut v362: u32 = v361 << 16 as u64;
    let mut v363: u32 = v362.wrapping_add(555679744u32);
    let mut v364: u32 = v363 ^ 555679744u32;
    let mut v365: u32 = v364 << 1 as u64;
    let mut v366: u32 = v365 & 4211867648u32;
    let mut v367: u32 = v364.wrapping_add(2105957317u32);
    let mut v368: u32 = v367.wrapping_sub(v366);
    let mut v369: u32 = v301 << 8 as u64;
    let mut v370: u32 = v369 ^ 2598611200u32;
    let mut v371: u32 = v370 << 1 as u64;
    let mut v372: u32 = v371 & 4111498240u32;
    let mut v373: u32 = v370.wrapping_add(2055749325u32);
    let mut v374: u32 = v373.wrapping_sub(v372);
    let mut v375: u32 = v368 ^ 2105957317u32;
    let mut v376: u32 = v374 ^ 2055749325u32;
    let mut v377: u32 = v375 | v376;
    let mut v378: u32 = v377 << 1 as u64;
    let mut v379: u32 = v378 & 1360266604u32;
    let mut v380: u32 = v377.wrapping_add(680133302u32);
    let mut v381: u32 = v380.wrapping_sub(v379);
    let mut v382: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v383: u64 = prefix_read_sized::<8>(ctx, v382);
    let mut v384: u32 = v383 as u32;
    let mut v385: u32 = v384 ^ 50u32;
    let mut v386: u32 = v385 << 1 as u64;
    let mut v387: u32 = v386 & 230u32;
    let mut v388: u32 = v385.wrapping_add(464175219u32);
    let mut v389: u32 = v388.wrapping_sub(v387);
    let mut v390: u32 = v381 ^ 680133302u32;
    let mut v391: u32 = v389 ^ 464175219u32;
    let mut v392: u32 = v390 | v391;
    let mut v393: u32 = v392 << 1 as u64;
    let mut v394: u32 = v393 & 7738916u32;
    let mut v395: u32 = v392.wrapping_sub(v394);
    let mut v396: u32 = v395 << 8 as u64;
    let mut v397: u32 = v396.wrapping_add(990581248u32);
    let mut v398: u32 = v397 ^ 990581248u32;
    let mut v399: u32 = v398 << 1 as u64;
    let mut v400: u32 = v399 & 1301683712u32;
    let mut v401: u32 = v398.wrapping_add(650842037u32);
    let mut v402: u32 = v401.wrapping_sub(v400);
    let mut v403: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v404: u64 = prefix_read_sized::<8>(ctx, v403);
    let mut v405: u32 = v404 as u32;
    let mut v406: u32 = v405 ^ 50u32;
    let mut v407: u32 = v406 << 1 as u64;
    let mut v408: u32 = v407 & 112u32;
    let mut v409: u32 = v406.wrapping_add(1050389304u32);
    let mut v410: u32 = v409.wrapping_sub(v408);
    let mut v411: u32 = v402 ^ 650842037u32;
    let mut v412: u32 = v410 ^ 1050389304u32;
    let mut v413: u32 = v411 | v412;
    let mut v414: u64 = v413 as u64;
    let mut v415: u64 = v7
        .wrapping_add(18446744073709549840 as u64);
    prefix_write_sized::<8>(ctx, v415, v414);
    let mut v417: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v418: u64 = prefix_read_sized::<8>(ctx, v417);
    let mut v419: u32 = v418 as u32;
    let mut v420: u32 = v419 ^ 50u32;
    let mut v421: u32 = v420 << 1 as u64;
    let mut v422: u32 = v421 & 65414u32;
    let mut v423: u32 = v420.wrapping_sub(v422);
    let mut v424: u32 = v423 << 16 as u64;
    let mut v425: u32 = v424.wrapping_add(3401777152u32);
    let mut v426: u32 = v425 ^ 3401777152u32;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 2404777984u32;
    let mut v429: u32 = v426.wrapping_add(1202416555u32);
    let mut v430: u32 = v429.wrapping_sub(v428);
    let mut v431: u32 = v234 & 697511424u32;
    let mut v432: u32 = v233.wrapping_add(348755921u32);
    let mut v433: u32 = v432.wrapping_sub(v431);
    let mut v434: u32 = v430 ^ 1202416555u32;
    let mut v435: u32 = v433 ^ 348755921u32;
    let mut v436: u32 = v434 | v435;
    let mut v437: u32 = v436 << 1 as u64;
    let mut v438: u32 = v437 & 4280363124u32;
    let mut v439: u32 = v436.wrapping_add(2140181562u32);
    let mut v440: u32 = v439.wrapping_sub(v438);
    let mut v441: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v442: u64 = prefix_read_sized::<8>(ctx, v441);
    let mut v443: u32 = v442 as u32;
    let mut v444: u32 = v443 ^ 50u32;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 = v445 & 342u32;
    let mut v447: u32 = v444.wrapping_add(1429139115u32);
    let mut v448: u32 = v447.wrapping_sub(v446);
    let mut v449: u32 = v440 ^ 2140181562u32;
    let mut v450: u32 = v448 ^ 1429139115u32;
    let mut v451: u32 = v449 | v450;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 10499920u32;
    let mut v454: u32 = v451.wrapping_sub(v453);
    let mut v455: u32 = v454 << 8 as u64;
    let mut v456: u32 = v455.wrapping_add(3491473408u32);
    let mut v457: u32 = v456 ^ 3491473408u32;
    let mut v458: u32 = v457 << 1 as u64;
    let mut v459: u32 = v458 & 1273216000u32;
    let mut v460: u32 = v457.wrapping_add(636608155u32);
    let mut v461: u32 = v460.wrapping_sub(v459);
    let mut v462: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v463: u64 = prefix_read_sized::<8>(ctx, v462);
    let mut v464: u32 = v463 as u32;
    let mut v465: u32 = v464 ^ 50u32;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 182u32;
    let mut v468: u32 = v465.wrapping_add(2142185051u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u32 = v461 ^ 636608155u32;
    let mut v471: u32 = v469 ^ 2142185051u32;
    let mut v472: u32 = v470 | v471;
    let mut v473: u64 = v472 as u64;
    let mut v474: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v475: u64 = prefix_read_sized::<8>(ctx, v474);
    let mut v476: u32 = v475 as u32;
    let mut v477: u32 = v476 ^ 50u32;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 100u32;
    let mut v480: u32 = v477.wrapping_sub(v479);
    let mut v481: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    let mut v482: u64 = prefix_read_sized::<8>(ctx, v481);
    let mut v483: u32 = v482 as u32;
    let mut v484: u32 = v483 ^ 50u32;
    let mut v485: u32 = v484 << 1 as u64;
    let mut v486: u32 = v485 & 16777208u32;
    let mut v487: u32 = v484.wrapping_sub(v486);
    let mut v488: u32 = v480 << 16 as u64;
    let mut v489: u32 = v488.wrapping_add(1261568000u32);
    let mut v490: u32 = v489 ^ 1261568000u32;
    let mut v491: u32 = v490 << 1 as u64;
    let mut v492: u32 = v491 & 4046585856u32;
    let mut v493: u32 = v490.wrapping_add(2023295052u32);
    let mut v494: u32 = v493.wrapping_sub(v492);
    let mut v495: u32 = v487 << 8 as u64;
    let mut v496: u32 = v495.wrapping_add(3102931968u32);
    let mut v497: u32 = v496 ^ 3102931968u32;
    let mut v498: u32 = v497 << 1 as u64;
    let mut v499: u32 = v498 & 1120348160u32;
    let mut v500: u32 = v497.wrapping_add(560174152u32);
    let mut v501: u32 = v500.wrapping_sub(v499);
    let mut v502: u32 = v494 ^ 2023295052u32;
    let mut v503: u32 = v501 ^ 560174152u32;
    let mut v504: u32 = v503 | v502;
    let mut v505: u32 = v504 << 1 as u64;
    let mut v506: u32 = v505 & 569712778u32;
    let mut v507: u32 = v504.wrapping_add(284856389u32);
    let mut v508: u32 = v507.wrapping_sub(v506);
    let mut v509: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v510: u64 = prefix_read_sized::<8>(ctx, v509);
    let mut v511: u32 = v510 as u32;
    let mut v512: u32 = v511 ^ 50u32;
    let mut v513: u32 = v511 << 1 as u64;
    let mut v514: u32 = v513 & 136u32;
    let mut v515: u32 = v512.wrapping_add(964818244u32);
    let mut v516: u32 = v515.wrapping_sub(v514);
    let mut v517: u32 = v508 ^ 284856389u32;
    let mut v518: u32 = v516 ^ 964818244u32;
    let mut v519: u32 = v517 | v518;
    let mut v520: u32 = v519 << 1 as u64;
    let mut v521: u32 = v520 & 9094492u32;
    let mut v522: u32 = v519.wrapping_sub(v521);
    let mut v523: u32 = v522 << 8 as u64;
    let mut v524: u32 = v523.wrapping_add(1164094976u32);
    let mut v525: u32 = v524 ^ 1164094976u32;
    let mut v526: u32 = v525 << 1 as u64;
    let mut v527: u32 = v526 & 722565632u32;
    let mut v528: u32 = v525.wrapping_add(361282984u32);
    let mut v529: u32 = v528.wrapping_sub(v527);
    let mut v530: u64 = v7
        .wrapping_add(18446744073709551216 as u64);
    let mut v531: u64 = prefix_read_sized::<8>(ctx, v530);
    let mut v532: u64 = v531 ^ (50 as u64);
    let mut v533: u64 = v531 << 1 as u64;
    let mut v534: u64 = v533 & (26 as u64);
    let mut v535: u64 = v532.wrapping_sub(v534);
    let mut v536: u32 = v535 as u32;
    let mut v537: u32 = v536.wrapping_add(1721955853u32);
    let mut v538: u32 = v529 ^ 361282984u32;
    let mut v539: u32 = v537 ^ 1721955853u32;
    let mut v540: u32 = v538 | v539;
    let mut v541: u64 = v540 as u64;
    let mut v542: u64 = v7
        .wrapping_add(18446744073709551240 as u64);
    let mut v543: u64 = prefix_read_sized::<8>(ctx, v542);
    let mut v544: u32 = v543 as u32;
    let mut v545: u32 = v544 ^ 50u32;
    let mut v546: u32 = v545 << 1 as u64;
    let mut v547: u32 = v546 & 92u32;
    let mut v548: u32 = v545.wrapping_sub(v547);
    let mut v549: u32 = v548 << 16 as u64;
    let mut v550: u64 = v7
        .wrapping_add(18446744073709551264 as u64);
    let mut v551: u64 = prefix_read_sized::<8>(ctx, v550);
    let mut v552: u32 = v551 as u32;
    let mut v553: u32 = v552 ^ 50u32;
    let mut v554: u32 = v553 << 1 as u64;
    let mut v555: u32 = v554 & 334u32;
    let mut v556: u32 = v553.wrapping_sub(v555);
    let mut v557: u32 = v556 << 8 as u64;
    let mut v558: u32 = v549.wrapping_add(2720923648u32);
    let mut v559: u32 = v558 ^ 2720923648u32;
    let mut v560: u32 = v559 << 1 as u64;
    let mut v561: u32 = v560 & 2148007936u32;
    let mut v562: u32 = v559.wrapping_add(1074044366u32);
    let mut v563: u32 = v562.wrapping_sub(v561);
    let mut v564: u32 = v557.wrapping_add(3199706880u32);
    let mut v565: u32 = v564 ^ 3199706880u32;
    let mut v566: u32 = v565 << 1 as u64;
    let mut v567: u32 = v566 & 4160198656u32;
    let mut v568: u32 = v565.wrapping_add(2080099542u32);
    let mut v569: u32 = v568.wrapping_sub(v567);
    let mut v570: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v571: u64 = prefix_read_sized::<8>(ctx, v570);
    let mut v572: u64 = v571
        .wrapping_add(4802 as u64);
    let mut v573: u64 = prefix_read_sized::<1>(ctx, v572);
    let mut v574: u32 = v573 as u32;
    let mut v575: u32 = v574 & 255u32;
    let mut v576: u32 = v563 ^ 1074044366u32;
    let mut v577: u32 = v569 ^ 2080099542u32;
    let mut v578: u32 = v577 | v576;
    let mut v579: u32 = v578 << 1 as u64;
    let mut v580: u32 = v579 & 2687149366u32;
    let mut v581: u32 = v578.wrapping_add(1343574683u32);
    let mut v582: u32 = v581.wrapping_sub(v580);
    let mut v583: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v584: u64 = prefix_read_sized::<8>(ctx, v583);
    let mut v585: u32 = v584 as u32;
    let mut v586: u32 = v585 ^ 50u32;
    let mut v587: u32 = v586 << 1 as u64;
    let mut v588: u32 = v587 & 348u32;
    let mut v589: u32 = v586.wrapping_add(274770606u32);
    let mut v590: u32 = v589.wrapping_sub(v588);
    let mut v591: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v592: u64 = prefix_read_sized::<8>(ctx, v591);
    let mut v593: u64 = v592
        .wrapping_add(6122 as u64);
    let mut v594: u64 = prefix_read_sized::<1>(ctx, v593);
    let mut v595: u32 = v594 as u32;
    let mut v596: u32 = v595 & 255u32;
    let mut v597: u32 = v582 ^ 1343574683u32;
    let mut v598: u32 = v590 ^ 274770606u32;
    let mut v599: u32 = v597 | v598;
    let mut v600: u32 = v599 << 1 as u64;
    let mut v601: u32 = v600 & 3277678u32;
    let mut v602: u32 = v599.wrapping_sub(v601);
    let mut v603: u32 = v602 << 8 as u64;
    let mut v604: u32 = v603.wrapping_add(419542784u32);
    let mut v605: u32 = v604 ^ 419542784u32;
    let mut v606: u32 = v605 << 1 as u64;
    let mut v607: u32 = v606 & 2177678336u32;
    let mut v608: u32 = v605.wrapping_add(1088839292u32);
    let mut v609: u32 = v608.wrapping_sub(v607);
    let mut v610: u64 = v346 ^ (50 as u64);
    let mut v611: u64 = v346 << 1 as u64;
    let mut v612: u64 = v611 & (144 as u64);
    let mut v613: u64 = v610.wrapping_sub(v612);
    let mut v614: u32 = v613 as u32;
    let mut v615: u32 = v614.wrapping_add(2066073928u32);
    let mut v616: u64 = v7
        .wrapping_add(18446744073709551328 as u64);
    let mut v617: u64 = prefix_read_sized::<8>(ctx, v616);
    let mut v618: u64 = v617
        .wrapping_add(6107 as u64);
    let mut v619: u64 = prefix_read_sized::<1>(ctx, v618);
    let mut v620: u32 = v619 as u32;
    let mut v621: u32 = v620 & 255u32;
    let mut v622: u32 = v609 ^ 1088839292u32;
    let mut v623: u32 = v615 ^ 2066073928u32;
    let mut v624: u32 = v622 | v623;
    let mut v625: u64 = v624 as u64;
    let mut v626: u32 = v621 ^ 50u32;
    let mut v627: u32 = v621 << 1 as u64;
    let mut v628: u32 = v627 & 394u32;
    let mut v629: u32 = v626.wrapping_sub(v628);
    let mut v630: u32 = v629 << 16 as u64;
    let mut v631: u32 = v596 ^ 50u32;
    let mut v632: u32 = v631 << 1 as u64;
    let mut v633: u32 = v632 & 32u32;
    let mut v634: u32 = v631.wrapping_sub(v633);
    let mut v635: u32 = v634 << 8 as u64;
    let mut v636: u32 = v630.wrapping_add(4089774080u32);
    let mut v637: u32 = v636 ^ 4089774080u32;
    let mut v638: u32 = v637 << 1 as u64;
    let mut v639: u32 = v638 & 1611137024u32;
    let mut v640: u32 = v637.wrapping_add(805623102u32);
    let mut v641: u32 = v640.wrapping_sub(v639);
    let mut v642: u32 = v635.wrapping_add(15667200u32);
    let mut v643: u32 = v642 ^ 15667200u32;
    let mut v644: u32 = v643 << 1 as u64;
    let mut v645: u32 = v644 & 1014809088u32;
    let mut v646: u32 = v643.wrapping_add(507404571u32);
    let mut v647: u32 = v646.wrapping_sub(v645);
    let mut v648: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v649: u64 = prefix_read_sized::<8>(ctx, v648);
    let mut v650: u64 = v649
        .wrapping_add(4529 as u64);
    let mut v651: u64 = prefix_read_sized::<1>(ctx, v650);
    let mut v652: u32 = v651 as u32;
    let mut v653: u32 = v652 & 255u32;
    let mut v654: u32 = v641 ^ 805623102u32;
    let mut v655: u32 = v647 ^ 507404571u32;
    let mut v656: u32 = v654 | v655;
    let mut v657: u32 = v656 << 1 as u64;
    let mut v658: u32 = v657 & 430184502u32;
    let mut v659: u32 = v656.wrapping_add(1288834075u32);
    let mut v660: u32 = v659.wrapping_sub(v658);
    let mut v661: u32 = v653 ^ 50u32;
    let mut v662: u32 = v661 << 1 as u64;
    let mut v663: u32 = v662 & 262u32;
    let mut v664: u32 = v661.wrapping_add(352831363u32);
    let mut v665: u32 = v664.wrapping_sub(v663);
    let mut v666: u64 = v592
        .wrapping_add(3103 as u64);
    let mut v667: u64 = prefix_read_sized::<1>(ctx, v666);
    let mut v668: u32 = v667 as u32;
    let mut v669: u32 = v668 & 255u32;
    let mut v670: u32 = v660 ^ 1288834075u32;
    let mut v671: u32 = v665 ^ 352831363u32;
    let mut v672: u32 = v670 | v671;
    let mut v673: u32 = v672 << 1 as u64;
    let mut v674: u32 = v673 & 13424720u32;
    let mut v675: u32 = v672.wrapping_sub(v674);
    let mut v676: u32 = v675 << 8 as u64;
    let mut v677: u32 = v676.wrapping_add(1718364160u32);
    let mut v678: u32 = v677 ^ 1718364160u32;
    let mut v679: u32 = v678 << 1 as u64;
    let mut v680: u32 = v679 & 4144473088u32;
    let mut v681: u32 = v678.wrapping_add(2072236768u32);
    let mut v682: u32 = v681.wrapping_sub(v680);
    let mut v683: u32 = v669 ^ 50u32;
    let mut v684: u32 = v683 << 1 as u64;
    let mut v685: u32 = v684 & 40u32;
    let mut v686: u32 = v683.wrapping_sub(v685);
    let mut v687: u32 = v686 << 16 as u64;
    let mut v688: u32 = v575 ^ 50u32;
    let mut v689: u32 = v688 << 1 as u64;
    let mut v690: u32 = v689 & 64u32;
    let mut v691: u32 = v688.wrapping_sub(v690);
    let mut v692: u32 = v687.wrapping_add(34865152u32);
    let mut v693: u32 = v692 ^ 34865152u32;
    let mut v694: u32 = v693 & 1617821696u32;
    let mut v695: u32 = v692 & 4325376u32;
    let mut v696: u32 = v694 ^ v695;
    let mut v697: u32 = v691 << 8 as u64;
    let mut v698: u32 = v693.wrapping_add(1613510673u32);
    let mut v699: u32 = v696 << 1 as u64;
    let mut v700: u32 = v698.wrapping_sub(v699);
    let mut v701: u32 = v697.wrapping_add(2626625536u32);
    let mut v702: u32 = v701 ^ 2626625536u32;
    let mut v703: u32 = v702 << 1 as u64;
    let mut v704: u32 = v703 & 408443392u32;
    let mut v705: u32 = v702.wrapping_add(1277963602u32);
    let mut v706: u32 = v705.wrapping_sub(v704);
    let mut v707: u64 = v592
        .wrapping_add(4825 as u64);
    let mut v708: u64 = prefix_read_sized::<1>(ctx, v707);
    let mut v709: u32 = v708 as u32;
    let mut v710: u32 = v709 & 255u32;
    let mut v711: u32 = v700 ^ 1613510673u32;
    let mut v712: u32 = v706 ^ 1277963602u32;
    let mut v713: u32 = v711 | v712;
    let mut v714: u32 = v713 << 1 as u64;
    let mut v715: u32 = v714 & 894185224u32;
    let mut v716: u32 = v713.wrapping_add(1520834436u32);
    let mut v717: u32 = v716.wrapping_sub(v715);
    let mut v718: u32 = v710 ^ 50u32;
    let mut v719: u32 = v718 << 1 as u64;
    let mut v720: u32 = v719 & 180u32;
    let mut v721: u32 = v718.wrapping_add(995374682u32);
    let mut v722: u32 = v721.wrapping_sub(v720);
    let mut v723: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v724: u64 = prefix_read_sized::<8>(ctx, v723);
    let mut v725: u64 = v724
        .wrapping_add(4112 as u64);
    let mut v726: u64 = prefix_read_sized::<1>(ctx, v725);
    let mut v727: u64 = v726 & (255 as u64);
    let mut v728: u32 = v717 ^ 1520834436u32;
    let mut v729: u32 = v722 ^ 995374682u32;
    let mut v730: u32 = v728 | v729;
    let mut v731: u32 = v730 << 1 as u64;
    let mut v732: u32 = v731 & 2256912u32;
    let mut v733: u32 = v730.wrapping_sub(v732);
    let mut v734: u32 = v733 << 8 as u64;
    let mut v735: u32 = v734.wrapping_add(288884736u32);
    let mut v736: u32 = v735 ^ 288884736u32;
    let mut v737: u32 = v736 << 1 as u64;
    let mut v738: u32 = v737 & 1152322560u32;
    let mut v739: u32 = v736.wrapping_add(576161306u32);
    let mut v740: u32 = v739.wrapping_sub(v738);
    let mut v741: u64 = v727 ^ (50 as u64);
    let mut v742: u64 = v741 << 1 as u64;
    let mut v743: u64 = v742 & (6 as u64);
    let mut v744: u64 = v741.wrapping_sub(v743);
    let mut v745: u32 = v744 as u32;
    let mut v746: u32 = v745.wrapping_add(83948035u32);
    let mut v747: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v748: u64 = prefix_read_sized::<8>(ctx, v747);
    let mut v749: u64 = v748
        .wrapping_add(1343 as u64);
    let mut v750: u64 = prefix_read_sized::<1>(ctx, v749);
    let mut v751: u64 = v750 & (255 as u64);
    let mut v752: u32 = v740 ^ 576161306u32;
    let mut v753: u32 = v746 ^ 83948035u32;
    let mut v754: u32 = v752 | v753;
    let mut v755: u64 = v754 as u64;
    let mut v756: u64 = v751 ^ (50 as u64);
    let mut v757: u64 = v756 << 1 as u64;
    let mut v758: u64 = v757 & (296 as u64);
    let mut v759: u64 = v756.wrapping_sub(v758);
    let mut v760: u32 = v759 as u32;
    let mut v761: u32 = v760.wrapping_add(1097782420u32);
    let mut v762: u64 = v0
        .wrapping_add(4294967293 as u64);
    let mut v763: u64 = v762 & (4294967295 as u64);
    let mut v764: u32 = v682 ^ 2072236768u32;
    let mut v765: u32 = v761 ^ 1097782420u32;
    let mut v766: u32 = v764 | v765;
    let mut v767: u64 = v766 as u64;
    let mut v768: u64 = v0 << 32 as u64;
    let mut v769: u64 = (v768 as i64 >> 30 as u64)
        as u64;
    let mut v770: u64 = v14.wrapping_add(v769);
    let mut v771: u64 = prefix_read_sized::<4>(ctx, v770);
    let mut v772: u64 = v771 << 32 as u64;
    let mut v773: u64 = (v772 as i64 >> 32 as u64)
        as u64;
    let mut v774: u64 = p1
        .wrapping_add(2974412 as u64);
    let mut v775: u64 = v774.wrapping_add(v773);
    let mut v776: u32 = v127 << 1 as u64;
    let mut v777: u64 = v776 as u64;
    prefix_write_sized::<4>(ctx, v203, v777);
    let mut v779: u64 = prefix_read_sized::<8>(ctx, v278);
    let mut v780: u32 = v779 as u32;
    let mut v781: u32 = v780 << 1 as u64;
    let mut v782: u32 = v781 ^ v780;
    let mut v783: u8 = ((v781 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v784: u8 = v781 as u8;
    let mut v785: u8 = (v784 as u64 >> 4 as u64)
        as u8;
    let mut v786: u8 = v785 ^ v784;
    let mut v787: u8 = (v786 as u64 >> 2 as u64)
        as u8;
    let mut v788: u8 = v787 ^ v786;
    let mut v789: u8 = (v788 as u64 >> 1 as u64)
        as u8;
    let mut v790: u8 = v789 ^ v788;
    let mut v791: u64 = v781 as u64;
    prefix_write_sized::<4>(ctx, v441, v791);
    let mut v793: u64 = prefix_read_sized::<8>(ctx, v292);
    let mut v794: u64 = v793 << 1 as u64;
    let mut v795: u64 = v794 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v462, v795);
    let mut v797: u64 = prefix_read_sized::<8>(ctx, v353);
    let mut v798: u64 = v797 << 1 as u64;
    let mut v799: u64 = v798 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v474, v799);
    let mut v801: u64 = prefix_read_sized::<8>(ctx, v415);
    let mut v802: u64 = v801 << 1 as u64;
    let mut v803: u64 = v802 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v481, v803);
    let mut v805: u32 = v472 << 1 as u64;
    let mut v806: u64 = v805 as u64;
    prefix_write_sized::<4>(ctx, v509, v806);
    let mut v808: u64 = v7
        .wrapping_add(18446744073709546864 as u64);
    prefix_write_sized::<8>(ctx, v808, v541);
    let mut v810: u32 = v540 << 1 as u64;
    let mut v811: u64 = v810 as u64;
    prefix_write_sized::<4>(ctx, v530, v811);
    let mut v813: u64 = v7
        .wrapping_add(18446744073709547064 as u64);
    prefix_write_sized::<8>(ctx, v813, v625);
    let mut v815: u32 = v624 << 1 as u64;
    let mut v816: u64 = v815 as u64;
    prefix_write_sized::<4>(ctx, v542, v816);
    let mut v818: u32 = v754 << 1 as u64;
    let mut v819: u64 = v818 as u64;
    prefix_write_sized::<4>(ctx, v550, v819);
    let mut v821: u32 = v766 << 1 as u64;
    let mut v822: u64 = v821 as u64;
    prefix_write_sized::<4>(ctx, v583, v822);
    let mut v824: u64 = p1
        .wrapping_add(2977568 as u64);
    let mut v825: u64 = v775.wrapping_sub(p1);
    *p0 = v822;
    *v1 = v755;
    *v2 = v763;
    *v3 = v824;
    *v4 = 882954246 as u64;
    *v5 = v775;
    *v6 = v7;
    *v8 = v9;
    *v10 = 2859588109 as u64;
    *v11 = v473;
    *v12 = v128;
    *v13 = v14;
    *v15 = v541;
    *v16 = v767;
    *v17 = v755;
    *v19 = v779;
    let mut v842: u64 = v779 >> 31 as u64;
    let mut v843: u64 = v842 & (1 as u64);
    let mut v844: u8 = v790 << 2 as u64;
    let mut v845: u8 = v844 & 4u8;
    let mut v846: u8 = v845 ^ 4u8;
    let mut v847: u64 = v846 as u64;
    let mut v848: u64 = (if v783 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v849: u32 = (v781 as u64 >> 24 as u64)
        as u32;
    let mut v850: u32 = v849 & 128u32;
    let mut v851: u64 = v850 as u64;
    let mut v852: u32 = (v782 as u64 >> 20 as u64)
        as u32;
    let mut v853: u32 = v852 & 2048u32;
    let mut v854: u64 = v853 as u64;
    let mut v855: u64 = v848 | v843;
    let mut v856: u64 = v855 | v851;
    let mut v857: u64 = v856 | v854;
    let mut v858: u64 = v857 | v847;
    *v21 = v858;
    *v22 = 2245 as u64;
    return v825;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6f20(ctx: *mut super::prefix_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
    let mut v26: u32 = v5 as u32;
    let mut v27: u32 = v26.wrapping_mul(6419u32);
    let mut v28: u32 = v26.wrapping_mul(5621u32);
    let mut v29: u32 = v27.wrapping_add(1709741644u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v30
        .wrapping_mul(125400505 as u64);
    let mut v32: u64 = v31 >> 40 as u64;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33.wrapping_mul(4294958528u32);
    let mut v35: u32 = v34.wrapping_add(v29);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v36 << 2 as u64;
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u32 = v28.wrapping_add(1899266604u32);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v11.wrapping_mul(v43);
    let mut v45: u64 = v44 >> 44 as u64;
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46.wrapping_mul(4294961144u32);
    let mut v48: u32 = v47.wrapping_add(v42);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51.wrapping_add(v49);
    let mut v53: u64 = v41 & (255 as u64);
    let mut v54: u64 = v53 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v52, v54);
    let mut v56: u64 = v5 & (4294967295 as u64);
    let mut v57: u8 = ((v56 == (882954501 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = v5.wrapping_add(1 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    let mut v60: u64 = v1 & (4294967295 as u64);
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u64 = (if v57 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v66: u64 = v65.wrapping_add(v1);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v57 as u64;
    let mut v69: u64 = v1.wrapping_add(v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v17.wrapping_add(v71);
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
    *v64 = v49;
    *v0 = v67;
    *v2 = v3;
    *v4 = v59;
    *v63 = v60;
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
    *v62 = v119;
    *v61 = 2245 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_key_setup_2d6f96(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4294967290 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v18
        .wrapping_add(400979802 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709541040 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v27
        .wrapping_add(1188141239 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709546856 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709549712 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        .wrapping_add(859926762 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v43);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709550720 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(911555732 as u64);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v48);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709549840 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(1965141105 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v53);
    let mut v55: u64 = v16
        .wrapping_add(582149207 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709540840 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v10
        .wrapping_add(18446744073709546864 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v60
        .wrapping_add(1226345914 as u64);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v59, v62);
    let mut v64: u64 = v10
        .wrapping_add(18446744073709547064 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v65
        .wrapping_add(829136918 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v67);
    let mut v69: u64 = v25
        .wrapping_add(2074977140 as u64);
    let mut v70: u64 = v69 & (4294967295 as u64);
    let mut v71: u64 = v10
        .wrapping_add(18446744073709540936 as u64);
    prefix_write_sized::<8>(ctx, v71, v70);
    let mut v73: u64 = v23
        .wrapping_add(151443764 as u64);
    let mut v74: u64 = v73 & (4294967295 as u64);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709540824 as u64);
    prefix_write_sized::<8>(ctx, v75, v74);
    let mut v77: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v78 & (801959604 as u64);
    prefix_write_sized::<4>(ctx, v77, v79);
    let mut v81: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 & (2376282478 as u64);
    prefix_write_sized::<4>(ctx, v81, v83);
    let mut v85: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 & (1719853524 as u64);
    prefix_write_sized::<4>(ctx, v85, v87);
    let mut v89: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v90 & (1823111464 as u64);
    prefix_write_sized::<4>(ctx, v89, v91);
    let mut v93: u64 = v10
        .wrapping_add(18446744073709551256 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v94 & (3930282210 as u64);
    prefix_write_sized::<4>(ctx, v93, v95);
    let mut v97: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v98: u64 = prefix_read_sized::<4>(ctx, v97);
    let mut v99: u64 = v98 & (1164298414 as u64);
    prefix_write_sized::<4>(ctx, v97, v99);
    let mut v101: u64 = v10
        .wrapping_add(18446744073709551216 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 & (2452691828 as u64);
    prefix_write_sized::<4>(ctx, v101, v103);
    let mut v105: u64 = v10
        .wrapping_add(18446744073709551240 as u64);
    let mut v106: u64 = prefix_read_sized::<4>(ctx, v105);
    let mut v107: u64 = v106 & (1658273836 as u64);
    prefix_write_sized::<4>(ctx, v105, v107);
    let mut v109: u64 = v10
        .wrapping_add(18446744073709551264 as u64);
    let mut v110: u64 = prefix_read_sized::<4>(ctx, v109);
    let mut v111: u64 = v110 & (4149954280 as u64);
    prefix_write_sized::<4>(ctx, v109, v111);
    let mut v113: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    let mut v114: u64 = prefix_read_sized::<4>(ctx, v113);
    let mut v115: u64 = v114 & (302887528 as u64);
    prefix_write_sized::<4>(ctx, v113, v115);
    let mut v117: u64 = v3 << 32 as u64;
    let mut v118: u64 = (v117 as i64 >> 30 as u64)
        as u64;
    let mut v119: u64 = v20.wrapping_add(v118);
    let mut v120: u64 = prefix_read_sized::<4>(ctx, v119);
    let mut v121: u64 = v120 << 32 as u64;
    let mut v122: u64 = (v121 as i64 >> 32 as u64)
        as u64;
    let mut v123: u64 = p1
        .wrapping_add(2977686 as u64);
    let mut v124: u64 = v122.wrapping_add(v123);
    let mut v125: u8 = ((v124 < v123) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v126: u64 = (18446744073706573929 as u64)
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
    let mut v138: u64 = p1
        .wrapping_add(2978000 as u64);
    let mut v139: u64 = v124.wrapping_sub(p1);
    *p0 = v67;
    *v0 = v1;
    *v2 = 1131962942 as u64;
    *v4 = v124;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v56;
    *v17 = v33;
    *v19 = v31;
    *v21 = v20;
    *v22 = 2859588109 as u64;
    *v24 = v138;
    *v26 = v37;
    let mut v156: u8 = v137 << 2 as u64;
    let mut v157: u8 = v156 & 4u8;
    let mut v158: u8 = v125;
    let mut v159: u8 = v157 | v158;
    let mut v160: u8 = v159 ^ 4u8;
    let mut v161: u64 = v160 as u64;
    let mut v162: u64 = (if v130 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v163: u64 = v124 >> 56 as u64;
    let mut v164: u64 = v163 & (128 as u64);
    let mut v165: u64 = v129 >> 52 as u64;
    let mut v166: u64 = v165 & (2048 as u64);
    let mut v167: u64 = v164 | v162;
    let mut v168: u64 = v167 | v166;
    let mut v169: u64 = v168 | v161;
    *v28 = v169;
    *v29 = 2245 as u64;
    return v139;
}
pub(crate) unsafe fn temari_spc_key_setup_2d70d0(ctx: *mut super::prefix_context, 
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
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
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
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: u32 = v1 as u32;
    let mut v15: u32 = v14.wrapping_mul(5621u32);
    let mut v16: u32 = v15.wrapping_add(2404029550u32);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v11.wrapping_mul(v17);
    let mut v19: u64 = v18 >> 44 as u64;
    let mut v20: u32 = v19 as u32;
    let mut v21: u32 = v20.wrapping_mul(4294961144u32);
    let mut v22: u32 = v21.wrapping_add(v16);
    let mut v23: u64 = v22 as u64;
    let mut v24: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25.wrapping_add(v23);
    let mut v27: u64 = prefix_read_sized::<1>(ctx, v26);
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 3750739149u32;
    let mut v31: u32 = v29 << 1 as u64;
    let mut v32: u32 = v31 ^ 100u32;
    let mut v33: u32 = v32.wrapping_add(v30);
    let mut v34: u32 = v33.wrapping_mul(6419u32);
    let mut v35: u32 = v34.wrapping_add(1642851073u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v36
        .wrapping_mul(125400505 as u64);
    let mut v38: u64 = v37 >> 40 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294958528u32);
    let mut v41: u32 = v40.wrapping_add(v35);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v42 << 2 as u64;
    let mut v46: u64 = v45.wrapping_add(v44);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48 & 255u32;
    let mut v50: u32 = v49 ^ 222u32;
    let mut v51: u32 = v50 << 1 as u64;
    let mut v52: u32 = v51 & 418u32;
    let mut v53: u32 = v50.wrapping_add(2140422097u32);
    let mut v54: u32 = v53.wrapping_sub(v52);
    let mut v55: u32 = v54 ^ 982521649u32;
    let mut v56: u32 = v55 << 1 as u64;
    let mut v57: u32 = (v48 as u64 >> 8 as u64)
        as u32;
    let mut v58: u32 = v57 & 255u32;
    let mut v59: u32 = v56 & 33638406u32;
    let mut v60: u32 = v58 ^ 108u32;
    let mut v61: u32 = v60 << 1 as u64;
    let mut v62: u32 = v61 & 106u32;
    let mut v63: u32 = v60.wrapping_add(3218684213u32);
    let mut v64: u32 = v63.wrapping_sub(v62);
    let mut v65: u32 = v55.wrapping_add(429958147u32);
    let mut v66: u32 = v65.wrapping_sub(v59);
    let mut v67: u32 = v64 ^ 801454343u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 537396180u32;
    let mut v70: u32 = v67.wrapping_add(4291138026u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v66 ^ 1554287625u32;
    let mut v73: u32 = v72.wrapping_mul(5621u32);
    let mut v74: u32 = v73 ^ 2055077887u32;
    let mut v75: u32 = v72.wrapping_mul(11242u32);
    let mut v76: u32 = v75 & 1962672126u32;
    let mut v77: u32 = v74.wrapping_add(2271917867u32);
    let mut v78: u32 = v77.wrapping_add(v76);
    let mut v79: u32 = (v48 as u64 >> 16 as u64)
        as u32;
    let mut v80: u32 = v79 & 255u32;
    let mut v81: u32 = v80 ^ 175u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v71 ^ 1876529515u32;
    let mut v84: u32 = v82 & 66u32;
    let mut v85: u32 = v81.wrapping_add(162258721u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v83.wrapping_mul(5621u32);
    let mut v88: u32 = v87 ^ 4259999743u32;
    let mut v89: u32 = v83.wrapping_mul(11242u32);
    let mut v90: u32 = v89 & 2077548542u32;
    let mut v91: u32 = v88.wrapping_add(66996011u32);
    let mut v92: u32 = v91.wrapping_add(v90);
    let mut v93: u32 = v86 ^ 28040993u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 26080u32;
    let mut v96: u32 = v93.wrapping_add(3126000u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = (v48 as u64 >> 24 as u64)
        as u32;
    let mut v99: u32 = v98 ^ 77u32;
    let mut v100: u32 = v99.wrapping_mul(5621u32);
    let mut v101: u32 = v100 ^ 4009715686u32;
    let mut v102: u32 = v99.wrapping_mul(11242u32);
    let mut v103: u32 = v102 & 4116428u32;
    let mut v104: u32 = v101.wrapping_add(317280068u32);
    let mut v105: u32 = v104.wrapping_add(v103);
    let mut v106: u64 = v105 as u64;
    let mut v107: u64 = v11.wrapping_mul(v106);
    let mut v108: u64 = v107 >> 44 as u64;
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = v109.wrapping_mul(4294961144u32);
    let mut v111: u32 = v110.wrapping_add(v105);
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = v78 as u64;
    let mut v114: u64 = v11.wrapping_mul(v113);
    let mut v115: u64 = v114 >> 44 as u64;
    let mut v116: u32 = v115 as u32;
    let mut v117: u32 = v116.wrapping_mul(4294961144u32);
    let mut v118: u32 = v97 ^ 137343664u32;
    let mut v119: u32 = v117.wrapping_add(v78);
    let mut v120: u64 = v119 as u64;
    let mut v121: u32 = v118.wrapping_mul(5621u32);
    let mut v122: u32 = v121 ^ 2012207071u32;
    let mut v123: u32 = v118.wrapping_mul(11242u32);
    let mut v124: u32 = v123 & 1876930494u32;
    let mut v125: u32 = v122.wrapping_add(2314788683u32);
    let mut v126: u32 = v125.wrapping_add(v124);
    let mut v127: u64 = v126 as u64;
    let mut v128: u64 = v11.wrapping_mul(v127);
    let mut v129: u64 = v128 >> 44 as u64;
    let mut v130: u64 = v25.wrapping_add(v112);
    let mut v131: u64 = prefix_read_sized::<1>(ctx, v130);
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v132 & 255u32;
    let mut v134: u32 = v129 as u32;
    let mut v135: u32 = v134.wrapping_mul(4294961144u32);
    let mut v136: u32 = v135.wrapping_add(v126);
    let mut v137: u64 = v136 as u64;
    let mut v138: u32 = v133 ^ 50u32;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 320u32;
    let mut v141: u32 = v138.wrapping_sub(v140);
    let mut v142: u64 = v92 as u64;
    let mut v143: u64 = v11.wrapping_mul(v142);
    let mut v144: u64 = v143 >> 44 as u64;
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v145.wrapping_mul(4294961144u32);
    let mut v147: u64 = v25.wrapping_add(v137);
    let mut v148: u64 = prefix_read_sized::<1>(ctx, v147);
    let mut v149: u32 = v148 as u32;
    let mut v150: u32 = v149 & 255u32;
    let mut v151: u32 = v150 ^ 50u32;
    let mut v152: u32 = v146.wrapping_add(v92);
    let mut v153: u64 = v152 as u64;
    let mut v154: u32 = v151 << 1 as u64;
    let mut v155: u32 = v154 & 298u32;
    let mut v156: u32 = v151.wrapping_sub(v155);
    let mut v157: u32 = v141 << 16 as u64;
    let mut v158: u32 = v156 << 8 as u64;
    let mut v159: u32 = v157.wrapping_add(2745171968u32);
    let mut v160: u32 = v159 ^ 2745171968u32;
    let mut v161: u32 = v160 << 1 as u64;
    let mut v162: u32 = v161 & 1169555456u32;
    let mut v163: u32 = v158.wrapping_add(3320288512u32);
    let mut v164: u32 = v160.wrapping_add(1658573542u32);
    let mut v165: u32 = v164.wrapping_sub(v162);
    let mut v166: u32 = v163 ^ 3320288512u32;
    let mut v167: u32 = v166 << 1 as u64;
    let mut v168: u32 = v167 & 1523303936u32;
    let mut v169: u32 = v166.wrapping_add(761652066u32);
    let mut v170: u32 = v169.wrapping_sub(v168);
    let mut v171: u64 = v25.wrapping_add(v153);
    let mut v172: u64 = prefix_read_sized::<1>(ctx, v171);
    let mut v173: u64 = v172 & (255 as u64);
    let mut v174: u32 = v165 ^ 1658573542u32;
    let mut v175: u32 = v170 ^ 761652066u32;
    let mut v176: u32 = v175 | v174;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 590900482u32;
    let mut v179: u32 = v176.wrapping_add(295450241u32);
    let mut v180: u32 = v179.wrapping_sub(v178);
    let mut v181: u64 = v173 ^ (50 as u64);
    let mut v182: u64 = v181 << 1 as u64;
    let mut v183: u64 = v182 & (110 as u64);
    let mut v184: u64 = v181.wrapping_sub(v183);
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185.wrapping_add(1838906679u32);
    let mut v187: u32 = v186 ^ 1838906679u32;
    let mut v188: u32 = v180 ^ 295450241u32;
    let mut v189: u32 = v188 | v187;
    let mut v190: u32 = v14.wrapping_mul(6419u32);
    let mut v191: u32 = v190.wrapping_add(1050756132u32);
    let mut v192: u64 = v25.wrapping_add(v120);
    let mut v193: u64 = prefix_read_sized::<1>(ctx, v192);
    let mut v194: u32 = v193 as u32;
    let mut v195: u32 = v194 & 255u32;
    let mut v196: u32 = v189 << 1 as u64;
    let mut v197: u32 = v196 & 484452u32;
    let mut v198: u32 = v189.wrapping_sub(v197);
    let mut v199: u64 = v191 as u64;
    let mut v200: u64 = v199
        .wrapping_mul(125400505 as u64);
    let mut v201: u64 = v200 >> 40 as u64;
    let mut v202: u32 = v201 as u32;
    let mut v203: u32 = v202.wrapping_mul(4294958528u32);
    let mut v204: u32 = v198 << 8 as u64;
    let mut v205: u32 = v203.wrapping_add(v191);
    let mut v206: u64 = v205 as u64;
    let mut v207: u32 = v204.wrapping_add(2209493504u32);
    let mut v208: u32 = v207 ^ 2209493504u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 551645184u32;
    let mut v211: u32 = v208.wrapping_add(275822705u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v195 ^ 50u32;
    let mut v214: u32 = v195 << 1 as u64;
    let mut v215: u32 = v214 & 384u32;
    let mut v216: u32 = 0u32.wrapping_sub(v215);
    let mut v217: u32 = v213.wrapping_add(1925850560u32);
    let mut v218: u32 = v217.wrapping_sub(v215);
    let mut v219: u32 = v212 ^ 275822705u32;
    let mut v220: u32 = v218 ^ 1925850560u32;
    let mut v221: u32 = v219 | v220;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 2615131752u32;
    let mut v224: u32 = v221.wrapping_add(1307565876u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u64 = v225 as u64;
    let mut v227: u64 = v206 << 2 as u64;
    let mut v228: u64 = v227.wrapping_add(v44);
    prefix_write_sized::<4>(ctx, v228, v226);
    let mut v230: u64 = v1 & (4294967295 as u64);
    let mut v231: u8 = ((v230 == (1131963197 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v232: u64 = v1.wrapping_add(1 as u64);
    let mut v233: u32 = v7 as u32;
    let mut v234: u64 = v232 & (4294967295 as u64);
    let mut v235: u64 = v221 as u64;
    let mut v236: u64 = v216 as u64;
    let mut v237: u64 = v208 as u64;
    let mut v238: u64 = v83 as u64;
    let mut v239: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v240: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v241: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v242: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v243: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v244: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v245: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v246: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v247: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v248: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v249: u32 = v231 as u32;
    let mut v250: u32 = v233.wrapping_sub(v249);
    let mut v251: u64 = v250 as u64;
    let mut v252: u32 = v233.wrapping_add(v249);
    let mut v253: u64 = v252 as u64;
    let mut v254: u64 = v252 as i32 as u64;
    let mut v255: u64 = v254 << 2 as u64;
    let mut v256: u64 = v255.wrapping_add(v9);
    let mut v257: u64 = prefix_read_sized::<4>(ctx, v256);
    let mut v258: u64 = v257 << 32 as u64;
    let mut v259: u64 = (v258 as i64 >> 32 as u64)
        as u64;
    let mut v260: u64 = v259.wrapping_add(v13);
    let mut v261: u8 = ((v260 < v259) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v262: u64 = v13 ^ v259;
    let mut v263: u64 = v262
        ^ (18446744073709551615 as u64);
    let mut v264: u64 = v260 ^ v259;
    let mut v265: u64 = v264 & v263;
    let mut v266: u8 = ((v260 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v267: u8 = v260 as u8;
    let mut v268: u8 = (v267 as u64 >> 4 as u64)
        as u8;
    let mut v269: u8 = v268 ^ v267;
    let mut v270: u8 = (v269 as u64 >> 2 as u64)
        as u8;
    let mut v271: u8 = v270 ^ v269;
    let mut v272: u8 = (v271 as u64 >> 1 as u64)
        as u8;
    let mut v273: u8 = v272 ^ v271;
    *p0 = v260;
    *v248 = v237;
    *v0 = v234;
    *v247 = v253;
    *v246 = v235;
    *v245 = v236;
    *v2 = v3;
    *v4 = v5;
    *v244 = v44;
    *v243 = v25;
    *v242 = v120;
    *v6 = v251;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v241 = v238;
    let mut v290: u8 = v273 << 2 as u64;
    let mut v291: u8 = v290 & 4u8;
    let mut v292: u8 = v261;
    let mut v293: u8 = v291 | v292;
    let mut v294: u8 = v293 ^ 4u8;
    let mut v295: u64 = v294 as u64;
    let mut v296: u64 = (if v266 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v297: u64 = v260 >> 56 as u64;
    let mut v298: u64 = v297 & (128 as u64);
    let mut v299: u64 = v265 >> 52 as u64;
    let mut v300: u64 = v299 & (2048 as u64);
    let mut v301: u64 = v298 | v296;
    let mut v302: u64 = v301 | v300;
    let mut v303: u64 = v302 | v295;
    *v240 = v303;
    *v239 = 2245 as u64;
    let mut v306: u64 = v260.wrapping_sub(p1);
    return v306;
}
pub(crate) unsafe fn temari_spc_key_setup_2d7401(ctx: *mut super::prefix_context, 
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
    let mut v17: u64 = *v16;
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
    let mut v22: u64 = v13.wrapping_add(3 as u64);
    let mut v23: u64 = v22 & (4294967295 as u64);
    let mut v24: u64 = v6
        .wrapping_add(18446744073709541040 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v27: u64 = prefix_read_sized::<4>(ctx, v26);
    let mut v28: u64 = v25.wrapping_sub(v27);
    let mut v29: u64 = v28 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v24, v29);
    let mut v31: u64 = v6
        .wrapping_add(18446744073709546856 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v32.wrapping_sub(v34);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v36);
    let mut v38: u64 = v6
        .wrapping_add(18446744073709549712 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v43);
    let mut v45: u64 = v6
        .wrapping_add(18446744073709550720 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v46.wrapping_sub(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v50);
    let mut v52: u64 = v6
        .wrapping_add(18446744073709549840 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v6
        .wrapping_add(18446744073709551256 as u64);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v53.wrapping_sub(v55);
    let mut v57: u64 = v56 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v52, v57);
    let mut v59: u64 = v6
        .wrapping_add(18446744073709540840 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v60.wrapping_sub(v62);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v59, v64);
    let mut v66: u64 = v6
        .wrapping_add(18446744073709546864 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v6
        .wrapping_add(18446744073709551216 as u64);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v67.wrapping_sub(v69);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v66, v71);
    let mut v73: u64 = v6
        .wrapping_add(18446744073709547064 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v6
        .wrapping_add(18446744073709551240 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v74.wrapping_sub(v76);
    let mut v78: u64 = v77 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v78);
    let mut v80: u64 = v6
        .wrapping_add(18446744073709540936 as u64);
    let mut v81: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v82: u64 = v6
        .wrapping_add(18446744073709551264 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v81.wrapping_sub(v83);
    let mut v85: u64 = v84 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v80, v85);
    let mut v87: u64 = v6
        .wrapping_add(18446744073709540824 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v6
        .wrapping_add(18446744073709551392 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v88.wrapping_sub(v90);
    let mut v92: u64 = v91 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v87, v92);
    let mut v94: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u64 = v95
        .wrapping_add(615 as u64);
    let mut v97: u64 = prefix_read_sized::<1>(ctx, v96);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = v98 & 255u32;
    let mut v100: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v101: u64 = prefix_read_sized::<8>(ctx, v100);
    let mut v102: u64 = v101
        .wrapping_add(797 as u64);
    let mut v103: u64 = prefix_read_sized::<1>(ctx, v102);
    let mut v104: u64 = v103 & (255 as u64);
    let mut v105: u64 = v104 ^ (50 as u64);
    let mut v106: u64 = v105 << 1 as u64;
    let mut v107: u64 = v106 & (314 as u64);
    let mut v108: u64 = v105.wrapping_sub(v107);
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = v109.wrapping_add(1317575581u32);
    let mut v111: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v112: u64 = prefix_read_sized::<8>(ctx, v111);
    let mut v113: u64 = v112
        .wrapping_add(4400 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u32 = v114 as u32;
    let mut v116: u32 = v115 & 255u32;
    let mut v117: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v118: u64 = prefix_read_sized::<8>(ctx, v117);
    let mut v119: u64 = v118
        .wrapping_add(2974 as u64);
    let mut v120: u64 = prefix_read_sized::<1>(ctx, v119);
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 & 255u32;
    let mut v123: u32 = v122 ^ 50u32;
    let mut v124: u32 = v123 << 1 as u64;
    let mut v125: u32 = v124 & 362u32;
    let mut v126: u32 = v123.wrapping_sub(v125);
    let mut v127: u32 = v126 << 16 as u64;
    let mut v128: u32 = v116 ^ 50u32;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 304u32;
    let mut v131: u32 = v128.wrapping_sub(v130);
    let mut v132: u32 = v131 << 8 as u64;
    let mut v133: u32 = v127.wrapping_add(2528444416u32);
    let mut v134: u32 = v133 ^ 2528444416u32;
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 2122711040u32;
    let mut v137: u32 = v134.wrapping_add(1061410748u32);
    let mut v138: u32 = v137.wrapping_sub(v136);
    let mut v139: u32 = v132.wrapping_add(2504300544u32);
    let mut v140: u32 = v139 ^ 2504300544u32;
    let mut v141: u32 = v140 << 1 as u64;
    let mut v142: u32 = v141 & 284094464u32;
    let mut v143: u32 = v140.wrapping_add(1215789194u32);
    let mut v144: u32 = v143.wrapping_sub(v142);
    let mut v145: u32 = v138 ^ 1061410748u32;
    let mut v146: u32 = v144 ^ 1215789194u32;
    let mut v147: u32 = v145 | v146;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 1445105864u32;
    let mut v150: u32 = v147.wrapping_add(722552932u32);
    let mut v151: u32 = v150.wrapping_sub(v149);
    let mut v152: u32 = v151 ^ 722552932u32;
    let mut v153: u32 = v110 ^ 1317575581u32;
    let mut v154: u32 = v152 | v153;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 4462918u32;
    let mut v157: u32 = v154.wrapping_sub(v156);
    let mut v158: u32 = v157 << 8 as u64;
    let mut v159: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v160: u64 = prefix_read_sized::<8>(ctx, v159);
    let mut v161: u64 = v6
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<8>(ctx, v161, v160);
    let mut v163: u64 = v160
        .wrapping_add(3285 as u64);
    let mut v164: u64 = prefix_read_sized::<1>(ctx, v163);
    let mut v165: u32 = v164 as u32;
    let mut v166: u32 = v165 & 255u32;
    let mut v167: u32 = v158.wrapping_add(571253504u32);
    let mut v168: u32 = v167 ^ 571253504u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 1433070592u32;
    let mut v171: u32 = v168.wrapping_add(716535400u32);
    let mut v172: u32 = v171.wrapping_sub(v170);
    let mut v173: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v174: u64 = prefix_read_sized::<8>(ctx, v173);
    let mut v175: u64 = v174
        .wrapping_add(4916 as u64);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v175);
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v177 & 255u32;
    let mut v179: u64 = v6
        .wrapping_add(18446744073709551424 as u64);
    let mut v180: u64 = prefix_read_sized::<8>(ctx, v179);
    let mut v181: u64 = v180
        .wrapping_add(5462 as u64);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u32 = v178 ^ 50u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 468u32;
    let mut v188: u32 = v185.wrapping_sub(v187);
    let mut v189: u32 = v188 << 16 as u64;
    let mut v190: u32 = v166 ^ 50u32;
    let mut v191: u32 = v190 << 1 as u64;
    let mut v192: u32 = v191 & 444u32;
    let mut v193: u32 = v190.wrapping_sub(v192);
    let mut v194: u32 = v193 << 8 as u64;
    let mut v195: u32 = v189.wrapping_add(132775936u32);
    let mut v196: u32 = v195 ^ 132775936u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 2025586688u32;
    let mut v199: u32 = v196.wrapping_add(1012825261u32);
    let mut v200: u32 = v199.wrapping_sub(v198);
    let mut v201: u32 = v194.wrapping_add(2116279808u32);
    let mut v202: u32 = v201 ^ 2116279808u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 2057486336u32;
    let mut v205: u32 = 0u32.wrapping_sub(v204);
    let mut v206: u64 = v205 as u64;
    let mut v207: u32 = v202.wrapping_add(2102485202u32);
    let mut v208: u32 = v207.wrapping_sub(v204);
    let mut v209: u32 = v200 ^ 1012825261u32;
    let mut v210: u32 = v208 ^ 2102485202u32;
    let mut v211: u32 = v209 | v210;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 741793556u32;
    let mut v214: u32 = v211.wrapping_add(370896778u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v184 ^ 50u32;
    let mut v217: u32 = v216 << 1 as u64;
    let mut v218: u32 = v217 & 140u32;
    let mut v219: u32 = v216.wrapping_add(507700294u32);
    let mut v220: u32 = v219.wrapping_sub(v218);
    let mut v221: u32 = v215 ^ 370896778u32;
    let mut v222: u32 = v220 ^ 507700294u32;
    let mut v223: u32 = v221 | v222;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 16554742u32;
    let mut v226: u32 = v223.wrapping_sub(v225);
    let mut v227: u32 = v226 << 8 as u64;
    let mut v228: u32 = v227.wrapping_add(2119006976u32);
    let mut v229: u32 = v228 ^ 2119006976u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 3173970432u32;
    let mut v232: u32 = v229.wrapping_add(1586985470u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u32 = v99 ^ 50u32;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 170u32;
    let mut v237: u32 = v234.wrapping_add(1585852501u32);
    let mut v238: u32 = v237.wrapping_sub(v236);
    let mut v239: u32 = v172 ^ 716535400u32;
    let mut v240: u32 = v238 ^ 1585852501u32;
    let mut v241: u32 = v239 | v240;
    let mut v242: u64 = v241 as u64;
    let mut v243: u64 = v6
        .wrapping_add(18446744073709540888 as u64);
    prefix_write_sized::<8>(ctx, v243, v242);
    let mut v245: u32 = v241 << 1 as u64;
    let mut v246: u64 = v245 as u64;
    prefix_write_sized::<4>(ctx, v82, v246);
    let mut v248: u64 = v118
        .wrapping_add(1457 as u64);
    let mut v249: u64 = prefix_read_sized::<1>(ctx, v248);
    let mut v250: u64 = v249 & (255 as u64);
    let mut v251: u64 = v250 ^ (50 as u64);
    let mut v252: u64 = v251 << 1 as u64;
    let mut v253: u64 = v252 & (444 as u64);
    let mut v254: u64 = v251.wrapping_sub(v253);
    let mut v255: u32 = v254 as u32;
    let mut v256: u32 = v255.wrapping_add(1066185694u32);
    let mut v257: u64 = v101
        .wrapping_add(5265 as u64);
    let mut v258: u64 = prefix_read_sized::<1>(ctx, v257);
    let mut v259: u32 = v258 as u32;
    let mut v260: u32 = v259 & 255u32;
    let mut v261: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v262: u64 = prefix_read_sized::<8>(ctx, v261);
    let mut v263: u64 = v262
        .wrapping_add(2830 as u64);
    let mut v264: u64 = prefix_read_sized::<1>(ctx, v263);
    let mut v265: u32 = v264 as u32;
    let mut v266: u32 = v265 & 255u32;
    let mut v267: u32 = v260 ^ 50u32;
    let mut v268: u32 = v267 << 1 as u64;
    let mut v269: u32 = v268 & 334u32;
    let mut v270: u32 = v267.wrapping_sub(v269);
    let mut v271: u32 = v270 << 8 as u64;
    let mut v272: u32 = v233 ^ 1586985470u32;
    let mut v273: u32 = v256 ^ 1066185694u32;
    let mut v274: u32 = v272 | v273;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = v6
        .wrapping_add(18446744073709540896 as u64);
    prefix_write_sized::<8>(ctx, v276, v275);
    let mut v278: u32 = v274 << 1 as u64;
    let mut v279: u64 = v278 as u64;
    prefix_write_sized::<4>(ctx, v89, v279);
    let mut v281: u64 = v174
        .wrapping_add(2883 as u64);
    let mut v282: u64 = prefix_read_sized::<1>(ctx, v281);
    let mut v283: u32 = v282 as u32;
    let mut v284: u32 = v283 & 255u32;
    let mut v285: u32 = v284 ^ 50u32;
    let mut v286: u32 = v285 << 1 as u64;
    let mut v287: u32 = v286 & 168u32;
    let mut v288: u32 = v285.wrapping_sub(v287);
    let mut v289: u32 = v288 << 16 as u64;
    let mut v290: u64 = v118
        .wrapping_add(1123 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u32 = v291 as u32;
    let mut v293: u32 = v292 & 255u32;
    let mut v294: u32 = v289.wrapping_add(911474688u32);
    let mut v295: u32 = v294 ^ 911474688u32;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 = v296 & 1761345536u32;
    let mut v298: u32 = v295.wrapping_add(1954427951u32);
    let mut v299: u32 = v298.wrapping_sub(v297);
    let mut v300: u32 = v271.wrapping_add(92645120u32);
    let mut v301: u32 = v300 ^ 92645120u32;
    let mut v302: u32 = v301 << 1 as u64;
    let mut v303: u32 = v302 & 1626576896u32;
    let mut v304: u32 = 0u32.wrapping_sub(v303);
    let mut v305: u64 = v304 as u64;
    let mut v306: u32 = v301.wrapping_add(1887030471u32);
    let mut v307: u32 = v306.wrapping_sub(v303);
    let mut v308: u32 = v299 ^ 1954427951u32;
    let mut v309: u32 = v307 ^ 1887030471u32;
    let mut v310: u32 = v308 | v309;
    let mut v311: u32 = v310 << 1 as u64;
    let mut v312: u32 = v311 & 785372598u32;
    let mut v313: u32 = v310.wrapping_add(1466428123u32);
    let mut v314: u32 = v313.wrapping_sub(v312);
    let mut v315: u32 = v293 ^ 50u32;
    let mut v316: u64 = v315 as u64;
    let mut v317: u32 = v293 << 1 as u64;
    let mut v318: u32 = v317 & 410u32;
    let mut v319: u32 = v315.wrapping_add(1124672205u32);
    let mut v320: u32 = v319.wrapping_sub(v318);
    let mut v321: u32 = v314 ^ 1466428123u32;
    let mut v322: u32 = v320 ^ 1124672205u32;
    let mut v323: u32 = v321 | v322;
    let mut v324: u32 = v323 << 1 as u64;
    let mut v325: u32 = v324 & 1118426u32;
    let mut v326: u32 = v323.wrapping_sub(v325);
    let mut v327: u32 = v326 << 8 as u64;
    let mut v328: u32 = v327.wrapping_add(143158528u32);
    let mut v329: u32 = v328 ^ 143158528u32;
    let mut v330: u32 = v329 << 1 as u64;
    let mut v331: u32 = v330 & 1989485568u32;
    let mut v332: u32 = v329.wrapping_add(994743002u32);
    let mut v333: u32 = v332.wrapping_sub(v331);
    let mut v334: u32 = v266 ^ 50u32;
    let mut v335: u32 = v266 << 1 as u64;
    let mut v336: u32 = v335 & 266u32;
    let mut v337: u32 = v334.wrapping_add(580690821u32);
    let mut v338: u32 = v337.wrapping_sub(v336);
    let mut v339: u32 = v333 ^ 994743002u32;
    let mut v340: u32 = v338 ^ 580690821u32;
    let mut v341: u32 = v339 | v340;
    let mut v342: u64 = v341 as u64;
    let mut v343: u64 = v6
        .wrapping_add(18446744073709550512 as u64);
    prefix_write_sized::<8>(ctx, v343, v342);
    let mut v345: u32 = v341 << 1 as u64;
    let mut v346: u64 = v345 as u64;
    let mut v347: u64 = v95
        .wrapping_add(3103 as u64);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = v349 & 255u32;
    let mut v351: u32 = v350 ^ 50u32;
    let mut v352: u32 = v351 << 1 as u64;
    let mut v353: u32 = v352 & 172u32;
    let mut v354: u32 = v351.wrapping_sub(v353);
    let mut v355: u32 = v354 << 16 as u64;
    let mut v356: u64 = v174
        .wrapping_add(152 as u64);
    let mut v357: u64 = prefix_read_sized::<1>(ctx, v356);
    let mut v358: u32 = v357 as u32;
    let mut v359: u32 = v358 & 255u32;
    let mut v360: u32 = v359 ^ 50u32;
    let mut v361: u32 = v360 << 1 as u64;
    let mut v362: u32 = v361 & 30u32;
    let mut v363: u32 = v360.wrapping_sub(v362);
    let mut v364: u32 = v363 << 8 as u64;
    let mut v365: u32 = v355.wrapping_add(2538995712u32);
    let mut v366: u32 = v365 ^ 2538995712u32;
    let mut v367: u32 = v366 << 1 as u64;
    let mut v368: u32 = v367 & 1327235072u32;
    let mut v369: u32 = v366.wrapping_add(1737367506u32);
    let mut v370: u32 = v369.wrapping_sub(v368);
    let mut v371: u32 = v364.wrapping_add(516230912u32);
    let mut v372: u32 = v371 ^ 516230912u32;
    let mut v373: u32 = v372 << 1 as u64;
    let mut v374: u32 = v373 & 2054971392u32;
    let mut v375: u32 = v372.wrapping_add(1027485842u32);
    let mut v376: u32 = v375.wrapping_sub(v374);
    let mut v377: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v378: u64 = prefix_read_sized::<8>(ctx, v377);
    let mut v379: u64 = v378
        .wrapping_add(1305 as u64);
    let mut v380: u64 = prefix_read_sized::<1>(ctx, v379);
    let mut v381: u32 = v380 as u32;
    let mut v382: u32 = v381 & 255u32;
    let mut v383: u32 = v370 ^ 1737367506u32;
    let mut v384: u32 = v376 ^ 1027485842u32;
    let mut v385: u32 = v384 | v383;
    let mut v386: u32 = v385 << 1 as u64;
    let mut v387: u32 = v386 & 605089200u32;
    let mut v388: u32 = v385.wrapping_add(1376286424u32);
    let mut v389: u32 = v388.wrapping_sub(v387);
    let mut v390: u32 = v382 ^ 50u32;
    let mut v391: u32 = v390 << 1 as u64;
    let mut v392: u32 = v391 & 342u32;
    let mut v393: u32 = v390.wrapping_add(1784238251u32);
    let mut v394: u32 = v393.wrapping_sub(v392);
    let mut v395: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v396: u64 = prefix_read_sized::<8>(ctx, v395);
    let mut v397: u64 = v396
        .wrapping_add(5447 as u64);
    let mut v398: u64 = prefix_read_sized::<1>(ctx, v397);
    let mut v399: u32 = v398 as u32;
    let mut v400: u32 = v399 & 255u32;
    let mut v401: u32 = v389 ^ 1376286424u32;
    let mut v402: u32 = v394 ^ 1784238251u32;
    let mut v403: u32 = v401 | v402;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 14795472u32;
    let mut v406: u32 = v403.wrapping_sub(v405);
    let mut v407: u32 = v406 << 8 as u64;
    let mut v408: u32 = v407.wrapping_add(4041304064u32);
    let mut v409: u32 = v408 ^ 4041304064u32;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 2798275072u32;
    let mut v412: u32 = v409.wrapping_add(1399137728u32);
    let mut v413: u32 = v412.wrapping_sub(v411);
    let mut v414: u32 = v400 ^ 50u32;
    let mut v415: u32 = v414 << 1 as u64;
    let mut v416: u32 = v415 & 292u32;
    let mut v417: u32 = 0u32.wrapping_sub(v416);
    let mut v418: u64 = v417 as u64;
    let mut v419: u32 = v414.wrapping_add(1947221906u32);
    let mut v420: u32 = v419.wrapping_sub(v416);
    let mut v421: u32 = v413 ^ 1399137728u32;
    let mut v422: u32 = v420 ^ 1947221906u32;
    let mut v423: u32 = v421 | v422;
    let mut v424: u64 = v423 as u64;
    let mut v425: u32 = v423 << 1 as u64;
    let mut v426: u64 = v425 as u64;
    let mut v427: u64 = v6
        .wrapping_add(18446744073709550368 as u64);
    let mut v428: u64 = prefix_read_sized::<8>(ctx, v427);
    let mut v429: u64 = v428
        .wrapping_add(3039 as u64);
    prefix_write_sized::<1>(ctx, v429, 26 as u64);
    let mut v431: u64 = v428
        .wrapping_add(3570 as u64);
    prefix_write_sized::<1>(ctx, v431, 205 as u64);
    let mut v433: u64 = v428
        .wrapping_add(4632 as u64);
    prefix_write_sized::<1>(ctx, v433, 159 as u64);
    let mut v435: u64 = v428
        .wrapping_add(1446 as u64);
    prefix_write_sized::<1>(ctx, v435, 177 as u64);
    let mut v437: u64 = v428
        .wrapping_add(5163 as u64);
    prefix_write_sized::<1>(ctx, v437, 133 as u64);
    let mut v439: u64 = v428
        .wrapping_add(4101 as u64);
    prefix_write_sized::<1>(ctx, v439, 217 as u64);
    let mut v441: u64 = v428
        .wrapping_add(2508 as u64);
    prefix_write_sized::<1>(ctx, v441, 238 as u64);
    let mut v443: u64 = v428
        .wrapping_add(1977 as u64);
    prefix_write_sized::<1>(ctx, v443, 74 as u64);
    let mut v445: u64 = v13 << 32 as u64;
    let mut v446: u64 = (v445 as i64 >> 30 as u64)
        as u64;
    let mut v447: u64 = v446.wrapping_add(v15);
    let mut v448: u64 = prefix_read_sized::<4>(ctx, v447);
    let mut v449: u64 = v448 << 32 as u64;
    let mut v450: u64 = (v449 as i64 >> 32 as u64)
        as u64;
    let mut v451: u64 = p1
        .wrapping_add(2978817 as u64);
    let mut v452: u64 = v450.wrapping_add(v451);
    let mut v453: u8 = ((v452 < v451) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v454: u64 = (18446744073706572798 as u64)
        .wrapping_sub(p1);
    let mut v455: u64 = v454 ^ v450;
    let mut v456: u64 = v452 ^ v451;
    let mut v457: u64 = v456 & v455;
    let mut v458: u8 = ((v452 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v459: u8 = v452 as u8;
    let mut v460: u8 = (v459 as u64 >> 4 as u64)
        as u8;
    let mut v461: u8 = v460 ^ v459;
    let mut v462: u8 = (v461 as u64 >> 2 as u64)
        as u8;
    let mut v463: u8 = v462 ^ v461;
    let mut v464: u8 = (v463 as u64 >> 1 as u64)
        as u8;
    let mut v465: u8 = v464 ^ v463;
    let mut v466: u64 = p1
        .wrapping_add(2980288 as u64);
    let mut v467: u64 = v452.wrapping_sub(p1);
    *p0 = 1878188205 as u64;
    *v0 = v206;
    *v1 = v452;
    *v2 = v418;
    *v3 = v316;
    *v4 = v305;
    *v5 = v6;
    *v7 = v8;
    *v9 = v23;
    *v10 = v424;
    *v11 = v346;
    *v12 = v13;
    *v14 = 2859588109 as u64;
    *v16 = v17;
    *v18 = v426;
    *v19 = v466;
    let mut v484: u8 = v465 << 2 as u64;
    let mut v485: u8 = v484 & 4u8;
    let mut v486: u8 = v453;
    let mut v487: u8 = v485 | v486;
    let mut v488: u8 = v487 ^ 4u8;
    let mut v489: u64 = v488 as u64;
    let mut v490: u64 = (if v458 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v491: u64 = v452 >> 56 as u64;
    let mut v492: u64 = v491 & (128 as u64);
    let mut v493: u64 = v457 >> 52 as u64;
    let mut v494: u64 = v493 & (2048 as u64);
    let mut v495: u64 = v492 | v490;
    let mut v496: u64 = v495 | v494;
    let mut v497: u64 = v496 | v489;
    *v20 = v497;
    *v21 = 2245 as u64;
    return v467;
}
pub(crate) unsafe fn temari_spc_key_setup_2d79c0(ctx: *mut super::prefix_context, 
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
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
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
    let mut v26: u32 = v0 as u32;
    let mut v27: u32 = v26.wrapping_mul(5621u32);
    let mut v28: u32 = v27.wrapping_add(4062204203u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v18.wrapping_mul(v29);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = (v40 as u64 >> 3 as u64)
        as u32;
    let mut v42: u32 = v41 & 31u32;
    let mut v43: u32 = v42 ^ 6u32;
    let mut v44: u32 = v43.wrapping_mul(6u32);
    let mut v45: u32 = v44 & 246u32;
    let mut v46: u32 = v43.wrapping_mul(3u32);
    let mut v47: u32 = v46 ^ 251u32;
    let mut v48: u32 = v45.wrapping_add(v47);
    let mut v49: u32 = v48.wrapping_add(3u32);
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 2u32;
    let mut v52: u64 = v51 as u64;
    let mut v53: u32 = v49 & 7u32;
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v54.wrapping_sub(v52);
    let mut v56: u64 = v55.wrapping_add(57 as u64);
    let mut v57: u8 = v48 as u8;
    let mut v58: u8 = v57.wrapping_add(2u8);
    let mut v59: u8 = v58 & 7u8;
    let mut v60: u8 = v47 as u8;
    let mut v61: u8 = v60 << 1 as u64;
    let mut v62: u8 = v61 & 2u8;
    let mut v63: u8 = v59.wrapping_sub(v62);
    let mut v64: u8 = v63.wrapping_add(57u8);
    let mut v65: u8 = v56 as u8;
    let mut v66: u32 = v40 & 255u32;
    let mut v67: u32 = v66 ^ 50u32;
    let mut v68: u32 = v67.wrapping_mul(6u32);
    let mut v69: u32 = v67.wrapping_mul(3u32);
    let mut v70: u32 = v69 ^ 4294967295u32;
    let mut v71: u32 = v68.wrapping_add(v70);
    let mut v72: u64 = v71 as u64;
    let mut v73: u64 = v72 << 1 as u64;
    let mut v74: u64 = (2 as u64)
        .wrapping_sub(v73);
    let mut v75: u64 = v74 | (245 as u64);
    let mut v76: u32 = v71.wrapping_add(6u32);
    let mut v77: u32 = v76 & 7u32;
    let mut v78: u32 = v77.wrapping_add(110u32);
    let mut v79: u64 = v78 as u64;
    let mut v80: u64 = v75.wrapping_add(v79);
    let mut v81: u8 = v80 as u8;
    let mut v82: u8 = v64 ^ v81;
    let mut v83: u8 = ((v82 as i32
        == 84 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u64 = v80 << 1 as u64;
    let mut v85: u64 = v84 & (42 as u64);
    let mut v86: u64 = v85 ^ (10 as u64);
    let mut v87: u64 = v80 & (127 as u64);
    let mut v88: u64 = v87 ^ (1773849912 as u64);
    let mut v89: u64 = v86.wrapping_add(v88);
    let mut v90: u32 = v89 as u32;
    let mut v91: u32 = v90.wrapping_mul(5621u32);
    let mut v92: u8 = (if v83 as i32 != 0 {
        v65 as i32
    } else {
        v64 as i32
    }) as u8;
    let mut v93: u8 = v92 ^ 57u8;
    let mut v94: u32 = v93 as u32;
    let mut v95: u32 = v94 ^ 1608236863u32;
    let mut v96: u32 = v94 << 1 as u64;
    let mut v97: u32 = v96 & 126u32;
    let mut v98: u32 = v97.wrapping_add(v95);
    let mut v99: u32 = v98.wrapping_mul(5621u32);
    let mut v100: u32 = v91.wrapping_add(2116578050u32);
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = v18.wrapping_mul(v101);
    let mut v103: u64 = v102 >> 44 as u64;
    let mut v104: u32 = v99.wrapping_add(1019786256u32);
    let mut v105: u32 = v103 as u32;
    let mut v106: u32 = v105.wrapping_mul(4294961144u32);
    let mut v107: u64 = v104 as u64;
    let mut v108: u64 = v18.wrapping_mul(v107);
    let mut v109: u64 = v108 >> 44 as u64;
    let mut v110: u32 = v109 as u32;
    let mut v111: u32 = v110.wrapping_mul(4294961144u32);
    let mut v112: u32 = v106.wrapping_add(v100);
    let mut v113: u64 = v112 as u64;
    let mut v114: u32 = v111.wrapping_add(v104);
    let mut v115: u64 = v114 as u64;
    let mut v116: u64 = v37.wrapping_add(v115);
    let mut v117: u64 = prefix_read_sized::<1>(ctx, v116);
    let mut v118: u64 = v37.wrapping_add(v113);
    let mut v119: u64 = prefix_read_sized::<1>(ctx, v118);
    let mut v120: u64 = v0 & (4294967295 as u64);
    let mut v121: u8 = ((v120 == (1878188332 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v122: u64 = v0.wrapping_add(1 as u64);
    let mut v123: u64 = v119 ^ v117;
    let mut v124: u64 = v123 & (255 as u64);
    let mut v125: u64 = v124 ^ (50 as u64);
    let mut v126: u64 = v122 & (4294967295 as u64);
    let mut v127: u64 = (if v121 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v128: u32 = v121 as u32;
    let mut v129: u32 = v11 as u32;
    let mut v130: u32 = v129.wrapping_add(v128);
    let mut v131: u64 = v130 as u64;
    prefix_write_sized::<1>(ctx, v118, v125);
    let mut v133: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v134: u64 = v130 as i32 as u64;
    let mut v135: u64 = v134 << 2 as u64;
    let mut v136: u64 = v135.wrapping_add(v133);
    let mut v137: u64 = prefix_read_sized::<4>(ctx, v136);
    let mut v138: u64 = v137 << 32 as u64;
    let mut v139: u64 = (v138 as i64 >> 32 as u64)
        as u64;
    let mut v140: u64 = v139.wrapping_add(v23);
    let mut v141: u8 = ((v140 < v139) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v142: u64 = v23 ^ v139;
    let mut v143: u64 = v142
        ^ (18446744073709551615 as u64);
    let mut v144: u64 = v140 ^ v139;
    let mut v145: u64 = v144 & v143;
    let mut v146: u8 = ((v140 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v147: u8 = v140 as u8;
    let mut v148: u8 = (v147 as u64 >> 4 as u64)
        as u8;
    let mut v149: u8 = v148 ^ v147;
    let mut v150: u8 = (v149 as u64 >> 2 as u64)
        as u8;
    let mut v151: u8 = v150 ^ v149;
    let mut v152: u8 = (v151 as u64 >> 1 as u64)
        as u8;
    let mut v153: u8 = v152 ^ v151;
    let mut v154: u64 = v127 << 2 as u64;
    let mut v155: u64 = v154.wrapping_add(v11);
    let mut v156: u64 = v155 & (4294967295 as u64);
    *p0 = v126;
    *v1 = v52;
    *v2 = v140;
    *v3 = v125;
    *v4 = v131;
    *v5 = v127;
    *v6 = v7;
    *v8 = v9;
    *v10 = v156;
    *v12 = v13;
    *v14 = v15;
    *v16 = v133;
    *v17 = v18;
    *v19 = v56;
    *v20 = v21;
    *v22 = v23;
    let mut v173: u8 = v153 << 2 as u64;
    let mut v174: u8 = v173 & 4u8;
    let mut v175: u8 = v141;
    let mut v176: u8 = v174 | v175;
    let mut v177: u8 = v176 ^ 4u8;
    let mut v178: u64 = v177 as u64;
    let mut v179: u64 = (if v146 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v180: u64 = v140 >> 56 as u64;
    let mut v181: u64 = v180 & (128 as u64);
    let mut v182: u64 = v145 >> 52 as u64;
    let mut v183: u64 = v182 & (2048 as u64);
    let mut v184: u64 = v181 | v179;
    let mut v185: u64 = v184 | v183;
    let mut v186: u64 = v185 | v178;
    *v24 = v186;
    *v25 = 2245 as u64;
    let mut v189: u64 = v140.wrapping_sub(p1);
    return v189;
}
pub(crate) unsafe fn temari_spc_key_setup_2d7b17(ctx: *mut super::prefix_context, 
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
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
        .wrapping_add(18446744073709540888 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28
        .wrapping_add(1323982492 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709540896 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(1878726840 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709550512 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(1255467049 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v38);
    let mut v40: u64 = v15
        .wrapping_add(1348598384 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v43 & (2647964984 as u64);
    let mut v45: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 & (3757453680 as u64);
    prefix_write_sized::<4>(ctx, v45, v47);
    let mut v49: u64 = v17 & (2510934098 as u64);
    let mut v50: u64 = v23 & (2697196768 as u64);
    let mut v51: u64 = v13 << 32 as u64;
    let mut v52: u64 = v13
        .wrapping_add(4294967292 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = (v51 as i64 >> 30 as u64)
        as u64;
    let mut v55: u64 = v19.wrapping_add(v54);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v56 << 32 as u64;
    let mut v58: u64 = (v57 as i64 >> 32 as u64)
        as u64;
    let mut v59: u64 = p1
        .wrapping_add(2980631 as u64);
    let mut v60: u64 = v58.wrapping_add(v59);
    let mut v61: u8 = ((v60 < v59) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v62: u64 = (18446744073706570984 as u64)
        .wrapping_sub(p1);
    let mut v63: u64 = v62 ^ v58;
    let mut v64: u64 = v60 ^ v59;
    let mut v65: u64 = v64 & v63;
    let mut v66: u8 = ((v60 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v67: u8 = v60 as u8;
    let mut v68: u8 = (v67 as u64 >> 4 as u64) as u8;
    let mut v69: u8 = v68 ^ v67;
    let mut v70: u8 = (v69 as u64 >> 2 as u64) as u8;
    let mut v71: u8 = v70 ^ v69;
    let mut v72: u8 = (v71 as u64 >> 1 as u64) as u8;
    let mut v73: u8 = v72 ^ v71;
    let mut v74: u64 = p1
        .wrapping_add(2980768 as u64);
    let mut v75: u64 = v60.wrapping_sub(p1);
    *p0 = 2706103 as u64;
    *v0 = v1;
    *v2 = v74;
    *v3 = v60;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v53;
    *v14 = v41;
    *v16 = v49;
    *v18 = v19;
    *v20 = v34;
    *v21 = v44;
    *v22 = v50;
    *v24 = v30;
    let mut v92: u8 = v73 << 2 as u64;
    let mut v93: u8 = v92 & 4u8;
    let mut v94: u8 = v61;
    let mut v95: u8 = v93 | v94;
    let mut v96: u8 = v95 ^ 4u8;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = (if v66 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v99: u64 = v60 >> 56 as u64;
    let mut v100: u64 = v99 & (128 as u64);
    let mut v101: u64 = v65 >> 52 as u64;
    let mut v102: u64 = v101 & (2048 as u64);
    let mut v103: u64 = v100 | v98;
    let mut v104: u64 = v103 | v102;
    let mut v105: u64 = v104 | v97;
    *v25 = v105;
    *v26 = 2245 as u64;
    return v75;
}
pub(crate) unsafe fn temari_spc_key_setup_2d7ba0(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(4140577321u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u32 = v24.wrapping_add(4155469401u32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        .wrapping_mul(125400505 as u64);
    let mut v36: u64 = v35 >> 40 as u64;
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_mul(4294958528u32);
    let mut v39: u32 = v33.wrapping_add(v38);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v32 << 2 as u64;
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v40 << 2 as u64;
    let mut v48: u64 = v42.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v48, v46);
    let mut v50: u64 = v0 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (2706358 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u32 = v8 as u32;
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
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v8.wrapping_add(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u32 = v51 as u32;
    let mut v65: u32 = v54.wrapping_add(v64);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v65 as i32 as u64;
    let mut v68: u64 = v67 << 2 as u64;
    let mut v69: u64 = v68.wrapping_add(v14);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v2);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v2 ^ v72;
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
    *v60 = v42;
    *v1 = v2;
    *v59 = v73;
    *v58 = v66;
    *v57 = v46;
    *v3 = v4;
    *v5 = v6;
    *v7 = v63;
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
    *v56 = v116;
    *v55 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2d7c1f(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v28.wrapping_sub(v24);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709540888 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v22.wrapping_sub(v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709540896 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709550512 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_sub(v18);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v16.wrapping_sub(v26);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709534496 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v14 << 32 as u64;
    let mut v51: u64 = v14
        .wrapping_add(4294967289 as u64);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u64 = (v50 as i64 >> 30 as u64)
        as u64;
    let mut v54: u64 = v20.wrapping_add(v53);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 32 as u64)
        as u64;
    let mut v58: u64 = p1
        .wrapping_add(2980895 as u64);
    let mut v59: u64 = v57.wrapping_add(v58);
    let mut v60: u8 = ((v59 < v58) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v61: u64 = (18446744073706570720 as u64)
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
    let mut v73: u64 = v59.wrapping_sub(p1);
    *p0 = v57;
    *v0 = v1;
    *v2 = v59;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v52;
    *v15 = v47;
    *v17 = 2859588109 as u64;
    *v19 = v20;
    *v21 = v38;
    *v23 = 1975428524 as u64;
    *v25 = v26;
    *v27 = v32;
    let mut v90: u8 = v72 << 2 as u64;
    let mut v91: u8 = v90 & 4u8;
    let mut v92: u8 = v60;
    let mut v93: u8 = v91 | v92;
    let mut v94: u8 = v93 ^ 4u8;
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = (if v65 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v97: u64 = v59 >> 56 as u64;
    let mut v98: u64 = v97 & (128 as u64);
    let mut v99: u64 = v64 >> 52 as u64;
    let mut v100: u64 = v99 & (2048 as u64);
    let mut v101: u64 = v98 | v96;
    let mut v102: u64 = v101 | v100;
    let mut v103: u64 = v102 | v95;
    *v29 = v103;
    *v30 = 2245 as u64;
    return v73;
}
pub(crate) unsafe fn temari_spc_key_setup_2d7c80(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u32 = v9 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(2927887912u32);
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
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24 & 255u32;
    let mut v26: u32 = v25 ^ 2107608781u32;
    let mut v27: u32 = v25 << 1 as u64;
    let mut v28: u32 = v27 ^ 100u32;
    let mut v29: u32 = v28.wrapping_add(v26);
    let mut v30: u32 = v29.wrapping_mul(6419u32);
    let mut v31: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(1510 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u32 = v30.wrapping_add(428921164u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v36
        .wrapping_mul(125400505 as u64);
    let mut v38: u64 = v37 >> 40 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294958528u32);
    let mut v41: u32 = v40.wrapping_add(v35);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(4840 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v42 << 2 as u64;
    let mut v50: u64 = v49.wrapping_add(v44);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u32 = v51 as u32;
    let mut v53: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1161 as u64);
    let mut v56: u64 = prefix_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v56 & (255 as u64);
    let mut v58: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v58, v57);
    let mut v60: u32 = v52 & 255u32;
    let mut v61: u32 = (v52 as u64 >> 8 as u64)
        as u32;
    let mut v62: u32 = v61 & 255u32;
    let mut v63: u32 = v52 << 1 as u64;
    let mut v64: u32 = v63 & 166u32;
    let mut v65: u32 = v60.wrapping_add(1404958291u32);
    let mut v66: u32 = v65.wrapping_sub(v64);
    let mut v67: u32 = v66 ^ 331216499u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 2147484112u32;
    let mut v70: u32 = v67.wrapping_add(1694554344u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v71 ^ 620812540u32;
    let mut v73: u32 = v72.wrapping_mul(5621u32);
    let mut v74: u32 = (v52 as u64 >> 16 as u64)
        as u32;
    let mut v75: u32 = v74 & 255u32;
    let mut v76: u32 = v75 ^ 248u32;
    let mut v77: u32 = v72.wrapping_mul(11242u32);
    let mut v78: u32 = v76 << 1 as u64;
    let mut v79: u32 = v78 & 124u32;
    let mut v80: u32 = v73 ^ 3689656187u32;
    let mut v81: u32 = v76.wrapping_add(500572734u32);
    let mut v82: u32 = v81.wrapping_sub(v79);
    let mut v83: u32 = v82 ^ 167141935u32;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v77 & 936861430u32;
    let mut v86: u32 = v84 & 541065536u32;
    let mut v87: u32 = v83.wrapping_add(951195808u32);
    let mut v88: u32 = v87.wrapping_sub(v86);
    let mut v89: u32 = v80.wrapping_add(637339567u32);
    let mut v90: u32 = v89.wrapping_add(v85);
    let mut v91: u32 = v88 ^ 747788454u32;
    let mut v92: u32 = v91.wrapping_mul(5621u32);
    let mut v93: u32 = v91.wrapping_mul(11242u32);
    let mut v94: u32 = v92 ^ 2147147032u32;
    let mut v95: u32 = v62 ^ 6u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 148u32;
    let mut v98: u32 = v93 & 2146810416u32;
    let mut v99: u32 = v95.wrapping_add(14040394u32);
    let mut v100: u32 = v99.wrapping_sub(v97);
    let mut v101: u32 = v100 ^ 6192259u32;
    let mut v102: u32 = v94.wrapping_add(2179848722u32);
    let mut v103: u32 = v102.wrapping_add(v98);
    let mut v104: u32 = v101 << 1 as u64;
    let mut v105: u32 = v104 & 33786u32;
    let mut v106: u64 = v103 as u64;
    let mut v107: u64 = v7.wrapping_mul(v106);
    let mut v108: u32 = v101.wrapping_add(138859005u32);
    let mut v109: u32 = v108.wrapping_sub(v105);
    let mut v110: u32 = (v52 as u64 >> 24 as u64)
        as u32;
    let mut v111: u32 = v110 ^ 77u32;
    let mut v112: u32 = v111.wrapping_mul(5621u32);
    let mut v113: u64 = v107 >> 44 as u64;
    let mut v114: u32 = v112 ^ 2684075987u32;
    let mut v115: u32 = v111.wrapping_mul(11242u32);
    let mut v116: u32 = v115 & 3637158u32;
    let mut v117: u32 = v113 as u32;
    let mut v118: u32 = v117.wrapping_mul(4294961144u32);
    let mut v119: u32 = v114.wrapping_add(1642919767u32);
    let mut v120: u32 = v119.wrapping_add(v116);
    let mut v121: u64 = v120 as u64;
    let mut v122: u64 = v7.wrapping_mul(v121);
    let mut v123: u64 = v122 >> 44 as u64;
    let mut v124: u32 = v118.wrapping_add(v103);
    let mut v125: u64 = v124 as u64;
    let mut v126: u32 = v123 as u32;
    let mut v127: u32 = v126.wrapping_mul(4294961144u32);
    let mut v128: u32 = v127.wrapping_add(v120);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v21.wrapping_add(v129);
    let mut v131: u64 = prefix_read_sized::<1>(ctx, v130);
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v132 & 255u32;
    let mut v134: u64 = v21.wrapping_add(v125);
    let mut v135: u64 = prefix_read_sized::<1>(ctx, v134);
    let mut v136: u32 = v135 as u32;
    let mut v137: u32 = v136 & 255u32;
    let mut v138: u32 = v109 ^ 147755245u32;
    let mut v139: u32 = v138.wrapping_mul(5621u32);
    let mut v140: u32 = v138.wrapping_mul(11242u32);
    let mut v141: u32 = v139 ^ 4004496895u32;
    let mut v142: u32 = v140 & 1566542846u32;
    let mut v143: u32 = v133 ^ 50u32;
    let mut v144: u32 = v143 << 1 as u64;
    let mut v145: u32 = v144 & 490u32;
    let mut v146: u32 = v143.wrapping_sub(v145);
    let mut v147: u32 = v146 << 16 as u64;
    let mut v148: u32 = v137 ^ 50u32;
    let mut v149: u32 = v137 << 1 as u64;
    let mut v150: u32 = v149 & 264u32;
    let mut v151: u32 = v148.wrapping_sub(v150);
    let mut v152: u32 = v141.wrapping_add(322498859u32);
    let mut v153: u32 = v152.wrapping_add(v142);
    let mut v154: u32 = v151 << 8 as u64;
    let mut v155: u64 = v153 as u64;
    let mut v156: u64 = v7.wrapping_mul(v155);
    let mut v157: u64 = v156 >> 44 as u64;
    let mut v158: u32 = v157 as u32;
    let mut v159: u32 = v158.wrapping_mul(4294961144u32);
    let mut v160: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v160);
    let mut v162: u64 = v161
        .wrapping_add(3998 as u64);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u32 = v159.wrapping_add(v153);
    let mut v165: u64 = v164 as u64;
    let mut v166: u32 = v147.wrapping_add(2700410880u32);
    let mut v167: u32 = v166 ^ 2700410880u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 201195520u32;
    let mut v170: u32 = v154.wrapping_add(1634042880u32);
    let mut v171: u32 = v167.wrapping_add(1174367558u32);
    let mut v172: u32 = v171.wrapping_sub(v169);
    let mut v173: u32 = v170 ^ 1634042880u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174 & 624887808u32;
    let mut v176: u32 = v173.wrapping_add(1386185960u32);
    let mut v177: u32 = v176.wrapping_sub(v175);
    let mut v178: u64 = v90 as u64;
    let mut v179: u64 = v7.wrapping_mul(v178);
    let mut v180: u64 = v179 >> 44 as u64;
    let mut v181: u32 = v180 as u32;
    let mut v182: u32 = v181.wrapping_mul(4294961144u32);
    let mut v183: u64 = v21.wrapping_add(v165);
    let mut v184: u64 = prefix_read_sized::<1>(ctx, v183);
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185 & 255u32;
    let mut v187: u32 = v172 ^ 1174367558u32;
    let mut v188: u32 = v177 ^ 1386185960u32;
    let mut v189: u32 = v182.wrapping_add(v90);
    let mut v190: u64 = v189 as u64;
    let mut v191: u32 = v188 | v187;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 1362915504u32;
    let mut v194: u32 = v191.wrapping_add(681457752u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u32 = v186 ^ 50u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v199: u64 = prefix_read_sized::<8>(ctx, v198);
    let mut v200: u64 = v199
        .wrapping_add(1146 as u64);
    let mut v201: u64 = prefix_read_sized::<1>(ctx, v200);
    let mut v202: u32 = v197 & 124u32;
    let mut v203: u32 = v196.wrapping_add(59751486u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u32 = v10.wrapping_mul(6419u32);
    let mut v206: u32 = v195 ^ 681457752u32;
    let mut v207: u32 = v204 ^ 59751486u32;
    let mut v208: u32 = v206 | v207;
    let mut v209: u32 = v205.wrapping_add(2798945530u32);
    let mut v210: u64 = v209 as u64;
    let mut v211: u64 = v210
        .wrapping_mul(125400505 as u64);
    let mut v212: u64 = v211 >> 40 as u64;
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213.wrapping_mul(4294958528u32);
    let mut v215: u64 = v21.wrapping_add(v190);
    let mut v216: u64 = prefix_read_sized::<1>(ctx, v215);
    let mut v217: u32 = v216 as u32;
    let mut v218: u32 = v217 & 255u32;
    let mut v219: u32 = v208 << 1 as u64;
    let mut v220: u32 = v219 & 458662u32;
    let mut v221: u32 = v208.wrapping_sub(v220);
    let mut v222: u32 = v214.wrapping_add(v209);
    let mut v223: u64 = v222 as u64;
    let mut v224: u32 = v221 << 8 as u64;
    let mut v225: u32 = v224.wrapping_add(2206192384u32);
    let mut v226: u32 = v225 ^ 2206192384u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 972755968u32;
    let mut v229: u32 = v218 ^ 50u32;
    let mut v230: u32 = v226.wrapping_add(486378023u32);
    let mut v231: u32 = v230.wrapping_sub(v228);
    let mut v232: u32 = v229 << 1 as u64;
    let mut v233: u32 = v232 & 30u32;
    let mut v234: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v235: u64 = prefix_read_sized::<8>(ctx, v234);
    let mut v236: u64 = v235
        .wrapping_add(2792 as u64);
    let mut v237: u64 = prefix_read_sized::<1>(ctx, v236);
    let mut v238: u32 = v229.wrapping_add(1991631887u32);
    let mut v239: u32 = v238.wrapping_sub(v233);
    let mut v240: u32 = v231 ^ 486378023u32;
    let mut v241: u32 = v239 ^ 1991631887u32;
    let mut v242: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v243: u64 = prefix_read_sized::<8>(ctx, v242);
    let mut v244: u64 = v243
        .wrapping_add(4529 as u64);
    let mut v245: u64 = prefix_read_sized::<1>(ctx, v244);
    let mut v246: u32 = v240 | v241;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 2615131752u32;
    let mut v249: u32 = v246.wrapping_add(1307565876u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u64 = v250 as u64;
    let mut v252: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v253: u64 = prefix_read_sized::<8>(ctx, v252);
    let mut v254: u64 = v253
        .wrapping_add(5333 as u64);
    let mut v255: u64 = prefix_read_sized::<1>(ctx, v254);
    let mut v256: u64 = v223 << 2 as u64;
    let mut v257: u64 = v256.wrapping_add(v44);
    prefix_write_sized::<4>(ctx, v257, v251);
    let mut v259: u64 = v9 & (4294967295 as u64);
    let mut v260: u8 = ((v259 == (1975428779 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v261: u64 = v9.wrapping_add(1 as u64);
    let mut v262: u64 = v261 & (4294967295 as u64);
    let mut v263: u64 = v255 & (255 as u64);
    let mut v264: u64 = v245 & (255 as u64);
    let mut v265: u64 = v237 & (255 as u64);
    let mut v266: u64 = v201 & (255 as u64);
    let mut v267: u64 = v163 & (255 as u64);
    let mut v268: u64 = v48 & (255 as u64);
    let mut v269: u64 = v34 & (255 as u64);
    let mut v270: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v271: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v272: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v277: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v278: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v279: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v280: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v281: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v282: u64 = (if v260 as i32 != 0 {
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v283: u64 = v282.wrapping_add(v5);
    let mut v284: u64 = v283 & (4294967295 as u64);
    let mut v285: u64 = v260 as u64;
    let mut v286: u64 = v5.wrapping_add(v285);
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
        .wrapping_add(2980992 as u64);
    let mut v295: u64 = v293.wrapping_add(v294);
    let mut v296: u8 = ((v295 < v293) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v297: u64 = (18446744073706570623 as u64)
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
    *p0 = v264;
    *v281 = v294;
    *v280 = v262;
    *v279 = v295;
    *v278 = v265;
    *v277 = v266;
    *v0 = v1;
    *v2 = v3;
    *v4 = v284;
    *v276 = v263;
    *v6 = v7;
    *v275 = v268;
    *v274 = v267;
    *v8 = v262;
    *v273 = v269;
    *v272 = v44;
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
    *v271 = v338;
    *v270 = 2245 as u64;
    let mut v341: u64 = v295.wrapping_sub(p1);
    return v341;
}
pub(crate) unsafe fn temari_spc_key_setup_2d8032(ctx: *mut super::prefix_context, 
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
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v28: u64 = v13
        .wrapping_add(4294967292 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v23 ^ (50 as u64);
    let mut v31: u64 = v23 << 1 as u64;
    let mut v32: u64 = v31 & (65418 as u64);
    let mut v33: u64 = v30.wrapping_sub(v32);
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34 << 16 as u64;
    let mut v36: u32 = v18 as u32;
    let mut v37: u32 = v36 ^ 50u32;
    let mut v38: u32 = v37 << 1 as u64;
    let mut v39: u32 = v38 & 40u32;
    let mut v40: u32 = v37.wrapping_sub(v39);
    let mut v41: u32 = v40 << 8 as u64;
    let mut v42: u32 = v35.wrapping_add(717553664u32);
    let mut v43: u32 = v42 ^ 717553664u32;
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v44 & 1607729152u32;
    let mut v46: u32 = v43.wrapping_add(803902003u32);
    let mut v47: u32 = v46.wrapping_sub(v45);
    let mut v48: u32 = v41.wrapping_add(461575168u32);
    let mut v49: u32 = v48 ^ 461575168u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 3197670400u32;
    let mut v52: u32 = v49.wrapping_add(1598835428u32);
    let mut v53: u32 = v52.wrapping_sub(v51);
    let mut v54: u32 = v47 ^ 803902003u32;
    let mut v55: u32 = v53 ^ 1598835428u32;
    let mut v56: u32 = v54 | v55;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 1551369590u32;
    let mut v59: u32 = v56.wrapping_add(775684795u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u32 = v62 as u32;
    let mut v64: u32 = v63 ^ 50u32;
    let mut v65: u64 = v64 as u64;
    let mut v66: u32 = v64 << 1 as u64;
    let mut v67: u32 = v66 & 4294967246u32;
    let mut v68: u32 = v64.wrapping_add(1304953831u32);
    let mut v69: u32 = v68.wrapping_sub(v67);
    let mut v70: u32 = v60 ^ 775684795u32;
    let mut v71: u32 = v69 ^ 1304953831u32;
    let mut v72: u32 = v70 | v71;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 10802760u32;
    let mut v75: u32 = v72.wrapping_sub(v74);
    let mut v76: u32 = v75 << 8 as u64;
    let mut v77: u32 = v76.wrapping_add(1382753280u32);
    let mut v78: u32 = v77 ^ 1382753280u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 3851035648u32;
    let mut v81: u32 = v78.wrapping_add(1925517873u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = v20 as u32;
    let mut v84: u32 = v83 ^ 50u32;
    let mut v85: u64 = v84 as u64;
    let mut v86: u32 = v84 << 1 as u64;
    let mut v87: u32 = v86 & 158u32;
    let mut v88: u32 = v84.wrapping_add(582090831u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v82 ^ 1925517873u32;
    let mut v91: u32 = v89 ^ 582090831u32;
    let mut v92: u32 = v90 | v91;
    let mut v93: u64 = v92 as u64;
    let mut v94: u32 = v92 << 1 as u64;
    let mut v95: u64 = v94 as u64;
    let mut v96: u32 = v7 as u32;
    let mut v97: u32 = v96 ^ 50u32;
    let mut v98: u64 = v97 as u64;
    let mut v99: u32 = v97 << 1 as u64;
    let mut v100: u32 = v99 & 132u32;
    let mut v101: u32 = v97.wrapping_add(684956738u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u32 = v5 as u32;
    let mut v104: u32 = v103 ^ 50u32;
    let mut v105: u32 = v104 << 1 as u64;
    let mut v106: u32 = v105 & 354u32;
    let mut v107: u32 = v104.wrapping_sub(v106);
    let mut v108: u32 = v107 << 16 as u64;
    let mut v109: u32 = v0 as u32;
    let mut v110: u32 = v109 ^ 50u32;
    let mut v111: u32 = v110 << 1 as u64;
    let mut v112: u32 = v111 & 16777156u32;
    let mut v113: u32 = v110.wrapping_sub(v112);
    let mut v114: u32 = v113 << 8 as u64;
    let mut v115: u32 = v108.wrapping_add(4273012736u32);
    let mut v116: u32 = v115 ^ 4273012736u32;
    let mut v117: u64 = v116 as u64;
    let mut v118: u32 = v116 << 1 as u64;
    let mut v119: u32 = v118 & 15859712u32;
    let mut v120: u32 = v116.wrapping_add(7987281u32);
    let mut v121: u32 = v120.wrapping_sub(v119);
    let mut v122: u32 = v114.wrapping_add(3720471040u32);
    let mut v123: u32 = v122 ^ 3720471040u32;
    let mut v124: u32 = v123 << 1 as u64;
    let mut v125: u32 = v124 & 191300096u32;
    let mut v126: u32 = v123.wrapping_add(95650151u32);
    let mut v127: u32 = v126.wrapping_sub(v125);
    let mut v128: u32 = v121 ^ 7987281u32;
    let mut v129: u32 = v127 ^ 95650151u32;
    let mut v130: u32 = v128 | v129;
    let mut v131: u32 = v130 << 1 as u64;
    let mut v132: u32 = v131 & 3259801860u32;
    let mut v133: u32 = v130.wrapping_add(1629900930u32);
    let mut v134: u32 = v133.wrapping_sub(v132);
    let mut v135: u32 = v15 as u32;
    let mut v136: u32 = v135 ^ 50u32;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 4294967238u32;
    let mut v139: u32 = v136.wrapping_add(328711907u32);
    let mut v140: u32 = v139.wrapping_sub(v138);
    let mut v141: u32 = v134 ^ 1629900930u32;
    let mut v142: u32 = v140 ^ 328711907u32;
    let mut v143: u32 = v141 | v142;
    let mut v144: u32 = v143 << 1 as u64;
    let mut v145: u32 = v144 & 15588770u32;
    let mut v146: u32 = v143.wrapping_sub(v145);
    let mut v147: u32 = v146 << 8 as u64;
    let mut v148: u32 = v147.wrapping_add(1995362560u32);
    let mut v149: u32 = v148 ^ 1995362560u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 4239825920u32;
    let mut v152: u32 = v149.wrapping_add(2119912984u32);
    let mut v153: u32 = v152.wrapping_sub(v151);
    let mut v154: u32 = v153 ^ 2119912984u32;
    let mut v155: u32 = v102 ^ 684956738u32;
    let mut v156: u32 = v154 | v155;
    let mut v157: u64 = v156 as u64;
    let mut v158: u32 = v156 << 1 as u64;
    let mut v159: u64 = v158 as u64;
    let mut v160: u64 = v13 << 32 as u64;
    let mut v161: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v162: u64 = (v160 as i64 >> 30 as u64)
        as u64;
    let mut v163: u64 = v162.wrapping_add(v161);
    let mut v164: u64 = prefix_read_sized::<4>(ctx, v163);
    let mut v165: u64 = v164 << 32 as u64;
    let mut v166: u64 = (v165 as i64 >> 32 as u64)
        as u64;
    let mut v167: u64 = p1
        .wrapping_add(2981938 as u64);
    let mut v168: u64 = v166.wrapping_add(v167);
    let mut v169: u8 = ((v168 < v167) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v170: u64 = (18446744073706569677 as u64)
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
    let mut v182: u64 = p1
        .wrapping_add(2982496 as u64);
    let mut v183: u64 = v168.wrapping_sub(p1);
    *p0 = 1800831147 as u64;
    *v1 = v65;
    *v2 = v182;
    *v3 = v168;
    *v4 = v117;
    *v6 = v98;
    *v8 = v9;
    *v10 = v11;
    *v12 = v161;
    *v14 = v159;
    *v16 = v157;
    *v17 = v93;
    *v19 = v85;
    *v21 = v29;
    *v22 = v95;
    *v24 = v25;
    let mut v200: u8 = v181 << 2 as u64;
    let mut v201: u8 = v200 & 4u8;
    let mut v202: u8 = v169;
    let mut v203: u8 = v201 | v202;
    let mut v204: u8 = v203 ^ 4u8;
    let mut v205: u64 = v204 as u64;
    let mut v206: u64 = (if v174 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v207: u64 = v168 >> 56 as u64;
    let mut v208: u64 = v207 & (128 as u64);
    let mut v209: u64 = v173 >> 52 as u64;
    let mut v210: u64 = v209 & (2048 as u64);
    let mut v211: u64 = v208 | v206;
    let mut v212: u64 = v211 | v210;
    let mut v213: u64 = v212 | v205;
    *v26 = v213;
    *v27 = 2245 as u64;
    return v183;
}
pub(crate) unsafe fn temari_spc_key_setup_2d8260(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(2553044237u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u32 = v24.wrapping_add(2539853192u32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        .wrapping_mul(125400505 as u64);
    let mut v36: u64 = v35 >> 40 as u64;
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_mul(4294958528u32);
    let mut v39: u32 = v33.wrapping_add(v38);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v32 << 2 as u64;
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v40 << 2 as u64;
    let mut v48: u64 = v42.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v48, v46);
    let mut v50: u64 = v0 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (1800831402 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u32 = v18 as u32;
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
        9 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v18.wrapping_add(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u32 = v51 as u32;
    let mut v65: u32 = v54.wrapping_add(v64);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v65 as i32 as u64;
    let mut v68: u64 = v67 << 2 as u64;
    let mut v69: u64 = v68.wrapping_add(v8);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v2);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v2 ^ v72;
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
    *v60 = v42;
    *v1 = v2;
    *v59 = v73;
    *v58 = v66;
    *v57 = v46;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v63;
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
    *v56 = v116;
    *v55 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2d82e0(ctx: *mut super::prefix_context, 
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
        .wrapping_add(10561726 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709550544 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v18
        .wrapping_add(1858568494 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709540792 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v26 & (21123452 as u64);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<4>(ctx, v40, v39);
    let mut v42: u64 = v16 & (3717136988 as u64);
    let mut v43: u64 = v10
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<4>(ctx, v43, v42);
    let mut v45: u64 = v24 << 32 as u64;
    let mut v46: u64 = v24
        .wrapping_add(4294967293 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = (v45 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v14);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(2982624 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073706568991 as u64)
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
    *v13 = v14;
    *v15 = v42;
    *v17 = 805201828 as u64;
    *v19 = v32;
    *v21 = v22;
    *v23 = v47;
    *v25 = v39;
    *v27 = v28;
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
pub(crate) unsafe fn temari_spc_key_setup_2d8340(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v5 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(882248656u32);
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
    let mut v24: u32 = v23 ^ 4142461908u32;
    let mut v25: u32 = v22 << 1 as u64;
    let mut v26: u32 = v25 & 460u32;
    let mut v27: u32 = v26 ^ 68u32;
    let mut v28: u32 = v27.wrapping_add(v24);
    let mut v29: u32 = v28.wrapping_mul(6419u32);
    let mut v30: u32 = v29.wrapping_add(3982622996u32);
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
    let mut v40: u64 = v37 << 2 as u64;
    let mut v41: u64 = v40.wrapping_add(v39);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(6016 as u64);
    let mut v47: u64 = prefix_read_sized::<1>(ctx, v46);
    let mut v48: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49
        .wrapping_add(5485 as u64);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(3740 as u64);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v55 & (255 as u64);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v43 >> 8 as u64;
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = v60 & 255u32;
    let mut v62: u32 = v61 ^ 173u32;
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v63 & 344u32;
    let mut v65: u32 = v62.wrapping_add(180676524u32);
    let mut v66: u32 = v65.wrapping_sub(v64);
    let mut v67: u32 = v42 as u32;
    let mut v68: u32 = v67 & 255u32;
    let mut v69: u32 = v68 ^ 243u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 88u32;
    let mut v72: u32 = v69.wrapping_add(519651884u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u32 = v73 ^ 2357758697u32;
    let mut v75: u32 = v66 ^ 1109714910u32;
    let mut v76: u32 = v74 << 1 as u64;
    let mut v77: u32 = v76 & 618824822u32;
    let mut v78: u32 = v74.wrapping_add(4227547707u32);
    let mut v79: u32 = v78.wrapping_sub(v77);
    let mut v80: u32 = v75 << 1 as u64;
    let mut v81: u32 = v80 & 20976150u32;
    let mut v82: u32 = v75.wrapping_add(866633995u32);
    let mut v83: u32 = v82.wrapping_sub(v81);
    let mut v84: u32 = v60 << 1 as u64;
    let mut v85: u32 = v84 ^ 10215358u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 24u32;
    let mut v88: u32 = v87.wrapping_sub(v85);
    let mut v89: u32 = v88.wrapping_add(115u32);
    let mut v90: u32 = v89 & 132u32;
    let mut v91: u32 = v90 ^ 4248215423u32;
    let mut v92: u32 = v83 ^ 2068307785u32;
    let mut v93: u32 = v89 << 1 as u64;
    let mut v94: u32 = v93 & 8u32;
    let mut v95: u32 = v94 | 46751873u32;
    let mut v96: u32 = v95.wrapping_add(v91);
    let mut v97: u32 = v96.wrapping_add(v92);
    let mut v98: u32 = v97 ^ 4294882814u32;
    let mut v99: u32 = v97 << 1 as u64;
    let mut v100: u32 = v99 & 4294798332u32;
    let mut v101: u32 = v100.wrapping_add(v98);
    let mut v102: u32 = v79 ^ 1770687033u32;
    let mut v103: u32 = v102.wrapping_mul(5621u32);
    let mut v104: u32 = v102.wrapping_mul(11242u32);
    let mut v105: u32 = v103 ^ 2935094207u32;
    let mut v106: u32 = v104 & 1575221118u32;
    let mut v107: u32 = (v67 as u64 >> 16 as u64)
        as u32;
    let mut v108: u32 = v107 & 255u32;
    let mut v109: u32 = v108 ^ 46u32;
    let mut v110: u32 = v105.wrapping_add(1391901547u32);
    let mut v111: u32 = v110.wrapping_add(v106);
    let mut v112: u32 = v109 << 1 as u64;
    let mut v113: u32 = v112 & 308u32;
    let mut v114: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v114);
    let mut v116: u64 = v115
        .wrapping_add(4514 as u64);
    let mut v117: u64 = prefix_read_sized::<1>(ctx, v116);
    let mut v118: u32 = v109.wrapping_add(640165786u32);
    let mut v119: u32 = v118.wrapping_sub(v113);
    let mut v120: u32 = v119 ^ 520679323u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u64 = v43 >> 24 as u64;
    let mut v123: u32 = v121 & 100108u32;
    let mut v124: u32 = v120.wrapping_add(68404102u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u64 = v111 as u64;
    let mut v127: u64 = v126
        .wrapping_mul(2859588109 as u64);
    let mut v128: u64 = v127 >> 44 as u64;
    let mut v129: u32 = v128 as u32;
    let mut v130: u32 = v129.wrapping_mul(4294961144u32);
    let mut v131: u32 = v130.wrapping_add(v111);
    let mut v132: u64 = v131 as u64;
    let mut v133: u32 = v122 as u32;
    let mut v134: u32 = v133 ^ 77u32;
    let mut v135: u32 = v134.wrapping_mul(5621u32);
    let mut v136: u32 = v135 ^ 1867888111u32;
    let mut v137: u32 = v134.wrapping_mul(11242u32);
    let mut v138: u32 = v137 & 2845662u32;
    let mut v139: u32 = v136.wrapping_add(2459107643u32);
    let mut v140: u32 = v139.wrapping_add(v138);
    let mut v141: u64 = v140 as u64;
    let mut v142: u64 = v141
        .wrapping_mul(2859588109 as u64);
    let mut v143: u64 = v142 >> 44 as u64;
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144.wrapping_mul(4294961144u32);
    let mut v146: u32 = v145.wrapping_add(v140);
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v19.wrapping_add(v147);
    let mut v149: u64 = prefix_read_sized::<1>(ctx, v148);
    let mut v150: u32 = v149 as u32;
    let mut v151: u32 = v150 & 255u32;
    let mut v152: u32 = v151 ^ 50u32;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 140u32;
    let mut v155: u32 = v152.wrapping_sub(v154);
    let mut v156: u32 = v125 ^ 1026755398u32;
    let mut v157: u32 = v156.wrapping_mul(5621u32);
    let mut v158: u32 = v157 ^ 2046783483u32;
    let mut v159: u32 = v156.wrapping_mul(11242u32);
    let mut v160: u32 = v159 & 1946083318u32;
    let mut v161: u32 = v101.wrapping_mul(5621u32);
    let mut v162: u32 = v158.wrapping_add(2280212271u32);
    let mut v163: u32 = v162.wrapping_add(v160);
    let mut v164: u64 = v163 as u64;
    let mut v165: u64 = v164
        .wrapping_mul(2859588109 as u64);
    let mut v166: u64 = v165 >> 44 as u64;
    let mut v167: u32 = v161.wrapping_add(474873322u32);
    let mut v168: u32 = v166 as u32;
    let mut v169: u32 = v168.wrapping_mul(4294961144u32);
    let mut v170: u32 = v169.wrapping_add(v163);
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = v167 as u64;
    let mut v173: u64 = v172
        .wrapping_mul(2859588109 as u64);
    let mut v174: u64 = v173 >> 44 as u64;
    let mut v175: u32 = v174 as u32;
    let mut v176: u32 = v175.wrapping_mul(4294961144u32);
    let mut v177: u32 = v155 << 16 as u64;
    let mut v178: u64 = v19.wrapping_add(v171);
    let mut v179: u64 = prefix_read_sized::<1>(ctx, v178);
    let mut v180: u32 = v179 as u32;
    let mut v181: u32 = v180 & 255u32;
    let mut v182: u32 = v176.wrapping_add(v167);
    let mut v183: u64 = v182 as u64;
    let mut v184: u32 = v181 ^ 50u32;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 198u32;
    let mut v187: u64 = v19.wrapping_add(v132);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u32 = v188 as u32;
    let mut v190: u32 = v189 & 255u32;
    let mut v191: u32 = v184.wrapping_sub(v186);
    let mut v192: u32 = v191 << 8 as u64;
    let mut v193: u32 = v177.wrapping_add(759562240u32);
    let mut v194: u64 = v19.wrapping_add(v183);
    let mut v195: u64 = prefix_read_sized::<1>(ctx, v194);
    let mut v196: u64 = v195 & (255 as u64);
    let mut v197: u32 = v193 ^ 759562240u32;
    let mut v198: u32 = v197 << 1 as u64;
    let mut v199: u32 = v198 & 98304000u32;
    let mut v200: u32 = v192.wrapping_add(4176306944u32);
    let mut v201: u32 = v200 ^ 4176306944u32;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v197.wrapping_add(49157220u32);
    let mut v204: u32 = v203.wrapping_sub(v199);
    let mut v205: u32 = v202 & 1960488448u32;
    let mut v206: u32 = v201.wrapping_add(2053986136u32);
    let mut v207: u32 = v206.wrapping_sub(v205);
    let mut v208: u32 = v204 ^ 49157220u32;
    let mut v209: u32 = v207 ^ 2053986136u32;
    let mut v210: u32 = v209 | v208;
    let mut v211: u32 = v210 << 1 as u64;
    let mut v212: u32 = v211 & 1454369824u32;
    let mut v213: u64 = v196 ^ (50 as u64);
    let mut v214: u64 = v213 << 1 as u64;
    let mut v215: u32 = v210.wrapping_add(727184912u32);
    let mut v216: u32 = v215.wrapping_sub(v212);
    let mut v217: u64 = v214 & (502 as u64);
    let mut v218: u64 = v213.wrapping_sub(v217);
    let mut v219: u32 = v218 as u32;
    let mut v220: u32 = v219.wrapping_add(32816379u32);
    let mut v221: u32 = v216 ^ 727184912u32;
    let mut v222: u32 = v220 ^ 32816379u32;
    let mut v223: u32 = v221 | v222;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v8.wrapping_mul(6419u32);
    let mut v226: u32 = v224 & 8702922u32;
    let mut v227: u32 = v223.wrapping_sub(v226);
    let mut v228: u32 = v227 << 8 as u64;
    let mut v229: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v230: u64 = prefix_read_sized::<8>(ctx, v229);
    let mut v231: u64 = v230
        .wrapping_add(2261 as u64);
    let mut v232: u64 = prefix_read_sized::<1>(ctx, v231);
    let mut v233: u32 = v228.wrapping_add(1113974016u32);
    let mut v234: u32 = v233 ^ 1113974016u32;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 478475264u32;
    let mut v237: u32 = v225.wrapping_add(2586306450u32);
    let mut v238: u64 = v237 as u64;
    let mut v239: u64 = v238
        .wrapping_mul(125400505 as u64);
    let mut v240: u64 = v239 >> 40 as u64;
    let mut v241: u32 = v240 as u32;
    let mut v242: u32 = v241.wrapping_mul(4294958528u32);
    let mut v243: u32 = v242.wrapping_add(v237);
    let mut v244: u64 = v243 as u64;
    let mut v245: u32 = v190 ^ 50u32;
    let mut v246: u32 = v234.wrapping_add(239237699u32);
    let mut v247: u32 = v246.wrapping_sub(v236);
    let mut v248: u32 = v245 << 1 as u64;
    let mut v249: u32 = v248 & 362u32;
    let mut v250: u64 = v1
        .wrapping_add(18446744073709551376 as u64);
    let mut v251: u64 = prefix_read_sized::<8>(ctx, v250);
    let mut v252: u64 = v251
        .wrapping_add(3543 as u64);
    let mut v253: u64 = prefix_read_sized::<1>(ctx, v252);
    let mut v254: u32 = v245.wrapping_add(1551525045u32);
    let mut v255: u32 = v254.wrapping_sub(v249);
    let mut v256: u32 = v247 ^ 239237699u32;
    let mut v257: u32 = v255 ^ 1551525045u32;
    let mut v258: u64 = v230
        .wrapping_add(5811 as u64);
    let mut v259: u64 = prefix_read_sized::<1>(ctx, v258);
    let mut v260: u32 = v256 | v257;
    let mut v261: u32 = v260 << 1 as u64;
    let mut v262: u32 = v261 & 2615131752u32;
    let mut v263: u32 = v260.wrapping_add(1307565876u32);
    let mut v264: u32 = v263.wrapping_sub(v262);
    let mut v265: u64 = v264 as u64;
    let mut v266: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v267: u64 = prefix_read_sized::<8>(ctx, v266);
    let mut v268: u64 = v267
        .wrapping_add(2367 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u64 = v244 << 2 as u64;
    let mut v271: u64 = v270.wrapping_add(v39);
    prefix_write_sized::<4>(ctx, v271, v265);
    let mut v273: u64 = v5 & (4294967295 as u64);
    let mut v274: u8 = ((v273 == (805202083 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v275: u64 = v5.wrapping_add(1 as u64);
    let mut v276: u64 = v275 & (4294967295 as u64);
    let mut v277: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v278: u64 = v269 & (255 as u64);
    let mut v279: u64 = v259 & (255 as u64);
    let mut v280: u64 = v253 & (255 as u64);
    let mut v281: u64 = v232 & (255 as u64);
    let mut v282: u64 = v117 & (255 as u64);
    let mut v283: u64 = v51 & (255 as u64);
    let mut v284: u64 = v47 & (255 as u64);
    let mut v285: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v286: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v287: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v288: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v289: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v290: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v291: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v292: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v293: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v294: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v295: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v296: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v297: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v298: u64 = (if v274 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v299: u64 = v298.wrapping_add(v7);
    let mut v300: u64 = v299 & (4294967295 as u64);
    let mut v301: u64 = v274 as u64;
    let mut v302: u64 = v7.wrapping_add(v301);
    let mut v303: u64 = v302 << 32 as u64;
    let mut v304: u64 = (v303 as i64 >> 30 as u64)
        as u64;
    let mut v305: u64 = v304.wrapping_add(v277);
    let mut v306: u64 = prefix_read_sized::<4>(ctx, v305);
    let mut v307: u64 = v306 << 32 as u64;
    let mut v308: u64 = (v307 as i64 >> 32 as u64)
        as u64;
    let mut v309: u64 = p1
        .wrapping_add(2982720 as u64);
    let mut v310: u64 = v308.wrapping_add(v309);
    let mut v311: u8 = ((v310 < v308) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v312: u64 = (18446744073706568895 as u64)
        .wrapping_sub(p1);
    let mut v313: u64 = v312 ^ v308;
    let mut v314: u64 = v310 ^ v308;
    let mut v315: u64 = v314 & v313;
    let mut v316: u8 = ((v310 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v317: u8 = v310 as u8;
    let mut v318: u8 = (v317 as u64 >> 4 as u64)
        as u8;
    let mut v319: u8 = v318 ^ v317;
    let mut v320: u8 = (v319 as u64 >> 2 as u64)
        as u8;
    let mut v321: u8 = v320 ^ v319;
    let mut v322: u8 = (v321 as u64 >> 1 as u64)
        as u8;
    let mut v323: u8 = v322 ^ v321;
    *p0 = v280;
    *v297 = v230;
    *v296 = v310;
    *v295 = v309;
    *v294 = v267;
    *v293 = v279;
    *v0 = v1;
    *v2 = v3;
    *v292 = v278;
    *v291 = v282;
    *v4 = v276;
    *v290 = v277;
    *v289 = v284;
    *v6 = v300;
    *v288 = v281;
    *v287 = v283;
    let mut v340: u8 = v323 << 2 as u64;
    let mut v341: u8 = v340 & 4u8;
    let mut v342: u8 = v311;
    let mut v343: u8 = v341 | v342;
    let mut v344: u8 = v343 ^ 4u8;
    let mut v345: u64 = v344 as u64;
    let mut v346: u64 = (if v316 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v347: u64 = v310 >> 56 as u64;
    let mut v348: u64 = v347 & (128 as u64);
    let mut v349: u64 = v315 >> 52 as u64;
    let mut v350: u64 = v349 & (2048 as u64);
    let mut v351: u64 = v348 | v346;
    let mut v352: u64 = v351 | v350;
    let mut v353: u64 = v352 | v345;
    *v286 = v353;
    *v285 = 2245 as u64;
    let mut v356: u64 = v310.wrapping_sub(p1);
    return v356;
}
pub(crate) unsafe fn temari_spc_key_setup_2d872e(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v21.wrapping_add(2 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709550544 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709540792 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v42);
    let mut v44: u32 = v19 as u32;
    let mut v45: u32 = v44 ^ 50u32;
    let mut v46: u32 = v45 << 1 as u64;
    let mut v47: u32 = v46 & 376u32;
    let mut v48: u32 = v45.wrapping_sub(v47);
    let mut v49: u32 = v48 << 16 as u64;
    let mut v50: u32 = v25 as u32;
    let mut v51: u32 = v50 ^ 50u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 16777212u32;
    let mut v54: u32 = v51.wrapping_sub(v53);
    let mut v55: u32 = v54 << 8 as u64;
    let mut v56: u32 = v49.wrapping_add(4122738688u32);
    let mut v57: u32 = v56 ^ 4122738688u32;
    let mut v58: u32 = v57 << 1 as u64;
    let mut v59: u32 = v58 & 3212705792u32;
    let mut v60: u32 = v57.wrapping_add(1572847893u32);
    let mut v61: u32 = v60.wrapping_sub(v59);
    let mut v62: u32 = v55.wrapping_add(4130930176u32);
    let mut v63: u32 = v62 ^ 4130930176u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 3120184320u32;
    let mut v66: u32 = v63.wrapping_add(1560092357u32);
    let mut v67: u32 = v66.wrapping_sub(v65);
    let mut v68: u32 = v61 ^ 1572847893u32;
    let mut v69: u32 = v67 ^ 1560092357u32;
    let mut v70: u32 = v69 | v68;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 3571635484u32;
    let mut v73: u32 = v70.wrapping_add(1785817742u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u32 = v76 as u32;
    let mut v78: u32 = v77 ^ 50u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 4294967272u32;
    let mut v81: u32 = v78.wrapping_add(1815578100u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = v74 ^ 1785817742u32;
    let mut v84: u32 = v82 ^ 1815578100u32;
    let mut v85: u32 = v83 | v84;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 9406714u32;
    let mut v88: u32 = v85.wrapping_sub(v87);
    let mut v89: u32 = v88 << 8 as u64;
    let mut v90: u32 = v89.wrapping_add(1204059392u32);
    let mut v91: u32 = v90 ^ 1204059392u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 3547367936u32;
    let mut v94: u32 = v91.wrapping_add(1773684213u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u64 = v14 ^ (50 as u64);
    let mut v97: u64 = v14 << 1 as u64;
    let mut v98: u64 = v97 & (2 as u64);
    let mut v99: u64 = v96.wrapping_sub(v98);
    let mut v100: u32 = v99 as u32;
    let mut v101: u32 = v100.wrapping_add(768555521u32);
    let mut v102: u32 = v12 as u32;
    let mut v103: u32 = v102 ^ 50u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104 & 65496u32;
    let mut v106: u32 = v103.wrapping_sub(v105);
    let mut v107: u32 = v106 << 16 as u64;
    let mut v108: u32 = v95 ^ 1773684213u32;
    let mut v109: u32 = v101 ^ 768555521u32;
    let mut v110: u32 = v108 | v109;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = v8
        .wrapping_add(18446744073709546912 as u64);
    prefix_write_sized::<8>(ctx, v112, v111);
    let mut v114: u32 = v0 as u32;
    let mut v115: u32 = v114 ^ 50u32;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 30u32;
    let mut v118: u32 = v115.wrapping_sub(v117);
    let mut v119: u32 = v118 << 8 as u64;
    let mut v120: u32 = v107.wrapping_add(4276879360u32);
    let mut v121: u32 = v120 ^ 4276879360u32;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 1552678912u32;
    let mut v124: u32 = v121.wrapping_add(776385875u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u32 = v119.wrapping_add(817368832u32);
    let mut v127: u32 = v126 ^ 817368832u32;
    let mut v128: u32 = v126 & 299008u32;
    let mut v129: u32 = v127 & 2012534528u32;
    let mut v130: u32 = v129 ^ v128;
    let mut v131: u32 = v127.wrapping_add(921716723u32);
    let mut v132: u32 = v130 << 1 as u64;
    let mut v133: u32 = v131.wrapping_sub(v132);
    let mut v134: u32 = v125 ^ 776385875u32;
    let mut v135: u32 = v133 ^ 921716723u32;
    let mut v136: u32 = v134 | v135;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 2859566086u32;
    let mut v139: u32 = v136.wrapping_add(1429783043u32);
    let mut v140: u32 = v139.wrapping_sub(v138);
    let mut v141: u32 = v6 as u32;
    let mut v142: u32 = v141 ^ 50u32;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 380u32;
    let mut v145: u32 = v142.wrapping_add(1666340798u32);
    let mut v146: u32 = v145.wrapping_sub(v144);
    let mut v147: u32 = v140 ^ 1429783043u32;
    let mut v148: u32 = v146 ^ 1666340798u32;
    let mut v149: u32 = v147 | v148;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 526958u32;
    let mut v152: u32 = v149.wrapping_sub(v151);
    let mut v153: u32 = v152 << 8 as u64;
    let mut v154: u32 = v153.wrapping_add(67450624u32);
    let mut v155: u32 = v154 ^ 67450624u32;
    let mut v156: u32 = v155 & 1740631808u32;
    let mut v157: u32 = v154 & 8390656u32;
    let mut v158: u32 = v156 ^ v157;
    let mut v159: u32 = v155.wrapping_add(1732241360u32);
    let mut v160: u32 = v158 << 1 as u64;
    let mut v161: u32 = v159.wrapping_sub(v160);
    let mut v162: u32 = v23 as u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 240u32;
    let mut v166: u32 = v163.wrapping_add(2136616568u32);
    let mut v167: u32 = v166.wrapping_sub(v165);
    let mut v168: u32 = v161 ^ 1732241360u32;
    let mut v169: u32 = v167 ^ 2136616568u32;
    let mut v170: u32 = v168 | v169;
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = v8
        .wrapping_add(18446744073709547016 as u64);
    prefix_write_sized::<8>(ctx, v172, v171);
    let mut v174: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v175: u64 = prefix_read_sized::<8>(ctx, v174);
    let mut v176: u64 = v175
        .wrapping_add(4400 as u64);
    let mut v177: u64 = prefix_read_sized::<1>(ctx, v176);
    let mut v178: u64 = v177 & (255 as u64);
    let mut v179: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v180: u64 = prefix_read_sized::<8>(ctx, v179);
    let mut v181: u64 = v180
        .wrapping_add(3027 as u64);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u64 = v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v186: u64 = prefix_read_sized::<8>(ctx, v185);
    let mut v187: u64 = v186
        .wrapping_add(2405 as u64);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u32 = v188 as u32;
    let mut v190: u32 = v189 & 255u32;
    let mut v191: u32 = v190 ^ 50u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 294u32;
    let mut v194: u32 = v191.wrapping_sub(v193);
    let mut v195: u32 = v194 << 16 as u64;
    let mut v196: u64 = v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v197: u64 = prefix_read_sized::<8>(ctx, v196);
    let mut v198: u64 = v197
        .wrapping_add(175 as u64);
    let mut v199: u64 = prefix_read_sized::<1>(ctx, v198);
    let mut v200: u32 = v199 as u32;
    let mut v201: u32 = v200 & 255u32;
    let mut v202: u32 = v201 ^ 50u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 220u32;
    let mut v205: u32 = v202.wrapping_sub(v204);
    let mut v206: u32 = v205 << 8 as u64;
    let mut v207: u32 = v195.wrapping_add(4086497280u32);
    let mut v208: u32 = v207 ^ 4086497280u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 663486464u32;
    let mut v211: u32 = v208.wrapping_add(331787008u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v206.wrapping_add(3447811584u32);
    let mut v214: u32 = v213 ^ 3447811584u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 1809061888u32;
    let mut v217: u32 = v214.wrapping_add(1978272928u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u32 = v212 ^ 331787008u32;
    let mut v220: u32 = v218 ^ 1978272928u32;
    let mut v221: u32 = v220 | v219;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 1282834508u32;
    let mut v224: u32 = v221.wrapping_add(1715159078u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u32 = v184 ^ 50u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 358u32;
    let mut v229: u32 = v226.wrapping_add(1939080115u32);
    let mut v230: u32 = v229.wrapping_sub(v228);
    let mut v231: u32 = v225 ^ 1715159078u32;
    let mut v232: u32 = v230 ^ 1939080115u32;
    let mut v233: u32 = v231 | v232;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 11051138u32;
    let mut v236: u32 = v233.wrapping_sub(v235);
    let mut v237: u32 = v236 << 8 as u64;
    let mut v238: u32 = v237.wrapping_add(1414545664u32);
    let mut v239: u32 = v238 ^ 1414545664u32;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 616457728u32;
    let mut v242: u32 = v239.wrapping_sub(v241);
    let mut v243: u64 = v242 as u64;
    let mut v244: u64 = v8
        .wrapping_add(18446744073709543620 as u64);
    prefix_write_sized::<4>(ctx, v244, v243);
    let mut v246: u32 = v242.wrapping_add(308229037u32);
    let mut v247: u64 = v178 ^ (50 as u64);
    let mut v248: u64 = v247 << 1 as u64;
    let mut v249: u64 = v248 & (74 as u64);
    let mut v250: u64 = v247.wrapping_sub(v249);
    let mut v251: u32 = v250 as u32;
    let mut v252: u32 = v251.wrapping_add(976711973u32);
    let mut v253: u32 = v246 ^ 308229037u32;
    let mut v254: u32 = v252 ^ 976711973u32;
    let mut v255: u32 = v253 | v254;
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v258: u64 = prefix_read_sized::<8>(ctx, v257);
    let mut v259: u64 = v258
        .wrapping_add(3209 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u64 = v260 & (255 as u64);
    let mut v262: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v263: u64 = prefix_read_sized::<8>(ctx, v262);
    let mut v264: u64 = v263
        .wrapping_add(2883 as u64);
    let mut v265: u64 = prefix_read_sized::<1>(ctx, v264);
    let mut v266: u32 = v265 as u32;
    let mut v267: u32 = v266 & 255u32;
    let mut v268: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v269: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v270: u64 = v269
        .wrapping_add(1859 as u64);
    let mut v271: u64 = prefix_read_sized::<1>(ctx, v270);
    let mut v272: u32 = v271 as u32;
    let mut v273: u32 = v272 & 255u32;
    let mut v274: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v275: u64 = prefix_read_sized::<8>(ctx, v274);
    let mut v276: u64 = v275
        .wrapping_add(5720 as u64);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u32 = v277 as u32;
    let mut v279: u32 = v278 & 255u32;
    let mut v280: u32 = v267 ^ 50u32;
    let mut v281: u32 = v280 << 1 as u64;
    let mut v282: u32 = v281 & 180u32;
    let mut v283: u32 = v280.wrapping_sub(v282);
    let mut v284: u32 = v283 << 16 as u64;
    let mut v285: u32 = v279 ^ 50u32;
    let mut v286: u32 = v285 << 1 as u64;
    let mut v287: u32 = v286 & 486u32;
    let mut v288: u32 = v285.wrapping_sub(v287);
    let mut v289: u32 = v288 << 8 as u64;
    let mut v290: u32 = v284.wrapping_add(2673475584u32);
    let mut v291: u32 = v290 ^ 2673475584u32;
    let mut v292: u32 = v291 << 1 as u64;
    let mut v293: u32 = v292 & 255852544u32;
    let mut v294: u32 = v291.wrapping_add(1201696526u32);
    let mut v295: u32 = v294.wrapping_sub(v293);
    let mut v296: u32 = v289.wrapping_add(1390736128u32);
    let mut v297: u32 = v296 ^ 1390736128u32;
    let mut v298: u32 = v297 << 1 as u64;
    let mut v299: u32 = v298 & 2035105280u32;
    let mut v300: u32 = v297.wrapping_add(2091294520u32);
    let mut v301: u32 = v300.wrapping_sub(v299);
    let mut v302: u32 = v295 ^ 1201696526u32;
    let mut v303: u32 = v301 ^ 2091294520u32;
    let mut v304: u32 = v303 | v302;
    let mut v305: u32 = v304 << 1 as u64;
    let mut v306: u32 = v305 & 3847167176u32;
    let mut v307: u32 = v304.wrapping_add(1923583588u32);
    let mut v308: u32 = v307.wrapping_sub(v306);
    let mut v309: u32 = v273 ^ 50u32;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 370u32;
    let mut v312: u32 = v309.wrapping_add(1633985465u32);
    let mut v313: u32 = v312.wrapping_sub(v311);
    let mut v314: u32 = v308 ^ 1923583588u32;
    let mut v315: u32 = v313 ^ 1633985465u32;
    let mut v316: u32 = v314 | v315;
    let mut v317: u32 = v316 << 1 as u64;
    let mut v318: u32 = v317 & 16476468u32;
    let mut v319: u32 = v316.wrapping_sub(v318);
    let mut v320: u32 = v319 << 8 as u64;
    let mut v321: u32 = v320.wrapping_add(2108987904u32);
    let mut v322: u32 = v321 ^ 2108987904u32;
    let mut v323: u32 = v322 << 1 as u64;
    let mut v324: u32 = v323 & 2246742528u32;
    let mut v325: u32 = v322.wrapping_add(1123371454u32);
    let mut v326: u32 = v325.wrapping_sub(v324);
    let mut v327: u64 = v261 ^ (50 as u64);
    let mut v328: u64 = v327 << 1 as u64;
    let mut v329: u64 = v328 & (372 as u64);
    let mut v330: u64 = v327.wrapping_sub(v329);
    let mut v331: u32 = v330 as u32;
    let mut v332: u32 = v331.wrapping_add(131868858u32);
    let mut v333: u32 = v326 ^ 1123371454u32;
    let mut v334: u32 = v332 ^ 131868858u32;
    let mut v335: u32 = v333 | v334;
    let mut v336: u64 = v335 as u64;
    let mut v337: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v338: u64 = prefix_read_sized::<8>(ctx, v337);
    let mut v339: u64 = v338
        .wrapping_add(3361 as u64);
    let mut v340: u64 = prefix_read_sized::<1>(ctx, v339);
    let mut v341: u64 = v340 & (255 as u64);
    let mut v342: u64 = v341 ^ (50 as u64);
    let mut v343: u64 = v342 << 1 as u64;
    let mut v344: u64 = v343 & (414 as u64);
    let mut v345: u64 = v342.wrapping_sub(v344);
    let mut v346: u32 = v345 as u32;
    let mut v347: u32 = v346.wrapping_add(1199524303u32);
    let mut v348: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v349: u64 = prefix_read_sized::<8>(ctx, v348);
    let mut v350: u64 = v349
        .wrapping_add(395 as u64);
    let mut v351: u64 = prefix_read_sized::<1>(ctx, v350);
    let mut v352: u32 = v351 as u32;
    let mut v353: u32 = v352 & 255u32;
    let mut v354: u64 = v258
        .wrapping_add(1639 as u64);
    let mut v355: u64 = prefix_read_sized::<1>(ctx, v354);
    let mut v356: u32 = v355 as u32;
    let mut v357: u32 = v356 & 255u32;
    let mut v358: u64 = v263
        .wrapping_add(5758 as u64);
    let mut v359: u64 = prefix_read_sized::<1>(ctx, v358);
    let mut v360: u32 = v359 as u32;
    let mut v361: u32 = v360 & 255u32;
    let mut v362: u32 = v357 ^ 50u32;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 & 150u32;
    let mut v365: u32 = v362.wrapping_sub(v364);
    let mut v366: u32 = v365 << 16 as u64;
    let mut v367: u32 = v353 ^ 50u32;
    let mut v368: u32 = v367 << 1 as u64;
    let mut v369: u32 = v368 & 332u32;
    let mut v370: u32 = v367.wrapping_sub(v369);
    let mut v371: u32 = v370 << 8 as u64;
    let mut v372: u32 = v366.wrapping_add(2236284928u32);
    let mut v373: u32 = v372 ^ 2236284928u32;
    let mut v374: u32 = v373 << 1 as u64;
    let mut v375: u32 = v374 & 1812332544u32;
    let mut v376: u32 = v373.wrapping_add(906229851u32);
    let mut v377: u32 = v376.wrapping_sub(v375);
    let mut v378: u32 = v371.wrapping_add(2586617344u32);
    let mut v379: u32 = v378 ^ 2586617344u32;
    let mut v380: u32 = v379 << 1 as u64;
    let mut v381: u32 = v380 & 1943522304u32;
    let mut v382: u32 = v379.wrapping_add(971761369u32);
    let mut v383: u32 = v382.wrapping_sub(v381);
    let mut v384: u32 = v377 ^ 906229851u32;
    let mut v385: u32 = v383 ^ 971761369u32;
    let mut v386: u32 = v384 | v385;
    let mut v387: u32 = v386 << 1 as u64;
    let mut v388: u32 = v387 & 607212956u32;
    let mut v389: u32 = v386.wrapping_add(1377348302u32);
    let mut v390: u32 = v389.wrapping_sub(v388);
    let mut v391: u32 = v361 ^ 50u32;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 44u32;
    let mut v394: u32 = v391.wrapping_add(1667524374u32);
    let mut v395: u32 = v394.wrapping_sub(v393);
    let mut v396: u32 = v390 ^ 1377348302u32;
    let mut v397: u32 = v395 ^ 1667524374u32;
    let mut v398: u32 = v396 | v397;
    let mut v399: u32 = v398 << 1 as u64;
    let mut v400: u32 = v399 & 12437564u32;
    let mut v401: u32 = v398.wrapping_sub(v400);
    let mut v402: u32 = v401 << 8 as u64;
    let mut v403: u32 = v402.wrapping_add(3739491840u32);
    let mut v404: u32 = v403 ^ 3739491840u32;
    let mut v405: u32 = v404 << 1 as u64;
    let mut v406: u32 = v405 & 1707636736u32;
    let mut v407: u32 = v404.wrapping_add(853818473u32);
    let mut v408: u32 = v407.wrapping_sub(v406);
    let mut v409: u32 = v408 ^ 853818473u32;
    let mut v410: u32 = v347 ^ 1199524303u32;
    let mut v411: u32 = v409 | v410;
    let mut v412: u64 = v411 as u64;
    prefix_write_sized::<8>(ctx, v32, v338);
    let mut v414: u64 = v338
        .wrapping_add(903 as u64);
    let mut v415: u64 = prefix_read_sized::<1>(ctx, v414);
    let mut v416: u32 = v415 as u32;
    let mut v417: u32 = v416 & 255u32;
    let mut v418: u32 = v417 ^ 50u32;
    let mut v419: u32 = v418 << 1 as u64;
    let mut v420: u32 = v419 & 292u32;
    let mut v421: u32 = v418.wrapping_add(1374087058u32);
    let mut v422: u32 = v421.wrapping_sub(v420);
    let mut v423: u64 = v269
        .wrapping_add(4696 as u64);
    let mut v424: u64 = prefix_read_sized::<1>(ctx, v423);
    let mut v425: u32 = v424 as u32;
    let mut v426: u32 = v425 & 255u32;
    let mut v427: u32 = v426 ^ 50u32;
    let mut v428: u32 = v427 << 1 as u64;
    let mut v429: u32 = v428 & 22u32;
    let mut v430: u32 = v427.wrapping_sub(v429);
    let mut v431: u32 = v430 << 16 as u64;
    let mut v432: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v433: u64 = prefix_read_sized::<8>(ctx, v432);
    let mut v434: u64 = v433
        .wrapping_add(3194 as u64);
    let mut v435: u64 = prefix_read_sized::<1>(ctx, v434);
    let mut v436: u32 = v435 as u32;
    let mut v437: u32 = v436 & 255u32;
    let mut v438: u32 = v437 ^ 50u32;
    let mut v439: u32 = v438 << 1 as u64;
    let mut v440: u32 = v439 & 284u32;
    let mut v441: u32 = v438.wrapping_sub(v440);
    let mut v442: u32 = v441 << 8 as u64;
    let mut v443: u32 = v431.wrapping_add(3406495744u32);
    let mut v444: u32 = v443 ^ 3406495744u32;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 = v445 & 91750400u32;
    let mut v447: u32 = v444.wrapping_add(45893666u32);
    let mut v448: u32 = v447.wrapping_sub(v446);
    let mut v449: u32 = v442.wrapping_add(1817677312u32);
    let mut v450: u32 = v449 ^ 1817677312u32;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 1230526464u32;
    let mut v453: u32 = v450.wrapping_add(1689005113u32);
    let mut v454: u32 = v453.wrapping_sub(v452);
    let mut v455: u64 = prefix_read_sized::<8>(ctx, v174);
    let mut v456: u64 = v455
        .wrapping_add(5667 as u64);
    let mut v457: u64 = prefix_read_sized::<1>(ctx, v456);
    let mut v458: u64 = v457 & (255 as u64);
    let mut v459: u32 = v448 ^ 45893666u32;
    let mut v460: u32 = v454 ^ 1689005113u32;
    let mut v461: u32 = v460 | v459;
    let mut v462: u32 = v461 << 1 as u64;
    let mut v463: u32 = v462 & 1934754700u32;
    let mut v464: u32 = v461.wrapping_add(967377350u32);
    let mut v465: u32 = v464.wrapping_sub(v463);
    let mut v466: u32 = v465 ^ 967377350u32;
    let mut v467: u32 = v422 ^ 1374087058u32;
    let mut v468: u32 = v466 | v467;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 10829888u32;
    let mut v471: u32 = v468.wrapping_sub(v470);
    let mut v472: u32 = v471 << 8 as u64;
    let mut v473: u32 = v472.wrapping_add(1386225664u32);
    let mut v474: u32 = v473 ^ 1386225664u32;
    let mut v475: u32 = v474 << 1 as u64;
    let mut v476: u32 = v475 & 2845316096u32;
    let mut v477: u32 = v474.wrapping_add(1422658189u32);
    let mut v478: u32 = v477.wrapping_sub(v476);
    let mut v479: u64 = v458 ^ (50 as u64);
    let mut v480: u64 = v479 << 1 as u64;
    let mut v481: u64 = v480 & (52 as u64);
    let mut v482: u64 = v479.wrapping_sub(v481);
    let mut v483: u32 = v482 as u32;
    let mut v484: u32 = v483.wrapping_add(1635244570u32);
    let mut v485: u32 = v478 ^ 1422658189u32;
    let mut v486: u32 = v484 ^ 1635244570u32;
    let mut v487: u32 = v485 | v486;
    let mut v488: u64 = v487 as u64;
    let mut v489: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v490: u64 = prefix_read_sized::<8>(ctx, v489);
    let mut v491: u64 = v490
        .wrapping_add(243 as u64);
    let mut v492: u64 = prefix_read_sized::<1>(ctx, v491);
    let mut v493: u32 = v492 as u32;
    let mut v494: u32 = v493 & 255u32;
    let mut v495: u64 = prefix_read_sized::<8>(ctx, v274);
    let mut v496: u64 = v495
        .wrapping_add(3725 as u64);
    let mut v497: u64 = prefix_read_sized::<1>(ctx, v496);
    let mut v498: u32 = v497 as u32;
    let mut v499: u32 = v498 & 255u32;
    let mut v500: u32 = v494 ^ 50u32;
    let mut v501: u32 = v500 << 1 as u64;
    let mut v502: u32 = v501 & 238u32;
    let mut v503: u32 = v500.wrapping_sub(v502);
    let mut v504: u32 = v503 << 16 as u64;
    let mut v505: u32 = v499 ^ 50u32;
    let mut v506: u32 = v505 << 1 as u64;
    let mut v507: u32 = v506 & 228u32;
    let mut v508: u32 = v505.wrapping_sub(v507);
    let mut v509: u32 = v508 << 8 as u64;
    let mut v510: u32 = v504.wrapping_add(3916890112u32);
    let mut v511: u32 = v510 ^ 3916890112u32;
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 424935424u32;
    let mut v514: u32 = v511.wrapping_add(212487123u32);
    let mut v515: u32 = v514.wrapping_sub(v513);
    let mut v516: u32 = v509.wrapping_add(311128576u32);
    let mut v517: u32 = v516 ^ 311128576u32;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 532599296u32;
    let mut v520: u32 = v517.wrapping_add(266299866u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u64 = v269
        .wrapping_add(1290 as u64);
    let mut v523: u64 = prefix_read_sized::<1>(ctx, v522);
    let mut v524: u32 = v523 as u32;
    let mut v525: u32 = v524 & 255u32;
    let mut v526: u32 = v515 ^ 212487123u32;
    let mut v527: u32 = v521 ^ 266299866u32;
    let mut v528: u32 = v527 | v526;
    let mut v529: u32 = v528 << 1 as u64;
    let mut v530: u32 = v529 & 1092212396u32;
    let mut v531: u32 = v528.wrapping_add(1619848022u32);
    let mut v532: u32 = v531.wrapping_sub(v530);
    let mut v533: u32 = v525 ^ 50u32;
    let mut v534: u32 = v525 << 1 as u64;
    let mut v535: u32 = v534 & 274u32;
    let mut v536: u32 = v533.wrapping_add(933697673u32);
    let mut v537: u32 = v536.wrapping_sub(v535);
    let mut v538: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v539: u64 = prefix_read_sized::<8>(ctx, v538);
    let mut v540: u64 = v539
        .wrapping_add(2830 as u64);
    let mut v541: u64 = prefix_read_sized::<1>(ctx, v540);
    let mut v542: u64 = v541 & (255 as u64);
    let mut v543: u32 = v532 ^ 1619848022u32;
    let mut v544: u32 = v537 ^ 933697673u32;
    let mut v545: u32 = v543 | v544;
    let mut v546: u32 = v545 << 1 as u64;
    let mut v547: u32 = v546 & 12999856u32;
    let mut v548: u32 = v545.wrapping_sub(v547);
    let mut v549: u32 = v548 << 8 as u64;
    let mut v550: u32 = v549.wrapping_add(3811465216u32);
    let mut v551: u32 = v550 ^ 3811465216u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 2401495552u32;
    let mut v554: u32 = v551.wrapping_add(1200747831u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u64 = v542 ^ (50 as u64);
    let mut v557: u64 = v556 << 1 as u64;
    let mut v558: u64 = v557 & (312 as u64);
    let mut v559: u64 = v556.wrapping_sub(v558);
    let mut v560: u32 = v559 as u32;
    let mut v561: u32 = v560.wrapping_add(846703772u32);
    let mut v562: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v563: u64 = v562 << 1 as u64;
    let mut v564: u64 = v563 & (4294967294 as u64);
    let mut v565: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<4>(ctx, v565, v564);
    let mut v567: u32 = v555 ^ 1200747831u32;
    let mut v568: u32 = v561 ^ 846703772u32;
    let mut v569: u32 = v567 | v568;
    let mut v570: u64 = v569 as u64;
    let mut v571: u64 = v21 << 32 as u64;
    let mut v572: u64 = (v571 as i64 >> 30 as u64)
        as u64;
    let mut v573: u64 = v572.wrapping_add(v17);
    let mut v574: u64 = prefix_read_sized::<4>(ctx, v573);
    let mut v575: u64 = v574 << 32 as u64;
    let mut v576: u64 = (v575 as i64 >> 32 as u64)
        as u64;
    let mut v577: u64 = p1
        .wrapping_add(2983726 as u64);
    let mut v578: u64 = v577.wrapping_add(v576);
    let mut v579: u64 = prefix_read_sized::<8>(ctx, v172);
    let mut v580: u64 = v579 << 1 as u64;
    let mut v581: u64 = v580 & (4294967294 as u64);
    let mut v582: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<4>(ctx, v582, v581);
    let mut v584: u64 = prefix_read_sized::<4>(ctx, v244);
    let mut v585: u32 = v584 as u32;
    let mut v586: u32 = v585.wrapping_add(1093333994u32);
    let mut v587: u8 = ((v585 > 3201633301 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v588: u32 = v585 ^ 4294967295u32;
    let mut v589: u32 = v586 & v588;
    let mut v590: u8 = ((v586 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v591: u8 = v586 as u8;
    let mut v592: u8 = (v591 as u64 >> 4 as u64)
        as u8;
    let mut v593: u8 = v592 ^ v591;
    let mut v594: u8 = (v593 as u64 >> 2 as u64)
        as u8;
    let mut v595: u8 = v594 ^ v593;
    let mut v596: u8 = (v595 as u64 >> 1 as u64)
        as u8;
    let mut v597: u8 = v596 ^ v595;
    let mut v598: u64 = v586 as u64;
    prefix_write_sized::<4>(ctx, v244, v598);
    let mut v600: u32 = v255 << 1 as u64;
    let mut v601: u64 = v600 as u64;
    let mut v602: u32 = v335 << 1 as u64;
    let mut v603: u64 = v602 as u64;
    let mut v604: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<4>(ctx, v604, v603);
    let mut v606: u32 = v411 << 1 as u64;
    let mut v607: u64 = v606 as u64;
    let mut v608: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<4>(ctx, v608, v607);
    let mut v610: u32 = v487 << 1 as u64;
    let mut v611: u64 = v610 as u64;
    let mut v612: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<4>(ctx, v612, v611);
    let mut v614: u64 = v8
        .wrapping_add(18446744073709550376 as u64);
    prefix_write_sized::<8>(ctx, v614, v570);
    let mut v616: u32 = v569 << 1 as u64;
    let mut v617: u64 = v616 as u64;
    let mut v618: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<4>(ctx, v618, v617);
    let mut v620: u64 = p1
        .wrapping_add(2985904 as u64);
    let mut v621: u64 = v578.wrapping_sub(p1);
    *p0 = 523572174 as u64;
    *v1 = v338;
    *v2 = v620;
    *v3 = v29;
    *v4 = v578;
    *v5 = v570;
    *v7 = v8;
    *v9 = v10;
    *v11 = v601;
    *v13 = v488;
    *v15 = v579;
    *v16 = v17;
    *v18 = v562;
    *v20 = v256;
    *v22 = v336;
    *v24 = v412;
    let mut v638: u8 = v597 << 2 as u64;
    let mut v639: u8 = v638 & 4u8;
    let mut v640: u8 = v587;
    let mut v641: u8 = v639 | v640;
    let mut v642: u8 = v641 ^ 4u8;
    let mut v643: u64 = v642 as u64;
    let mut v644: u64 = (if v590 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v645: u32 = (v586 as u64 >> 24 as u64)
        as u32;
    let mut v646: u32 = v645 & 128u32;
    let mut v647: u64 = v646 as u64;
    let mut v648: u32 = (v589 as u64 >> 20 as u64)
        as u32;
    let mut v649: u32 = v648 & 2048u32;
    let mut v650: u64 = v649 as u64;
    let mut v651: u64 = v644 | v647;
    let mut v652: u64 = v651 | v650;
    let mut v653: u64 = v652 | v643;
    *v26 = v653;
    *v27 = 2245 as u64;
    return v621;
}
