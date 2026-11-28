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

pub(crate) unsafe fn temari_payload_block_422bcf(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u64 = v22
        .wrapping_add(4294967293 as u64 as u64);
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
    *v21 = v22;
    *v23 = v24;
    *v25 = v30;
    *v26 = v27;
    memset(
        v28 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 4336605 as u64;
}
pub(crate) unsafe fn temari_payload_block_422bdd(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709549536 as u64 as u64);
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
    return 4336614 as u64;
}
pub(crate) unsafe fn temari_payload_block_422be6(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v26;
    let mut v30: u8 = ((v29 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u8 = ((v23 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u8 = ((if v30 as i32 != 0 {
        1 as u64
    } else {
        v31 as u64
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v33: u64 = (if v32 as i32 != 0 {
        4294924411 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v34: u64 = v21 << 32 as u64;
    let mut v35: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v36: u64 = (v34 as i64 >> 30 as u64)
        as u64;
    let mut v37: u64 = v36.wrapping_add(v35);
    let mut v38: u64 = temari_payload_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = p1
        .wrapping_add(4336591 as u64 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v41) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073705215024 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v45: u64 = v44 ^ v40;
    let mut v46: u64 = v42 ^ v41;
    let mut v47: u64 = v46 & v45;
    let mut v48: u8 = ((v42 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = v42 as u8;
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = (v52 as u64 ^ v51 as u64) as u8;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = (v54 as u64 ^ v53 as u64) as u8;
    *p0 = v33;
    *v0 = v1;
    *v2 = v40;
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
    *v22 = v23;
    *v24 = v25;
    *v26 = v35;
    let mut v72: u8 = ((v55 as u64) << 2 as u64)
        as u8;
    let mut v73: u8 = (v72 as u64 & 4 as u64 as u64)
        as u8;
    let mut v74: u8 = v43;
    let mut v75: u8 = (v73 as u64 | v74 as u64) as u8;
    let mut v76: u8 = (v75 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v42 >> 56 as u64;
    let mut v80: u64 = v79 & 128 as u64 as u64;
    let mut v81: u64 = v47 >> 52 as u64;
    let mut v82: u64 = v81 & 2048 as u64 as u64;
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v27 = v85;
    *v28 = 2245 as u64 as u64;
    let mut v88: u64 = v42.wrapping_sub(p1);
    return v88;
}
pub(crate) unsafe fn temari_payload_block_422c14(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u64 = v0 ^ 2146424282 as u64 as u64;
    let mut v30: u64 = v0 << 1 as u64;
    let mut v31: u64 = v30 & 4292780212 as u64 as u64;
    let mut v32: u64 = v31.wrapping_add(v29);
    let mut v33: u64 = v32
        .wrapping_add(4210536448 as u64 as u64);
    let mut v34: u64 = v33 & 4294967295 as u64 as u64;
    let mut v35: u64 = v10
        .wrapping_add(18446744073709549808 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(18446744073709551600 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v35, v37);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v39, v34);
    let mut v41: u64 = v32 & 4294967295 as u64 as u64;
    let mut v42: u8 = ((v41 == 2146424282 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v43: u64 = (if v42 as i32 != 0 {
        244853270 as u64
    } else {
        244853250 as u64
    }) as u64;
    let mut v44: u64 = v10
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v44, v43);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709550904 as u64 as u64);
    let mut v47: u64 = temari_payload_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v46, v48);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709549504 as u64 as u64);
    let mut v51: u64 = temari_payload_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(8032528847229667616 as u64 as u64);
    let mut v53: u64 = temari_payload_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v10
        .wrapping_add(18446744073709535576 as u64 as u64);
    let mut v55: u64 = temari_payload_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v53
        .wrapping_add(10967788065450451802 as u64 as u64);
    let mut v57: u8 = ((v55 <= v56) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v58: u8 = ((v57 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v59: u32 = v57 as u32;
    let mut v60: u32 = v58 as u32;
    let mut v61: u32 = (v59 as u64).wrapping_add(v60 as u64) as u32;
    let mut v62: u32 = (v61 as u64)
        .wrapping_mul(4294957010 as u64 as u64) as u32;
    let mut v63: u32 = v24 as u32;
    let mut v64: u32 = (v62 as u64).wrapping_add(v63 as u64) as u32;
    let mut v65: u64 = v64 as u64;
    let mut v66: u64 = v10
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v66, v65);
    let mut v68: u32 = (v60 as u64).wrapping_add(v63 as u64) as u32;
    let mut v69: u64 = v68 as i32 as u64;
    let mut v70: u64 = v69 << 2 as u64;
    let mut v71: u64 = v70.wrapping_add(v26);
    let mut v72: u64 = temari_payload_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 << 32 as u64;
    let mut v74: u64 = (v73 as i64 >> 32 as u64)
        as u64;
    let mut v75: u64 = p1
        .wrapping_add(4336660 as u64 as u64);
    let mut v76: u64 = v74.wrapping_add(v75);
    let mut v77: u8 = ((v76 < v75) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v78: u64 = (18446744073705214955 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v79: u64 = v78 ^ v74;
    let mut v80: u64 = v76 ^ v75;
    let mut v81: u64 = v80 & v79;
    let mut v82: u8 = ((v76 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v83: u8 = v76 as u8;
    let mut v84: u8 = (v83 as u64 >> 4 as u64) as u8;
    let mut v85: u8 = (v84 as u64 ^ v83 as u64) as u8;
    let mut v86: u8 = (v85 as u64 >> 2 as u64) as u8;
    let mut v87: u8 = (v86 as u64 ^ v85 as u64) as u8;
    let mut v88: u8 = (v87 as u64 >> 1 as u64) as u8;
    let mut v89: u8 = (v88 as u64 ^ v87 as u64) as u8;
    *p0 = v74;
    *v1 = v2;
    *v3 = v76;
    *v4 = v53;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v56;
    *v16 = v17;
    *v18 = v19;
    *v20 = v55;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v106: u8 = ((v89 as u64) << 2 as u64)
        as u8;
    let mut v107: u8 = (v106 as u64
        & 4 as u64 as u64) as u8;
    let mut v108: u8 = v77;
    let mut v109: u8 = (v107 as u64 | v108 as u64) as u8;
    let mut v110: u8 = (v109 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = (if v82 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v113: u64 = v76 >> 56 as u64;
    let mut v114: u64 = v113 & 128 as u64 as u64;
    let mut v115: u64 = v81 >> 52 as u64;
    let mut v116: u64 = v115 & 2048 as u64 as u64;
    let mut v117: u64 = v114 | v112;
    let mut v118: u64 = v117 | v116;
    let mut v119: u64 = v118 | v111;
    *v27 = v119;
    *v28 = 2245 as u64 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_payload_block_422df8(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v25: u64 = temari_payload_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25 << 32 as u64;
    let mut v27: u64 = v26
        .wrapping_add(44186623541248 as u64 as u64);
    let mut v28: u64 = (v27 as i64 >> 30 as u64)
        as u64;
    let mut v29: u64 = v28.wrapping_add(v21);
    let mut v30: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v30 << 32 as u64;
    let mut v32: u64 = (v31 as i64 >> 32 as u64)
        as u64;
    let mut v33: u64 = p1
        .wrapping_add(4337144 as u64 as u64);
    let mut v34: u64 = v33.wrapping_add(v32);
    let mut v35: u64 = v4
        .wrapping_add(10967788065450451849 as u64 as u64);
    let mut v36: u8 = ((v4
        > 7478956008259099766 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = (7478956008259099766 as u64 as u64)
        .wrapping_sub(v4);
    let mut v38: u64 = v37 & v4;
    let mut v39: u8 = ((v35 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = v35 as u8;
    let mut v41: u8 = (v40 as u64 >> 4 as u64) as u8;
    let mut v42: u8 = (v41 as u64 ^ v40 as u64) as u8;
    let mut v43: u8 = (v42 as u64 >> 2 as u64) as u8;
    let mut v44: u8 = (v43 as u64 ^ v42 as u64) as u8;
    let mut v45: u8 = (v44 as u64 >> 1 as u64) as u8;
    let mut v46: u8 = (v45 as u64 ^ v44 as u64) as u8;
    let mut v47: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v47, v35);
    let mut v49: u64 = v9
        .wrapping_add(18446744073709547752 as u64 as u64);
    let mut v50: u64 = temari_payload_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709544848 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709551344 as u64 as u64);
    let mut v54: u64 = temari_payload_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v9
        .wrapping_add(18446744073709551320 as u64 as u64);
    let mut v56: u64 = temari_payload_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v9
        .wrapping_add(18446744073709547760 as u64 as u64);
    let mut v58: u64 = temari_payload_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v9
        .wrapping_add(18446744073709544928 as u64 as u64);
    let mut v60: u64 = temari_payload_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v61, v4);
    let mut v63: u64 = v34.wrapping_sub(p1);
    *p0 = v35;
    *v0 = v1;
    *v2 = v34;
    *v3 = v4;
    *v5 = v6;
    *v7 = 47 as u64 as u64;
    *v8 = v9;
    *v10 = v11;
    *v12 = v60;
    *v13 = v50;
    *v14 = v52;
    *v15 = v54;
    *v16 = v17;
    *v18 = v56;
    *v19 = v58;
    *v20 = v21;
    let mut v80: u8 = ((v46 as u64) << 2 as u64)
        as u8;
    let mut v81: u8 = (v80 as u64 & 4 as u64 as u64)
        as u8;
    let mut v82: u8 = v36;
    let mut v83: u8 = (v81 as u64 | v82 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v35 >> 56 as u64;
    let mut v88: u64 = v87 & 128 as u64 as u64;
    let mut v89: u64 = v38 >> 52 as u64;
    let mut v90: u64 = v89 & 2048 as u64 as u64;
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v22 = v93;
    *v23 = 2245 as u64 as u64;
    return v63;
}
pub(crate) unsafe fn temari_payload_block_422e60(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v20: u64 = v15.wrapping_add(v1);
    let mut v21: u64 = temari_payload_read_sized::<4>(ctx, v17);
    let mut v22: u64 = v21 << 32 as u64;
    let mut v23: u64 = (v22 as i64 >> 32 as u64)
        as u64;
    let mut v24: u64 = temari_payload_read_sized::<8>(ctx, v13);
    let mut v25: u64 = v23
        & 18446744073090685432 as u64 as u64;
    let mut v26: u64 = v25.wrapping_add(v24);
    let mut v27: u64 = temari_payload_read_sized::<4>(ctx, v26);
    let mut v28: u64 = v27 ^ v20;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = (v29 as u64
        & 2147483647 as u64 as u64) as u32;
    let mut v31: u32 = (v30 as u64)
        .wrapping_mul(2776553895 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64 >> 16 as u64)
        as u32;
    let mut v33: u32 = (v32 as u64 ^ v31 as u64) as u32;
    let mut v34: u32 = (v33 as u64)
        .wrapping_mul(2776553895 as u64 as u64) as u32;
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35 >> 24 as u64;
    let mut v37: u64 = v3
        .wrapping_add(18446744073709547744 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v36.wrapping_add(v38);
    let mut v40: u64 = temari_payload_read_sized::<1>(ctx, v39);
    let mut v41: u64 = v3
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v42: u64 = temari_payload_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v1);
    let mut v44: u64 = v23
        & 18446744072172073052 as u64 as u64;
    let mut v45: u64 = v44.wrapping_add(v24);
    let mut v46: u64 = temari_payload_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v43 ^ v46;
    let mut v48: u64 = temari_payload_read_sized::<1>(ctx, v20);
    let mut v49: u64 = v48 ^ v40;
    let mut v50: u64 = v36.wrapping_add(v9);
    let mut v51: u64 = temari_payload_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v49 ^ v51;
    let mut v53: u64 = v36.wrapping_add(v19);
    let mut v54: u64 = temari_payload_read_sized::<1>(ctx, v53);
    let mut v55: u64 = v52 ^ v54;
    let mut v56: u32 = v47 as u32;
    let mut v57: u32 = (v56 as u64
        & 2147483647 as u64 as u64) as u32;
    let mut v58: u32 = (v57 as u64)
        .wrapping_mul(2776553895 as u64 as u64) as u32;
    let mut v59: u32 = (v58 as u64 >> 16 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64 ^ v58 as u64) as u32;
    let mut v61: u32 = (v60 as u64)
        .wrapping_mul(2776553895 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64 >> 24 as u64)
        as u32;
    let mut v63: u64 = v62 as u64;
    let mut v64: u64 = v11.wrapping_add(v63);
    let mut v65: u64 = temari_payload_read_sized::<1>(ctx, v64);
    let mut v66: u64 = v55 ^ v65;
    let mut v67: u64 = v7.wrapping_add(6 as u64 as u64);
    let mut v68: u64 = v67.wrapping_add(v63);
    let mut v69: u64 = temari_payload_read_sized::<1>(ctx, v68);
    let mut v70: u64 = v36
        .wrapping_mul(241 as u64 as u64);
    let mut v71: u64 = v3
        .wrapping_add(18446744073709544840 as u64 as u64);
    let mut v72: u64 = temari_payload_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v72.wrapping_add(3 as u64 as u64);
    let mut v74: u64 = v73.wrapping_add(v63);
    let mut v75: u64 = temari_payload_read_sized::<1>(ctx, v74);
    let mut v76: u64 = v66 ^ v69;
    let mut v77: u64 = v76 ^ v75;
    let mut v78: u64 = v77 ^ v35;
    let mut v79: u64 = v61 as u64;
    let mut v80: u64 = v70 ^ v79;
    let mut v81: u64 = v63
        .wrapping_mul(111 as u64 as u64);
    let mut v82: u64 = v80 ^ v81;
    let mut v83: u64 = v82 ^ v78;
    let mut v84: u64 = v3
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v85: u64 = temari_payload_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v1
        .wrapping_add(18446744073709551569 as u64 as u64);
    let mut v87: u64 = v86.wrapping_add(v85);
    let mut v88: u64 = v83 & 255 as u64 as u64;
    temari_payload_write_sized::<1>(ctx, v87, v88);
    let mut v90: u64 = v3
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v91: u64 = temari_payload_read_sized::<8>(ctx, v90);
    let mut v92: u8 = ((v1 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v93: u64 = v1
        .wrapping_add(18446744073709551615 as u64 as u64);
    let mut v94: u64 = v78 & 255 as u64 as u64;
    let mut v95: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v96: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v97: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v98: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v99: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v100: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v101: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v102: u64 = (if v92 as i32 != 0 {
        10285 as u64
    } else {
        10284 as u64
    }) as u64;
    let mut v103: u64 = v102.wrapping_add(v91);
    let mut v104: u64 = v103 << 32 as u64;
    let mut v105: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v106: u64 = (v104 as i64 >> 30 as u64)
        as u64;
    let mut v107: u64 = v105.wrapping_add(v106);
    let mut v108: u64 = temari_payload_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108 << 32 as u64;
    let mut v110: u64 = (v109 as i64 >> 32 as u64)
        as u64;
    let mut v111: u64 = p1
        .wrapping_add(4337248 as u64 as u64);
    let mut v112: u64 = v110.wrapping_add(v111);
    let mut v113: u8 = ((v112 < v110) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v114: u64 = (18446744073705214367 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v115: u64 = v114 ^ v110;
    let mut v116: u64 = v112 ^ v110;
    let mut v117: u64 = v116 & v115;
    let mut v118: u8 = ((v112 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v119: u8 = v112 as u8;
    let mut v120: u8 = (v119 as u64 >> 4 as u64)
        as u8;
    let mut v121: u8 = (v120 as u64 ^ v119 as u64) as u8;
    let mut v122: u8 = (v121 as u64 >> 2 as u64)
        as u8;
    let mut v123: u8 = (v122 as u64 ^ v121 as u64) as u8;
    let mut v124: u8 = (v123 as u64 >> 1 as u64)
        as u8;
    let mut v125: u8 = (v124 as u64 ^ v123 as u64) as u8;
    *p0 = v112;
    *v101 = v63;
    *v100 = v111;
    *v99 = v94;
    *v98 = v72;
    *v0 = v93;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v97 = v35;
    let mut v142: u8 = ((v125 as u64) << 2 as u64)
        as u8;
    let mut v143: u8 = (v142 as u64
        & 4 as u64 as u64) as u8;
    let mut v144: u8 = v113;
    let mut v145: u8 = (v143 as u64 | v144 as u64) as u8;
    let mut v146: u8 = (v145 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = (if v118 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v149: u64 = v112 >> 56 as u64;
    let mut v150: u64 = v149 & 128 as u64 as u64;
    let mut v151: u64 = v117 >> 52 as u64;
    let mut v152: u64 = v151 & 2048 as u64 as u64;
    let mut v153: u64 = v150 | v148;
    let mut v154: u64 = v153 | v152;
    let mut v155: u64 = v154 | v147;
    *v96 = v155;
    *v95 = 2245 as u64 as u64;
    let mut v158: u64 = v112.wrapping_sub(p1);
    return v158;
}
pub(crate) unsafe fn temari_payload_block_422f3b(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31 << 32 as u64;
    let mut v33: u64 = v32
        .wrapping_add(44195213475840 as u64 as u64);
    let mut v34: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v35: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(4337467 as u64 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073705214148 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v44: u64 = v43 ^ v39;
    let mut v45: u64 = v41 ^ v40;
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
    let mut v55: u64 = v41.wrapping_sub(p1);
    *p0 = v39;
    *v0 = v1;
    *v2 = v41;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v34;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v72: u8 = ((v54 as u64) << 2 as u64)
        as u8;
    let mut v73: u8 = (v72 as u64 & 4 as u64 as u64)
        as u8;
    let mut v74: u8 = v42;
    let mut v75: u8 = (v73 as u64 | v74 as u64) as u8;
    let mut v76: u8 = (v75 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v47 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v41 >> 56 as u64;
    let mut v80: u64 = v79 & 128 as u64 as u64;
    let mut v81: u64 = v46 >> 52 as u64;
    let mut v82: u64 = v81 & 2048 as u64 as u64;
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v28 = v85;
    *v29 = 2245 as u64 as u64;
    return v55;
}
pub(crate) unsafe fn temari_payload_block_422f5f(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<4>(ctx, v26);
    let mut v28: u64 = v27 & 4294967295 as u64 as u64;
    let mut v29: u8 = ((v28 == 2061993434 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = (if v29 as i32 != 0 {
        10297 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v32: u64 = (if v29 as i32 != 0 {
        0 as u64
    } else {
        256 as u64
    }) as u64;
    let mut v33: u64 = (if v29 as i32 != 0 {
        10297 as u64
    } else {
        260 as u64
    }) as u64;
    let mut v34: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v33.wrapping_add(v35);
    let mut v37: u64 = v36 & 4294967295 as u64 as u64;
    let mut v38: u64 = v35.wrapping_add(v30);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = v39
        .wrapping_add(44208098377728 as u64 as u64);
    let mut v41: u64 = (v40 as i64 >> 30 as u64)
        as u64;
    let mut v42: u64 = v41.wrapping_add(v15);
    let mut v43: u64 = temari_payload_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v43 << 32 as u64;
    let mut v45: u64 = (v44 as i64 >> 32 as u64)
        as u64;
    let mut v46: u64 = p1
        .wrapping_add(4337503 as u64 as u64);
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u8 = ((v47 < v46) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v49: u64 = (18446744073705214112 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v50: u64 = v49 ^ v45;
    let mut v51: u64 = v47 ^ v46;
    let mut v52: u64 = v51 & v50;
    let mut v53: u8 = ((v47 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u8 = v47 as u8;
    let mut v55: u8 = (v54 as u64 >> 4 as u64) as u8;
    let mut v56: u8 = (v55 as u64 ^ v54 as u64) as u8;
    let mut v57: u8 = (v56 as u64 >> 2 as u64) as u8;
    let mut v58: u8 = (v57 as u64 ^ v56 as u64) as u8;
    let mut v59: u8 = (v58 as u64 >> 1 as u64) as u8;
    let mut v60: u8 = (v59 as u64 ^ v58 as u64) as u8;
    let mut v61: u64 = v6
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v62: u64 = temari_payload_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 & 4294967295 as u64 as u64;
    *p0 = v45;
    *v0 = v37;
    *v1 = v47;
    *v2 = v31;
    *v3 = v32;
    *v4 = v63;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = 145343976 as u64 as u64;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v80: u8 = ((v60 as u64) << 2 as u64)
        as u8;
    let mut v81: u8 = (v80 as u64 & 4 as u64 as u64)
        as u8;
    let mut v82: u8 = v48;
    let mut v83: u8 = (v81 as u64 | v82 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v53 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v47 >> 56 as u64;
    let mut v88: u64 = v87 & 128 as u64 as u64;
    let mut v89: u64 = v52 >> 52 as u64;
    let mut v90: u64 = v89 & 2048 as u64 as u64;
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v24 = v93;
    *v25 = 2245 as u64 as u64;
    let mut v96: u64 = v47.wrapping_sub(p1);
    return v96;
}
pub(crate) unsafe fn temari_payload_block_422fad(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = v7
        .wrapping_add(18446744073709539880 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v7
        .wrapping_add(18446744073709548080 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30
        .wrapping_add(16690478609534880064 as u64 as u64);
    let mut v32: u8 = ((v31 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v7
        .wrapping_add(18446744073709531040 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v33, v28);
    let mut v35: u64 = (if v32 as i32 != 0 {
        0 as u64
    } else {
        4294967290 as u64
    }) as u64;
    let mut v36: u64 = v35.wrapping_add(v1);
    let mut v37: u64 = (if v32 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u64 = v38 & 4294967295 as u64 as u64;
    let mut v40: u64 = v32 as u64;
    let mut v41: u64 = v1.wrapping_add(v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 30 as u64)
        as u64;
    let mut v44: u64 = v43.wrapping_add(v16);
    let mut v45: u64 = temari_payload_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 << 32 as u64;
    let mut v47: u64 = (v46 as i64 >> 32 as u64)
        as u64;
    let mut v48: u64 = p1
        .wrapping_add(4337581 as u64 as u64);
    let mut v49: u64 = v48.wrapping_add(v47);
    *p0 = v31;
    *v0 = v1;
    *v2 = v39;
    *v3 = v47;
    *v4 = v49;
    *v5 = 0 as u64 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = v28;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = 68 as u64 as u64;
    *v26 = 2245 as u64 as u64;
    let mut v68: u64 = v49.wrapping_sub(p1);
    return v68;
}
pub(crate) unsafe fn temari_payload_block_423000(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709550032 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v0);
    let mut v32: u8 = ((v13 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = (if v32 as i32 != 0 {
        8 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v34: u64 = v33.wrapping_add(v4);
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    let mut v36: u64 = v32 as u64;
    let mut v37: u64 = v4.wrapping_add(v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v19);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(4337664 as u64 as u64);
    let mut v45: u64 = v44.wrapping_add(v43);
    *p0 = v43;
    *v1 = v2;
    *v3 = v35;
    *v5 = v45;
    *v6 = v35;
    *v7 = 0 as u64 as u64;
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
    *v28 = 68 as u64 as u64;
    *v29 = 2245 as u64 as u64;
    let mut v64: u64 = v45.wrapping_sub(p1);
    return v64;
}

