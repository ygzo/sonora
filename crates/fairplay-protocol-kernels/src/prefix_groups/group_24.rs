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
pub(crate) unsafe fn temari_spc_key_setup_2cae51(ctx: *mut super::prefix_context, 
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
    let mut v20: u32 = v9 as u32;
    let mut v21: u32 = v20.wrapping_mul(5621u32);
    let mut v22: u32 = v21.wrapping_add(1658947293u32);
    let mut v23: u64 = v22 as u64;
    let mut v24: u64 = v13.wrapping_mul(v23);
    let mut v25: u64 = v24 >> 44 as u64;
    let mut v26: u32 = v25 as u32;
    let mut v27: u32 = v26.wrapping_mul(4294961144u32);
    let mut v28: u32 = v27.wrapping_add(v22);
    let mut v29: u64 = v28 as u64;
    let mut v30: u32 = v20.wrapping_mul(6419u32);
    let mut v31: u64 = v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32.wrapping_add(v29);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u64 = v34 & (255 as u64);
    let mut v36: u32 = v30.wrapping_add(4002787661u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v35 ^ (1874458111 as u64);
    let mut v45: u64 = v34 << 1 as u64;
    let mut v46: u64 = v45 & (410 as u64);
    let mut v47: u64 = v46.wrapping_add(v44);
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48.wrapping_mul(5621u32);
    let mut v50: u32 = v49.wrapping_add(3531112545u32);
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v13.wrapping_mul(v51);
    let mut v53: u64 = v52 >> 44 as u64;
    let mut v54: u32 = v53 as u32;
    let mut v55: u32 = v54.wrapping_mul(6152u32);
    let mut v56: u32 = v50.wrapping_sub(v55);
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v32.wrapping_add(v57);
    let mut v59: u64 = prefix_read_sized::<1>(ctx, v58);
    let mut v60: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v43 << 2 as u64;
    let mut v63: u64 = v62.wrapping_add(v61);
    prefix_write_sized::<4>(ctx, v63, 1307565876 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v66: u64 = v65.wrapping_add(v62);
    let mut v67: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v68: u8 = v59 as u8;
    let mut v69: u8 = v68 & 1u8;
    let mut v70: u64 = v67 & (255 as u64);
    let mut v71: u64 = v59 & (255 as u64);
    let mut v72: u64 = v71 ^ (50 as u64);
    let mut v73: u64 = v55 as u64;
    let mut v74: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v75: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v76: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v77: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v78: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v79: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v80: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v70;
    *v0 = v1;
    *v80 = v72;
    *v79 = v43;
    *v78 = v73;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v77 = v71;
    *v76 = v65;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    let mut v97: u8 = v69.wrapping_mul(68u8);
    let mut v98: u8 = v97 ^ 68u8;
    let mut v99: u64 = v98 as u64;
    *v75 = v99;
    *v74 = 2245 as u64;
    let mut v102: u8 = ((v69 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v103: u64 = (if v102 as i32 != 0 {
        2928400 as u64
    } else {
        2928374 as u64
    }) as u64;
    return v103;
}
pub(crate) unsafe fn temari_spc_key_setup_2caef6(ctx: *mut super::prefix_context, 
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
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    return 2928402 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2caf10(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928402 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2caf12(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v25 & 255u32;
    let mut v27: u32 = v26 ^ 75u32;
    let mut v28: u32 = v26 << 1 as u64;
    let mut v29: u32 = v28 & 104u32;
    let mut v30: u32 = v27.wrapping_add(1307565876u32);
    let mut v31: u32 = v30.wrapping_sub(v29);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v4 << 2 as u64;
    let mut v34: u64 = v16.wrapping_add(v33);
    prefix_write_sized::<4>(ctx, v34, v32);
    let mut v36: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v33);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v2 & (4294967042 as u64);
    let mut v41: u8 = v40 as u8;
    let mut v42: u64 = v40 << 1 as u64;
    let mut v43: u8 = v42 as u8;
    let mut v44: u8 = v41.wrapping_sub(v43);
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = ((v41 as i32 == v43 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = (((v41 as i32) < v43 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v42 & (4294966788 as u64);
    let mut v54: u64 = v39 & (255 as u64);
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
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v54;
    *v59 = v40;
    *v1 = v2;
    *v3 = v4;
    *v58 = v37;
    *v57 = v53;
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
    let mut v76: u8 = v50 << 2 as u64;
    let mut v77: u8 = v76 & 4u8;
    let mut v78: u8 = v52;
    let mut v79: u8 = v77 | v78;
    let mut v80: u8 = v79 ^ 4u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u8 = v44 & 128u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = v82 | v84;
    let mut v86: u64 = v85 | v81;
    *v56 = v86;
    *v55 = 2245 as u64;
    let mut v89: u64 = (if v51 as i32 != 0 {
        2928480 as u64
    } else {
        2928457 as u64
    }) as u64;
    return v89;
}
pub(crate) unsafe fn temari_spc_key_setup_2caf49(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    *v3 = v4;
    *v5 = v6;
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
    return 2928482 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2caf60(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928482 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2caf62(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v25 & 255u32;
    let mut v27: u32 = v26 ^ 75u32;
    let mut v28: u32 = v26 << 1 as u64;
    let mut v29: u32 = v28 & 104u32;
    let mut v30: u32 = v27.wrapping_add(1307565876u32);
    let mut v31: u32 = v30.wrapping_sub(v29);
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v4 << 2 as u64;
    let mut v34: u64 = v6.wrapping_add(v33);
    prefix_write_sized::<4>(ctx, v34, v32);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v33);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v16 & (4294967044 as u64);
    let mut v41: u8 = v40 as u8;
    let mut v42: u64 = v40 << 1 as u64;
    let mut v43: u8 = v42 as u8;
    let mut v44: u8 = v41.wrapping_sub(v43);
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = ((v41 as i32 == v43 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = (((v41 as i32) < v43 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v42 & (4294966792 as u64);
    let mut v54: u64 = v39 & (255 as u64);
    let mut v55: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v54;
    *v60 = v53;
    *v1 = v2;
    *v3 = v4;
    *v5 = v37;
    *v59 = v40;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v58 = v55;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v77: u8 = v50 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v52;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u8 = v44 & 128u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = v83 | v85;
    let mut v87: u64 = v86 | v82;
    *v57 = v87;
    *v56 = 2245 as u64;
    let mut v90: u64 = (if v51 as i32 != 0 {
        2928560 as u64
    } else {
        2928541 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2caf9d(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    *v3 = v4;
    *v5 = v6;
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
    return 2928562 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cafb0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928562 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cafb2(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 75u32;
    let mut v32: u32 = v30 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v6 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v18 & (8 as u64);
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
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v47;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v42;
    *v51 = v48;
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
        2928640 as u64
    } else {
        2928609 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2cafe1(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3570 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    *v3 = v4;
    *v5 = v6;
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
    return 2928642 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb000(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928642 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb002(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 75u32;
    let mut v32: u32 = v30 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v6 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v4 & (16 as u64);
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
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v47;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v42;
    *v51 = v48;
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
        2928704 as u64
    } else {
        2928684 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb02c(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3039 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    *v3 = v4;
    *v5 = v6;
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
    return 2928706 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb040(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928706 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb042(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 75u32;
    let mut v32: u32 = v30 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v6 << 2 as u64;
    let mut v39: u64 = v8.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v4 & (32 as u64);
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
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v47;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v42;
    *v51 = v48;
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
        2928768 as u64
    } else {
        2928748 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb06c(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2508 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    return 2928770 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb080(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928770 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb082(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 75u32;
    let mut v32: u32 = v30 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v4 << 2 as u64;
    let mut v38: u64 = v6.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v18 & (64 as u64);
    let mut v45: u8 = ((v44 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u64 = v43 & (255 as u64);
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v46;
    *v1 = v2;
    *v49 = v41;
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
    let mut v66: u64 = (if v45 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v48 = v66;
    *v47 = 2245 as u64;
    let mut v69: u64 = (if v45 as i32 != 0 {
        2928832 as u64
    } else {
        2928813 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb0ad(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v0;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 77u8;
    let mut v39: u8 = ((v37 as i32
        == 77 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    return 2928834 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb0c0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928834 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb0c2(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 75u32;
    let mut v32: u32 = v30 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v6 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v4);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u8 = v18 as u8;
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
    *p0 = v53;
    *v1 = v2;
    *v3 = v42;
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
    let mut v79: u64 = v18 & (128 as u64);
    let mut v80: u64 = v78 | v79;
    let mut v81: u64 = v80 | v77;
    *v56 = v81;
    *v55 = 2245 as u64;
    let mut v84: u8 = (((v45 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u64 = (if v84 as i32 != 0 {
        2928128 as u64
    } else {
        2928880 as u64
    }) as u64;
    return v85;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb0f0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 127u8;
    let mut v5: u8 = ((v3 as i32
        == 127 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2928143 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb0f9(ctx: *mut super::prefix_context, 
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
    let mut v22: u64 = v3
        .wrapping_add(4294967294 as u64);
    let mut v23: u64 = v22 & (4294967295 as u64);
    let mut v24: u64 = v7
        .wrapping_add(18446744073709547520 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v27: u64 = prefix_read_sized::<4>(ctx, v26);
    let mut v28: u64 = v25.wrapping_sub(v27);
    let mut v29: u64 = v28 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v24, v29);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709548120 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v32.wrapping_sub(v34);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v36);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709550120 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v43);
    let mut v45: u64 = v7
        .wrapping_add(18446744073709546784 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v46.wrapping_sub(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v50);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709542952 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(1269219769 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709542928 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(464266239 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709542936 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(426471493 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v7
        .wrapping_add(18446744073709542944 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v65
        .wrapping_add(144275997 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v7
        .wrapping_add(18446744073709550144 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(1889615401 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v71);
    let mut v73: u64 = v7
        .wrapping_add(18446744073709546800 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74
        .wrapping_add(1967948731 as u64);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v76);
    let mut v78: u64 = v7
        .wrapping_add(18446744073709547600 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79
        .wrapping_add(1014385459 as u64);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v81);
    let mut v83: u64 = v12
        .wrapping_add(1812181692 as u64);
    let mut v84: u64 = v83 & (4294967295 as u64);
    let mut v85: u64 = v7
        .wrapping_add(18446744073709540600 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v86
        .wrapping_add(1365522983 as u64);
    let mut v88: u64 = v87 & (4294967295 as u64);
    let mut v89: u64 = v7
        .wrapping_add(18446744073709546848 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v90
        .wrapping_add(1532241437 as u64);
    let mut v92: u64 = v91 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v89, v92);
    let mut v94: u64 = v7
        .wrapping_add(18446744073709551264 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (2538439538 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v7
        .wrapping_add(18446744073709550624 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 & (928532478 as u64);
    prefix_write_sized::<4>(ctx, v98, v100);
    let mut v102: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 & (852942986 as u64);
    prefix_write_sized::<4>(ctx, v102, v104);
    let mut v106: u64 = v7
        .wrapping_add(18446744073709551328 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, v106);
    let mut v108: u64 = v107 & (288551994 as u64);
    prefix_write_sized::<4>(ctx, v106, v108);
    let mut v110: u64 = v7
        .wrapping_add(18446744073709551360 as u64);
    let mut v111: u64 = prefix_read_sized::<4>(ctx, v110);
    let mut v112: u64 = v111 & (3779230802 as u64);
    prefix_write_sized::<4>(ctx, v110, v112);
    let mut v114: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v115 & (3935897462 as u64);
    prefix_write_sized::<4>(ctx, v114, v116);
    let mut v118: u64 = v7
        .wrapping_add(18446744073709551368 as u64);
    let mut v119: u64 = prefix_read_sized::<4>(ctx, v118);
    let mut v120: u64 = v119 & (2028770918 as u64);
    prefix_write_sized::<4>(ctx, v118, v120);
    let mut v122: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v123: u64 = prefix_read_sized::<4>(ctx, v122);
    let mut v124: u64 = v123 & (3624363384 as u64);
    prefix_write_sized::<4>(ctx, v122, v124);
    let mut v126: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    let mut v127: u64 = prefix_read_sized::<4>(ctx, v126);
    let mut v128: u64 = v127 & (2731045966 as u64);
    prefix_write_sized::<4>(ctx, v126, v128);
    let mut v130: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    let mut v131: u64 = prefix_read_sized::<4>(ctx, v130);
    let mut v132: u64 = v131 & (3064482874 as u64);
    prefix_write_sized::<4>(ctx, v130, v132);
    let mut v134: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v135: u64 = prefix_read_sized::<8>(ctx, v134);
    let mut v136: u64 = v135
        .wrapping_add(5151 as u64);
    let mut v137: u64 = prefix_read_sized::<1>(ctx, v136);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138 & 255u32;
    let mut v140: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v141
        .wrapping_add(1328 as u64);
    let mut v143: u64 = prefix_read_sized::<1>(ctx, v142);
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144 & 255u32;
    let mut v146: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v146);
    let mut v148: u64 = v147
        .wrapping_add(4074 as u64);
    let mut v149: u64 = prefix_read_sized::<1>(ctx, v148);
    let mut v150: u32 = v149 as u32;
    let mut v151: u32 = v150 & 255u32;
    let mut v152: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v152);
    let mut v154: u64 = v153
        .wrapping_add(2443 as u64);
    let mut v155: u64 = prefix_read_sized::<1>(ctx, v154);
    let mut v156: u32 = v155 as u32;
    let mut v157: u32 = v156 & 255u32;
    let mut v158: u32 = v157 ^ 50u32;
    let mut v159: u32 = v158 << 1 as u64;
    let mut v160: u32 = v159 & 310u32;
    let mut v161: u32 = v158.wrapping_add(1188249243u32);
    let mut v162: u32 = v161.wrapping_sub(v160);
    let mut v163: u32 = v151 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 242u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u32 = v166 << 16 as u64;
    let mut v168: u32 = v145 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 254u32;
    let mut v171: u32 = v168.wrapping_sub(v170);
    let mut v172: u32 = v171 << 8 as u64;
    let mut v173: u32 = v167.wrapping_add(846790656u32);
    let mut v174: u32 = v173 ^ 846790656u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 1491206144u32;
    let mut v177: u32 = v174.wrapping_add(1819406379u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v172.wrapping_add(1643413248u32);
    let mut v180: u32 = v179 ^ 1643413248u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 1305039360u32;
    let mut v183: u32 = 0u32.wrapping_sub(v182);
    let mut v184: u64 = v183 as u64;
    let mut v185: u32 = v180.wrapping_add(652519694u32);
    let mut v186: u32 = v185.wrapping_sub(v182);
    let mut v187: u32 = v178 ^ 1819406379u32;
    let mut v188: u32 = v186 ^ 652519694u32;
    let mut v189: u32 = v187 | v188;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 1541465320u32;
    let mut v192: u32 = v189.wrapping_add(770732660u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v193 ^ 770732660u32;
    let mut v195: u32 = v162 ^ 1188249243u32;
    let mut v196: u32 = v194 | v195;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 14617528u32;
    let mut v199: u32 = v196.wrapping_sub(v198);
    let mut v200: u32 = v199 << 8 as u64;
    let mut v201: u32 = v200.wrapping_add(4018527232u32);
    let mut v202: u32 = v201 ^ 4018527232u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 4206447616u32;
    let mut v205: u32 = v202.wrapping_add(2103223841u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u32 = v139 ^ 50u32;
    let mut v208: u32 = v139 << 1 as u64;
    let mut v209: u32 = v208 & 280u32;
    let mut v210: u32 = v207.wrapping_add(497600908u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u32 = v206 ^ 2103223841u32;
    let mut v213: u32 = v211 ^ 497600908u32;
    let mut v214: u32 = v212 | v213;
    let mut v215: u64 = v214 as u64;
    let mut v216: u64 = v7
        .wrapping_add(18446744073709550240 as u64);
    prefix_write_sized::<8>(ctx, v216, v215);
    let mut v218: u32 = v214 << 1 as u64;
    let mut v219: u64 = v218 as u64;
    let mut v220: u64 = v7
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<4>(ctx, v220, v219);
    let mut v222: u64 = v3 << 32 as u64;
    let mut v223: u64 = (v222 as i64 >> 30 as u64)
        as u64;
    let mut v224: u64 = v15.wrapping_add(v223);
    let mut v225: u64 = prefix_read_sized::<4>(ctx, v224);
    let mut v226: u64 = v225 << 32 as u64;
    let mut v227: u64 = (v226 as i64 >> 32 as u64)
        as u64;
    let mut v228: u64 = p1
        .wrapping_add(2928889 as u64);
    let mut v229: u64 = v227.wrapping_add(v228);
    let mut v230: u8 = ((v229 < v228) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v231: u64 = (18446744073706622726 as u64)
        .wrapping_sub(p1);
    let mut v232: u64 = v231 ^ v227;
    let mut v233: u64 = v229 ^ v228;
    let mut v234: u64 = v233 & v232;
    let mut v235: u8 = ((v229 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v236: u8 = v229 as u8;
    let mut v237: u8 = (v236 as u64 >> 4 as u64)
        as u8;
    let mut v238: u8 = v237 ^ v236;
    let mut v239: u8 = (v238 as u64 >> 2 as u64)
        as u8;
    let mut v240: u8 = v239 ^ v238;
    let mut v241: u8 = (v240 as u64 >> 1 as u64)
        as u8;
    let mut v242: u8 = v241 ^ v240;
    let mut v243: u64 = p1
        .wrapping_add(2929568 as u64);
    let mut v244: u64 = v229.wrapping_sub(p1);
    *p0 = 888297639 as u64;
    *v0 = v184;
    *v1 = v23;
    *v2 = v3;
    *v4 = v243;
    *v5 = v229;
    *v6 = v7;
    *v8 = v9;
    *v10 = 2859588109 as u64;
    *v11 = v84;
    *v13 = v88;
    *v14 = v15;
    *v16 = v67;
    *v17 = v55;
    *v18 = v59;
    *v19 = v63;
    let mut v261: u8 = v242 << 2 as u64;
    let mut v262: u8 = v261 & 4u8;
    let mut v263: u8 = v230;
    let mut v264: u8 = v262 | v263;
    let mut v265: u8 = v264 ^ 4u8;
    let mut v266: u64 = v265 as u64;
    let mut v267: u64 = (if v235 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v268: u64 = v229 >> 56 as u64;
    let mut v269: u64 = v268 & (128 as u64);
    let mut v270: u64 = v234 >> 52 as u64;
    let mut v271: u64 = v270 & (2048 as u64);
    let mut v272: u64 = v269 | v267;
    let mut v273: u64 = v272 | v271;
    let mut v274: u64 = v273 | v266;
    *v20 = v274;
    *v21 = 2245 as u64;
    return v244;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb3a0(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v26.wrapping_add(1770240345u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v34 << 2 as u64;
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u32 = v25.wrapping_mul(5621u32);
    let mut v41: u32 = v40.wrapping_add(1936065471u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v10.wrapping_mul(v42);
    let mut v44: u64 = v43 >> 44 as u64;
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_mul(4294961144u32);
    let mut v47: u32 = v46.wrapping_add(v41);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v39 & (255 as u64);
    let mut v50: u64 = v49 ^ (6 as u64);
    let mut v51: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52.wrapping_add(v48);
    prefix_write_sized::<1>(ctx, v53, v50);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (888297894 as u64))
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
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u32 = (if v56 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v65: u64 = v64 as u64;
    let mut v66: u64 = v56 as u64;
    let mut v67: u32 = v2 as u32;
    let mut v68: u64 = v2.wrapping_add(v66);
    let mut v69: u32 = v67.wrapping_sub(v64);
    let mut v70: u64 = v69 as u64;
    let mut v71: u64 = v68 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v16.wrapping_add(v72);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = (v75 as i64 >> 32 as u64)
        as u64;
    let mut v77: u64 = v76.wrapping_add(v4);
    let mut v78: u8 = ((v77 < v76) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v79: u64 = v4 ^ v76;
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
    *v63 = v50;
    *v1 = v70;
    *v62 = v77;
    *v3 = v4;
    *v61 = v65;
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
    *v60 = v120;
    *v59 = 2245 as u64;
    let mut v123: u64 = v77.wrapping_sub(p1);
    return v123;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb418(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551264 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v23.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709542952 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709550624 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v25.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709542928 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v27.wrapping_sub(v43);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709542936 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v21.wrapping_sub(v49);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709542944 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v10
        .wrapping_add(18446744073709550144 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709551360 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v55.wrapping_sub(v57);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v54, v59);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709546800 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709551408 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v62.wrapping_sub(v64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v66);
    let mut v68: u64 = v10
        .wrapping_add(18446744073709547600 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v10
        .wrapping_add(18446744073709551368 as u64);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v69.wrapping_sub(v71);
    let mut v73: u64 = v72 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v73);
    let mut v75: u64 = v3
        .wrapping_add(4294967294 as u64);
    let mut v76: u64 = v75 & (4294967295 as u64);
    let mut v77: u64 = v10
        .wrapping_add(18446744073709551376 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v15.wrapping_sub(v78);
    let mut v80: u64 = v79 & (4294967295 as u64);
    let mut v81: u64 = v10
        .wrapping_add(18446744073709534488 as u64);
    prefix_write_sized::<8>(ctx, v81, v80);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709551424 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v17.wrapping_sub(v84);
    let mut v86: u64 = v85 & (4294967295 as u64);
    let mut v87: u64 = v10
        .wrapping_add(18446744073709540600 as u64);
    prefix_write_sized::<8>(ctx, v87, v86);
    let mut v89: u64 = v10
        .wrapping_add(18446744073709546848 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v90.wrapping_sub(v92);
    let mut v94: u64 = v93 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v89, v94);
    let mut v96: u64 = v10
        .wrapping_add(18446744073709550240 as u64);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v98: u64 = v97
        .wrapping_add(1751994311 as u64);
    let mut v99: u64 = v98 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v96, v99);
    let mut v101: u64 = v10
        .wrapping_add(18446744073709551336 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v102 & (3503988622 as u64);
    prefix_write_sized::<4>(ctx, v101, v103);
    let mut v105: u64 = v3 << 32 as u64;
    let mut v106: u64 = (v105 as i64 >> 30 as u64)
        as u64;
    let mut v107: u64 = v19.wrapping_add(v106);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108 << 32 as u64;
    let mut v110: u64 = (v109 as i64 >> 32 as u64)
        as u64;
    let mut v111: u64 = p1
        .wrapping_add(2929688 as u64);
    let mut v112: u64 = v110.wrapping_add(v111);
    let mut v113: u8 = ((v112 < v111) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v114: u64 = (18446744073706621927 as u64)
        .wrapping_sub(p1);
    let mut v115: u64 = v114 ^ v110;
    let mut v116: u64 = v112 ^ v111;
    let mut v117: u64 = v116 & v115;
    let mut v118: u8 = ((v112 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v119: u8 = v112 as u8;
    let mut v120: u8 = (v119 as u64 >> 4 as u64)
        as u8;
    let mut v121: u8 = v120 ^ v119;
    let mut v122: u8 = (v121 as u64 >> 2 as u64)
        as u8;
    let mut v123: u8 = v122 ^ v121;
    let mut v124: u8 = (v123 as u64 >> 1 as u64)
        as u8;
    let mut v125: u8 = v124 ^ v123;
    let mut v126: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v126);
    let mut v128: u64 = v112.wrapping_sub(p1);
    *p0 = v99;
    *v0 = v1;
    *v2 = v110;
    *v4 = v112;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v127;
    *v14 = 1558909223 as u64;
    *v16 = v86;
    *v18 = v19;
    *v20 = v51;
    *v22 = v76;
    *v24 = v39;
    *v26 = v45;
    let mut v145: u8 = v125 << 2 as u64;
    let mut v146: u8 = v145 & 4u8;
    let mut v147: u8 = v113;
    let mut v148: u8 = v146 | v147;
    let mut v149: u8 = v148 ^ 4u8;
    let mut v150: u64 = v149 as u64;
    let mut v151: u64 = (if v118 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v152: u64 = v112 >> 56 as u64;
    let mut v153: u64 = v152 & (128 as u64);
    let mut v154: u64 = v117 >> 52 as u64;
    let mut v155: u64 = v154 & (2048 as u64);
    let mut v156: u64 = v153 | v151;
    let mut v157: u64 = v156 | v155;
    let mut v158: u64 = v157 | v150;
    *v28 = v158;
    *v29 = 2245 as u64;
    return v128;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb500(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v3
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v48;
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
    return 2929936 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb510(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v11
        .wrapping_add(18446744073709551520 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u32 = v3 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 58u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v7);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v15 & (4294967295 as u64);
    let mut v42: u8 = ((v41 == (1558909478 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v43: u64 = v15.wrapping_add(1 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: u64 = (if v42 as i32 != 0 {
        9 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v49: u64 = v23.wrapping_add(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v42 as u64;
    let mut v52: u64 = v23.wrapping_add(v51);
    let mut v53: u64 = v52 << 32 as u64;
    let mut v54: u64 = (v53 as i64 >> 30 as u64)
        as u64;
    let mut v55: u64 = v54.wrapping_add(v19);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v56 << 32 as u64;
    let mut v58: u64 = (v57 as i64 >> 32 as u64)
        as u64;
    let mut v59: u64 = p1
        .wrapping_add(2930014 as u64);
    let mut v60: u64 = v58.wrapping_add(v59);
    let mut v61: u8 = ((v60 < v58) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v62: u64 = (18446744073706621601 as u64)
        .wrapping_sub(p1);
    let mut v63: u64 = v62 ^ v58;
    let mut v64: u64 = v60 ^ v58;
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
    *p0 = v60;
    *v0 = v1;
    *v2 = v59;
    *v4 = v5;
    *v6 = v7;
    *v8 = v50;
    *v10 = v11;
    *v12 = v13;
    *v47 = v29;
    *v14 = v44;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v50;
    *v24 = v25;
    *v26 = v27;
    let mut v90: u8 = v73 << 2 as u64;
    let mut v91: u8 = v90 & 4u8;
    let mut v92: u8 = v61;
    let mut v93: u8 = v91 | v92;
    let mut v94: u8 = v93 ^ 4u8;
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = (if v66 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v97: u64 = v60 >> 56 as u64;
    let mut v98: u64 = v97 & (128 as u64);
    let mut v99: u64 = v65 >> 52 as u64;
    let mut v100: u64 = v99 & (2048 as u64);
    let mut v101: u64 = v98 | v96;
    let mut v102: u64 = v101 | v100;
    let mut v103: u64 = v102 | v95;
    *v46 = v103;
    *v45 = 2245 as u64;
    let mut v106: u64 = v60.wrapping_sub(p1);
    return v106;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb55e(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u32 = v7 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(3425702513u32);
    let mut v13: u64 = v12 as u64;
    let mut v14: u64 = v13
        .wrapping_mul(2859588109 as u64);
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
    let mut v24: u8 = v23 as u8;
    let mut v25: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v24 as u64
    } else {
        (v24 as u64)
            << (2 as u64 & 7 as u64)
            | v24 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v26: u8 = v25 ^ 200u8;
    let mut v27: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v26 as u64
    } else {
        (v26 as u64)
            << (6 as u64 & 7 as u64)
            | v26 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v28: u64 = v5
        .wrapping_add(2754 as u64);
    let mut v29: u64 = prefix_read_sized::<1>(ctx, v28);
    let mut v30: u64 = v29 & (255 as u64);
    let mut v31: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<8>(ctx, v31, v30);
    let mut v33: u32 = v27 as u32;
    let mut v34: u32 = v33 ^ 3755992054u32;
    let mut v35: u32 = v33 << 1 as u64;
    let mut v36: u32 = v35 & 492u32;
    let mut v37: u32 = v36.wrapping_add(v34);
    let mut v38: u64 = v21
        .wrapping_add(2185 as u64);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v39 & (255 as u64);
    let mut v41: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v44
        .wrapping_add(5098 as u64);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48
        .wrapping_add(395 as u64);
    let mut v50: u64 = prefix_read_sized::<1>(ctx, v49);
    let mut v51: u64 = v50 & (255 as u64);
    let mut v52: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v55
        .wrapping_add(4696 as u64);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u32 = v37.wrapping_mul(5621u32);
    let mut v59: u32 = v58.wrapping_add(1636576047u32);
    let mut v60: u64 = v59 as u64;
    let mut v61: u64 = v60
        .wrapping_mul(2859588109 as u64);
    let mut v62: u64 = v61 >> 44 as u64;
    let mut v63: u32 = v62 as u32;
    let mut v64: u32 = v63.wrapping_mul(4294961144u32);
    let mut v65: u32 = v64.wrapping_add(v59);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v5
        .wrapping_add(5007 as u64);
    let mut v68: u64 = prefix_read_sized::<1>(ctx, v67);
    let mut v69: u64 = v68 & (255 as u64);
    let mut v70: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v70, v69);
    let mut v72: u32 = v10.wrapping_mul(6419u32);
    let mut v73: u64 = v21.wrapping_add(v66);
    let mut v74: u64 = prefix_read_sized::<1>(ctx, v73);
    let mut v75: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v76
        .wrapping_add(2701 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u64 = v78 & (255 as u64);
    let mut v80: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v80, v79);
    let mut v82: u32 = v72.wrapping_add(671713241u32);
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = v83
        .wrapping_mul(125400505 as u64);
    let mut v85: u64 = v84 >> 40 as u64;
    let mut v86: u32 = v85 as u32;
    let mut v87: u32 = v86.wrapping_mul(4294958528u32);
    let mut v88: u32 = v87.wrapping_add(v82);
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = v1
        .wrapping_add(18446744073709550624 as u64);
    prefix_write_sized::<8>(ctx, v90, v21);
    let mut v92: u64 = v21
        .wrapping_add(6031 as u64);
    let mut v93: u64 = prefix_read_sized::<1>(ctx, v92);
    let mut v94: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u64 = v89 << 2 as u64;
    let mut v97: u64 = v95.wrapping_add(v96);
    prefix_write_sized::<4>(ctx, v97, 1307565876 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v100: u64 = v99.wrapping_add(v96);
    let mut v101: u64 = prefix_read_sized::<1>(ctx, v100);
    let mut v102: u64 = v74 & (1 as u64);
    let mut v103: u8 = v102 as u8;
    let mut v104: u64 = v102 << 1 as u64;
    let mut v105: u8 = v104 as u8;
    let mut v106: u8 = v103.wrapping_sub(v105);
    let mut v107: u8 = (v106 as u64 >> 4 as u64)
        as u8;
    let mut v108: u8 = v107 ^ v106;
    let mut v109: u8 = (v108 as u64 >> 2 as u64)
        as u8;
    let mut v110: u8 = v109 ^ v108;
    let mut v111: u8 = (v110 as u64 >> 1 as u64)
        as u8;
    let mut v112: u8 = v111 ^ v110;
    let mut v113: u64 = v101 & (255 as u64);
    let mut v114: u64 = v74 & (255 as u64);
    let mut v115: u64 = v114 ^ (50 as u64);
    let mut v116: u64 = v93 & (255 as u64);
    let mut v117: u64 = v57 & (255 as u64);
    let mut v118: u64 = v46 & (255 as u64);
    let mut v119: u64 = v34 as u64;
    let mut v120: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v121: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v122: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v123: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v124: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v125: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v126: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v127: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v128: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v129: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v130: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v131: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v79;
    *v131 = v116;
    *v130 = v113;
    *v129 = v119;
    *v128 = v102;
    *v127 = v89;
    *v0 = v1;
    *v2 = v3;
    *v4 = v99;
    *v6 = v7;
    *v126 = v117;
    *v125 = v104;
    *v124 = v118;
    *v8 = v9;
    *v123 = v114;
    *v122 = v115;
    let mut v148: u8 = v112 << 2 as u64;
    let mut v149: u8 = v148 & 4u8;
    let mut v150: u8 = v149 ^ 4u8;
    let mut v151: u64 = v150 as u64;
    let mut v152: u64 = v102 << 6 as u64;
    let mut v153: u64 = v152 | v151;
    let mut v154: u8 = v106 & 128u8;
    let mut v155: u64 = v154 as u64;
    let mut v156: u64 = v153 | v155;
    let mut v157: u64 = v156 | v102;
    let mut v158: u64 = v157 ^ (64 as u64);
    *v121 = v158;
    *v120 = 2245 as u64;
    let mut v161: u8 = ((v102 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v162: u64 = (if v161 as i32 != 0 {
        2930352 as u64
    } else {
        2930327 as u64
    }) as u64;
    return v162;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb697(ctx: *mut super::prefix_context, 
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
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    return 2930355 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb6b0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930355 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb6b3(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v28 ^ 58u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v8 << 2 as u64;
    let mut v36: u64 = v14.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v43: u64 = v26 & (2 as u64);
    let mut v44: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u64 = v41 & (255 as u64);
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v45;
    *v5 = v6;
    *v49 = v39;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v48 = v42;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v66: u64 = (if v44 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v47 = v66;
    *v46 = 2245 as u64;
    let mut v69: u64 = (if v44 as i32 != 0 {
        2930432 as u64
    } else {
        2930408 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb6e8(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    *v5 = v33;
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
    return 2930435 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb700(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930435 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb703(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 58u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v8 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v6);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v26 & (4 as u64);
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v51 = v48;
    *v5 = v42;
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
        2930512 as u64
    } else {
        2930484 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb734(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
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
    *v5 = v33;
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
    return 2930515 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb750(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930515 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb753(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 58u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v7 << 2 as u64;
    let mut v37: u64 = v36.wrapping_add(v5);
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v56;
    *v0 = v1;
    *v2 = v57;
    *v60 = v43;
    *v4 = v40;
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
        2930592 as u64
    } else {
        2930567 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb787(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v3
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v48;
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
    return 2930595 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb7a0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930595 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb7a3(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 58u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v7 << 2 as u64;
    let mut v37: u64 = v36.wrapping_add(v5);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v27 & (4294967056 as u64);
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v43;
    *v0 = v1;
    *v2 = v57;
    *v60 = v56;
    *v4 = v40;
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
        2930672 as u64
    } else {
        2930649 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb7d9(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v3
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v48;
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
    return 2930675 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb7f0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930675 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb7f3(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v3 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 58u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v7);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v29 & (32 as u64);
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
    *v2 = v47;
    *v4 = v5;
    *v6 = v42;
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
    let mut v66: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v66;
    *v48 = 2245 as u64;
    let mut v69: u64 = (if v46 as i32 != 0 {
        2930752 as u64
    } else {
        2930723 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb823(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v3
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v48;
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
    return 2930755 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb840(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930755 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb843(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v3 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 58u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v7);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v27 & (64 as u64);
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
    *v2 = v47;
    *v4 = v5;
    *v6 = v42;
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
    let mut v66: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v66;
    *v48 = 2245 as u64;
    let mut v69: u64 = (if v46 as i32 != 0 {
        2930832 as u64
    } else {
        2930803 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb873(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 60u8;
    let mut v39: u8 = ((v37 as i32
        == 60 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v3
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v33;
    *v0 = v1;
    *v2 = v48;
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
    return 2930835 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb890(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2930835 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb893(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v3 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 58u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v7);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u8 = v27 as u8;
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
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v37;
    *v0 = v1;
    *v2 = v53;
    *v4 = v5;
    *v6 = v42;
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
    let mut v72: u8 = v51 << 2 as u64;
    let mut v73: u8 = v72 & 4u8;
    let mut v74: u8 = v73 ^ 4u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v27 & (128 as u64);
    let mut v78: u64 = v76 | v77;
    let mut v79: u64 = v78 | v75;
    *v55 = v79;
    *v54 = 2245 as u64;
    let mut v82: u8 = (((v45 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v83: u64 = (if v82 as i32 != 0 {
        2929920 as u64
    } else {
        2930882 as u64
    }) as u64;
    return v83;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb8c2(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 14u8;
    let mut v6: u8 = ((v4 as i32
        == 14 as u64 as u8 as i32)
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
    return 2929936 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cb8cd(ctx: *mut super::prefix_context, 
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
    let mut v24: u64 = v6.wrapping_add(1 as u64);
    let mut v25: u64 = v24 & (4294967295 as u64);
    let mut v26: u64 = v8
        .wrapping_add(18446744073709550240 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551336 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v35 ^ (50 as u64);
    let mut v37: u64 = v36 << 1 as u64;
    let mut v38: u64 = v37 & (30 as u64);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_add(1501514767u32);
    let mut v42: u32 = v18 as u32;
    let mut v43: u32 = v42 ^ 50u32;
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v44 & 106u32;
    let mut v46: u32 = v43.wrapping_sub(v45);
    let mut v47: u32 = v46 << 16 as u64;
    let mut v48: u32 = v14 as u32;
    let mut v49: u32 = v48 ^ 50u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 106u32;
    let mut v52: u32 = v49.wrapping_sub(v51);
    let mut v53: u32 = v52 << 8 as u64;
    let mut v54: u32 = v47.wrapping_add(3979673600u32);
    let mut v55: u32 = v54 ^ 3979673600u32;
    let mut v56: u32 = v55 << 1 as u64;
    let mut v57: u32 = v56 & 4157603840u32;
    let mut v58: u32 = v55.wrapping_add(2078827976u32);
    let mut v59: u32 = v58.wrapping_sub(v57);
    let mut v60: u32 = v53.wrapping_add(1958032640u32);
    let mut v61: u32 = v60 ^ 1958032640u32;
    let mut v62: u64 = v61 as u64;
    let mut v63: u32 = v61 << 1 as u64;
    let mut v64: u32 = v63 & 1127422464u32;
    let mut v65: u32 = v61.wrapping_add(563711304u32);
    let mut v66: u32 = v65.wrapping_sub(v64);
    let mut v67: u32 = v59 ^ 2078827976u32;
    let mut v68: u32 = v66 ^ 563711304u32;
    let mut v69: u32 = v67 | v68;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 1326544504u32;
    let mut v72: u32 = v69.wrapping_add(663272252u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v75: u64 = prefix_read_sized::<8>(ctx, v74);
    let mut v76: u32 = v75 as u32;
    let mut v77: u32 = v76 ^ 50u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 296u32;
    let mut v80: u32 = v77.wrapping_add(1987198356u32);
    let mut v81: u32 = v80.wrapping_sub(v79);
    let mut v82: u32 = v73 ^ 663272252u32;
    let mut v83: u32 = v81 ^ 1987198356u32;
    let mut v84: u32 = v82 | v83;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 1077928u32;
    let mut v87: u32 = v84.wrapping_sub(v86);
    let mut v88: u32 = v87 << 8 as u64;
    let mut v89: u32 = v88.wrapping_add(2285458432u32);
    let mut v90: u32 = v89 ^ 2285458432u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 2215757312u32;
    let mut v93: u32 = v90.wrapping_add(1107878736u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v94 ^ 1107878736u32;
    let mut v96: u32 = v41 ^ 1501514767u32;
    let mut v97: u32 = v95 | v96;
    let mut v98: u64 = v97 as u64;
    let mut v99: u32 = v97 << 1 as u64;
    let mut v100: u64 = v99 as u64;
    let mut v101: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u32 = v102 as u32;
    let mut v104: u32 = v103 ^ 50u32;
    let mut v105: u32 = v104 << 1 as u64;
    let mut v106: u32 = v105 & 65466u32;
    let mut v107: u32 = v104.wrapping_sub(v106);
    let mut v108: u32 = v107 << 16 as u64;
    let mut v109: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v110: u64 = prefix_read_sized::<8>(ctx, v109);
    let mut v111: u32 = v110 as u32;
    let mut v112: u32 = v111 ^ 50u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 304u32;
    let mut v115: u32 = v112.wrapping_sub(v114);
    let mut v116: u32 = v115 << 8 as u64;
    let mut v117: u32 = v108.wrapping_add(3520921600u32);
    let mut v118: u32 = v117 ^ 3520921600u32;
    let mut v119: u32 = v118 << 1 as u64;
    let mut v120: u32 = v119 & 1627258880u32;
    let mut v121: u32 = v118.wrapping_add(813640269u32);
    let mut v122: u32 = v121.wrapping_sub(v120);
    let mut v123: u32 = v116.wrapping_add(1487050752u32);
    let mut v124: u32 = v123 ^ 1487050752u32;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 2378827776u32;
    let mut v127: u32 = v124.wrapping_add(1189414125u32);
    let mut v128: u32 = v127.wrapping_sub(v126);
    let mut v129: u32 = v122 ^ 813640269u32;
    let mut v130: u32 = v128 ^ 1189414125u32;
    let mut v131: u32 = v130 | v129;
    let mut v132: u32 = v131 << 1 as u64;
    let mut v133: u32 = v132 & 3622670724u32;
    let mut v134: u32 = v131.wrapping_add(1811335362u32);
    let mut v135: u32 = v134.wrapping_sub(v133);
    let mut v136: u32 = v1 as u32;
    let mut v137: u32 = v136 ^ 50u32;
    let mut v138: u64 = v137 as u64;
    let mut v139: u32 = v137 << 1 as u64;
    let mut v140: u32 = v139 & 4u32;
    let mut v141: u32 = v137.wrapping_add(814014722u32);
    let mut v142: u32 = v141.wrapping_sub(v140);
    let mut v143: u32 = v135 ^ 1811335362u32;
    let mut v144: u32 = v142 ^ 814014722u32;
    let mut v145: u32 = v143 | v144;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 5289570u32;
    let mut v148: u32 = v145.wrapping_sub(v147);
    let mut v149: u32 = v148 << 8 as u64;
    let mut v150: u32 = v149.wrapping_add(677064960u32);
    let mut v151: u32 = v150 ^ 677064960u32;
    let mut v152: u32 = v151 << 1 as u64;
    let mut v153: u32 = v152 & 3880813056u32;
    let mut v154: u32 = v151.wrapping_add(1940406595u32);
    let mut v155: u32 = v154.wrapping_sub(v153);
    let mut v156: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v157 & (4294967295 as u64);
    let mut v159: u64 = v158 ^ (50 as u64);
    let mut v160: u64 = v157 << 1 as u64;
    let mut v161: u64 = v160 & (266 as u64);
    let mut v162: u64 = v159.wrapping_sub(v161);
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = v163.wrapping_add(546475909u32);
    let mut v165: u32 = v155 ^ 1940406595u32;
    let mut v166: u32 = v164 ^ 546475909u32;
    let mut v167: u32 = v165 | v166;
    let mut v168: u64 = v167 as u64;
    let mut v169: u32 = v167 << 1 as u64;
    let mut v170: u64 = v169 as u64;
    let mut v171: u64 = v6 << 32 as u64;
    let mut v172: u64 = (v171 as i64 >> 30 as u64)
        as u64;
    let mut v173: u64 = v16.wrapping_add(v172);
    let mut v174: u64 = prefix_read_sized::<4>(ctx, v173);
    let mut v175: u64 = v174 << 32 as u64;
    let mut v176: u64 = (v175 as i64 >> 32 as u64)
        as u64;
    let mut v177: u64 = p1
        .wrapping_add(2930893 as u64);
    let mut v178: u64 = v176.wrapping_add(v177);
    let mut v179: u8 = ((v178 < v177) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v180: u64 = (18446744073706620722 as u64)
        .wrapping_sub(p1);
    let mut v181: u64 = v180 ^ v176;
    let mut v182: u64 = v178 ^ v177;
    let mut v183: u64 = v182 & v181;
    let mut v184: u8 = ((v178 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v185: u8 = v178 as u8;
    let mut v186: u8 = (v185 as u64 >> 4 as u64)
        as u8;
    let mut v187: u8 = v186 ^ v185;
    let mut v188: u8 = (v187 as u64 >> 2 as u64)
        as u8;
    let mut v189: u8 = v188 ^ v187;
    let mut v190: u8 = (v189 as u64 >> 1 as u64)
        as u8;
    let mut v191: u8 = v190 ^ v189;
    let mut v192: u64 = p1
        .wrapping_add(2931488 as u64);
    let mut v193: u64 = v178.wrapping_sub(p1);
    *p0 = 1681883393 as u64;
    *v0 = v138;
    *v2 = v178;
    *v3 = v159;
    *v4 = v25;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = 2859588109 as u64;
    *v12 = v192;
    *v13 = v62;
    *v15 = v16;
    *v17 = v100;
    *v19 = v170;
    *v20 = v168;
    *v21 = v98;
    let mut v210: u8 = v191 << 2 as u64;
    let mut v211: u8 = v210 & 4u8;
    let mut v212: u8 = v179;
    let mut v213: u8 = v211 | v212;
    let mut v214: u8 = v213 ^ 4u8;
    let mut v215: u64 = v214 as u64;
    let mut v216: u64 = (if v184 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v217: u64 = v178 >> 56 as u64;
    let mut v218: u64 = v217 & (128 as u64);
    let mut v219: u64 = v183 >> 52 as u64;
    let mut v220: u64 = v219 & (2048 as u64);
    let mut v221: u64 = v218 | v216;
    let mut v222: u64 = v221 | v220;
    let mut v223: u64 = v222 | v215;
    *v22 = v223;
    *v23 = 2245 as u64;
    return v193;
}
pub(crate) unsafe fn temari_spc_key_setup_2cbb20(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v5 & (4294967295 as u64);
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v29.wrapping_mul(5621u32);
    let mut v31: u64 = v0.wrapping_add(1 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u32 = v29.wrapping_mul(6419u32);
    let mut v34: u64 = v0 & (4294967040 as u64);
    let mut v35: u8 = ((v34 == (1681883392 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v36: u8 = ((v35 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = (if v35 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v39: u64 = v5.wrapping_add(v37);
    let mut v40: u64 = v39.wrapping_add(v38);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u32 = v33.wrapping_add(1574498475u32);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v43
        .wrapping_mul(125400505 as u64);
    let mut v45: u64 = v44 >> 40 as u64;
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46.wrapping_mul(4294958528u32);
    let mut v48: u32 = v47.wrapping_add(v42);
    let mut v49: u64 = v48 as u64;
    let mut v50: u32 = v30.wrapping_add(3660118184u32);
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v12.wrapping_mul(v51);
    let mut v53: u64 = v52 >> 44 as u64;
    let mut v54: u32 = v53 as u32;
    let mut v55: u32 = v54.wrapping_mul(4294961144u32);
    let mut v56: u32 = v55.wrapping_add(v50);
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v49 << 2 as u64;
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64.wrapping_add(v57);
    let mut v66: u64 = v62 & (255 as u64);
    let mut v67: u64 = v66 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v65, v67);
    let mut v69: u64 = v35 as u64;
    let mut v70: u64 = v5.wrapping_add(v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v17.wrapping_add(v72);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = (v75 as i64 >> 32 as u64)
        as u64;
    let mut v77: u64 = v76.wrapping_add(v14);
    let mut v78: u8 = ((v77 < v76) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v79: u64 = v14 ^ v76;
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
    *p0 = v32;
    *v1 = v57;
    *v2 = v77;
    *v3 = v64;
    *v4 = v41;
    *v6 = v28;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v32;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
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
    *v26 = v120;
    *v27 = 2245 as u64;
    let mut v123: u64 = v77.wrapping_sub(p1);
    return v123;
}
pub(crate) unsafe fn temari_spc_key_setup_2cbba9(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v27
        .wrapping_add(26707790 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709540696 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v25
        .wrapping_add(1942327047 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709540640 as u64);
    prefix_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = v21 & (53415580 as u64);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709550888 as u64);
    prefix_write_sized::<4>(ctx, v39, v38);
    let mut v41: u64 = v23 & (3884654094 as u64);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709550656 as u64);
    prefix_write_sized::<4>(ctx, v42, v41);
    let mut v44: u64 = v6 << 32 as u64;
    let mut v45: u64 = v6.wrapping_add(1 as u64);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v19.wrapping_add(v49);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = p1
        .wrapping_add(2931625 as u64);
    let mut v55: u64 = v53.wrapping_add(v54);
    let mut v56: u8 = ((v55 < v54) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v57: u64 = (18446744073706619990 as u64)
        .wrapping_sub(p1);
    let mut v58: u64 = v57 ^ v53;
    let mut v59: u64 = v55 ^ v54;
    let mut v60: u64 = v59 & v58;
    let mut v61: u8 = ((v55 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = v55 as u8;
    let mut v63: u8 = (v62 as u64 >> 4 as u64) as u8;
    let mut v64: u8 = v63 ^ v62;
    let mut v65: u8 = (v64 as u64 >> 2 as u64) as u8;
    let mut v66: u8 = v65 ^ v64;
    let mut v67: u8 = (v66 as u64 >> 1 as u64) as u8;
    let mut v68: u8 = v67 ^ v66;
    let mut v69: u64 = v55.wrapping_sub(p1);
    *p0 = v53;
    *v0 = v1;
    *v2 = v55;
    *v3 = v4;
    *v5 = v46;
    *v7 = 1554082124 as u64;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v38;
    *v22 = v41;
    *v24 = v35;
    *v26 = v31;
    let mut v86: u8 = v68 << 2 as u64;
    let mut v87: u8 = v86 & 4u8;
    let mut v88: u8 = v56;
    let mut v89: u8 = v87 | v88;
    let mut v90: u8 = v89 ^ 4u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v61 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v55 >> 56 as u64;
    let mut v94: u64 = v93 & (128 as u64);
    let mut v95: u64 = v60 >> 52 as u64;
    let mut v96: u64 = v95 & (2048 as u64);
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v28 = v99;
    *v29 = 2245 as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2cbc10(ctx: *mut super::prefix_context, 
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
        .wrapping_add(1446 as u64);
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
    return 2931744 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cbc20(ctx: *mut super::prefix_context, 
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
    let mut v38: u64 = v6 & (4294967295 as u64);
    let mut v39: u8 = ((v38 == (1554082379 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u64 = v6.wrapping_add(1 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v43: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v44: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v45: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v46: u64 = (if v39 as i32 != 0 {
        4294967294 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v47: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v39 as u64;
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u64 = v48.wrapping_add(v46);
    let mut v52: u64 = v51 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v52);
    let mut v54: u64 = v50 << 32 as u64;
    let mut v55: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v56: u64 = (v54 as i64 >> 30 as u64)
        as u64;
    let mut v57: u64 = v55.wrapping_add(v56);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 << 32 as u64;
    let mut v60: u64 = (v59 as i64 >> 32 as u64)
        as u64;
    let mut v61: u64 = p1
        .wrapping_add(2931832 as u64);
    let mut v62: u64 = v60.wrapping_add(v61);
    let mut v63: u8 = ((v62 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v64: u64 = (18446744073706619783 as u64)
        .wrapping_sub(p1);
    let mut v65: u64 = v64 ^ v60;
    let mut v66: u64 = v62 ^ v60;
    let mut v67: u64 = v66 & v65;
    let mut v68: u8 = ((v62 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v69: u8 = v62 as u8;
    let mut v70: u8 = (v69 as u64 >> 4 as u64) as u8;
    let mut v71: u8 = v70 ^ v69;
    let mut v72: u8 = (v71 as u64 >> 2 as u64) as u8;
    let mut v73: u8 = v72 ^ v71;
    let mut v74: u8 = (v73 as u64 >> 1 as u64) as u8;
    let mut v75: u8 = v74 ^ v73;
    *p0 = v0;
    *v1 = v2;
    *v3 = v62;
    *v45 = v61;
    *v44 = v52;
    *v5 = v41;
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
    let mut v92: u8 = v75 << 2 as u64;
    let mut v93: u8 = v92 & 4u8;
    let mut v94: u8 = v63;
    let mut v95: u8 = v93 | v94;
    let mut v96: u8 = v95 ^ 4u8;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = (if v68 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v99: u64 = v62 >> 56 as u64;
    let mut v100: u64 = v99 & (128 as u64);
    let mut v101: u64 = v67 >> 52 as u64;
    let mut v102: u64 = v101 & (2048 as u64);
    let mut v103: u64 = v100 | v98;
    let mut v104: u64 = v103 | v102;
    let mut v105: u64 = v104 | v97;
    *v43 = v105;
    *v42 = 2245 as u64;
    let mut v108: u64 = v62.wrapping_sub(p1);
    return v108;
}
pub(crate) unsafe fn temari_spc_key_setup_2cbc78(ctx: *mut super::prefix_context, 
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
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: u32 = v1 as u32;
    let mut v7: u32 = v6.wrapping_mul(5621u32);
    let mut v8: u64 = v3
        .wrapping_add(18446744073709551464 as u64);
    let mut v9: u64 = v1 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v8, v9);
    let mut v11: u32 = v6.wrapping_mul(6419u32);
    let mut v12: u32 = v7.wrapping_add(494054920u32);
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
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24 & 255u32;
    let mut v26: u32 = v25 ^ 3917475525u32;
    let mut v27: u32 = v24 << 1 as u64;
    let mut v28: u32 = v27 & 494u32;
    let mut v29: u32 = v28 ^ 100u32;
    let mut v30: u32 = v29.wrapping_add(v26);
    let mut v31: u32 = v30.wrapping_mul(5621u32);
    let mut v32: u32 = v11.wrapping_add(1592090650u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 40 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294958528u32);
    let mut v38: u32 = v37.wrapping_add(v32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u32 = v31.wrapping_add(185994835u32);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v41
        .wrapping_mul(2859588109 as u64);
    let mut v43: u64 = v42 >> 44 as u64;
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44.wrapping_mul(4294961144u32);
    let mut v46: u32 = v45.wrapping_add(v40);
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v21.wrapping_add(v47);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v39 << 2 as u64;
    let mut v53: u64 = v52.wrapping_add(v51);
    prefix_write_sized::<4>(ctx, v53, 1307565876 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v56: u64 = v3
        .wrapping_add(18446744073709551456 as u64);
    let mut v57: u64 = v49 & (255 as u64);
    let mut v58: u64 = v57 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v56, v58);
    let mut v60: u64 = v3
        .wrapping_add(18446744073709551552 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(6122 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v3
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v55
        .wrapping_add(1017 as u64);
    let mut v68: u64 = prefix_read_sized::<1>(ctx, v67);
    let mut v69: u64 = v68 & (255 as u64);
    let mut v70: u64 = v3
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<8>(ctx, v70, v69);
    let mut v72: u64 = v3
        .wrapping_add(18446744073709551536 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v73
        .wrapping_add(2625 as u64);
    let mut v75: u64 = prefix_read_sized::<1>(ctx, v74);
    let mut v76: u64 = v75 & (255 as u64);
    let mut v77: u64 = v3
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u64 = v3
        .wrapping_add(18446744073709551520 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v80
        .wrapping_add(2754 as u64);
    let mut v82: u64 = prefix_read_sized::<1>(ctx, v81);
    let mut v83: u64 = v82 & (255 as u64);
    let mut v84: u64 = v3
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v84, v83);
    let mut v86: u64 = v55
        .wrapping_add(5371 as u64);
    let mut v87: u64 = prefix_read_sized::<1>(ctx, v86);
    let mut v88: u64 = v87 & (255 as u64);
    let mut v89: u64 = v3
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v89, v88);
    let mut v91: u64 = v55
        .wrapping_add(539 as u64);
    let mut v92: u64 = prefix_read_sized::<1>(ctx, v91);
    let mut v93: u64 = v92 & (255 as u64);
    let mut v94: u64 = v3
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<8>(ctx, v94, v93);
    let mut v96: u64 = v55
        .wrapping_add(4203 as u64);
    let mut v97: u64 = prefix_read_sized::<1>(ctx, v96);
    let mut v98: u64 = v97 & (255 as u64);
    let mut v99: u64 = v3
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<8>(ctx, v99, v98);
    let mut v101: u64 = v73
        .wrapping_add(4423 as u64);
    let mut v102: u64 = prefix_read_sized::<1>(ctx, v101);
    let mut v103: u64 = v102 & (255 as u64);
    let mut v104: u64 = v3
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<8>(ctx, v104, v103);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v107: u64 = v106.wrapping_add(v52);
    let mut v108: u64 = prefix_read_sized::<1>(ctx, v107);
    let mut v109: u64 = v3
        .wrapping_add(18446744073709551472 as u64);
    let mut v110: u64 = prefix_read_sized::<8>(ctx, v109);
    let mut v111: u64 = v110
        .wrapping_add(5576 as u64);
    let mut v112: u64 = prefix_read_sized::<1>(ctx, v111);
    let mut v113: u64 = v112 & (255 as u64);
    let mut v114: u64 = v3
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, v114, v113);
    let mut v116: u64 = v3
        .wrapping_add(18446744073709551544 as u64);
    let mut v117: u64 = prefix_read_sized::<8>(ctx, v116);
    let mut v118: u64 = v117
        .wrapping_add(941 as u64);
    let mut v119: u64 = prefix_read_sized::<1>(ctx, v118);
    let mut v120: u64 = v119 & (255 as u64);
    let mut v121: u64 = v3
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v121, v120);
    let mut v123: u64 = v61
        .wrapping_add(5485 as u64);
    let mut v124: u64 = prefix_read_sized::<1>(ctx, v123);
    let mut v125: u64 = v124 & (255 as u64);
    let mut v126: u64 = v3
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v126, v125);
    let mut v128: u64 = v3
        .wrapping_add(18446744073709551440 as u64);
    let mut v129: u64 = prefix_read_sized::<8>(ctx, v128);
    let mut v130: u64 = v129
        .wrapping_add(3892 as u64);
    let mut v131: u64 = prefix_read_sized::<1>(ctx, v130);
    let mut v132: u64 = v131 & (255 as u64);
    let mut v133: u64 = v3
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v133, v132);
    let mut v135: u64 = v3
        .wrapping_add(18446744073709551496 as u64);
    let mut v136: u64 = prefix_read_sized::<8>(ctx, v135);
    let mut v137: u64 = v136
        .wrapping_add(2921 as u64);
    let mut v138: u64 = prefix_read_sized::<1>(ctx, v137);
    let mut v139: u64 = v138 & (255 as u64);
    let mut v140: u64 = v3
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<4>(ctx, v140, v139);
    let mut v142: u64 = v61
        .wrapping_add(2792 as u64);
    let mut v143: u64 = prefix_read_sized::<1>(ctx, v142);
    let mut v144: u64 = v143 & (255 as u64);
    let mut v145: u64 = v3
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<8>(ctx, v145, v144);
    let mut v147: u64 = v3
        .wrapping_add(18446744073709551528 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v148
        .wrapping_add(266 as u64);
    let mut v150: u64 = prefix_read_sized::<1>(ctx, v149);
    let mut v151: u64 = v150 & (255 as u64);
    let mut v152: u64 = v3
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<4>(ctx, v152, v151);
    let mut v154: u64 = v3
        .wrapping_add(18446744073709551416 as u64);
    let mut v155: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v156: u64 = v155
        .wrapping_add(4529 as u64);
    let mut v157: u64 = prefix_read_sized::<1>(ctx, v156);
    let mut v158: u64 = v157 & (255 as u64);
    let mut v159: u64 = v3
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v159, v158);
    let mut v161: u64 = v80
        .wrapping_add(4385 as u64);
    let mut v162: u64 = prefix_read_sized::<1>(ctx, v161);
    let mut v163: u64 = v162 & (255 as u64);
    let mut v164: u64 = v3
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v164, v163);
    let mut v166: u64 = v55
        .wrapping_add(5667 as u64);
    let mut v167: u64 = prefix_read_sized::<1>(ctx, v166);
    let mut v168: u64 = v167 & (255 as u64);
    let mut v169: u64 = v3
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v169, v168);
    let mut v171: u64 = v55
        .wrapping_add(501 as u64);
    let mut v172: u64 = prefix_read_sized::<1>(ctx, v171);
    let mut v173: u64 = v172 & (255 as u64);
    let mut v174: u64 = v3
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v174, v173);
    let mut v176: u64 = v55
        .wrapping_add(3983 as u64);
    let mut v177: u64 = prefix_read_sized::<1>(ctx, v176);
    let mut v178: u64 = v177 & (255 as u64);
    let mut v179: u64 = v3
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v179, v178);
    let mut v181: u64 = v129
        .wrapping_add(2701 as u64);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u64 = v182 & (255 as u64);
    let mut v184: u64 = v3
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v184, v183);
    let mut v186: u64 = v110
        .wrapping_add(1123 as u64);
    let mut v187: u64 = prefix_read_sized::<1>(ctx, v186);
    let mut v188: u64 = v187 & (255 as u64);
    let mut v189: u64 = v3
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v189, v188);
    let mut v191: u64 = v55
        .wrapping_add(1434 as u64);
    let mut v192: u64 = prefix_read_sized::<1>(ctx, v191);
    let mut v193: u64 = v192 & (255 as u64);
    let mut v194: u64 = v3
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v194, v193);
    let mut v196: u64 = v55
        .wrapping_add(4400 as u64);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v196);
    let mut v198: u64 = v197 & (255 as u64);
    let mut v199: u64 = v3
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, v199, v198);
    let mut v201: u64 = v80
        .wrapping_add(1988 as u64);
    let mut v202: u64 = prefix_read_sized::<1>(ctx, v201);
    let mut v203: u64 = v202 & (255 as u64);
    let mut v204: u64 = v3
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<8>(ctx, v204, v203);
    let mut v206: u64 = v61
        .wrapping_add(1859 as u64);
    let mut v207: u64 = prefix_read_sized::<1>(ctx, v206);
    let mut v208: u64 = v207 & (255 as u64);
    let mut v209: u64 = v3
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v209, v208);
    let mut v211: u64 = v55
        .wrapping_add(2003 as u64);
    let mut v212: u64 = prefix_read_sized::<1>(ctx, v211);
    let mut v213: u64 = v212 & (255 as u64);
    let mut v214: u64 = v3
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v214, v213);
    let mut v216: u64 = v110
        .wrapping_add(3194 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u64 = v217 & (255 as u64);
    let mut v219: u64 = v3
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v219, v218);
    let mut v221: u64 = v61
        .wrapping_add(812 as u64);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v221);
    let mut v223: u64 = v222 & (255 as u64);
    let mut v224: u64 = v3
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v224, v223);
    let mut v226: u64 = v110
        .wrapping_add(3998 as u64);
    let mut v227: u64 = prefix_read_sized::<1>(ctx, v226);
    let mut v228: u64 = v227 & (255 as u64);
    let mut v229: u64 = v3
        .wrapping_add(18446744073709550880 as u64);
    prefix_write_sized::<8>(ctx, v229, v228);
    let mut v231: u64 = v61
        .wrapping_add(3103 as u64);
    let mut v232: u64 = prefix_read_sized::<1>(ctx, v231);
    let mut v233: u64 = v232 & (255 as u64);
    let mut v234: u64 = v3
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v234, v233);
    let mut v236: u64 = v61
        .wrapping_add(615 as u64);
    let mut v237: u64 = prefix_read_sized::<1>(ctx, v236);
    let mut v238: u64 = v237 & (255 as u64);
    let mut v239: u64 = v3
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v239, v238);
    let mut v241: u64 = v110
        .wrapping_add(2974 as u64);
    let mut v242: u64 = prefix_read_sized::<1>(ctx, v241);
    let mut v243: u64 = v242 & (255 as u64);
    let mut v244: u64 = v3
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v244, v243);
    let mut v246: u64 = v3
        .wrapping_add(18446744073709551384 as u64);
    let mut v247: u64 = prefix_read_sized::<8>(ctx, v246);
    let mut v248: u64 = v247
        .wrapping_add(1328 as u64);
    let mut v249: u64 = prefix_read_sized::<1>(ctx, v248);
    let mut v250: u64 = v249 & (255 as u64);
    let mut v251: u64 = v3
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v251, v250);
    let mut v253: u64 = v148
        .wrapping_add(3725 as u64);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u64 = v254 & (255 as u64);
    let mut v256: u64 = v3
        .wrapping_add(18446744073709551008 as u64);
    prefix_write_sized::<8>(ctx, v256, v255);
    let mut v258: u64 = v73
        .wrapping_add(3634 as u64);
    let mut v259: u64 = prefix_read_sized::<1>(ctx, v258);
    let mut v260: u64 = v259 & (255 as u64);
    let mut v261: u64 = v3
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v261, v260);
    let mut v263: u64 = v117
        .wrapping_add(1525 as u64);
    let mut v264: u64 = prefix_read_sized::<1>(ctx, v263);
    let mut v265: u64 = v264 & (255 as u64);
    let mut v266: u64 = v3
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v266, v265);
    let mut v268: u64 = v148
        .wrapping_add(1146 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u64 = v269 & (255 as u64);
    let mut v271: u64 = v3
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<8>(ctx, v271, v270);
    let mut v273: u64 = v117
        .wrapping_add(61 as u64);
    let mut v274: u64 = prefix_read_sized::<1>(ctx, v273);
    let mut v275: u64 = v274 & (255 as u64);
    let mut v276: u64 = v3
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<8>(ctx, v276, v275);
    let mut v278: u64 = v61
        .wrapping_add(3763 as u64);
    let mut v279: u64 = prefix_read_sized::<1>(ctx, v278);
    let mut v280: u64 = v279 & (255 as u64);
    let mut v281: u64 = v3
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v281, v280);
    let mut v283: u64 = v55
        .wrapping_add(5280 as u64);
    let mut v284: u64 = prefix_read_sized::<1>(ctx, v283);
    let mut v285: u64 = v284 & (255 as u64);
    let mut v286: u64 = v3
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<8>(ctx, v286, v285);
    let mut v288: u64 = v61
        .wrapping_add(3414 as u64);
    let mut v289: u64 = prefix_read_sized::<1>(ctx, v288);
    let mut v290: u64 = v289 & (255 as u64);
    let mut v291: u64 = v3
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<8>(ctx, v291, v290);
    let mut v293: u64 = v55
        .wrapping_add(6069 as u64);
    let mut v294: u64 = prefix_read_sized::<1>(ctx, v293);
    let mut v295: u64 = v294 & (255 as u64);
    let mut v296: u64 = v3
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<8>(ctx, v296, v295);
    let mut v298: u64 = v61
        .wrapping_add(3505 as u64);
    let mut v299: u64 = prefix_read_sized::<1>(ctx, v298);
    let mut v300: u64 = v299 & (255 as u64);
    let mut v301: u64 = v3
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<8>(ctx, v301, v300);
    let mut v303: u64 = v148
        .wrapping_add(592 as u64);
    let mut v304: u64 = prefix_read_sized::<1>(ctx, v303);
    let mut v305: u64 = v304 & (255 as u64);
    let mut v306: u64 = v3
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<8>(ctx, v306, v305);
    let mut v308: u64 = v110
        .wrapping_add(5045 as u64);
    let mut v309: u64 = prefix_read_sized::<1>(ctx, v308);
    let mut v310: u64 = v309 & (255 as u64);
    let mut v311: u64 = v3
        .wrapping_add(18446744073709550896 as u64);
    prefix_write_sized::<8>(ctx, v311, v310);
    let mut v313: u64 = v3
        .wrapping_add(18446744073709551280 as u64);
    let mut v314: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v315: u64 = v314
        .wrapping_add(759 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u64 = v316 & (255 as u64);
    let mut v318: u64 = v3
        .wrapping_add(18446744073709550992 as u64);
    prefix_write_sized::<8>(ctx, v318, v317);
    let mut v320: u64 = v129
        .wrapping_add(4165 as u64);
    let mut v321: u64 = prefix_read_sized::<1>(ctx, v320);
    let mut v322: u64 = v321 & (255 as u64);
    let mut v323: u64 = v3
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<8>(ctx, v323, v322);
    let mut v325: u64 = v110
        .wrapping_add(2261 as u64);
    let mut v326: u64 = prefix_read_sized::<1>(ctx, v325);
    let mut v327: u64 = v326 & (255 as u64);
    let mut v328: u64 = v3
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<8>(ctx, v328, v327);
    let mut v330: u64 = v80
        .wrapping_add(5333 as u64);
    let mut v331: u64 = prefix_read_sized::<1>(ctx, v330);
    let mut v332: u64 = v331 & (255 as u64);
    let mut v333: u64 = v3
        .wrapping_add(18446744073709550800 as u64);
    prefix_write_sized::<8>(ctx, v333, v332);
    let mut v335: u64 = v55
        .wrapping_add(3338 as u64);
    let mut v336: u64 = prefix_read_sized::<1>(ctx, v335);
    let mut v337: u64 = v336 & (255 as u64);
    let mut v338: u64 = v3
        .wrapping_add(18446744073709550952 as u64);
    prefix_write_sized::<8>(ctx, v338, v337);
    let mut v340: u64 = v61
        .wrapping_add(4711 as u64);
    let mut v341: u64 = prefix_read_sized::<1>(ctx, v340);
    let mut v342: u64 = v341 & (255 as u64);
    let mut v343: u64 = v3
        .wrapping_add(18446744073709550864 as u64);
    prefix_write_sized::<8>(ctx, v343, v342);
    let mut v345: u64 = v117
        .wrapping_add(1601 as u64);
    let mut v346: u64 = prefix_read_sized::<1>(ctx, v345);
    let mut v347: u64 = v117
        .wrapping_add(6016 as u64);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u64 = v55
        .wrapping_add(4840 as u64);
    let mut v350: u64 = prefix_read_sized::<1>(ctx, v349);
    let mut v351: u64 = v61
        .wrapping_add(4825 as u64);
    let mut v352: u64 = prefix_read_sized::<1>(ctx, v351);
    let mut v353: u64 = v3
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v353, v55);
    let mut v355: u8 = v49 as u8;
    let mut v356: u8 = v355 & 1u8;
    let mut v357: u64 = v352 & (255 as u64);
    let mut v358: u64 = v350 & (255 as u64);
    let mut v359: u64 = v348 & (255 as u64);
    let mut v360: u64 = v346 & (255 as u64);
    let mut v361: u64 = v108 & (255 as u64);
    let mut v362: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v363: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v364: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v365: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v366: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v367: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v368: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v369: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v370: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v371: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v372: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v373: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v374: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v375: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v359;
    *v375 = v357;
    *v374 = v322;
    *v373 = v117;
    *v372 = v61;
    *v0 = v129;
    *v2 = v3;
    *v4 = v5;
    *v371 = v39;
    *v370 = v73;
    *v369 = v360;
    *v368 = v55;
    *v367 = v57;
    *v366 = v51;
    *v365 = v361;
    *v364 = v358;
    let mut v392: u8 = v356.wrapping_mul(68u8);
    let mut v393: u8 = v392 ^ 68u8;
    let mut v394: u64 = v393 as u64;
    *v363 = v394;
    *v362 = 2245 as u64;
    let mut v397: u8 = ((v356 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v398: u64 = (if v397 as i32 != 0 {
        2932880 as u64
    } else {
        2932863 as u64
    }) as u64;
    return v398;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc07f(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = v22
        .wrapping_add(5163 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u64 = v34 ^ v28;
    let mut v36: u8 = v35 as u8;
    let mut v37: u8 = v36 ^ 11u8;
    let mut v38: u8 = ((v36 as i32
        == 11 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = (v36 as u64 >> 4 as u64) as u8;
    let mut v40: u8 = v37 ^ v39;
    let mut v41: u8 = (v40 as u64 >> 2 as u64) as u8;
    let mut v42: u8 = v41 ^ v40;
    let mut v43: u8 = (v42 as u64 >> 1 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u64 = v28
        & (18446744073709551360 as u64);
    let mut v46: u64 = v37 as u64;
    let mut v47: u64 = v45 | v46;
    *p0 = v0;
    *v1 = v2;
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
    *v27 = v47;
    *v29 = v30;
    let mut v64: u8 = v44 << 2 as u64;
    let mut v65: u8 = v64 & 4u8;
    let mut v66: u8 = v65 ^ 4u8;
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = (if v38 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v69: u64 = v35 & (128 as u64);
    let mut v70: u64 = v68 | v69;
    let mut v71: u64 = v70 | v67;
    *v31 = v71;
    *v32 = 2245 as u64;
    return 2932884 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc090(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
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
    return 2932884 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc094(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v22 as u32;
    let mut v26: u32 = v25 & 255u32;
    let mut v27: u32 = v26 ^ 13u32;
    let mut v28: u32 = v27 << 1 as u64;
    let mut v29: u32 = v28 & 104u32;
    let mut v30: u32 = 0u32.wrapping_sub(v29);
    let mut v31: u32 = v27.wrapping_add(1307565876u32);
    let mut v32: u32 = v31.wrapping_sub(v29);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v10 << 2 as u64;
    let mut v35: u64 = v20.wrapping_add(v34);
    prefix_write_sized::<4>(ctx, v35, v33);
    let mut v37: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38.wrapping_add(v34);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v42 & (2 as u64);
    let mut v44: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u64 = v42 & (255 as u64);
    let mut v46: u64 = v40 & (255 as u64);
    let mut v47: u64 = v30 as u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v52: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v52 = v46;
    *v51 = v45;
    *v50 = v47;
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
    let mut v69: u64 = (if v44 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v69;
    *v48 = 2245 as u64;
    let mut v72: u64 = (if v44 as i32 != 0 {
        2932960 as u64
    } else {
        2932939 as u64
    }) as u64;
    return v72;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc0cb(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4632 as u64);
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
    return 2932963 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc0e0(ctx: *mut super::prefix_context, 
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
    return 2932963 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc0e3(ctx: *mut super::prefix_context, 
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
    let mut v35: u64 = v14 << 2 as u64;
    let mut v36: u64 = v22.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v20 & (4294967044 as u64);
    let mut v43: u8 = v42 as u8;
    let mut v44: u64 = v42 << 1 as u64;
    let mut v45: u8 = v44 as u8;
    let mut v46: u8 = v43.wrapping_sub(v45);
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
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
    let mut v55: u64 = v44 & (4294966792 as u64);
    let mut v56: u64 = v41 & (255 as u64);
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v56;
    *v5 = v6;
    *v60 = v42;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v59 = v55;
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
        2933056 as u64
    } else {
        2933025 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc121(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4101 as u64);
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
    return 2933059 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc140(ctx: *mut super::prefix_context, 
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
    return 2933059 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc143(ctx: *mut super::prefix_context, 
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
    let mut v42: u64 = v20 & (4294967048 as u64);
    let mut v43: u8 = v42 as u8;
    let mut v44: u64 = v42 << 1 as u64;
    let mut v45: u8 = v44 as u8;
    let mut v46: u8 = v43.wrapping_sub(v45);
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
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
    let mut v55: u64 = v44 & (4294966800 as u64);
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
        2933136 as u64
    } else {
        2933116 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2cc17c(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3570 as u64);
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
    return 2933139 as u64;
}
