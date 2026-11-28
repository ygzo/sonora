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
pub(crate) unsafe fn temari_spc_key_setup_2c1c1b(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v20
        .wrapping_add(4294967293 as u64);
    let mut v28: u64 = v27 & (4294967295 as u64);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709550152 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709551328 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32 ^ v30;
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v29, v34);
    let mut v36: u64 = v20 << 32 as u64;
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
        .wrapping_add(2875178 as u64);
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u8 = ((v44 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v46: u64 = (18446744073706676437 as u64)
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
        .wrapping_add(2890848 as u64);
    let mut v59: u64 = v44.wrapping_sub(p1);
    *p0 = v34;
    *v0 = v1;
    *v2 = 96040931 as u64;
    *v3 = v37;
    *v4 = v44;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v58;
    *v12 = v13;
    *v14 = v28;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v76: u8 = v57 << 2 as u64;
    let mut v77: u8 = v76 & 4u8;
    let mut v78: u8 = v45;
    let mut v79: u8 = v77 | v78;
    let mut v80: u8 = v79 ^ 4u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v50 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v44 >> 56 as u64;
    let mut v84: u64 = v83 & (128 as u64);
    let mut v85: u64 = v49 >> 52 as u64;
    let mut v86: u64 = v85 & (2048 as u64);
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v25 = v89;
    *v26 = 2245 as u64;
    return v59;
}
pub(crate) unsafe fn temari_spc_key_setup_2c1c60(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_mul(5621u32);
    let mut v26: u32 = v25.wrapping_add(1346000005u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v11.wrapping_mul(v27);
    let mut v29: u64 = v28 >> 44 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294961144u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35.wrapping_add(v33);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38 & 255u32;
    let mut v40: u32 = v24.wrapping_mul(6419u32);
    let mut v41: u32 = v40.wrapping_add(1991847482u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v42
        .wrapping_mul(125400505 as u64);
    let mut v44: u64 = v43 >> 40 as u64;
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_mul(4294958528u32);
    let mut v47: u32 = v46.wrapping_add(v41);
    let mut v48: u64 = v47 as u64;
    let mut v49: u32 = v39 ^ 50u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 104u32;
    let mut v52: u32 = v49.wrapping_add(1307565876u32);
    let mut v53: u32 = v52.wrapping_sub(v51);
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v48 << 2 as u64;
    let mut v58: u64 = v56.wrapping_add(v57);
    prefix_write_sized::<4>(ctx, v58, v54);
    let mut v60: u64 = v1 & (4294967295 as u64);
    let mut v61: u8 = ((v60 == (96041186 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u64 = v1.wrapping_add(1 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u32 = v13 as u32;
    let mut v65: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v66: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v67: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v68: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v69: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v70: u64 = (if v61 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v71: u64 = v13.wrapping_add(v70);
    let mut v72: u64 = v71 & (4294967295 as u64);
    let mut v73: u32 = v61 as u32;
    let mut v74: u32 = v64.wrapping_add(v73);
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = v74 as i32 as u64;
    let mut v77: u64 = v76 << 2 as u64;
    let mut v78: u64 = v77.wrapping_add(v3);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 << 32 as u64;
    let mut v81: u64 = (v80 as i64 >> 32 as u64)
        as u64;
    let mut v82: u64 = v81.wrapping_add(v9);
    let mut v83: u8 = ((v82 < v81) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v84: u64 = v9 ^ v81;
    let mut v85: u64 = v84
        ^ (18446744073709551615 as u64);
    let mut v86: u64 = v82 ^ v81;
    let mut v87: u64 = v86 & v85;
    let mut v88: u8 = ((v82 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v89: u8 = v82 as u8;
    let mut v90: u8 = (v89 as u64 >> 4 as u64) as u8;
    let mut v91: u8 = v90 ^ v89;
    let mut v92: u8 = (v91 as u64 >> 2 as u64) as u8;
    let mut v93: u8 = v92 ^ v91;
    let mut v94: u8 = (v93 as u64 >> 1 as u64) as u8;
    let mut v95: u8 = v94 ^ v93;
    *p0 = v54;
    *v69 = v56;
    *v0 = v63;
    *v2 = v3;
    *v68 = v82;
    *v67 = v75;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v72;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v112: u8 = v95 << 2 as u64;
    let mut v113: u8 = v112 & 4u8;
    let mut v114: u8 = v83;
    let mut v115: u8 = v113 | v114;
    let mut v116: u8 = v115 ^ 4u8;
    let mut v117: u64 = v116 as u64;
    let mut v118: u64 = (if v88 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v119: u64 = v82 >> 56 as u64;
    let mut v120: u64 = v119 & (128 as u64);
    let mut v121: u64 = v87 >> 52 as u64;
    let mut v122: u64 = v121 & (2048 as u64);
    let mut v123: u64 = v120 | v118;
    let mut v124: u64 = v123 | v122;
    let mut v125: u64 = v124 | v117;
    *v66 = v125;
    *v65 = 2245 as u64;
    let mut v128: u64 = v82.wrapping_sub(p1);
    return v128;
}
pub(crate) unsafe fn temari_spc_key_setup_2c1ceb(ctx: *mut super::prefix_context, 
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v10
        .wrapping_add(18446744073709550368 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28
        .wrapping_add(5163 as u64);
    prefix_write_sized::<1>(ctx, v29, 133 as u64);
    let mut v31: u64 = v28
        .wrapping_add(1446 as u64);
    prefix_write_sized::<1>(ctx, v31, 177 as u64);
    let mut v33: u64 = v28
        .wrapping_add(1977 as u64);
    prefix_write_sized::<1>(ctx, v33, 74 as u64);
    let mut v35: u64 = v28
        .wrapping_add(3570 as u64);
    prefix_write_sized::<1>(ctx, v35, 205 as u64);
    let mut v37: u64 = v28
        .wrapping_add(4632 as u64);
    prefix_write_sized::<1>(ctx, v37, 159 as u64);
    let mut v39: u64 = v28
        .wrapping_add(2508 as u64);
    prefix_write_sized::<1>(ctx, v39, 238 as u64);
    let mut v41: u64 = v28
        .wrapping_add(3039 as u64);
    prefix_write_sized::<1>(ctx, v41, 26 as u64);
    let mut v43: u64 = v28
        .wrapping_add(4101 as u64);
    prefix_write_sized::<1>(ctx, v43, 217 as u64);
    let mut v45: u64 = v16 << 32 as u64;
    let mut v46: u64 = v16
        .wrapping_add(4294967290 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = (v45 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v4);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(2890987 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073706660628 as u64)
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
    let mut v68: u64 = p1
        .wrapping_add(2891104 as u64);
    let mut v69: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v70: u64 = v54.wrapping_sub(p1);
    *p0 = v28;
    *v0 = v1;
    *v2 = v52;
    *v3 = v54;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v68;
    *v14 = 2859588109 as u64;
    *v15 = v47;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = 1099459044 as u64;
    *v24 = v69;
    let mut v87: u8 = v67 << 2 as u64;
    let mut v88: u8 = v87 & 4u8;
    let mut v89: u8 = v55;
    let mut v90: u8 = v88 | v89;
    let mut v91: u8 = v90 ^ 4u8;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = (if v60 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v94: u64 = v54 >> 56 as u64;
    let mut v95: u64 = v94 & (128 as u64);
    let mut v96: u64 = v59 >> 52 as u64;
    let mut v97: u64 = v96 & (2048 as u64);
    let mut v98: u64 = v95 | v93;
    let mut v99: u64 = v98 | v97;
    let mut v100: u64 = v99 | v92;
    *v25 = v100;
    *v26 = 2245 as u64;
    return v70;
}
pub(crate) unsafe fn temari_spc_key_setup_2c1d60(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u32 = v21 as u32;
    let mut v27: u32 = v26.wrapping_mul(5621u32);
    let mut v28: u32 = v27.wrapping_add(432176264u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v12.wrapping_mul(v29);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v21.wrapping_add(1 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v39 & (255 as u64);
    let mut v43: u64 = v42 ^ (50 as u64);
    let mut v44: u64 = v43.wrapping_mul(3 as u64);
    let mut v45: u32 = v39 as u32;
    let mut v46: u32 = (v45 as u64 >> 3 as u64)
        as u32;
    let mut v47: u32 = v46 ^ 6u32;
    let mut v48: u64 = v44 ^ (4 as u64);
    let mut v49: u32 = v47.wrapping_mul(6u32);
    let mut v50: u32 = v49 & 108u32;
    let mut v51: u32 = v47.wrapping_mul(3u32);
    let mut v52: u32 = v51 ^ 54u32;
    let mut v53: u32 = v50.wrapping_add(v52);
    let mut v54: u8 = v53 as u8;
    let mut v55: u8 = v54.wrapping_add(7u8);
    let mut v56: u8 = v55 & 7u8;
    let mut v57: u8 = v55 << 1 as u64;
    let mut v58: u8 = v57 & 2u8;
    let mut v59: u8 = v56.wrapping_sub(v58);
    let mut v60: u8 = v59.wrapping_add(113u8);
    let mut v61: u64 = v48 << 1 as u64;
    let mut v62: u64 = (12 as u64)
        .wrapping_sub(v61);
    let mut v63: u64 = v62 | (245 as u64);
    let mut v64: u64 = v48.wrapping_add(1 as u64);
    let mut v65: u64 = v64 & (7 as u64);
    let mut v66: u64 = v63.wrapping_add(v65);
    let mut v67: u64 = v60 as u64;
    let mut v68: u8 = v66 as u8;
    let mut v69: u8 = v68.wrapping_add(110u8);
    let mut v70: u8 = v69 ^ 109u8;
    let mut v71: u32 = v70 as u32;
    let mut v72: u32 = v71 ^ 2993671613u32;
    let mut v73: u64 = v72 as u64;
    let mut v74: u32 = v46 << 1 as u64;
    let mut v75: u32 = v53 & 7u32;
    let mut v76: u32 = v74 & 2u32;
    let mut v77: u32 = v75.wrapping_sub(v76);
    let mut v78: u8 = v60 ^ v69;
    let mut v79: u8 = ((v78 as i32
        == 28 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v80: u32 = v71 << 1 as u64;
    let mut v81: u32 = v80 & 122u32;
    let mut v82: u32 = v81.wrapping_add(v72);
    let mut v83: u32 = v82.wrapping_mul(5621u32);
    let mut v84: u8 = v77 as u8;
    let mut v85: u8 = v84.wrapping_add(113u8);
    let mut v86: u8 = (if v79 as i32 != 0 {
        v85 as i32
    } else {
        v60 as i32
    }) as u8;
    let mut v87: u8 = v86 ^ 113u8;
    let mut v88: u32 = v87 as u32;
    let mut v89: u32 = v88 ^ 4160044495u32;
    let mut v90: u32 = v88 << 1 as u64;
    let mut v91: u32 = v90 & 158u32;
    let mut v92: u32 = v91.wrapping_add(v89);
    let mut v93: u32 = v92.wrapping_mul(5621u32);
    let mut v94: u32 = v83.wrapping_add(266764154u32);
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = v12.wrapping_mul(v95);
    let mut v97: u64 = v96 >> 44 as u64;
    let mut v98: u32 = v93.wrapping_add(2499855424u32);
    let mut v99: u32 = v97 as u32;
    let mut v100: u32 = v99.wrapping_mul(4294961144u32);
    let mut v101: u64 = v98 as u64;
    let mut v102: u64 = v12.wrapping_mul(v101);
    let mut v103: u64 = v102 >> 44 as u64;
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = v104.wrapping_mul(4294961144u32);
    let mut v106: u32 = v100.wrapping_add(v94);
    let mut v107: u64 = v106 as u64;
    let mut v108: u32 = v105.wrapping_add(v98);
    let mut v109: u64 = v108 as u64;
    let mut v110: u64 = v37.wrapping_add(v107);
    let mut v111: u64 = prefix_read_sized::<1>(ctx, v110);
    let mut v112: u64 = v37.wrapping_add(v109);
    let mut v113: u64 = prefix_read_sized::<1>(ctx, v112);
    let mut v114: u32 = v14 as u32;
    let mut v115: u64 = v14 & (4294967295 as u64);
    let mut v116: u64 = v21 & (4294967295 as u64);
    let mut v117: u8 = ((v116 == (1099459171 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v118: u64 = v113 ^ v111;
    let mut v119: u64 = v118 & (255 as u64);
    let mut v120: u64 = v119 ^ (50 as u64);
    let mut v121: u64 = v117 as u64;
    let mut v122: u32 = (if v117 as i32 != 0 {
        4294956577 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v123: u64 = v14.wrapping_add(v121);
    prefix_write_sized::<1>(ctx, v110, v120);
    let mut v125: u64 = v123 << 32 as u64;
    let mut v126: u64 = (v125 as i64 >> 30 as u64)
        as u64;
    let mut v127: u64 = v126.wrapping_add(v23);
    let mut v128: u64 = prefix_read_sized::<4>(ctx, v127);
    let mut v129: u64 = v128 << 32 as u64;
    let mut v130: u64 = (v129 as i64 >> 32 as u64)
        as u64;
    let mut v131: u64 = v130.wrapping_add(v10);
    let mut v132: u32 = v122.wrapping_add(v114);
    let mut v133: u8 = ((v132 < v122) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v134: u32 = v122 ^ v114;
    let mut v135: u32 = v134 ^ 4294967295u32;
    let mut v136: u32 = v132 ^ v122;
    let mut v137: u32 = v136 & v135;
    let mut v138: u8 = ((v132 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v139: u8 = v132 as u8;
    let mut v140: u8 = (v139 as u64 >> 4 as u64)
        as u8;
    let mut v141: u8 = v140 ^ v139;
    let mut v142: u8 = (v141 as u64 >> 2 as u64)
        as u8;
    let mut v143: u8 = v142 ^ v141;
    let mut v144: u8 = (v143 as u64 >> 1 as u64)
        as u8;
    let mut v145: u8 = v144 ^ v143;
    let mut v146: u64 = v132 as u64;
    *p0 = v131;
    *v0 = v107;
    *v1 = v120;
    *v2 = v115;
    *v3 = v67;
    *v4 = v73;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v146;
    *v15 = v37;
    *v16 = v17;
    *v18 = v19;
    *v20 = v41;
    *v22 = v23;
    let mut v163: u8 = v145 << 2 as u64;
    let mut v164: u8 = v163 & 4u8;
    let mut v165: u8 = v133;
    let mut v166: u8 = v164 | v165;
    let mut v167: u8 = v166 ^ 4u8;
    let mut v168: u64 = v167 as u64;
    let mut v169: u64 = (if v138 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v170: u32 = (v132 as u64 >> 24 as u64)
        as u32;
    let mut v171: u32 = v170 & 128u32;
    let mut v172: u64 = v171 as u64;
    let mut v173: u32 = (v137 as u64 >> 20 as u64)
        as u32;
    let mut v174: u32 = v173 & 2048u32;
    let mut v175: u64 = v174 as u64;
    let mut v176: u64 = v169 | v172;
    let mut v177: u64 = v176 | v175;
    let mut v178: u64 = v177 | v168;
    *v24 = v178;
    *v25 = 2245 as u64;
    let mut v181: u64 = v131.wrapping_sub(p1);
    return v181;
}
pub(crate) unsafe fn temari_spc_key_setup_2c1e97(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v16 << 32 as u64;
    let mut v28: u64 = v27
        .wrapping_add(46054934315008 as u64);
    let mut v29: u64 = (v28 as i64 >> 30 as u64)
        as u64;
    let mut v30: u64 = v24.wrapping_add(v29);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 << 32 as u64;
    let mut v33: u64 = (v32 as i64 >> 32 as u64)
        as u64;
    let mut v34: u64 = p1
        .wrapping_add(2891415 as u64);
    let mut v35: u64 = v33.wrapping_add(v34);
    let mut v36: u8 = ((v35 < v34) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v37: u64 = (18446744073706660200 as u64)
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
    let mut v49: u64 = p1
        .wrapping_add(2891472 as u64);
    let mut v50: u64 = v35.wrapping_sub(p1);
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = v35;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v49;
    *v14 = 2859588109 as u64;
    *v15 = v16;
    *v17 = 50 as u64;
    *v18 = v19;
    *v20 = v21;
    *v22 = 33299363 as u64;
    *v23 = v24;
    let mut v67: u8 = v48 << 2 as u64;
    let mut v68: u8 = v67 & 4u8;
    let mut v69: u8 = v36;
    let mut v70: u8 = v68 | v69;
    let mut v71: u8 = v70 ^ 4u8;
    let mut v72: u64 = v71 as u64;
    let mut v73: u64 = (if v41 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v74: u64 = v35 >> 56 as u64;
    let mut v75: u64 = v74 & (128 as u64);
    let mut v76: u64 = v40 >> 52 as u64;
    let mut v77: u64 = v76 & (2048 as u64);
    let mut v78: u64 = v75 | v73;
    let mut v79: u64 = v78 | v77;
    let mut v80: u64 = v79 | v72;
    *v25 = v80;
    *v26 = 2245 as u64;
    return v50;
}
pub(crate) unsafe fn temari_spc_key_setup_2c1ed0(ctx: *mut super::prefix_context, 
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
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u32 = v22 as u32;
    let mut v28: u32 = v27.wrapping_mul(5621u32);
    let mut v29: u32 = v28.wrapping_add(1834870059u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v12.wrapping_mul(v30);
    let mut v32: u64 = v31 >> 44 as u64;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33.wrapping_mul(4294961144u32);
    let mut v35: u32 = v34.wrapping_add(v29);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38.wrapping_add(v36);
    prefix_write_sized::<1>(ctx, v39, 50 as u64);
    let mut v41: u32 = v27.wrapping_add(4261667933u32);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v43: u8 = v41 as u8;
    let mut v44: u64 = v42
        .wrapping_add(5163 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u8 = v43 & 1u8;
    let mut v47: u8 = ((v46 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u64 = if v47 as i32 != 0 { v16 } else { v45 };
    let mut v49: u64 = v42.wrapping_add(v36);
    let mut v50: u64 = prefix_read_sized::<1>(ctx, v49);
    let mut v51: u64 = v48 ^ v50;
    let mut v52: u64 = v51 & (255 as u64);
    let mut v53: u64 = v52 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v53);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v56: u64 = v55
        .wrapping_add(4632 as u64);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u8 = v43 & 2u8;
    let mut v59: u8 = ((v58 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v60: u64 = if v59 as i32 != 0 { v16 } else { v57 };
    let mut v61: u64 = v55.wrapping_add(v36);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v60 ^ v62;
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v64 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v65);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v68: u64 = v67
        .wrapping_add(4101 as u64);
    let mut v69: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v70: u32 = v41 & 4u32;
    let mut v71: u8 = ((v70 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v72: u64 = if v71 as i32 != 0 { v16 } else { v69 };
    let mut v73: u64 = v67.wrapping_add(v36);
    let mut v74: u64 = prefix_read_sized::<1>(ctx, v73);
    let mut v75: u64 = v72 ^ v74;
    let mut v76: u64 = v75 & (255 as u64);
    let mut v77: u64 = v76 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v77);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v80: u64 = v79
        .wrapping_add(3570 as u64);
    let mut v81: u64 = prefix_read_sized::<1>(ctx, v80);
    let mut v82: u32 = v41 & 8u32;
    let mut v83: u8 = ((v82 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u64 = if v83 as i32 != 0 { v16 } else { v81 };
    let mut v85: u64 = v79.wrapping_add(v36);
    let mut v86: u64 = prefix_read_sized::<1>(ctx, v85);
    let mut v87: u64 = v84 ^ v86;
    let mut v88: u64 = v87 & (255 as u64);
    let mut v89: u64 = v88 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v89);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v92: u64 = v91
        .wrapping_add(3039 as u64);
    let mut v93: u64 = prefix_read_sized::<1>(ctx, v92);
    let mut v94: u32 = v41 & 16u32;
    let mut v95: u8 = ((v94 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v96: u64 = if v95 as i32 != 0 { v16 } else { v93 };
    let mut v97: u64 = v91.wrapping_add(v36);
    let mut v98: u64 = prefix_read_sized::<1>(ctx, v97);
    let mut v99: u64 = v96 ^ v98;
    let mut v100: u64 = v99 & (255 as u64);
    let mut v101: u64 = v100 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v101);
    let mut v103: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v104: u64 = v103
        .wrapping_add(2508 as u64);
    let mut v105: u64 = prefix_read_sized::<1>(ctx, v104);
    let mut v106: u8 = v43 & 32u8;
    let mut v107: u8 = ((v106 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v108: u64 = if v107 as i32 != 0 { v16 } else { v105 };
    let mut v109: u64 = v103.wrapping_add(v36);
    let mut v110: u64 = prefix_read_sized::<1>(ctx, v109);
    let mut v111: u64 = v108 ^ v110;
    let mut v112: u64 = v111 & (255 as u64);
    let mut v113: u64 = v112 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v113);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v116: u64 = v115
        .wrapping_add(1977 as u64);
    let mut v117: u64 = prefix_read_sized::<1>(ctx, v116);
    let mut v118: u32 = v41 & 64u32;
    let mut v119: u8 = ((v118 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v120: u64 = if v119 as i32 != 0 { v16 } else { v117 };
    let mut v121: u64 = v115.wrapping_add(v36);
    let mut v122: u64 = prefix_read_sized::<1>(ctx, v121);
    let mut v123: u64 = v120 ^ v122;
    let mut v124: u64 = v123 & (255 as u64);
    let mut v125: u64 = v124 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v125);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v128: u64 = v127
        .wrapping_add(1446 as u64);
    let mut v129: u64 = prefix_read_sized::<1>(ctx, v128);
    let mut v130: u8 = (((v43 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v131: u64 = if v130 as i32 != 0 { v129 } else { v16 };
    let mut v132: u64 = v127.wrapping_add(v36);
    let mut v133: u64 = prefix_read_sized::<1>(ctx, v132);
    let mut v134: u64 = v131 ^ v133;
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = v135 & 255u32;
    let mut v137: u64 = v134 & (255 as u64);
    let mut v138: u64 = v137 ^ (50 as u64);
    prefix_write_sized::<1>(ctx, v39, v138);
    let mut v140: u32 = v136 ^ 3217012059u32;
    let mut v141: u32 = v135 << 1 as u64;
    let mut v142: u32 = v141 & 182u32;
    let mut v143: u32 = v142.wrapping_add(v140);
    let mut v144: u32 = v143.wrapping_mul(5621u32);
    let mut v145: u32 = v144.wrapping_add(3308693677u32);
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = v12.wrapping_mul(v146);
    let mut v148: u64 = v147 >> 44 as u64;
    let mut v149: u32 = v148 as u32;
    let mut v150: u32 = v149.wrapping_mul(4294961144u32);
    let mut v151: u32 = v150.wrapping_add(v145);
    let mut v152: u64 = v151 as u64;
    let mut v153: u64 = v22 << 1 as u64;
    let mut v154: u64 = v153
        .wrapping_add(58 as u64);
    let mut v155: u64 = v154 & (100 as u64);
    let mut v156: u64 = v22
        .wrapping_add(143 as u64);
    let mut v157: u64 = v156.wrapping_sub(v155);
    let mut v158: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v159: u64 = v158.wrapping_add(v152);
    let mut v160: u64 = v157 & (255 as u64);
    prefix_write_sized::<1>(ctx, v159, v160);
    let mut v162: u64 = v22 & (4294967295 as u64);
    let mut v163: u8 = ((v162 == (33299618 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v164: u64 = v22.wrapping_add(1 as u64);
    let mut v165: u64 = v164 & (4294967295 as u64);
    let mut v166: u64 = v22 & (4294967040 as u64);
    let mut v167: u64 = v160 | v166;
    let mut v168: u64 = v163 as u64;
    let mut v169: u64 = v14.wrapping_add(v168);
    let mut v170: u64 = v169 << 32 as u64;
    let mut v171: u64 = v170
        .wrapping_add(46089294053376 as u64);
    let mut v172: u64 = (v171 as i64 >> 30 as u64)
        as u64;
    let mut v173: u64 = v172.wrapping_add(v24);
    let mut v174: u64 = prefix_read_sized::<4>(ctx, v173);
    let mut v175: u64 = v174 << 32 as u64;
    let mut v176: u64 = (v175 as i64 >> 32 as u64)
        as u64;
    let mut v177: u64 = v176.wrapping_add(v10);
    let mut v178: u8 = ((v177 < v176) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v179: u64 = v10 ^ v176;
    let mut v180: u64 = v179
        ^ (18446744073709551615 as u64);
    let mut v181: u64 = v177 ^ v176;
    let mut v182: u64 = v181 & v180;
    let mut v183: u8 = ((v177 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v184: u8 = v177 as u8;
    let mut v185: u8 = (v184 as u64 >> 4 as u64)
        as u8;
    let mut v186: u8 = v185 ^ v184;
    let mut v187: u8 = (v186 as u64 >> 2 as u64)
        as u8;
    let mut v188: u8 = v187 ^ v186;
    let mut v189: u8 = (v188 as u64 >> 1 as u64)
        as u8;
    let mut v190: u8 = v189 ^ v188;
    *p0 = v177;
    *v0 = v36;
    *v1 = v158;
    *v2 = v167;
    *v3 = v91;
    *v4 = v38;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v165;
    *v23 = v24;
    let mut v207: u8 = v190 << 2 as u64;
    let mut v208: u8 = v207 & 4u8;
    let mut v209: u8 = v178;
    let mut v210: u8 = v208 | v209;
    let mut v211: u8 = v210 ^ 4u8;
    let mut v212: u64 = v211 as u64;
    let mut v213: u64 = (if v183 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v214: u64 = v177 >> 56 as u64;
    let mut v215: u64 = v214 & (128 as u64);
    let mut v216: u64 = v182 >> 52 as u64;
    let mut v217: u64 = v216 & (2048 as u64);
    let mut v218: u64 = v215 | v213;
    let mut v219: u64 = v218 | v217;
    let mut v220: u64 = v219 | v212;
    *v25 = v220;
    *v26 = 2245 as u64;
    let mut v223: u64 = v177.wrapping_sub(p1);
    return v223;
}
pub(crate) unsafe fn temari_spc_key_setup_2c2083(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v15 << 32 as u64;
    let mut v28: u64 = v27
        .wrapping_add(46106473922560 as u64);
    let mut v29: u64 = (v28 as i64 >> 30 as u64)
        as u64;
    let mut v30: u64 = v24.wrapping_add(v29);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 << 32 as u64;
    let mut v33: u64 = (v32 as i64 >> 32 as u64)
        as u64;
    let mut v34: u64 = p1
        .wrapping_add(2891907 as u64);
    let mut v35: u64 = v33.wrapping_add(v34);
    let mut v36: u8 = ((v35 < v34) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v37: u64 = (18446744073706659708 as u64)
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
    let mut v49: u64 = p1
        .wrapping_add(2891968 as u64);
    let mut v50: u64 = v35.wrapping_sub(p1);
    *p0 = v33;
    *v0 = v1;
    *v2 = 1709910771 as u64;
    *v3 = v4;
    *v5 = v6;
    *v7 = v35;
    *v8 = v9;
    *v10 = v11;
    *v12 = 2859588109 as u64;
    *v13 = v49;
    *v14 = v15;
    *v16 = v24;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v67: u8 = v48 << 2 as u64;
    let mut v68: u8 = v67 & 4u8;
    let mut v69: u8 = v36;
    let mut v70: u8 = v68 | v69;
    let mut v71: u8 = v70 ^ 4u8;
    let mut v72: u64 = v71 as u64;
    let mut v73: u64 = (if v41 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v74: u64 = v35 >> 56 as u64;
    let mut v75: u64 = v74 & (128 as u64);
    let mut v76: u64 = v40 >> 52 as u64;
    let mut v77: u64 = v76 & (2048 as u64);
    let mut v78: u64 = v75 | v73;
    let mut v79: u64 = v78 | v77;
    let mut v80: u64 = v79 | v72;
    *v25 = v80;
    *v26 = 2245 as u64;
    return v50;
}
pub(crate) unsafe fn temari_spc_key_setup_2c20c0(ctx: *mut super::prefix_context, 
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
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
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
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: u32 = v1 as u32;
    let mut v23: u32 = v22.wrapping_mul(6419u32);
    let mut v24: u32 = v23.wrapping_add(2022462474u32);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v25
        .wrapping_mul(125400505 as u64);
    let mut v27: u64 = v26 >> 40 as u64;
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28.wrapping_mul(4294958528u32);
    let mut v30: u32 = v29.wrapping_add(v24);
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v31 << 2 as u64;
    let mut v35: u64 = v33.wrapping_add(v34);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37 & 255u32;
    let mut v39: u32 = v38 ^ 170u32;
    let mut v40: u32 = v39 << 1 as u64;
    let mut v41: u32 = v40 & 340u32;
    let mut v42: u32 = v39.wrapping_add(11481514u32);
    let mut v43: u32 = v42.wrapping_sub(v41);
    let mut v44: u32 = v43 ^ 2568628u32;
    let mut v45: u32 = v44 << 1 as u64;
    let mut v46: u32 = v45 & 1061232u32;
    let mut v47: u32 = v44.wrapping_add(673003704u32);
    let mut v48: u32 = v47.wrapping_sub(v46);
    let mut v49: u32 = v48 ^ 680867896u32;
    let mut v50: u32 = v49.wrapping_mul(5621u32);
    let mut v51: u32 = v49.wrapping_mul(11242u32);
    let mut v52: u32 = v50 ^ 2667543631u32;
    let mut v53: u32 = v51 & 1040119966u32;
    let mut v54: u32 = v52.wrapping_add(1659452123u32);
    let mut v55: u32 = v54.wrapping_add(v53);
    let mut v56: u64 = v55 as u64;
    let mut v57: u64 = v7.wrapping_mul(v56);
    let mut v58: u64 = v57 >> 44 as u64;
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v59.wrapping_mul(4294961144u32);
    let mut v61: u32 = v60.wrapping_add(v55);
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64.wrapping_add(v62);
    let mut v66: u64 = prefix_read_sized::<1>(ctx, v65);
    let mut v67: u32 = v66 as u32;
    let mut v68: u32 = v67 & 255u32;
    let mut v69: u32 = v68 ^ 50u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 104u32;
    let mut v72: u32 = v69.wrapping_add(1307565876u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u64 = v73 as u64;
    prefix_write_sized::<4>(ctx, v35, v74);
    let mut v76: u64 = v1 & (4294967295 as u64);
    let mut v77: u8 = ((v76 == (1709911026 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v78: u64 = v1.wrapping_add(1 as u64);
    let mut v79: u32 = v11 as u32;
    let mut v80: u64 = v11 & (4294967295 as u64);
    let mut v81: u64 = v78 & (4294967295 as u64);
    let mut v82: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v83: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v84: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v85: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v86: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v87: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v88: u64 = v77 as u64;
    let mut v89: u64 = v11.wrapping_add(v88);
    let mut v90: u32 = (if v77 as i32 != 0 {
        10728 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v91: u64 = v89 << 32 as u64;
    let mut v92: u64 = v91
        .wrapping_add(46097883987968 as u64);
    let mut v93: u64 = (v92 as i64 >> 30 as u64)
        as u64;
    let mut v94: u64 = v93.wrapping_add(v13);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 << 32 as u64;
    let mut v97: u64 = (v96 as i64 >> 32 as u64)
        as u64;
    let mut v98: u64 = v97.wrapping_add(v9);
    let mut v99: u32 = v90.wrapping_add(v79);
    let mut v100: u8 = ((v99 < v90) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v101: u32 = v79 ^ 4294967295u32;
    let mut v102: u32 = v99 & v101;
    let mut v103: u8 = ((v99 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v104: u8 = v99 as u8;
    let mut v105: u8 = (v104 as u64 >> 4 as u64)
        as u8;
    let mut v106: u8 = v105 ^ v104;
    let mut v107: u8 = (v106 as u64 >> 2 as u64)
        as u8;
    let mut v108: u8 = v107 ^ v106;
    let mut v109: u8 = (v108 as u64 >> 1 as u64)
        as u8;
    let mut v110: u8 = v109 ^ v108;
    let mut v111: u64 = v99 as u64;
    *p0 = v98;
    *v87 = v33;
    *v0 = v81;
    *v86 = v88;
    *v85 = v80;
    *v84 = v31;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v111;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    let mut v128: u8 = v110 << 2 as u64;
    let mut v129: u8 = v128 & 4u8;
    let mut v130: u8 = v100;
    let mut v131: u8 = v129 | v130;
    let mut v132: u8 = v131 ^ 4u8;
    let mut v133: u64 = v132 as u64;
    let mut v134: u64 = (if v103 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v135: u32 = (v99 as u64 >> 24 as u64)
        as u32;
    let mut v136: u32 = v135 & 128u32;
    let mut v137: u64 = v136 as u64;
    let mut v138: u32 = (v102 as u64 >> 20 as u64)
        as u32;
    let mut v139: u32 = v138 & 2048u32;
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = v134 | v137;
    let mut v142: u64 = v141 | v140;
    let mut v143: u64 = v142 | v133;
    *v83 = v143;
    *v82 = 2245 as u64;
    let mut v146: u64 = v98.wrapping_sub(p1);
    return v146;
}
pub(crate) unsafe fn temari_spc_key_setup_2c219f(ctx: *mut super::prefix_context, 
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
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: u64 = v1
        .wrapping_add(18446744073709548528 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u64 = prefix_read_sized::<1>(ctx, v17);
    let mut v19: u64 = v18 & (255 as u64);
    let mut v20: u64 = v19 ^ (779873743 as u64);
    let mut v21: u64 = v18 << 1 as u64;
    let mut v22: u64 = v21 & (506 as u64);
    let mut v23: u64 = v22 ^ (96 as u64);
    let mut v24: u64 = v23.wrapping_add(v20);
    let mut v25: u32 = v24 as u32;
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v26.wrapping_add(1523069705u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(2859588109 as u64);
    let mut v30: u64 = v29 >> 44 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294961144u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36.wrapping_add(v34);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u64 = v38 & (255 as u64);
    prefix_write_sized::<1>(ctx, v17, v39);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v42: u64 = v41.wrapping_add(1 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v43 & (255 as u64);
    let mut v45: u64 = v44 ^ (2046818893 as u64);
    let mut v46: u64 = v43 << 1 as u64;
    let mut v47: u64 = v46 & (254 as u64);
    let mut v48: u64 = v47 ^ (100 as u64);
    let mut v49: u64 = v48.wrapping_add(v45);
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = v50.wrapping_mul(5621u32);
    let mut v52: u32 = v51.wrapping_add(1080135839u32);
    let mut v53: u64 = v52 as u64;
    let mut v54: u64 = v53
        .wrapping_mul(2859588109 as u64);
    let mut v55: u64 = v54 >> 44 as u64;
    let mut v56: u32 = v55 as u32;
    let mut v57: u32 = v56.wrapping_mul(4294961144u32);
    let mut v58: u32 = v57.wrapping_add(v52);
    let mut v59: u64 = v58 as u64;
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v61: u64 = v60.wrapping_add(v59);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v62 & (255 as u64);
    prefix_write_sized::<1>(ctx, v42, v63);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v66: u64 = v65.wrapping_add(2 as u64);
    let mut v67: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v68: u64 = v67 & (255 as u64);
    let mut v69: u64 = v68 ^ (796917726 as u64);
    let mut v70: u64 = v67 << 1 as u64;
    let mut v71: u64 = v70 & (472 as u64);
    let mut v72: u64 = v71 ^ (64 as u64);
    let mut v73: u64 = v72.wrapping_add(v69);
    let mut v74: u32 = v73 as u32;
    let mut v75: u32 = v74.wrapping_mul(5621u32);
    let mut v76: u32 = v75.wrapping_add(208301646u32);
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = v77
        .wrapping_mul(2859588109 as u64);
    let mut v79: u64 = v78 >> 44 as u64;
    let mut v80: u32 = v79 as u32;
    let mut v81: u32 = v80.wrapping_mul(4294961144u32);
    let mut v82: u32 = v81.wrapping_add(v76);
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v85: u64 = v84.wrapping_add(v83);
    let mut v86: u64 = prefix_read_sized::<1>(ctx, v85);
    let mut v87: u64 = v86 & (255 as u64);
    prefix_write_sized::<1>(ctx, v66, v87);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v90: u64 = v89.wrapping_add(3 as u64);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v90);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 & 255u32;
    let mut v94: u32 = v93 ^ 2674259853u32;
    let mut v95: u32 = v92 << 1 as u64;
    let mut v96: u32 = v95 & 382u32;
    let mut v97: u32 = v96 ^ 100u32;
    let mut v98: u32 = v97.wrapping_add(v94);
    let mut v99: u32 = v98.wrapping_mul(5621u32);
    let mut v100: u32 = v99.wrapping_add(402649695u32);
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = v101
        .wrapping_mul(2859588109 as u64);
    let mut v103: u64 = v102 >> 44 as u64;
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = v104.wrapping_mul(4294961144u32);
    let mut v106: u32 = v105.wrapping_add(v100);
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v109: u64 = v108.wrapping_add(v107);
    let mut v110: u64 = prefix_read_sized::<1>(ctx, v109);
    let mut v111: u64 = v110 & (255 as u64);
    prefix_write_sized::<1>(ctx, v90, v111);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v114: u64 = v113
        .wrapping_add(4 as u64);
    let mut v115: u64 = prefix_read_sized::<1>(ctx, v114);
    let mut v116: u32 = v115 as u32;
    let mut v117: u32 = v116 & 255u32;
    let mut v118: u32 = v117 ^ 4286578573u32;
    let mut v119: u32 = v116 << 1 as u64;
    let mut v120: u32 = v119 & 382u32;
    let mut v121: u32 = v120 ^ 100u32;
    let mut v122: u32 = v121.wrapping_add(v118);
    let mut v123: u32 = v122.wrapping_mul(5621u32);
    let mut v124: u32 = v123.wrapping_add(4235086431u32);
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = v125
        .wrapping_mul(2859588109 as u64);
    let mut v127: u64 = v126 >> 44 as u64;
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = v128.wrapping_mul(4294961144u32);
    let mut v130: u32 = v129.wrapping_add(v124);
    let mut v131: u64 = v130 as u64;
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v133: u64 = v132.wrapping_add(v131);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u64 = v134 & (255 as u64);
    prefix_write_sized::<1>(ctx, v114, v135);
    let mut v137: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v138: u64 = v137
        .wrapping_add(5 as u64);
    let mut v139: u64 = prefix_read_sized::<1>(ctx, v138);
    let mut v140: u32 = v139 as u32;
    let mut v141: u32 = v140 & 255u32;
    let mut v142: u32 = v141 ^ 4227710684u32;
    let mut v143: u32 = v140 << 1 as u64;
    let mut v144: u32 = v143 & 476u32;
    let mut v145: u32 = v144 ^ 68u32;
    let mut v146: u32 = v145.wrapping_add(v142);
    let mut v147: u32 = v146.wrapping_mul(5621u32);
    let mut v148: u32 = v147.wrapping_add(124221284u32);
    let mut v149: u64 = v148 as u64;
    let mut v150: u64 = v149
        .wrapping_mul(2859588109 as u64);
    let mut v151: u64 = v150 >> 44 as u64;
    let mut v152: u32 = v151 as u32;
    let mut v153: u32 = v152.wrapping_mul(4294961144u32);
    let mut v154: u32 = v153.wrapping_add(v148);
    let mut v155: u64 = v154 as u64;
    let mut v156: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v157: u64 = v156.wrapping_add(v155);
    let mut v158: u64 = prefix_read_sized::<1>(ctx, v157);
    let mut v159: u64 = v158 & (255 as u64);
    prefix_write_sized::<1>(ctx, v138, v159);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v162: u64 = v161
        .wrapping_add(6 as u64);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v164 & 255u32;
    let mut v166: u32 = v165 ^ 4019960708u32;
    let mut v167: u32 = v164 << 1 as u64;
    let mut v168: u32 = v167 & 364u32;
    let mut v169: u32 = v168 ^ 100u32;
    let mut v170: u32 = v169.wrapping_add(v166);
    let mut v171: u32 = v170.wrapping_mul(5621u32);
    let mut v172: u32 = v171.wrapping_add(3950519292u32);
    let mut v173: u64 = v172 as u64;
    let mut v174: u64 = v173
        .wrapping_mul(2859588109 as u64);
    let mut v175: u64 = v174 >> 44 as u64;
    let mut v176: u32 = v175 as u32;
    let mut v177: u32 = v176.wrapping_mul(4294961144u32);
    let mut v178: u32 = v177.wrapping_add(v172);
    let mut v179: u64 = v178 as u64;
    let mut v180: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v181: u64 = v180.wrapping_add(v179);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u64 = v182 & (255 as u64);
    prefix_write_sized::<1>(ctx, v162, v183);
    let mut v185: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v186: u64 = v185
        .wrapping_add(7 as u64);
    let mut v187: u64 = prefix_read_sized::<1>(ctx, v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = v188 & 255u32;
    let mut v190: u32 = v189 ^ 3437689565u32;
    let mut v191: u32 = v188 << 1 as u64;
    let mut v192: u32 = v191 & 478u32;
    let mut v193: u32 = v192 ^ 68u32;
    let mut v194: u32 = v193.wrapping_add(v190);
    let mut v195: u32 = v194.wrapping_mul(5621u32);
    let mut v196: u32 = v195.wrapping_add(4131714415u32);
    let mut v197: u64 = v196 as u64;
    let mut v198: u64 = v197
        .wrapping_mul(2859588109 as u64);
    let mut v199: u64 = v198 >> 44 as u64;
    let mut v200: u32 = v199 as u32;
    let mut v201: u32 = v200.wrapping_mul(4294961144u32);
    let mut v202: u32 = v201.wrapping_add(v196);
    let mut v203: u64 = v202 as u64;
    let mut v204: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v205: u64 = v204.wrapping_add(v203);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v205);
    let mut v207: u64 = v206 & (255 as u64);
    prefix_write_sized::<1>(ctx, v186, v207);
    let mut v209: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v210: u64 = v209
        .wrapping_add(8 as u64);
    let mut v211: u64 = prefix_read_sized::<1>(ctx, v210);
    let mut v212: u64 = v211 & (255 as u64);
    let mut v213: u64 = v212 ^ (2109732937 as u64);
    let mut v214: u64 = v211 << 1 as u64;
    let mut v215: u64 = v214 & (246 as u64);
    let mut v216: u64 = v215 ^ (100 as u64);
    let mut v217: u64 = v216.wrapping_add(v213);
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = v218.wrapping_mul(5621u32);
    let mut v220: u32 = v219.wrapping_add(3922580083u32);
    let mut v221: u64 = v220 as u64;
    let mut v222: u64 = v221
        .wrapping_mul(2859588109 as u64);
    let mut v223: u64 = v222 >> 44 as u64;
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224.wrapping_mul(4294961144u32);
    let mut v226: u32 = v225.wrapping_add(v220);
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v229: u64 = v228.wrapping_add(v227);
    let mut v230: u64 = prefix_read_sized::<1>(ctx, v229);
    let mut v231: u64 = v230 & (255 as u64);
    prefix_write_sized::<1>(ctx, v210, v231);
    let mut v233: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v234: u64 = v233
        .wrapping_add(9 as u64);
    let mut v235: u64 = prefix_read_sized::<1>(ctx, v234);
    let mut v236: u32 = v235 as u32;
    let mut v237: u32 = v236 & 255u32;
    let mut v238: u32 = v237 ^ 4264918887u32;
    let mut v239: u32 = v236 << 1 as u64;
    let mut v240: u32 = v239 & 170u32;
    let mut v241: u32 = v240 ^ 32u32;
    let mut v242: u32 = v241.wrapping_add(v238);
    let mut v243: u32 = v242.wrapping_mul(5621u32);
    let mut v244: u32 = v243.wrapping_add(1430512081u32);
    let mut v245: u64 = v244 as u64;
    let mut v246: u64 = v245
        .wrapping_mul(2859588109 as u64);
    let mut v247: u64 = v246 >> 44 as u64;
    let mut v248: u32 = v247 as u32;
    let mut v249: u32 = v248.wrapping_mul(4294961144u32);
    let mut v250: u32 = v249.wrapping_add(v244);
    let mut v251: u64 = v250 as u64;
    let mut v252: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v253: u64 = v252.wrapping_add(v251);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u64 = v254 & (255 as u64);
    prefix_write_sized::<1>(ctx, v234, v255);
    let mut v257: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v258: u64 = v257
        .wrapping_add(10 as u64);
    let mut v259: u64 = prefix_read_sized::<1>(ctx, v258);
    let mut v260: u32 = v259 as u32;
    let mut v261: u32 = v260 & 255u32;
    let mut v262: u32 = v261 ^ 1920790477u32;
    let mut v263: u32 = v261 << 1 as u64;
    let mut v264: u32 = v263 ^ 100u32;
    let mut v265: u32 = v264.wrapping_add(v262);
    let mut v266: u32 = v265.wrapping_mul(5621u32);
    let mut v267: u32 = v266.wrapping_add(816258335u32);
    let mut v268: u64 = v267 as u64;
    let mut v269: u64 = v268
        .wrapping_mul(2859588109 as u64);
    let mut v270: u64 = v269 >> 44 as u64;
    let mut v271: u32 = v270 as u32;
    let mut v272: u32 = v271.wrapping_mul(4294961144u32);
    let mut v273: u32 = v272.wrapping_add(v267);
    let mut v274: u64 = v273 as u64;
    let mut v275: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v276: u64 = v275.wrapping_add(v274);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u64 = v277 & (255 as u64);
    prefix_write_sized::<1>(ctx, v258, v278);
    let mut v280: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v281: u64 = v280
        .wrapping_add(11 as u64);
    let mut v282: u64 = prefix_read_sized::<1>(ctx, v281);
    let mut v283: u64 = v282 & (255 as u64);
    let mut v284: u64 = v283 ^ (387966539 as u64);
    let mut v285: u64 = v282 << 1 as u64;
    let mut v286: u64 = v285 & (242 as u64);
    let mut v287: u64 = v286 ^ (96 as u64);
    let mut v288: u64 = v287.wrapping_add(v284);
    let mut v289: u32 = v288 as u32;
    let mut v290: u32 = v289.wrapping_mul(5621u32);
    let mut v291: u32 = v290.wrapping_add(1115240541u32);
    let mut v292: u64 = v291 as u64;
    let mut v293: u64 = v292
        .wrapping_mul(2859588109 as u64);
    let mut v294: u64 = v293 >> 44 as u64;
    let mut v295: u32 = v294 as u32;
    let mut v296: u32 = v295.wrapping_mul(4294961144u32);
    let mut v297: u32 = v296.wrapping_add(v291);
    let mut v298: u64 = v297 as u64;
    let mut v299: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v300: u64 = v299.wrapping_add(v298);
    let mut v301: u64 = prefix_read_sized::<1>(ctx, v300);
    let mut v302: u64 = v301 & (255 as u64);
    prefix_write_sized::<1>(ctx, v281, v302);
    let mut v304: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v305: u64 = v304
        .wrapping_add(12 as u64);
    let mut v306: u64 = prefix_read_sized::<1>(ctx, v305);
    let mut v307: u32 = v306 as u32;
    let mut v308: u32 = v307 & 255u32;
    let mut v309: u32 = v308 ^ 4281331404u32;
    let mut v310: u32 = v307 << 1 as u64;
    let mut v311: u32 = v310 & 508u32;
    let mut v312: u32 = v311 ^ 100u32;
    let mut v313: u32 = v312.wrapping_add(v309);
    let mut v314: u32 = v313.wrapping_mul(5621u32);
    let mut v315: u32 = v314.wrapping_add(3664652308u32);
    let mut v316: u64 = v315 as u64;
    let mut v317: u64 = v316
        .wrapping_mul(2859588109 as u64);
    let mut v318: u64 = v317 >> 44 as u64;
    let mut v319: u32 = v318 as u32;
    let mut v320: u32 = v319.wrapping_mul(4294961144u32);
    let mut v321: u32 = v320.wrapping_add(v315);
    let mut v322: u64 = v321 as u64;
    let mut v323: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v324: u64 = v323.wrapping_add(v322);
    let mut v325: u64 = prefix_read_sized::<1>(ctx, v324);
    let mut v326: u64 = v325 & (255 as u64);
    prefix_write_sized::<1>(ctx, v305, v326);
    let mut v328: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v329: u64 = v328
        .wrapping_add(13 as u64);
    let mut v330: u64 = prefix_read_sized::<1>(ctx, v329);
    let mut v331: u64 = v330 & (255 as u64);
    let mut v332: u64 = v331 ^ (1047447497 as u64);
    let mut v333: u64 = v330 << 1 as u64;
    let mut v334: u64 = v333 & (502 as u64);
    let mut v335: u64 = v334 ^ (100 as u64);
    let mut v336: u64 = v335.wrapping_add(v332);
    let mut v337: u32 = v336 as u32;
    let mut v338: u32 = v337.wrapping_mul(5621u32);
    let mut v339: u32 = v338.wrapping_add(729529587u32);
    let mut v340: u64 = v339 as u64;
    let mut v341: u64 = v340
        .wrapping_mul(2859588109 as u64);
    let mut v342: u64 = v341 >> 44 as u64;
    let mut v343: u32 = v342 as u32;
    let mut v344: u32 = v343.wrapping_mul(4294961144u32);
    let mut v345: u32 = v344.wrapping_add(v339);
    let mut v346: u64 = v345 as u64;
    let mut v347: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v348: u64 = v347.wrapping_add(v346);
    let mut v349: u64 = prefix_read_sized::<1>(ctx, v348);
    let mut v350: u64 = v349 & (255 as u64);
    prefix_write_sized::<1>(ctx, v329, v350);
    let mut v352: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v353: u64 = v352
        .wrapping_add(14 as u64);
    let mut v354: u64 = prefix_read_sized::<1>(ctx, v353);
    let mut v355: u32 = v354 as u32;
    let mut v356: u32 = v355 & 255u32;
    let mut v357: u32 = v356 ^ 4064247753u32;
    let mut v358: u32 = v355 << 1 as u64;
    let mut v359: u32 = v358 & 502u32;
    let mut v360: u32 = v359 ^ 100u32;
    let mut v361: u32 = v360.wrapping_add(v357);
    let mut v362: u32 = v361.wrapping_mul(5621u32);
    let mut v363: u32 = v362.wrapping_add(4121142515u32);
    let mut v364: u64 = v363 as u64;
    let mut v365: u64 = v364
        .wrapping_mul(2859588109 as u64);
    let mut v366: u64 = v365 >> 44 as u64;
    let mut v367: u32 = v366 as u32;
    let mut v368: u32 = v367.wrapping_mul(4294961144u32);
    let mut v369: u32 = v368.wrapping_add(v363);
    let mut v370: u64 = v369 as u64;
    let mut v371: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v372: u64 = v371.wrapping_add(v370);
    let mut v373: u64 = prefix_read_sized::<1>(ctx, v372);
    let mut v374: u64 = v373 & (255 as u64);
    prefix_write_sized::<1>(ctx, v353, v374);
    let mut v376: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v377: u64 = v376
        .wrapping_add(15 as u64);
    let mut v378: u64 = prefix_read_sized::<1>(ctx, v377);
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = v379 & 255u32;
    let mut v381: u32 = v380 ^ 4293126116u32;
    let mut v382: u32 = v379 << 1 as u64;
    let mut v383: u32 = v382 & 428u32;
    let mut v384: u32 = v383 ^ 36u32;
    let mut v385: u32 = v384.wrapping_add(v381);
    let mut v386: u32 = v385.wrapping_mul(5621u32);
    let mut v387: u32 = v386.wrapping_add(1791445340u32);
    let mut v388: u64 = v387 as u64;
    let mut v389: u64 = v388
        .wrapping_mul(2859588109 as u64);
    let mut v390: u64 = v389 >> 44 as u64;
    let mut v391: u32 = v390 as u32;
    let mut v392: u32 = v391.wrapping_mul(4294961144u32);
    let mut v393: u32 = v392.wrapping_add(v387);
    let mut v394: u64 = v393 as u64;
    let mut v395: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v396: u64 = v395.wrapping_add(v394);
    let mut v397: u64 = prefix_read_sized::<1>(ctx, v396);
    let mut v398: u64 = v397 & (255 as u64);
    prefix_write_sized::<1>(ctx, v377, v398);
    let mut v400: u64 = v1
        .wrapping_add(18446744073709548600 as u64);
    let mut v401: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v402: u64 = prefix_read_sized::<1>(ctx, v401);
    let mut v403: u32 = v402 as u32;
    let mut v404: u32 = v403 & 255u32;
    let mut v405: u32 = v404 ^ 4282096905u32;
    let mut v406: u32 = v403 << 1 as u64;
    let mut v407: u32 = v406 & 118u32;
    let mut v408: u32 = v407 ^ 100u32;
    let mut v409: u32 = v408.wrapping_add(v405);
    let mut v410: u32 = v409.wrapping_mul(5621u32);
    let mut v411: u32 = v410.wrapping_add(3656738483u32);
    let mut v412: u64 = v411 as u64;
    let mut v413: u64 = v412
        .wrapping_mul(2859588109 as u64);
    let mut v414: u64 = v413 >> 44 as u64;
    let mut v415: u32 = v414 as u32;
    let mut v416: u32 = v415.wrapping_mul(4294961144u32);
    let mut v417: u32 = v416.wrapping_add(v411);
    let mut v418: u64 = v417 as u64;
    let mut v419: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v420: u64 = v419.wrapping_add(v418);
    let mut v421: u64 = prefix_read_sized::<1>(ctx, v420);
    let mut v422: u64 = v421 & (255 as u64);
    prefix_write_sized::<1>(ctx, v401, v422);
    let mut v424: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v425: u64 = v424
        .wrapping_add(1 as u64);
    let mut v426: u64 = prefix_read_sized::<1>(ctx, v425);
    let mut v427: u64 = v426 & (255 as u64);
    let mut v428: u64 = v427 ^ (2134763741 as u64);
    let mut v429: u64 = v426 << 1 as u64;
    let mut v430: u64 = v429 & (478 as u64);
    let mut v431: u64 = v430 ^ (68 as u64);
    let mut v432: u64 = v431.wrapping_add(v428);
    let mut v433: u32 = v432 as u32;
    let mut v434: u32 = v433.wrapping_mul(5621u32);
    let mut v435: u32 = v434.wrapping_add(663564143u32);
    let mut v436: u64 = v435 as u64;
    let mut v437: u64 = v436
        .wrapping_mul(2859588109 as u64);
    let mut v438: u64 = v437 >> 44 as u64;
    let mut v439: u32 = v438 as u32;
    let mut v440: u32 = v439.wrapping_mul(4294961144u32);
    let mut v441: u32 = v440.wrapping_add(v435);
    let mut v442: u64 = v441 as u64;
    let mut v443: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v444: u64 = v443.wrapping_add(v442);
    let mut v445: u64 = prefix_read_sized::<1>(ctx, v444);
    let mut v446: u64 = v445 & (255 as u64);
    prefix_write_sized::<1>(ctx, v425, v446);
    let mut v448: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v449: u64 = v448
        .wrapping_add(2 as u64);
    let mut v450: u64 = prefix_read_sized::<1>(ctx, v449);
    let mut v451: u32 = v450 as u32;
    let mut v452: u32 = v451 & 255u32;
    let mut v453: u32 = v452 ^ 4258543612u32;
    let mut v454: u32 = v451 << 1 as u64;
    let mut v455: u32 = v454 & 412u32;
    let mut v456: u32 = v455 ^ 4u32;
    let mut v457: u32 = v456.wrapping_add(v453);
    let mut v458: u32 = v457.wrapping_mul(5621u32);
    let mut v459: u32 = v458.wrapping_add(2906351876u32);
    let mut v460: u64 = v459 as u64;
    let mut v461: u64 = v460
        .wrapping_mul(2859588109 as u64);
    let mut v462: u64 = v461 >> 44 as u64;
    let mut v463: u32 = v462 as u32;
    let mut v464: u32 = v463.wrapping_mul(4294961144u32);
    let mut v465: u32 = v464.wrapping_add(v459);
    let mut v466: u64 = v465 as u64;
    let mut v467: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v468: u64 = v467.wrapping_add(v466);
    let mut v469: u64 = prefix_read_sized::<1>(ctx, v468);
    let mut v470: u64 = v469 & (255 as u64);
    prefix_write_sized::<1>(ctx, v449, v470);
    let mut v472: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v473: u64 = v472
        .wrapping_add(3 as u64);
    let mut v474: u64 = prefix_read_sized::<1>(ctx, v473);
    let mut v475: u32 = v474 as u32;
    let mut v476: u32 = v475 & 255u32;
    let mut v477: u32 = v476 ^ 3219023692u32;
    let mut v478: u32 = v475 << 1 as u64;
    let mut v479: u32 = v478 & 252u32;
    let mut v480: u32 = v479 ^ 100u32;
    let mut v481: u32 = v480.wrapping_add(v477);
    let mut v482: u32 = v481.wrapping_mul(5621u32);
    let mut v483: u32 = v482.wrapping_add(596792724u32);
    let mut v484: u64 = v483 as u64;
    let mut v485: u64 = v484
        .wrapping_mul(2859588109 as u64);
    let mut v486: u64 = v485 >> 44 as u64;
    let mut v487: u32 = v486 as u32;
    let mut v488: u32 = v487.wrapping_mul(4294961144u32);
    let mut v489: u32 = v488.wrapping_add(v483);
    let mut v490: u64 = v489 as u64;
    let mut v491: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v492: u64 = v491.wrapping_add(v490);
    let mut v493: u64 = prefix_read_sized::<1>(ctx, v492);
    let mut v494: u64 = v493 & (255 as u64);
    prefix_write_sized::<1>(ctx, v473, v494);
    let mut v496: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v497: u64 = v496
        .wrapping_add(4 as u64);
    let mut v498: u64 = prefix_read_sized::<1>(ctx, v497);
    let mut v499: u32 = v498 as u32;
    let mut v500: u32 = v499 & 255u32;
    let mut v501: u32 = v500 ^ 4294835136u32;
    let mut v502: u32 = v499 << 1 as u64;
    let mut v503: u32 = v502 & 484u32;
    let mut v504: u32 = v503 ^ 100u32;
    let mut v505: u32 = v504.wrapping_add(v501);
    let mut v506: u32 = v505.wrapping_mul(5621u32);
    let mut v507: u32 = v506.wrapping_add(774618768u32);
    let mut v508: u64 = v507 as u64;
    let mut v509: u64 = v508
        .wrapping_mul(2859588109 as u64);
    let mut v510: u64 = v509 >> 44 as u64;
    let mut v511: u32 = v510 as u32;
    let mut v512: u32 = v511.wrapping_mul(4294961144u32);
    let mut v513: u32 = v512.wrapping_add(v507);
    let mut v514: u64 = v513 as u64;
    let mut v515: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v516: u64 = v515.wrapping_add(v514);
    let mut v517: u64 = prefix_read_sized::<1>(ctx, v516);
    let mut v518: u64 = v517 & (255 as u64);
    prefix_write_sized::<1>(ctx, v497, v518);
    let mut v520: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v521: u64 = v520
        .wrapping_add(5 as u64);
    let mut v522: u64 = prefix_read_sized::<1>(ctx, v521);
    let mut v523: u32 = v522 as u32;
    let mut v524: u32 = v523 & 255u32;
    let mut v525: u32 = v524 ^ 3383754188u32;
    let mut v526: u32 = v523 << 1 as u64;
    let mut v527: u32 = v526 & 508u32;
    let mut v528: u32 = v527 ^ 100u32;
    let mut v529: u32 = v528.wrapping_add(v525);
    let mut v530: u32 = v529.wrapping_mul(5621u32);
    let mut v531: u32 = v530.wrapping_add(2359610644u32);
    let mut v532: u64 = v531 as u64;
    let mut v533: u64 = v532
        .wrapping_mul(2859588109 as u64);
    let mut v534: u64 = v533 >> 44 as u64;
    let mut v535: u32 = v534 as u32;
    let mut v536: u32 = v535.wrapping_mul(4294961144u32);
    let mut v537: u32 = v536.wrapping_add(v531);
    let mut v538: u64 = v537 as u64;
    let mut v539: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v540: u64 = v539.wrapping_add(v538);
    let mut v541: u64 = prefix_read_sized::<1>(ctx, v540);
    let mut v542: u64 = v541 & (255 as u64);
    prefix_write_sized::<1>(ctx, v521, v542);
    let mut v544: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v545: u64 = v544
        .wrapping_add(6 as u64);
    let mut v546: u64 = prefix_read_sized::<1>(ctx, v545);
    let mut v547: u32 = v546 as u32;
    let mut v548: u32 = v547 & 255u32;
    let mut v549: u32 = v548 ^ 4293851743u32;
    let mut v550: u32 = v547 << 1 as u64;
    let mut v551: u32 = v550 & 218u32;
    let mut v552: u32 = v551 ^ 64u32;
    let mut v553: u32 = v552.wrapping_add(v549);
    let mut v554: u32 = v553.wrapping_mul(5621u32);
    let mut v555: u32 = v554.wrapping_add(2007499729u32);
    let mut v556: u64 = v555 as u64;
    let mut v557: u64 = v556
        .wrapping_mul(2859588109 as u64);
    let mut v558: u64 = v557 >> 44 as u64;
    let mut v559: u32 = v558 as u32;
    let mut v560: u32 = v559.wrapping_mul(4294961144u32);
    let mut v561: u32 = v560.wrapping_add(v555);
    let mut v562: u64 = v561 as u64;
    let mut v563: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v564: u64 = v563.wrapping_add(v562);
    let mut v565: u64 = prefix_read_sized::<1>(ctx, v564);
    let mut v566: u64 = v565 & (255 as u64);
    prefix_write_sized::<1>(ctx, v545, v566);
    let mut v568: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v569: u64 = v568
        .wrapping_add(7 as u64);
    let mut v570: u64 = prefix_read_sized::<1>(ctx, v569);
    let mut v571: u32 = v570 as u32;
    let mut v572: u32 = v571 & 255u32;
    let mut v573: u32 = v572 ^ 50u32;
    let mut v574: u32 = v573 << 1 as u64;
    let mut v575: u32 = v574 & 204u32;
    let mut v576: u32 = v573.wrapping_sub(v575);
    let mut v577: u32 = v576 << 8 as u64;
    let mut v578: u32 = v577.wrapping_add(4041565696u32);
    let mut v579: u32 = v578 ^ 2941974905u32;
    let mut v580: u32 = v576 << 9 as u64;
    let mut v581: u32 = v580.wrapping_add(3788164096u32);
    let mut v582: u32 = v581 & 2743025152u32;
    let mut v583: u32 = v582 ^ 2705984512u32;
    let mut v584: u32 = v579.wrapping_add(2690032263u32);
    let mut v585: u32 = v584.wrapping_add(v583);
    let mut v586: u32 = (v585 as u64 >> 8 as u64)
        as u32;
    let mut v587: u32 = (v585 as u64 >> 7 as u64)
        as u32;
    let mut v588: u32 = v587 & 23332582u32;
    let mut v589: u32 = v586.wrapping_add(1655833459u32);
    let mut v590: u32 = v589.wrapping_sub(v588);
    let mut v591: u32 = v590 ^ 1655833459u32;
    let mut v592: u32 = v591.wrapping_mul(5621u32);
    let mut v593: u32 = v592 ^ 3051061151u32;
    let mut v594: u32 = v591.wrapping_mul(11242u32);
    let mut v595: u32 = v594 & 1807155006u32;
    let mut v596: u32 = v595.wrapping_add(1243906145u32);
    let mut v597: u32 = v596.wrapping_add(v593);
    let mut v598: u64 = v597 as u64;
    let mut v599: u64 = v598
        .wrapping_mul(2859588109 as u64);
    let mut v600: u64 = v599 >> 44 as u64;
    let mut v601: u32 = v600 as u32;
    let mut v602: u32 = v601.wrapping_mul(4294961144u32);
    let mut v603: u32 = v602.wrapping_add(v597);
    let mut v604: u64 = v603 as u64;
    let mut v605: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v606: u64 = v605.wrapping_add(v604);
    let mut v607: u64 = prefix_read_sized::<1>(ctx, v606);
    let mut v608: u64 = v607 & (255 as u64);
    prefix_write_sized::<1>(ctx, v569, v608);
    let mut v610: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v611: u64 = v610
        .wrapping_add(8 as u64);
    let mut v612: u64 = prefix_read_sized::<1>(ctx, v611);
    let mut v613: u32 = v612 as u32;
    let mut v614: u32 = v613 & 255u32;
    let mut v615: u32 = v614 ^ 4260855797u32;
    let mut v616: u32 = v613 << 1 as u64;
    let mut v617: u32 = v616 & 398u32;
    let mut v618: u32 = v617 ^ 4u32;
    let mut v619: u32 = v618.wrapping_add(v615);
    let mut v620: u32 = v619.wrapping_mul(5621u32);
    let mut v621: u32 = v620.wrapping_add(2794461879u32);
    let mut v622: u64 = v621 as u64;
    let mut v623: u64 = v622
        .wrapping_mul(2859588109 as u64);
    let mut v624: u64 = v623 >> 44 as u64;
    let mut v625: u32 = v624 as u32;
    let mut v626: u32 = v625.wrapping_mul(4294961144u32);
    let mut v627: u32 = v626.wrapping_add(v621);
    let mut v628: u64 = v627 as u64;
    let mut v629: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v630: u64 = v629.wrapping_add(v628);
    let mut v631: u64 = prefix_read_sized::<1>(ctx, v630);
    let mut v632: u64 = v402 & (255 as u64);
    prefix_write_sized::<1>(ctx, v611, v632);
    let mut v634: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v635: u64 = v634
        .wrapping_add(8 as u64);
    let mut v636: u64 = prefix_read_sized::<1>(ctx, v635);
    let mut v637: u64 = v631 ^ v636;
    let mut v638: u64 = v637 ^ v402;
    let mut v639: u64 = v638 & (255 as u64);
    prefix_write_sized::<1>(ctx, v635, v639);
    let mut v641: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v642: u64 = v641
        .wrapping_add(9 as u64);
    let mut v643: u64 = prefix_read_sized::<1>(ctx, v642);
    let mut v644: u32 = v643 as u32;
    let mut v645: u32 = v644 & 255u32;
    let mut v646: u32 = v645 ^ 3690806991u32;
    let mut v647: u32 = v644 << 1 as u64;
    let mut v648: u32 = v647 & 506u32;
    let mut v649: u32 = v648 ^ 96u32;
    let mut v650: u32 = v649.wrapping_add(v646);
    let mut v651: u32 = v650.wrapping_mul(5621u32);
    let mut v652: u32 = v651.wrapping_add(2992680457u32);
    let mut v653: u64 = v652 as u64;
    let mut v654: u64 = v653
        .wrapping_mul(2859588109 as u64);
    let mut v655: u64 = v654 >> 44 as u64;
    let mut v656: u32 = v655 as u32;
    let mut v657: u32 = v656.wrapping_mul(4294961144u32);
    let mut v658: u32 = v657.wrapping_add(v652);
    let mut v659: u64 = v658 as u64;
    let mut v660: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v661: u64 = v660.wrapping_add(v659);
    let mut v662: u64 = prefix_read_sized::<1>(ctx, v661);
    let mut v663: u64 = v662 & (255 as u64);
    prefix_write_sized::<1>(ctx, v642, v663);
    let mut v665: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v666: u64 = v665
        .wrapping_add(10 as u64);
    let mut v667: u64 = prefix_read_sized::<1>(ctx, v666);
    let mut v668: u32 = v667 as u32;
    let mut v669: u32 = v668 << 1 as u64;
    let mut v670: u32 = v669 & 254u32;
    let mut v671: u32 = v670 ^ 100u32;
    let mut v672: u32 = v668 & 255u32;
    let mut v673: u32 = v672 ^ 4227632973u32;
    let mut v674: u32 = v671.wrapping_add(v673);
    let mut v675: u32 = v674.wrapping_mul(5621u32);
    let mut v676: u32 = v675.wrapping_add(560854943u32);
    let mut v677: u64 = v676 as u64;
    let mut v678: u64 = v677
        .wrapping_mul(2859588109 as u64);
    let mut v679: u64 = v678 >> 45 as u64;
    let mut v680: u32 = v679 as u32;
    let mut v681: u32 = v680.wrapping_mul(4294954992u32);
    let mut v682: u32 = v681.wrapping_add(v676);
    let mut v683: u32 = v682 ^ 4026393574u32;
    let mut v684: u32 = v682 << 1 as u64;
    let mut v685: u32 = v684 & 18380u32;
    let mut v686: u32 = v685.wrapping_add(v683);
    let mut v687: u32 = v686.wrapping_add(268573722u32);
    let mut v688: u8 = ((v687 < 6152 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v689: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v690: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v691: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v692: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v693: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v694: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v695: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v696: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v697: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v698: u64 = (if v688 as i32 != 0 {
        1986002304 as u64
    } else {
        1985996152 as u64
    }) as u64;
    let mut v699: u32 = v698 as u32;
    let mut v700: u32 = v686.wrapping_add(2577538714u32);
    let mut v701: u32 = v700.wrapping_add(v699);
    let mut v702: u64 = v701 as u64;
    let mut v703: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v704: u64 = v703.wrapping_add(v702);
    let mut v705: u64 = prefix_read_sized::<1>(ctx, v704);
    let mut v706: u64 = v705 & (255 as u64);
    prefix_write_sized::<1>(ctx, v666, v706);
    let mut v708: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v709: u64 = v708
        .wrapping_add(11 as u64);
    let mut v710: u64 = prefix_read_sized::<1>(ctx, v709);
    let mut v711: u32 = v710 as u32;
    let mut v712: u32 = v711 & 255u32;
    let mut v713: u32 = v712 ^ 4224630729u32;
    let mut v714: u32 = v711 << 1 as u64;
    let mut v715: u32 = v714 & 502u32;
    let mut v716: u32 = v715 ^ 100u32;
    let mut v717: u32 = v716.wrapping_add(v713);
    let mut v718: u32 = v717.wrapping_mul(5621u32);
    let mut v719: u32 = v718.wrapping_add(256599283u32);
    let mut v720: u64 = v719 as u64;
    let mut v721: u64 = v720
        .wrapping_mul(2859588109 as u64);
    let mut v722: u64 = v721 >> 44 as u64;
    let mut v723: u32 = v722 as u32;
    let mut v724: u32 = v723.wrapping_mul(4294961144u32);
    let mut v725: u32 = v724.wrapping_add(v719);
    let mut v726: u64 = v725 as u64;
    let mut v727: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v728: u64 = v727.wrapping_add(v726);
    let mut v729: u64 = prefix_read_sized::<1>(ctx, v728);
    let mut v730: u64 = v729 & (255 as u64);
    prefix_write_sized::<1>(ctx, v709, v730);
    let mut v732: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v733: u64 = v732
        .wrapping_add(12 as u64);
    let mut v734: u64 = prefix_read_sized::<1>(ctx, v733);
    let mut v735: u32 = v734 as u32;
    let mut v736: u32 = v735 & 255u32;
    let mut v737: u32 = v736 ^ 2485957741u32;
    let mut v738: u32 = v735 << 1 as u64;
    let mut v739: u32 = v738 & 190u32;
    let mut v740: u32 = v739 ^ 36u32;
    let mut v741: u32 = v740.wrapping_add(v737);
    let mut v742: u32 = v741.wrapping_mul(5621u32);
    let mut v743: u32 = v742.wrapping_add(2287226175u32);
    let mut v744: u64 = v743 as u64;
    let mut v745: u64 = v744
        .wrapping_mul(2859588109 as u64);
    let mut v746: u64 = v745 >> 44 as u64;
    let mut v747: u32 = v746 as u32;
    let mut v748: u32 = v747.wrapping_mul(4294961144u32);
    let mut v749: u32 = v748.wrapping_add(v743);
    let mut v750: u64 = v749 as u64;
    let mut v751: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v752: u64 = v751.wrapping_add(v750);
    let mut v753: u64 = prefix_read_sized::<1>(ctx, v752);
    let mut v754: u64 = v753 & (255 as u64);
    prefix_write_sized::<1>(ctx, v733, v754);
    let mut v756: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v757: u64 = v756
        .wrapping_add(13 as u64);
    let mut v758: u64 = prefix_read_sized::<1>(ctx, v757);
    let mut v759: u32 = v758 as u32;
    let mut v760: u32 = v759 & 255u32;
    let mut v761: u32 = v760 ^ 2675957391u32;
    let mut v762: u32 = v759 << 1 as u64;
    let mut v763: u32 = v762 & 378u32;
    let mut v764: u32 = v763 ^ 96u32;
    let mut v765: u32 = v764.wrapping_add(v761);
    let mut v766: u32 = v765.wrapping_mul(5621u32);
    let mut v767: u32 = v766.wrapping_add(3745712969u32);
    let mut v768: u64 = v767 as u64;
    let mut v769: u64 = v768
        .wrapping_mul(2859588109 as u64);
    let mut v770: u64 = v769 >> 44 as u64;
    let mut v771: u32 = v770 as u32;
    let mut v772: u32 = v771.wrapping_mul(4294961144u32);
    let mut v773: u32 = v772.wrapping_add(v767);
    let mut v774: u64 = v773 as u64;
    let mut v775: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v776: u64 = v775.wrapping_add(v774);
    let mut v777: u64 = prefix_read_sized::<1>(ctx, v776);
    let mut v778: u64 = v777 & (255 as u64);
    prefix_write_sized::<1>(ctx, v757, v778);
    let mut v780: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v781: u64 = v780
        .wrapping_add(14 as u64);
    let mut v782: u64 = prefix_read_sized::<1>(ctx, v781);
    let mut v783: u32 = v782 as u32;
    let mut v784: u32 = v783 & 255u32;
    let mut v785: u32 = v784 ^ 4219109145u32;
    let mut v786: u32 = v783 << 1 as u64;
    let mut v787: u32 = v786 & 86u32;
    let mut v788: u32 = v787 ^ 68u32;
    let mut v789: u32 = v788.wrapping_add(v785);
    let mut v790: u32 = v789.wrapping_mul(5621u32);
    let mut v791: u32 = v790.wrapping_add(1228831747u32);
    let mut v792: u64 = v791 as u64;
    let mut v793: u64 = v792
        .wrapping_mul(2859588109 as u64);
    let mut v794: u64 = v793 >> 44 as u64;
    let mut v795: u32 = v794 as u32;
    let mut v796: u32 = v795.wrapping_mul(4294961144u32);
    let mut v797: u32 = v796.wrapping_add(v791);
    let mut v798: u64 = v797 as u64;
    let mut v799: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v800: u64 = v799.wrapping_add(v798);
    let mut v801: u64 = prefix_read_sized::<1>(ctx, v800);
    let mut v802: u64 = v801 & (255 as u64);
    prefix_write_sized::<1>(ctx, v781, v802);
    let mut v804: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v805: u64 = v804
        .wrapping_add(15 as u64);
    let mut v806: u64 = prefix_read_sized::<1>(ctx, v805);
    let mut v807: u32 = v806 as u32;
    let mut v808: u32 = v807 & 255u32;
    let mut v809: u32 = v808 ^ 3889140716u32;
    let mut v810: u32 = v807 << 1 as u64;
    let mut v811: u32 = v810 & 444u32;
    let mut v812: u32 = v811 ^ 36u32;
    let mut v813: u32 = v812.wrapping_add(v809);
    let mut v814: u32 = v813.wrapping_mul(5621u32);
    let mut v815: u32 = v814.wrapping_add(555679156u32);
    let mut v816: u64 = v815 as u64;
    let mut v817: u64 = v816
        .wrapping_mul(2859588109 as u64);
    let mut v818: u64 = v817 >> 44 as u64;
    let mut v819: u32 = v818 as u32;
    let mut v820: u32 = v819.wrapping_mul(4294961144u32);
    let mut v821: u32 = v820.wrapping_add(v815);
    let mut v822: u64 = v821 as u64;
    let mut v823: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v824: u64 = v823.wrapping_add(v822);
    let mut v825: u64 = prefix_read_sized::<1>(ctx, v824);
    let mut v826: u64 = v825 & (255 as u64);
    prefix_write_sized::<1>(ctx, v805, v826);
    let mut v828: u64 = v1
        .wrapping_add(18446744073709549144 as u64);
    let mut v829: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v830: u64 = v829
        .wrapping_add(11501889725187965699 as u64);
    let mut v831: u64 = prefix_read_sized::<1>(ctx, v830);
    let mut v832: u32 = v831 as u32;
    let mut v833: u32 = v832 & 255u32;
    let mut v834: u32 = v833 ^ 998156749u32;
    let mut v835: u32 = v833 << 1 as u64;
    let mut v836: u32 = v835 ^ 100u32;
    let mut v837: u32 = v836.wrapping_add(v834);
    let mut v838: u32 = v837.wrapping_mul(5621u32);
    let mut v839: u32 = v838.wrapping_add(2914917151u32);
    let mut v840: u64 = v839 as u64;
    let mut v841: u64 = v840
        .wrapping_mul(2859588109 as u64);
    let mut v842: u64 = v841 >> 44 as u64;
    let mut v843: u32 = v842 as u32;
    let mut v844: u32 = v843.wrapping_mul(4294961144u32);
    let mut v845: u32 = v844.wrapping_add(v839);
    let mut v846: u64 = v845 as u64;
    let mut v847: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v848: u64 = v847.wrapping_add(v846);
    let mut v849: u64 = prefix_read_sized::<1>(ctx, v848);
    let mut v850: u64 = v849 & (255 as u64);
    prefix_write_sized::<1>(ctx, v830, v850);
    let mut v852: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v853: u64 = v852
        .wrapping_add(11501889725187965700 as u64);
    let mut v854: u64 = prefix_read_sized::<1>(ctx, v853);
    let mut v855: u32 = v854 as u32;
    let mut v856: u32 = v855 & 255u32;
    let mut v857: u32 = v856 ^ 3664442973u32;
    let mut v858: u32 = v855 << 1 as u64;
    let mut v859: u32 = v858 & 222u32;
    let mut v860: u32 = v859 ^ 68u32;
    let mut v861: u32 = v860.wrapping_add(v857);
    let mut v862: u32 = v861.wrapping_mul(5621u32);
    let mut v863: u32 = v862.wrapping_add(861127663u32);
    let mut v864: u64 = v863 as u64;
    let mut v865: u64 = v864
        .wrapping_mul(2859588109 as u64);
    let mut v866: u64 = v865 >> 44 as u64;
    let mut v867: u32 = v866 as u32;
    let mut v868: u32 = v867.wrapping_mul(4294961144u32);
    let mut v869: u32 = v868.wrapping_add(v863);
    let mut v870: u64 = v869 as u64;
    let mut v871: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v872: u64 = v871.wrapping_add(v870);
    let mut v873: u64 = prefix_read_sized::<1>(ctx, v872);
    let mut v874: u64 = v873 & (255 as u64);
    prefix_write_sized::<1>(ctx, v853, v874);
    let mut v876: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v877: u64 = v876
        .wrapping_add(11501889725187965701 as u64);
    let mut v878: u64 = prefix_read_sized::<1>(ctx, v877);
    let mut v879: u32 = v878 as u32;
    let mut v880: u32 = v879 & 255u32;
    let mut v881: u32 = v880 ^ 3757833669u32;
    let mut v882: u32 = v879 << 1 as u64;
    let mut v883: u32 = v882 & 494u32;
    let mut v884: u32 = v883 ^ 100u32;
    let mut v885: u32 = v884.wrapping_add(v881);
    let mut v886: u32 = v885.wrapping_mul(5621u32);
    let mut v887: u32 = v886.wrapping_add(4192822983u32);
    let mut v888: u64 = v887 as u64;
    let mut v889: u64 = v888
        .wrapping_mul(2859588109 as u64);
    let mut v890: u64 = v889 >> 44 as u64;
    let mut v891: u32 = v890 as u32;
    let mut v892: u32 = v891.wrapping_mul(4294961144u32);
    let mut v893: u32 = v892.wrapping_add(v887);
    let mut v894: u64 = v893 as u64;
    let mut v895: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v896: u64 = v895.wrapping_add(v894);
    let mut v897: u64 = prefix_read_sized::<1>(ctx, v896);
    let mut v898: u64 = v897 & (255 as u64);
    prefix_write_sized::<1>(ctx, v877, v898);
    let mut v900: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v901: u64 = v900
        .wrapping_add(11501889725187965702 as u64);
    let mut v902: u64 = prefix_read_sized::<1>(ctx, v901);
    let mut v903: u64 = v902 & (255 as u64);
    let mut v904: u64 = v903 ^ (779875911 as u64);
    let mut v905: u64 = v902 << 1 as u64;
    let mut v906: u64 = v905 & (234 as u64);
    let mut v907: u64 = v906 ^ (96 as u64);
    let mut v908: u64 = v907.wrapping_add(v904);
    let mut v909: u32 = v908 as u32;
    let mut v910: u32 = v909.wrapping_mul(5621u32);
    let mut v911: u32 = v910.wrapping_add(1510883377u32);
    let mut v912: u64 = v911 as u64;
    let mut v913: u64 = v912
        .wrapping_mul(2859588109 as u64);
    let mut v914: u64 = v913 >> 44 as u64;
    let mut v915: u32 = v914 as u32;
    let mut v916: u32 = v915.wrapping_mul(4294961144u32);
    let mut v917: u32 = v916.wrapping_add(v911);
    let mut v918: u64 = v917 as u64;
    let mut v919: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v920: u64 = v919.wrapping_add(v918);
    let mut v921: u64 = prefix_read_sized::<1>(ctx, v920);
    let mut v922: u64 = v921 & (255 as u64);
    prefix_write_sized::<1>(ctx, v901, v922);
    let mut v924: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v925: u64 = v924
        .wrapping_add(11501889725187965703 as u64);
    let mut v926: u64 = prefix_read_sized::<1>(ctx, v925);
    let mut v927: u64 = v926 & (255 as u64);
    let mut v928: u64 = v927 ^ (1966865621 as u64);
    let mut v929: u64 = v926 << 1 as u64;
    let mut v930: u64 = v929 & (462 as u64);
    let mut v931: u64 = v930 ^ (68 as u64);
    let mut v932: u64 = v931.wrapping_add(v928);
    let mut v933: u32 = v932 as u32;
    let mut v934: u32 = v933.wrapping_mul(5621u32);
    let mut v935: u32 = v934.wrapping_add(3821058839u32);
    let mut v936: u64 = v935 as u64;
    let mut v937: u64 = v936
        .wrapping_mul(2859588109 as u64);
    let mut v938: u64 = v937 >> 44 as u64;
    let mut v939: u32 = v938 as u32;
    let mut v940: u32 = v939.wrapping_mul(4294961144u32);
    let mut v941: u32 = v940.wrapping_add(v935);
    let mut v942: u64 = v941 as u64;
    let mut v943: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v944: u64 = v943.wrapping_add(v942);
    let mut v945: u64 = prefix_read_sized::<1>(ctx, v944);
    let mut v946: u64 = v945 & (255 as u64);
    prefix_write_sized::<1>(ctx, v925, v946);
    let mut v948: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v949: u64 = v948
        .wrapping_add(11501889725187965704 as u64);
    let mut v950: u64 = prefix_read_sized::<1>(ctx, v949);
    let mut v951: u32 = v950 as u32;
    let mut v952: u32 = v951 & 255u32;
    let mut v953: u32 = v952 ^ 2680143299u32;
    let mut v954: u32 = v951 << 1 as u64;
    let mut v955: u32 = v954 & 482u32;
    let mut v956: u32 = v955 ^ 96u32;
    let mut v957: u32 = v956.wrapping_add(v953);
    let mut v958: u32 = v957.wrapping_mul(5621u32);
    let mut v959: u32 = v958.wrapping_add(1691560581u32);
    let mut v960: u64 = v959 as u64;
    let mut v961: u64 = v960
        .wrapping_mul(2859588109 as u64);
    let mut v962: u64 = v961 >> 44 as u64;
    let mut v963: u32 = v962 as u32;
    let mut v964: u32 = v963.wrapping_mul(4294961144u32);
    let mut v965: u32 = v964.wrapping_add(v959);
    let mut v966: u64 = v965 as u64;
    let mut v967: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v968: u64 = v967.wrapping_add(v966);
    let mut v969: u64 = prefix_read_sized::<1>(ctx, v968);
    let mut v970: u64 = v969 & (255 as u64);
    prefix_write_sized::<1>(ctx, v949, v970);
    let mut v972: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v973: u64 = v972
        .wrapping_add(11501889725187965705 as u64);
    let mut v974: u64 = prefix_read_sized::<1>(ctx, v973);
    let mut v975: u32 = v974 as u32;
    let mut v976: u32 = v975 & 255u32;
    let mut v977: u32 = v976 ^ 4082084188u32;
    let mut v978: u32 = v975 << 1 as u64;
    let mut v979: u32 = v978 & 220u32;
    let mut v980: u32 = v979 ^ 68u32;
    let mut v981: u32 = v980.wrapping_add(v977);
    let mut v982: u32 = v981.wrapping_mul(5621u32);
    let mut v983: u32 = v982.wrapping_add(2646969060u32);
    let mut v984: u64 = v983 as u64;
    let mut v985: u64 = v984
        .wrapping_mul(2859588109 as u64);
    let mut v986: u64 = v985 >> 44 as u64;
    let mut v987: u32 = v986 as u32;
    let mut v988: u32 = v987.wrapping_mul(4294961144u32);
    let mut v989: u32 = v988.wrapping_add(v983);
    let mut v990: u64 = v989 as u64;
    let mut v991: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v992: u64 = v991.wrapping_add(v990);
    let mut v993: u64 = prefix_read_sized::<1>(ctx, v992);
    let mut v994: u64 = v993 & (255 as u64);
    prefix_write_sized::<1>(ctx, v973, v994);
    let mut v996: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v997: u64 = v996
        .wrapping_add(11501889725187965706 as u64);
    let mut v998: u64 = prefix_read_sized::<1>(ctx, v997);
    let mut v999: u32 = v998 as u32;
    let mut v1000: u32 = v999 & 255u32;
    let mut v1001: u32 = v1000 ^ 1409280973u32;
    let mut v1002: u32 = v1000 << 1 as u64;
    let mut v1003: u32 = v1002 ^ 100u32;
    let mut v1004: u32 = v1003.wrapping_add(v1001);
    let mut v1005: u32 = v1004.wrapping_mul(5621u32);
    let mut v1006: u32 = v1005.wrapping_add(2678059295u32);
    let mut v1007: u64 = v1006 as u64;
    let mut v1008: u64 = v1007
        .wrapping_mul(2859588109 as u64);
    let mut v1009: u64 = v1008 >> 44 as u64;
    let mut v1010: u32 = v1009 as u32;
    let mut v1011: u32 = v1010.wrapping_mul(4294961144u32);
    let mut v1012: u32 = v1011.wrapping_add(v1006);
    let mut v1013: u64 = v1012 as u64;
    let mut v1014: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1015: u64 = v1014.wrapping_add(v1013);
    let mut v1016: u64 = prefix_read_sized::<1>(ctx, v1015);
    let mut v1017: u64 = v1016 & (255 as u64);
    prefix_write_sized::<1>(ctx, v997, v1017);
    let mut v1019: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1020: u64 = v1019
        .wrapping_add(11501889725187965707 as u64);
    let mut v1021: u64 = prefix_read_sized::<1>(ctx, v1020);
    let mut v1022: u32 = v1021 as u32;
    let mut v1023: u32 = v1022 & 255u32;
    let mut v1024: u32 = v1023 ^ 4253011928u32;
    let mut v1025: u32 = v1022 << 1 as u64;
    let mut v1026: u32 = v1025 & 468u32;
    let mut v1027: u32 = v1026 ^ 68u32;
    let mut v1028: u32 = v1027.wrapping_add(v1024);
    let mut v1029: u32 = v1028.wrapping_mul(5621u32);
    let mut v1030: u32 = v1029.wrapping_add(3934816824u32);
    let mut v1031: u64 = v1030 as u64;
    let mut v1032: u64 = v1031
        .wrapping_mul(2859588109 as u64);
    let mut v1033: u64 = v1032 >> 44 as u64;
    let mut v1034: u32 = v1033 as u32;
    let mut v1035: u32 = v1034.wrapping_mul(4294961144u32);
    let mut v1036: u32 = v1035.wrapping_add(v1030);
    let mut v1037: u64 = v1036 as u64;
    let mut v1038: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1039: u64 = v1038.wrapping_add(v1037);
    let mut v1040: u64 = prefix_read_sized::<1>(ctx, v1039);
    let mut v1041: u64 = v1040 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1020, v1041);
    let mut v1043: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1044: u64 = v1043
        .wrapping_add(11501889725187965708 as u64);
    let mut v1045: u64 = prefix_read_sized::<1>(ctx, v1044);
    let mut v1046: u32 = v1045 as u32;
    let mut v1047: u32 = v1046 & 255u32;
    let mut v1048: u32 = v1047 ^ 4268444633u32;
    let mut v1049: u32 = v1046 << 1 as u64;
    let mut v1050: u32 = v1049 & 470u32;
    let mut v1051: u32 = v1050 ^ 68u32;
    let mut v1052: u32 = v1051.wrapping_add(v1048);
    let mut v1053: u32 = v1052.wrapping_mul(5621u32);
    let mut v1054: u32 = v1053.wrapping_add(3086927939u32);
    let mut v1055: u64 = v1054 as u64;
    let mut v1056: u64 = v1055
        .wrapping_mul(2859588109 as u64);
    let mut v1057: u64 = v1056 >> 44 as u64;
    let mut v1058: u32 = v1057 as u32;
    let mut v1059: u32 = v1058.wrapping_mul(4294961144u32);
    let mut v1060: u32 = v1059.wrapping_add(v1054);
    let mut v1061: u64 = v1060 as u64;
    let mut v1062: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1063: u64 = v1062.wrapping_add(v1061);
    let mut v1064: u64 = prefix_read_sized::<1>(ctx, v1063);
    let mut v1065: u64 = v1064 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1044, v1065);
    let mut v1067: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1068: u64 = v1067
        .wrapping_add(11501889725187965709 as u64);
    let mut v1069: u64 = prefix_read_sized::<1>(ctx, v1068);
    let mut v1070: u32 = v1069 as u32;
    let mut v1071: u32 = v1070 & 255u32;
    let mut v1072: u32 = v1071 ^ 4265584129u32;
    let mut v1073: u32 = v1070 << 1 as u64;
    let mut v1074: u32 = v1073 & 102u32;
    let mut v1075: u32 = v1074 ^ 100u32;
    let mut v1076: u32 = v1075.wrapping_add(v1072);
    let mut v1077: u32 = v1076.wrapping_mul(5621u32);
    let mut v1078: u32 = v1077.wrapping_add(1985771867u32);
    let mut v1079: u64 = v1078 as u64;
    let mut v1080: u64 = v1079
        .wrapping_mul(2859588109 as u64);
    let mut v1081: u64 = v1080 >> 44 as u64;
    let mut v1082: u32 = v1081 as u32;
    let mut v1083: u32 = v1082.wrapping_mul(4294961144u32);
    let mut v1084: u32 = v1083.wrapping_add(v1078);
    let mut v1085: u64 = v1084 as u64;
    let mut v1086: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1087: u64 = v1086.wrapping_add(v1085);
    let mut v1088: u64 = prefix_read_sized::<1>(ctx, v1087);
    let mut v1089: u64 = v1088 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1068, v1089);
    let mut v1091: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1092: u64 = v1091
        .wrapping_add(11501889725187965710 as u64);
    let mut v1093: u64 = prefix_read_sized::<1>(ctx, v1092);
    let mut v1094: u64 = v1093 & (255 as u64);
    let mut v1095: u64 = v1094 ^ (666884013 as u64);
    let mut v1096: u64 = v1093 << 1 as u64;
    let mut v1097: u64 = v1096 & (318 as u64);
    let mut v1098: u64 = v1097 ^ (36 as u64);
    let mut v1099: u64 = v1098.wrapping_add(v1095);
    let mut v1100: u32 = v1099 as u32;
    let mut v1101: u32 = v1100.wrapping_mul(5621u32);
    let mut v1102: u32 = v1101.wrapping_add(983519487u32);
    let mut v1103: u64 = v1102 as u64;
    let mut v1104: u64 = v1103
        .wrapping_mul(2859588109 as u64);
    let mut v1105: u64 = v1104 >> 44 as u64;
    let mut v1106: u32 = v1105 as u32;
    let mut v1107: u32 = v1106.wrapping_mul(4294961144u32);
    let mut v1108: u32 = v1107.wrapping_add(v1102);
    let mut v1109: u64 = v1108 as u64;
    let mut v1110: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1111: u64 = v1110.wrapping_add(v1109);
    let mut v1112: u64 = prefix_read_sized::<1>(ctx, v1111);
    let mut v1113: u64 = v1112 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1092, v1113);
    let mut v1115: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1116: u64 = v1115
        .wrapping_add(11501889725187965711 as u64);
    let mut v1117: u64 = prefix_read_sized::<1>(ctx, v1116);
    let mut v1118: u64 = v1117 & (255 as u64);
    let mut v1119: u64 = v1118 ^ (771562581 as u64);
    let mut v1120: u64 = v1117 << 1 as u64;
    let mut v1121: u64 = v1120 & (206 as u64);
    let mut v1122: u64 = v1121 ^ (68 as u64);
    let mut v1123: u64 = v1122.wrapping_add(v1119);
    let mut v1124: u32 = v1123 as u32;
    let mut v1125: u32 = v1124.wrapping_mul(5621u32);
    let mut v1126: u32 = v1125.wrapping_add(995628439u32);
    let mut v1127: u64 = v1126 as u64;
    let mut v1128: u64 = v1127
        .wrapping_mul(2859588109 as u64);
    let mut v1129: u64 = v1128 >> 44 as u64;
    let mut v1130: u32 = v1129 as u32;
    let mut v1131: u32 = v1130.wrapping_mul(4294961144u32);
    let mut v1132: u32 = v1131.wrapping_add(v1126);
    let mut v1133: u64 = v1132 as u64;
    let mut v1134: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1135: u64 = v1134.wrapping_add(v1133);
    let mut v1136: u64 = prefix_read_sized::<1>(ctx, v1135);
    let mut v1137: u64 = v1136 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1116, v1137);
    let mut v1139: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1140: u64 = v1139
        .wrapping_add(11501889725187965712 as u64);
    let mut v1141: u64 = prefix_read_sized::<1>(ctx, v1140);
    let mut v1142: u64 = v1141 & (255 as u64);
    let mut v1143: u64 = v1142 ^ (402522089 as u64);
    let mut v1144: u64 = v1141 << 1 as u64;
    let mut v1145: u64 = v1144 & (438 as u64);
    let mut v1146: u64 = v1145 ^ (36 as u64);
    let mut v1147: u64 = v1146.wrapping_add(v1143);
    let mut v1148: u32 = v1147 as u32;
    let mut v1149: u32 = v1148.wrapping_mul(5621u32);
    let mut v1150: u32 = v1149.wrapping_add(903209875u32);
    let mut v1151: u64 = v1150 as u64;
    let mut v1152: u64 = v1151
        .wrapping_mul(2859588109 as u64);
    let mut v1153: u64 = v1152 >> 44 as u64;
    let mut v1154: u32 = v1153 as u32;
    let mut v1155: u32 = v1154.wrapping_mul(4294961144u32);
    let mut v1156: u32 = v1155.wrapping_add(v1150);
    let mut v1157: u64 = v1156 as u64;
    let mut v1158: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1159: u64 = v1158.wrapping_add(v1157);
    let mut v1160: u64 = prefix_read_sized::<1>(ctx, v1159);
    let mut v1161: u64 = v1160 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1140, v1161);
    let mut v1163: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1164: u64 = v1163
        .wrapping_add(11501889725187965713 as u64);
    let mut v1165: u64 = prefix_read_sized::<1>(ctx, v1164);
    let mut v1166: u64 = v1165 & (255 as u64);
    let mut v1167: u64 = v1166 ^ (201195483 as u64);
    let mut v1168: u64 = v1165 << 1 as u64;
    let mut v1169: u64 = v1168 & (466 as u64);
    let mut v1170: u64 = v1169 ^ (64 as u64);
    let mut v1171: u64 = v1170.wrapping_add(v1167);
    let mut v1172: u32 = v1171 as u32;
    let mut v1173: u32 = v1172.wrapping_mul(5621u32);
    let mut v1174: u32 = v1173.wrapping_add(2983505965u32);
    let mut v1175: u64 = v1174 as u64;
    let mut v1176: u64 = v1175
        .wrapping_mul(2859588109 as u64);
    let mut v1177: u64 = v1176 >> 44 as u64;
    let mut v1178: u32 = v1177 as u32;
    let mut v1179: u32 = v1178.wrapping_mul(4294961144u32);
    let mut v1180: u32 = v1179.wrapping_add(v1174);
    let mut v1181: u64 = v1180 as u64;
    let mut v1182: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1183: u64 = v1182.wrapping_add(v1181);
    let mut v1184: u64 = prefix_read_sized::<1>(ctx, v1183);
    let mut v1185: u64 = v1184 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1164, v1185);
    let mut v1187: u64 = prefix_read_sized::<8>(ctx, v828);
    let mut v1188: u64 = v1187
        .wrapping_add(11501889725187965714 as u64);
    let mut v1189: u64 = prefix_read_sized::<1>(ctx, v1188);
    let mut v1190: u32 = v1189 as u32;
    let mut v1191: u32 = v1190 & 255u32;
    let mut v1192: u32 = v1191 ^ 1458535629u32;
    let mut v1193: u32 = v1191 << 1 as u64;
    let mut v1194: u32 = v1193 ^ 100u32;
    let mut v1195: u32 = v1194.wrapping_add(v1192);
    let mut v1196: u32 = v1195.wrapping_mul(5621u32);
    let mut v1197: u32 = v1196.wrapping_add(695544863u32);
    let mut v1198: u64 = v1197 as u64;
    let mut v1199: u64 = v1198
        .wrapping_mul(2859588109 as u64);
    let mut v1200: u64 = v1199 >> 44 as u64;
    let mut v1201: u32 = v1200 as u32;
    let mut v1202: u32 = v1201.wrapping_mul(4294961144u32);
    let mut v1203: u32 = v1202.wrapping_add(v1197);
    let mut v1204: u64 = v1203 as u64;
    let mut v1205: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v1206: u64 = v1205.wrapping_add(v1204);
    let mut v1207: u64 = prefix_read_sized::<1>(ctx, v1206);
    let mut v1208: u64 = v1207 & (255 as u64);
    prefix_write_sized::<1>(ctx, v1188, v1208);
    let mut v1210: u64 = v5 << 32 as u64;
    let mut v1211: u64 = (v1210 as i64 >> 30 as u64)
        as u64;
    let mut v1212: u64 = v1211.wrapping_add(v7);
    let mut v1213: u64 = prefix_read_sized::<4>(ctx, v1212);
    let mut v1214: u64 = v1213 << 32 as u64;
    let mut v1215: u64 = (v1214 as i64 >> 32 as u64)
        as u64;
    let mut v1216: u64 = p1
        .wrapping_add(2892191 as u64);
    let mut v1217: u64 = v1215.wrapping_add(v1216);
    let mut v1218: u8 = ((v1217 < v1216) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v1219: u64 = (18446744073706659424 as u64)
        .wrapping_sub(p1);
    let mut v1220: u64 = v1219 ^ v1215;
    let mut v1221: u64 = v1217 ^ v1216;
    let mut v1222: u64 = v1221 & v1220;
    let mut v1223: u8 = ((v1217 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1224: u8 = v1217 as u8;
    let mut v1225: u8 = (v1224 as u64 >> 4 as u64)
        as u8;
    let mut v1226: u8 = v1225 ^ v1224;
    let mut v1227: u8 = (v1226 as u64 >> 2 as u64)
        as u8;
    let mut v1228: u8 = v1227 ^ v1226;
    let mut v1229: u8 = (v1228 as u64 >> 1 as u64)
        as u8;
    let mut v1230: u8 = v1229 ^ v1228;
    let mut v1231: u64 = v5.wrapping_add(1 as u64);
    let mut v1232: u64 = v1231 & (4294967295 as u64);
    let mut v1233: u64 = p1
        .wrapping_add(2895984 as u64);
    *p0 = v1232;
    *v689 = v698;
    *v697 = 11501889725187965714 as u64;
    *v696 = 2086415839 as u64;
    *v695 = v1205;
    *v694 = v1217;
    *v0 = v1;
    *v2 = v3;
    *v693 = 2859588109 as u64;
    *v692 = v1233;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    let mut v1250: u8 = v1230 << 2 as u64;
    let mut v1251: u8 = v1250 & 4u8;
    let mut v1252: u8 = v1218;
    let mut v1253: u8 = v1251 | v1252;
    let mut v1254: u8 = v1253 ^ 4u8;
    let mut v1255: u64 = v1254 as u64;
    let mut v1256: u64 = (if v1223 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1257: u64 = v1217 >> 56 as u64;
    let mut v1258: u64 = v1257 & (128 as u64);
    let mut v1259: u64 = v1222 >> 52 as u64;
    let mut v1260: u64 = v1259 & (2048 as u64);
    let mut v1261: u64 = v1258 | v1256;
    let mut v1262: u64 = v1261 | v1260;
    let mut v1263: u64 = v1262 | v1255;
    *v691 = v1263;
    *v690 = 2245 as u64;
    let mut v1266: u64 = v1217.wrapping_sub(p1);
    return v1266;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3070(ctx: *mut super::prefix_context, 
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
    let mut v21: u32 = v2 as u32;
    let mut v22: u32 = v21.wrapping_mul(5621u32);
    let mut v23: u32 = v22.wrapping_add(1838448217u32);
    let mut v24: u64 = v23 as u64;
    let mut v25: u64 = v8.wrapping_mul(v24);
    let mut v26: u64 = v25 >> 44 as u64;
    let mut v27: u32 = v26 as u32;
    let mut v28: u32 = v27.wrapping_mul(4294961144u32);
    let mut v29: u32 = v28.wrapping_add(v23);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v4
        .wrapping_add(18446744073709551304 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32.wrapping_add(v30);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35 & 255u32;
    let mut v37: u32 = v36 ^ 4219305429u32;
    let mut v38: u32 = v35 << 1 as u64;
    let mut v39: u32 = v38 & 462u32;
    let mut v40: u32 = v39 ^ 68u32;
    let mut v41: u32 = v40.wrapping_add(v37);
    let mut v42: u32 = v41.wrapping_mul(5621u32);
    let mut v43: u32 = v42.wrapping_add(121151866u32);
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v8.wrapping_mul(v44);
    let mut v46: u64 = v45 >> 44 as u64;
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = v47.wrapping_mul(4294961144u32);
    let mut v49: u32 = v48.wrapping_add(v43);
    let mut v50: u64 = v49 as u64;
    let mut v51: u64 = v32.wrapping_add(v50);
    let mut v52: u64 = prefix_read_sized::<1>(ctx, v51);
    let mut v53: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v52 & (255 as u64);
    let mut v56: u64 = v55 ^ (50 as u64);
    let mut v57: u64 = v56
        .wrapping_add(1307565876 as u64);
    let mut v58: u64 = v56 << 1 as u64;
    let mut v59: u64 = v58 & (104 as u64);
    let mut v60: u64 = v57.wrapping_sub(v59);
    let mut v61: u64 = v2 & (4294967295 as u64);
    let mut v62: u8 = ((v61 == (2086416094 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v63: u64 = v2.wrapping_add(1 as u64);
    let mut v64: u32 = v21.wrapping_mul(6419u32);
    let mut v65: u32 = v64.wrapping_add(3335941681u32);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v66
        .wrapping_mul(125400505 as u64);
    let mut v68: u64 = v67 >> 40 as u64;
    let mut v69: u32 = v68 as u32;
    let mut v70: u32 = v69.wrapping_mul(4294958528u32);
    let mut v71: u32 = v70.wrapping_add(v65);
    let mut v72: u64 = v71 as u64;
    let mut v73: u64 = v63 & (4294967295 as u64);
    let mut v74: u32 = v0 as u32;
    let mut v75: u64 = v0 & (4294967295 as u64);
    let mut v76: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v77: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v78: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v79: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v80: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v81: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v82: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v83: u32 = v62 as u32;
    let mut v84: u32 = (if v62 as i32 != 0 {
        4294956567 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v85: u32 = v83.wrapping_add(v74);
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v72 << 2 as u64;
    let mut v88: u64 = v54.wrapping_add(v87);
    prefix_write_sized::<4>(ctx, v88, v60);
    let mut v90: u64 = v85 as i32 as u64;
    let mut v91: u64 = v90 << 2 as u64;
    let mut v92: u64 = v91.wrapping_add(v12);
    let mut v93: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v94: u64 = v93 << 32 as u64;
    let mut v95: u64 = (v94 as i64 >> 32 as u64)
        as u64;
    let mut v96: u64 = v95.wrapping_add(v10);
    let mut v97: u32 = v84.wrapping_add(v74);
    let mut v98: u8 = ((v97 < v84) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v99: u32 = v84 ^ v74;
    let mut v100: u32 = v99 ^ 4294967295u32;
    let mut v101: u32 = v97 ^ v84;
    let mut v102: u32 = v101 & v100;
    let mut v103: u8 = ((v97 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v104: u8 = v97 as u8;
    let mut v105: u8 = (v104 as u64 >> 4 as u64)
        as u8;
    let mut v106: u8 = v105 ^ v104;
    let mut v107: u8 = (v106 as u64 >> 2 as u64)
        as u8;
    let mut v108: u8 = v107 ^ v106;
    let mut v109: u8 = (v108 as u64 >> 1 as u64)
        as u8;
    let mut v110: u8 = v109 ^ v108;
    let mut v111: u64 = v97 as u64;
    *p0 = v111;
    *v82 = v72;
    *v81 = v96;
    *v1 = v73;
    *v80 = v54;
    *v79 = v86;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v78 = v75;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    let mut v128: u8 = v110 << 2 as u64;
    let mut v129: u8 = v128 & 4u8;
    let mut v130: u8 = v98;
    let mut v131: u8 = v129 | v130;
    let mut v132: u8 = v131 ^ 4u8;
    let mut v133: u64 = v132 as u64;
    let mut v134: u64 = (if v103 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v135: u32 = (v97 as u64 >> 24 as u64)
        as u32;
    let mut v136: u32 = v135 & 128u32;
    let mut v137: u64 = v136 as u64;
    let mut v138: u32 = (v102 as u64 >> 20 as u64)
        as u32;
    let mut v139: u32 = v138 & 2048u32;
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = v134 | v137;
    let mut v142: u64 = v141 | v140;
    let mut v143: u64 = v142 | v133;
    *v77 = v143;
    *v76 = 2245 as u64;
    let mut v146: u64 = v96.wrapping_sub(p1);
    return v146;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3135(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v0 << 32 as u64;
    let mut v30: u64 = v29
        .wrapping_add(46110768889856 as u64);
    let mut v31: u64 = (v30 as i64 >> 30 as u64)
        as u64;
    let mut v32: u64 = v18.wrapping_add(v31);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v33 << 32 as u64;
    let mut v35: u64 = (v34 as i64 >> 32 as u64)
        as u64;
    let mut v36: u64 = p1
        .wrapping_add(2896181 as u64);
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u8 = ((v37 < v36) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u64 = (18446744073706655434 as u64)
        .wrapping_sub(p1);
    let mut v40: u64 = v39 ^ v35;
    let mut v41: u64 = v37 ^ v36;
    let mut v42: u64 = v41 & v40;
    let mut v43: u8 = ((v37 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v44: u8 = v37 as u8;
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u64 = p1
        .wrapping_add(2896240 as u64);
    let mut v52: u64 = v37.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = 1604911169 as u64;
    *v4 = v5;
    *v6 = v7;
    *v8 = v37;
    *v9 = v10;
    *v11 = v12;
    *v13 = 2859588109 as u64;
    *v14 = v51;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v69: u8 = v50 << 2 as u64;
    let mut v70: u8 = v69 & 4u8;
    let mut v71: u8 = v38;
    let mut v72: u8 = v70 | v71;
    let mut v73: u8 = v72 ^ 4u8;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = (if v43 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v76: u64 = v37 >> 56 as u64;
    let mut v77: u64 = v76 & (128 as u64);
    let mut v78: u64 = v42 >> 52 as u64;
    let mut v79: u64 = v78 & (2048 as u64);
    let mut v80: u64 = v77 | v75;
    let mut v81: u64 = v80 | v79;
    let mut v82: u64 = v81 | v74;
    *v27 = v82;
    *v28 = 2245 as u64;
    return v52;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3170(ctx: *mut super::prefix_context, 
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
    let mut v24: u32 = v23.wrapping_mul(5621u32);
    let mut v25: u32 = v23.wrapping_mul(6419u32);
    let mut v26: u32 = v25.wrapping_add(1737965291u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(125400505 as u64);
    let mut v29: u64 = v28 >> 40 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294958528u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v33 << 2 as u64;
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u32 = v24.wrapping_add(2548268888u32);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v8.wrapping_mul(v40);
    let mut v42: u64 = v41 >> 44 as u64;
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43.wrapping_mul(4294961144u32);
    let mut v45: u32 = v44.wrapping_add(v39);
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v4
        .wrapping_add(18446744073709551304 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48.wrapping_add(v46);
    let mut v50: u64 = v38 & (255 as u64);
    let mut v51: u64 = v50 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v49, v51);
    let mut v53: u64 = v2 & (4294967295 as u64);
    let mut v54: u8 = ((v53 == (1604911424 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u64 = v2.wrapping_add(1 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v0 & (4294967295 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = v54 as u64;
    let mut v65: u64 = (if v54 as i32 != 0 {
        10737 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v66: u64 = v65.wrapping_add(v0);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v0.wrapping_add(v64);
    let mut v69: u64 = v68 << 32 as u64;
    let mut v70: u64 = v69
        .wrapping_add(46145128628224 as u64);
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v14);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = v75.wrapping_add(v10);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = v10 ^ v75;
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
    *p0 = v67;
    *v63 = v33;
    *v1 = v56;
    *v62 = v76;
    *v61 = v46;
    *v60 = v57;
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
pub(crate) unsafe fn temari_spc_key_setup_2c31f4(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551304 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v22
        .wrapping_add(1692 as u64);
    let mut v24: u64 = prefix_read_sized::<1>(ctx, v23);
    let mut v25: u64 = v24 & (255 as u64);
    let mut v26: u64 = v22
        .wrapping_add(3672 as u64);
    let mut v27: u64 = prefix_read_sized::<1>(ctx, v26);
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 50u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 248u32;
    let mut v33: u32 = v30.wrapping_sub(v32);
    let mut v34: u32 = v33 << 16 as u64;
    let mut v35: u64 = v22
        .wrapping_add(3596 as u64);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37 & 255u32;
    let mut v39: u32 = v38 ^ 50u32;
    let mut v40: u32 = v39 << 1 as u64;
    let mut v41: u32 = v40 & 428u32;
    let mut v42: u32 = v39.wrapping_sub(v41);
    let mut v43: u32 = v42 << 8 as u64;
    let mut v44: u32 = v34.wrapping_add(1216086016u32);
    let mut v45: u32 = v44 ^ 1216086016u32;
    let mut v46: u32 = v45 << 1 as u64;
    let mut v47: u32 = v46 & 856555520u32;
    let mut v48: u32 = v45.wrapping_add(428320353u32);
    let mut v49: u32 = v48.wrapping_sub(v47);
    let mut v50: u32 = v43.wrapping_add(748803584u32);
    let mut v51: u32 = v50 ^ 748803584u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 1831535104u32;
    let mut v54: u32 = v51.wrapping_add(915767560u32);
    let mut v55: u32 = v54.wrapping_sub(v53);
    let mut v56: u32 = v49 ^ 428320353u32;
    let mut v57: u32 = v55 ^ 915767560u32;
    let mut v58: u32 = v57 | v56;
    let mut v59: u32 = v58 << 1 as u64;
    let mut v60: u32 = v59 & 253158762u32;
    let mut v61: u32 = v58.wrapping_add(1200321205u32);
    let mut v62: u32 = v61.wrapping_sub(v60);
    let mut v63: u64 = v22
        .wrapping_add(615 as u64);
    let mut v64: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v65: u32 = v64 as u32;
    let mut v66: u32 = v65 & 255u32;
    let mut v67: u32 = v66 ^ 50u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 330u32;
    let mut v70: u32 = v67.wrapping_add(533855653u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v62 ^ 1200321205u32;
    let mut v73: u32 = v71 ^ 533855653u32;
    let mut v74: u32 = v72 | v73;
    let mut v75: u32 = v74 << 1 as u64;
    let mut v76: u32 = v75 & 8663628u32;
    let mut v77: u32 = v74.wrapping_sub(v76);
    let mut v78: u32 = v77 << 8 as u64;
    let mut v79: u64 = v22
        .wrapping_add(3558 as u64);
    let mut v80: u64 = prefix_read_sized::<1>(ctx, v79);
    let mut v81: u32 = v80 as u32;
    let mut v82: u32 = v81 & 255u32;
    let mut v83: u32 = v78.wrapping_add(3256428032u32);
    let mut v84: u32 = v83 ^ 3256428032u32;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 97320448u32;
    let mut v87: u32 = v84.wrapping_add(48660317u32);
    let mut v88: u32 = v87.wrapping_sub(v86);
    let mut v89: u64 = v22
        .wrapping_add(3103 as u64);
    let mut v90: u64 = prefix_read_sized::<1>(ctx, v89);
    let mut v91: u32 = v90 as u32;
    let mut v92: u32 = v91 & 255u32;
    let mut v93: u64 = v22
        .wrapping_add(3505 as u64);
    let mut v94: u64 = prefix_read_sized::<1>(ctx, v93);
    let mut v95: u64 = v94 & (255 as u64);
    let mut v96: u64 = v95 ^ (50 as u64);
    let mut v97: u64 = v96 << 1 as u64;
    let mut v98: u64 = v97 & (438 as u64);
    let mut v99: u64 = v96.wrapping_sub(v98);
    let mut v100: u32 = v99 as u32;
    let mut v101: u32 = v100.wrapping_add(2118597595u32);
    let mut v102: u64 = v22
        .wrapping_add(1768 as u64);
    let mut v103: u64 = prefix_read_sized::<1>(ctx, v102);
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = v104 & 255u32;
    let mut v106: u32 = v105 ^ 50u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 172u32;
    let mut v109: u32 = v106.wrapping_sub(v108);
    let mut v110: u32 = v109 << 16 as u64;
    let mut v111: u32 = v82 ^ 50u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 124u32;
    let mut v114: u32 = v111.wrapping_add(1946694718u32);
    let mut v115: u32 = v114.wrapping_sub(v113);
    let mut v116: u64 = v25 ^ (50 as u64);
    let mut v117: u64 = v116 << 1 as u64;
    let mut v118: u64 = v117 & (504 as u64);
    let mut v119: u64 = v116.wrapping_sub(v118);
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = v120.wrapping_add(229793276u32);
    let mut v122: u32 = v88 ^ 48660317u32;
    let mut v123: u32 = v121 ^ 229793276u32;
    let mut v124: u32 = v122 | v123;
    let mut v125: u64 = v124 as u64;
    let mut v126: u32 = v92 ^ 50u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 252u32;
    let mut v129: u32 = v126.wrapping_sub(v128);
    let mut v130: u32 = v129.wrapping_add(1675027582u32);
    let mut v131: u32 = v110.wrapping_add(3377856512u32);
    let mut v132: u32 = v131 ^ 3377856512u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 1372979200u32;
    let mut v135: u32 = v132.wrapping_add(1760293569u32);
    let mut v136: u32 = v135.wrapping_sub(v134);
    let mut v137: u32 = v130 << 8 as u64;
    let mut v138: u32 = v137 ^ 3605298688u32;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 1510615040u32;
    let mut v141: u32 = v138.wrapping_add(755307721u32);
    let mut v142: u32 = v141.wrapping_sub(v140);
    let mut v143: u32 = v136 ^ 1760293569u32;
    let mut v144: u32 = v142 ^ 755307721u32;
    let mut v145: u32 = v143 | v144;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 1619364114u32;
    let mut v148: u32 = v145.wrapping_add(809682057u32);
    let mut v149: u32 = v148.wrapping_sub(v147);
    let mut v150: u32 = v149 ^ 809682057u32;
    let mut v151: u32 = v115 ^ 1946694718u32;
    let mut v152: u32 = v150 | v151;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 4177802u32;
    let mut v155: u32 = v152.wrapping_sub(v154);
    let mut v156: u32 = v155 << 8 as u64;
    let mut v157: u32 = v156.wrapping_add(2682242304u32);
    let mut v158: u32 = v157 ^ 2682242304u32;
    let mut v159: u32 = v158 << 1 as u64;
    let mut v160: u32 = v159 & 4016199168u32;
    let mut v161: u32 = v158.wrapping_add(2008099785u32);
    let mut v162: u32 = v161.wrapping_sub(v160);
    let mut v163: u32 = v162 ^ 2008099785u32;
    let mut v164: u32 = v101 ^ 2118597595u32;
    let mut v165: u32 = v163 | v164;
    let mut v166: u64 = v165 as u64;
    let mut v167: u64 = v7
        .wrapping_add(18446744073709550104 as u64);
    prefix_write_sized::<8>(ctx, v167, v166);
    let mut v169: u64 = v22
        .wrapping_add(4825 as u64);
    let mut v170: u64 = prefix_read_sized::<1>(ctx, v169);
    let mut v171: u32 = v170 as u32;
    let mut v172: u32 = v171 & 255u32;
    let mut v173: u32 = v172 ^ 50u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174 & 262u32;
    let mut v176: u32 = v173.wrapping_sub(v175);
    let mut v177: u32 = v176 << 16 as u64;
    let mut v178: u64 = v22
        .wrapping_add(4218 as u64);
    let mut v179: u64 = prefix_read_sized::<1>(ctx, v178);
    let mut v180: u32 = v179 as u32;
    let mut v181: u32 = v180 & 255u32;
    let mut v182: u32 = v181 ^ 50u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 34u32;
    let mut v185: u32 = v182.wrapping_sub(v184);
    let mut v186: u32 = v185 << 8 as u64;
    let mut v187: u32 = v177.wrapping_add(629342208u32);
    let mut v188: u32 = v187 ^ 629342208u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 548274176u32;
    let mut v191: u32 = v188.wrapping_add(274141506u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u32 = v186.wrapping_add(2887979264u32);
    let mut v194: u32 = v193 ^ 2887979264u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 30159872u32;
    let mut v197: u32 = v194.wrapping_add(15080037u32);
    let mut v198: u32 = v197.wrapping_sub(v196);
    let mut v199: u32 = v192 ^ 274141506u32;
    let mut v200: u32 = v198 ^ 15080037u32;
    let mut v201: u32 = v200 | v199;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 422588108u32;
    let mut v204: u32 = v201.wrapping_add(1285035878u32);
    let mut v205: u32 = v204.wrapping_sub(v203);
    let mut v206: u64 = v22
        .wrapping_add(1783 as u64);
    let mut v207: u64 = prefix_read_sized::<1>(ctx, v206);
    let mut v208: u64 = v207 & (255 as u64);
    let mut v209: u64 = v208 ^ (50 as u64);
    let mut v210: u64 = v209 << 1 as u64;
    let mut v211: u64 = v210 & (412 as u64);
    let mut v212: u64 = v209.wrapping_sub(v211);
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213.wrapping_add(1041313998u32);
    let mut v215: u32 = v205 ^ 1285035878u32;
    let mut v216: u32 = v214 ^ 1041313998u32;
    let mut v217: u32 = v215 | v216;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 1344778u32;
    let mut v220: u32 = v217.wrapping_sub(v219);
    let mut v221: u32 = v220 << 8 as u64;
    let mut v222: u32 = v221.wrapping_add(2319615232u32);
    let mut v223: u32 = v222 ^ 2319615232u32;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 1738663424u32;
    let mut v226: u32 = v223.wrapping_add(869331744u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u64 = v22
        .wrapping_add(4074 as u64);
    let mut v229: u64 = prefix_read_sized::<1>(ctx, v228);
    let mut v230: u32 = v229 as u32;
    let mut v231: u32 = v230 & 255u32;
    let mut v232: u64 = v22
        .wrapping_add(5227 as u64);
    let mut v233: u64 = prefix_read_sized::<1>(ctx, v232);
    let mut v234: u32 = v233 as u32;
    let mut v235: u32 = v234 & 255u32;
    let mut v236: u32 = v235 ^ 50u32;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 492u32;
    let mut v239: u32 = v236.wrapping_add(496262902u32);
    let mut v240: u32 = v239.wrapping_sub(v238);
    let mut v241: u32 = v227 ^ 869331744u32;
    let mut v242: u32 = v240 ^ 496262902u32;
    let mut v243: u32 = v241 | v242;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = v7
        .wrapping_add(18446744073709542912 as u64);
    prefix_write_sized::<8>(ctx, v245, v244);
    let mut v247: u64 = v22
        .wrapping_add(3414 as u64);
    let mut v248: u64 = prefix_read_sized::<1>(ctx, v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249 & 255u32;
    let mut v251: u32 = v250 ^ 50u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 140u32;
    let mut v254: u32 = v251.wrapping_sub(v253);
    let mut v255: u32 = v254 << 8 as u64;
    let mut v256: u32 = v231 ^ 50u32;
    let mut v257: u32 = v256 << 1 as u64;
    let mut v258: u32 = v257 & 90u32;
    let mut v259: u32 = v256.wrapping_sub(v258);
    let mut v260: u32 = v259 << 16 as u64;
    let mut v261: u64 = v22
        .wrapping_add(812 as u64);
    let mut v262: u64 = prefix_read_sized::<1>(ctx, v261);
    let mut v263: u64 = v262 & (255 as u64);
    let mut v264: u64 = v22
        .wrapping_add(5500 as u64);
    let mut v265: u64 = prefix_read_sized::<1>(ctx, v264);
    let mut v266: u32 = v265 as u32;
    let mut v267: u32 = v266 & 255u32;
    let mut v268: u32 = v260.wrapping_add(3140288512u32);
    let mut v269: u32 = v268 ^ 3140288512u32;
    let mut v270: u32 = v269 << 1 as u64;
    let mut v271: u32 = v270 & 1987837952u32;
    let mut v272: u32 = v269.wrapping_add(2067675639u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u32 = v255.wrapping_add(1208894976u32);
    let mut v275: u32 = v274 ^ 1208894976u32;
    let mut v276: u32 = v275 << 1 as u64;
    let mut v277: u32 = v276 & 60249600u32;
    let mut v278: u32 = v275.wrapping_add(1103866803u32);
    let mut v279: u32 = v278.wrapping_sub(v277);
    let mut v280: u32 = v273 ^ 2067675639u32;
    let mut v281: u32 = v279 ^ 1103866803u32;
    let mut v282: u32 = v281 | v280;
    let mut v283: u32 = v282 << 1 as u64;
    let mut v284: u32 = v283 & 2990119788u32;
    let mut v285: u32 = v282.wrapping_add(1495059894u32);
    let mut v286: u32 = v285.wrapping_sub(v284);
    let mut v287: u32 = v267 ^ 50u32;
    let mut v288: u32 = v287 << 1 as u64;
    let mut v289: u32 = v288 & 460u32;
    let mut v290: u32 = v287.wrapping_add(720976614u32);
    let mut v291: u32 = v290.wrapping_sub(v289);
    let mut v292: u32 = v286 ^ 1495059894u32;
    let mut v293: u32 = v291 ^ 720976614u32;
    let mut v294: u32 = v292 | v293;
    let mut v295: u32 = v294 << 1 as u64;
    let mut v296: u32 = v295 & 3594194u32;
    let mut v297: u32 = v294.wrapping_sub(v296);
    let mut v298: u32 = v297 << 8 as u64;
    let mut v299: u32 = v298.wrapping_add(2607540480u32);
    let mut v300: u32 = v299 ^ 2607540480u32;
    let mut v301: u32 = v300 << 1 as u64;
    let mut v302: u32 = v301 & 2682632704u32;
    let mut v303: u32 = v300.wrapping_add(1341316469u32);
    let mut v304: u32 = v303.wrapping_sub(v302);
    let mut v305: u64 = v263 ^ (50 as u64);
    let mut v306: u64 = v305 << 1 as u64;
    let mut v307: u64 = v306 & (74 as u64);
    let mut v308: u64 = v305.wrapping_sub(v307);
    let mut v309: u32 = v308 as u32;
    let mut v310: u32 = v309.wrapping_add(72727333u32);
    let mut v311: u32 = v304 ^ 1341316469u32;
    let mut v312: u32 = v310 ^ 72727333u32;
    let mut v313: u32 = v311 | v312;
    let mut v314: u64 = v313 as u64;
    let mut v315: u64 = v22
        .wrapping_add(4711 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u64 = v316 & (255 as u64);
    let mut v318: u64 = v317 ^ (50 as u64);
    let mut v319: u64 = v316 << 1 as u64;
    let mut v320: u64 = v319 & (138 as u64);
    let mut v321: u64 = v318.wrapping_sub(v320);
    let mut v322: u32 = v321 as u32;
    let mut v323: u32 = v322 << 16 as u64;
    let mut v324: u64 = v22
        .wrapping_add(3649 as u64);
    let mut v325: u64 = prefix_read_sized::<1>(ctx, v324);
    let mut v326: u32 = v325 as u32;
    let mut v327: u32 = v326 & 255u32;
    let mut v328: u32 = v327 ^ 50u32;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 424u32;
    let mut v331: u32 = v328.wrapping_sub(v330);
    let mut v332: u32 = v331 << 8 as u64;
    let mut v333: u32 = v323.wrapping_add(1598357504u32);
    let mut v334: u32 = v333 ^ 1598357504u32;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 757465088u32;
    let mut v337: u32 = v334.wrapping_add(378791930u32);
    let mut v338: u32 = v337.wrapping_sub(v336);
    let mut v339: u32 = v332.wrapping_add(1168626688u32);
    let mut v340: u32 = v339 ^ 1168626688u32;
    let mut v341: u32 = v340 << 1 as u64;
    let mut v342: u32 = v341 & 1093225472u32;
    let mut v343: u32 = v340.wrapping_add(546612839u32);
    let mut v344: u32 = v343.wrapping_sub(v342);
    let mut v345: u32 = v338 ^ 378791930u32;
    let mut v346: u32 = v344 ^ 546612839u32;
    let mut v347: u32 = v346 | v345;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 638485374u32;
    let mut v350: u32 = v347.wrapping_add(319242687u32);
    let mut v351: u32 = v350.wrapping_sub(v349);
    let mut v352: u32 = v351 ^ 319242687u32;
    let mut v353: u32 = v352 | v216;
    let mut v354: u32 = v353 << 1 as u64;
    let mut v355: u32 = v354 & 614140u32;
    let mut v356: u32 = v353.wrapping_sub(v355);
    let mut v357: u32 = v356 << 8 as u64;
    let mut v358: u64 = v22
        .wrapping_add(4605 as u64);
    let mut v359: u64 = prefix_read_sized::<1>(ctx, v358);
    let mut v360: u32 = v359 as u32;
    let mut v361: u32 = v360 & 255u32;
    let mut v362: u32 = v361 ^ 50u32;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 & 504u32;
    let mut v365: u32 = v362.wrapping_sub(v364);
    let mut v366: u32 = v365 << 16 as u64;
    let mut v367: u32 = v357.wrapping_add(2226093568u32);
    let mut v368: u32 = v367 ^ 2226093568u32;
    let mut v369: u32 = v368 << 1 as u64;
    let mut v370: u32 = v369 & 4071624192u32;
    let mut v371: u32 = v368.wrapping_add(2035812172u32);
    let mut v372: u32 = v371.wrapping_sub(v370);
    let mut v373: u32 = v366.wrapping_add(452722688u32);
    let mut v374: u32 = v373 ^ 452722688u32;
    let mut v375: u32 = v374 << 1 as u64;
    let mut v376: u32 = v375 & 1062207488u32;
    let mut v377: u32 = v374.wrapping_add(1604889727u32);
    let mut v378: u32 = v377.wrapping_sub(v376);
    let mut v379: u64 = v22
        .wrapping_add(2534 as u64);
    let mut v380: u64 = prefix_read_sized::<1>(ctx, v379);
    let mut v381: u64 = v380 & (255 as u64);
    let mut v382: u32 = v276 & 1212683264u32;
    let mut v383: u32 = v275.wrapping_add(606341795u32);
    let mut v384: u32 = v383.wrapping_sub(v382);
    let mut v385: u32 = v378 ^ 1604889727u32;
    let mut v386: u32 = v384 ^ 606341795u32;
    let mut v387: u32 = v385 | v386;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 1758710252u32;
    let mut v390: u32 = v387.wrapping_add(879355126u32);
    let mut v391: u32 = v390.wrapping_sub(v389);
    let mut v392: u32 = v391 ^ 879355126u32;
    let mut v393: u32 = v392 | v216;
    let mut v394: u32 = v393 << 1 as u64;
    let mut v395: u32 = v394 & 10634036u32;
    let mut v396: u32 = v393.wrapping_sub(v395);
    let mut v397: u32 = v396 << 8 as u64;
    let mut v398: u64 = v22
        .wrapping_add(1654 as u64);
    let mut v399: u64 = prefix_read_sized::<1>(ctx, v398);
    let mut v400: u32 = v399 as u32;
    let mut v401: u32 = v400 & 255u32;
    let mut v402: u64 = v381 ^ (50 as u64);
    let mut v403: u64 = v381 << 1 as u64;
    let mut v404: u64 = v403 & (26 as u64);
    let mut v405: u64 = v402.wrapping_sub(v404);
    let mut v406: u32 = v405 as u32;
    let mut v407: u32 = v406.wrapping_add(228773901u32);
    let mut v408: u64 = v22
        .wrapping_add(1290 as u64);
    let mut v409: u64 = prefix_read_sized::<1>(ctx, v408);
    let mut v410: u32 = v409 as u32;
    let mut v411: u32 = v410 & 255u32;
    let mut v412: u32 = v411 ^ 50u32;
    let mut v413: u32 = v412 << 1 as u64;
    let mut v414: u32 = v413 & 250u32;
    let mut v415: u32 = v412.wrapping_add(1682336381u32);
    let mut v416: u32 = v415.wrapping_sub(v414);
    let mut v417: u64 = v22.wrapping_add(8 as u64);
    let mut v418: u64 = prefix_read_sized::<1>(ctx, v417);
    let mut v419: u32 = v418 as u32;
    let mut v420: u32 = v419 & 255u32;
    let mut v421: u32 = v372 ^ 2035812172u32;
    let mut v422: u32 = v416 ^ 1682336381u32;
    let mut v423: u32 = v421 | v422;
    let mut v424: u64 = v423 as u64;
    let mut v425: u32 = v397.wrapping_add(1361156608u32);
    let mut v426: u32 = v425 ^ 1361156608u32;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 3714736640u32;
    let mut v429: u32 = v426.wrapping_sub(v428);
    let mut v430: u32 = v429.wrapping_add(1857368480u32);
    let mut v431: u64 = v430 as u64;
    let mut v432: u32 = v401 ^ 50u32;
    let mut v433: u32 = v432 << 1 as u64;
    let mut v434: u32 = v433 & 472u32;
    let mut v435: u32 = v432.wrapping_add(2045946604u32);
    let mut v436: u32 = v435.wrapping_sub(v434);
    let mut v437: u32 = v420 ^ 50u32;
    let mut v438: u32 = v437 << 1 as u64;
    let mut v439: u32 = v438 & 330u32;
    let mut v440: u32 = v437.wrapping_sub(v439);
    let mut v441: u64 = v22
        .wrapping_add(4347 as u64);
    let mut v442: u64 = prefix_read_sized::<1>(ctx, v441);
    let mut v443: u32 = v442 as u32;
    let mut v444: u32 = v443 & 255u32;
    let mut v445: u32 = v444 ^ 50u32;
    let mut v446: u32 = v445 << 1 as u64;
    let mut v447: u32 = v446 & 348u32;
    let mut v448: u32 = v445.wrapping_sub(v447);
    let mut v449: u32 = v440 << 16 as u64;
    let mut v450: u32 = v449.wrapping_add(1621426176u32);
    let mut v451: u32 = v450 ^ 1621426176u32;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 641597440u32;
    let mut v454: u32 = v451.wrapping_add(1394571932u32);
    let mut v455: u32 = v454.wrapping_sub(v453);
    let mut v456: u32 = v448 << 8 as u64;
    let mut v457: u32 = v456.wrapping_add(870821376u32);
    let mut v458: u32 = v457 ^ 870821376u32;
    let mut v459: u32 = v458 << 1 as u64;
    let mut v460: u32 = v459 & 1810834944u32;
    let mut v461: u32 = v458.wrapping_add(1979159535u32);
    let mut v462: u32 = v461.wrapping_sub(v460);
    let mut v463: u32 = v455 ^ 1394571932u32;
    let mut v464: u32 = v462 ^ 1979159535u32;
    let mut v465: u32 = v464 | v463;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 286021326u32;
    let mut v468: u32 = v465.wrapping_add(143010663u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u64 = v22
        .wrapping_add(2716 as u64);
    let mut v471: u64 = prefix_read_sized::<1>(ctx, v470);
    let mut v472: u64 = v471 & (255 as u64);
    let mut v473: u32 = v469 ^ 143010663u32;
    let mut v474: u32 = v436 ^ 2045946604u32;
    let mut v475: u32 = v473 | v474;
    let mut v476: u32 = v475 << 1 as u64;
    let mut v477: u32 = v476 & 9769192u32;
    let mut v478: u32 = v475.wrapping_sub(v477);
    let mut v479: u32 = v478 << 8 as u64;
    let mut v480: u32 = v479.wrapping_add(3397940224u32);
    let mut v481: u32 = v480 ^ 3397940224u32;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 1661550592u32;
    let mut v484: u32 = v481.wrapping_add(830775415u32);
    let mut v485: u32 = v484.wrapping_sub(v483);
    let mut v486: u64 = v7
        .wrapping_add(18446744073709539008 as u64);
    prefix_write_sized::<4>(ctx, v486, v431);
    let mut v488: u32 = v430 ^ 1857368480u32;
    let mut v489: u32 = v407 ^ 228773901u32;
    let mut v490: u32 = v488 | v489;
    let mut v491: u64 = v490 as u64;
    let mut v492: u64 = v472 ^ (50 as u64);
    let mut v493: u64 = v492 << 1 as u64;
    let mut v494: u64 = v493 & (98 as u64);
    let mut v495: u64 = v492.wrapping_sub(v494);
    let mut v496: u32 = v495 as u32;
    let mut v497: u32 = v496.wrapping_add(2085914417u32);
    let mut v498: u32 = v485 ^ 830775415u32;
    let mut v499: u32 = v497 ^ 2085914417u32;
    let mut v500: u32 = v498 | v499;
    let mut v501: u64 = v500 as u64;
    let mut v502: u64 = v22
        .wrapping_add(6122 as u64);
    let mut v503: u64 = prefix_read_sized::<1>(ctx, v502);
    let mut v504: u32 = v503 as u32;
    let mut v505: u32 = v504 & 255u32;
    let mut v506: u32 = v505 ^ 50u32;
    let mut v507: u32 = v506 << 1 as u64;
    let mut v508: u32 = v507 & 228u32;
    let mut v509: u32 = v506.wrapping_sub(v508);
    let mut v510: u32 = v509 << 8 as u64;
    let mut v511: u32 = v130 << 16 as u64;
    let mut v512: u32 = v511 ^ 3833462784u32;
    let mut v513: u32 = v512 << 1 as u64;
    let mut v514: u32 = v513 & 45219840u32;
    let mut v515: u32 = v512.wrapping_add(22667322u32);
    let mut v516: u32 = v515.wrapping_sub(v514);
    let mut v517: u32 = v510.wrapping_add(303985152u32);
    let mut v518: u32 = v517 ^ 303985152u32;
    let mut v519: u32 = v518 << 1 as u64;
    let mut v520: u32 = v519 & 1674791424u32;
    let mut v521: u32 = v518.wrapping_add(837395918u32);
    let mut v522: u32 = v521.wrapping_sub(v520);
    let mut v523: u64 = v22
        .wrapping_add(3763 as u64);
    let mut v524: u64 = prefix_read_sized::<1>(ctx, v523);
    let mut v525: u32 = v524 as u32;
    let mut v526: u32 = v525 & 255u32;
    let mut v527: u32 = v516 ^ 22667322u32;
    let mut v528: u32 = v522 ^ 837395918u32;
    let mut v529: u32 = v528 | v527;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 946362090u32;
    let mut v532: u32 = v529.wrapping_add(473181045u32);
    let mut v533: u32 = v532.wrapping_sub(v531);
    let mut v534: u32 = v526 ^ 50u32;
    let mut v535: u32 = v534 << 1 as u64;
    let mut v536: u32 = v535 & 48u32;
    let mut v537: u32 = v534.wrapping_add(1910487576u32);
    let mut v538: u32 = v537.wrapping_sub(v536);
    let mut v539: u32 = v533 ^ 473181045u32;
    let mut v540: u32 = v538 ^ 1910487576u32;
    let mut v541: u32 = v539 | v540;
    let mut v542: u32 = v541 << 1 as u64;
    let mut v543: u32 = v542 & 1332634u32;
    let mut v544: u32 = v541.wrapping_sub(v543);
    let mut v545: u32 = v544 << 8 as u64;
    let mut v546: u32 = v545.wrapping_add(170577152u32);
    let mut v547: u32 = v546 ^ 170577152u32;
    let mut v548: u32 = v547 << 1 as u64;
    let mut v549: u32 = v548 & 3682157568u32;
    let mut v550: u32 = v547.wrapping_add(1841078835u32);
    let mut v551: u32 = v550.wrapping_sub(v549);
    let mut v552: u64 = v22
        .wrapping_add(5485 as u64);
    let mut v553: u64 = prefix_read_sized::<1>(ctx, v552);
    let mut v554: u64 = v553 & (255 as u64);
    let mut v555: u64 = v554 ^ (50 as u64);
    let mut v556: u64 = v555 << 1 as u64;
    let mut v557: u64 = v556 & (420 as u64);
    let mut v558: u64 = v555.wrapping_sub(v557);
    let mut v559: u32 = v558 as u32;
    let mut v560: u32 = v559.wrapping_add(1947533778u32);
    let mut v561: u64 = v22
        .wrapping_add(2792 as u64);
    let mut v562: u64 = prefix_read_sized::<1>(ctx, v561);
    let mut v563: u32 = v562 as u32;
    let mut v564: u32 = v563 & 255u32;
    let mut v565: u32 = v551 ^ 1841078835u32;
    let mut v566: u32 = v560 ^ 1947533778u32;
    let mut v567: u32 = v565 | v566;
    let mut v568: u64 = v567 as u64;
    let mut v569: u32 = v564 ^ 50u32;
    let mut v570: u32 = v569 << 1 as u64;
    let mut v571: u32 = v570 & 330u32;
    let mut v572: u32 = v569.wrapping_sub(v571);
    let mut v573: u64 = v22
        .wrapping_add(4696 as u64);
    let mut v574: u64 = prefix_read_sized::<1>(ctx, v573);
    let mut v575: u32 = v574 as u32;
    let mut v576: u32 = v575 & 255u32;
    let mut v577: u32 = v576 ^ 50u32;
    let mut v578: u32 = v576 << 1 as u64;
    let mut v579: u32 = v578 & 392u32;
    let mut v580: u32 = v577.wrapping_sub(v579);
    let mut v581: u32 = v572 << 16 as u64;
    let mut v582: u32 = v581.wrapping_add(4171563008u32);
    let mut v583: u32 = v582 ^ 4171563008u32;
    let mut v584: u32 = v583 << 1 as u64;
    let mut v585: u32 = v584 & 1768685568u32;
    let mut v586: u32 = v583.wrapping_add(884398966u32);
    let mut v587: u32 = v586.wrapping_sub(v585);
    let mut v588: u32 = v580 << 8 as u64;
    let mut v589: u32 = v588.wrapping_add(3117990912u32);
    let mut v590: u32 = v589 ^ 3117990912u32;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 1368654848u32;
    let mut v593: u32 = v590.wrapping_add(1758069396u32);
    let mut v594: u32 = v593.wrapping_sub(v592);
    let mut v595: u32 = v587 ^ 884398966u32;
    let mut v596: u32 = v594 ^ 1758069396u32;
    let mut v597: u32 = v596 | v595;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 2147640432u32;
    let mut v600: u32 = v597.wrapping_add(1073820216u32);
    let mut v601: u32 = v600.wrapping_sub(v599);
    let mut v602: u64 = v22
        .wrapping_add(1859 as u64);
    let mut v603: u64 = prefix_read_sized::<1>(ctx, v602);
    let mut v604: u32 = v603 as u32;
    let mut v605: u32 = v604 & 255u32;
    let mut v606: u32 = v605 ^ 50u32;
    let mut v607: u32 = v605 << 1 as u64;
    let mut v608: u32 = v607 & 2u32;
    let mut v609: u32 = v606.wrapping_add(1883325185u32);
    let mut v610: u32 = v609.wrapping_sub(v608);
    let mut v611: u32 = v601 ^ 1073820216u32;
    let mut v612: u32 = v610 ^ 1883325185u32;
    let mut v613: u32 = v611 | v612;
    let mut v614: u32 = v613 << 1 as u64;
    let mut v615: u32 = v614 & 16617030u32;
    let mut v616: u32 = v613.wrapping_sub(v615);
    let mut v617: u32 = v616 << 8 as u64;
    let mut v618: u32 = v617.wrapping_add(2126979840u32);
    let mut v619: u32 = v618 ^ 2126979840u32;
    let mut v620: u32 = v619 << 1 as u64;
    let mut v621: u32 = v620 & 3081851392u32;
    let mut v622: u32 = v619.wrapping_add(1540925922u32);
    let mut v623: u32 = v622.wrapping_sub(v621);
    let mut v624: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    prefix_write_sized::<8>(ctx, v624, v22);
    let mut v626: u64 = v22
        .wrapping_add(2572 as u64);
    let mut v627: u64 = prefix_read_sized::<1>(ctx, v626);
    let mut v628: u32 = v627 as u32;
    let mut v629: u32 = v628 & 255u32;
    let mut v630: u32 = v629 ^ 50u32;
    let mut v631: u32 = v630 << 1 as u64;
    let mut v632: u32 = v631 & 112u32;
    let mut v633: u32 = v630.wrapping_add(1329233720u32);
    let mut v634: u32 = v633.wrapping_sub(v632);
    let mut v635: u32 = v623 ^ 1540925922u32;
    let mut v636: u32 = v634 ^ 1329233720u32;
    let mut v637: u32 = v635 | v636;
    let mut v638: u64 = v637 as u64;
    let mut v639: u64 = v0 << 32 as u64;
    let mut v640: u64 = (v639 as i64 >> 30 as u64)
        as u64;
    let mut v641: u64 = v14.wrapping_add(v640);
    let mut v642: u64 = prefix_read_sized::<4>(ctx, v641);
    let mut v643: u64 = v642 << 32 as u64;
    let mut v644: u64 = (v643 as i64 >> 32 as u64)
        as u64;
    let mut v645: u64 = p1
        .wrapping_add(2896372 as u64);
    let mut v646: u64 = v645.wrapping_add(v644);
    let mut v647: u64 = v0.wrapping_add(1 as u64);
    let mut v648: u64 = v647 & (4294967295 as u64);
    let mut v649: u64 = v7
        .wrapping_add(18446744073709547832 as u64);
    prefix_write_sized::<8>(ctx, v649, v125);
    let mut v651: u32 = v124 << 1 as u64;
    let mut v652: u64 = v651 as u64;
    let mut v653: u64 = prefix_read_sized::<8>(ctx, v167);
    let mut v654: u64 = v653 << 1 as u64;
    let mut v655: u64 = v654 & (4294967294 as u64);
    let mut v656: u64 = prefix_read_sized::<8>(ctx, v245);
    let mut v657: u32 = v656 as u32;
    let mut v658: u32 = v657 << 1 as u64;
    let mut v659: u32 = v658 ^ v657;
    let mut v660: u8 = ((v658 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v661: u8 = v658 as u8;
    let mut v662: u8 = (v661 as u64 >> 4 as u64)
        as u8;
    let mut v663: u8 = v662 ^ v661;
    let mut v664: u8 = (v663 as u64 >> 2 as u64)
        as u8;
    let mut v665: u8 = v664 ^ v663;
    let mut v666: u8 = (v665 as u64 >> 1 as u64)
        as u8;
    let mut v667: u8 = v666 ^ v665;
    let mut v668: u64 = v658 as u64;
    let mut v669: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<4>(ctx, v669, v668);
    let mut v671: u64 = v7
        .wrapping_add(18446744073709547784 as u64);
    prefix_write_sized::<8>(ctx, v671, v314);
    let mut v673: u32 = v313 << 1 as u64;
    let mut v674: u64 = v673 as u64;
    let mut v675: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<4>(ctx, v675, v674);
    let mut v677: u64 = v7
        .wrapping_add(18446744073709548112 as u64);
    prefix_write_sized::<8>(ctx, v677, v424);
    let mut v679: u32 = v423 << 1 as u64;
    let mut v680: u64 = v679 as u64;
    let mut v681: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<4>(ctx, v681, v680);
    let mut v683: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<8>(ctx, v683, v491);
    let mut v685: u32 = v490 << 1 as u64;
    let mut v686: u64 = v685 as u64;
    let mut v687: u64 = v7
        .wrapping_add(18446744073709547816 as u64);
    prefix_write_sized::<8>(ctx, v687, v686);
    let mut v689: u64 = v7
        .wrapping_add(18446744073709548104 as u64);
    prefix_write_sized::<8>(ctx, v689, v501);
    let mut v691: u32 = v500 << 1 as u64;
    let mut v692: u64 = v691 as u64;
    let mut v693: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<4>(ctx, v693, v692);
    let mut v695: u64 = v7
        .wrapping_add(18446744073709548232 as u64);
    prefix_write_sized::<8>(ctx, v695, v568);
    let mut v697: u32 = v567 << 1 as u64;
    let mut v698: u64 = v697 as u64;
    let mut v699: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<4>(ctx, v699, v698);
    let mut v701: u64 = v7
        .wrapping_add(18446744073709548312 as u64);
    prefix_write_sized::<8>(ctx, v701, v638);
    let mut v703: u32 = v637 << 1 as u64;
    let mut v704: u64 = v703 as u64;
    let mut v705: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<4>(ctx, v705, v704);
    let mut v707: u64 = p1
        .wrapping_add(2898928 as u64);
    let mut v708: u64 = v646.wrapping_sub(p1);
    *p0 = 451310203 as u64;
    *v1 = v501;
    *v2 = v644;
    *v3 = v638;
    *v4 = v646;
    *v5 = v568;
    *v6 = v7;
    *v8 = v9;
    *v10 = v424;
    *v11 = v491;
    *v12 = v652;
    *v13 = v707;
    *v15 = v14;
    *v16 = v655;
    *v17 = 2859588109 as u64;
    *v18 = v648;
    let mut v725: u64 = v656 >> 31 as u64;
    let mut v726: u64 = v725 & (1 as u64);
    let mut v727: u8 = v667 << 2 as u64;
    let mut v728: u8 = v727 & 4u8;
    let mut v729: u8 = v728 ^ 4u8;
    let mut v730: u64 = v729 as u64;
    let mut v731: u64 = (if v660 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v732: u32 = (v658 as u64 >> 24 as u64)
        as u32;
    let mut v733: u32 = v732 & 128u32;
    let mut v734: u64 = v733 as u64;
    let mut v735: u32 = (v659 as u64 >> 20 as u64)
        as u32;
    let mut v736: u32 = v735 & 2048u32;
    let mut v737: u64 = v736 as u64;
    let mut v738: u64 = v731 | v726;
    let mut v739: u64 = v738 | v734;
    let mut v740: u64 = v739 | v737;
    let mut v741: u64 = v740 | v730;
    *v19 = v741;
    *v20 = 2245 as u64;
    return v708;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3bf0(ctx: *mut super::prefix_context, 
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
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: u32 = v0 as u32;
    let mut v18: u32 = v17.wrapping_mul(5621u32);
    let mut v19: u32 = v18.wrapping_add(1537214733u32);
    let mut v20: u64 = v19 as u64;
    let mut v21: u64 = v14.wrapping_mul(v20);
    let mut v22: u64 = v21 >> 44 as u64;
    let mut v23: u32 = v22 as u32;
    let mut v24: u32 = v23.wrapping_mul(4294961144u32);
    let mut v25: u32 = v24.wrapping_add(v19);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v2
        .wrapping_add(18446744073709551304 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28.wrapping_add(v26);
    let mut v30: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31 & 255u32;
    let mut v33: u32 = v32 ^ 4286175943u32;
    let mut v34: u32 = v31 << 1 as u64;
    let mut v35: u32 = v34 & 490u32;
    let mut v36: u32 = v35 ^ 96u32;
    let mut v37: u32 = v36.wrapping_add(v33);
    let mut v38: u32 = v37.wrapping_mul(5621u32);
    let mut v39: u32 = v38.wrapping_add(2172740988u32);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v14.wrapping_mul(v40);
    let mut v42: u64 = v41 >> 44 as u64;
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43.wrapping_mul(4294961144u32);
    let mut v45: u32 = v44.wrapping_add(v39);
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v28.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v0 & (4294967295 as u64);
    let mut v50: u8 = ((v49 == (451310458 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u64 = v0.wrapping_add(1 as u64);
    let mut v52: u32 = v48 as u32;
    let mut v53: u32 = v52 & 255u32;
    let mut v54: u32 = v53 ^ 50u32;
    let mut v55: u32 = v54 << 1 as u64;
    let mut v56: u32 = v55 & 104u32;
    let mut v57: u32 = 0u32.wrapping_sub(v56);
    let mut v58: u64 = v57 as u64;
    let mut v59: u32 = v17.wrapping_mul(6419u32);
    let mut v60: u32 = v59.wrapping_add(2178947741u32);
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = v61
        .wrapping_mul(125400505 as u64);
    let mut v63: u64 = v62 >> 40 as u64;
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64.wrapping_mul(4294958528u32);
    let mut v66: u32 = v65.wrapping_add(v60);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v51 & (4294967295 as u64);
    let mut v69: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v70: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v71: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v72: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v73: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v74: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v75: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v76: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v77: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v78: u64 = (if v50 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v16.wrapping_add(v78);
    let mut v80: u64 = v79 & (4294967295 as u64);
    let mut v81: u64 = v50 as u64;
    let mut v82: u64 = v16.wrapping_add(v81);
    let mut v83: u64 = v2
        .wrapping_add(18446744073709551096 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u32 = v54.wrapping_add(1307565876u32);
    let mut v86: u32 = v85.wrapping_sub(v56);
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = v82 << 32 as u64;
    let mut v89: u64 = (v88 as i64 >> 30 as u64)
        as u64;
    let mut v90: u64 = v89.wrapping_add(v10);
    let mut v91: u64 = prefix_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 << 32 as u64;
    let mut v93: u64 = (v92 as i64 >> 32 as u64)
        as u64;
    let mut v94: u64 = v93.wrapping_add(v8);
    let mut v95: u8 = ((v94 < v93) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v96: u64 = v8 ^ v93;
    let mut v97: u64 = v96
        ^ (18446744073709551615 as u64);
    let mut v98: u64 = v94 ^ v93;
    let mut v99: u64 = v98 & v97;
    let mut v100: u8 = ((v94 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v101: u8 = v94 as u8;
    let mut v102: u8 = (v101 as u64 >> 4 as u64)
        as u8;
    let mut v103: u8 = v102 ^ v101;
    let mut v104: u8 = (v103 as u64 >> 2 as u64)
        as u8;
    let mut v105: u8 = v104 ^ v103;
    let mut v106: u8 = (v105 as u64 >> 1 as u64)
        as u8;
    let mut v107: u8 = v106 ^ v105;
    let mut v108: u64 = v67 << 2 as u64;
    let mut v109: u64 = v84.wrapping_add(v108);
    prefix_write_sized::<4>(ctx, v109, v87);
    *p0 = v68;
    *v77 = v84;
    *v76 = v94;
    *v75 = v87;
    *v74 = v67;
    *v73 = v58;
    *v1 = v2;
    *v3 = v4;
    *v72 = v28;
    *v71 = v26;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v80;
    let mut v127: u8 = v107 << 2 as u64;
    let mut v128: u8 = v127 & 4u8;
    let mut v129: u8 = v95;
    let mut v130: u8 = v128 | v129;
    let mut v131: u8 = v130 ^ 4u8;
    let mut v132: u64 = v131 as u64;
    let mut v133: u64 = (if v100 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v134: u64 = v94 >> 56 as u64;
    let mut v135: u64 = v134 & (128 as u64);
    let mut v136: u64 = v99 >> 52 as u64;
    let mut v137: u64 = v136 & (2048 as u64);
    let mut v138: u64 = v135 | v133;
    let mut v139: u64 = v138 | v137;
    let mut v140: u64 = v139 | v132;
    *v70 = v140;
    *v69 = 2245 as u64;
    let mut v143: u64 = v94.wrapping_sub(p1);
    return v143;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3cb4(ctx: *mut super::prefix_context, 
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
    let mut v26: u64 = v23.wrapping_add(2 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709547832 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29
        .wrapping_add(557095292 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v31);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709550104 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34
        .wrapping_add(1858357397 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v36);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709542912 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39
        .wrapping_add(2046964567 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709547784 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(885649864 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v45);
    let mut v47: u64 = v8
        .wrapping_add(18446744073709548112 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48
        .wrapping_add(431548829 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v50);
    let mut v52: u64 = v8
        .wrapping_add(18446744073709547816 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53 & (4117741326 as u64);
    prefix_write_sized::<8>(ctx, v52, v54);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709548104 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(1580433907 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v59);
    let mut v61: u64 = v8
        .wrapping_add(18446744073709548232 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(471701506 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v64);
    let mut v66: u64 = v8
        .wrapping_add(18446744073709548312 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v67
        .wrapping_add(1375061487 as u64);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v66, v69);
    let mut v71: u64 = v14 & (1114190584 as u64);
    let mut v72: u64 = v20 & (3716714794 as u64);
    let mut v73: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 & (4093929134 as u64);
    prefix_write_sized::<4>(ctx, v73, v75);
    let mut v77: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v78 & (1771299728 as u64);
    prefix_write_sized::<4>(ctx, v77, v79);
    let mut v81: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 & (863097658 as u64);
    prefix_write_sized::<4>(ctx, v81, v83);
    let mut v85: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v86 & (4294967295 as u64);
    let mut v88: u64 = v87 ^ (2058870663 as u64);
    prefix_write_sized::<8>(ctx, v85, v88);
    let mut v90: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v91: u64 = prefix_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 & (3160867814 as u64);
    prefix_write_sized::<4>(ctx, v90, v92);
    let mut v94: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (943403012 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 & (2750122974 as u64);
    prefix_write_sized::<4>(ctx, v98, v100);
    let mut v102: u64 = v23 << 32 as u64;
    let mut v103: u64 = (v102 as i64 >> 30 as u64)
        as u64;
    let mut v104: u64 = v103.wrapping_add(v18);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v105 << 32 as u64;
    let mut v107: u64 = (v106 as i64 >> 32 as u64)
        as u64;
    let mut v108: u64 = p1
        .wrapping_add(2899124 as u64);
    let mut v109: u64 = v107.wrapping_add(v108);
    let mut v110: u8 = ((v109 < v108) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v111: u64 = (18446744073706652491 as u64)
        .wrapping_sub(p1);
    let mut v112: u64 = v111 ^ v107;
    let mut v113: u64 = v109 ^ v108;
    let mut v114: u64 = v113 & v112;
    let mut v115: u8 = ((v109 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v116: u8 = v109 as u8;
    let mut v117: u8 = (v116 as u64 >> 4 as u64)
        as u8;
    let mut v118: u8 = v117 ^ v116;
    let mut v119: u8 = (v118 as u64 >> 2 as u64)
        as u8;
    let mut v120: u8 = v119 ^ v118;
    let mut v121: u8 = (v120 as u64 >> 1 as u64)
        as u8;
    let mut v122: u8 = v121 ^ v120;
    let mut v123: u64 = p1
        .wrapping_add(2899424 as u64);
    let mut v124: u64 = v109.wrapping_sub(p1);
    *p0 = v88;
    *v0 = v123;
    *v1 = 494500261 as u64;
    *v2 = v3;
    *v4 = v109;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v27;
    *v12 = 2859588109 as u64;
    *v13 = v71;
    *v15 = v16;
    *v17 = v18;
    *v19 = v72;
    *v21 = v41;
    *v22 = v23;
    let mut v141: u8 = v122 << 2 as u64;
    let mut v142: u8 = v141 & 4u8;
    let mut v143: u8 = v110;
    let mut v144: u8 = v142 | v143;
    let mut v145: u8 = v144 ^ 4u8;
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = (if v115 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v148: u64 = v109 >> 56 as u64;
    let mut v149: u64 = v148 & (128 as u64);
    let mut v150: u64 = v114 >> 52 as u64;
    let mut v151: u64 = v150 & (2048 as u64);
    let mut v152: u64 = v149 | v147;
    let mut v153: u64 = v152 | v151;
    let mut v154: u64 = v153 | v146;
    *v24 = v154;
    *v25 = 2245 as u64;
    return v124;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3de0(ctx: *mut super::prefix_context, 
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
    let mut v24: u32 = v3 as u32;
    let mut v25: u32 = v24.wrapping_mul(6419u32);
    let mut v26: u32 = v25.wrapping_add(4114839679u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(125400505 as u64);
    let mut v29: u64 = v28 >> 40 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294958528u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v33 << 2 as u64;
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u32 = v24.wrapping_mul(5621u32);
    let mut v40: u32 = v39.wrapping_add(3554285324u32);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v11.wrapping_mul(v41);
    let mut v43: u64 = v42 >> 44 as u64;
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44.wrapping_mul(4294961144u32);
    let mut v46: u32 = v45.wrapping_add(v40);
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49.wrapping_add(v47);
    let mut v51: u64 = v38 & (255 as u64);
    let mut v52: u64 = v51 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v50, v52);
    let mut v54: u64 = v3 & (4294967295 as u64);
    let mut v55: u8 = ((v54 == (494500516 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v3.wrapping_add(1 as u64);
    let mut v57: u64 = v56 & (4294967295 as u64);
    let mut v58: u32 = v9 as u32;
    let mut v59: u64 = v9 & (4294967295 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u32 = v55 as u32;
    let mut v66: u32 = v58.wrapping_sub(v65);
    let mut v67: u64 = v66 as u64;
    let mut v68: u32 = v58.wrapping_add(v65);
    let mut v69: u64 = v68 as i32 as u64;
    let mut v70: u64 = v69 << 2 as u64;
    let mut v71: u64 = v17.wrapping_add(v70);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 << 32 as u64;
    let mut v74: u64 = (v73 as i64 >> 32 as u64)
        as u64;
    let mut v75: u64 = v74.wrapping_add(v1);
    let mut v76: u8 = ((v75 < v74) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v77: u64 = v1 ^ v74;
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
    *p0 = v75;
    *v0 = v1;
    *v2 = v57;
    *v64 = v47;
    *v63 = v59;
    *v62 = v49;
    *v4 = v5;
    *v6 = v7;
    *v8 = v67;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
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
    *v61 = v118;
    *v60 = 2245 as u64;
    let mut v121: u64 = v75.wrapping_sub(p1);
    return v121;
}
pub(crate) unsafe fn temari_spc_key_setup_2c3e57(ctx: *mut super::prefix_context, 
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
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v6
        .wrapping_add(18446744073709547832 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25.wrapping_sub(v13);
    let mut v27: u64 = v26 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v24, v27);
    let mut v29: u64 = v6
        .wrapping_add(18446744073709550104 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30.wrapping_sub(v18);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v29, v32);
    let mut v34: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v20.wrapping_sub(v35);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v6
        .wrapping_add(18446744073709542912 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v6
        .wrapping_add(18446744073709547784 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v41.wrapping_sub(v43);
    let mut v45: u64 = v44 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v45);
    let mut v47: u64 = v6
        .wrapping_add(18446744073709548112 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v48.wrapping_sub(v50);
    let mut v52: u64 = v51 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v52);
    let mut v54: u64 = v6
        .wrapping_add(18446744073709547816 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57.wrapping_add(v55);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v54, v59);
    let mut v61: u64 = v6
        .wrapping_add(18446744073709548104 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v62.wrapping_sub(v64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v66);
    let mut v68: u64 = v6
        .wrapping_add(18446744073709548232 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v69.wrapping_sub(v71);
    let mut v73: u64 = v72 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v73);
    let mut v75: u64 = v6
        .wrapping_add(18446744073709548312 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v76.wrapping_sub(v78);
    let mut v80: u64 = v79 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v75, v80);
    let mut v82: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(4878 as u64);
    let mut v85: u64 = prefix_read_sized::<1>(ctx, v84);
    let mut v86: u64 = v85 & (255 as u64);
    let mut v87: u64 = v83
        .wrapping_add(2443 as u64);
    let mut v88: u64 = prefix_read_sized::<1>(ctx, v87);
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v89 & 255u32;
    let mut v91: u64 = v86 ^ (50 as u64);
    let mut v92: u64 = v91 << 1 as u64;
    let mut v93: u64 = v92 & (86 as u64);
    let mut v94: u64 = v91.wrapping_sub(v93);
    let mut v95: u32 = v94 as u32;
    let mut v96: u32 = v95.wrapping_add(242044459u32);
    let mut v97: u64 = v83
        .wrapping_add(5356 as u64);
    let mut v98: u64 = prefix_read_sized::<1>(ctx, v97);
    let mut v99: u64 = v98 & (255 as u64);
    let mut v100: u64 = v99 ^ (50 as u64);
    let mut v101: u64 = v100 << 1 as u64;
    let mut v102: u64 = v101 & (284 as u64);
    let mut v103: u64 = v100.wrapping_sub(v102);
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = v104.wrapping_add(401928334u32);
    let mut v106: u64 = v83
        .wrapping_add(5576 as u64);
    let mut v107: u64 = prefix_read_sized::<1>(ctx, v106);
    let mut v108: u32 = v107 as u32;
    let mut v109: u32 = v108 & 255u32;
    let mut v110: u32 = v90 ^ 50u32;
    let mut v111: u32 = v90 << 1 as u64;
    let mut v112: u32 = v111 & 10u32;
    let mut v113: u32 = v110.wrapping_sub(v112);
    let mut v114: u32 = v113 << 16 as u64;
    let mut v115: u32 = v109 ^ 50u32;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 38u32;
    let mut v118: u32 = v115.wrapping_sub(v117);
    let mut v119: u32 = v118 << 8 as u64;
    let mut v120: u64 = v83
        .wrapping_add(1730 as u64);
    let mut v121: u64 = prefix_read_sized::<1>(ctx, v120);
    let mut v122: u64 = v121 & (255 as u64);
    let mut v123: u32 = v114.wrapping_add(3808755712u32);
    let mut v124: u32 = v123 ^ 3808755712u32;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 1974468608u32;
    let mut v127: u32 = v124.wrapping_add(2060998367u32);
    let mut v128: u32 = v127.wrapping_sub(v126);
    let mut v129: u32 = v119.wrapping_add(3651015424u32);
    let mut v130: u32 = v129 ^ 3651015424u32;
    let mut v131: u32 = v130 << 1 as u64;
    let mut v132: u32 = v131 & 212375552u32;
    let mut v133: u32 = v130.wrapping_add(106187779u32);
    let mut v134: u32 = v133.wrapping_sub(v132);
    let mut v135: u32 = v128 ^ 2060998367u32;
    let mut v136: u32 = v134 ^ 106187779u32;
    let mut v137: u32 = v136 | v135;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 2490531910u32;
    let mut v140: u32 = v137.wrapping_add(1245265955u32);
    let mut v141: u32 = v140.wrapping_sub(v139);
    let mut v142: u32 = v141 ^ 1245265955u32;
    let mut v143: u32 = v96 ^ 242044459u32;
    let mut v144: u32 = v142 | v143;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 10589146u32;
    let mut v147: u32 = v144.wrapping_sub(v146);
    let mut v148: u32 = v147 << 8 as u64;
    let mut v149: u64 = v122 ^ (50 as u64);
    let mut v150: u64 = v122 << 1 as u64;
    let mut v151: u64 = v150 & (16 as u64);
    let mut v152: u64 = v149.wrapping_sub(v151);
    let mut v153: u32 = v152 as u32;
    let mut v154: u32 = v153.wrapping_add(749294856u32);
    let mut v155: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v156: u64 = prefix_read_sized::<8>(ctx, v155);
    let mut v157: u64 = v156
        .wrapping_add(5485 as u64);
    let mut v158: u64 = prefix_read_sized::<1>(ctx, v157);
    let mut v159: u32 = v158 as u32;
    let mut v160: u32 = v159 & 255u32;
    let mut v161: u64 = v83
        .wrapping_add(5705 as u64);
    let mut v162: u64 = prefix_read_sized::<1>(ctx, v161);
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = v163 & 255u32;
    let mut v165: u64 = v83
        .wrapping_add(5796 as u64);
    let mut v166: u64 = prefix_read_sized::<1>(ctx, v165);
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = v167 & 255u32;
    let mut v169: u32 = v160 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 302u32;
    let mut v172: u32 = v169.wrapping_sub(v171);
    let mut v173: u32 = v172.wrapping_add(500876439u32);
    let mut v174: u64 = v173 as u64;
    let mut v175: u32 = v164 ^ 50u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 192u32;
    let mut v178: u32 = v175.wrapping_sub(v177);
    let mut v179: u32 = v178 << 8 as u64;
    let mut v180: u32 = v173 << 16 as u64;
    let mut v181: u32 = v180 ^ 3298230272u32;
    let mut v182: u64 = v6
        .wrapping_add(18446744073709545276 as u64);
    prefix_write_sized::<4>(ctx, v182, v174);
    let mut v184: u32 = v173 << 17 as u64;
    let mut v185: u32 = v184 & 114294784u32;
    let mut v186: u32 = v181.wrapping_sub(v185);
    let mut v187: u32 = v186.wrapping_add(325631030u32);
    let mut v188: u32 = v179.wrapping_add(2401525760u32);
    let mut v189: u32 = v188 ^ 2401525760u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 1262780416u32;
    let mut v192: u32 = v189.wrapping_add(1705132204u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v187 ^ 325631030u32;
    let mut v195: u32 = v193 ^ 1705132204u32;
    let mut v196: u32 = v195 | v194;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 108865214u32;
    let mut v199: u32 = v196.wrapping_add(54432607u32);
    let mut v200: u32 = v199.wrapping_sub(v198);
    let mut v201: u32 = v148.wrapping_add(1355410688u32);
    let mut v202: u32 = v201 ^ 1355410688u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 2329547264u32;
    let mut v205: u32 = v202.wrapping_add(1164773856u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u64 = v83
        .wrapping_add(2974 as u64);
    let mut v208: u64 = prefix_read_sized::<1>(ctx, v207);
    let mut v209: u32 = v208 as u32;
    let mut v210: u32 = v209 & 255u32;
    let mut v211: u32 = v206 ^ 1164773856u32;
    let mut v212: u32 = v105 ^ 401928334u32;
    let mut v213: u32 = v211 | v212;
    let mut v214: u64 = v213 as u64;
    let mut v215: u64 = v6
        .wrapping_add(18446744073709540704 as u64);
    prefix_write_sized::<8>(ctx, v215, v214);
    let mut v217: u32 = v200 ^ 54432607u32;
    let mut v218: u32 = v154 ^ 749294856u32;
    let mut v219: u32 = v217 | v218;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 3039918u32;
    let mut v222: u32 = v219.wrapping_sub(v221);
    let mut v223: u64 = v83
        .wrapping_add(3194 as u64);
    let mut v224: u64 = prefix_read_sized::<1>(ctx, v223);
    let mut v225: u64 = v224 & (255 as u64);
    let mut v226: u64 = v225 ^ (50 as u64);
    let mut v227: u64 = v226 << 1 as u64;
    let mut v228: u64 = v227 & (380 as u64);
    let mut v229: u64 = v226.wrapping_sub(v228);
    let mut v230: u32 = v229 as u32;
    let mut v231: u32 = v230.wrapping_add(2102891454u32);
    let mut v232: u32 = v210 ^ 50u32;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 320u32;
    let mut v235: u32 = v232.wrapping_sub(v234);
    let mut v236: u32 = v235 << 16 as u64;
    let mut v237: u64 = v83
        .wrapping_add(6084 as u64);
    let mut v238: u64 = prefix_read_sized::<1>(ctx, v237);
    let mut v239: u32 = v238 as u32;
    let mut v240: u32 = v239 & 255u32;
    let mut v241: u32 = v168 ^ 50u32;
    let mut v242: u32 = v241 << 1 as u64;
    let mut v243: u32 = v242 & 460u32;
    let mut v244: u32 = v241.wrapping_sub(v243);
    let mut v245: u32 = v244 << 2 as u64;
    let mut v246: u32 = v245.wrapping_add(1485676440u32);
    let mut v247: u32 = v246 ^ 1485676440u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 1318653160u32;
    let mut v250: u32 = v247.wrapping_add(659326581u32);
    let mut v251: u32 = v250.wrapping_sub(v249);
    let mut v252: u64 = v251 as u64;
    prefix_write_sized::<4>(ctx, v70, v252);
    let mut v254: u64 = v83
        .wrapping_add(5629 as u64);
    let mut v255: u64 = prefix_read_sized::<1>(ctx, v254);
    let mut v256: u32 = v255 as u32;
    let mut v257: u32 = v256 & 255u32;
    let mut v258: u32 = v257 ^ 50u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 442u32;
    let mut v261: u32 = v258.wrapping_sub(v260);
    let mut v262: u32 = v261 << 16 as u64;
    let mut v263: u32 = v240 ^ 50u32;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u32 = v264 & 450u32;
    let mut v266: u32 = v263.wrapping_sub(v265);
    let mut v267: u32 = v266 << 8 as u64;
    let mut v268: u64 = v83
        .wrapping_add(4643 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u32 = v269 as u32;
    let mut v271: u32 = v270 & 255u32;
    let mut v272: u32 = v236.wrapping_add(2308964352u32);
    let mut v273: u32 = v272 ^ 2308964352u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 1415839744u32;
    let mut v276: u32 = v273.wrapping_add(707924774u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v267.wrapping_add(3421430016u32);
    let mut v279: u32 = v278 ^ 3421430016u32;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 1681602048u32;
    let mut v282: u32 = v279.wrapping_add(1914543047u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    let mut v284: u32 = v277 ^ 707924774u32;
    let mut v285: u32 = v283 ^ 1914543047u32;
    let mut v286: u32 = v285 | v284;
    let mut v287: u32 = v286 << 1 as u64;
    let mut v288: u32 = v287 & 282958488u32;
    let mut v289: u32 = v286.wrapping_add(141479244u32);
    let mut v290: u32 = v289.wrapping_sub(v288);
    let mut v291: u32 = v271 ^ 50u32;
    let mut v292: u32 = v291 << 1 as u64;
    let mut v293: u32 = v292 & 108u32;
    let mut v294: u32 = v291.wrapping_add(534733110u32);
    let mut v295: u32 = v294.wrapping_sub(v293);
    let mut v296: u32 = v290 ^ 141479244u32;
    let mut v297: u32 = v295 ^ 534733110u32;
    let mut v298: u32 = v296 | v297;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 982474u32;
    let mut v301: u32 = v298.wrapping_sub(v300);
    let mut v302: u32 = v301 << 8 as u64;
    let mut v303: u32 = v302.wrapping_add(125756672u32);
    let mut v304: u32 = v303 ^ 125756672u32;
    let mut v305: u32 = v304 << 1 as u64;
    let mut v306: u32 = v305 & 1246247424u32;
    let mut v307: u32 = v304.wrapping_add(623123732u32);
    let mut v308: u32 = v307.wrapping_sub(v306);
    let mut v309: u32 = v308 ^ 623123732u32;
    let mut v310: u32 = v231 ^ 2102891454u32;
    let mut v311: u32 = v309 | v310;
    let mut v312: u64 = v311 as u64;
    let mut v313: u64 = v6
        .wrapping_add(18446744073709550336 as u64);
    prefix_write_sized::<8>(ctx, v313, v312);
    let mut v315: u64 = v83
        .wrapping_add(1123 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u32 = v316 as u32;
    let mut v318: u32 = v317 & 255u32;
    let mut v319: u32 = v318 ^ 50u32;
    let mut v320: u32 = v318 << 1 as u64;
    let mut v321: u32 = v320 & 2u32;
    let mut v322: u32 = v319.wrapping_sub(v321);
    let mut v323: u32 = v322 << 8 as u64;
    let mut v324: u64 = v83
        .wrapping_add(5811 as u64);
    let mut v325: u64 = prefix_read_sized::<1>(ctx, v324);
    let mut v326: u32 = v325 as u32;
    let mut v327: u32 = v326 & 255u32;
    let mut v328: u32 = v262.wrapping_add(1625096192u32);
    let mut v329: u32 = v328 ^ 1625096192u32;
    let mut v330: u32 = v329 << 1 as u64;
    let mut v331: u32 = v330 & 422313984u32;
    let mut v332: u32 = v329.wrapping_add(211188940u32);
    let mut v333: u32 = v332.wrapping_sub(v331);
    let mut v334: u32 = v323.wrapping_add(3799646464u32);
    let mut v335: u32 = v334 ^ 3799646464u32;
    let mut v336: u32 = v335 << 1 as u64;
    let mut v337: u32 = v336 & 1380877312u32;
    let mut v338: u32 = v335.wrapping_add(1764180630u32);
    let mut v339: u32 = v338.wrapping_sub(v337);
    let mut v340: u32 = v333 ^ 211188940u32;
    let mut v341: u32 = v339 ^ 1764180630u32;
    let mut v342: u32 = v341 | v340;
    let mut v343: u32 = v342 << 1 as u64;
    let mut v344: u32 = v343 & 2772007996u32;
    let mut v345: u32 = v342.wrapping_add(1386003998u32);
    let mut v346: u32 = v345.wrapping_sub(v344);
    let mut v347: u64 = v83
        .wrapping_add(2936 as u64);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = v349 & 255u32;
    let mut v351: u32 = v327 ^ 50u32;
    let mut v352: u32 = v351 << 1 as u64;
    let mut v353: u32 = v352 & 504u32;
    let mut v354: u32 = v351.wrapping_add(896529404u32);
    let mut v355: u32 = v354.wrapping_sub(v353);
    let mut v356: u32 = v350 ^ 50u32;
    let mut v357: u32 = v356 << 1 as u64;
    let mut v358: u32 = v357 & 56u32;
    let mut v359: u32 = v356.wrapping_add(1757334812u32);
    let mut v360: u32 = v359.wrapping_sub(v358);
    let mut v361: u32 = v346 ^ 1386003998u32;
    let mut v362: u32 = v360 ^ 1757334812u32;
    let mut v363: u32 = v361 | v362;
    let mut v364: u32 = v363 << 1 as u64;
    let mut v365: u32 = v364 & 12497562u32;
    let mut v366: u32 = v363.wrapping_sub(v365);
    let mut v367: u32 = v366 << 8 as u64;
    let mut v368: u64 = v83
        .wrapping_add(1457 as u64);
    let mut v369: u64 = prefix_read_sized::<1>(ctx, v368);
    let mut v370: u32 = v369 as u32;
    let mut v371: u32 = v370 & 255u32;
    let mut v372: u32 = v367.wrapping_add(1599687936u32);
    let mut v373: u32 = v372 ^ 1599687936u32;
    let mut v374: u32 = v373 << 1 as u64;
    let mut v375: u32 = v374 & 974556672u32;
    let mut v376: u32 = v373.wrapping_add(487278559u32);
    let mut v377: u32 = v376.wrapping_sub(v375);
    let mut v378: u32 = v371 ^ 50u32;
    let mut v379: u32 = v378 << 1 as u64;
    let mut v380: u32 = v379 & 436u32;
    let mut v381: u32 = v378.wrapping_sub(v380);
    let mut v382: u32 = v381 << 16 as u64;
    let mut v383: u32 = v382.wrapping_add(1675231232u32);
    let mut v384: u32 = v383 ^ 1675231232u32;
    let mut v385: u32 = v384 << 1 as u64;
    let mut v386: u32 = v385 & 1733820416u32;
    let mut v387: u32 = v384.wrapping_add(1940702833u32);
    let mut v388: u32 = v387.wrapping_sub(v386);
    let mut v389: u64 = v156
        .wrapping_add(5500 as u64);
    let mut v390: u64 = prefix_read_sized::<1>(ctx, v389);
    let mut v391: u32 = v390 as u32;
    let mut v392: u32 = v391 & 255u32;
    let mut v393: u32 = v280 & 421024768u32;
    let mut v394: u32 = v279.wrapping_add(1284254314u32);
    let mut v395: u32 = v394.wrapping_sub(v393);
    let mut v396: u64 = v83
        .wrapping_add(4112 as u64);
    let mut v397: u64 = prefix_read_sized::<1>(ctx, v396);
    let mut v398: u64 = v397 & (255 as u64);
    let mut v399: u32 = v388 ^ 1940702833u32;
    let mut v400: u32 = v395 ^ 1284254314u32;
    let mut v401: u32 = v399 | v400;
    let mut v402: u32 = v401 << 1 as u64;
    let mut v403: u32 = v402 & 1988820730u32;
    let mut v404: u32 = v401.wrapping_add(994410365u32);
    let mut v405: u32 = v404.wrapping_sub(v403);
    let mut v406: u32 = v392 ^ 50u32;
    let mut v407: u32 = v406 << 1 as u64;
    let mut v408: u32 = v407 & 190u32;
    let mut v409: u32 = v406.wrapping_add(1929083231u32);
    let mut v410: u32 = v409.wrapping_sub(v408);
    let mut v411: u32 = v377 ^ 487278559u32;
    let mut v412: u32 = v410 ^ 1929083231u32;
    let mut v413: u32 = v411 | v412;
    let mut v414: u64 = v413 as u64;
    let mut v415: u64 = v6
        .wrapping_add(18446744073709550464 as u64);
    prefix_write_sized::<8>(ctx, v415, v414);
    let mut v417: u64 = v83
        .wrapping_add(99 as u64);
    let mut v418: u64 = prefix_read_sized::<1>(ctx, v417);
    let mut v419: u32 = v418 as u32;
    let mut v420: u32 = v419 & 255u32;
    let mut v421: u32 = v420 ^ 50u32;
    let mut v422: u32 = v421 << 1 as u64;
    let mut v423: u32 = v422 & 234u32;
    let mut v424: u32 = v421.wrapping_add(1697214837u32);
    let mut v425: u32 = v424.wrapping_sub(v423);
    let mut v426: u32 = v405 ^ 994410365u32;
    let mut v427: u32 = v355 ^ 896529404u32;
    let mut v428: u32 = v426 | v427;
    let mut v429: u32 = v428 << 1 as u64;
    let mut v430: u32 = v429 & 3040432u32;
    let mut v431: u32 = v428.wrapping_sub(v430);
    let mut v432: u64 = v398 ^ (50 as u64);
    let mut v433: u64 = v432 << 1 as u64;
    let mut v434: u64 = v433 & (298 as u64);
    let mut v435: u64 = v432.wrapping_sub(v434);
    let mut v436: u32 = v435 as u32;
    let mut v437: u32 = v436.wrapping_add(543595413u32);
    let mut v438: u64 = v83
        .wrapping_add(2261 as u64);
    let mut v439: u64 = prefix_read_sized::<1>(ctx, v438);
    let mut v440: u32 = v439 as u32;
    let mut v441: u32 = v440 & 255u32;
    let mut v442: u32 = v441 ^ 50u32;
    let mut v443: u32 = v442 << 1 as u64;
    let mut v444: u32 = v443 & 390u32;
    let mut v445: u32 = v442.wrapping_sub(v444);
    let mut v446: u64 = v83
        .wrapping_add(3323 as u64);
    let mut v447: u64 = prefix_read_sized::<1>(ctx, v446);
    let mut v448: u32 = v447 as u32;
    let mut v449: u32 = v448 & 255u32;
    let mut v450: u32 = v449 ^ 50u32;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 426u32;
    let mut v453: u32 = v450.wrapping_sub(v452);
    let mut v454: u32 = v445 << 16 as u64;
    let mut v455: u32 = v454.wrapping_add(1925382144u32);
    let mut v456: u32 = v455 ^ 1925382144u32;
    let mut v457: u32 = v456 & 2072772608u32;
    let mut v458: u32 = v455 & 524288u32;
    let mut v459: u32 = v457 ^ v458;
    let mut v460: u32 = v456.wrapping_add(2072306140u32);
    let mut v461: u32 = v459 << 1 as u64;
    let mut v462: u32 = v460.wrapping_sub(v461);
    let mut v463: u32 = v453 << 8 as u64;
    let mut v464: u32 = v463.wrapping_add(3931100416u32);
    let mut v465: u32 = v464 ^ 3931100416u32;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 583896064u32;
    let mut v468: u32 = v465.wrapping_add(291948276u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u32 = v462 ^ 2072306140u32;
    let mut v471: u32 = v469 ^ 291948276u32;
    let mut v472: u32 = v471 | v470;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 1513025454u32;
    let mut v475: u32 = v472.wrapping_add(756512727u32);
    let mut v476: u32 = v475.wrapping_sub(v474);
    let mut v477: u64 = v83
        .wrapping_add(1199 as u64);
    let mut v478: u64 = prefix_read_sized::<1>(ctx, v477);
    let mut v479: u32 = v478 as u32;
    let mut v480: u32 = v479 & 255u32;
    let mut v481: u32 = v480 ^ 50u32;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 290u32;
    let mut v484: u32 = v481.wrapping_add(2081083281u32);
    let mut v485: u32 = v484.wrapping_sub(v483);
    let mut v486: u32 = v476 ^ 756512727u32;
    let mut v487: u32 = v485 ^ 2081083281u32;
    let mut v488: u32 = v486 | v487;
    let mut v489: u32 = v488 << 1 as u64;
    let mut v490: u32 = v489 & 12667644u32;
    let mut v491: u32 = v488.wrapping_sub(v490);
    let mut v492: u32 = v491 << 8 as u64;
    let mut v493: u32 = v492.wrapping_add(1621458432u32);
    let mut v494: u32 = v493 ^ 1621458432u32;
    let mut v495: u32 = v494 << 1 as u64;
    let mut v496: u32 = v495 & 4061720064u32;
    let mut v497: u32 = v494.wrapping_add(2030860092u32);
    let mut v498: u32 = v497.wrapping_sub(v496);
    let mut v499: u64 = v156
        .wrapping_add(6122 as u64);
    let mut v500: u64 = prefix_read_sized::<1>(ctx, v499);
    let mut v501: u32 = v500 as u32;
    let mut v502: u32 = v501 & 255u32;
    let mut v503: u32 = v502 ^ 50u32;
    let mut v504: u32 = v503 << 1 as u64;
    let mut v505: u32 = v504 & 372u32;
    let mut v506: u32 = v503.wrapping_add(628780218u32);
    let mut v507: u32 = v506.wrapping_sub(v505);
    let mut v508: u32 = v431 << 8 as u64;
    let mut v509: u32 = v498 ^ 2030860092u32;
    let mut v510: u32 = v425 ^ 1697214837u32;
    let mut v511: u32 = v509 | v510;
    let mut v512: u64 = v511 as u64;
    let mut v513: u32 = v508.wrapping_add(389175296u32);
    let mut v514: u32 = v513 ^ 389175296u32;
    let mut v515: u32 = v514 << 1 as u64;
    let mut v516: u32 = v515 & 1184297472u32;
    let mut v517: u32 = v514.wrapping_add(592148872u32);
    let mut v518: u32 = v517.wrapping_sub(v516);
    let mut v519: u64 = v83
        .wrapping_add(706 as u64);
    let mut v520: u64 = prefix_read_sized::<1>(ctx, v519);
    let mut v521: u64 = v520 & (255 as u64);
    let mut v522: u64 = v521 ^ (50 as u64);
    let mut v523: u64 = v522 << 1 as u64;
    let mut v524: u64 = v523 & (28 as u64);
    let mut v525: u64 = v522.wrapping_sub(v524);
    let mut v526: u32 = v525 as u32;
    let mut v527: u32 = v526.wrapping_add(564780814u32);
    let mut v528: u64 = v83
        .wrapping_add(3998 as u64);
    let mut v529: u64 = prefix_read_sized::<1>(ctx, v528);
    let mut v530: u32 = v529 as u32;
    let mut v531: u32 = v530 & 255u32;
    let mut v532: u32 = v531 ^ 50u32;
    let mut v533: u32 = v532 << 1 as u64;
    let mut v534: u32 = v533 & 444u32;
    let mut v535: u32 = v532.wrapping_sub(v534);
    let mut v536: u32 = v518 ^ 592148872u32;
    let mut v537: u32 = v437 ^ 543595413u32;
    let mut v538: u32 = v536 | v537;
    let mut v539: u64 = v538 as u64;
    let mut v540: u32 = v437 << 16 as u64;
    let mut v541: u32 = v540 ^ 2610233344u32;
    let mut v542: u64 = v541 as u64;
    let mut v543: u32 = v541 << 1 as u64;
    let mut v544: u32 = v543 & 465567744u32;
    let mut v545: u32 = v541.wrapping_add(232826198u32);
    let mut v546: u32 = v545.wrapping_sub(v544);
    let mut v547: u32 = v535 << 8 as u64;
    let mut v548: u32 = v547.wrapping_add(3626622464u32);
    let mut v549: u32 = v548 ^ 3626622464u32;
    let mut v550: u32 = v549 << 1 as u64;
    let mut v551: u32 = v550 & 26120192u32;
    let mut v552: u32 = v549.wrapping_add(13060258u32);
    let mut v553: u32 = v552.wrapping_sub(v551);
    let mut v554: u32 = v546 ^ 232826198u32;
    let mut v555: u32 = v553 ^ 13060258u32;
    let mut v556: u32 = v555 | v554;
    let mut v557: u32 = v556 << 1 as u64;
    let mut v558: u32 = v557 & 991427060u32;
    let mut v559: u32 = v556.wrapping_add(1569455354u32);
    let mut v560: u32 = v559.wrapping_sub(v558);
    let mut v561: u32 = v560 ^ 1569455354u32;
    let mut v562: u32 = v507 ^ 628780218u32;
    let mut v563: u32 = v561 | v562;
    let mut v564: u32 = v563 << 1 as u64;
    let mut v565: u32 = v564 & 2919620u32;
    let mut v566: u32 = v563.wrapping_sub(v565);
    let mut v567: u64 = v83
        .wrapping_add(5045 as u64);
    let mut v568: u64 = prefix_read_sized::<1>(ctx, v567);
    let mut v569: u32 = v568 as u32;
    let mut v570: u32 = v569 & 255u32;
    let mut v571: u32 = v570 ^ 50u32;
    let mut v572: u32 = v571 << 1 as u64;
    let mut v573: u32 = v572 & 40u32;
    let mut v574: u32 = v571.wrapping_sub(v573);
    let mut v575: u64 = v83
        .wrapping_add(5189 as u64);
    let mut v576: u64 = prefix_read_sized::<1>(ctx, v575);
    let mut v577: u32 = v576 as u32;
    let mut v578: u32 = v577 & 255u32;
    let mut v579: u32 = v578 ^ 50u32;
    let mut v580: u32 = v579 << 1 as u64;
    let mut v581: u32 = v580 & 478u32;
    let mut v582: u32 = v579.wrapping_sub(v581);
    let mut v583: u32 = v574 << 16 as u64;
    let mut v584: u32 = v583.wrapping_add(4111728640u32);
    let mut v585: u32 = v584 ^ 4111728640u32;
    let mut v586: u32 = v585 << 1 as u64;
    let mut v587: u32 = v586 & 557973504u32;
    let mut v588: u32 = v585.wrapping_add(1352785636u32);
    let mut v589: u32 = v588.wrapping_sub(v587);
    let mut v590: u32 = v582 << 8 as u64;
    let mut v591: u32 = v590.wrapping_add(1548480256u32);
    let mut v592: u32 = v591 ^ 1548480256u32;
    let mut v593: u32 = v592 << 1 as u64;
    let mut v594: u32 = v593 & 1531881984u32;
    let mut v595: u32 = v592.wrapping_add(765940999u32);
    let mut v596: u32 = v595.wrapping_sub(v594);
    let mut v597: u32 = v589 ^ 1352785636u32;
    let mut v598: u32 = v596 ^ 765940999u32;
    let mut v599: u32 = v598 | v597;
    let mut v600: u32 = v599 << 1 as u64;
    let mut v601: u32 = v600 & 288336542u32;
    let mut v602: u32 = v599.wrapping_add(144168271u32);
    let mut v603: u32 = v602.wrapping_sub(v601);
    let mut v604: u32 = v566 << 8 as u64;
    let mut v605: u32 = v604.wrapping_add(373711360u32);
    let mut v606: u32 = v605 ^ 373711360u32;
    let mut v607: u32 = v606 << 1 as u64;
    let mut v608: u32 = v607 & 1805952000u32;
    let mut v609: u32 = v606.wrapping_add(902976197u32);
    let mut v610: u32 = v609.wrapping_sub(v608);
    let mut v611: u64 = v83
        .wrapping_add(4931 as u64);
    let mut v612: u64 = prefix_read_sized::<1>(ctx, v611);
    let mut v613: u32 = v612 as u32;
    let mut v614: u32 = v613 & 255u32;
    let mut v615: u32 = v614 ^ 50u32;
    let mut v616: u32 = v615 << 1 as u64;
    let mut v617: u32 = v616 & 54u32;
    let mut v618: u32 = v615.wrapping_add(360781595u32);
    let mut v619: u32 = v618.wrapping_sub(v617);
    let mut v620: u32 = v603 ^ 144168271u32;
    let mut v621: u32 = v619 ^ 360781595u32;
    let mut v622: u32 = v620 | v621;
    let mut v623: u32 = v622 << 1 as u64;
    let mut v624: u32 = v623 & 9753548u32;
    let mut v625: u32 = v622.wrapping_sub(v624);
    let mut v626: u32 = v625 << 8 as u64;
    let mut v627: u32 = v626.wrapping_add(3395937792u32);
    let mut v628: u32 = v627 ^ 3395937792u32;
    let mut v629: u32 = v628 << 1 as u64;
    let mut v630: u32 = v629 & 3691332096u32;
    let mut v631: u32 = v628.wrapping_add(1845666277u32);
    let mut v632: u32 = v631.wrapping_sub(v630);
    let mut v633: u64 = v83
        .wrapping_add(4127 as u64);
    let mut v634: u64 = prefix_read_sized::<1>(ctx, v633);
    let mut v635: u32 = v634 as u32;
    let mut v636: u32 = v635 & 255u32;
    let mut v637: u32 = v636 ^ 50u32;
    let mut v638: u32 = v637 << 1 as u64;
    let mut v639: u32 = v638 & 168u32;
    let mut v640: u32 = v637.wrapping_add(820799316u32);
    let mut v641: u32 = v640.wrapping_sub(v639);
    let mut v642: u32 = v632 ^ 1845666277u32;
    let mut v643: u32 = v641 ^ 820799316u32;
    let mut v644: u32 = v642 | v643;
    let mut v645: u64 = v644 as u64;
    let mut v646: u32 = v610 ^ 902976197u32;
    let mut v647: u32 = v527 ^ 564780814u32;
    let mut v648: u32 = v646 | v647;
    let mut v649: u64 = v648 as u64;
    let mut v650: u64 = v10 << 32 as u64;
    let mut v651: u64 = (v650 as i64 >> 30 as u64)
        as u64;
    let mut v652: u64 = v16.wrapping_add(v651);
    let mut v653: u64 = prefix_read_sized::<4>(ctx, v652);
    let mut v654: u64 = v653 << 32 as u64;
    let mut v655: u64 = (v654 as i64 >> 32 as u64)
        as u64;
    let mut v656: u64 = p1
        .wrapping_add(2899543 as u64);
    let mut v657: u64 = v656.wrapping_add(v655);
    let mut v658: u64 = v10
        .wrapping_add(10 as u64);
    let mut v659: u64 = v658 & (4294967295 as u64);
    let mut v660: u32 = v222 << 10 as u64;
    let mut v661: u32 = v660.wrapping_add(3703921664u32);
    let mut v662: u32 = v661 ^ 3703921664u32;
    let mut v663: u32 = v662 << 1 as u64;
    let mut v664: u64 = v663 as u64;
    let mut v665: u32 = v662.wrapping_add(422810607u32);
    let mut v666: u64 = v665 as u64;
    prefix_write_sized::<8>(ctx, v77, v666);
    let mut v668: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v669: u64 = v668 & (4294967295 as u64);
    let mut v670: u64 = v669 ^ (659326580 as u64);
    prefix_write_sized::<4>(ctx, v70, v670);
    let mut v672: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v673: u32 = v672 as u32;
    let mut v674: u32 = v673 << 1 as u64;
    let mut v675: u32 = v674 ^ v673;
    let mut v676: u8 = ((v674 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v677: u8 = v674 as u8;
    let mut v678: u8 = (v677 as u64 >> 4 as u64)
        as u8;
    let mut v679: u8 = v678 ^ v677;
    let mut v680: u8 = (v679 as u64 >> 2 as u64)
        as u8;
    let mut v681: u8 = v680 ^ v679;
    let mut v682: u8 = (v681 as u64 >> 1 as u64)
        as u8;
    let mut v683: u8 = v682 ^ v681;
    let mut v684: u64 = v674 as u64;
    let mut v685: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<4>(ctx, v685, v684);
    let mut v687: u64 = prefix_read_sized::<8>(ctx, v415);
    let mut v688: u64 = v687 << 1 as u64;
    let mut v689: u64 = v688 & (4294967294 as u64);
    let mut v690: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    prefix_write_sized::<4>(ctx, v690, v689);
    let mut v692: u64 = v6
        .wrapping_add(18446744073709540560 as u64);
    prefix_write_sized::<8>(ctx, v692, v512);
    let mut v694: u32 = v511 << 1 as u64;
    let mut v695: u64 = v694 as u64;
    prefix_write_sized::<4>(ctx, v34, v695);
    let mut v697: u64 = v6
        .wrapping_add(18446744073709540624 as u64);
    prefix_write_sized::<8>(ctx, v697, v539);
    let mut v699: u32 = v538 << 1 as u64;
    let mut v700: u64 = v699 as u64;
    prefix_write_sized::<4>(ctx, v42, v700);
    let mut v702: u64 = v6
        .wrapping_add(18446744073709540584 as u64);
    prefix_write_sized::<8>(ctx, v702, v645);
    let mut v704: u32 = v644 << 1 as u64;
    let mut v705: u64 = v704 as u64;
    prefix_write_sized::<4>(ctx, v49, v705);
    let mut v707: u64 = v6
        .wrapping_add(18446744073709540552 as u64);
    prefix_write_sized::<8>(ctx, v707, v649);
    let mut v709: u32 = v648 << 1 as u64;
    let mut v710: u64 = v709 as u64;
    prefix_write_sized::<4>(ctx, v63, v710);
    let mut v712: u64 = p1
        .wrapping_add(2901968 as u64);
    let mut v713: u64 = p1
        .wrapping_add(2902172 as u64);
    prefix_write_sized::<8>(ctx, v56, v83);
    let mut v715: u64 = v657.wrapping_sub(p1);
    *p0 = v659;
    *v0 = 2859588109 as u64;
    *v1 = v710;
    *v2 = v645;
    *v3 = 152529600 as u64;
    *v4 = v542;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v512;
    *v12 = v657;
    *v14 = v16;
    *v15 = v664;
    *v17 = v83;
    *v19 = v713;
    *v21 = v712;
    let mut v732: u64 = v672 >> 31 as u64;
    let mut v733: u64 = v732 & (1 as u64);
    let mut v734: u8 = v683 << 2 as u64;
    let mut v735: u8 = v734 & 4u8;
    let mut v736: u8 = v735 ^ 4u8;
    let mut v737: u64 = v736 as u64;
    let mut v738: u64 = (if v676 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v739: u32 = (v674 as u64 >> 24 as u64)
        as u32;
    let mut v740: u32 = v739 & 128u32;
    let mut v741: u64 = v740 as u64;
    let mut v742: u32 = (v675 as u64 >> 20 as u64)
        as u32;
    let mut v743: u32 = v742 & 2048u32;
    let mut v744: u64 = v743 as u64;
    let mut v745: u64 = v738 | v733;
    let mut v746: u64 = v745 | v741;
    let mut v747: u64 = v746 | v744;
    let mut v748: u64 = v747 | v737;
    *v22 = v748;
    *v23 = 2245 as u64;
    return v715;
}
pub(crate) unsafe fn temari_spc_key_setup_2c47d0(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v6 as u32;
    let mut v30: u32 = v29.wrapping_mul(6419u32);
    let mut v31: u32 = v29.wrapping_mul(5621u32);
    let mut v32: u32 = v31.wrapping_add(1650771460u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v2.wrapping_mul(v33);
    let mut v35: u64 = v34 >> 44 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294961144u32);
    let mut v38: u32 = v37.wrapping_add(v32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v6.wrapping_add(1 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v22.wrapping_add(v39);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44 & 255u32;
    let mut v46: u32 = v45 ^ 3078619101u32;
    let mut v47: u32 = v44 << 1 as u64;
    let mut v48: u32 = v47 & 478u32;
    let mut v49: u32 = v48 ^ 68u32;
    let mut v50: u32 = v49.wrapping_add(v46);
    let mut v51: u32 = v30.wrapping_add(201257086u32);
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v52
        .wrapping_mul(125400505 as u64);
    let mut v54: u64 = v53 >> 40 as u64;
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55.wrapping_mul(4294958528u32);
    let mut v57: u32 = v56.wrapping_add(v51);
    let mut v58: u64 = v57 as u64;
    let mut v59: u32 = v50.wrapping_mul(5621u32);
    let mut v60: u32 = v59.wrapping_add(3813231911u32);
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = v2.wrapping_mul(v61);
    let mut v63: u64 = v62 >> 44 as u64;
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64.wrapping_mul(4294961144u32);
    let mut v66: u32 = v65.wrapping_add(v60);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v22.wrapping_add(v67);
    let mut v69: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v70: u32 = v69 as u32;
    let mut v71: u32 = v70 & 255u32;
    let mut v72: u32 = v71 ^ 50u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 104u32;
    let mut v75: u32 = v72.wrapping_add(1307565876u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v58 << 2 as u64;
    let mut v81: u64 = v79.wrapping_add(v80);
    prefix_write_sized::<4>(ctx, v81, v77);
    let mut v83: u64 = v6 & (4294967295 as u64);
    let mut v84: u8 = ((v83 == (152529855 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u64 = (if v84 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = (if v84 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = (if v84 as i32 != 0 {
        0 as u64
    } else {
        4294967293 as u64
    }) as u64;
    let mut v88: u32 = v84 as u32;
    let mut v89: u32 = v0 as u32;
    let mut v90: u32 = v88.wrapping_add(v89);
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = v87.wrapping_add(v0);
    let mut v93: u64 = v92.wrapping_add(v85);
    let mut v94: u64 = v93 & (4294967295 as u64);
    let mut v95: u64 = v90 as i32 as u64;
    let mut v96: u64 = v95 << 2 as u64;
    let mut v97: u64 = v96.wrapping_add(v18);
    let mut v98: u64 = prefix_read_sized::<4>(ctx, v97);
    let mut v99: u64 = v98 << 32 as u64;
    let mut v100: u64 = (v99 as i64 >> 32 as u64)
        as u64;
    let mut v101: u64 = v100.wrapping_add(v26);
    let mut v102: u8 = ((v101 < v100) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v103: u64 = v26 ^ v100;
    let mut v104: u64 = v103
        ^ (18446744073709551615 as u64);
    let mut v105: u64 = v101 ^ v100;
    let mut v106: u64 = v105 & v104;
    let mut v107: u8 = ((v101 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v108: u8 = v101 as u8;
    let mut v109: u8 = (v108 as u64 >> 4 as u64)
        as u8;
    let mut v110: u8 = v109 ^ v108;
    let mut v111: u8 = (v110 as u64 >> 2 as u64)
        as u8;
    let mut v112: u8 = v111 ^ v110;
    let mut v113: u8 = (v112 as u64 >> 1 as u64)
        as u8;
    let mut v114: u8 = v113 ^ v112;
    *p0 = v94;
    *v1 = v2;
    *v3 = v101;
    *v4 = v86;
    *v5 = v41;
    *v7 = v91;
    *v8 = v9;
    *v10 = v11;
    *v12 = v58;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v131: u8 = v114 << 2 as u64;
    let mut v132: u8 = v131 & 4u8;
    let mut v133: u8 = v102;
    let mut v134: u8 = v132 | v133;
    let mut v135: u8 = v134 ^ 4u8;
    let mut v136: u64 = v135 as u64;
    let mut v137: u64 = (if v107 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v138: u64 = v101 >> 56 as u64;
    let mut v139: u64 = v138 & (128 as u64);
    let mut v140: u64 = v106 >> 52 as u64;
    let mut v141: u64 = v140 & (2048 as u64);
    let mut v142: u64 = v139 | v137;
    let mut v143: u64 = v142 | v141;
    let mut v144: u64 = v143 | v136;
    *v27 = v144;
    *v28 = 2245 as u64;
    let mut v147: u64 = v101.wrapping_sub(p1);
    return v147;
}
pub(crate) unsafe fn temari_spc_key_setup_2c489c(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v11
        .wrapping_add(18446744073709551304 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v0 << 32 as u64;
    let mut v34: u64 = v0.wrapping_add(3 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v37: u64 = v21.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = v40.wrapping_add(v26);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = v26 ^ v40;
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
    *p0 = v35;
    *v1 = v2;
    *v3 = v41;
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
    *v24 = v32;
    *v25 = v26;
    *v27 = v28;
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
    *v29 = v85;
    *v30 = 2245 as u64;
    return v55;
}
