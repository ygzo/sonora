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
pub(crate) unsafe fn temari_spc_key_setup_2cc190(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 57u8;
    let mut v6: u8 = ((v4 as i32
        == 57 as u64 as u8 as i32)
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
    return 2933139 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc193(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v4 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 13u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v12 << 2 as u64;
    let mut v36: u64 = v22.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v6 & (4294967056 as u64);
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
    let mut v54: u8 = (((v43 as i32) < v45 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u64 = v44 & (4294966816 as u64);
    let mut v56: u64 = v41 & (255 as u64);
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v56;
    *v5 = v6;
    *v60 = v42;
    *v59 = v55;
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
    let mut v77: u8 = v52 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v54;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v53 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u8 = v46 & 128u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v83 | v85;
    let mut v87: u64 = v86 | v82;
    *v58 = v87;
    *v57 = 2245 as u64;
    let mut v90: u64 = (if v53 as i32 != 0 {
        2933216 as u64
    } else {
        2933195 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc1cb(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 11u8;
    let mut v39: u8 = ((v37 as i32
        == 11 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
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
    return 2933219 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc1e0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 57u8;
    let mut v6: u8 = ((v4 as i32
        == 57 as u64 as u8 as i32)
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
    return 2933219 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc1e3(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 13u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v12 << 2 as u64;
    let mut v39: u64 = v22.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v6 & (32 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: u64 = v34 as u64;
    let mut v49: u64 = v28 & (4294967295 as u64);
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v52: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v53: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v53 = v48;
    *v52 = v49;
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
    let mut v70: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v51 = v70;
    *v50 = 2245 as u64;
    let mut v73: u64 = (if v46 as i32 != 0 {
        2933296 as u64
    } else {
        2933272 as u64
    }) as u64;
    return v73;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc218(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 11u8;
    let mut v39: u8 = ((v37 as i32
        == 11 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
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
    return 2933299 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc230(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 57u8;
    let mut v6: u8 = ((v4 as i32
        == 57 as u64 as u8 as i32)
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
    return 2933299 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc233(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 13u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v14 << 2 as u64;
    let mut v39: u64 = v24.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v22 & (64 as u64);
    let mut v46: u8 = ((v45 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v44 & (255 as u64);
    let mut v48: u64 = v34 as u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v51 = v48;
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
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2933376 as u64
    } else {
        2933351 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc267(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 11u8;
    let mut v39: u8 = ((v37 as i32
        == 11 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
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
    return 2933379 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc280(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 57u8;
    let mut v6: u8 = ((v4 as i32
        == 57 as u64 as u8 as i32)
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
    return 2933379 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc283(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 13u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v14 << 2 as u64;
    let mut v39: u64 = v24.wrapping_add(v38);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v53;
    *v5 = v6;
    *v57 = v54;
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
        2931728 as u64
    } else {
        2933430 as u64
    }) as u64;
    return v85;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc2b6(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 57u8;
    let mut v6: u8 = ((v4 as i32
        == 57 as u64 as u8 as i32)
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
    return 2931744 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc2be(ctx: *mut super::prefix_context, 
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
    let mut v14: u64 = *v13;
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
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v8
        .wrapping_add(18446744073709540696 as u64);
    let mut v24: u64 = prefix_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v8
        .wrapping_add(18446744073709550888 as u64);
    let mut v26: u64 = prefix_read_sized::<4>(ctx, v25);
    let mut v27: u64 = v24.wrapping_sub(v26);
    let mut v28: u64 = v27 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v23, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709540640 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709550656 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u64 = v2 & (4294967295 as u64);
    let mut v38: u64 = v37 ^ (50 as u64);
    let mut v39: u64 = v38 << 1 as u64;
    let mut v40: u64 = v39 & (70 as u64);
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42.wrapping_add(67235875u32);
    let mut v44: u32 = v0 as u32;
    let mut v45: u32 = v44 ^ 50u32;
    let mut v46: u32 = v45 << 1 as u64;
    let mut v47: u32 = v46 & 188u32;
    let mut v48: u32 = v45.wrapping_sub(v47);
    let mut v49: u32 = v14 as u32;
    let mut v50: u32 = v49 ^ 50u32;
    let mut v51: u32 = v50 << 1 as u64;
    let mut v52: u32 = v51 & 344u32;
    let mut v53: u32 = v50.wrapping_sub(v52);
    let mut v54: u32 = v53 << 16 as u64;
    let mut v55: u32 = v54.wrapping_add(2947284992u32);
    let mut v56: u32 = v55 ^ 2947284992u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 46006272u32;
    let mut v59: u32 = v56.wrapping_add(23021944u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v48 << 8 as u64;
    let mut v62: u32 = v61.wrapping_add(1615617536u32);
    let mut v63: u32 = v62 ^ 1615617536u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 486759936u32;
    let mut v66: u32 = v63.wrapping_add(243380031u32);
    let mut v67: u32 = v66.wrapping_sub(v65);
    let mut v68: u32 = v60 ^ 23021944u32;
    let mut v69: u32 = v67 ^ 243380031u32;
    let mut v70: u32 = v68 | v69;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 18074456u32;
    let mut v73: u32 = v70.wrapping_add(9037228u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u32 = v20 as u32;
    let mut v76: u32 = v75 ^ 50u32;
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u32 = v77 & 248u32;
    let mut v79: u32 = v76.wrapping_add(610454652u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v74 ^ 9037228u32;
    let mut v82: u32 = v80 ^ 610454652u32;
    let mut v83: u32 = v81 | v82;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v84 & 8760868u32;
    let mut v86: u32 = v83.wrapping_sub(v85);
    let mut v87: u32 = v86 << 8 as u64;
    let mut v88: u32 = v87.wrapping_add(1121391104u32);
    let mut v89: u32 = v88 ^ 1121391104u32;
    let mut v90: u32 = v89 << 1 as u64;
    let mut v91: u32 = v90 & 3239058944u32;
    let mut v92: u32 = v89.wrapping_add(1619529537u32);
    let mut v93: u32 = v92.wrapping_sub(v91);
    let mut v94: u32 = v93 ^ 1619529537u32;
    let mut v95: u32 = v43 ^ 67235875u32;
    let mut v96: u32 = v94 | v95;
    let mut v97: u64 = v8
        .wrapping_add(18446744073709550936 as u64);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v97);
    let mut v99: u32 = v98 as u32;
    let mut v100: u32 = v99 ^ 50u32;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 304u32;
    let mut v103: u32 = v100.wrapping_sub(v102);
    let mut v104: u64 = v8
        .wrapping_add(18446744073709550800 as u64);
    let mut v105: u64 = prefix_read_sized::<8>(ctx, v104);
    let mut v106: u32 = v105 as u32;
    let mut v107: u32 = v106 ^ 50u32;
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108 & 142u32;
    let mut v110: u32 = v107.wrapping_sub(v109);
    let mut v111: u32 = v110.wrapping_add(1950899271u32);
    let mut v112: u64 = v8
        .wrapping_add(18446744073709550864 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u32 = v113 as u32;
    let mut v115: u32 = v114 ^ 50u32;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 184u32;
    let mut v118: u32 = v115.wrapping_add(1887873116u32);
    let mut v119: u32 = v118.wrapping_sub(v117);
    let mut v120: u64 = v8
        .wrapping_add(18446744073709550896 as u64);
    let mut v121: u64 = prefix_read_sized::<8>(ctx, v120);
    let mut v122: u64 = v121 & (4294967295 as u64);
    let mut v123: u64 = v122 ^ (50 as u64);
    let mut v124: u64 = v123 << 1 as u64;
    let mut v125: u64 = v124 & (6 as u64);
    let mut v126: u64 = v123.wrapping_sub(v125);
    let mut v127: u32 = v126 as u32;
    let mut v128: u32 = v127.wrapping_add(560413955u32);
    let mut v129: u64 = v8
        .wrapping_add(18446744073709550976 as u64);
    let mut v130: u64 = prefix_read_sized::<8>(ctx, v129);
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = v131 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 242u32;
    let mut v135: u32 = v132.wrapping_sub(v134);
    let mut v136: u64 = v8
        .wrapping_add(18446744073709550992 as u64);
    let mut v137: u64 = prefix_read_sized::<8>(ctx, v136);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138 ^ 50u32;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 64u32;
    let mut v142: u32 = v139.wrapping_sub(v141);
    let mut v143: u32 = v135 << 16 as u64;
    let mut v144: u32 = v143.wrapping_add(1165557760u32);
    let mut v145: u32 = v144 ^ 1165557760u32;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 3336175616u32;
    let mut v148: u32 = v145.wrapping_add(1668135994u32);
    let mut v149: u32 = v148.wrapping_sub(v147);
    let mut v150: u32 = v142 << 8 as u64;
    let mut v151: u32 = v150.wrapping_add(2508464128u32);
    let mut v152: u32 = v151 ^ 2508464128u32;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 2775002112u32;
    let mut v155: u32 = v152.wrapping_add(1387501158u32);
    let mut v156: u32 = v155.wrapping_sub(v154);
    let mut v157: u32 = v149 ^ 1668135994u32;
    let mut v158: u32 = v156 ^ 1387501158u32;
    let mut v159: u32 = v158 | v157;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 2721641888u32;
    let mut v162: u32 = v159.wrapping_add(1360820944u32);
    let mut v163: u32 = v162.wrapping_sub(v161);
    let mut v164: u32 = v103 << 16 as u64;
    let mut v165: u32 = v164.wrapping_add(2174222336u32);
    let mut v166: u32 = v165 ^ 2174222336u32;
    let mut v167: u32 = v166 << 1 as u64;
    let mut v168: u32 = v167 & 3411410944u32;
    let mut v169: u32 = v166.wrapping_add(1705766700u32);
    let mut v170: u32 = v169.wrapping_sub(v168);
    let mut v171: u32 = v111 << 8 as u64;
    let mut v172: u32 = v171 ^ 1214007040u32;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 3937517056u32;
    let mut v175: u32 = v172.wrapping_add(1968758661u32);
    let mut v176: u32 = v175.wrapping_sub(v174);
    let mut v177: u32 = v170 ^ 1705766700u32;
    let mut v178: u32 = v176 ^ 1968758661u32;
    let mut v179: u32 = v178 | v177;
    let mut v180: u32 = v179 << 1 as u64;
    let mut v181: u32 = v180 & 3662509442u32;
    let mut v182: u32 = v179.wrapping_add(1831254721u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u64 = v8
        .wrapping_add(18446744073709550968 as u64);
    let mut v185: u64 = prefix_read_sized::<8>(ctx, v184);
    let mut v186: u32 = v185 as u32;
    let mut v187: u32 = v186 ^ 50u32;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 4294967228u32;
    let mut v190: u32 = v187.wrapping_add(30822878u32);
    let mut v191: u32 = v190.wrapping_sub(v189);
    let mut v192: u32 = v163 ^ 1360820944u32;
    let mut v193: u32 = v191 ^ 30822878u32;
    let mut v194: u32 = v192 | v193;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 5990738u32;
    let mut v197: u32 = v194.wrapping_sub(v196);
    let mut v198: u64 = v8
        .wrapping_add(18446744073709550952 as u64);
    let mut v199: u64 = prefix_read_sized::<8>(ctx, v198);
    let mut v200: u64 = v199 & (4294967295 as u64);
    let mut v201: u64 = v200 ^ (50 as u64);
    let mut v202: u64 = v201 << 1 as u64;
    let mut v203: u64 = v202 & (4294967228 as u64);
    let mut v204: u64 = v201.wrapping_sub(v203);
    let mut v205: u32 = v204 as u32;
    let mut v206: u32 = v205.wrapping_add(58922462u32);
    let mut v207: u32 = v183 ^ 1831254721u32;
    let mut v208: u32 = v206 ^ 58922462u32;
    let mut v209: u32 = v207 | v208;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v210 & 16193756u32;
    let mut v212: u32 = v209.wrapping_sub(v211);
    let mut v213: u64 = v8
        .wrapping_add(18446744073709551000 as u64);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v215: u64 = v214 ^ (50 as u64);
    let mut v216: u64 = v214 << 1 as u64;
    let mut v217: u64 = v216 & (65408 as u64);
    let mut v218: u64 = v215.wrapping_sub(v217);
    let mut v219: u32 = v197 << 8 as u64;
    let mut v220: u32 = v219.wrapping_add(2914298112u32);
    let mut v221: u32 = v220 ^ 2914298112u32;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 1196997632u32;
    let mut v224: u32 = v221.wrapping_add(598498822u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u64 = v8
        .wrapping_add(18446744073709550960 as u64);
    let mut v227: u64 = prefix_read_sized::<8>(ctx, v226);
    let mut v228: u32 = v227 as u32;
    let mut v229: u32 = v228 ^ 50u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 72u32;
    let mut v232: u32 = v229.wrapping_sub(v231);
    let mut v233: u32 = v225 ^ 598498822u32;
    let mut v234: u32 = v128 ^ 560413955u32;
    let mut v235: u32 = v233 | v234;
    let mut v236: u64 = v235 as u64;
    let mut v237: u64 = v8
        .wrapping_add(18446744073709550832 as u64);
    prefix_write_sized::<8>(ctx, v237, v236);
    let mut v239: u32 = v212 << 8 as u64;
    let mut v240: u32 = v239.wrapping_add(4220284416u32);
    let mut v241: u32 = v240 ^ 4220284416u32;
    let mut v242: u32 = v241 << 1 as u64;
    let mut v243: u32 = v242 & 930020352u32;
    let mut v244: u32 = v241.wrapping_add(465010379u32);
    let mut v245: u32 = v244.wrapping_sub(v243);
    let mut v246: u32 = v218 as u32;
    let mut v247: u32 = v246 << 16 as u64;
    let mut v248: u32 = v247.wrapping_add(2982150144u32);
    let mut v249: u32 = v248 ^ 2982150144u32;
    let mut v250: u32 = v248 << 1 as u64;
    let mut v251: u32 = v250 & 137363456u32;
    let mut v252: u32 = v232 << 8 as u64;
    let mut v253: u32 = v252.wrapping_add(2464359424u32);
    let mut v254: u32 = v253 ^ 2464359424u32;
    let mut v255: u32 = v254 << 1 as u64;
    let mut v256: u32 = v255 & 1464812032u32;
    let mut v257: u32 = v254.wrapping_add(732406257u32);
    let mut v258: u32 = v257.wrapping_sub(v256);
    let mut v259: u32 = v249.wrapping_add(1142453710u32);
    let mut v260: u32 = v259.wrapping_sub(v251);
    let mut v261: u32 = v260 ^ 1142453710u32;
    let mut v262: u32 = v258 ^ 732406257u32;
    let mut v263: u32 = v262 | v261;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u32 = v264 & 395987726u32;
    let mut v266: u32 = v263.wrapping_add(197993863u32);
    let mut v267: u32 = v266.wrapping_sub(v265);
    let mut v268: u64 = v8
        .wrapping_add(18446744073709551024 as u64);
    let mut v269: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v270: u32 = v269 as u32;
    let mut v271: u32 = v270 ^ 50u32;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 190u32;
    let mut v274: u32 = v271.wrapping_add(1123994975u32);
    let mut v275: u32 = v274.wrapping_sub(v273);
    let mut v276: u32 = v267 ^ 197993863u32;
    let mut v277: u32 = v275 ^ 1123994975u32;
    let mut v278: u32 = v276 | v277;
    let mut v279: u32 = v278 << 1 as u64;
    let mut v280: u32 = v279 & 212814u32;
    let mut v281: u32 = v278.wrapping_sub(v280);
    let mut v282: u32 = v281 << 8 as u64;
    let mut v283: u32 = v282.wrapping_add(27240192u32);
    let mut v284: u32 = v283 ^ 27240192u32;
    let mut v285: u32 = v284 << 1 as u64;
    let mut v286: u32 = v285 & 1637571584u32;
    let mut v287: u32 = v284.wrapping_add(818786003u32);
    let mut v288: u32 = v287.wrapping_sub(v286);
    let mut v289: u64 = v8
        .wrapping_add(18446744073709551080 as u64);
    let mut v290: u64 = prefix_read_sized::<8>(ctx, v289);
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = v291 ^ 50u32;
    let mut v293: u32 = v292 << 1 as u64;
    let mut v294: u32 = v293 & 338u32;
    let mut v295: u32 = v292.wrapping_add(309338537u32);
    let mut v296: u32 = v295.wrapping_sub(v294);
    let mut v297: u32 = v288 ^ 818786003u32;
    let mut v298: u32 = v296 ^ 309338537u32;
    let mut v299: u32 = v297 | v298;
    let mut v300: u64 = v299 as u64;
    let mut v301: u64 = v8
        .wrapping_add(18446744073709549968 as u64);
    prefix_write_sized::<8>(ctx, v301, v300);
    let mut v303: u64 = v8
        .wrapping_add(18446744073709551056 as u64);
    let mut v304: u64 = prefix_read_sized::<8>(ctx, v303);
    let mut v305: u32 = v304 as u32;
    let mut v306: u32 = v305 ^ 50u32;
    let mut v307: u32 = v306 << 1 as u64;
    let mut v308: u32 = v307 & 278u32;
    let mut v309: u32 = v306.wrapping_sub(v308);
    let mut v310: u32 = v245 ^ 465010379u32;
    let mut v311: u32 = v119 ^ 1887873116u32;
    let mut v312: u32 = v310 | v311;
    let mut v313: u64 = v312 as u64;
    let mut v314: u64 = v8
        .wrapping_add(18446744073709550016 as u64);
    prefix_write_sized::<8>(ctx, v314, v313);
    let mut v316: u64 = v8
        .wrapping_add(18446744073709551016 as u64);
    let mut v317: u64 = prefix_read_sized::<8>(ctx, v316);
    let mut v318: u32 = v317 as u32;
    let mut v319: u32 = v318 ^ 50u32;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 90u32;
    let mut v322: u32 = v319.wrapping_sub(v321);
    let mut v323: u32 = v322 << 16 as u64;
    let mut v324: u32 = v323.wrapping_add(2603417600u32);
    let mut v325: u32 = v324 ^ 2603417600u32;
    let mut v326: u32 = v325 << 1 as u64;
    let mut v327: u32 = v326 & 2097807360u32;
    let mut v328: u32 = v325.wrapping_add(1048936299u32);
    let mut v329: u32 = v328.wrapping_sub(v327);
    let mut v330: u32 = v309 << 8 as u64;
    let mut v331: u32 = v330.wrapping_add(1637452544u32);
    let mut v332: u32 = v331 ^ 1637452544u32;
    let mut v333: u32 = v332 << 1 as u64;
    let mut v334: u32 = v333 & 1318018560u32;
    let mut v335: u32 = v332.wrapping_add(659009500u32);
    let mut v336: u32 = v335.wrapping_sub(v334);
    let mut v337: u32 = v329 ^ 1048936299u32;
    let mut v338: u32 = v336 ^ 659009500u32;
    let mut v339: u32 = v337 | v338;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 1529036924u32;
    let mut v342: u32 = v339.wrapping_add(764518462u32);
    let mut v343: u32 = v342.wrapping_sub(v341);
    let mut v344: u64 = v8
        .wrapping_add(18446744073709551088 as u64);
    let mut v345: u64 = prefix_read_sized::<8>(ctx, v344);
    let mut v346: u64 = v345 & (4294967295 as u64);
    let mut v347: u64 = v346 ^ (50 as u64);
    let mut v348: u64 = v347 << 1 as u64;
    let mut v349: u64 = v348 & (4294967206 as u64);
    let mut v350: u64 = v347.wrapping_sub(v349);
    let mut v351: u32 = v350 as u32;
    let mut v352: u32 = v351.wrapping_add(653360851u32);
    let mut v353: u32 = v343 ^ 764518462u32;
    let mut v354: u32 = v352 ^ 653360851u32;
    let mut v355: u32 = v353 | v354;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 12595710u32;
    let mut v358: u32 = v355.wrapping_sub(v357);
    let mut v359: u32 = v358 << 8 as u64;
    let mut v360: u32 = v359.wrapping_add(1612250880u32);
    let mut v361: u32 = v360 ^ 1612250880u32;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 1083749376u32;
    let mut v364: u32 = v361.wrapping_add(541874796u32);
    let mut v365: u32 = v364.wrapping_sub(v363);
    let mut v366: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    let mut v367: u64 = prefix_read_sized::<8>(ctx, v366);
    let mut v368: u32 = v367 as u32;
    let mut v369: u32 = v368 ^ 50u32;
    let mut v370: u32 = v369 << 1 as u64;
    let mut v371: u32 = v370 & 372u32;
    let mut v372: u32 = v369.wrapping_add(1763823034u32);
    let mut v373: u32 = v372.wrapping_sub(v371);
    let mut v374: u32 = v365 ^ 541874796u32;
    let mut v375: u32 = v373 ^ 1763823034u32;
    let mut v376: u32 = v374 | v375;
    let mut v377: u64 = v376 as u64;
    let mut v378: u64 = v8
        .wrapping_add(18446744073709549952 as u64);
    prefix_write_sized::<8>(ctx, v378, v377);
    let mut v380: u64 = v8
        .wrapping_add(18446744073709551008 as u64);
    let mut v381: u64 = prefix_read_sized::<8>(ctx, v380);
    let mut v382: u64 = v381 ^ (50 as u64);
    let mut v383: u64 = v381 << 1 as u64;
    let mut v384: u64 = v383 & (130 as u64);
    let mut v385: u64 = v382.wrapping_sub(v384);
    let mut v386: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    let mut v387: u64 = prefix_read_sized::<8>(ctx, v386);
    let mut v388: u32 = v387 as u32;
    let mut v389: u32 = v388 ^ 50u32;
    let mut v390: u32 = v389 << 1 as u64;
    let mut v391: u32 = v390 & 248u32;
    let mut v392: u32 = v389.wrapping_sub(v391);
    let mut v393: u32 = v392 << 16 as u64;
    let mut v394: u32 = v393.wrapping_add(897318912u32);
    let mut v395: u32 = v394 ^ 897318912u32;
    let mut v396: u32 = v395 << 1 as u64;
    let mut v397: u32 = v396 & 2503737344u32;
    let mut v398: u32 = v395.wrapping_add(1251912666u32);
    let mut v399: u32 = v398.wrapping_sub(v397);
    let mut v400: u32 = v385 as u32;
    let mut v401: u32 = v400 << 8 as u64;
    let mut v402: u32 = v401.wrapping_add(2047295744u32);
    let mut v403: u32 = v402 ^ 2047295744u32;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 3808633344u32;
    let mut v406: u32 = v403.wrapping_add(1904316673u32);
    let mut v407: u32 = v406.wrapping_sub(v405);
    let mut v408: u32 = v399 ^ 1251912666u32;
    let mut v409: u32 = v407 ^ 1904316673u32;
    let mut v410: u32 = v408 | v409;
    let mut v411: u32 = v410 << 1 as u64;
    let mut v412: u32 = v411 & 2208250242u32;
    let mut v413: u32 = v410.wrapping_add(1104125121u32);
    let mut v414: u32 = v413.wrapping_sub(v412);
    let mut v415: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    let mut v416: u64 = prefix_read_sized::<8>(ctx, v415);
    let mut v417: u32 = v416 as u32;
    let mut v418: u32 = v417 ^ 50u32;
    let mut v419: u32 = v418 << 1 as u64;
    let mut v420: u32 = v419 & 30u32;
    let mut v421: u32 = v418.wrapping_add(1671885839u32);
    let mut v422: u32 = v421.wrapping_sub(v420);
    let mut v423: u32 = v414 ^ 1104125121u32;
    let mut v424: u32 = v422 ^ 1671885839u32;
    let mut v425: u32 = v423 | v424;
    let mut v426: u32 = v425 << 1 as u64;
    let mut v427: u32 = v426 & 13978148u32;
    let mut v428: u32 = v425.wrapping_sub(v427);
    let mut v429: u32 = v428 << 8 as u64;
    let mut v430: u32 = v429.wrapping_add(1789202944u32);
    let mut v431: u32 = v430 ^ 1789202944u32;
    let mut v432: u32 = v431 << 1 as u64;
    let mut v433: u32 = v432 & 744647168u32;
    let mut v434: u32 = v431.wrapping_add(372323596u32);
    let mut v435: u32 = v434.wrapping_sub(v433);
    let mut v436: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    let mut v437: u64 = prefix_read_sized::<8>(ctx, v436);
    let mut v438: u64 = v437 ^ (50 as u64);
    let mut v439: u64 = v437 << 1 as u64;
    let mut v440: u64 = v439 & (26 as u64);
    let mut v441: u64 = v438.wrapping_sub(v440);
    let mut v442: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    let mut v443: u64 = prefix_read_sized::<8>(ctx, v442);
    let mut v444: u32 = v443 as u32;
    let mut v445: u32 = v444 ^ 50u32;
    let mut v446: u32 = v445 << 1 as u64;
    let mut v447: u32 = v446 & 236u32;
    let mut v448: u32 = v445.wrapping_add(362032246u32);
    let mut v449: u32 = v448.wrapping_sub(v447);
    let mut v450: u32 = v435 ^ 372323596u32;
    let mut v451: u32 = v449 ^ 362032246u32;
    let mut v452: u32 = v450 | v451;
    let mut v453: u64 = v452 as u64;
    let mut v454: u64 = v8
        .wrapping_add(18446744073709549960 as u64);
    prefix_write_sized::<8>(ctx, v454, v453);
    let mut v456: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    let mut v457: u64 = prefix_read_sized::<8>(ctx, v456);
    let mut v458: u32 = v457 as u32;
    let mut v459: u32 = v458 ^ 50u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 290u32;
    let mut v462: u32 = v459.wrapping_sub(v461);
    let mut v463: u32 = v441 as u32;
    let mut v464: u32 = v463 << 16 as u64;
    let mut v465: u32 = v464.wrapping_add(3691839488u32);
    let mut v466: u32 = v465 ^ 3691839488u32;
    let mut v467: u32 = v466 << 1 as u64;
    let mut v468: u32 = v467 & 2328363008u32;
    let mut v469: u32 = v466.wrapping_add(1164213930u32);
    let mut v470: u32 = v469.wrapping_sub(v468);
    let mut v471: u32 = v462 << 8 as u64;
    let mut v472: u32 = v471.wrapping_add(4139749632u32);
    let mut v473: u32 = v472 ^ 4139749632u32;
    let mut v474: u32 = v473 << 1 as u64;
    let mut v475: u32 = v474 & 1331965440u32;
    let mut v476: u32 = v473.wrapping_add(665982941u32);
    let mut v477: u32 = v476.wrapping_sub(v475);
    let mut v478: u32 = v470 ^ 1164213930u32;
    let mut v479: u32 = v477 ^ 665982941u32;
    let mut v480: u32 = v479 | v478;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 2292158420u32;
    let mut v483: u32 = v480.wrapping_add(1146079210u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u64 = v8
        .wrapping_add(18446744073709550920 as u64);
    let mut v486: u64 = prefix_read_sized::<8>(ctx, v485);
    let mut v487: u32 = v486 as u32;
    let mut v488: u32 = v487 ^ 50u32;
    let mut v489: u32 = v488 << 1 as u64;
    let mut v490: u32 = v489 & 348u32;
    let mut v491: u32 = v488.wrapping_add(105351598u32);
    let mut v492: u32 = v491.wrapping_sub(v490);
    let mut v493: u64 = v8
        .wrapping_add(18446744073709550880 as u64);
    let mut v494: u64 = prefix_read_sized::<8>(ctx, v493);
    let mut v495: u32 = v494 as u32;
    let mut v496: u32 = v495 ^ 50u32;
    let mut v497: u32 = v495 << 1 as u64;
    let mut v498: u32 = v497 & 136u32;
    let mut v499: u32 = v496.wrapping_add(457151556u32);
    let mut v500: u32 = v499.wrapping_sub(v498);
    let mut v501: u32 = v484 ^ 1146079210u32;
    let mut v502: u32 = v500 ^ 457151556u32;
    let mut v503: u32 = v501 | v502;
    let mut v504: u32 = v503 << 1 as u64;
    let mut v505: u32 = v504 & 9733410u32;
    let mut v506: u32 = v503.wrapping_sub(v505);
    let mut v507: u32 = v506 << 8 as u64;
    let mut v508: u32 = v507.wrapping_add(1245876480u32);
    let mut v509: u32 = v508 ^ 1245876480u32;
    let mut v510: u32 = v509 << 1 as u64;
    let mut v511: u32 = v510 & 3380258816u32;
    let mut v512: u32 = v509.wrapping_add(1690129641u32);
    let mut v513: u32 = v512.wrapping_sub(v511);
    let mut v514: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    let mut v515: u64 = prefix_read_sized::<8>(ctx, v514);
    let mut v516: u32 = v515 as u32;
    let mut v517: u32 = v516 ^ 50u32;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 188u32;
    let mut v520: u32 = v517.wrapping_add(50099038u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u32 = v513 ^ 1690129641u32;
    let mut v523: u32 = v521 ^ 50099038u32;
    let mut v524: u32 = v522 | v523;
    let mut v525: u64 = v524 as u64;
    let mut v526: u64 = v8
        .wrapping_add(18446744073709547608 as u64);
    prefix_write_sized::<8>(ctx, v526, v525);
    let mut v528: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v529: u64 = prefix_read_sized::<8>(ctx, v528);
    let mut v530: u32 = v529 as u32;
    let mut v531: u32 = v530 ^ 50u32;
    let mut v532: u32 = v531 << 1 as u64;
    let mut v533: u32 = v532 & 206u32;
    let mut v534: u32 = v531.wrapping_sub(v533);
    let mut v535: u64 = v8
        .wrapping_add(18446744073709551176 as u64);
    let mut v536: u64 = prefix_read_sized::<8>(ctx, v535);
    let mut v537: u32 = v536 as u32;
    let mut v538: u32 = v537 ^ 50u32;
    let mut v539: u32 = v538 << 1 as u64;
    let mut v540: u32 = v539 & 68u32;
    let mut v541: u32 = v538.wrapping_sub(v540);
    let mut v542: u32 = v541 << 16 as u64;
    let mut v543: u32 = v542.wrapping_add(2434924544u32);
    let mut v544: u32 = v543 ^ 2434924544u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 1400635392u32;
    let mut v547: u32 = v544.wrapping_add(700364507u32);
    let mut v548: u32 = v547.wrapping_sub(v546);
    let mut v549: u32 = v534 << 8 as u64;
    let mut v550: u32 = v549.wrapping_add(675440384u32);
    let mut v551: u32 = v550 ^ 675440384u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 2558416384u32;
    let mut v554: u32 = v551.wrapping_add(1279208300u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u32 = v548 ^ 700364507u32;
    let mut v557: u32 = v555 ^ 1279208300u32;
    let mut v558: u32 = v556 | v557;
    let mut v559: u32 = v558 << 1 as u64;
    let mut v560: u32 = v559 & 2908920500u32;
    let mut v561: u32 = v558.wrapping_add(1454460250u32);
    let mut v562: u32 = v561.wrapping_sub(v560);
    let mut v563: u32 = v562 ^ 1454460250u32;
    let mut v564: u32 = v492 ^ 105351598u32;
    let mut v565: u32 = v563 | v564;
    let mut v566: u32 = v565 << 1 as u64;
    let mut v567: u32 = v566 & 447590u32;
    let mut v568: u32 = v565.wrapping_sub(v567);
    let mut v569: u64 = v8
        .wrapping_add(18446744073709551032 as u64);
    let mut v570: u64 = prefix_read_sized::<8>(ctx, v569);
    let mut v571: u64 = v570 ^ (50 as u64);
    let mut v572: u64 = v570 << 1 as u64;
    let mut v573: u64 = v572 & (272 as u64);
    let mut v574: u64 = v571.wrapping_sub(v573);
    let mut v575: u32 = v568 << 8 as u64;
    let mut v576: u32 = v575.wrapping_add(57291520u32);
    let mut v577: u32 = v576 ^ 57291520u32;
    let mut v578: u32 = v577 << 1 as u64;
    let mut v579: u32 = v578 & 2627527680u32;
    let mut v580: u32 = v577.wrapping_add(1313764011u32);
    let mut v581: u32 = v580.wrapping_sub(v579);
    let mut v582: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v583: u64 = prefix_read_sized::<8>(ctx, v582);
    let mut v584: u32 = v583 as u32;
    let mut v585: u32 = v584 ^ 50u32;
    let mut v586: u32 = v585 << 1 as u64;
    let mut v587: u32 = v586 & 16777210u32;
    let mut v588: u32 = v585.wrapping_sub(v587);
    let mut v589: u32 = v581 ^ 1313764011u32;
    let mut v590: u32 = v111 ^ 1950899271u32;
    let mut v591: u32 = v589 | v590;
    let mut v592: u64 = v591 as u64;
    let mut v593: u64 = v8
        .wrapping_add(18446744073709549936 as u64);
    prefix_write_sized::<8>(ctx, v593, v592);
    let mut v595: u32 = v574 as u32;
    let mut v596: u32 = v595 << 16 as u64;
    let mut v597: u32 = v596.wrapping_add(1149763584u32);
    let mut v598: u32 = v597 ^ 1149763584u32;
    let mut v599: u32 = v598 << 1 as u64;
    let mut v600: u32 = v599 & 3112304640u32;
    let mut v601: u32 = v598.wrapping_add(1556167223u32);
    let mut v602: u32 = v601.wrapping_sub(v600);
    let mut v603: u32 = v588 << 8 as u64;
    let mut v604: u32 = v603.wrapping_add(2196831488u32);
    let mut v605: u32 = v604 ^ 2196831488u32;
    let mut v606: u32 = v605 << 1 as u64;
    let mut v607: u32 = v606 & 1377405952u32;
    let mut v608: u32 = v605.wrapping_add(688703212u32);
    let mut v609: u32 = v608.wrapping_sub(v607);
    let mut v610: u32 = v602 ^ 1556167223u32;
    let mut v611: u32 = v609 ^ 688703212u32;
    let mut v612: u32 = v611 | v610;
    let mut v613: u32 = v612 << 1 as u64;
    let mut v614: u32 = v613 & 1838362700u32;
    let mut v615: u32 = v612.wrapping_add(919181350u32);
    let mut v616: u32 = v615.wrapping_sub(v614);
    let mut v617: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v618: u64 = prefix_read_sized::<8>(ctx, v617);
    let mut v619: u32 = v618 as u32;
    let mut v620: u32 = v619 ^ 50u32;
    let mut v621: u32 = v620 << 1 as u64;
    let mut v622: u32 = v621 & 90u32;
    let mut v623: u32 = v620.wrapping_add(1496215853u32);
    let mut v624: u32 = v623.wrapping_sub(v622);
    let mut v625: u32 = v616 ^ 919181350u32;
    let mut v626: u32 = v624 ^ 1496215853u32;
    let mut v627: u32 = v625 | v626;
    let mut v628: u32 = v627 << 1 as u64;
    let mut v629: u32 = v628 & 11093158u32;
    let mut v630: u32 = v627.wrapping_sub(v629);
    let mut v631: u32 = v630 << 8 as u64;
    let mut v632: u32 = v631.wrapping_add(3567407872u32);
    let mut v633: u32 = v632 ^ 3567407872u32;
    let mut v634: u32 = v633 << 1 as u64;
    let mut v635: u32 = v634 & 1797460480u32;
    let mut v636: u32 = v633.wrapping_add(898730412u32);
    let mut v637: u32 = v636.wrapping_sub(v635);
    let mut v638: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v639: u64 = prefix_read_sized::<8>(ctx, v638);
    let mut v640: u32 = v639 as u32;
    let mut v641: u32 = v640 ^ 50u32;
    let mut v642: u32 = v641 << 1 as u64;
    let mut v643: u32 = v642 & 338u32;
    let mut v644: u32 = v641.wrapping_add(2043871913u32);
    let mut v645: u32 = v644.wrapping_sub(v643);
    let mut v646: u32 = v637 ^ 898730412u32;
    let mut v647: u32 = v645 ^ 2043871913u32;
    let mut v648: u32 = v646 | v647;
    let mut v649: u64 = v648 as u64;
    let mut v650: u64 = v8
        .wrapping_add(18446744073709549824 as u64);
    prefix_write_sized::<8>(ctx, v650, v649);
    let mut v652: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v653: u64 = prefix_read_sized::<8>(ctx, v652);
    let mut v654: u32 = v653 as u32;
    let mut v655: u32 = v654 ^ 50u32;
    let mut v656: u32 = v655 << 1 as u64;
    let mut v657: u32 = v656 & 46u32;
    let mut v658: u32 = v655.wrapping_sub(v657);
    let mut v659: u32 = v658 << 8 as u64;
    let mut v660: u32 = v659.wrapping_add(2039682816u32);
    let mut v661: u32 = v660 ^ 2039682816u32;
    let mut v662: u32 = v661 << 1 as u64;
    let mut v663: u32 = v662 & 3401747456u32;
    let mut v664: u32 = v661.wrapping_add(1700873748u32);
    let mut v665: u32 = v664.wrapping_sub(v663);
    let mut v666: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v667: u64 = prefix_read_sized::<8>(ctx, v666);
    let mut v668: u32 = v667 as u32;
    let mut v669: u32 = v668 ^ 50u32;
    let mut v670: u32 = v669 << 1 as u64;
    let mut v671: u32 = v670 & 238u32;
    let mut v672: u32 = v669.wrapping_add(2134974583u32);
    let mut v673: u32 = v672.wrapping_sub(v671);
    let mut v674: u32 = v665 ^ 1700873748u32;
    let mut v675: u32 = v673 ^ 2134974583u32;
    let mut v676: u32 = v674 | v675;
    let mut v677: u32 = v676 << 1 as u64;
    let mut v678: u32 = v677 & 29384u32;
    let mut v679: u32 = v676.wrapping_sub(v678);
    let mut v680: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v681: u64 = prefix_read_sized::<8>(ctx, v680);
    let mut v682: u32 = v681 as u32;
    let mut v683: u32 = v682 ^ 50u32;
    let mut v684: u32 = v683 << 1 as u64;
    let mut v685: u32 = v684 & 192u32;
    let mut v686: u32 = v683.wrapping_sub(v685);
    let mut v687: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v688: u64 = prefix_read_sized::<8>(ctx, v687);
    let mut v689: u64 = v688 & (4294967295 as u64);
    let mut v690: u64 = v689 ^ (50 as u64);
    let mut v691: u64 = v690 << 1 as u64;
    let mut v692: u64 = v691 & (4 as u64);
    let mut v693: u64 = v690.wrapping_sub(v692);
    let mut v694: u32 = v693 as u32;
    let mut v695: u32 = v694.wrapping_add(751412226u32);
    let mut v696: u32 = v679 << 16 as u64;
    let mut v697: u32 = v696.wrapping_add(962854912u32);
    let mut v698: u32 = v697 ^ 962854912u32;
    let mut v699: u32 = v698 & 1874788352u32;
    let mut v700: u32 = v697 & 110100480u32;
    let mut v701: u32 = v699 ^ v700;
    let mut v702: u32 = v698.wrapping_add(1764744278u32);
    let mut v703: u32 = v701 << 1 as u64;
    let mut v704: u32 = v702.wrapping_sub(v703);
    let mut v705: u32 = v686 << 8 as u64;
    let mut v706: u32 = v705.wrapping_add(3364315136u32);
    let mut v707: u32 = v706 ^ 3364315136u32;
    let mut v708: u32 = v707 << 1 as u64;
    let mut v709: u32 = v708 & 3712497664u32;
    let mut v710: u32 = v707.wrapping_add(1856248843u32);
    let mut v711: u32 = v710.wrapping_sub(v709);
    let mut v712: u32 = v704 ^ 1764744278u32;
    let mut v713: u32 = v711 ^ 1856248843u32;
    let mut v714: u32 = v712 | v713;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 2991946400u32;
    let mut v717: u32 = v714.wrapping_add(1495973200u32);
    let mut v718: u32 = v717.wrapping_sub(v716);
    let mut v719: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v720: u64 = prefix_read_sized::<8>(ctx, v719);
    let mut v721: u64 = v720 & (4294967295 as u64);
    let mut v722: u64 = v721 ^ (50 as u64);
    let mut v723: u64 = v722 << 1 as u64;
    let mut v724: u64 = v723 & (44 as u64);
    let mut v725: u64 = v722.wrapping_sub(v724);
    let mut v726: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v727: u64 = prefix_read_sized::<8>(ctx, v726);
    let mut v728: u32 = v727 as u32;
    let mut v729: u32 = v728 ^ 50u32;
    let mut v730: u32 = v729 << 1 as u64;
    let mut v731: u32 = v730 & 148u32;
    let mut v732: u32 = v729.wrapping_add(1032559178u32);
    let mut v733: u32 = v732.wrapping_sub(v731);
    let mut v734: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v735: u64 = prefix_read_sized::<4>(ctx, v734);
    let mut v736: u32 = v735 as u32;
    let mut v737: u32 = v736 ^ 50u32;
    let mut v738: u32 = v737 << 16 as u64;
    let mut v739: u32 = v737 << 17 as u64;
    let mut v740: u32 = v739 & 24641536u32;
    let mut v741: u32 = v725 as u32;
    let mut v742: u32 = v741.wrapping_add(1355878934u32);
    let mut v743: u32 = v742 << 8 as u64;
    let mut v744: u32 = v743 ^ 3507623424u32;
    let mut v745: u32 = v744 << 1 as u64;
    let mut v746: u32 = v745 & 1789120000u32;
    let mut v747: u32 = v744.wrapping_add(894560226u32);
    let mut v748: u32 = v747.wrapping_sub(v746);
    let mut v749: u32 = v738.wrapping_add(96228755u32);
    let mut v750: u32 = v749.wrapping_sub(v740);
    let mut v751: u32 = v750 ^ 96228755u32;
    let mut v752: u32 = v748 ^ 894560226u32;
    let mut v753: u32 = v752 | v751;
    let mut v754: u32 = v753 << 1 as u64;
    let mut v755: u32 = v754 & 4177968978u32;
    let mut v756: u32 = v753.wrapping_add(2088984489u32);
    let mut v757: u32 = v756.wrapping_sub(v755);
    let mut v758: u64 = v8
        .wrapping_add(18446744073709551312 as u64);
    let mut v759: u64 = prefix_read_sized::<8>(ctx, v758);
    let mut v760: u32 = v759 as u32;
    let mut v761: u32 = v760 ^ 50u32;
    let mut v762: u32 = v761 << 1 as u64;
    let mut v763: u32 = v762 & 346u32;
    let mut v764: u32 = v761.wrapping_add(76650669u32);
    let mut v765: u32 = v764.wrapping_sub(v763);
    let mut v766: u32 = v757 ^ 2088984489u32;
    let mut v767: u32 = v765 ^ 76650669u32;
    let mut v768: u32 = v766 | v767;
    let mut v769: u32 = v768 << 1 as u64;
    let mut v770: u32 = v769 & 13995922u32;
    let mut v771: u32 = v768.wrapping_sub(v770);
    let mut v772: u32 = v771 << 8 as u64;
    let mut v773: u32 = v772.wrapping_add(1791478016u32);
    let mut v774: u32 = v773 ^ 1791478016u32;
    let mut v775: u32 = v774 << 1 as u64;
    let mut v776: u32 = v775 & 2672258560u32;
    let mut v777: u32 = v774.wrapping_add(1336129405u32);
    let mut v778: u32 = v777.wrapping_sub(v776);
    let mut v779: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v780: u64 = prefix_read_sized::<4>(ctx, v779);
    let mut v781: u64 = v780 ^ (50 as u64);
    let mut v782: u64 = v780 << 1 as u64;
    let mut v783: u64 = v782 & (136 as u64);
    let mut v784: u64 = v781.wrapping_sub(v783);
    let mut v785: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v786: u64 = prefix_read_sized::<8>(ctx, v785);
    let mut v787: u32 = v786 as u32;
    let mut v788: u32 = v787 ^ 50u32;
    let mut v789: u32 = v788 << 1 as u64;
    let mut v790: u32 = v789 & 172u32;
    let mut v791: u32 = v788.wrapping_sub(v790);
    let mut v792: u32 = v784 as u32;
    let mut v793: u32 = v792 << 16 as u64;
    let mut v794: u32 = v793.wrapping_add(2521038848u32);
    let mut v795: u32 = v794 ^ 2521038848u32;
    let mut v796: u32 = v794 & 161021952u32;
    let mut v797: u32 = v795 & 2145320960u32;
    let mut v798: u32 = v797 ^ v796;
    let mut v799: u32 = v795.wrapping_add(1447450226u32);
    let mut v800: u32 = v798 << 1 as u64;
    let mut v801: u32 = v799.wrapping_sub(v800);
    let mut v802: u32 = v791 << 8 as u64;
    let mut v803: u32 = v802.wrapping_add(313742848u32);
    let mut v804: u32 = v803 ^ 313742848u32;
    let mut v805: u32 = v804 << 1 as u64;
    let mut v806: u32 = v805 & 276295168u32;
    let mut v807: u32 = v804.wrapping_add(138147762u32);
    let mut v808: u32 = v807.wrapping_sub(v806);
    let mut v809: u32 = v801 ^ 1447450226u32;
    let mut v810: u32 = v808 ^ 138147762u32;
    let mut v811: u32 = v810 | v809;
    let mut v812: u32 = v811 << 1 as u64;
    let mut v813: u32 = v812 & 197299148u32;
    let mut v814: u32 = v811.wrapping_add(98649574u32);
    let mut v815: u32 = v814.wrapping_sub(v813);
    let mut v816: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v817: u64 = prefix_read_sized::<8>(ctx, v816);
    let mut v818: u32 = v817 as u32;
    let mut v819: u32 = v818 ^ 50u32;
    let mut v820: u32 = v819 << 1 as u64;
    let mut v821: u32 = v820 & 332u32;
    let mut v822: u32 = v819.wrapping_add(173366950u32);
    let mut v823: u32 = v822.wrapping_sub(v821);
    let mut v824: u32 = v815 ^ 98649574u32;
    let mut v825: u32 = v823 ^ 173366950u32;
    let mut v826: u32 = v824 | v825;
    let mut v827: u32 = v826 << 1 as u64;
    let mut v828: u32 = v827 & 2832364u32;
    let mut v829: u32 = v826.wrapping_sub(v828);
    let mut v830: u32 = v829 << 8 as u64;
    let mut v831: u32 = v830.wrapping_add(362542592u32);
    let mut v832: u32 = v831 ^ 362542592u32;
    let mut v833: u32 = v832 << 1 as u64;
    let mut v834: u32 = v833 & 1123967488u32;
    let mut v835: u32 = v832.wrapping_add(561983778u32);
    let mut v836: u32 = v835.wrapping_sub(v834);
    let mut v837: u32 = v836 ^ 561983778u32;
    let mut v838: u32 = v837 | v354;
    let mut v839: u64 = v838 as u64;
    let mut v840: u32 = v778 ^ 1336129405u32;
    let mut v841: u32 = v733 ^ 1032559178u32;
    let mut v842: u32 = v840 | v841;
    let mut v843: u64 = v842 as u64;
    let mut v844: u64 = v8
        .wrapping_add(18446744073709549880 as u64);
    prefix_write_sized::<8>(ctx, v844, v843);
    let mut v846: u32 = v718 ^ 1495973200u32;
    let mut v847: u32 = v695 ^ 751412226u32;
    let mut v848: u32 = v846 | v847;
    let mut v849: u64 = v848 as u64;
    let mut v850: u64 = v8
        .wrapping_add(18446744073709549832 as u64);
    prefix_write_sized::<8>(ctx, v850, v849);
    let mut v852: u64 = v8
        .wrapping_add(18446744073709551336 as u64);
    let mut v853: u64 = prefix_read_sized::<8>(ctx, v852);
    let mut v854: u32 = v853 as u32;
    let mut v855: u32 = v854 ^ 50u32;
    let mut v856: u32 = v855 << 1 as u64;
    let mut v857: u32 = v856 & 182u32;
    let mut v858: u32 = v855.wrapping_sub(v857);
    let mut v859: u32 = v742 << 16 as u64;
    let mut v860: u32 = v859 ^ 303431680u32;
    let mut v861: u32 = v859 & 65536u32;
    let mut v862: u32 = v860 & 32702464u32;
    let mut v863: u32 = v862 ^ v861;
    let mut v864: u32 = v860.wrapping_add(2113053743u32);
    let mut v865: u32 = v863 << 1 as u64;
    let mut v866: u32 = v864.wrapping_sub(v865);
    let mut v867: u32 = v858 << 8 as u64;
    let mut v868: u32 = v867.wrapping_add(2362202880u32);
    let mut v869: u32 = v868 ^ 2362202880u32;
    let mut v870: u32 = v869 << 1 as u64;
    let mut v871: u32 = v870 & 3750681088u32;
    let mut v872: u32 = v869.wrapping_add(1875340562u32);
    let mut v873: u32 = v872.wrapping_sub(v871);
    let mut v874: u32 = v866 ^ 2113053743u32;
    let mut v875: u32 = v873 ^ 1875340562u32;
    let mut v876: u32 = v875 | v874;
    let mut v877: u32 = v876 << 1 as u64;
    let mut v878: u32 = v877 & 3534341752u32;
    let mut v879: u32 = v876.wrapping_add(1767170876u32);
    let mut v880: u32 = v879.wrapping_sub(v878);
    let mut v881: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v882: u64 = prefix_read_sized::<8>(ctx, v881);
    let mut v883: u32 = v882 as u32;
    let mut v884: u32 = v883 ^ 50u32;
    let mut v885: u32 = v884 << 1 as u64;
    let mut v886: u32 = v885 & 304u32;
    let mut v887: u32 = v884.wrapping_add(1731929752u32);
    let mut v888: u32 = v887.wrapping_sub(v886);
    let mut v889: u32 = v880 ^ 1767170876u32;
    let mut v890: u32 = v888 ^ 1731929752u32;
    let mut v891: u32 = v889 | v890;
    let mut v892: u32 = v891 << 1 as u64;
    let mut v893: u32 = v892 & 1589414u32;
    let mut v894: u32 = v891.wrapping_sub(v893);
    let mut v895: u32 = v894 << 8 as u64;
    let mut v896: u32 = v895.wrapping_add(2350928640u32);
    let mut v897: u32 = v896 ^ 2350928640u32;
    let mut v898: u32 = v896 << 1 as u64;
    let mut v899: u32 = v898 & 2746810368u32;
    let mut v900: u64 = v8
        .wrapping_add(18446744073709551328 as u64);
    let mut v901: u64 = prefix_read_sized::<8>(ctx, v900);
    let mut v902: u64 = v901 & (4294967295 as u64);
    let mut v903: u64 = v902 ^ (50 as u64);
    let mut v904: u64 = v903 << 1 as u64;
    let mut v905: u64 = v904 & (96 as u64);
    let mut v906: u64 = v903.wrapping_sub(v905);
    let mut v907: u32 = v906 as u32;
    let mut v908: u32 = v907.wrapping_add(475249712u32);
    let mut v909: u64 = v8
        .wrapping_add(18446744073709551360 as u64);
    let mut v910: u64 = prefix_read_sized::<8>(ctx, v909);
    let mut v911: u32 = v910 as u32;
    let mut v912: u32 = v911 ^ 50u32;
    let mut v913: u32 = v912 << 1 as u64;
    let mut v914: u32 = v913 & 4294967288u32;
    let mut v915: u32 = v912.wrapping_add(1948202492u32);
    let mut v916: u32 = v915.wrapping_sub(v914);
    let mut v917: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v918: u64 = prefix_read_sized::<8>(ctx, v917);
    let mut v919: u64 = v918 & (4294967295 as u64);
    let mut v920: u64 = v919 ^ (50 as u64);
    let mut v921: u64 = v920 << 1 as u64;
    let mut v922: u64 = v921 & (60 as u64);
    let mut v923: u64 = v920.wrapping_sub(v922);
    let mut v924: u32 = v923 as u32;
    let mut v925: u32 = v924.wrapping_add(157164318u32);
    let mut v926: u32 = v897.wrapping_add(1373405318u32);
    let mut v927: u32 = v926.wrapping_sub(v899);
    let mut v928: u32 = v927 ^ 1373405318u32;
    let mut v929: u32 = v925 ^ 157164318u32;
    let mut v930: u32 = v928 | v929;
    let mut v931: u64 = v930 as u64;
    let mut v932: u32 = v916 ^ 1948202492u32;
    let mut v933: u32 = v932 | v674;
    let mut v934: u32 = v933 << 1 as u64;
    let mut v935: u32 = v934 & 43346u32;
    let mut v936: u32 = v933.wrapping_sub(v935);
    let mut v937: u64 = v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v938: u64 = prefix_read_sized::<8>(ctx, v937);
    let mut v939: u32 = v938 as u32;
    let mut v940: u32 = v939 ^ 50u32;
    let mut v941: u32 = v940 << 1 as u64;
    let mut v942: u32 = v941 & 16777164u32;
    let mut v943: u32 = v940.wrapping_sub(v942);
    let mut v944: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v945: u64 = prefix_read_sized::<8>(ctx, v944);
    let mut v946: u32 = v945 as u32;
    let mut v947: u32 = v946 ^ 50u32;
    let mut v948: u32 = v947 << 1 as u64;
    let mut v949: u32 = v948 & 188u32;
    let mut v950: u32 = v947.wrapping_add(77384030u32);
    let mut v951: u32 = v950.wrapping_sub(v949);
    let mut v952: u32 = v936 << 16 as u64;
    let mut v953: u32 = v952.wrapping_add(1420361728u32);
    let mut v954: u32 = v953 ^ 1420361728u32;
    let mut v955: u32 = v954 << 1 as u64;
    let mut v956: u32 = v955 & 1354891264u32;
    let mut v957: u32 = v954.wrapping_add(677474752u32);
    let mut v958: u32 = v957.wrapping_sub(v956);
    let mut v959: u32 = v943 << 8 as u64;
    let mut v960: u32 = v959.wrapping_add(4065453568u32);
    let mut v961: u32 = v960 ^ 4065453568u32;
    let mut v962: u32 = v961 << 1 as u64;
    let mut v963: u32 = v962 & 2262140928u32;
    let mut v964: u32 = v961.wrapping_add(1131070602u32);
    let mut v965: u32 = v964.wrapping_sub(v963);
    let mut v966: u32 = v958 ^ 677474752u32;
    let mut v967: u32 = v965 ^ 1131070602u32;
    let mut v968: u32 = v966 | v967;
    let mut v969: u32 = v968 << 1 as u64;
    let mut v970: u32 = v969 & 775085356u32;
    let mut v971: u32 = v968.wrapping_add(387542678u32);
    let mut v972: u32 = v971.wrapping_sub(v970);
    let mut v973: u32 = v972 ^ 387542678u32;
    let mut v974: u32 = v908 ^ 475249712u32;
    let mut v975: u32 = v973 | v974;
    let mut v976: u64 = v8
        .wrapping_add(18446744073709551376 as u64);
    let mut v977: u64 = prefix_read_sized::<8>(ctx, v976);
    let mut v978: u32 = v977 as u32;
    let mut v979: u32 = v978 ^ 50u32;
    let mut v980: u32 = v979 << 1 as u64;
    let mut v981: u32 = v980 & 65438u32;
    let mut v982: u32 = v979.wrapping_sub(v981);
    let mut v983: u64 = v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v984: u64 = prefix_read_sized::<8>(ctx, v983);
    let mut v985: u32 = v984 as u32;
    let mut v986: u32 = v985 ^ 50u32;
    let mut v987: u32 = v986 << 1 as u64;
    let mut v988: u32 = v987 & 262u32;
    let mut v989: u32 = v986.wrapping_sub(v988);
    let mut v990: u32 = v982 << 16 as u64;
    let mut v991: u32 = v990.wrapping_add(1255079936u32);
    let mut v992: u32 = v991 ^ 1255079936u32;
    let mut v993: u32 = v992 << 1 as u64;
    let mut v994: u32 = v993 & 862060544u32;
    let mut v995: u32 = v992.wrapping_add(431079804u32);
    let mut v996: u32 = v995.wrapping_sub(v994);
    let mut v997: u32 = v989 << 8 as u64;
    let mut v998: u32 = v997.wrapping_add(1822851840u32);
    let mut v999: u32 = v998 ^ 1822851840u32;
    let mut v1000: u32 = v999 << 1 as u64;
    let mut v1001: u32 = v1000 & 1128898560u32;
    let mut v1002: u32 = v999.wrapping_add(564449346u32);
    let mut v1003: u32 = v1002.wrapping_sub(v1001);
    let mut v1004: u32 = v996 ^ 431079804u32;
    let mut v1005: u32 = v1003 ^ 564449346u32;
    let mut v1006: u32 = v1005 | v1004;
    let mut v1007: u32 = v1006 << 1 as u64;
    let mut v1008: u32 = v1007 & 123410194u32;
    let mut v1009: u32 = v1006.wrapping_add(61705097u32);
    let mut v1010: u32 = v1009.wrapping_sub(v1008);
    let mut v1011: u32 = v1010 ^ 61705097u32;
    let mut v1012: u32 = v951 ^ 77384030u32;
    let mut v1013: u32 = v1011 | v1012;
    let mut v1014: u32 = v1013 << 1 as u64;
    let mut v1015: u32 = v1014 & 16359546u32;
    let mut v1016: u32 = v1013.wrapping_sub(v1015);
    let mut v1017: u32 = v1016 << 8 as u64;
    let mut v1018: u32 = v1017.wrapping_add(4241505536u32);
    let mut v1019: u32 = v1018 ^ 4241505536u32;
    let mut v1020: u32 = v1019 << 1 as u64;
    let mut v1021: u32 = v1020 & 2098249728u32;
    let mut v1022: u32 = v1019.wrapping_add(1049125099u32);
    let mut v1023: u32 = v1022.wrapping_sub(v1021);
    let mut v1024: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v1025: u64 = prefix_read_sized::<8>(ctx, v1024);
    let mut v1026: u64 = v1025 & (4294967295 as u64);
    let mut v1027: u64 = v1026 ^ (50 as u64);
    let mut v1028: u64 = v1027 << 1 as u64;
    let mut v1029: u64 = v1028 & (6 as u64);
    let mut v1030: u64 = v1027.wrapping_sub(v1029);
    let mut v1031: u32 = v1030 as u32;
    let mut v1032: u32 = v1031.wrapping_add(473365251u32);
    let mut v1033: u32 = v1023 ^ 1049125099u32;
    let mut v1034: u32 = v1032 ^ 473365251u32;
    let mut v1035: u32 = v1033 | v1034;
    let mut v1036: u64 = v1035 as u64;
    let mut v1037: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v1038: u64 = prefix_read_sized::<8>(ctx, v1037);
    prefix_write_sized::<8>(ctx, v380, v1038);
    let mut v1040: u64 = v1038
        .wrapping_add(2314 as u64);
    let mut v1041: u64 = prefix_read_sized::<1>(ctx, v1040);
    let mut v1042: u32 = v1041 as u32;
    let mut v1043: u32 = v1042 & 255u32;
    let mut v1044: u32 = v1043 ^ 50u32;
    let mut v1045: u32 = v1044 << 1 as u64;
    let mut v1046: u32 = v1045 & 46u32;
    let mut v1047: u32 = v1044.wrapping_sub(v1046);
    let mut v1048: u32 = v1047.wrapping_add(594649623u32);
    let mut v1049: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v1050: u64 = prefix_read_sized::<8>(ctx, v1049);
    let mut v1051: u64 = v1050
        .wrapping_add(5447 as u64);
    let mut v1052: u64 = prefix_read_sized::<1>(ctx, v1051);
    let mut v1053: u32 = v1052 as u32;
    let mut v1054: u32 = v1053 & 255u32;
    let mut v1055: u32 = v1054 ^ 50u32;
    let mut v1056: u32 = v1055 << 1 as u64;
    let mut v1057: u32 = v1056 & 106u32;
    let mut v1058: u32 = v1055.wrapping_sub(v1057);
    let mut v1059: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v1060: u64 = prefix_read_sized::<8>(ctx, v1059);
    let mut v1061: u64 = v1060
        .wrapping_add(5485 as u64);
    let mut v1062: u64 = prefix_read_sized::<1>(ctx, v1061);
    let mut v1063: u32 = v1062 as u32;
    let mut v1064: u32 = v1063 & 255u32;
    let mut v1065: u32 = v1064 ^ 50u32;
    let mut v1066: u32 = v1065 << 1 as u64;
    let mut v1067: u32 = v1066 & 356u32;
    let mut v1068: u32 = v1065.wrapping_sub(v1067);
    let mut v1069: u32 = v1058 << 16 as u64;
    let mut v1070: u32 = v1069.wrapping_add(3325362176u32);
    let mut v1071: u32 = v1070 ^ 3325362176u32;
    let mut v1072: u32 = v1071 << 1 as u64;
    let mut v1073: u32 = v1072 & 1690173440u32;
    let mut v1074: u32 = v1071.wrapping_add(845095267u32);
    let mut v1075: u32 = v1074.wrapping_sub(v1073);
    let mut v1076: u32 = v1068 << 8 as u64;
    let mut v1077: u32 = v1076.wrapping_add(1343926784u32);
    let mut v1078: u32 = v1077 ^ 1343926784u32;
    let mut v1079: u32 = v1078 << 1 as u64;
    let mut v1080: u32 = v1079 & 1977736704u32;
    let mut v1081: u32 = v1078.wrapping_add(988868525u32);
    let mut v1082: u32 = v1081.wrapping_sub(v1080);
    let mut v1083: u32 = v1075 ^ 845095267u32;
    let mut v1084: u32 = v1082 ^ 988868525u32;
    let mut v1085: u32 = v1084 | v1083;
    let mut v1086: u32 = v1085 << 1 as u64;
    let mut v1087: u32 = v1086 & 1912969422u32;
    let mut v1088: u32 = v1085.wrapping_add(956484711u32);
    let mut v1089: u32 = v1088.wrapping_sub(v1087);
    let mut v1090: u32 = v1089 ^ 956484711u32;
    let mut v1091: u32 = v1048 ^ 594649623u32;
    let mut v1092: u32 = v1090 | v1091;
    let mut v1093: u32 = v1092 << 1 as u64;
    let mut v1094: u32 = v1093 & 13339654u32;
    let mut v1095: u32 = v1092.wrapping_sub(v1094);
    let mut v1096: u32 = v1095 << 8 as u64;
    let mut v1097: u32 = v1096.wrapping_add(1707475712u32);
    let mut v1098: u32 = v1097 ^ 1707475712u32;
    let mut v1099: u32 = v1098 << 1 as u64;
    let mut v1100: u32 = v1099 & 1993882624u32;
    let mut v1101: u32 = v1098.wrapping_add(996941442u32);
    let mut v1102: u32 = v1101.wrapping_sub(v1100);
    let mut v1103: u64 = v1060
        .wrapping_add(4825 as u64);
    let mut v1104: u64 = prefix_read_sized::<1>(ctx, v1103);
    let mut v1105: u64 = v1104 & (255 as u64);
    let mut v1106: u64 = v1105 ^ (50 as u64);
    let mut v1107: u64 = v1105 << 1 as u64;
    let mut v1108: u64 = v1107 & (386 as u64);
    let mut v1109: u64 = v1106.wrapping_sub(v1108);
    let mut v1110: u32 = v1109 as u32;
    let mut v1111: u32 = v1110.wrapping_add(2097316801u32);
    let mut v1112: u32 = v1102 ^ 996941442u32;
    let mut v1113: u32 = v1111 ^ 2097316801u32;
    let mut v1114: u32 = v1112 | v1113;
    let mut v1115: u64 = v1114 as u64;
    let mut v1116: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v1117: u64 = prefix_read_sized::<8>(ctx, v1116);
    let mut v1118: u64 = v1117
        .wrapping_add(2830 as u64);
    let mut v1119: u64 = prefix_read_sized::<1>(ctx, v1118);
    let mut v1120: u32 = v1119 as u32;
    let mut v1121: u32 = v1120 & 255u32;
    let mut v1122: u32 = v1121 ^ 50u32;
    let mut v1123: u32 = v1122 << 1 as u64;
    let mut v1124: u32 = v1123 & 140u32;
    let mut v1125: u32 = v1122.wrapping_sub(v1124);
    let mut v1126: u32 = v1125 << 16 as u64;
    let mut v1127: u32 = v1126.wrapping_add(21364736u32);
    let mut v1128: u32 = v1127 ^ 21364736u32;
    let mut v1129: u32 = v1125 << 17 as u64;
    let mut v1130: u32 = v1129.wrapping_add(42729472u32);
    let mut v1131: u32 = v1130 & 555876352u32;
    let mut v1132: u32 = v1048 << 8 as u64;
    let mut v1133: u32 = v1132 ^ 1906448128u32;
    let mut v1134: u32 = v1133 << 1 as u64;
    let mut v1135: u32 = v1134 & 897082880u32;
    let mut v1136: u32 = v1133.wrapping_add(448541576u32);
    let mut v1137: u32 = v1136.wrapping_sub(v1135);
    let mut v1138: u32 = v1128.wrapping_sub(v1131);
    let mut v1139: u32 = v1138.wrapping_add(277951961u32);
    let mut v1140: u32 = v1139 ^ 277951961u32;
    let mut v1141: u32 = v1137 ^ 448541576u32;
    let mut v1142: u32 = v1140 | v1141;
    let mut v1143: u32 = v1142 << 1 as u64;
    let mut v1144: u32 = v1143 & 1851581900u32;
    let mut v1145: u32 = v1142.wrapping_add(925790950u32);
    let mut v1146: u32 = v1145.wrapping_sub(v1144);
    let mut v1147: u64 = v1060
        .wrapping_add(2572 as u64);
    let mut v1148: u64 = prefix_read_sized::<1>(ctx, v1147);
    let mut v1149: u32 = v1148 as u32;
    let mut v1150: u32 = v1149 & 255u32;
    let mut v1151: u32 = v1150 ^ 50u32;
    let mut v1152: u32 = v1151 << 1 as u64;
    let mut v1153: u32 = v1152 & 142u32;
    let mut v1154: u32 = v1151.wrapping_add(252538951u32);
    let mut v1155: u32 = v1154.wrapping_sub(v1153);
    let mut v1156: u32 = v1146 ^ 925790950u32;
    let mut v1157: u32 = v1155 ^ 252538951u32;
    let mut v1158: u32 = v1156 | v1157;
    let mut v1159: u32 = v1158 << 1 as u64;
    let mut v1160: u32 = v1159 & 319846u32;
    let mut v1161: u32 = v1158.wrapping_sub(v1160);
    let mut v1162: u32 = v1161 << 8 as u64;
    let mut v1163: u32 = v1162.wrapping_add(40940288u32);
    let mut v1164: u32 = v1163 ^ 40940288u32;
    let mut v1165: u32 = v1164 << 1 as u64;
    let mut v1166: u32 = v1165 & 2655153664u32;
    let mut v1167: u32 = v1164.wrapping_add(1327577005u32);
    let mut v1168: u32 = v1167.wrapping_sub(v1166);
    let mut v1169: u64 = v1050
        .wrapping_add(3376 as u64);
    let mut v1170: u64 = prefix_read_sized::<1>(ctx, v1169);
    let mut v1171: u64 = v1170 & (255 as u64);
    let mut v1172: u64 = v1171 ^ (50 as u64);
    let mut v1173: u64 = v1171 << 1 as u64;
    let mut v1174: u64 = v1173 & (386 as u64);
    let mut v1175: u64 = v1172.wrapping_sub(v1174);
    let mut v1176: u32 = v1175 as u32;
    let mut v1177: u32 = v1176.wrapping_add(1396039873u32);
    let mut v1178: u32 = v1168 ^ 1327577005u32;
    let mut v1179: u32 = v1177 ^ 1396039873u32;
    let mut v1180: u32 = v1178 | v1179;
    let mut v1181: u64 = v1180 as u64;
    let mut v1182: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v1183: u64 = prefix_read_sized::<8>(ctx, v1182);
    let mut v1184: u64 = v1183 << 32 as u64;
    let mut v1185: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1186: u64 = (v1184 as i64 >> 30 as u64)
        as u64;
    let mut v1187: u64 = v1186.wrapping_add(v1185);
    let mut v1188: u64 = prefix_read_sized::<4>(ctx, v1187);
    let mut v1189: u64 = v1188 << 32 as u64;
    let mut v1190: u64 = (v1189 as i64 >> 32 as u64)
        as u64;
    let mut v1191: u64 = p1
        .wrapping_add(2933438 as u64);
    let mut v1192: u64 = v1191.wrapping_add(v1190);
    let mut v1193: u64 = v1183
        .wrapping_add(4 as u64);
    let mut v1194: u64 = v1193 & (4294967295 as u64);
    let mut v1195: u32 = v96 << 1 as u64;
    let mut v1196: u64 = v1195 as u64;
    let mut v1197: u32 = v96.wrapping_add(1677107361u32);
    let mut v1198: u64 = v1197 as u64;
    let mut v1199: u64 = prefix_read_sized::<8>(ctx, v526);
    let mut v1200: u64 = v1199 << 1 as u64;
    let mut v1201: u64 = v1200 & (4294967294 as u64);
    let mut v1202: u64 = v1199
        .wrapping_add(1372184837 as u64);
    let mut v1203: u64 = v1202 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v526, v1203);
    let mut v1205: u32 = v975 << 1 as u64;
    let mut v1206: u64 = v1205 as u64;
    let mut v1207: u32 = v975.wrapping_add(395745001u32);
    let mut v1208: u64 = v1207 as u64;
    let mut v1209: u64 = v8
        .wrapping_add(18446744073709540744 as u64);
    prefix_write_sized::<8>(ctx, v1209, v1208);
    let mut v1211: u64 = prefix_read_sized::<8>(ctx, v237);
    let mut v1212: u32 = v1211 as u32;
    let mut v1213: u32 = v1212 << 1 as u64;
    let mut v1214: u32 = v1213 ^ v1212;
    let mut v1215: u8 = ((v1213 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1216: u8 = v1213 as u8;
    let mut v1217: u8 = (v1216 as u64 >> 4 as u64)
        as u8;
    let mut v1218: u8 = v1217 ^ v1216;
    let mut v1219: u8 = (v1218 as u64 >> 2 as u64)
        as u8;
    let mut v1220: u8 = v1219 ^ v1218;
    let mut v1221: u8 = (v1220 as u64 >> 1 as u64)
        as u8;
    let mut v1222: u8 = v1221 ^ v1220;
    let mut v1223: u64 = v1213 as u64;
    prefix_write_sized::<4>(ctx, v816, v1223);
    let mut v1225: u64 = prefix_read_sized::<8>(ctx, v301);
    let mut v1226: u64 = v1225 << 1 as u64;
    let mut v1227: u64 = v1226 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v852, v1227);
    let mut v1229: u64 = prefix_read_sized::<8>(ctx, v314);
    let mut v1230: u64 = v1229 << 1 as u64;
    let mut v1231: u64 = v1230 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v881, v1231);
    let mut v1233: u64 = prefix_read_sized::<8>(ctx, v378);
    let mut v1234: u64 = v1233 << 1 as u64;
    let mut v1235: u64 = v1234 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v917, v1235);
    let mut v1237: u64 = prefix_read_sized::<8>(ctx, v454);
    let mut v1238: u64 = v1237 << 1 as u64;
    let mut v1239: u64 = v1238 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v909, v1239);
    let mut v1241: u64 = prefix_read_sized::<8>(ctx, v593);
    let mut v1242: u64 = v1241 << 1 as u64;
    let mut v1243: u64 = v1242 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v944, v1243);
    let mut v1245: u64 = prefix_read_sized::<8>(ctx, v650);
    let mut v1246: u64 = v1245 << 1 as u64;
    let mut v1247: u64 = v1246 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v937, v1247);
    let mut v1249: u64 = v8
        .wrapping_add(18446744073709546840 as u64);
    prefix_write_sized::<8>(ctx, v1249, v839);
    let mut v1251: u32 = v838 << 1 as u64;
    let mut v1252: u64 = v1251 as u64;
    prefix_write_sized::<4>(ctx, v976, v1252);
    let mut v1254: u64 = prefix_read_sized::<8>(ctx, v844);
    let mut v1255: u64 = v1254 << 1 as u64;
    let mut v1256: u64 = v1255 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v983, v1256);
    let mut v1258: u64 = prefix_read_sized::<8>(ctx, v850);
    let mut v1259: u64 = v1258 << 1 as u64;
    let mut v1260: u64 = v1259 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v1024, v1260);
    let mut v1262: u64 = v8
        .wrapping_add(18446744073709550480 as u64);
    prefix_write_sized::<8>(ctx, v1262, v931);
    let mut v1264: u32 = v930 << 1 as u64;
    let mut v1265: u64 = v1264 as u64;
    let mut v1266: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<4>(ctx, v1266, v1265);
    let mut v1268: u64 = v8
        .wrapping_add(18446744073709547224 as u64);
    prefix_write_sized::<8>(ctx, v1268, v1036);
    let mut v1270: u32 = v1035 << 1 as u64;
    let mut v1271: u64 = v1270 as u64;
    let mut v1272: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<4>(ctx, v1272, v1271);
    let mut v1274: u64 = v8
        .wrapping_add(18446744073709547544 as u64);
    prefix_write_sized::<8>(ctx, v1274, v1115);
    let mut v1276: u32 = v1114 << 1 as u64;
    let mut v1277: u64 = v1276 as u64;
    prefix_write_sized::<4>(ctx, v1182, v1277);
    let mut v1279: u32 = v1180 << 1 as u64;
    let mut v1280: u64 = v1279 as u64;
    let mut v1281: u64 = p1
        .wrapping_add(2938192 as u64);
    let mut v1282: u64 = v1192.wrapping_sub(p1);
    *p0 = 1837301223 as u64;
    *v1 = v1281;
    *v3 = v1185;
    *v4 = v1192;
    *v5 = v1194;
    *v6 = v1181;
    *v7 = v8;
    *v9 = v10;
    *v11 = v1198;
    *v12 = v1206;
    *v13 = v1201;
    *v15 = v1196;
    *v16 = v1280;
    *v17 = v839;
    *v18 = 2859588109 as u64;
    *v19 = v1181;
    let mut v1299: u64 = v1211 >> 31 as u64;
    let mut v1300: u64 = v1299 & (1 as u64);
    let mut v1301: u8 = v1222 << 2 as u64;
    let mut v1302: u8 = v1301 & 4u8;
    let mut v1303: u8 = v1302 ^ 4u8;
    let mut v1304: u64 = v1303 as u64;
    let mut v1305: u64 = (if v1215 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1306: u32 = (v1213 as u64 >> 24 as u64)
        as u32;
    let mut v1307: u32 = v1306 & 128u32;
    let mut v1308: u64 = v1307 as u64;
    let mut v1309: u32 = (v1214 as u64 >> 20 as u64)
        as u32;
    let mut v1310: u32 = v1309 & 2048u32;
    let mut v1311: u64 = v1310 as u64;
    let mut v1312: u64 = v1305 | v1300;
    let mut v1313: u64 = v1312 | v1308;
    let mut v1314: u64 = v1313 | v1311;
    let mut v1315: u64 = v1314 | v1304;
    *v21 = v1315;
    *v22 = 2245 as u64;
    return v1282;
}
pub(crate) unsafe fn temari_spc_key_setup_2cd550(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v27.wrapping_add(379860377u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_mul(125400505 as u64);
    let mut v31: u64 = v30 >> 40 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294958528u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v26.wrapping_add(1945047715u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v22.wrapping_mul(v37);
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
    let mut v56: u8 = ((v55 == (1837301478 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v0.wrapping_add(1 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = (if v56 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v65: u64 = v64.wrapping_add(v4);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = v56 as u64;
    let mut v68: u64 = v4.wrapping_add(v67);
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
    *p0 = v58;
    *v1 = v2;
    *v63 = v76;
    *v62 = v70;
    *v3 = v66;
    *v61 = v50;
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
    *v60 = v119;
    *v59 = 2245 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_key_setup_2cd5cf(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v5
        .wrapping_add(4294967294 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v19 & (3354214722 as u64);
    let mut v32: u64 = v13.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709534472 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709550832 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        .wrapping_add(876671739 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v39);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709549968 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42
        .wrapping_add(23873462 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v44);
    let mut v46: u64 = v9
        .wrapping_add(18446744073709550016 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(845918591 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v49);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709549952 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52
        .wrapping_add(1314573880 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v54);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709549960 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(550293856 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v59);
    let mut v61: u64 = v17 & (2744369674 as u64);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709547608 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v63.wrapping_sub(v61);
    let mut v65: u64 = v64 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v65);
    let mut v67: u64 = v9
        .wrapping_add(18446744073709549936 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v68
        .wrapping_add(591117584 as u64);
    let mut v70: u64 = v69 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v67, v70);
    let mut v72: u64 = v9
        .wrapping_add(18446744073709549824 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v73
        .wrapping_add(1871387971 as u64);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v72, v75);
    let mut v77: u64 = v9
        .wrapping_add(18446744073709546840 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v78
        .wrapping_add(1223148192 as u64);
    let mut v80: u64 = v79 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v77, v80);
    let mut v82: u64 = v9
        .wrapping_add(18446744073709549880 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(2063637380 as u64);
    let mut v85: u64 = v84 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v82, v85);
    let mut v87: u64 = v9
        .wrapping_add(18446744073709549832 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v88
        .wrapping_add(1923850082 as u64);
    let mut v90: u64 = v89 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v87, v90);
    let mut v92: u64 = v9
        .wrapping_add(18446744073709550480 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v93
        .wrapping_add(1919742987 as u64);
    let mut v95: u64 = v94 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v92, v95);
    let mut v97: u64 = v15 & (791490002 as u64);
    let mut v98: u64 = v9
        .wrapping_add(18446744073709540744 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v99.wrapping_sub(v97);
    let mut v101: u64 = v100 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v101);
    let mut v103: u64 = v9
        .wrapping_add(18446744073709547224 as u64);
    let mut v104: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v105: u64 = v104
        .wrapping_add(1763494540 as u64);
    let mut v106: u64 = v105 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v103, v106);
    let mut v108: u64 = v9
        .wrapping_add(18446744073709547544 as u64);
    let mut v109: u64 = prefix_read_sized::<8>(ctx, v108);
    let mut v110: u64 = v109
        .wrapping_add(1826082849 as u64);
    let mut v111: u64 = v110 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v108, v111);
    let mut v113: u64 = v26
        .wrapping_add(658664872 as u64);
    let mut v114: u64 = v113 & (4294967295 as u64);
    let mut v115: u64 = v9
        .wrapping_add(18446744073709540752 as u64);
    prefix_write_sized::<8>(ctx, v115, v114);
    let mut v117: u64 = v9
        .wrapping_add(18446744073709551240 as u64);
    let mut v118: u64 = prefix_read_sized::<4>(ctx, v117);
    let mut v119: u64 = v118 & (1753343478 as u64);
    prefix_write_sized::<4>(ctx, v117, v119);
    let mut v121: u64 = v9
        .wrapping_add(18446744073709551336 as u64);
    let mut v122: u64 = prefix_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v122 & (47746924 as u64);
    prefix_write_sized::<4>(ctx, v121, v123);
    let mut v125: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v126: u64 = prefix_read_sized::<4>(ctx, v125);
    let mut v127: u64 = v126 & (1691837182 as u64);
    prefix_write_sized::<4>(ctx, v125, v127);
    let mut v129: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    let mut v130: u64 = prefix_read_sized::<4>(ctx, v129);
    let mut v131: u64 = v130 & (2629147760 as u64);
    prefix_write_sized::<4>(ctx, v129, v131);
    let mut v133: u64 = v9
        .wrapping_add(18446744073709551360 as u64);
    let mut v134: u64 = prefix_read_sized::<4>(ctx, v133);
    let mut v135: u64 = v134 & (1100587712 as u64);
    prefix_write_sized::<4>(ctx, v133, v135);
    let mut v137: u64 = v9
        .wrapping_add(18446744073709551408 as u64);
    let mut v138: u64 = prefix_read_sized::<4>(ctx, v137);
    let mut v139: u64 = v138 & (1182235168 as u64);
    prefix_write_sized::<4>(ctx, v137, v139);
    let mut v141: u64 = v9
        .wrapping_add(18446744073709551368 as u64);
    let mut v142: u64 = prefix_read_sized::<4>(ctx, v141);
    let mut v143: u64 = v142 & (3742775942 as u64);
    prefix_write_sized::<4>(ctx, v141, v143);
    let mut v145: u64 = v9
        .wrapping_add(18446744073709551376 as u64);
    let mut v146: u64 = prefix_read_sized::<4>(ctx, v145);
    let mut v147: u64 = v146 & (2446296384 as u64);
    prefix_write_sized::<4>(ctx, v145, v147);
    let mut v149: u64 = v9
        .wrapping_add(18446744073709551424 as u64);
    let mut v150: u64 = prefix_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v150 & (4127274760 as u64);
    prefix_write_sized::<4>(ctx, v149, v151);
    let mut v153: u64 = v9
        .wrapping_add(18446744073709551400 as u64);
    let mut v154: u64 = prefix_read_sized::<4>(ctx, v153);
    let mut v155: u64 = v154 & (3847700164 as u64);
    prefix_write_sized::<4>(ctx, v153, v155);
    let mut v157: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v158: u64 = prefix_read_sized::<4>(ctx, v157);
    let mut v159: u64 = v158 & (3839485974 as u64);
    prefix_write_sized::<4>(ctx, v157, v159);
    let mut v161: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v162: u64 = prefix_read_sized::<4>(ctx, v161);
    let mut v163: u64 = v162 & (3526989080 as u64);
    prefix_write_sized::<4>(ctx, v161, v163);
    let mut v165: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v166: u64 = prefix_read_sized::<4>(ctx, v165);
    let mut v167: u64 = v166 & (3652165698 as u64);
    prefix_write_sized::<4>(ctx, v165, v167);
    let mut v169: u64 = v21 & (1317329744 as u64);
    let mut v170: u64 = v9
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<4>(ctx, v170, v169);
    let mut v172: u64 = v5 << 32 as u64;
    let mut v173: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v174: u64 = (v172 as i64 >> 30 as u64)
        as u64;
    let mut v175: u64 = v174.wrapping_add(v173);
    let mut v176: u64 = prefix_read_sized::<4>(ctx, v175);
    let mut v177: u64 = v176 << 32 as u64;
    let mut v178: u64 = (v177 as i64 >> 32 as u64)
        as u64;
    let mut v179: u64 = p1
        .wrapping_add(2938319 as u64);
    let mut v180: u64 = v178.wrapping_add(v179);
    let mut v181: u8 = ((v180 < v179) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v182: u64 = (18446744073706613296 as u64)
        .wrapping_sub(p1);
    let mut v183: u64 = v182 ^ v178;
    let mut v184: u64 = v180 ^ v179;
    let mut v185: u64 = v184 & v183;
    let mut v186: u8 = ((v180 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v187: u8 = v180 as u8;
    let mut v188: u8 = (v187 as u64 >> 4 as u64)
        as u8;
    let mut v189: u8 = v188 ^ v187;
    let mut v190: u8 = (v189 as u64 >> 2 as u64)
        as u8;
    let mut v191: u8 = v190 ^ v189;
    let mut v192: u8 = (v191 as u64 >> 1 as u64)
        as u8;
    let mut v193: u8 = v192 ^ v191;
    let mut v194: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v180.wrapping_sub(p1);
    *p0 = v173;
    *v0 = v1;
    *v2 = v178;
    *v3 = v180;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v195;
    *v14 = 2859588109 as u64;
    *v16 = v61;
    *v18 = 325700249 as u64;
    *v20 = v169;
    *v22 = v30;
    *v23 = v24;
    *v25 = v114;
    let mut v213: u8 = v193 << 2 as u64;
    let mut v214: u8 = v213 & 4u8;
    let mut v215: u8 = v181;
    let mut v216: u8 = v214 | v215;
    let mut v217: u8 = v216 ^ 4u8;
    let mut v218: u64 = v217 as u64;
    let mut v219: u64 = (if v186 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v220: u64 = v180 >> 56 as u64;
    let mut v221: u64 = v220 & (128 as u64);
    let mut v222: u64 = v185 >> 52 as u64;
    let mut v223: u64 = v222 & (2048 as u64);
    let mut v224: u64 = v221 | v219;
    let mut v225: u64 = v224 | v223;
    let mut v226: u64 = v225 | v218;
    *v27 = v226;
    *v28 = 2245 as u64;
    return v196;
}
pub(crate) unsafe fn temari_spc_key_setup_2cd7e0(ctx: *mut super::prefix_context, 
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
    let mut v12: u32 = v9 as u32;
    let mut v13: u32 = v12.wrapping_mul(5621u32);
    let mut v14: u32 = v13.wrapping_add(3216129623u32);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v7.wrapping_mul(v15);
    let mut v17: u64 = v16 >> 44 as u64;
    let mut v18: u32 = v17 as u32;
    let mut v19: u32 = v18.wrapping_mul(4294961144u32);
    let mut v20: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v21: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v22: u32 = v19.wrapping_add(v14);
    let mut v23: u64 = v22 as u64;
    let mut v24: u64 = v21.wrapping_add(v23);
    let mut v25: u64 = prefix_read_sized::<1>(ctx, v24);
    let mut v26: u64 = v25 & (255 as u64);
    let mut v27: u64 = v26 ^ (2147417541 as u64);
    let mut v28: u64 = v25 << 1 as u64;
    let mut v29: u64 = v28 & (494 as u64);
    let mut v30: u64 = v29 ^ (100 as u64);
    let mut v31: u64 = v30.wrapping_add(v27);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(6419u32);
    let mut v34: u32 = v33.wrapping_add(2617617627u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u32 = v39.wrapping_add(v34);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v43 << 2 as u64;
    let mut v45: u64 = v44.wrapping_add(v41);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = v47 & 255u32;
    let mut v49: u32 = (v47 as u64 >> 8 as u64)
        as u32;
    let mut v50: u32 = v49 & 255u32;
    let mut v51: u32 = v48 ^ 41u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 206u32;
    let mut v54: u32 = v51.wrapping_add(1829302631u32);
    let mut v55: u32 = v54.wrapping_sub(v53);
    let mut v56: u32 = v55 ^ 755782754u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 2148019212u32;
    let mut v59: u32 = v56.wrapping_add(1255020038u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v60 ^ 181056286u32;
    let mut v62: u32 = v50 ^ 238u32;
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v63 & 292u32;
    let mut v65: u32 = v61.wrapping_mul(5621u32);
    let mut v66: u32 = v62.wrapping_add(3602523282u32);
    let mut v67: u32 = v66.wrapping_sub(v64);
    let mut v68: u32 = v67 ^ 2116692386u32;
    let mut v69: u32 = v61.wrapping_mul(11242u32);
    let mut v70: u32 = v68 << 1 as u64;
    let mut v71: u32 = v70 & 270534870u32;
    let mut v72: u32 = v65 ^ 2080361659u32;
    let mut v73: u32 = v68.wrapping_add(3726042219u32);
    let mut v74: u32 = v73.wrapping_sub(v71);
    let mut v75: u32 = v74 ^ 1988553066u32;
    let mut v76: u32 = v75.wrapping_mul(5621u32);
    let mut v77: u32 = v69 & 2013239670u32;
    let mut v78: u32 = v72.wrapping_add(2246634095u32);
    let mut v79: u32 = v78.wrapping_add(v77);
    let mut v80: u32 = (v47 as u64 >> 16 as u64)
        as u32;
    let mut v81: u32 = v80 & 255u32;
    let mut v82: u32 = v81 ^ 196u32;
    let mut v83: u32 = v75.wrapping_mul(11242u32);
    let mut v84: u32 = v82 << 1 as u64;
    let mut v85: u32 = v84 & 156u32;
    let mut v86: u32 = v76 ^ 1809840639u32;
    let mut v87: u32 = v82.wrapping_add(4746318u32);
    let mut v88: u32 = v87.wrapping_sub(v85);
    let mut v89: u32 = v88 ^ 9333868u32;
    let mut v90: u32 = v89 << 1 as u64;
    let mut v91: u32 = v83 & 1472197630u32;
    let mut v92: u32 = v90 & 25954928u32;
    let mut v93: u32 = v89.wrapping_add(1273902392u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u64 = v79 as u64;
    let mut v96: u64 = v7.wrapping_mul(v95);
    let mut v97: u32 = v94 ^ 1260926257u32;
    let mut v98: u32 = v91.wrapping_add(2517155115u32);
    let mut v99: u32 = v98.wrapping_add(v86);
    let mut v100: u32 = v97.wrapping_mul(5621u32);
    let mut v101: u64 = v96 >> 44 as u64;
    let mut v102: u32 = v100 ^ 4125335038u32;
    let mut v103: u32 = v97.wrapping_mul(11242u32);
    let mut v104: u32 = v103 & 1808219132u32;
    let mut v105: u32 = v101 as u32;
    let mut v106: u32 = v105.wrapping_mul(4294961144u32);
    let mut v107: u32 = v104.wrapping_add(201660716u32);
    let mut v108: u32 = v107.wrapping_add(v102);
    let mut v109: u64 = v108 as u64;
    let mut v110: u64 = v7.wrapping_mul(v109);
    let mut v111: u64 = v110 >> 44 as u64;
    let mut v112: u32 = v106.wrapping_add(v79);
    let mut v113: u64 = v112 as u64;
    let mut v114: u32 = (v47 as u64 >> 24 as u64)
        as u32;
    let mut v115: u32 = v114 ^ 77u32;
    let mut v116: u32 = v115.wrapping_mul(5621u32);
    let mut v117: u32 = v116 ^ 2138668535u32;
    let mut v118: u32 = v111 as u32;
    let mut v119: u32 = v118.wrapping_mul(4294961144u32);
    let mut v120: u32 = v115.wrapping_mul(11242u32);
    let mut v121: u32 = v120 & 3341294u32;
    let mut v122: u32 = v117.wrapping_add(2188327219u32);
    let mut v123: u32 = v122.wrapping_add(v121);
    let mut v124: u32 = v119.wrapping_add(v108);
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = v123 as u64;
    let mut v127: u64 = v7.wrapping_mul(v126);
    let mut v128: u64 = v127 >> 44 as u64;
    let mut v129: u32 = v128 as u32;
    let mut v130: u32 = v129.wrapping_mul(4294961144u32);
    let mut v131: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v132
        .wrapping_add(61 as u64);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u32 = v130.wrapping_add(v123);
    let mut v136: u64 = v135 as u64;
    let mut v137: u64 = v99 as u64;
    let mut v138: u64 = v7.wrapping_mul(v137);
    let mut v139: u64 = v138 >> 44 as u64;
    let mut v140: u32 = v139 as u32;
    let mut v141: u32 = v140.wrapping_mul(4294961144u32);
    let mut v142: u64 = v21.wrapping_add(v125);
    let mut v143: u64 = prefix_read_sized::<1>(ctx, v142);
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144 & 255u32;
    let mut v146: u64 = v21.wrapping_add(v136);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u32 = v147 as u32;
    let mut v149: u32 = v148 & 255u32;
    let mut v150: u32 = v149 ^ 50u32;
    let mut v151: u32 = v141.wrapping_add(v99);
    let mut v152: u64 = v151 as u64;
    let mut v153: u32 = v150 << 1 as u64;
    let mut v154: u32 = v153 & 52u32;
    let mut v155: u32 = v150.wrapping_sub(v154);
    let mut v156: u32 = v155 << 16 as u64;
    let mut v157: u32 = v145 ^ 50u32;
    let mut v158: u32 = v145 << 1 as u64;
    let mut v159: u32 = v158 & 386u32;
    let mut v160: u64 = v21.wrapping_add(v152);
    let mut v161: u64 = prefix_read_sized::<1>(ctx, v160);
    let mut v162: u32 = v161 as u32;
    let mut v163: u32 = v162 & 255u32;
    let mut v164: u32 = v157.wrapping_sub(v159);
    let mut v165: u32 = v164 << 8 as u64;
    let mut v166: u32 = v156.wrapping_add(4128899072u32);
    let mut v167: u32 = v166 ^ 4128899072u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 1092354048u32;
    let mut v170: u32 = v167.wrapping_add(1619971365u32);
    let mut v171: u32 = v170.wrapping_sub(v169);
    let mut v172: u32 = v165.wrapping_add(3207446784u32);
    let mut v173: u32 = v172 ^ 3207446784u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u64 = v21.wrapping_add(v113);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v175);
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v177 & 255u32;
    let mut v179: u32 = v174 & 878473216u32;
    let mut v180: u32 = v173.wrapping_add(1512978515u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u32 = v163 ^ 50u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 142u32;
    let mut v185: u32 = 0u32.wrapping_sub(v184);
    let mut v186: u32 = v171 ^ 1619971365u32;
    let mut v187: u32 = v181 ^ 1512978515u32;
    let mut v188: u32 = v186 | v187;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v182.wrapping_add(1367344455u32);
    let mut v191: u32 = v190.wrapping_sub(v184);
    let mut v192: u32 = v189 & 1550349504u32;
    let mut v193: u32 = v188.wrapping_add(775174752u32);
    let mut v194: u32 = v193.wrapping_sub(v192);
    let mut v195: u32 = v194 ^ 775174752u32;
    let mut v196: u32 = v191 ^ 1367344455u32;
    let mut v197: u32 = v195 | v196;
    let mut v198: u32 = v197 << 1 as u64;
    let mut v199: u32 = v12.wrapping_mul(6419u32);
    let mut v200: u32 = v198 & 14944078u32;
    let mut v201: u32 = v197.wrapping_sub(v200);
    let mut v202: u32 = v201 << 8 as u64;
    let mut v203: u64 = v21
        .wrapping_add(2678 as u64);
    let mut v204: u64 = prefix_read_sized::<1>(ctx, v203);
    let mut v205: u32 = v202.wrapping_add(1912841984u32);
    let mut v206: u32 = v205 ^ 1912841984u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 2936385024u32;
    let mut v209: u32 = v206.wrapping_add(1468192677u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u32 = v178 ^ 50u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 434u32;
    let mut v214: u32 = v211.wrapping_add(1825161177u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u64 = v21
        .wrapping_add(6107 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u32 = v199.wrapping_add(1015390819u32);
    let mut v219: u32 = v210 ^ 1468192677u32;
    let mut v220: u32 = v215 ^ 1825161177u32;
    let mut v221: u32 = v219 | v220;
    let mut v222: u64 = v218 as u64;
    let mut v223: u64 = v222
        .wrapping_mul(125400505 as u64);
    let mut v224: u64 = v223 >> 40 as u64;
    let mut v225: u32 = v224 as u32;
    let mut v226: u32 = v225.wrapping_mul(4294958528u32);
    let mut v227: u32 = v226.wrapping_add(v218);
    let mut v228: u64 = v227 as u64;
    let mut v229: u32 = v221 << 1 as u64;
    let mut v230: u32 = v229 & 2615131752u32;
    let mut v231: u32 = v221.wrapping_add(1307565876u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u64 = v232 as u64;
    let mut v234: u64 = v5
        .wrapping_add(5007 as u64);
    let mut v235: u64 = prefix_read_sized::<1>(ctx, v234);
    let mut v236: u64 = v228 << 2 as u64;
    let mut v237: u64 = v236.wrapping_add(v41);
    prefix_write_sized::<4>(ctx, v237, v233);
    let mut v239: u64 = v9 & (4294967295 as u64);
    let mut v240: u8 = ((v239 == (325700504 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v241: u64 = v9.wrapping_add(1 as u64);
    let mut v242: u64 = v241 & (4294967295 as u64);
    let mut v243: u64 = v235 & (255 as u64);
    let mut v244: u64 = v217 & (255 as u64);
    let mut v245: u64 = v204 & (255 as u64);
    let mut v246: u64 = v185 as u64;
    let mut v247: u64 = v134 & (255 as u64);
    let mut v248: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v249: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v250: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v251: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v252: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v253: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v254: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v255: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v256: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v257: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v258: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v259: u64 = (if v240 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v260: u64 = v259.wrapping_add(v11);
    let mut v261: u64 = v260 & (4294967295 as u64);
    let mut v262: u64 = v240 as u64;
    let mut v263: u64 = v11.wrapping_add(v262);
    let mut v264: u64 = v263 << 32 as u64;
    let mut v265: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v266: u64 = (v264 as i64 >> 30 as u64)
        as u64;
    let mut v267: u64 = v265.wrapping_add(v266);
    let mut v268: u64 = prefix_read_sized::<4>(ctx, v267);
    let mut v269: u64 = v268 << 32 as u64;
    let mut v270: u64 = (v269 as i64 >> 32 as u64)
        as u64;
    let mut v271: u64 = p1
        .wrapping_add(2938848 as u64);
    let mut v272: u64 = v270.wrapping_add(v271);
    let mut v273: u8 = ((v272 < v270) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v274: u64 = (18446744073706612767 as u64)
        .wrapping_sub(p1);
    let mut v275: u64 = v274 ^ v270;
    let mut v276: u64 = v272 ^ v270;
    let mut v277: u64 = v276 & v275;
    let mut v278: u8 = ((v272 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v279: u8 = v272 as u8;
    let mut v280: u8 = (v279 as u64 >> 4 as u64)
        as u8;
    let mut v281: u8 = v280 ^ v279;
    let mut v282: u8 = (v281 as u64 >> 2 as u64)
        as u8;
    let mut v283: u8 = v282 ^ v281;
    let mut v284: u8 = (v283 as u64 >> 1 as u64)
        as u8;
    let mut v285: u8 = v284 ^ v283;
    *p0 = v272;
    *v258 = v245;
    *v257 = v242;
    *v256 = v244;
    *v255 = v271;
    *v254 = v246;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v253 = v21;
    *v8 = v242;
    *v252 = v243;
    *v10 = v261;
    *v251 = v41;
    *v250 = v247;
    let mut v302: u8 = v285 << 2 as u64;
    let mut v303: u8 = v302 & 4u8;
    let mut v304: u8 = v273;
    let mut v305: u8 = v303 | v304;
    let mut v306: u8 = v305 ^ 4u8;
    let mut v307: u64 = v306 as u64;
    let mut v308: u64 = (if v278 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v309: u64 = v272 >> 56 as u64;
    let mut v310: u64 = v309 & (128 as u64);
    let mut v311: u64 = v277 >> 52 as u64;
    let mut v312: u64 = v311 & (2048 as u64);
    let mut v313: u64 = v310 | v308;
    let mut v314: u64 = v313 | v312;
    let mut v315: u64 = v314 | v307;
    *v249 = v315;
    *v248 = 2245 as u64;
    let mut v318: u64 = v272.wrapping_sub(p1);
    return v318;
}
pub(crate) unsafe fn temari_spc_key_setup_2cdb4b(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<8>(ctx, v26, v15);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709550832 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709549968 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709551336 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709550016 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = v8
        .wrapping_add(18446744073709549952 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709549960 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v8
        .wrapping_add(18446744073709551360 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v57.wrapping_sub(v59);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709549936 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v68);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709549824 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v70, v75);
    let mut v77: u64 = v20.wrapping_add(4 as u64);
    let mut v78: u64 = v77 & (4294967295 as u64);
    let mut v79: u64 = v8
        .wrapping_add(18446744073709546840 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v8
        .wrapping_add(18446744073709551376 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v80.wrapping_sub(v82);
    let mut v84: u64 = v83 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v79, v84);
    let mut v86: u64 = v8
        .wrapping_add(18446744073709549880 as u64);
    let mut v87: u64 = prefix_read_sized::<8>(ctx, v86);
    let mut v88: u64 = v8
        .wrapping_add(18446744073709551424 as u64);
    let mut v89: u64 = prefix_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v87.wrapping_sub(v89);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v86, v91);
    let mut v93: u64 = v8
        .wrapping_add(18446744073709549832 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v94.wrapping_sub(v96);
    let mut v98: u64 = v97 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v93, v98);
    let mut v100: u64 = v8
        .wrapping_add(18446744073709550480 as u64);
    let mut v101: u64 = prefix_read_sized::<8>(ctx, v100);
    let mut v102: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v101.wrapping_sub(v103);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v100, v105);
    let mut v107: u64 = v8
        .wrapping_add(18446744073709547224 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v110: u64 = prefix_read_sized::<4>(ctx, v109);
    let mut v111: u64 = v108.wrapping_sub(v110);
    let mut v112: u64 = v111 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v107, v112);
    let mut v114: u64 = v8
        .wrapping_add(18446744073709547544 as u64);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v114);
    let mut v116: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v115.wrapping_sub(v117);
    let mut v119: u64 = v118 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v114, v119);
    let mut v121: u64 = v8
        .wrapping_add(18446744073709540752 as u64);
    let mut v122: u64 = prefix_read_sized::<8>(ctx, v121);
    let mut v123: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v124: u64 = prefix_read_sized::<4>(ctx, v123);
    let mut v125: u64 = v122.wrapping_sub(v124);
    let mut v126: u64 = v125 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v121, v126);
    let mut v128: u32 = v4 as u32;
    let mut v129: u32 = v128 ^ 50u32;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 74u32;
    let mut v132: u32 = v129.wrapping_sub(v131);
    let mut v133: u32 = v132 << 16 as u64;
    let mut v134: u32 = v1 as u32;
    let mut v135: u32 = v134 ^ 50u32;
    let mut v136: u32 = v135 << 1 as u64;
    let mut v137: u32 = v136 & 16777142u32;
    let mut v138: u32 = v135.wrapping_sub(v137);
    let mut v139: u32 = v138 << 8 as u64;
    let mut v140: u32 = v133.wrapping_add(623181824u32);
    let mut v141: u32 = v140 ^ 623181824u32;
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 = v142 & 906625024u32;
    let mut v144: u32 = v141.wrapping_add(453338023u32);
    let mut v145: u32 = v144.wrapping_sub(v143);
    let mut v146: u32 = v139.wrapping_add(493673216u32);
    let mut v147: u32 = v146 ^ 493673216u32;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 3807020032u32;
    let mut v150: u32 = v147.wrapping_add(1903510152u32);
    let mut v151: u32 = v150.wrapping_sub(v149);
    let mut v152: u32 = v145 ^ 453338023u32;
    let mut v153: u32 = v151 ^ 1903510152u32;
    let mut v154: u32 = v152 | v153;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 1369523496u32;
    let mut v157: u32 = v154.wrapping_add(684761748u32);
    let mut v158: u32 = v157.wrapping_sub(v156);
    let mut v159: u32 = v23 as u32;
    let mut v160: u32 = v159 ^ 50u32;
    let mut v161: u32 = v160 << 1 as u64;
    let mut v162: u32 = v161 & 318u32;
    let mut v163: u32 = v160.wrapping_add(734586783u32);
    let mut v164: u32 = v163.wrapping_sub(v162);
    let mut v165: u32 = v158 ^ 684761748u32;
    let mut v166: u32 = v164 ^ 734586783u32;
    let mut v167: u32 = v165 | v166;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 16148300u32;
    let mut v170: u32 = v167.wrapping_sub(v169);
    let mut v171: u32 = v170 << 8 as u64;
    let mut v172: u32 = v171.wrapping_add(2066982400u32);
    let mut v173: u32 = v172 ^ 2066982400u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174 & 1300694528u32;
    let mut v176: u32 = v173.wrapping_add(650347290u32);
    let mut v177: u32 = v176.wrapping_sub(v175);
    let mut v178: u32 = v18 as u32;
    let mut v179: u32 = v178 ^ 50u32;
    let mut v180: u32 = v179 << 1 as u64;
    let mut v181: u32 = v180 & 220u32;
    let mut v182: u32 = v179.wrapping_add(25725294u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u32 = v177 ^ 650347290u32;
    let mut v185: u32 = v183 ^ 25725294u32;
    let mut v186: u32 = v184 | v185;
    let mut v187: u64 = v186 as u64;
    let mut v188: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v189: u64 = prefix_read_sized::<8>(ctx, v188);
    let mut v190: u64 = v189
        .wrapping_add(2041 as u64);
    let mut v191: u64 = prefix_read_sized::<1>(ctx, v190);
    let mut v192: u32 = v191 as u32;
    let mut v193: u32 = v192 & 255u32;
    let mut v194: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v195
        .wrapping_add(5265 as u64);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v196);
    let mut v198: u32 = v197 as u32;
    let mut v199: u32 = v198 & 255u32;
    let mut v200: u32 = v193 ^ 50u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 78u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203 << 16 as u64;
    let mut v205: u64 = v189
        .wrapping_add(4954 as u64);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v205);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207 & 255u32;
    let mut v209: u32 = v199 ^ 50u32;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v210 & 418u32;
    let mut v212: u32 = v209.wrapping_sub(v211);
    let mut v213: u32 = v212 << 8 as u64;
    let mut v214: u32 = v204.wrapping_add(3374776320u32);
    let mut v215: u32 = v214 ^ 3374776320u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 1608384512u32;
    let mut v218: u32 = v215.wrapping_add(804204645u32);
    let mut v219: u32 = v218.wrapping_sub(v217);
    let mut v220: u32 = v213.wrapping_add(3390886144u32);
    let mut v221: u32 = v220 ^ 3390886144u32;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 301799424u32;
    let mut v224: u32 = v221.wrapping_add(150899761u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u32 = v219 ^ 804204645u32;
    let mut v227: u32 = v225 ^ 150899761u32;
    let mut v228: u32 = v227 | v226;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 2031897736u32;
    let mut v231: u32 = v228.wrapping_add(2089690692u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u32 = v208 ^ 50u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 224u32;
    let mut v236: u32 = v233.wrapping_add(1760029040u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u32 = v232 ^ 2089690692u32;
    let mut v239: u32 = v237 ^ 1760029040u32;
    let mut v240: u32 = v238 | v239;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 14911668u32;
    let mut v243: u32 = v240.wrapping_sub(v242);
    let mut v244: u32 = v243 << 8 as u64;
    let mut v245: u32 = v244.wrapping_add(1908693504u32);
    let mut v246: u32 = v245 ^ 1908693504u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 3764028416u32;
    let mut v249: u32 = v246.wrapping_add(1882014283u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v252: u64 = prefix_read_sized::<8>(ctx, v251);
    let mut v253: u64 = v252
        .wrapping_add(1768 as u64);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u32 = v254 as u32;
    let mut v256: u32 = v255 & 255u32;
    let mut v257: u32 = v256 ^ 50u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 482u32;
    let mut v260: u32 = v257.wrapping_add(949732081u32);
    let mut v261: u32 = v260.wrapping_sub(v259);
    let mut v262: u32 = v250 ^ 1882014283u32;
    let mut v263: u32 = v261 ^ 949732081u32;
    let mut v264: u32 = v262 | v263;
    let mut v265: u64 = v264 as u64;
    let mut v266: u64 = v8
        .wrapping_add(18446744073709547528 as u64);
    prefix_write_sized::<8>(ctx, v266, v265);
    let mut v268: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v269: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v270: u64 = v269
        .wrapping_add(1381 as u64);
    let mut v271: u64 = prefix_read_sized::<1>(ctx, v270);
    let mut v272: u32 = v271 as u32;
    let mut v273: u32 = v272 & 255u32;
    let mut v274: u32 = v273 ^ 50u32;
    let mut v275: u32 = v274 << 1 as u64;
    let mut v276: u32 = v275 & 106u32;
    let mut v277: u32 = v274.wrapping_sub(v276);
    let mut v278: u32 = v277 << 16 as u64;
    let mut v279: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v280: u64 = prefix_read_sized::<8>(ctx, v279);
    let mut v281: u64 = v280
        .wrapping_add(3581 as u64);
    let mut v282: u64 = prefix_read_sized::<1>(ctx, v281);
    let mut v283: u64 = v282 & (255 as u64);
    let mut v284: u64 = v283 ^ (50 as u64);
    let mut v285: u64 = v283 << 1 as u64;
    let mut v286: u64 = v285 & (410 as u64);
    let mut v287: u64 = v284.wrapping_sub(v286);
    let mut v288: u32 = v287 as u32;
    let mut v289: u32 = v288.wrapping_add(430081229u32);
    let mut v290: u64 = v12
        .wrapping_add(4438 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u32 = v291 as u32;
    let mut v293: u32 = v292 & 255u32;
    let mut v294: u64 = v280
        .wrapping_add(1343 as u64);
    let mut v295: u64 = prefix_read_sized::<1>(ctx, v294);
    let mut v296: u64 = v295 & (255 as u64);
    let mut v297: u32 = v293 ^ 50u32;
    let mut v298: u32 = v297 << 1 as u64;
    let mut v299: u32 = v298 & 44u32;
    let mut v300: u32 = v297.wrapping_sub(v299);
    let mut v301: u32 = v300 << 8 as u64;
    let mut v302: u64 = v252
        .wrapping_add(3763 as u64);
    let mut v303: u64 = prefix_read_sized::<1>(ctx, v302);
    let mut v304: u64 = v303 & (255 as u64);
    let mut v305: u32 = v278.wrapping_add(2100625408u32);
    let mut v306: u32 = v305 ^ 2100625408u32;
    let mut v307: u32 = v306 << 1 as u64;
    let mut v308: u32 = v307 & 370278400u32;
    let mut v309: u32 = v306.wrapping_add(1258934979u32);
    let mut v310: u32 = v309.wrapping_sub(v308);
    let mut v311: u32 = v301.wrapping_add(259921408u32);
    let mut v312: u32 = v311 ^ 259921408u32;
    let mut v313: u32 = v312 << 1 as u64;
    let mut v314: u32 = v313 & 1803447808u32;
    let mut v315: u32 = v312.wrapping_add(1975465744u32);
    let mut v316: u32 = v315.wrapping_sub(v314);
    let mut v317: u32 = v310 ^ 1258934979u32;
    let mut v318: u32 = v316 ^ 1975465744u32;
    let mut v319: u32 = v318 | v317;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 875571262u32;
    let mut v322: u32 = v319.wrapping_add(437785631u32);
    let mut v323: u32 = v322.wrapping_sub(v321);
    let mut v324: u64 = v304 ^ (50 as u64);
    let mut v325: u64 = v324 << 1 as u64;
    let mut v326: u64 = v325 & (336 as u64);
    let mut v327: u64 = v324.wrapping_sub(v326);
    let mut v328: u32 = v327 as u32;
    let mut v329: u32 = v328.wrapping_add(252557224u32);
    let mut v330: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v331: u64 = prefix_read_sized::<8>(ctx, v330);
    let mut v332: u64 = v331
        .wrapping_add(3634 as u64);
    let mut v333: u64 = prefix_read_sized::<1>(ctx, v332);
    let mut v334: u32 = v333 as u32;
    let mut v335: u32 = v334 & 255u32;
    let mut v336: u32 = v323 ^ 437785631u32;
    let mut v337: u32 = v329 ^ 252557224u32;
    let mut v338: u32 = v336 | v337;
    let mut v339: u32 = v338 << 1 as u64;
    let mut v340: u32 = v339 & 10018220u32;
    let mut v341: u32 = v338.wrapping_sub(v340);
    let mut v342: u32 = v341 << 8 as u64;
    let mut v343: u64 = v189
        .wrapping_add(4089 as u64);
    let mut v344: u64 = prefix_read_sized::<1>(ctx, v343);
    let mut v345: u32 = v344 as u32;
    let mut v346: u32 = v345 & 255u32;
    let mut v347: u32 = v342.wrapping_add(1282332160u32);
    let mut v348: u32 = v347 ^ 1282332160u32;
    let mut v349: u32 = v348 & 513144320u32;
    let mut v350: u32 = v347 & 1114112u32;
    let mut v351: u32 = v349 ^ v350;
    let mut v352: u32 = v348.wrapping_add(512030322u32);
    let mut v353: u32 = v351 << 1 as u64;
    let mut v354: u32 = v352.wrapping_sub(v353);
    let mut v355: u32 = v354 ^ 512030322u32;
    let mut v356: u32 = v289 ^ 430081229u32;
    let mut v357: u32 = v355 | v356;
    let mut v358: u64 = v357 as u64;
    let mut v359: u64 = v8
        .wrapping_add(18446744073709547552 as u64);
    prefix_write_sized::<8>(ctx, v359, v358);
    let mut v361: u32 = v335 ^ 50u32;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 312u32;
    let mut v364: u32 = v361.wrapping_sub(v363);
    let mut v365: u32 = v364 << 16 as u64;
    let mut v366: u32 = v346 ^ 50u32;
    let mut v367: u32 = v366 << 1 as u64;
    let mut v368: u32 = v367 & 202u32;
    let mut v369: u32 = v366.wrapping_sub(v368);
    let mut v370: u32 = v369 << 8 as u64;
    let mut v371: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v372: u64 = prefix_read_sized::<8>(ctx, v371);
    let mut v373: u64 = v372
        .wrapping_add(2367 as u64);
    let mut v374: u64 = prefix_read_sized::<1>(ctx, v373);
    let mut v375: u32 = v374 as u32;
    let mut v376: u32 = v375 & 255u32;
    let mut v377: u32 = v365.wrapping_add(3533438976u32);
    let mut v378: u32 = v377 ^ 3533438976u32;
    let mut v379: u32 = v378 << 1 as u64;
    let mut v380: u32 = v379 & 1250820096u32;
    let mut v381: u32 = v378.wrapping_add(1699193934u32);
    let mut v382: u32 = v381.wrapping_sub(v380);
    let mut v383: u32 = v370.wrapping_add(3546899712u32);
    let mut v384: u32 = v383 ^ 3546899712u32;
    let mut v385: u32 = v384 << 1 as u64;
    let mut v386: u32 = v385 & 1513172992u32;
    let mut v387: u32 = v384.wrapping_add(1830328394u32);
    let mut v388: u32 = v387.wrapping_sub(v386);
    let mut v389: u32 = v382 ^ 1699193934u32;
    let mut v390: u32 = v388 ^ 1830328394u32;
    let mut v391: u32 = v390 | v389;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 1011649870u32;
    let mut v394: u32 = v391.wrapping_add(1579566759u32);
    let mut v395: u32 = v394.wrapping_sub(v393);
    let mut v396: u32 = v376 ^ 50u32;
    let mut v397: u32 = v396 << 1 as u64;
    let mut v398: u32 = v397 & 14u32;
    let mut v399: u32 = v396.wrapping_add(215957511u32);
    let mut v400: u32 = v399.wrapping_sub(v398);
    let mut v401: u32 = v395 ^ 1579566759u32;
    let mut v402: u32 = v400 ^ 215957511u32;
    let mut v403: u32 = v401 | v402;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 13830272u32;
    let mut v406: u32 = v403.wrapping_sub(v405);
    let mut v407: u32 = v406 << 8 as u64;
    let mut v408: u32 = v407.wrapping_add(3917758464u32);
    let mut v409: u32 = v408 ^ 3917758464u32;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 2014396416u32;
    let mut v412: u32 = v409.wrapping_add(1007198352u32);
    let mut v413: u32 = v412.wrapping_sub(v411);
    let mut v414: u64 = v296 ^ (50 as u64);
    let mut v415: u64 = v414 << 1 as u64;
    let mut v416: u64 = v415 & (74 as u64);
    let mut v417: u64 = v414.wrapping_sub(v416);
    let mut v418: u32 = v417 as u32;
    let mut v419: u32 = v418.wrapping_add(1594350629u32);
    let mut v420: u32 = v413 ^ 1007198352u32;
    let mut v421: u32 = v419 ^ 1594350629u32;
    let mut v422: u32 = v420 | v421;
    let mut v423: u64 = v422 as u64;
    let mut v424: u64 = v252
        .wrapping_add(4347 as u64);
    let mut v425: u64 = prefix_read_sized::<1>(ctx, v424);
    let mut v426: u32 = v425 as u32;
    let mut v427: u32 = v426 & 255u32;
    let mut v428: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v429: u64 = prefix_read_sized::<8>(ctx, v428);
    let mut v430: u64 = v429
        .wrapping_add(2663 as u64);
    let mut v431: u64 = prefix_read_sized::<1>(ctx, v430);
    let mut v432: u32 = v431 as u32;
    let mut v433: u32 = v432 & 255u32;
    let mut v434: u32 = v433 ^ 50u32;
    let mut v435: u32 = v434 << 1 as u64;
    let mut v436: u32 = v435 & 98u32;
    let mut v437: u32 = v434.wrapping_sub(v436);
    let mut v438: u32 = v437 << 16 as u64;
    let mut v439: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v440: u64 = prefix_read_sized::<8>(ctx, v439);
    let mut v441: u64 = v440
        .wrapping_add(4203 as u64);
    let mut v442: u64 = prefix_read_sized::<1>(ctx, v441);
    let mut v443: u32 = v442 as u32;
    let mut v444: u32 = v443 & 255u32;
    let mut v445: u32 = v444 ^ 50u32;
    let mut v446: u32 = v444 << 1 as u64;
    let mut v447: u32 = v446 & 16u32;
    let mut v448: u32 = v445.wrapping_sub(v447);
    let mut v449: u32 = v448 << 8 as u64;
    let mut v450: u32 = v438.wrapping_add(2318467072u32);
    let mut v451: u32 = v450 ^ 2318467072u32;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 180748288u32;
    let mut v454: u32 = v451.wrapping_add(1164139682u32);
    let mut v455: u32 = v454.wrapping_sub(v453);
    let mut v456: u32 = v449.wrapping_add(232720384u32);
    let mut v457: u32 = v456 ^ 232720384u32;
    let mut v458: u32 = v457 << 1 as u64;
    let mut v459: u32 = v458 & 71181312u32;
    let mut v460: u32 = v457.wrapping_add(35590780u32);
    let mut v461: u32 = v460.wrapping_sub(v459);
    let mut v462: u32 = v455 ^ 1164139682u32;
    let mut v463: u32 = v461 ^ 35590780u32;
    let mut v464: u32 = v463 | v462;
    let mut v465: u32 = v464 << 1 as u64;
    let mut v466: u32 = v465 & 670026918u32;
    let mut v467: u32 = v464.wrapping_add(1408755283u32);
    let mut v468: u32 = v467.wrapping_sub(v466);
    let mut v469: u64 = v189
        .wrapping_add(3467 as u64);
    let mut v470: u64 = prefix_read_sized::<1>(ctx, v469);
    let mut v471: u32 = v470 as u32;
    let mut v472: u32 = v471 & 255u32;
    let mut v473: u32 = v472 ^ 50u32;
    let mut v474: u32 = v472 << 1 as u64;
    let mut v475: u32 = v474 & 10u32;
    let mut v476: u32 = v473.wrapping_add(1103150597u32);
    let mut v477: u32 = v476.wrapping_sub(v475);
    let mut v478: u32 = v468 ^ 1408755283u32;
    let mut v479: u32 = v477 ^ 1103150597u32;
    let mut v480: u32 = v478 | v479;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 5041134u32;
    let mut v483: u32 = v480.wrapping_sub(v482);
    let mut v484: u32 = v483 << 8 as u64;
    let mut v485: u64 = v252
        .wrapping_add(4605 as u64);
    let mut v486: u64 = prefix_read_sized::<1>(ctx, v485);
    let mut v487: u32 = v486 as u32;
    let mut v488: u32 = v487 & 255u32;
    let mut v489: u32 = v484.wrapping_add(2792748800u32);
    let mut v490: u32 = v489 ^ 2792748800u32;
    let mut v491: u32 = v490 << 1 as u64;
    let mut v492: u32 = v491 & 3092660224u32;
    let mut v493: u32 = v490.wrapping_add(1546330228u32);
    let mut v494: u32 = v493.wrapping_sub(v492);
    let mut v495: u32 = v488 ^ 50u32;
    let mut v496: u32 = v495 << 1 as u64;
    let mut v497: u32 = v496 & 142u32;
    let mut v498: u32 = v495.wrapping_sub(v497);
    let mut v499: u32 = v427 ^ 50u32;
    let mut v500: u32 = v499 << 1 as u64;
    let mut v501: u32 = v500 & 188u32;
    let mut v502: u32 = v499.wrapping_add(154718302u32);
    let mut v503: u32 = v502.wrapping_sub(v501);
    let mut v504: u64 = v8
        .wrapping_add(18446744073709546816 as u64);
    prefix_write_sized::<8>(ctx, v504, v187);
    let mut v506: u32 = v186 << 1 as u64;
    let mut v507: u64 = v506 as u64;
    let mut v508: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<4>(ctx, v508, v507);
    let mut v510: u32 = v498 << 16 as u64;
    let mut v511: u32 = v494 ^ 1546330228u32;
    let mut v512: u32 = v503 ^ 154718302u32;
    let mut v513: u32 = v511 | v512;
    let mut v514: u64 = v513 as u64;
    let mut v515: u32 = v510.wrapping_add(2152136704u32);
    let mut v516: u32 = v515 ^ 2152136704u32;
    let mut v517: u64 = v516 as u64;
    let mut v518: u32 = v516 << 1 as u64;
    let mut v519: u32 = v518 & 2474639360u32;
    let mut v520: u32 = v516.wrapping_add(1237358573u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u64 = v189
        .wrapping_add(2390 as u64);
    let mut v523: u64 = prefix_read_sized::<1>(ctx, v522);
    let mut v524: u32 = v523 as u32;
    let mut v525: u32 = v524 & 255u32;
    let mut v526: u32 = v458 & 1305442816u32;
    let mut v527: u32 = v457.wrapping_add(1726463244u32);
    let mut v528: u32 = v527.wrapping_sub(v526);
    let mut v529: u64 = v252
        .wrapping_add(5485 as u64);
    let mut v530: u64 = prefix_read_sized::<1>(ctx, v529);
    let mut v531: u64 = v530 & (255 as u64);
    let mut v532: u32 = v521 ^ 1237358573u32;
    let mut v533: u32 = v528 ^ 1726463244u32;
    let mut v534: u32 = v532 | v533;
    let mut v535: u32 = v534 << 1 as u64;
    let mut v536: u32 = v535 & 3432893660u32;
    let mut v537: u32 = v534.wrapping_add(1716446830u32);
    let mut v538: u32 = v537.wrapping_sub(v536);
    let mut v539: u64 = v531 ^ (50 as u64);
    let mut v540: u64 = v531 << 1 as u64;
    let mut v541: u64 = v540 & (266 as u64);
    let mut v542: u64 = v539.wrapping_sub(v541);
    let mut v543: u32 = v542 as u32;
    let mut v544: u32 = v543.wrapping_add(413960837u32);
    let mut v545: u32 = v525 ^ 50u32;
    let mut v546: u32 = v545 << 1 as u64;
    let mut v547: u32 = v546 & 118u32;
    let mut v548: u32 = v545.wrapping_add(340391483u32);
    let mut v549: u32 = v548.wrapping_sub(v547);
    let mut v550: u32 = v538 ^ 1716446830u32;
    let mut v551: u32 = v549 ^ 340391483u32;
    let mut v552: u32 = v550 | v551;
    let mut v553: u32 = v552 << 1 as u64;
    let mut v554: u32 = v553 & 7241604u32;
    let mut v555: u32 = v552.wrapping_sub(v554);
    let mut v556: u32 = v555 << 8 as u64;
    prefix_write_sized::<8>(ctx, v95, v189);
    let mut v558: u64 = v189
        .wrapping_add(4787 as u64);
    let mut v559: u64 = prefix_read_sized::<1>(ctx, v558);
    let mut v560: u32 = v559 as u32;
    let mut v561: u32 = v560 & 255u32;
    let mut v562: u32 = v556.wrapping_add(926925312u32);
    let mut v563: u32 = v562 ^ 926925312u32;
    let mut v564: u32 = v563 << 1 as u64;
    let mut v565: u32 = v564 & 1583072256u32;
    let mut v566: u32 = v563.wrapping_add(791536141u32);
    let mut v567: u32 = v566.wrapping_sub(v565);
    let mut v568: u32 = v561 ^ 50u32;
    let mut v569: u32 = v561 << 1 as u64;
    let mut v570: u32 = v569 & 274u32;
    let mut v571: u32 = v568.wrapping_sub(v570);
    let mut v572: u64 = prefix_read_sized::<8>(ctx, v279);
    let mut v573: u64 = v572
        .wrapping_add(3892 as u64);
    let mut v574: u64 = prefix_read_sized::<1>(ctx, v573);
    let mut v575: u32 = v574 as u32;
    let mut v576: u32 = v575 & 255u32;
    let mut v577: u32 = v571 << 16 as u64;
    let mut v578: u32 = v567 ^ 791536141u32;
    let mut v579: u32 = v544 ^ 413960837u32;
    let mut v580: u32 = v578 | v579;
    let mut v581: u64 = v580 as u64;
    let mut v582: u32 = v576 ^ 50u32;
    let mut v583: u32 = v582 << 1 as u64;
    let mut v584: u32 = v583 & 166u32;
    let mut v585: u32 = v582.wrapping_sub(v584);
    let mut v586: u32 = v585 << 8 as u64;
    let mut v587: u32 = v577.wrapping_add(260636672u32);
    let mut v588: u32 = v587 ^ 260636672u32;
    let mut v589: u32 = v588 << 1 as u64;
    let mut v590: u32 = v589 & 1747058688u32;
    let mut v591: u32 = v588.wrapping_add(1947322887u32);
    let mut v592: u32 = v591.wrapping_sub(v590);
    let mut v593: u32 = v586.wrapping_add(3398849280u32);
    let mut v594: u32 = v593 ^ 3398849280u32;
    let mut v595: u32 = v594 << 1 as u64;
    let mut v596: u32 = v595 & 2039857152u32;
    let mut v597: u32 = v594.wrapping_add(2093670545u32);
    let mut v598: u32 = v597.wrapping_sub(v596);
    let mut v599: u32 = v592 ^ 1947322887u32;
    let mut v600: u32 = v598 ^ 2093670545u32;
    let mut v601: u32 = v600 | v599;
    let mut v602: u32 = v601 << 1 as u64;
    let mut v603: u32 = v602 & 823287908u32;
    let mut v604: u32 = v601.wrapping_add(411643954u32);
    let mut v605: u32 = v604.wrapping_sub(v603);
    let mut v606: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v607: u64 = v606
        .wrapping_add(5136 as u64);
    let mut v608: u64 = prefix_read_sized::<1>(ctx, v607);
    let mut v609: u32 = v608 as u32;
    let mut v610: u32 = v609 & 255u32;
    let mut v611: u64 = prefix_read_sized::<8>(ctx, v266);
    let mut v612: u32 = v610 ^ 50u32;
    let mut v613: u32 = v612 << 1 as u64;
    let mut v614: u32 = v613 & 218u32;
    let mut v615: u32 = v612.wrapping_add(551317357u32);
    let mut v616: u32 = v615.wrapping_sub(v614);
    let mut v617: u64 = v440
        .wrapping_add(3983 as u64);
    let mut v618: u64 = prefix_read_sized::<1>(ctx, v617);
    let mut v619: u64 = v618 & (255 as u64);
    let mut v620: u64 = prefix_read_sized::<8>(ctx, v359);
    let mut v621: u32 = v605 ^ 411643954u32;
    let mut v622: u32 = v616 ^ 551317357u32;
    let mut v623: u32 = v621 | v622;
    let mut v624: u32 = v623 << 1 as u64;
    let mut v625: u32 = v624 & 10549064u32;
    let mut v626: u32 = v623.wrapping_sub(v625);
    let mut v627: u32 = v626 << 8 as u64;
    let mut v628: u32 = v627.wrapping_add(1350280192u32);
    let mut v629: u32 = v628 ^ 1350280192u32;
    let mut v630: u32 = v629 << 1 as u64;
    let mut v631: u32 = v630 & 2910034944u32;
    let mut v632: u32 = v629.wrapping_add(1455017530u32);
    let mut v633: u32 = v632.wrapping_sub(v631);
    let mut v634: u64 = v619 ^ (50 as u64);
    let mut v635: u64 = v634 << 1 as u64;
    let mut v636: u64 = v635 & (460 as u64);
    let mut v637: u64 = v634.wrapping_sub(v636);
    let mut v638: u32 = v637 as u32;
    let mut v639: u32 = v638.wrapping_add(8484838u32);
    let mut v640: u64 = v611 << 1 as u64;
    let mut v641: u64 = v640 & (4294967294 as u64);
    let mut v642: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<4>(ctx, v642, v641);
    let mut v644: u32 = v633 ^ 1455017530u32;
    let mut v645: u32 = v639 ^ 8484838u32;
    let mut v646: u32 = v644 | v645;
    let mut v647: u64 = v646 as u64;
    let mut v648: u64 = v20 << 32 as u64;
    let mut v649: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v650: u64 = (v648 as i64 >> 30 as u64)
        as u64;
    let mut v651: u64 = v650.wrapping_add(v649);
    let mut v652: u64 = prefix_read_sized::<4>(ctx, v651);
    let mut v653: u64 = v652 << 32 as u64;
    let mut v654: u64 = (v653 as i64 >> 32 as u64)
        as u64;
    let mut v655: u64 = p1
        .wrapping_add(2939723 as u64);
    let mut v656: u64 = v654.wrapping_add(v655);
    let mut v657: u8 = ((v656 < v655) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v658: u64 = (18446744073706611892 as u64)
        .wrapping_sub(p1);
    let mut v659: u64 = v658 ^ v654;
    let mut v660: u64 = v656 ^ v655;
    let mut v661: u64 = v660 & v659;
    let mut v662: u8 = ((v656 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v663: u8 = v656 as u8;
    let mut v664: u8 = (v663 as u64 >> 4 as u64)
        as u8;
    let mut v665: u8 = v664 ^ v663;
    let mut v666: u8 = (v665 as u64 >> 2 as u64)
        as u8;
    let mut v667: u8 = v666 ^ v665;
    let mut v668: u8 = (v667 as u64 >> 1 as u64)
        as u8;
    let mut v669: u8 = v668 ^ v667;
    let mut v670: u64 = v620 << 1 as u64;
    let mut v671: u64 = v670 & (4294967294 as u64);
    let mut v672: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<4>(ctx, v672, v671);
    let mut v674: u32 = v422 << 1 as u64;
    let mut v675: u64 = v674 as u64;
    let mut v676: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<4>(ctx, v676, v675);
    let mut v678: u32 = v513 << 1 as u64;
    let mut v679: u64 = v678 as u64;
    let mut v680: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<4>(ctx, v680, v679);
    let mut v682: u32 = v580 << 1 as u64;
    let mut v683: u64 = v682 as u64;
    let mut v684: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<4>(ctx, v684, v683);
    let mut v686: u32 = v646 << 1 as u64;
    let mut v687: u64 = v686 as u64;
    let mut v688: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<4>(ctx, v688, v687);
    let mut v690: u64 = p1
        .wrapping_add(2942032 as u64);
    let mut v691: u64 = v656.wrapping_sub(p1);
    *p0 = 1813048383 as u64;
    *v0 = v517;
    *v2 = v78;
    *v3 = v649;
    *v5 = v656;
    *v6 = v539;
    *v7 = v8;
    *v9 = v10;
    *v11 = v690;
    *v13 = v649;
    *v14 = v647;
    *v16 = v611;
    *v17 = v581;
    *v19 = v423;
    *v21 = v620;
    *v22 = v514;
    let mut v708: u8 = v669 << 2 as u64;
    let mut v709: u8 = v708 & 4u8;
    let mut v710: u8 = v657;
    let mut v711: u8 = v709 | v710;
    let mut v712: u8 = v711 ^ 4u8;
    let mut v713: u64 = v712 as u64;
    let mut v714: u64 = (if v662 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v715: u64 = v656 >> 56 as u64;
    let mut v716: u64 = v715 & (128 as u64);
    let mut v717: u64 = v661 >> 52 as u64;
    let mut v718: u64 = v717 & (2048 as u64);
    let mut v719: u64 = v716 | v714;
    let mut v720: u64 = v719 | v718;
    let mut v721: u64 = v720 | v713;
    *v24 = v721;
    *v25 = 2245 as u64;
    return v691;
}
pub(crate) unsafe fn temari_spc_key_setup_2ce450(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(1440017681u32);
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
    let mut v39: u32 = v24.wrapping_add(1449915779u32);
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
    let mut v51: u8 = ((v50 == (1813048638 as u64))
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: u32 = (if v51 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = v51 as u64;
    let mut v63: u32 = v2 as u32;
    let mut v64: u64 = v2.wrapping_add(v62);
    let mut v65: u32 = v63.wrapping_sub(v60);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v64 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v10);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v8);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v8 ^ v72;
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
    *v59 = v34;
    *v1 = v66;
    *v58 = v73;
    *v57 = v61;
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
    *v55 = v116;
    *v54 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2ce4c8(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v3.wrapping_add(1 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v11
        .wrapping_add(18446744073709546816 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        .wrapping_add(857540678 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v39);
    let mut v41: u64 = v21
        .wrapping_add(1591352653 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v11
        .wrapping_add(18446744073709547528 as u64);
    prefix_write_sized::<8>(ctx, v43, v42);
    let mut v45: u64 = v27
        .wrapping_add(1326582717 as u64);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v11
        .wrapping_add(18446744073709547552 as u64);
    prefix_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = v25
        .wrapping_add(1094894768 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v11
        .wrapping_add(18446744073709546824 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v29
        .wrapping_add(1316466187 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u64 = v11
        .wrapping_add(18446744073709550312 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u64 = v23
        .wrapping_add(590143497 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v11
        .wrapping_add(18446744073709540656 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v19
        .wrapping_add(1745265051 as u64);
    let mut v62: u64 = v61 & (4294967295 as u64);
    let mut v63: u64 = v11
        .wrapping_add(18446744073709540664 as u64);
    prefix_write_sized::<8>(ctx, v63, v62);
    let mut v65: u64 = v11
        .wrapping_add(18446744073709551256 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 & (1715081356 as u64);
    prefix_write_sized::<4>(ctx, v65, v67);
    let mut v69: u64 = v11
        .wrapping_add(18446744073709551248 as u64);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 & (3182705306 as u64);
    prefix_write_sized::<4>(ctx, v69, v71);
    let mut v73: u64 = v11
        .wrapping_add(18446744073709551200 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 & (2653165434 as u64);
    prefix_write_sized::<4>(ctx, v73, v75);
    let mut v77: u64 = v11
        .wrapping_add(18446744073709551224 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v78 & (2189789536 as u64);
    prefix_write_sized::<4>(ctx, v77, v79);
    let mut v81: u64 = v11
        .wrapping_add(18446744073709551192 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 & (2632932374 as u64);
    prefix_write_sized::<4>(ctx, v81, v83);
    let mut v85: u64 = v11
        .wrapping_add(18446744073709551072 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 & (1180286994 as u64);
    prefix_write_sized::<4>(ctx, v85, v87);
    let mut v89: u64 = v11
        .wrapping_add(18446744073709551272 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v90 & (3490530102 as u64);
    prefix_write_sized::<4>(ctx, v89, v91);
    let mut v93: u64 = v3 << 32 as u64;
    let mut v94: u64 = (v93 as i64 >> 30 as u64)
        as u64;
    let mut v95: u64 = v17.wrapping_add(v94);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v96 << 32 as u64;
    let mut v98: u64 = (v97 as i64 >> 32 as u64)
        as u64;
    let mut v99: u64 = p1
        .wrapping_add(2942152 as u64);
    let mut v100: u64 = v98.wrapping_add(v99);
    let mut v101: u8 = ((v100 < v99) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v102: u64 = (18446744073706609463 as u64)
        .wrapping_sub(p1);
    let mut v103: u64 = v102 ^ v98;
    let mut v104: u64 = v100 ^ v99;
    let mut v105: u64 = v104 & v103;
    let mut v106: u8 = ((v100 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v107: u8 = v100 as u8;
    let mut v108: u8 = (v107 as u64 >> 4 as u64)
        as u8;
    let mut v109: u8 = v108 ^ v107;
    let mut v110: u8 = (v109 as u64 >> 2 as u64)
        as u8;
    let mut v111: u8 = v110 ^ v109;
    let mut v112: u8 = (v111 as u64 >> 1 as u64)
        as u8;
    let mut v113: u8 = v112 ^ v111;
    let mut v114: u64 = v100.wrapping_sub(p1);
    *p0 = v98;
    *v0 = v1;
    *v2 = v100;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v62;
    *v20 = v42;
    *v22 = v58;
    *v24 = v50;
    *v26 = v46;
    *v28 = 1852312873 as u64;
    let mut v131: u8 = v113 << 2 as u64;
    let mut v132: u8 = v131 & 4u8;
    let mut v133: u8 = v101;
    let mut v134: u8 = v132 | v133;
    let mut v135: u8 = v134 ^ 4u8;
    let mut v136: u64 = v135 as u64;
    let mut v137: u64 = (if v106 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v138: u64 = v100 >> 56 as u64;
    let mut v139: u64 = v138 & (128 as u64);
    let mut v140: u64 = v105 >> 52 as u64;
    let mut v141: u64 = v140 & (2048 as u64);
    let mut v142: u64 = v139 | v137;
    let mut v143: u64 = v142 | v141;
    let mut v144: u64 = v143 | v136;
    *v30 = v144;
    *v31 = 2245 as u64;
    return v114;
}
pub(crate) unsafe fn temari_spc_key_setup_2ce5a0(ctx: *mut super::prefix_context, 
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
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: u32 = v5 as u32;
    let mut v7: u32 = v6.wrapping_mul(5621u32);
    let mut v8: u32 = v7.wrapping_add(3471227527u32);
    let mut v9: u64 = v8 as u64;
    let mut v10: u64 = v9
        .wrapping_mul(2859588109 as u64);
    let mut v11: u64 = v10 >> 44 as u64;
    let mut v12: u32 = v11 as u32;
    let mut v13: u32 = v12.wrapping_mul(4294961144u32);
    let mut v14: u32 = v13.wrapping_add(v8);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u64 = v17.wrapping_add(v15);
    let mut v19: u64 = prefix_read_sized::<1>(ctx, v18);
    let mut v20: u64 = v19 & (255 as u64);
    let mut v21: u64 = v20 ^ (2139094967 as u64);
    let mut v22: u64 = v19 << 1 as u64;
    let mut v23: u64 = v22 & (266 as u64);
    let mut v24: u64 = v23.wrapping_add(v21);
    let mut v25: u32 = v24 as u32;
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v26.wrapping_add(201331717u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v34 << 2 as u64;
    let mut v40: u64 = v39.wrapping_add(v36);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42 & 255u32;
    let mut v44: u32 = (v42 as u64 >> 8 as u64)
        as u32;
    let mut v45: u32 = v44 & 255u32;
    let mut v46: u32 = v43 ^ 134u32;
    let mut v47: u32 = v46 << 1 as u64;
    let mut v48: u32 = v47 & 284u32;
    let mut v49: u32 = v46.wrapping_add(888612238u32);
    let mut v50: u32 = v49.wrapping_sub(v48);
    let mut v51: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52
        .wrapping_add(5136 as u64);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u64 = v54 & (255 as u64);
    let mut v56: u64 = v1
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59.wrapping_add(61 as u64);
    let mut v61: u64 = prefix_read_sized::<1>(ctx, v60);
    let mut v62: u64 = v61 & (255 as u64);
    let mut v63: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v63, v62);
    let mut v65: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v66
        .wrapping_add(592 as u64);
    let mut v68: u64 = prefix_read_sized::<1>(ctx, v67);
    let mut v69: u64 = v68 & (255 as u64);
    let mut v70: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<8>(ctx, v70, v69);
    let mut v72: u32 = v50 ^ 401736094u32;
    let mut v73: u32 = (v42 as u64 >> 16 as u64)
        as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v74 ^ 214u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v72 << 1 as u64;
    let mut v78: u32 = v76 & 338u32;
    let mut v79: u32 = v75.wrapping_add(1512634281u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v77 & 1073874494u32;
    let mut v82: u32 = v80 ^ 162395784u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v83 & 117573970u32;
    let mut v85: u32 = v82.wrapping_add(127116457u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v72.wrapping_add(613532447u32);
    let mut v88: u32 = v87.wrapping_sub(v81);
    let mut v89: u32 = (v42 as u64 >> 24 as u64)
        as u32;
    let mut v90: u32 = v89 ^ 77u32;
    let mut v91: u32 = v90.wrapping_mul(5621u32);
    let mut v92: u32 = v91 ^ 3999267547u32;
    let mut v93: u32 = v90.wrapping_mul(11242u32);
    let mut v94: u32 = v88 ^ 127199165u32;
    let mut v95: u32 = v93 & 4191670u32;
    let mut v96: u32 = v92.wrapping_add(327728207u32);
    let mut v97: u32 = v96.wrapping_add(v95);
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = v98
        .wrapping_mul(2859588109 as u64);
    let mut v100: u32 = v94.wrapping_mul(5621u32);
    let mut v101: u64 = v99 >> 44 as u64;
    let mut v102: u32 = v101 as u32;
    let mut v103: u32 = v102.wrapping_mul(4294961144u32);
    let mut v104: u32 = v45 ^ 203u32;
    let mut v105: u32 = v103.wrapping_add(v97);
    let mut v106: u64 = v105 as u64;
    let mut v107: u32 = v104 << 1 as u64;
    let mut v108: u32 = v107 & 276u32;
    let mut v109: u32 = v94.wrapping_mul(11242u32);
    let mut v110: u32 = v104.wrapping_add(1059789962u32);
    let mut v111: u32 = v110.wrapping_sub(v108);
    let mut v112: u32 = v111 ^ 235617674u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v100 ^ 1037959001u32;
    let mut v115: u32 = v113 & 574622330u32;
    let mut v116: u32 = v112.wrapping_add(526835005u32);
    let mut v117: u32 = v116.wrapping_sub(v115);
    let mut v118: u32 = v109 & 2075918002u32;
    let mut v119: u32 = v117 ^ 776404009u32;
    let mut v120: u32 = v119.wrapping_mul(5621u32);
    let mut v121: u32 = v120 ^ 4293785199u32;
    let mut v122: u32 = v114.wrapping_add(3289036753u32);
    let mut v123: u32 = v122.wrapping_add(v118);
    let mut v124: u32 = v119.wrapping_mul(11242u32);
    let mut v125: u32 = v124 & 2145119454u32;
    let mut v126: u32 = v86 ^ 1410770353u32;
    let mut v127: u32 = v121.wrapping_add(33210555u32);
    let mut v128: u32 = v127.wrapping_add(v125);
    let mut v129: u32 = v126.wrapping_mul(5621u32);
    let mut v130: u32 = v129 ^ 1609952750u32;
    let mut v131: u32 = v126.wrapping_mul(11242u32);
    let mut v132: u64 = v123 as u64;
    let mut v133: u64 = v132
        .wrapping_mul(2859588109 as u64);
    let mut v134: u32 = v131 & 1072421852u32;
    let mut v135: u32 = v134.wrapping_add(2717043004u32);
    let mut v136: u32 = v135.wrapping_add(v130);
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = v137
        .wrapping_mul(2859588109 as u64);
    let mut v139: u64 = v133 >> 44 as u64;
    let mut v140: u64 = v138 >> 44 as u64;
    let mut v141: u32 = v140 as u32;
    let mut v142: u32 = v141.wrapping_mul(4294961144u32);
    let mut v143: u32 = v142.wrapping_add(v136);
    let mut v144: u64 = v143 as u64;
    let mut v145: u32 = v139 as u32;
    let mut v146: u32 = v145.wrapping_mul(4294961144u32);
    let mut v147: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v148
        .wrapping_add(4476 as u64);
    let mut v150: u64 = prefix_read_sized::<1>(ctx, v149);
    let mut v151: u64 = v150 & (255 as u64);
    let mut v152: u64 = v1
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, v152, v151);
    let mut v154: u64 = v17.wrapping_add(v106);
    let mut v155: u64 = prefix_read_sized::<1>(ctx, v154);
    let mut v156: u32 = v155 as u32;
    let mut v157: u32 = v156 & 255u32;
    let mut v158: u32 = v157 ^ 50u32;
    let mut v159: u32 = v146.wrapping_add(v123);
    let mut v160: u64 = v159 as u64;
    let mut v161: u32 = v158 << 1 as u64;
    let mut v162: u32 = v161 & 306u32;
    let mut v163: u32 = v158.wrapping_sub(v162);
    let mut v164: u64 = v128 as u64;
    let mut v165: u64 = v164
        .wrapping_mul(2859588109 as u64);
    let mut v166: u64 = v165 >> 44 as u64;
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = v167.wrapping_mul(4294961144u32);
    let mut v169: u64 = v17.wrapping_add(v144);
    let mut v170: u64 = prefix_read_sized::<1>(ctx, v169);
    let mut v171: u32 = v170 as u32;
    let mut v172: u32 = v171 & 255u32;
    let mut v173: u32 = v168.wrapping_add(v128);
    let mut v174: u64 = v173 as u64;
    let mut v175: u32 = v172 ^ 50u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 388u32;
    let mut v178: u32 = v163 << 16 as u64;
    let mut v179: u32 = v175.wrapping_sub(v177);
    let mut v180: u32 = v179 << 8 as u64;
    let mut v181: u32 = v178.wrapping_add(2476277760u32);
    let mut v182: u32 = v181 ^ 2476277760u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 1789394944u32;
    let mut v185: u32 = v182.wrapping_add(894735724u32);
    let mut v186: u32 = v185.wrapping_sub(v184);
    let mut v187: u32 = v180.wrapping_add(3983983104u32);
    let mut v188: u32 = v187 ^ 3983983104u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 1754216448u32;
    let mut v191: u32 = v188.wrapping_add(877108423u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u32 = v6.wrapping_mul(6419u32);
    let mut v194: u32 = v186 ^ 894735724u32;
    let mut v195: u32 = v192 ^ 877108423u32;
    let mut v196: u32 = v195 | v194;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 1373437380u32;
    let mut v199: u64 = v17.wrapping_add(v174);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v199);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201 & 255u32;
    let mut v203: u32 = v202 ^ 50u32;
    let mut v204: u32 = v196.wrapping_add(1760460514u32);
    let mut v205: u32 = v204.wrapping_sub(v198);
    let mut v206: u32 = v203 << 1 as u64;
    let mut v207: u32 = v206 & 366u32;
    let mut v208: u32 = v193.wrapping_add(2804326835u32);
    let mut v209: u32 = v203.wrapping_add(952919735u32);
    let mut v210: u32 = v209.wrapping_sub(v207);
    let mut v211: u64 = v208 as u64;
    let mut v212: u64 = v211
        .wrapping_mul(125400505 as u64);
    let mut v213: u64 = v212 >> 40 as u64;
    let mut v214: u32 = v213 as u32;
    let mut v215: u32 = v214.wrapping_mul(4294958528u32);
    let mut v216: u32 = v205 ^ 1760460514u32;
    let mut v217: u32 = v210 ^ 952919735u32;
    let mut v218: u32 = v216 | v217;
    let mut v219: u64 = v17.wrapping_add(v160);
    let mut v220: u64 = prefix_read_sized::<1>(ctx, v219);
    let mut v221: u32 = v220 as u32;
    let mut v222: u32 = v221 & 255u32;
    let mut v223: u32 = v218 << 1 as u64;
    let mut v224: u32 = v223 & 1011568u32;
    let mut v225: u32 = v218.wrapping_sub(v224);
    let mut v226: u32 = v215.wrapping_add(v208);
    let mut v227: u64 = v226 as u64;
    let mut v228: u32 = v225 << 8 as u64;
    let mut v229: u32 = v228.wrapping_add(2276964352u32);
    let mut v230: u32 = v229 ^ 2276964352u32;
    let mut v231: u32 = v230 << 1 as u64;
    let mut v232: u32 = v231 & 4235022848u32;
    let mut v233: u32 = v222 ^ 50u32;
    let mut v234: u32 = v230.wrapping_add(2117511486u32);
    let mut v235: u32 = v234.wrapping_sub(v232);
    let mut v236: u32 = v233 << 1 as u64;
    let mut v237: u32 = v236 & 66u32;
    let mut v238: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v239: u64 = prefix_read_sized::<8>(ctx, v238);
    let mut v240: u64 = v239
        .wrapping_add(1730 as u64);
    let mut v241: u64 = prefix_read_sized::<1>(ctx, v240);
    let mut v242: u64 = v241 & (255 as u64);
    let mut v243: u64 = v1
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<8>(ctx, v243, v242);
    let mut v245: u32 = v233.wrapping_add(502607393u32);
    let mut v246: u32 = v245.wrapping_sub(v237);
    let mut v247: u32 = v235 ^ 2117511486u32;
    let mut v248: u32 = v246 ^ 502607393u32;
    let mut v249: u64 = v17
        .wrapping_add(2056 as u64);
    let mut v250: u64 = prefix_read_sized::<1>(ctx, v249);
    let mut v251: u32 = v247 | v248;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 2615131752u32;
    let mut v254: u32 = v251.wrapping_add(1307565876u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v258: u64 = prefix_read_sized::<8>(ctx, v257);
    let mut v259: u64 = v258
        .wrapping_add(1859 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u64 = v52
        .wrapping_add(5849 as u64);
    let mut v262: u64 = prefix_read_sized::<1>(ctx, v261);
    let mut v263: u64 = v262 & (255 as u64);
    let mut v264: u64 = v1
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v264, v263);
    let mut v266: u64 = v17
        .wrapping_add(4802 as u64);
    let mut v267: u64 = prefix_read_sized::<1>(ctx, v266);
    let mut v268: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v269: u64 = v268
        .wrapping_add(850 as u64);
    let mut v270: u64 = prefix_read_sized::<1>(ctx, v269);
    let mut v271: u64 = v66
        .wrapping_add(4271 as u64);
    let mut v272: u64 = prefix_read_sized::<1>(ctx, v271);
    let mut v273: u64 = v272 & (255 as u64);
    let mut v274: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v274, v273);
    let mut v276: u64 = v66
        .wrapping_add(5447 as u64);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u64 = v17
        .wrapping_add(3543 as u64);
    let mut v279: u64 = prefix_read_sized::<1>(ctx, v278);
    let mut v280: u64 = v148
        .wrapping_add(3581 as u64);
    let mut v281: u64 = prefix_read_sized::<1>(ctx, v280);
    let mut v282: u64 = v281 & (255 as u64);
    let mut v283: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v283, v282);
    let mut v285: u64 = v148
        .wrapping_add(1343 as u64);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v285);
    let mut v287: u64 = v286 & (255 as u64);
    let mut v288: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v288, v287);
    let mut v290: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291
        .wrapping_add(4954 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u64 = v17
        .wrapping_add(319 as u64);
    let mut v295: u64 = prefix_read_sized::<1>(ctx, v294);
    let mut v296: u64 = v295 & (255 as u64);
    let mut v297: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<8>(ctx, v297, v296);
    let mut v299: u64 = v239
        .wrapping_add(1457 as u64);
    let mut v300: u64 = prefix_read_sized::<1>(ctx, v299);
    let mut v301: u64 = v300 & (255 as u64);
    let mut v302: u64 = v1
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v302, v301);
    let mut v304: u64 = v17
        .wrapping_add(84 as u64);
    let mut v305: u64 = prefix_read_sized::<1>(ctx, v304);
    let mut v306: u64 = v305 & (255 as u64);
    let mut v307: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v307, v306);
    let mut v309: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v310: u64 = v227 << 2 as u64;
    let mut v311: u64 = v309.wrapping_add(v310);
    prefix_write_sized::<4>(ctx, v311, v256);
    let mut v313: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v314: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v315: u64 = v5 & (4294967295 as u64);
    let mut v316: u8 = ((v315 == (1852313128 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v317: u64 = v5.wrapping_add(1 as u64);
    let mut v318: u64 = v317 & (4294967295 as u64);
    let mut v319: u64 = v293 & (255 as u64);
    let mut v320: u64 = v279 & (255 as u64);
    let mut v321: u64 = v277 & (255 as u64);
    let mut v322: u64 = v270 & (255 as u64);
    let mut v323: u64 = v267 & (255 as u64);
    let mut v324: u64 = v260 & (255 as u64);
    let mut v325: u64 = v250 & (255 as u64);
    let mut v326: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v327: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v328: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v329: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v330: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v331: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v332: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v333: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v334: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v335: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v336: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v337: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v338: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v339: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v340: u64 = (if v316 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v341: u64 = v314.wrapping_add(v340);
    let mut v342: u64 = v341 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v313, v342);
    let mut v344: u64 = v316 as u64;
    let mut v345: u64 = v314.wrapping_add(v344);
    let mut v346: u64 = v345 << 32 as u64;
    let mut v347: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v348: u64 = (v346 as i64 >> 30 as u64)
        as u64;
    let mut v349: u64 = v348.wrapping_add(v347);
    let mut v350: u64 = prefix_read_sized::<4>(ctx, v349);
    let mut v351: u64 = v350 << 32 as u64;
    let mut v352: u64 = (v351 as i64 >> 32 as u64)
        as u64;
    let mut v353: u64 = p1
        .wrapping_add(2942368 as u64);
    let mut v354: u64 = v352.wrapping_add(v353);
    let mut v355: u8 = ((v354 < v352) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v356: u64 = (18446744073706609247 as u64)
        .wrapping_sub(p1);
    let mut v357: u64 = v356 ^ v352;
    let mut v358: u64 = v354 ^ v352;
    let mut v359: u64 = v358 & v357;
    let mut v360: u8 = ((v354 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v361: u8 = v354 as u8;
    let mut v362: u8 = (v361 as u64 >> 4 as u64)
        as u8;
    let mut v363: u8 = v362 ^ v361;
    let mut v364: u8 = (v363 as u64 >> 2 as u64)
        as u8;
    let mut v365: u8 = v364 ^ v363;
    let mut v366: u8 = (v365 as u64 >> 1 as u64)
        as u8;
    let mut v367: u8 = v366 ^ v365;
    *p0 = v323;
    *v339 = v318;
    *v338 = v320;
    *v337 = v353;
    *v336 = v354;
    *v335 = v347;
    *v0 = v1;
    *v2 = v3;
    *v334 = v227;
    *v333 = v321;
    *v332 = v319;
    *v331 = v325;
    *v330 = v17;
    *v329 = v324;
    *v328 = v322;
    *v4 = v318;
    let mut v384: u8 = v367 << 2 as u64;
    let mut v385: u8 = v384 & 4u8;
    let mut v386: u8 = v355;
    let mut v387: u8 = v385 | v386;
    let mut v388: u8 = v387 ^ 4u8;
    let mut v389: u64 = v388 as u64;
    let mut v390: u64 = (if v360 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v391: u64 = v354 >> 56 as u64;
    let mut v392: u64 = v391 & (128 as u64);
    let mut v393: u64 = v359 >> 52 as u64;
    let mut v394: u64 = v393 & (2048 as u64);
    let mut v395: u64 = v392 | v390;
    let mut v396: u64 = v395 | v394;
    let mut v397: u64 = v396 | v389;
    *v327 = v397;
    *v326 = 2245 as u64;
    let mut v400: u64 = v354.wrapping_sub(p1);
    return v400;
}
