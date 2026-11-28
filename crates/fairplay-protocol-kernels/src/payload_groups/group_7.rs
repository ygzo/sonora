#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};
use super::super::memory::memset;

pub(crate) unsafe fn temari_payload_block_3e87d8(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709549176 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v26 << 32 as u64;
    let mut v32: u64 = v26.wrapping_add(10 as u64 as u64);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    let mut v34: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v6);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(4098008 as u64 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073705453607 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v39;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = (v48 as u64 ^ v47 as u64) as u8;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = (v52 as u64 ^ v51 as u64) as u8;
    let mut v54: u64 = v9
        .wrapping_add(18446744073709549016 as u64 as u64);
    let mut v55: u64 = temari_payload_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v40.wrapping_sub(p1);
    *p0 = v38;
    *v0 = v1;
    *v2 = v40;
    *v3 = v4;
    *v5 = v6;
    *v7 = v30;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v55;
    *v25 = v33;
    let mut v73: u8 = ((v53 as u64) << 2 as u64)
        as u8;
    let mut v74: u8 = (v73 as u64 & 4 as u64 as u64)
        as u8;
    let mut v75: u8 = v41;
    let mut v76: u8 = (v74 as u64 | v75 as u64) as u8;
    let mut v77: u8 = (v76 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v40 >> 56 as u64;
    let mut v81: u64 = v80 & 128 as u64 as u64;
    let mut v82: u64 = v45 >> 52 as u64;
    let mut v83: u64 = v82 & 2048 as u64 as u64;
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v27 = v86;
    *v28 = 2245 as u64 as u64;
    return v56;
}
pub(crate) unsafe fn temari_payload_block_3e8800(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u64 = v27
        .wrapping_add(4294967291 as u64 as u64);
    let mut v30: u64 = v29 & 4294967295 as u64 as u64;
    let mut v31: u64 = v10
        .wrapping_add(18446744073709547736 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<8>(ctx, v31);
    *p0 = 0 as u64 as u64;
    *v0 = v32;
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
    *v21 = v30;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    memset(
        v28 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 4098061 as u64;
}
pub(crate) unsafe fn temari_payload_block_3e880d(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v30: u64 = v10
        .wrapping_add(18446744073709550384 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    *p0 = 0 as u64 as u64;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v31;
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
    memset(
        v29 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 4098070 as u64;
}
pub(crate) unsafe fn temari_payload_block_3e8816(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v27: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v28: u64 = v9
        .wrapping_add(18446744073709548840 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709548784 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u8 = ((v31 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u8 = ((v29 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u8 = ((if v32 as i32 != 0 {
        1 as u64
    } else {
        v33 as u64
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v35: u64 = (if v34 as i32 != 0 {
        4294924411 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v36: u64 = v9
        .wrapping_add(18446744073709549808 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v24 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v27);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(4098048 as u64 as u64);
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u8 = ((v45 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u64 = (18446744073705453567 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v48: u64 = v47 ^ v43;
    let mut v49: u64 = v45 ^ v44;
    let mut v50: u64 = v49 & v48;
    let mut v51: u8 = ((v45 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = v45 as u8;
    let mut v53: u8 = (v52 as u64 >> 4 as u64) as u8;
    let mut v54: u8 = (v53 as u64 ^ v52 as u64) as u8;
    let mut v55: u8 = (v54 as u64 >> 2 as u64) as u8;
    let mut v56: u8 = (v55 as u64 ^ v54 as u64) as u8;
    let mut v57: u8 = (v56 as u64 >> 1 as u64) as u8;
    let mut v58: u8 = (v57 as u64 ^ v56 as u64) as u8;
    let mut v59: u64 = v9
        .wrapping_add(18446744073709549104 as u64 as u64);
    let mut v60: u64 = temari_payload_read_sized::<8>(ctx, v59);
    *p0 = v43;
    *v0 = v1;
    *v2 = v45;
    *v3 = v37;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v60;
    *v13 = v14;
    *v15 = v16;
    *v17 = v27;
    *v18 = v19;
    *v20 = v35;
    *v21 = v22;
    *v23 = v24;
    let mut v77: u8 = ((v58 as u64) << 2 as u64)
        as u8;
    let mut v78: u8 = (v77 as u64 & 4 as u64 as u64)
        as u8;
    let mut v79: u8 = v46;
    let mut v80: u8 = (v78 as u64 | v79 as u64) as u8;
    let mut v81: u8 = (v80 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u64 = v45 >> 56 as u64;
    let mut v85: u64 = v84 & 128 as u64 as u64;
    let mut v86: u64 = v50 >> 52 as u64;
    let mut v87: u64 = v86 & 2048 as u64 as u64;
    let mut v88: u64 = v85 | v83;
    let mut v89: u64 = v88 | v87;
    let mut v90: u64 = v89 | v82;
    *v25 = v90;
    *v26 = 2245 as u64 as u64;
    let mut v93: u64 = v45.wrapping_sub(p1);
    return v93;
}
pub(crate) unsafe fn temari_payload_block_3e8860(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u64 = v5
        .wrapping_add(18446744073709551600 as u64 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709549808 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v24 ^ 1656825729 as u64 as u64;
    let mut v33: u64 = v24 << 1 as u64;
    let mut v34: u64 = v33 & 1073700824 as u64 as u64;
    let mut v35: u64 = v34 ^ 981274840 as u64 as u64;
    let mut v36: u64 = v35.wrapping_add(v32);
    let mut v37: u64 = v36
        .wrapping_add(4118385231 as u64 as u64);
    let mut v38: u64 = v37 & 4294967295 as u64 as u64;
    let mut v39: u64 = v36 & 4294967295 as u64 as u64;
    let mut v40: u8 = ((v39 == 536850412 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v41: u64 = v15
        & 18446744073709551360 as u64 as u64;
    let mut v42: u8 = ((v40 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v41 | v43;
    let mut v45: u64 = v40 as u64;
    let mut v46: u64 = v20.wrapping_add(v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v18);
    let mut v50: u64 = temari_payload_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(4098144 as u64 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073705453471 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v57: u64 = v56 ^ v52;
    let mut v58: u64 = v54 ^ v53;
    let mut v59: u64 = v58 & v57;
    let mut v60: u8 = ((v54 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v61: u8 = v54 as u8;
    let mut v62: u8 = (v61 as u64 >> 4 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 2 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    let mut v66: u8 = (v65 as u64 >> 1 as u64) as u8;
    let mut v67: u8 = (v66 as u64 ^ v65 as u64) as u8;
    *p0 = 0 as u64 as u64;
    *v0 = v1;
    *v2 = v3;
    *v4 = v45;
    *v6 = v54;
    *v7 = v52;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v44;
    *v16 = v38;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v35;
    *v25 = v26;
    let mut v84: u8 = ((v67 as u64) << 2 as u64)
        as u8;
    let mut v85: u8 = (v84 as u64 & 4 as u64 as u64)
        as u8;
    let mut v86: u8 = v55;
    let mut v87: u8 = (v85 as u64 | v86 as u64) as u8;
    let mut v88: u8 = (v87 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = (if v60 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v91: u64 = v54 >> 56 as u64;
    let mut v92: u64 = v91 & 128 as u64 as u64;
    let mut v93: u64 = v59 >> 52 as u64;
    let mut v94: u64 = v93 & 2048 as u64 as u64;
    let mut v95: u64 = v92 | v90;
    let mut v96: u64 = v95 | v94;
    let mut v97: u64 = v96 | v89;
    *v27 = v97;
    *v28 = 2245 as u64 as u64;
    let mut v100: u64 = v54.wrapping_sub(p1);
    return v100;
}
pub(crate) unsafe fn temari_payload_block_3e88b8(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v31: u64 = v24 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v30, v31);
    let mut v33: u64 = v0 & 4294967040 as u64 as u64;
    let mut v34: u64 = v16 & 255 as u64 as u64;
    let mut v35: u64 = v34 | v33;
    let mut v36: u32 = v6 as u32;
    let mut v37: u32 = v35 as u32;
    let mut v38: u32 = (v37 as u64).wrapping_add(v36 as u64) as u32;
    let mut v39: u64 = v38 as u64;
    let mut v40: u32 = (v38 as u64)
        .wrapping_mul(4294966907 as u64 as u64) as u32;
    let mut v41: u32 = v22 as u32;
    let mut v42: u32 = (v40 as u64).wrapping_add(v41 as u64) as u32;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v10
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v44, v43);
    let mut v46: u32 = (v42 as u64)
        .wrapping_add(391 as u64 as u64) as u32;
    let mut v47: u64 = v46 as i32 as u64;
    let mut v48: u64 = v47 << 2 as u64;
    let mut v49: u64 = v48.wrapping_add(v20);
    let mut v50: u64 = temari_payload_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = p1
        .wrapping_add(4098232 as u64 as u64);
    let mut v54: u64 = v52.wrapping_add(v53);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = (18446744073705453383 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v57: u64 = v56 ^ v52;
    let mut v58: u64 = v54 ^ v53;
    let mut v59: u64 = v58 & v57;
    let mut v60: u8 = ((v54 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v61: u8 = v54 as u8;
    let mut v62: u8 = (v61 as u64 >> 4 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 2 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    let mut v66: u8 = (v65 as u64 >> 1 as u64) as u8;
    let mut v67: u8 = (v66 as u64 ^ v65 as u64) as u8;
    let mut v68: u64 = v10
        .wrapping_add(18446744073709545856 as u64 as u64);
    let mut v69: u64 = temari_payload_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v10
        .wrapping_add(18446744073709551344 as u64 as u64);
    let mut v71: u64 = temari_payload_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v10
        .wrapping_add(18446744073709551320 as u64 as u64);
    let mut v73: u64 = temari_payload_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v54.wrapping_sub(p1);
    *p0 = v52;
    *v1 = v2;
    *v3 = v4;
    *v5 = v39;
    *v7 = 831881540 as u64 as u64;
    *v8 = v54;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = 4294967296 as u64 as u64;
    *v17 = v18;
    *v19 = v20;
    *v21 = v69;
    *v23 = v71;
    *v25 = v73;
    *v26 = v27;
    let mut v91: u8 = ((v67 as u64) << 2 as u64)
        as u8;
    let mut v92: u8 = (v91 as u64 & 4 as u64 as u64)
        as u8;
    let mut v93: u8 = v55;
    let mut v94: u8 = (v92 as u64 | v93 as u64) as u8;
    let mut v95: u8 = (v94 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = (if v60 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v98: u64 = v54 >> 56 as u64;
    let mut v99: u64 = v98 & 128 as u64 as u64;
    let mut v100: u64 = v59 >> 52 as u64;
    let mut v101: u64 = v100 & 2048 as u64 as u64;
    let mut v102: u64 = v99 | v97;
    let mut v103: u64 = v102 | v101;
    let mut v104: u64 = v103 | v96;
    *v28 = v104;
    *v29 = 2245 as u64 as u64;
    return v74;
}
pub(crate) unsafe fn temari_payload_block_3e8910(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u32 = v4 as u32;
    let mut v27: u8 = ((v26 < 831881540 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v28: u64 = v4 & 4294967295 as u64 as u64;
    let mut v29: u32 = v15 as u32;
    let mut v30: u8 = ((v29 < 360268347 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = if v27 as i32 != 0 {
        v13
    } else {
        0 as u64
    };
    let mut v33: u64 = v32.wrapping_add(v28);
    let mut v34: u64 = v33.wrapping_add(v11);
    let mut v35: u64 = temari_payload_read_sized::<4>(ctx, v22);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v20);
    let mut v39: u64 = v37
        & 18446744073090685432 as u64 as u64;
    let mut v40: u64 = v34
        .wrapping_add(1315602108 as u64 as u64);
    let mut v41: u64 = v39.wrapping_add(v38);
    let mut v42: u64 = temari_payload_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 ^ v40;
    let mut v44: u32 = v33 as u32;
    let mut v45: u32 = (v44 as u64)
        .wrapping_add(12 as u64 as u64) as u32;
    let mut v46: u32 = (v45 as u64
        & 15 as u64 as u64) as u32;
    let mut v47: u32 = v43 as u32;
    let mut v48: u32 = (v47 as u64
        & 2147483647 as u64 as u64) as u32;
    let mut v49: u32 = (v48 as u64)
        .wrapping_mul(2776553895 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64 >> 16 as u64)
        as u32;
    let mut v51: u32 = (v50 as u64 ^ v49 as u64) as u32;
    let mut v52: u64 = v51 as u64;
    let mut v53: u32 = (v51 as u64)
        .wrapping_mul(2776553895 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64 >> 20 as u64)
        as u32;
    let mut v55: u32 = (v54 as u64
        & 4080 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64 | v46 as u64) as u32;
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v18.wrapping_add(v57);
    let mut v59: u64 = temari_payload_read_sized::<1>(ctx, v58);
    let mut v60: u64 = v34
        .wrapping_add(18446744072877670076 as u64 as u64);
    let mut v61: u64 = temari_payload_read_sized::<1>(ctx, v60);
    let mut v62: u64 = v61 ^ v59;
    let mut v63: u64 = v62 & 255 as u64 as u64;
    let mut v64: u32 = (v51 as u64)
        .wrapping_mul(4294967207 as u64 as u64) as u32;
    let mut v65: u8 = v64 as u8;
    let mut v66: u8 = v62 as u8;
    let mut v67: u8 = (v65 as u64 ^ v66 as u64) as u8;
    let mut v68: u8 = ((v65 as i32 == v66 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v69: u8 = (v67 as u64 >> 4 as u64) as u8;
    let mut v70: u8 = (v69 as u64 ^ v67 as u64) as u8;
    let mut v71: u8 = (v70 as u64 >> 2 as u64) as u8;
    let mut v72: u8 = (v71 as u64 ^ v70 as u64) as u8;
    let mut v73: u8 = (v72 as u64 >> 1 as u64) as u8;
    let mut v74: u8 = (v73 as u64 ^ v72 as u64) as u8;
    let mut v75: u32 = (v64 as u64
        & 4294967040 as u64 as u64) as u32;
    let mut v76: u32 = v67 as u32;
    let mut v77: u32 = (v75 as u64 | v76 as u64) as u32;
    let mut v78: u64 = v77 as u64;
    *p0 = v63;
    *v0 = v32;
    *v1 = v78;
    *v2 = v52;
    *v3 = v4;
    *v5 = v31;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v33;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v38;
    let mut v95: u8 = ((v74 as u64) << 2 as u64)
        as u8;
    let mut v96: u8 = (v95 as u64 & 4 as u64 as u64)
        as u8;
    let mut v97: u8 = (v96 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = (if v68 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v100: u8 = (v67 as u64
        & 128 as u64 as u64) as u8;
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = v99 | v101;
    let mut v103: u64 = v102 | v98;
    *v24 = v103;
    *v25 = 2245 as u64 as u64;
    return 4098446 as u64;
}
pub(crate) unsafe fn temari_payload_block_3e898e(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v32: u64 = *v31;
    let mut v33: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v34: u64 = *v33;
    let mut v35: u64 = v16
        .wrapping_add(18446744072877670076 as u64 as u64);
    let mut v36: u64 = v35.wrapping_add(v22);
    let mut v37: u64 = v4 & 255 as u64 as u64;
    temari_payload_write_sized::<1>(ctx, v36, v37);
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
    *v27 = v28;
    *v29 = v30;
    let mut v55: u64 = v32 & 2245 as u64 as u64;
    let mut v56: u64 = v34 & 2245 as u64 as u64;
    *v31 = v55;
    *v33 = v56;
    return 4098454 as u64;
}
pub(crate) unsafe fn temari_payload_block_3e8996(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v30: u64 = v5.wrapping_add(1 as u64 as u64);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u32 = v5 as u32;
    let mut v33: u32 = (v32 as u64)
        .wrapping_add(3823354104 as u64 as u64) as u32;
    let mut v34: u8 = ((v33 < 360268347 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v7 & 255 as u64 as u64;
    let mut v37: u8 = ((v36 == v35) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v38: u32 = v17 as u32;
    let mut v39: u8 = ((v33 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = if v37 as i32 != 0 { v40 } else { v7 };
    let mut v42: u64 = v41 & 4294967295 as u64 as u64;
    let mut v43: u64 = v41 & 255 as u64 as u64;
    let mut v44: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v45: u64 = temari_payload_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(392 as u64 as u64);
    let mut v47: u64 = v46.wrapping_add(v43);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v49.wrapping_add(v29);
    let mut v51: u64 = temari_payload_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = p1
        .wrapping_add(4098320 as u64 as u64);
    let mut v55: u64 = v53.wrapping_add(v54);
    let mut v56: u8 = ((v55 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v57: u64 = (18446744073705453295 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v58: u64 = v57 ^ v53;
    let mut v59: u64 = v55 ^ v53;
    let mut v60: u64 = v59 & v58;
    let mut v61: u8 = ((v55 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = v55 as u8;
    let mut v63: u8 = (v62 as u64 >> 4 as u64) as u8;
    let mut v64: u8 = (v63 as u64 ^ v62 as u64) as u8;
    let mut v65: u8 = (v64 as u64 >> 2 as u64) as u8;
    let mut v66: u8 = (v65 as u64 ^ v64 as u64) as u8;
    let mut v67: u8 = (v66 as u64 >> 1 as u64) as u8;
    let mut v68: u8 = (v67 as u64 ^ v66 as u64) as u8;
    *p0 = v31;
    *v0 = v1;
    *v2 = v55;
    *v3 = v54;
    *v4 = v31;
    *v6 = v42;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v29;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v85: u8 = ((v68 as u64) << 2 as u64)
        as u8;
    let mut v86: u8 = (v85 as u64 & 4 as u64 as u64)
        as u8;
    let mut v87: u8 = v56;
    let mut v88: u8 = (v86 as u64 | v87 as u64) as u8;
    let mut v89: u8 = (v88 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v90: u64 = v89 as u64;
    let mut v91: u64 = (if v61 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v92: u64 = v55 >> 56 as u64;
    let mut v93: u64 = v92 & 128 as u64 as u64;
    let mut v94: u64 = v60 >> 52 as u64;
    let mut v95: u64 = v94 & 2048 as u64 as u64;
    let mut v96: u64 = v93 | v91;
    let mut v97: u64 = v96 | v95;
    let mut v98: u64 = v97 | v90;
    *v27 = v98;
    *v28 = 2245 as u64 as u64;
    let mut v101: u64 = v55.wrapping_sub(p1);
    return v101;
}
pub(crate) unsafe fn temari_payload_block_3f23cb(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v0);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v32, v7);
    let mut v34: u64 = v7
        .wrapping_add(11939723782802755429 as u64 as u64);
    let mut v35: u64 = v34.wrapping_add(v23);
    let mut v36: u64 = v0
        .wrapping_add(15077922757170874862 as u64 as u64);
    let mut v37: u64 = v36.wrapping_add(v21);
    let mut v38: u8 = ((v37 > v35) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u32 = v38 as u32;
    let mut v40: u64 = (if v38 as i32 != 0 {
        9306 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v41: u64 = (if v38 as i32 != 0 {
        0 as u64
    } else {
        4294967292 as u64
    }) as u64;
    let mut v42: u64 = (if v38 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v43: u32 = v15 as u32;
    let mut v44: u32 = (v39 as u64).wrapping_add(v43 as u64) as u32;
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v41.wrapping_add(v15);
    let mut v47: u64 = v46.wrapping_add(v40);
    let mut v48: u64 = v47 & 4294967295 as u64 as u64;
    let mut v49: u64 = v44 as i32 as u64;
    let mut v50: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v51: u64 = v49 << 2 as u64;
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u64 = temari_payload_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v53 << 32 as u64;
    let mut v55: u64 = (v54 as i64 >> 32 as u64)
        as u64;
    let mut v56: u64 = p1
        .wrapping_add(4137931 as u64 as u64);
    let mut v57: u64 = v55.wrapping_add(v56);
    let mut v58: u8 = ((v57 < v55) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v59: u64 = (18446744073705413684 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v60: u64 = v59 ^ v55;
    let mut v61: u64 = v57 ^ v55;
    let mut v62: u64 = v61 & v60;
    let mut v63: u8 = ((v57 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v64: u8 = v57 as u8;
    let mut v65: u8 = (v64 as u64 >> 4 as u64) as u8;
    let mut v66: u8 = (v65 as u64 ^ v64 as u64) as u8;
    let mut v67: u8 = (v66 as u64 >> 2 as u64) as u8;
    let mut v68: u8 = (v67 as u64 ^ v66 as u64) as u8;
    let mut v69: u8 = (v68 as u64 >> 1 as u64) as u8;
    let mut v70: u8 = (v69 as u64 ^ v68 as u64) as u8;
    *p0 = v56;
    *v1 = v45;
    *v2 = v57;
    *v3 = v35;
    *v4 = v5;
    *v6 = v42;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v48;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v87: u8 = ((v70 as u64) << 2 as u64)
        as u8;
    let mut v88: u8 = (v87 as u64 & 4 as u64 as u64)
        as u8;
    let mut v89: u8 = v58;
    let mut v90: u8 = (v88 as u64 | v89 as u64) as u8;
    let mut v91: u8 = (v90 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = (if v63 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v94: u64 = v57 >> 56 as u64;
    let mut v95: u64 = v94 & 128 as u64 as u64;
    let mut v96: u64 = v62 >> 52 as u64;
    let mut v97: u64 = v96 & 2048 as u64 as u64;
    let mut v98: u64 = v95 | v93;
    let mut v99: u64 = v98 | v97;
    let mut v100: u64 = v99 | v92;
    *v28 = v100;
    *v29 = 2245 as u64 as u64;
    let mut v103: u64 = v57.wrapping_sub(p1);
    return v103;
}
pub(crate) unsafe fn temari_payload_block_3f2433(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: u32 = v17 as u32;
    let mut v29: u32 = (v28 as u64
        ^ 2242881406 as u64 as u64) as u32;
    let mut v30: u32 = ((v28 as u64) << 1 as u64)
        as u32;
    let mut v31: u32 = (v30 as u64
        & 3217018830 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64
        ^ 3030417666 as u64 as u64) as u32;
    let mut v33: u32 = (v32 as u64).wrapping_add(v29 as u64) as u32;
    let mut v34: u32 = (v33 as u64)
        .wrapping_add(3434919413 as u64 as u64) as u32;
    let mut v35: u64 = v34 as u64;
    let mut v36: u8 = ((v33 == 1608509415 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = *v15;
    let mut v38: u64 = v37
        & 18446744073709551360 as u64 as u64;
    let mut v39: u8 = ((v36 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v38 | v40;
    let mut v42: u64 = v36 as u64;
    let mut v43: u64 = v14.wrapping_add(v42);
    let mut v44: u64 = v43 << 32 as u64;
    let mut v45: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v46: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = temari_payload_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(4138035 as u64 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073705413580 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v50;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    *p0 = v51;
    *v0 = v1;
    *v2 = 0 as u64 as u64;
    *v3 = v42;
    *v4 = v5;
    *v6 = v52;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v41;
    *v16 = v35;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v82: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v83: u8 = (v82 as u64 & 4 as u64 as u64)
        as u8;
    let mut v84: u8 = v53;
    let mut v85: u8 = (v83 as u64 | v84 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v52 >> 56 as u64;
    let mut v90: u64 = v89 & 128 as u64 as u64;
    let mut v91: u64 = v57 >> 52 as u64;
    let mut v92: u64 = v91 & 2048 as u64 as u64;
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v26 = v95;
    *v27 = 2245 as u64 as u64;
    let mut v98: u64 = v52.wrapping_sub(p1);
    return v98;
}
pub(crate) unsafe fn temari_payload_block_3f2488(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v10
        .wrapping_add(18446744073709551168 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v7);
    let mut v30: u64 = v3 & 4294967040 as u64 as u64;
    let mut v31: u64 = v17 & 255 as u64 as u64;
    let mut v32: u64 = v31 | v30;
    let mut v33: u32 = v5 as u32;
    let mut v34: u32 = (v33 as u64)
        .wrapping_mul(4294957738 as u64 as u64) as u32;
    let mut v35: u32 = v32 as u32;
    let mut v36: u32 = (v34 as u64).wrapping_sub(v35 as u64) as u32;
    let mut v37: u32 = v15 as u32;
    let mut v38: u32 = (v36 as u64).wrapping_add(v37 as u64) as u32;
    let mut v39: u64 = v21
        .wrapping_add(9523630337765728142 as u64 as u64);
    let mut v40: u64 = v23
        .wrapping_add(6385431363397608709 as u64 as u64);
    let mut v41: u64 = v38 as i32 as u64;
    let mut v42: u32 = (v38 as u64)
        .wrapping_add(3 as u64 as u64) as u32;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v45: u64 = v41 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = temari_payload_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 32 as u64)
        as u64;
    let mut v50: u64 = p1
        .wrapping_add(4138120 as u64 as u64);
    let mut v51: u64 = v49.wrapping_add(v50);
    let mut v52: u8 = ((v51 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u64 = (18446744073705413495 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v54: u64 = v53 ^ v49;
    let mut v55: u64 = v51 ^ v49;
    let mut v56: u64 = v55 & v54;
    let mut v57: u8 = ((v51 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u8 = v51 as u8;
    let mut v59: u8 = (v58 as u64 >> 4 as u64) as u8;
    let mut v60: u8 = (v59 as u64 ^ v58 as u64) as u8;
    let mut v61: u8 = (v60 as u64 >> 2 as u64) as u8;
    let mut v62: u8 = (v61 as u64 ^ v60 as u64) as u8;
    let mut v63: u8 = (v62 as u64 >> 1 as u64) as u8;
    let mut v64: u8 = (v63 as u64 ^ v62 as u64) as u8;
    let mut v65: u64 = v10
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v66: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v10
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v68: u64 = temari_payload_read_sized::<8>(ctx, v67);
    let mut v69: u64 = p1
        .wrapping_add(4138256 as u64 as u64);
    let mut v70: u64 = v51.wrapping_sub(p1);
    *p0 = v50;
    *v0 = v1;
    *v2 = v51;
    *v4 = 1392476682 as u64 as u64;
    *v6 = v7;
    *v8 = v43;
    *v9 = v10;
    *v11 = v12;
    *v13 = v69;
    *v14 = 4294967296 as u64 as u64;
    *v16 = v66;
    *v18 = v19;
    *v20 = v39;
    *v22 = v40;
    *v24 = 5554292418012670038 as u64 as u64;
    *v25 = v68;
    let mut v87: u8 = ((v64 as u64) << 2 as u64)
        as u8;
    let mut v88: u8 = (v87 as u64 & 4 as u64 as u64)
        as u8;
    let mut v89: u8 = v52;
    let mut v90: u8 = (v88 as u64 | v89 as u64) as u8;
    let mut v91: u8 = (v90 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v94: u64 = v51 >> 56 as u64;
    let mut v95: u64 = v94 & 128 as u64 as u64;
    let mut v96: u64 = v56 >> 52 as u64;
    let mut v97: u64 = v96 & 2048 as u64 as u64;
    let mut v98: u64 = v95 | v93;
    let mut v99: u64 = v98 | v97;
    let mut v100: u64 = v99 | v92;
    *v26 = v100;
    *v27 = 2245 as u64 as u64;
    return v70;
}
pub(crate) unsafe fn temari_payload_block_3f2510(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v30: u32 = v19 as u32;
    let mut v31: u8 = ((v30 < 748461532 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u32 = v4 as u32;
    let mut v33: u8 = ((v32 < 1392476682 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = v4 & 4294967295 as u64 as u64;
    let mut v35: u64 = if v33 as i32 != 0 {
        v15
    } else {
        0 as u64
    };
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = v36.wrapping_add(v25);
    let mut v38: u64 = v21.wrapping_add(v17);
    let mut v39: u64 = v38.wrapping_add(v37);
    let mut v40: u64 = temari_payload_read_sized::<1>(ctx, v39);
    let mut v41: u64 = v37.wrapping_add(v23);
    let mut v42: u64 = v41.wrapping_add(v27);
    let mut v43: u64 = v40 & 255 as u64 as u64;
    temari_payload_write_sized::<1>(ctx, v42, v43);
    let mut v45: u64 = v4.wrapping_add(1 as u64 as u64);
    let mut v46: u64 = v45 & 4294967295 as u64 as u64;
    let mut v47: u32 = (v32 as u64)
        .wrapping_add(3650952147 as u64 as u64) as u32;
    let mut v48: u8 = ((v47 < 748461532 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u64 = v1
        & 18446744073709551360 as u64 as u64;
    let mut v50: u8 = ((v48 as u64 ^ v31 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v49 | v51;
    let mut v53: u32 = v7 as u32;
    let mut v54: u8 = ((v47 < v30) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v55: u8 = ((if v50 as i32 != 0 {
        v31 as i32
    } else {
        v54 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v56: u32 = v55 as u32;
    let mut v57: u64 = (if v55 as i32 != 0 {
        0 as u64
    } else {
        4294957736 as u64
    }) as u64;
    let mut v58: u64 = v57.wrapping_add(v7);
    let mut v59: u64 = v58 & 4294967295 as u64 as u64;
    let mut v60: u32 = (v56 as u64).wrapping_add(v53 as u64) as u32;
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = v60 as i32 as u64;
    let mut v63: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v64: u64 = v62 << 2 as u64;
    let mut v65: u64 = v63.wrapping_add(v64);
    let mut v66: u64 = temari_payload_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 32 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v13);
    let mut v70: u8 = ((v69 < v68) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v71: u64 = v13 ^ v68;
    let mut v72: u64 = v71
        ^ 18446744073709551615 as u64 as u64;
    let mut v73: u64 = v69 ^ v68;
    let mut v74: u64 = v73 & v72;
    let mut v75: u8 = ((v69 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v76: u8 = v69 as u8;
    let mut v77: u8 = (v76 as u64 >> 4 as u64) as u8;
    let mut v78: u8 = (v77 as u64 ^ v76 as u64) as u8;
    let mut v79: u8 = (v78 as u64 >> 2 as u64) as u8;
    let mut v80: u8 = (v79 as u64 ^ v78 as u64) as u8;
    let mut v81: u8 = (v80 as u64 >> 1 as u64) as u8;
    let mut v82: u8 = (v81 as u64 ^ v80 as u64) as u8;
    *p0 = v46;
    *v0 = v52;
    *v2 = v69;
    *v3 = v46;
    *v5 = v61;
    *v6 = v59;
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
    let mut v99: u8 = ((v82 as u64) << 2 as u64)
        as u8;
    let mut v100: u8 = (v99 as u64 & 4 as u64 as u64)
        as u8;
    let mut v101: u8 = v70;
    let mut v102: u8 = (v100 as u64 | v101 as u64) as u8;
    let mut v103: u8 = (v102 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v104: u64 = v103 as u64;
    let mut v105: u64 = (if v75 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v106: u64 = v69 >> 56 as u64;
    let mut v107: u64 = v106 & 128 as u64 as u64;
    let mut v108: u64 = v74 >> 52 as u64;
    let mut v109: u64 = v108 & 2048 as u64 as u64;
    let mut v110: u64 = v107 | v105;
    let mut v111: u64 = v110 | v109;
    let mut v112: u64 = v111 | v104;
    *v28 = v112;
    *v29 = 2245 as u64 as u64;
    let mut v115: u64 = v69.wrapping_sub(p1);
    return v115;
}
pub(crate) unsafe fn temari_payload_block_3f2591(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v30: u32 = v7 as u32;
    let mut v31: u32 = (v30 as u64)
        .wrapping_add(9556 as u64 as u64) as u32;
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v31 as i32 as u64;
    let mut v34: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v35: u64 = v33 << 2 as u64;
    let mut v36: u64 = v34.wrapping_add(v35);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(4138385 as u64 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073705413230 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v44: u64 = v43 ^ v39;
    let mut v45: u64 = v41 ^ v39;
    let mut v46: u64 = v45 & v44;
    let mut v47: u8 = ((v41 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = v41 as u8;
    let mut v49: u8 = (v48 as u64 >> 4 as u64) as u8;
    let mut v50: u8 = (v49 as u64 ^ v48 as u64) as u8;
    let mut v51: u8 = (v50 as u64 >> 2 as u64) as u8;
    let mut v52: u8 = (v51 as u64 ^ v50 as u64) as u8;
    let mut v53: u8 = (v52 as u64 >> 1 as u64) as u8;
    let mut v54: u8 = (v53 as u64 ^ v52 as u64) as u8;
    let mut v55: u64 = v9
        .wrapping_add(18446744073709551168 as u64 as u64);
    let mut v56: u64 = temari_payload_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v41.wrapping_sub(p1);
    *p0 = v41;
    *v0 = v1;
    *v2 = v40;
    *v3 = v4;
    *v5 = v56;
    *v6 = v32;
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
    let mut v74: u8 = ((v54 as u64) << 2 as u64)
        as u8;
    let mut v75: u8 = (v74 as u64 & 4 as u64 as u64)
        as u8;
    let mut v76: u8 = v42;
    let mut v77: u8 = (v75 as u64 | v76 as u64) as u8;
    let mut v78: u8 = (v77 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v79: u64 = v78 as u64;
    let mut v80: u64 = (if v47 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v81: u64 = v41 >> 56 as u64;
    let mut v82: u64 = v81 & 128 as u64 as u64;
    let mut v83: u64 = v46 >> 52 as u64;
    let mut v84: u64 = v83 & 2048 as u64 as u64;
    let mut v85: u64 = v82 | v80;
    let mut v86: u64 = v85 | v84;
    let mut v87: u64 = v86 | v79;
    *v28 = v87;
    *v29 = 2245 as u64 as u64;
    return v57;
}
pub(crate) unsafe fn temari_payload_block_3f2800(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: u64 = p1
        .wrapping_add(4139099 as u64 as u64);
    let mut v31: u64 = v11
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v11
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v11
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v11
        .wrapping_add(18446744073709551432 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v11
        .wrapping_add(18446744073709548176 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v30;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v36;
    *v21 = v34;
    *v22 = v32;
    *v23 = v24;
    *v25 = v38;
    let mut v58: u64 = v27 & 2245 as u64 as u64;
    let mut v59: u64 = v29 & 2245 as u64 as u64;
    *v26 = v58;
    *v28 = v59;
    return v41;
}
pub(crate) unsafe fn temari_payload_block_3f2f73(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v26: u64 = v23
        .wrapping_add(281 as u64 as u64);
    let mut v27: u64 = v26 & 4294967295 as u64 as u64;
    let mut v28: u64 = v9
        .wrapping_add(18446744073709548280 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v29
        .wrapping_add(2617425113 as u64 as u64);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u64 = v9
        .wrapping_add(18446744073709548640 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v31.wrapping_add(v33);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709531024 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v37, v34);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709550904 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(14105784161875913291 as u64 as u64);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709426096 as u64 as u64);
    let mut v43: u64 = v42.wrapping_add(v41);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709531016 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v40.wrapping_add(16 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v39, v46);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709543944 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v48, 0 as u64);
    let mut v50: u64 = p1
        .wrapping_add(3937905 as u64 as u64);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709547920 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v23 << 32 as u64;
    let mut v54: u64 = v53
        .wrapping_add(1219770712064 as u64 as u64);
    let mut v55: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v56: u64 = (v54 as i64 >> 30 as u64)
        as u64;
    let mut v57: u64 = v56.wrapping_add(v55);
    let mut v58: u64 = temari_payload_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 << 32 as u64;
    let mut v60: u64 = (v59 as i64 >> 32 as u64)
        as u64;
    let mut v61: u64 = p1
        .wrapping_add(4140915 as u64 as u64);
    let mut v62: u64 = v60.wrapping_add(v61);
    let mut v63: u8 = ((v62 < v61) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v64: u64 = (18446744073705410700 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v65: u64 = v64 ^ v60;
    let mut v66: u64 = v62 ^ v61;
    let mut v67: u64 = v66 & v65;
    let mut v68: u8 = ((v62 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v69: u8 = v62 as u8;
    let mut v70: u8 = (v69 as u64 >> 4 as u64) as u8;
    let mut v71: u8 = (v70 as u64 ^ v69 as u64) as u8;
    let mut v72: u8 = (v71 as u64 >> 2 as u64) as u8;
    let mut v73: u8 = (v72 as u64 ^ v71 as u64) as u8;
    let mut v74: u8 = (v73 as u64 >> 1 as u64) as u8;
    let mut v75: u8 = (v74 as u64 ^ v73 as u64) as u8;
    let mut v76: u64 = v62.wrapping_sub(p1);
    *p0 = v60;
    *v0 = v1;
    *v2 = v62;
    *v3 = v41;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = 1684117047260388734 as u64 as u64;
    *v17 = v55;
    *v18 = 3340644744831798657 as u64 as u64;
    *v19 = v20;
    *v21 = v43;
    *v22 = v27;
    let mut v93: u8 = ((v75 as u64) << 2 as u64)
        as u8;
    let mut v94: u8 = (v93 as u64 & 4 as u64 as u64)
        as u8;
    let mut v95: u8 = v63;
    let mut v96: u8 = (v94 as u64 | v95 as u64) as u8;
    let mut v97: u8 = (v96 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = (if v68 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v100: u64 = v62 >> 56 as u64;
    let mut v101: u64 = v100 & 128 as u64 as u64;
    let mut v102: u64 = v67 >> 52 as u64;
    let mut v103: u64 = v102 & 2048 as u64 as u64;
    let mut v104: u64 = v101 | v99;
    let mut v105: u64 = v104 | v103;
    let mut v106: u64 = v105 | v98;
    *v24 = v106;
    *v25 = 2245 as u64 as u64;
    return v76;
}
pub(crate) unsafe fn temari_payload_block_3f54b8(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u64 = v23.wrapping_add(15 as u64 as u64);
    let mut v27: u64 = v26 & 4294967295 as u64 as u64;
    let mut v28: u64 = v7
        .wrapping_add(18446744073709537776 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v29 & 4294967295 as u64 as u64;
    let mut v31: u8 = ((v30 < 1965420953 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u64 = if v31 as i32 != 0 {
        v21
    } else {
        0 as u64
    };
    let mut v33: u64 = v32.wrapping_add(v30);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709537784 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 & 4294967295 as u64 as u64;
    let mut v37: u64 = v36
        ^ 9216503866820178012 as u64 as u64;
    let mut v38: u64 = v36 << 1 as u64;
    let mut v39: u64 = v38 ^ 1728282316 as u64 as u64;
    let mut v40: u64 = v4
        .wrapping_add(1878544486 as u64 as u64);
    let mut v41: u64 = v39 & v40;
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = v7
        .wrapping_add(18446744073709542416 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v7
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v7
        .wrapping_add(18446744073709543744 as u64 as u64);
    let mut v48: u64 = temari_payload_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v33
        .wrapping_add(6507020288941375234 as u64 as u64);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v33
        .wrapping_add(3368821314573255801 as u64 as u64);
    let mut v53: u64 = v7
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v42 << 1 as u64;
    let mut v56: u64 = v55
        .wrapping_add(13736338374648204 as u64 as u64);
    let mut v57: u64 = v56
        & 610669718879109426 as u64 as u64;
    let mut v58: u64 = v42.wrapping_sub(v57);
    let mut v59: u64 = v58
        .wrapping_add(9535575065481654623 as u64 as u64);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = v7
        .wrapping_add(18446744073709545112 as u64 as u64);
    let mut v63: u64 = temari_payload_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v7
        .wrapping_add(18446744073709537632 as u64 as u64);
    let mut v65: u64 = temari_payload_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v65 & 4294967295 as u64 as u64;
    let mut v67: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v7
        .wrapping_add(18446744073709537640 as u64 as u64);
    let mut v70: u64 = temari_payload_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 & 4294967295 as u64 as u64;
    let mut v72: u8 = ((v71 < 1474897289 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v73: u32 = v63 as u32;
    let mut v74: u32 = v65 as u32;
    let mut v75: u32 = (v73 as u64)
        .wrapping_add(3026314507 as u64 as u64) as u32;
    let mut v76: u32 = (v75 as u64).wrapping_add(v74 as u64) as u32;
    let mut v77: u8 = ((v76 < 614548488 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v78: u64 = if v77 as i32 != 0 {
        v21
    } else {
        0 as u64
    };
    let mut v79: u64 = v76 as u64;
    let mut v80: u64 = v78.wrapping_add(v79);
    let mut v81: u64 = if v72 as i32 != 0 {
        v21
    } else {
        0 as u64
    };
    let mut v82: u64 = v81.wrapping_add(v71);
    let mut v83: u64 = v80
        .wrapping_add(6507020290292247699 as u64 as u64);
    let mut v84: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v84, v83);
    let mut v86: u64 = v80
        .wrapping_add(3368821315924128266 as u64 as u64);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v87, v86);
    let mut v89: u64 = v82 << 1 as u64;
    let mut v90: u64 = v89
        .wrapping_add(1152921501657052398 as u64 as u64);
    let mut v91: u64 = v90
        & 610669718879109426 as u64 as u64;
    let mut v92: u64 = v82
        .wrapping_add(305334857964657424 as u64 as u64);
    let mut v93: u64 = v92.wrapping_sub(v91);
    let mut v94: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v94, v93);
    let mut v96: u64 = v23 << 32 as u64;
    let mut v97: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v98: u64 = (v96 as i64 >> 30 as u64)
        as u64;
    let mut v99: u64 = v97.wrapping_add(v98);
    let mut v100: u64 = temari_payload_read_sized::<4>(ctx, v99);
    let mut v101: u64 = v100 << 32 as u64;
    let mut v102: u64 = (v101 as i64 >> 32 as u64)
        as u64;
    let mut v103: u64 = p1
        .wrapping_add(4150456 as u64 as u64);
    let mut v104: u64 = v102.wrapping_add(v103);
    let mut v105: u8 = ((v104 < v103) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v106: u64 = (18446744073705401159 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v107: u64 = v106 ^ v102;
    let mut v108: u64 = v104 ^ v103;
    let mut v109: u64 = v108 & v107;
    let mut v110: u8 = ((v104 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v111: u8 = v104 as u8;
    let mut v112: u8 = (v111 as u64 >> 4 as u64)
        as u8;
    let mut v113: u8 = (v112 as u64 ^ v111 as u64) as u8;
    let mut v114: u8 = (v113 as u64 >> 2 as u64)
        as u8;
    let mut v115: u8 = (v114 as u64 ^ v113 as u64) as u8;
    let mut v116: u8 = (v115 as u64 >> 1 as u64)
        as u8;
    let mut v117: u8 = (v116 as u64 ^ v115 as u64) as u8;
    let mut v118: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v119: u64 = temari_payload_read_sized::<8>(ctx, v118);
    let mut v120: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v121: u64 = temari_payload_read_sized::<8>(ctx, v120);
    *p0 = v119;
    *v0 = v58;
    *v1 = v102;
    *v2 = v104;
    *v3 = v48;
    *v5 = v121;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v27;
    *v13 = v82;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v138: u8 = ((v117 as u64) << 2 as u64)
        as u8;
    let mut v139: u8 = (v138 as u64
        & 4 as u64 as u64) as u8;
    let mut v140: u8 = v105;
    let mut v141: u8 = (v139 as u64 | v140 as u64) as u8;
    let mut v142: u8 = (v141 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = (if v110 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v145: u64 = v104 >> 56 as u64;
    let mut v146: u64 = v145 & 128 as u64 as u64;
    let mut v147: u64 = v109 >> 52 as u64;
    let mut v148: u64 = v147 & 2048 as u64 as u64;
    let mut v149: u64 = v146 | v144;
    let mut v150: u64 = v149 | v148;
    let mut v151: u64 = v150 | v143;
    *v24 = v151;
    *v25 = 2245 as u64 as u64;
    let mut v154: u64 = v104.wrapping_sub(p1);
    return v154;
}
pub(crate) unsafe fn temari_payload_block_3fcdb6(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v31: u64 = v10
        .wrapping_add(18446744073709548168 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v31, v26);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709531048 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38.wrapping_add(v14);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709535104 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709545624 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v42, v26);
    let mut v44: u8 = ((v39 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = ((v26 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = ((v45 as u64 | v44 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u32 = v46 as u32;
    let mut v48: u64 = (if v46 as i32 != 0 {
        35 as u64
    } else {
        4294967291 as u64
    }) as u64;
    let mut v49: u32 = v6 as u32;
    let mut v50: u64 = v48.wrapping_add(v6);
    let mut v51: u64 = v50 & 4294967295 as u64 as u64;
    let mut v52: u32 = (v47 as u64).wrapping_add(v49 as u64) as u32;
    let mut v53: u64 = v52 as u64;
    let mut v54: u64 = v52 as i32 as u64;
    let mut v55: u64 = v54 << 2 as u64;
    let mut v56: u64 = v55.wrapping_add(v28);
    let mut v57: u64 = temari_payload_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = p1
        .wrapping_add(4181430 as u64 as u64);
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u8 = ((v61 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = (18446744073705370185 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v64: u64 = v63 ^ v59;
    let mut v65: u64 = v61 ^ v60;
    let mut v66: u64 = v65 & v64;
    let mut v67: u8 = ((v61 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v68: u8 = v61 as u8;
    let mut v69: u8 = (v68 as u64 >> 4 as u64) as u8;
    let mut v70: u8 = (v69 as u64 ^ v68 as u64) as u8;
    let mut v71: u8 = (v70 as u64 >> 2 as u64) as u8;
    let mut v72: u8 = (v71 as u64 ^ v70 as u64) as u8;
    let mut v73: u8 = (v72 as u64 >> 1 as u64) as u8;
    let mut v74: u8 = (v73 as u64 ^ v72 as u64) as u8;
    *p0 = 4294924396 as u64 as u64;
    *v0 = v1;
    *v2 = v61;
    *v3 = v4;
    *v5 = v53;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v51;
    *v27 = v28;
    let mut v91: u8 = ((v74 as u64) << 2 as u64)
        as u8;
    let mut v92: u8 = (v91 as u64 & 4 as u64 as u64)
        as u8;
    let mut v93: u8 = v62;
    let mut v94: u8 = (v92 as u64 | v93 as u64) as u8;
    let mut v95: u8 = (v94 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = (if v67 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v98: u64 = v61 >> 56 as u64;
    let mut v99: u64 = v98 & 128 as u64 as u64;
    let mut v100: u64 = v66 >> 52 as u64;
    let mut v101: u64 = v100 & 2048 as u64 as u64;
    let mut v102: u64 = v99 | v97;
    let mut v103: u64 = v102 | v101;
    let mut v104: u64 = v103 | v96;
    *v29 = v104;
    *v30 = 2245 as u64 as u64;
    let mut v107: u64 = v61.wrapping_sub(p1);
    return v107;
}
pub(crate) unsafe fn temari_payload_block_3fce20(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u64 = v7
        .wrapping_add(18446744073709549480 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = p2;
    *v30 = v27;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v29 = 1028 as u64 as u64;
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
    memset(
        v28 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 4181550 as u64;
}
pub(crate) unsafe fn temari_payload_block_3fce2e(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = v11
        .wrapping_add(18446744073709550984 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v0);
    let mut v32: u64 = v23
        & 18446744073709551360 as u64 as u64;
    let mut v33: u8 = ((v0 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v32 | v34;
    *p0 = p3;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = 1032 as u64 as u64;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v35;
    *v24 = v25;
    *v26 = v27;
    *v28 = v0;
    memset(
        v29 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 4181574 as u64;
}
pub(crate) unsafe fn temari_payload_block_3fce46(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: u64 = v8
        .wrapping_add(18446744073709549536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v25, v0);
    let mut v27: u8 = ((v0 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = v27 as u64;
    let mut v34: u64 = v20 | v33;
    let mut v35: u64 = v34 & 255 as u64 as u64;
    let mut v36: u64 = v35.wrapping_mul(43 as u64 as u64);
    let mut v37: u64 = v34 << 4 as u64;
    let mut v38: u64 = v37 & 4080 as u64 as u64;
    let mut v39: u64 = v38 ^ 16 as u64 as u64;
    let mut v40: u64 = v36.wrapping_add(v22);
    let mut v41: u64 = v40.wrapping_add(v39);
    let mut v42: u64 = v41 & 4294967295 as u64 as u64;
    let mut v43: u64 = v35.wrapping_add(v22);
    let mut v44: u64 = v43 << 32 as u64;
    let mut v45: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v46: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = temari_payload_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(4181536 as u64 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v51) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073705370079 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v51;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    *p0 = v50;
    *v1 = v2;
    *v32 = v52;
    *v3 = v4;
    *v5 = v6;
    *v31 = v24;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v42;
    *v30 = v0;
    *v21 = v22;
    *v23 = v24;
    let mut v82: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v83: u8 = (v82 as u64 & 4 as u64 as u64)
        as u8;
    let mut v84: u8 = v53;
    let mut v85: u8 = (v83 as u64 | v84 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v52 >> 56 as u64;
    let mut v90: u64 = v89 & 128 as u64 as u64;
    let mut v91: u64 = v57 >> 52 as u64;
    let mut v92: u64 = v91 & 2048 as u64 as u64;
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v29 = v95;
    *v28 = 2245 as u64 as u64;
    let mut v98: u64 = v52.wrapping_sub(p1);
    return v98;
}

