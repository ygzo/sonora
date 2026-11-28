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

pub(crate) unsafe fn temari_payload_block_454ce2(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v30: u64 = v4 << 32 as u64;
    let mut v31: u64 = v4
        .wrapping_add(4294967287 as u64 as u64);
    let mut v32: u64 = v31 & 4294967295 as u64 as u64;
    let mut v33: u64 = (v30 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v19.wrapping_add(v33);
    let mut v35: u64 = temari_payload_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(4541666 as u64 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073705009949 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v37;
    let mut v43: u64 = v39 ^ v38;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = (v47 as u64 ^ v46 as u64) as u8;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = (v49 as u64 ^ v48 as u64) as u8;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = (v51 as u64 ^ v50 as u64) as u8;
    let mut v53: u64 = v0 & 4294967295 as u64 as u64;
    let mut v54: u64 = v39.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v32;
    *v5 = v32;
    *v6 = v39;
    *v7 = v53;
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
    let mut v71: u8 = ((v52 as u64) << 2 as u64)
        as u8;
    let mut v72: u8 = (v71 as u64 & 4 as u64 as u64)
        as u8;
    let mut v73: u8 = v40;
    let mut v74: u8 = (v72 as u64 | v73 as u64) as u8;
    let mut v75: u8 = (v74 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v39 >> 56 as u64;
    let mut v79: u64 = v78 & 128 as u64 as u64;
    let mut v80: u64 = v44 >> 52 as u64;
    let mut v81: u64 = v80 & 2048 as u64 as u64;
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v28 = v84;
    *v29 = 2245 as u64 as u64;
    return v54;
}
pub(crate) unsafe fn temari_payload_block_454cfd(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709537600 as u64 as u64);
    let mut v31: u64 = v7 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v30, v31);
    let mut v33: u8 = ((v31 == 244853270 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = (if v33 as i32 != 0 {
        0 as u64
    } else {
        4294957251 as u64
    }) as u64;
    let mut v35: u64 = v34.wrapping_add(v3);
    let mut v36: u64 = (if v33 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u64 = v37 & 4294967295 as u64 as u64;
    let mut v39: u64 = v33 as u64;
    let mut v40: u64 = v3.wrapping_add(v39);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v19.wrapping_add(v42);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(4541693 as u64 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073705009922 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v51: u64 = v50 ^ v46;
    let mut v52: u64 = v48 ^ v47;
    let mut v53: u64 = v52 & v51;
    let mut v54: u8 = ((v48 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = v48 as u8;
    let mut v56: u8 = (v55 as u64 >> 4 as u64) as u8;
    let mut v57: u8 = (v56 as u64 ^ v55 as u64) as u8;
    let mut v58: u8 = (v57 as u64 >> 2 as u64) as u8;
    let mut v59: u8 = (v58 as u64 ^ v57 as u64) as u8;
    let mut v60: u8 = (v59 as u64 >> 1 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    *p0 = v46;
    *v0 = v38;
    *v1 = v48;
    *v2 = v3;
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
    let mut v78: u8 = ((v61 as u64) << 2 as u64)
        as u8;
    let mut v79: u8 = (v78 as u64 & 4 as u64 as u64)
        as u8;
    let mut v80: u8 = v49;
    let mut v81: u8 = (v79 as u64 | v80 as u64) as u8;
    let mut v82: u8 = (v81 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u64 = v48 >> 56 as u64;
    let mut v86: u64 = v85 & 128 as u64 as u64;
    let mut v87: u64 = v53 >> 52 as u64;
    let mut v88: u64 = v87 & 2048 as u64 as u64;
    let mut v89: u64 = v86 | v84;
    let mut v90: u64 = v89 | v88;
    let mut v91: u64 = v90 | v83;
    *v28 = v91;
    *v29 = 2245 as u64 as u64;
    let mut v94: u64 = v48.wrapping_sub(p1);
    return v94;
}
pub(crate) unsafe fn temari_payload_block_454d36(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u64 = v8
        .wrapping_add(18446744073709539880 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27
        .wrapping_add(7074533529406116909 as u64 as u64);
    let mut v29: u64 = p1
        .wrapping_add(1799219 as u64 as u64);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709548720 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v1 << 32 as u64;
    let mut v33: u64 = v1
        .wrapping_add(4294957154 as u64 as u64);
    let mut v34: u64 = v33 & 4294967295 as u64 as u64;
    let mut v35: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v15.wrapping_add(v35);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(4541750 as u64 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073705009865 as u64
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
    *v2 = 13473477643883845970 as u64 as u64;
    *v3 = v41;
    *v4 = v5;
    *v6 = 7074533529406116909 as u64 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v29;
    *v12 = v34;
    *v13 = v28;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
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
    *v24 = v85;
    *v25 = 2245 as u64 as u64;
    return v55;
}
pub(crate) unsafe fn temari_payload_block_454d81(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709548280 as u64 as u64);
    let mut v29: u64 = v21 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v28, v29);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709549276 as u64 as u64);
    let mut v32: u64 = v11 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v31, v32);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709549596 as u64 as u64);
    let mut v35: u64 = v13 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v34, v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709543568 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 & 4294967295 as u64 as u64;
    let mut v40: u32 = v21 as u32;
    let mut v41: u32 = (v40 as u64)
        .wrapping_add(3209448942 as u64 as u64) as u32;
    let mut v42: u32 = v38 as u32;
    let mut v43: u32 = (v42 as u64)
        .wrapping_add(343748883 as u64 as u64) as u32;
    let mut v44: u8 = ((v43 < 592023829 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u64 = v1
        & 18446744073709551360 as u64 as u64;
    let mut v46: u8 = ((v41 < 592023829 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = ((v46 as u64 ^ v44 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v45 | v48;
    let mut v50: u64 = v15 & 4294967295 as u64 as u64;
    let mut v51: u8 = ((v50 == 244853270 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = ((v41 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u8 = ((if v47 as i32 != 0 {
        v44 as i32
    } else {
        v52 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v54: u64 = v53 as u64;
    let mut v55: u8 = ((v51 as u64 & v53 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = v55 as u64;
    let mut v57: u64 = (if v55 as i32 != 0 {
        23 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v58: u64 = (if v55 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v59: u64 = v58.wrapping_add(v25);
    let mut v60: u64 = v59.wrapping_add(v57);
    let mut v61: u64 = v60 & 4294967295 as u64 as u64;
    let mut v62: u64 = v25.wrapping_add(v56);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 30 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v17);
    let mut v66: u64 = temari_payload_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 32 as u64)
        as u64;
    let mut v69: u64 = p1
        .wrapping_add(4541825 as u64 as u64);
    let mut v70: u64 = v68.wrapping_add(v69);
    let mut v71: u8 = ((v70 < v69) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v72: u64 = (18446744073705009790 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v73: u64 = v72 ^ v68;
    let mut v74: u64 = v70 ^ v69;
    let mut v75: u64 = v74 & v73;
    let mut v76: u8 = ((v70 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v77: u8 = v70 as u8;
    let mut v78: u8 = (v77 as u64 >> 4 as u64) as u8;
    let mut v79: u8 = (v78 as u64 ^ v77 as u64) as u8;
    let mut v80: u8 = (v79 as u64 >> 2 as u64) as u8;
    let mut v81: u8 = (v80 as u64 ^ v79 as u64) as u8;
    let mut v82: u8 = (v81 as u64 >> 1 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ v81 as u64) as u8;
    *p0 = v68;
    *v0 = v49;
    *v2 = v61;
    *v3 = v39;
    *v4 = v70;
    *v5 = v54;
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
    let mut v100: u8 = ((v83 as u64) << 2 as u64)
        as u8;
    let mut v101: u8 = (v100 as u64
        & 4 as u64 as u64) as u8;
    let mut v102: u8 = v71;
    let mut v103: u8 = (v101 as u64 | v102 as u64) as u8;
    let mut v104: u8 = (v103 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v105: u64 = v104 as u64;
    let mut v106: u64 = (if v76 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v107: u64 = v70 >> 56 as u64;
    let mut v108: u64 = v107 & 128 as u64 as u64;
    let mut v109: u64 = v75 >> 52 as u64;
    let mut v110: u64 = v109 & 2048 as u64 as u64;
    let mut v111: u64 = v108 | v106;
    let mut v112: u64 = v111 | v110;
    let mut v113: u64 = v112 | v105;
    *v26 = v113;
    *v27 = 2245 as u64 as u64;
    let mut v116: u64 = v70.wrapping_sub(p1);
    return v116;
}
pub(crate) unsafe fn temari_payload_block_454e09(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v22.wrapping_add(16 as u64 as u64);
    let mut v29: u64 = v28 & 4294967295 as u64 as u64;
    let mut v30: u64 = v9
        .wrapping_add(18446744073709546648 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v30, v29);
    let mut v32: u32 = v22 as u32;
    let mut v33: u32 = (v32 as u64)
        .wrapping_add(3286111098 as u64 as u64) as u32;
    let mut v34: u32 = v5 as u32;
    let mut v35: u32 = (v34 as u64)
        .wrapping_add(420411023 as u64 as u64) as u32;
    let mut v36: u8 = ((v33 < 668685969 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u8 = ((v35 < 668685969 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v38: u64 = v1
        & 18446744073709551360 as u64 as u64;
    let mut v39: u8 = ((v37 as u64 ^ v36 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v38 | v40;
    let mut v42: u8 = ((v33 > v35) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = v42 as u64;
    let mut v44: u8 = ((if v39 as i32 != 0 {
        v36 as i32
    } else {
        v42 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v45: u64 = (if v44 as i32 != 0 {
        4294967265 as u64
    } else {
        4294967293 as u64
    }) as u64;
    let mut v46: u64 = v45.wrapping_add(v3);
    let mut v47: u64 = v46 & 4294967295 as u64 as u64;
    let mut v48: u64 = v44 as u64;
    let mut v49: u64 = (if v44 as i32 != 0 {
        32 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v50: u64 = (if v44 as i32 != 0 {
        244853234 as u64
    } else {
        244853270 as u64
    }) as u64;
    let mut v51: u64 = v3.wrapping_add(v48);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 30 as u64)
        as u64;
    let mut v54: u64 = v53.wrapping_add(v18);
    let mut v55: u64 = temari_payload_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 32 as u64)
        as u64;
    let mut v58: u64 = p1
        .wrapping_add(4541961 as u64 as u64);
    let mut v59: u64 = v57.wrapping_add(v58);
    let mut v60: u8 = ((v59 < v58) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v61: u64 = (18446744073705009654 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v62: u64 = v61 ^ v57;
    let mut v63: u64 = v59 ^ v58;
    let mut v64: u64 = v63 & v62;
    let mut v65: u8 = ((v59 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v66: u8 = v59 as u8;
    let mut v67: u8 = (v66 as u64 >> 4 as u64) as u8;
    let mut v68: u8 = (v67 as u64 ^ v66 as u64) as u8;
    let mut v69: u8 = (v68 as u64 >> 2 as u64) as u8;
    let mut v70: u8 = (v69 as u64 ^ v68 as u64) as u8;
    let mut v71: u8 = (v70 as u64 >> 1 as u64) as u8;
    let mut v72: u8 = (v71 as u64 ^ v70 as u64) as u8;
    *p0 = v57;
    *v0 = v41;
    *v2 = v59;
    *v4 = 244853234 as u64 as u64;
    *v6 = v49;
    *v7 = v43;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v50;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v47;
    let mut v89: u8 = ((v72 as u64) << 2 as u64)
        as u8;
    let mut v90: u8 = (v89 as u64 & 4 as u64 as u64)
        as u8;
    let mut v91: u8 = v60;
    let mut v92: u8 = (v90 as u64 | v91 as u64) as u8;
    let mut v93: u8 = (v92 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v94: u64 = v93 as u64;
    let mut v95: u64 = (if v65 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v96: u64 = v59 >> 56 as u64;
    let mut v97: u64 = v96 & 128 as u64 as u64;
    let mut v98: u64 = v64 >> 52 as u64;
    let mut v99: u64 = v98 & 2048 as u64 as u64;
    let mut v100: u64 = v97 | v95;
    let mut v101: u64 = v100 | v99;
    let mut v102: u64 = v101 | v94;
    *v26 = v102;
    *v27 = 2245 as u64 as u64;
    let mut v105: u64 = v59.wrapping_sub(p1);
    return v105;
}
pub(crate) unsafe fn temari_payload_block_454e8a(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v27: u64 = v9
        .wrapping_add(18446744073709549504 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28
        .wrapping_add(8032528847229668116 as u64 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709546128 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = p1
        .wrapping_add(4140915 as u64 as u64);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709548176 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v24 << 32 as u64;
    let mut v40: u64 = v24
        .wrapping_add(4294967251 as u64 as u64);
    let mut v41: u64 = v40 & 4294967295 as u64 as u64;
    let mut v42: u64 = (v39 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v42.wrapping_add(v19);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(4542090 as u64 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073705009525 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v51: u64 = v50 ^ v46;
    let mut v52: u64 = v48 ^ v47;
    let mut v53: u64 = v52 & v51;
    let mut v54: u8 = ((v48 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = v48 as u8;
    let mut v56: u8 = (v55 as u64 >> 4 as u64) as u8;
    let mut v57: u8 = (v56 as u64 ^ v55 as u64) as u8;
    let mut v58: u8 = (v57 as u64 >> 2 as u64) as u8;
    let mut v59: u8 = (v58 as u64 ^ v57 as u64) as u8;
    let mut v60: u8 = (v59 as u64 >> 1 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u64 = v48.wrapping_sub(p1);
    *p0 = v46;
    *v0 = v1;
    *v2 = v48;
    *v3 = v4;
    *v5 = 4541500942 as u64 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = 305334859439554697 as u64 as u64;
    *v20 = 3368821316538676754 as u64 as u64;
    *v21 = 6507020290906796187 as u64 as u64;
    *v22 = 4294967296 as u64 as u64;
    *v23 = v41;
    let mut v79: u8 = ((v61 as u64) << 2 as u64)
        as u8;
    let mut v80: u8 = (v79 as u64 & 4 as u64 as u64)
        as u8;
    let mut v81: u8 = v49;
    let mut v82: u8 = (v80 as u64 | v81 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v48 >> 56 as u64;
    let mut v87: u64 = v86 & 128 as u64 as u64;
    let mut v88: u64 = v53 >> 52 as u64;
    let mut v89: u64 = v88 & 2048 as u64 as u64;
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v25 = v92;
    *v26 = 2245 as u64 as u64;
    return v62;
}
pub(crate) unsafe fn temari_payload_block_4842fd(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = v15.wrapping_add(4 as u64 as u64);
    let mut v28: u64 = v27 & 4294967295 as u64 as u64;
    let mut v29: u64 = v9
        .wrapping_add(18446744073709539256 as u64 as u64);
    let mut v30: u64 = v29
        ^ 8052290998202885039 as u64 as u64;
    let mut v31: u64 = v29 << 1 as u64;
    let mut v32: u64 = v31
        & 16104581996405770064 as u64 as u64;
    let mut v33: u64 = v9
        .wrapping_add(18446744073709548080 as u64 as u64);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34
        .wrapping_add(5318268065231445357 as u64 as u64);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = v30
        .wrapping_add(11265710416513195232 as u64 as u64);
    let mut v39: u64 = v38.wrapping_add(v32);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709539560 as u64 as u64);
    let mut v43: u64 = temari_payload_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(6970953303642262125 as u64 as u64);
    let mut v45: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v9
        .wrapping_add(18446744073709530904 as u64 as u64);
    let mut v48: u64 = temari_payload_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48
        .wrapping_add(15107062376635784537 as u64 as u64);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v48
        .wrapping_add(8032528847229667616 as u64 as u64);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v48
        .wrapping_add(15107062376635784646 as u64 as u64);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v48
        .wrapping_add(15107062376635784593 as u64 as u64);
    let mut v59: u64 = v9
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v48
        .wrapping_add(15107062376635785009 as u64 as u64);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v15 << 32 as u64;
    let mut v65: u64 = (v64 as i64 >> 30 as u64)
        as u64;
    let mut v66: u64 = v19.wrapping_add(v65);
    let mut v67: u64 = temari_payload_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v67 << 32 as u64;
    let mut v69: u64 = (v68 as i64 >> 32 as u64)
        as u64;
    let mut v70: u64 = p1
        .wrapping_add(4735741 as u64 as u64);
    let mut v71: u64 = v70.wrapping_add(v69);
    let mut v72: u64 = v9
        .wrapping_add(18446744073709543776 as u64 as u64);
    let mut v73: u64 = temari_payload_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v73.wrapping_add(v7);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = v7 ^ v73;
    let mut v77: u64 = v76
        ^ 18446744073709551615 as u64 as u64;
    let mut v78: u64 = v74 ^ v73;
    let mut v79: u64 = v78 & v77;
    let mut v80: u8 = ((v74 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v81: u8 = v74 as u8;
    let mut v82: u8 = (v81 as u64 >> 4 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ v81 as u64) as u8;
    let mut v84: u8 = (v83 as u64 >> 2 as u64) as u8;
    let mut v85: u8 = (v84 as u64 ^ v83 as u64) as u8;
    let mut v86: u8 = (v85 as u64 >> 1 as u64) as u8;
    let mut v87: u8 = (v86 as u64 ^ v85 as u64) as u8;
    let mut v88: u64 = v71.wrapping_sub(p1);
    *p0 = v69;
    *v0 = v1;
    *v2 = v3;
    *v4 = v71;
    *v5 = v35;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v74;
    *v16 = v17;
    *v18 = v19;
    *v20 = 17575486732703022961 as u64 as u64;
    *v21 = v28;
    *v22 = v23;
    *v24 = 3925009680282995719 as u64 as u64;
    let mut v105: u8 = ((v87 as u64) << 2 as u64)
        as u8;
    let mut v106: u8 = (v105 as u64
        & 4 as u64 as u64) as u8;
    let mut v107: u8 = v75;
    let mut v108: u8 = (v106 as u64 | v107 as u64) as u8;
    let mut v109: u8 = (v108 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v110: u64 = v109 as u64;
    let mut v111: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v112: u64 = v74 >> 56 as u64;
    let mut v113: u64 = v112 & 128 as u64 as u64;
    let mut v114: u64 = v79 >> 52 as u64;
    let mut v115: u64 = v114 & 2048 as u64 as u64;
    let mut v116: u64 = v113 | v111;
    let mut v117: u64 = v116 | v115;
    let mut v118: u64 = v117 | v110;
    *v25 = v118;
    *v26 = 2245 as u64 as u64;
    return v88;
}
pub(crate) unsafe fn temari_payload_block_3c0b20(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v238: u8 = 0;
    let mut v239: u64 = 0;
    let mut v240: u64 = 0;
    let mut v241: u64 = 0;
    let mut v242: u64 = 0;
    let mut v243: u64 = 0;
    let mut v244: u64 = 0;
    let mut v245: u64 = 0;
    let mut v246: u64 = 0;
    let mut v247: u32 = 0;
    let mut v248: u64 = 0;
    let mut v249: u32 = 0;
    let mut v250: u64 = 0;
    let mut v251: u64 = 0;
    let mut v252: u64 = 0;
    let mut v253: u64 = 0;
    let mut v254: u64 = 0;
    let mut v255: u64 = 0;
    let mut v256: u32 = 0;
    let mut v257: u64 = 0;
    let mut v258: u64 = 0;
    let mut v259: u64 = 0;
    let mut v260: u64 = 0;
    let mut v261: u64 = 0;
    let mut v262: u8 = 0;
    let mut v263: u64 = 0;
    let mut v264: u64 = 0;
    let mut v265: u64 = 0;
    let mut v266: u64 = 0;
    let mut v267: u64 = 0;
    let mut v268: u8 = 0;
    let mut v269: u8 = 0;
    let mut v270: u8 = 0;
    let mut v271: u64 = 0;
    let mut v272: u8 = 0;
    let mut v273: u8 = 0;
    let mut v274: u8 = 0;
    let mut v275: u8 = 0;
    let mut v276: u8 = 0;
    let mut v277: u8 = 0;
    let mut v278: u8 = 0;
    let mut v279: u8 = 0;
    let mut v280: u8 = 0;
    let mut v281: u8 = 0;
    let mut v282: u8 = 0;
    let mut v283: u64 = 0;
    let mut v284: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v286: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v288: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v290: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v292: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v294: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v296: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v298: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v300: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v302: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v304: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v306: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v308: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v310: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v312: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v314: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v316: u64 = 0;
    let mut v317: u64 = 0;
    let mut v318: u64 = 0;
    let mut v319: u64 = 0;
    let mut v320: u64 = 0;
    let mut v321: u64 = 0;
    let mut v322: u64 = 0;
    let mut v323: u64 = 0;
    let mut v324: u64 = 0;
    let mut v325: u64 = 0;
    let mut v326: u64 = 0;
    let mut v327: u64 = 0;
    let mut v328: u64 = 0;
    let mut v329: u64 = 0;
    let mut v330: u64 = 0;
    let mut v331: u64 = 0;
    let mut v332: u64 = 0;
    let mut v333: u64 = 0;
    let mut v334: u64 = 0;
    let mut v335: u64 = 0;
    let mut v336: u64 = 0;
    let mut v337: u64 = 0;
    let mut v338: u64 = 0;
    let mut v339: u64 = 0;
    let mut v340: u64 = 0;
    let mut v341: u64 = 0;
    let mut v342: u64 = 0;
    let mut v343: u64 = 0;
    let mut v344: u64 = 0;
    let mut v345: u64 = 0;
    let mut v346: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v348: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v229: u8 = 0;
    let mut v230: u8 = 0;
    let mut v231: u64 = 0;
    let mut v232: u64 = 0;
    let mut v233: u64 = 0;
    let mut v234: u64 = 0;
    let mut v235: u8 = 0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((2 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v66: u32 = v21 as u32;
    let mut v67: u64 = v66 as u64;
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = (v68 as u64
        ^ 3438633643 as u64 as u64) as u32;
    let mut v83: u64 = v69 as u64;
    let mut v84: u32 = v21 as u32;
    let mut v85: u32 = v21 as u32;
    let mut v86: u32 = (v84 as u64).wrapping_add(v85 as u64) as u32;
    let mut v108: u64 = v86 as u64;
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = (v109 as u64
        & 2913992586 as u64 as u64) as u32;
    let mut v124: u64 = v110 as u64;
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = (v125 as u64
        ^ 604322440 as u64 as u64) as u32;
    let mut v140: u64 = v126 as u64;
    let mut v141: u64 = v83.wrapping_mul(1 as u64 as u64);
    let mut v142: u64 = (0 as u64 as u64)
        .wrapping_add(v141);
    let mut v143: u64 = v140
        .wrapping_mul(1 as u64 as u64);
    let mut v144: u64 = v142.wrapping_add(v143);
    let mut v145: u32 = v144 as u32;
    let mut v146: u64 = v145 as u64;
    let mut v147: u32 = v146 as u32;
    let mut v148: u32 = (v147 as u64)
        .wrapping_add(2134826752 as u64 as u64) as u32;
    let mut v170: u64 = v148 as u64;
    let mut v171: u32 = v5 as u32;
    let mut v172: u32 = v5 as u32;
    let mut v173: u32 = (v171 as u64 ^ v172 as u64) as u32;
    let mut v187: u64 = v173 as u64;
    let mut v188: u32 = v3 as u32;
    let mut v189: u32 = v3 as u32;
    let mut v190: u32 = (v188 as u64 ^ v189 as u64) as u32;
    let mut v204: u64 = v190 as u64;
    let mut v205: u32 = v170 as u32;
    let mut v206: u32 = (v205 as u64)
        .wrapping_sub(1444339397 as u64 as u64) as u32;
    let mut v214: u8 = ((v206 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v227: u8 = ((1 as u64 as u64
        & 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    if v227 != 0 {
        v229 = ((v214 as u64 ^ 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        v230 = v229;
        v231 = v17 & 18446744073709551360 as u64 as u64;
        v232 = v230 as u64;
        v233 = v232 << 0 as u64;
        v234 = v231 | v233;
        v235 = ((1 as u64 as u64
            & 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        if v235 != 0 {
            v238 = v214;
            v239 = v204 & 18446744073709551360 as u64 as u64;
            v240 = v238 as u64;
            v241 = v240 << 0 as u64;
            v242 = v239 | v241;
            v243 = v9.wrapping_mul(1 as u64 as u64);
            v244 = (0 as u64 as u64).wrapping_add(v243);
            v245 = v242.wrapping_mul(1 as u64 as u64);
            v246 = v244.wrapping_add(v245);
            v247 = v246 as u32;
            v248 = v247 as u64;
            v249 = v248 as u32;
            v250 = v249 as i32 as u64;
            v251 = v23.wrapping_mul(1 as u64 as u64);
            v252 = (0 as u64 as u64).wrapping_add(v251);
            v253 = v250.wrapping_mul(4 as u64 as u64);
            v254 = v252.wrapping_add(v253);
            v255 = temari_payload_read_sized::<4>(ctx, v254);
            v256 = v255 as u32;
            v257 = v256 as i32 as u64;
            v258 = p1.wrapping_add(3935083 as u64 as u64);
            v259 = v258.wrapping_mul(1 as u64 as u64);
            v260 = (18446744073709551541 as u64 as u64)
                .wrapping_add(v259);
            v261 = v257.wrapping_add(v260);
            v262 = ((v261 < v257) as i32 as u8
                as u64 & 1 as u64) as u8;
            v263 = v257 ^ v260;
            v264 = v263 ^ 18446744073709551615 as u64 as u64;
            v265 = v257 ^ v261;
            v266 = v264 & v265;
            v267 = v266 >> 63 as u64;
            v268 = ((v267 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v269 = ((v268 as u64 ^ 1 as u64 as u64)
                as u8 as u64 & 1 as u64)
                as u8;
            v270 = ((v261 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v271 = v261 >> 63 as u64;
            v272 = ((v271 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v273 = ((v272 as u64 ^ 1 as u64 as u64)
                as u8 as u64 & 1 as u64)
                as u8;
            v274 = v261 as u8;
            v275 = (v274 as u64 >> 4 as u64) as u8;
            v276 = (v274 as u64 ^ v275 as u64) as u8;
            v277 = (v276 as u64 >> 2 as u64) as u8;
            v278 = (v276 as u64 ^ v277 as u64) as u8;
            v279 = (v278 as u64 >> 1 as u64) as u8;
            v280 = (v278 as u64 ^ v279 as u64) as u8;
            v281 = (v280 as u64 & 1 as u64 as u64)
                as u8;
            v282 = ((v281 as i32
                == 0 as u64 as u8 as i32)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v283 = v261.wrapping_sub(p1);
            v284 = (p0 as *mut u8)
                .offset(
                    (0 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v284 = v261;
            v286 = (p0 as *mut u8)
                .offset(
                    (1 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v286 = v242;
            v288 = (p0 as *mut u8)
                .offset(
                    (2 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v288 = v187;
            v290 = (p0 as *mut u8)
                .offset(
                    (3 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v290 = v83;
            v292 = (p0 as *mut u8)
                .offset(
                    (4 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v292 = v9;
            v294 = (p0 as *mut u8)
                .offset(
                    (5 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v294 = v260;
            v296 = (p0 as *mut u8)
                .offset(
                    (6 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v296 = v13;
            v298 = (p0 as *mut u8)
                .offset(
                    (7 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v298 = v15;
            v300 = (p0 as *mut u8)
                .offset(
                    (8 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v300 = v234;
            v302 = (p0 as *mut u8)
                .offset(
                    (9 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v302 = v19;
            v304 = (p0 as *mut u8)
                .offset(
                    (10 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v304 = v140;
            v306 = (p0 as *mut u8)
                .offset(
                    (11 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v306 = v170;
            v308 = (p0 as *mut u8)
                .offset(
                    (12 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v308 = v25;
            v310 = (p0 as *mut u8)
                .offset(
                    (13 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v310 = v23;
            v312 = (p0 as *mut u8)
                .offset(
                    (14 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v312 = v29;
            v314 = (p0 as *mut u8)
                .offset(
                    (15 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v314 = v31;
            v316 = v262 as u64;
            v317 = v316 << 0 as u64;
            v318 = 0 as u64 as u64 | v317;
            v319 = 1 as u64 as u64;
            v320 = v319 << 0 as u64;
            v321 = 0 as u64 as u64 | v320;
            v322 = v282 as u64;
            v323 = v322 << 2 as u64;
            v324 = v318 | v323;
            v325 = 1 as u64 as u64;
            v326 = v325 << 2 as u64;
            v327 = v321 | v326;
            v328 = v270 as u64;
            v329 = v328 << 6 as u64;
            v330 = v324 | v329;
            v331 = 1 as u64 as u64;
            v332 = v331 << 6 as u64;
            v333 = v327 | v332;
            v334 = v273 as u64;
            v335 = v334 << 7 as u64;
            v336 = v330 | v335;
            v337 = 1 as u64 as u64;
            v338 = v337 << 7 as u64;
            v339 = v333 | v338;
            v340 = v269 as u64;
            v341 = v340 << 11 as u64;
            v342 = v336 | v341;
            v343 = 1 as u64 as u64;
            v344 = v343 << 11 as u64;
            v345 = v339 | v344;
            v346 = (p0 as *mut u8)
                .offset(
                    (16 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v346 = v342;
            v348 = (p0 as *mut u8)
                .offset(
                    (17 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v348 = v345;
            return v283;
        } else {
            return 9223372036858710871 as u64
        }
    } else {
        return 9223372036858710867 as u64
    };
}
pub(crate) unsafe fn temari_payload_block_3c0b72(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v217: u8 = 0;
    let mut v218: u64 = 0;
    let mut v219: u64 = 0;
    let mut v220: u64 = 0;
    let mut v221: u64 = 0;
    let mut v222: u64 = 0;
    let mut v223: u64 = 0;
    let mut v224: u64 = 0;
    let mut v225: u64 = 0;
    let mut v226: u32 = 0;
    let mut v227: u64 = 0;
    let mut v228: u64 = 0;
    let mut v229: u64 = 0;
    let mut v230: u32 = 0;
    let mut v231: u64 = 0;
    let mut v232: u32 = 0;
    let mut v233: u32 = 0;
    let mut v234: u32 = 0;
    let mut v255: u64 = 0;
    let mut v256: u64 = 0;
    let mut v257: u64 = 0;
    let mut v258: u64 = 0;
    let mut v259: u64 = 0;
    let mut v260: u32 = 0;
    let mut v261: u64 = 0;
    let mut v262: u32 = 0;
    let mut v263: u32 = 0;
    let mut v264: u32 = 0;
    let mut v286: u64 = 0;
    let mut v287: u32 = 0;
    let mut v288: u32 = 0;
    let mut v289: u32 = 0;
    let mut v311: u64 = 0;
    let mut v312: u32 = 0;
    let mut v313: u64 = 0;
    let mut v314: u64 = 0;
    let mut v315: u64 = 0;
    let mut v316: u64 = 0;
    let mut v317: u64 = 0;
    let mut v318: u64 = 0;
    let mut v319: u32 = 0;
    let mut v320: u64 = 0;
    let mut v321: u64 = 0;
    let mut v322: u64 = 0;
    let mut v323: u64 = 0;
    let mut v324: u64 = 0;
    let mut v325: u8 = 0;
    let mut v326: u64 = 0;
    let mut v327: u64 = 0;
    let mut v328: u64 = 0;
    let mut v329: u64 = 0;
    let mut v330: u64 = 0;
    let mut v331: u8 = 0;
    let mut v332: u8 = 0;
    let mut v333: u8 = 0;
    let mut v334: u64 = 0;
    let mut v335: u8 = 0;
    let mut v336: u8 = 0;
    let mut v337: u8 = 0;
    let mut v338: u8 = 0;
    let mut v339: u8 = 0;
    let mut v340: u8 = 0;
    let mut v341: u8 = 0;
    let mut v342: u8 = 0;
    let mut v343: u8 = 0;
    let mut v344: u8 = 0;
    let mut v345: u8 = 0;
    let mut v346: u64 = 0;
    let mut v347: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v349: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v351: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v353: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v355: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v357: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v359: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v361: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v363: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v365: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v367: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v369: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v371: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v373: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v375: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v377: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v379: u64 = 0;
    let mut v380: u64 = 0;
    let mut v381: u64 = 0;
    let mut v382: u64 = 0;
    let mut v383: u64 = 0;
    let mut v384: u64 = 0;
    let mut v385: u64 = 0;
    let mut v386: u64 = 0;
    let mut v387: u64 = 0;
    let mut v388: u64 = 0;
    let mut v389: u64 = 0;
    let mut v390: u64 = 0;
    let mut v391: u64 = 0;
    let mut v392: u64 = 0;
    let mut v393: u64 = 0;
    let mut v394: u64 = 0;
    let mut v395: u64 = 0;
    let mut v396: u64 = 0;
    let mut v397: u64 = 0;
    let mut v398: u64 = 0;
    let mut v399: u64 = 0;
    let mut v400: u64 = 0;
    let mut v401: u64 = 0;
    let mut v402: u64 = 0;
    let mut v403: u64 = 0;
    let mut v404: u64 = 0;
    let mut v405: u64 = 0;
    let mut v406: u64 = 0;
    let mut v407: u64 = 0;
    let mut v408: u64 = 0;
    let mut v409: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v411: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((2 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((3 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v66: u8 = v17 as u8;
    let mut v67: u64 = v5
        & 18446744073709551360 as u64 as u64;
    let mut v68: u64 = v66 as u64;
    let mut v69: u64 = v68 << 0 as u64;
    let mut v70: u64 = v67 | v69;
    let mut v71: u32 = v3 as u32;
    let mut v72: u64 = v71 as i32 as u64;
    let mut v73: u64 = 4294967002 as u64 as i32
        as u64;
    let mut v74: u64 = v72.wrapping_mul(v73);
    let mut v75: u32 = v74 as u32;
    let mut v78: u64 = v75 as u64;
    let mut v79: u64 = v70.wrapping_mul(1 as u64 as u64);
    let mut v80: u64 = (0 as u64 as u64)
        .wrapping_add(v79);
    let mut v81: u64 = v70.wrapping_mul(4 as u64 as u64);
    let mut v82: u64 = v80.wrapping_add(v81);
    let mut v83: u32 = v82 as u32;
    let mut v84: u64 = v83 as u64;
    let mut v85: u32 = v78 as u32;
    let mut v86: u32 = v84 as u32;
    let mut v87: u32 = (v85 as u64).wrapping_sub(v86 as u64) as u32;
    let mut v108: u64 = v87 as u64;
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = v9 as u32;
    let mut v111: u32 = (v109 as u64).wrapping_add(v110 as u64)
        as u32;
    let mut v133: u64 = v111 as u64;
    let mut v134: u64 = v25
        .wrapping_add(9470307590491191952 as u64 as u64);
    let mut v156: u64 = v19
        .wrapping_add(11987504200790627153 as u64 as u64);
    let mut v178: u64 = v7.wrapping_mul(1 as u64 as u64);
    let mut v179: u64 = (690487354 as u64 as u64)
        .wrapping_add(v178);
    let mut v180: u32 = v179 as u32;
    let mut v181: u64 = v180 as u64;
    let mut v182: u32 = 11987504200790627153 as u64
        as u32;
    let mut v183: u32 = 11987504200790627153 as u64
        as u32;
    let mut v184: u32 = (v182 as u64 ^ v183 as u64) as u32;
    let mut v198: u64 = v184 as u64;
    let mut v199: u32 = v7 as u32;
    let mut v200: u32 = (v199 as u64
        & 1 as u64 as u64) as u32;
    let mut v201: u8 = ((v200 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v214: u64 = v200 as u64;
    let mut v215: u8 = ((1 as u64 as u64
        & 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    if v215 != 0 {
        v217 = v201;
        v218 = v198 & 18446744073709551360 as u64 as u64;
        v219 = v217 as u64;
        v220 = v219 << 0 as u64;
        v221 = v218 | v220;
        v222 = v221.wrapping_mul(1 as u64 as u64);
        v223 = (0 as u64 as u64).wrapping_add(v222);
        v224 = v221.wrapping_mul(4 as u64 as u64);
        v225 = v223.wrapping_add(v224);
        v226 = v225 as u32;
        v227 = v226 as u64;
        v228 = v214.wrapping_mul(8 as u64 as u64);
        v229 = (0 as u64 as u64).wrapping_add(v228);
        v230 = v229 as u32;
        v231 = v230 as u64;
        v232 = v231 as u32;
        v233 = v214 as u32;
        v234 = (v232 as u64).wrapping_sub(v233 as u64) as u32;
        v255 = v234 as u64;
        v256 = v255.wrapping_mul(1 as u64 as u64);
        v257 = (0 as u64 as u64).wrapping_add(v256);
        v258 = v227.wrapping_mul(2 as u64 as u64);
        v259 = v257.wrapping_add(v258);
        v260 = v259 as u32;
        v261 = v260 as u64;
        v262 = v261 as u32;
        v263 = v133 as u32;
        v264 = (v262 as u64).wrapping_add(v263 as u64) as u32;
        v286 = v264 as u64;
        v287 = v133 as u32;
        v288 = v221 as u32;
        v289 = (v287 as u64).wrapping_add(v288 as u64) as u32;
        v311 = v289 as u64;
        v312 = v311 as u32;
        v313 = v312 as i32 as u64;
        v314 = v27.wrapping_mul(1 as u64 as u64);
        v315 = (0 as u64 as u64).wrapping_add(v314);
        v316 = v313.wrapping_mul(4 as u64 as u64);
        v317 = v315.wrapping_add(v316);
        v318 = temari_payload_read_sized::<4>(ctx, v317);
        v319 = v318 as u32;
        v320 = v319 as i32 as u64;
        v321 = p1.wrapping_add(3935181 as u64 as u64);
        v322 = v321.wrapping_mul(1 as u64 as u64);
        v323 = (18446744073709551525 as u64 as u64)
            .wrapping_add(v322);
        v324 = v320.wrapping_add(v323);
        v325 = ((v324 < v320) as i32 as u8
            as u64 & 1 as u64) as u8;
        v326 = v320 ^ v323;
        v327 = v326 ^ 18446744073709551615 as u64 as u64;
        v328 = v320 ^ v324;
        v329 = v327 & v328;
        v330 = v329 >> 63 as u64;
        v331 = ((v330 == 0 as u64 as u64) as i32
            as u8 as u64 & 1 as u64)
            as u8;
        v332 = ((v331 as u64 ^ 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        v333 = ((v324 == 0 as u64 as u64) as i32
            as u8 as u64 & 1 as u64)
            as u8;
        v334 = v324 >> 63 as u64;
        v335 = ((v334 == 0 as u64 as u64) as i32
            as u8 as u64 & 1 as u64)
            as u8;
        v336 = ((v335 as u64 ^ 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        v337 = v324 as u8;
        v338 = (v337 as u64 >> 4 as u64) as u8;
        v339 = (v337 as u64 ^ v338 as u64) as u8;
        v340 = (v339 as u64 >> 2 as u64) as u8;
        v341 = (v339 as u64 ^ v340 as u64) as u8;
        v342 = (v341 as u64 >> 1 as u64) as u8;
        v343 = (v341 as u64 ^ v342 as u64) as u8;
        v344 = (v343 as u64 & 1 as u64 as u64) as u8;
        v345 = ((v344 as i32
            == 0 as u64 as u8 as i32)
            as i32 as u8 as u64
            & 1 as u64) as u8;
        v346 = v324.wrapping_sub(p1);
        v347 = (p0 as *mut u8)
            .offset(
                (0 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v347 = v324;
        v349 = (p0 as *mut u8)
            .offset(
                (1 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v349 = v255;
        v351 = (p0 as *mut u8)
            .offset(
                (2 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v351 = v323;
        v353 = (p0 as *mut u8)
            .offset(
                (3 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v353 = v214;
        v355 = (p0 as *mut u8)
            .offset(
                (4 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v355 = v181;
        v357 = (p0 as *mut u8)
            .offset(
                (5 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v357 = v227;
        v359 = (p0 as *mut u8)
            .offset(
                (6 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v359 = v13;
        v361 = (p0 as *mut u8)
            .offset(
                (7 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v361 = v15;
        v363 = (p0 as *mut u8)
            .offset(
                (8 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v363 = v286;
        v365 = (p0 as *mut u8)
            .offset(
                (9 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v365 = v156;
        v367 = (p0 as *mut u8)
            .offset(
                (10 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v367 = v21;
        v369 = (p0 as *mut u8)
            .offset(
                (11 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v369 = v23;
        v371 = (p0 as *mut u8)
            .offset(
                (12 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v371 = v134;
        v373 = (p0 as *mut u8)
            .offset(
                (13 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v373 = v27;
        v375 = (p0 as *mut u8)
            .offset(
                (14 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v375 = v29;
        v377 = (p0 as *mut u8)
            .offset(
                (15 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v377 = v31;
        v379 = v325 as u64;
        v380 = v379 << 0 as u64;
        v381 = 0 as u64 as u64 | v380;
        v382 = 1 as u64 as u64;
        v383 = v382 << 0 as u64;
        v384 = 0 as u64 as u64 | v383;
        v385 = v345 as u64;
        v386 = v385 << 2 as u64;
        v387 = v381 | v386;
        v388 = 1 as u64 as u64;
        v389 = v388 << 2 as u64;
        v390 = v384 | v389;
        v391 = v333 as u64;
        v392 = v391 << 6 as u64;
        v393 = v387 | v392;
        v394 = 1 as u64 as u64;
        v395 = v394 << 6 as u64;
        v396 = v390 | v395;
        v397 = v336 as u64;
        v398 = v397 << 7 as u64;
        v399 = v393 | v398;
        v400 = 1 as u64 as u64;
        v401 = v400 << 7 as u64;
        v402 = v396 | v401;
        v403 = v332 as u64;
        v404 = v403 << 11 as u64;
        v405 = v399 | v404;
        v406 = 1 as u64 as u64;
        v407 = v406 << 11 as u64;
        v408 = v402 | v407;
        v409 = (p0 as *mut u8)
            .offset(
                (16 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v409 = v405;
        v411 = (p0 as *mut u8)
            .offset(
                (17 as u64 as isize * 8 as isize) as isize,
            ) as *mut u64;
        *v411 = v408;
        return v346;
    } else {
        return 9223372036858710951 as u64
    };
}
pub(crate) unsafe fn temari_payload_block_3c0c32(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v153: u8 = 0;
    let mut v154: u64 = 0;
    let mut v155: u64 = 0;
    let mut v156: u64 = 0;
    let mut v157: u64 = 0;
    let mut v158: u64 = 0;
    let mut v159: u64 = 0;
    let mut v160: u64 = 0;
    let mut v161: u64 = 0;
    let mut v162: u32 = 0;
    let mut v163: u64 = 0;
    let mut v164: u32 = 0;
    let mut v165: u64 = 0;
    let mut v166: u64 = 0;
    let mut v167: u64 = 0;
    let mut v168: u64 = 0;
    let mut v169: u64 = 0;
    let mut v170: u64 = 0;
    let mut v171: u32 = 0;
    let mut v172: u64 = 0;
    let mut v173: u64 = 0;
    let mut v174: u64 = 0;
    let mut v175: u64 = 0;
    let mut v176: u64 = 0;
    let mut v177: u8 = 0;
    let mut v178: u64 = 0;
    let mut v179: u64 = 0;
    let mut v180: u64 = 0;
    let mut v181: u64 = 0;
    let mut v182: u64 = 0;
    let mut v183: u8 = 0;
    let mut v184: u8 = 0;
    let mut v185: u8 = 0;
    let mut v186: u64 = 0;
    let mut v187: u8 = 0;
    let mut v188: u8 = 0;
    let mut v189: u8 = 0;
    let mut v190: u8 = 0;
    let mut v191: u8 = 0;
    let mut v192: u8 = 0;
    let mut v193: u8 = 0;
    let mut v194: u8 = 0;
    let mut v195: u8 = 0;
    let mut v196: u8 = 0;
    let mut v197: u8 = 0;
    let mut v198: u64 = 0;
    let mut v199: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v201: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v203: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v205: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v207: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v209: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v211: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v213: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v215: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v217: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v219: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v221: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v223: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v225: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v227: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v229: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v231: u64 = 0;
    let mut v232: u64 = 0;
    let mut v233: u64 = 0;
    let mut v234: u64 = 0;
    let mut v235: u64 = 0;
    let mut v236: u64 = 0;
    let mut v237: u64 = 0;
    let mut v238: u64 = 0;
    let mut v239: u64 = 0;
    let mut v240: u64 = 0;
    let mut v241: u64 = 0;
    let mut v242: u64 = 0;
    let mut v243: u64 = 0;
    let mut v244: u64 = 0;
    let mut v245: u64 = 0;
    let mut v246: u64 = 0;
    let mut v247: u64 = 0;
    let mut v248: u64 = 0;
    let mut v249: u64 = 0;
    let mut v250: u64 = 0;
    let mut v251: u64 = 0;
    let mut v252: u64 = 0;
    let mut v253: u64 = 0;
    let mut v254: u64 = 0;
    let mut v255: u64 = 0;
    let mut v256: u64 = 0;
    let mut v257: u64 = 0;
    let mut v258: u64 = 0;
    let mut v259: u64 = 0;
    let mut v260: u64 = 0;
    let mut v261: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v263: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v144: u8 = 0;
    let mut v145: u8 = 0;
    let mut v146: u64 = 0;
    let mut v147: u64 = 0;
    let mut v148: u64 = 0;
    let mut v149: u64 = 0;
    let mut v150: u8 = 0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((2 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((3 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((5 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v66: u32 = v21 as u32;
    let mut v67: u32 = (0 as u64 as u64)
        .wrapping_sub(v66 as u64) as u32;
    let mut v84: u64 = v67 as u64;
    let mut v85: u32 = v5 as u32;
    let mut v86: u32 = v5 as u32;
    let mut v87: u32 = (v85 as u64 ^ v86 as u64) as u32;
    let mut v101: u64 = v87 as u64;
    let mut v102: u32 = v7 as u32;
    let mut v103: u32 = v7 as u32;
    let mut v104: u32 = (v102 as u64 ^ v103 as u64) as u32;
    let mut v118: u64 = v104 as u64;
    let mut v119: u32 = v9 as u32;
    let mut v120: u32 = v84 as u32;
    let mut v121: u32 = (v119 as u64).wrapping_sub(v120 as u64)
        as u32;
    let mut v129: u8 = ((v121 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v142: u8 = ((1 as u64 as u64
        & 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    if v142 != 0 {
        v144 = ((v129 as u64 ^ 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        v145 = v144;
        v146 = v3 & 18446744073709551360 as u64 as u64;
        v147 = v145 as u64;
        v148 = v147 << 0 as u64;
        v149 = v146 | v148;
        v150 = ((1 as u64 as u64
            & 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        if v150 != 0 {
            v153 = v129;
            v154 = v118 & 18446744073709551360 as u64 as u64;
            v155 = v153 as u64;
            v156 = v155 << 0 as u64;
            v157 = v154 | v156;
            v158 = v17.wrapping_mul(1 as u64 as u64);
            v159 = (0 as u64 as u64).wrapping_add(v158);
            v160 = v157.wrapping_mul(1 as u64 as u64);
            v161 = v159.wrapping_add(v160);
            v162 = v161 as u32;
            v163 = v162 as u64;
            v164 = v163 as u32;
            v165 = v164 as i32 as u64;
            v166 = v27.wrapping_mul(1 as u64 as u64);
            v167 = (0 as u64 as u64).wrapping_add(v166);
            v168 = v165.wrapping_mul(4 as u64 as u64);
            v169 = v167.wrapping_add(v168);
            v170 = temari_payload_read_sized::<4>(ctx, v169);
            v171 = v170 as u32;
            v172 = v171 as i32 as u64;
            v173 = p1.wrapping_add(3935316 as u64 as u64);
            v174 = v173.wrapping_mul(1 as u64 as u64);
            v175 = (18446744073709551582 as u64 as u64)
                .wrapping_add(v174);
            v176 = v172.wrapping_add(v175);
            v177 = ((v176 < v172) as i32 as u8
                as u64 & 1 as u64) as u8;
            v178 = v172 ^ v175;
            v179 = v178 ^ 18446744073709551615 as u64 as u64;
            v180 = v172 ^ v176;
            v181 = v179 & v180;
            v182 = v181 >> 63 as u64;
            v183 = ((v182 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v184 = ((v183 as u64 ^ 1 as u64 as u64)
                as u8 as u64 & 1 as u64)
                as u8;
            v185 = ((v176 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v186 = v176 >> 63 as u64;
            v187 = ((v186 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v188 = ((v187 as u64 ^ 1 as u64 as u64)
                as u8 as u64 & 1 as u64)
                as u8;
            v189 = v176 as u8;
            v190 = (v189 as u64 >> 4 as u64) as u8;
            v191 = (v189 as u64 ^ v190 as u64) as u8;
            v192 = (v191 as u64 >> 2 as u64) as u8;
            v193 = (v191 as u64 ^ v192 as u64) as u8;
            v194 = (v193 as u64 >> 1 as u64) as u8;
            v195 = (v193 as u64 ^ v194 as u64) as u8;
            v196 = (v195 as u64 & 1 as u64 as u64)
                as u8;
            v197 = ((v196 as i32
                == 0 as u64 as u8 as i32)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            v198 = v176.wrapping_sub(p1);
            v199 = (p0 as *mut u8)
                .offset(
                    (0 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v199 = v176;
            v201 = (p0 as *mut u8)
                .offset(
                    (1 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v201 = v149;
            v203 = (p0 as *mut u8)
                .offset(
                    (2 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v203 = v101;
            v205 = (p0 as *mut u8)
                .offset(
                    (3 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v205 = v157;
            v207 = (p0 as *mut u8)
                .offset(
                    (4 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v207 = v175;
            v209 = (p0 as *mut u8)
                .offset(
                    (5 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v209 = v11;
            v211 = (p0 as *mut u8)
                .offset(
                    (6 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v211 = v13;
            v213 = (p0 as *mut u8)
                .offset(
                    (7 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v213 = v15;
            v215 = (p0 as *mut u8)
                .offset(
                    (8 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v215 = v17;
            v217 = (p0 as *mut u8)
                .offset(
                    (9 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v217 = v19;
            v219 = (p0 as *mut u8)
                .offset(
                    (10 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v219 = v84;
            v221 = (p0 as *mut u8)
                .offset(
                    (11 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v221 = v23;
            v223 = (p0 as *mut u8)
                .offset(
                    (12 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v223 = v25;
            v225 = (p0 as *mut u8)
                .offset(
                    (13 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v225 = v27;
            v227 = (p0 as *mut u8)
                .offset(
                    (14 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v227 = v29;
            v229 = (p0 as *mut u8)
                .offset(
                    (15 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v229 = v31;
            v231 = v177 as u64;
            v232 = v231 << 0 as u64;
            v233 = 0 as u64 as u64 | v232;
            v234 = 1 as u64 as u64;
            v235 = v234 << 0 as u64;
            v236 = 0 as u64 as u64 | v235;
            v237 = v197 as u64;
            v238 = v237 << 2 as u64;
            v239 = v233 | v238;
            v240 = 1 as u64 as u64;
            v241 = v240 << 2 as u64;
            v242 = v236 | v241;
            v243 = v185 as u64;
            v244 = v243 << 6 as u64;
            v245 = v239 | v244;
            v246 = 1 as u64 as u64;
            v247 = v246 << 6 as u64;
            v248 = v242 | v247;
            v249 = v188 as u64;
            v250 = v249 << 7 as u64;
            v251 = v245 | v250;
            v252 = 1 as u64 as u64;
            v253 = v252 << 7 as u64;
            v254 = v248 | v253;
            v255 = v184 as u64;
            v256 = v255 << 11 as u64;
            v257 = v251 | v256;
            v258 = 1 as u64 as u64;
            v259 = v258 << 11 as u64;
            v260 = v254 | v259;
            v261 = (p0 as *mut u8)
                .offset(
                    (16 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v261 = v257;
            v263 = (p0 as *mut u8)
                .offset(
                    (17 as u64 as isize * 8 as isize)
                        as isize,
                ) as *mut u64;
            *v263 = v260;
            return v198;
        } else {
            return 9223372036858711103 as u64
        }
    } else {
        return 9223372036858711100 as u64
    };
}
pub(crate) unsafe fn temari_payload_block_3c0c5c(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((2 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((3 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v66: u8 = v3 as u8;
    let mut v67: u64 = v5
        & 18446744073709551360 as u64 as u64;
    let mut v68: u64 = v66 as u64;
    let mut v69: u64 = v68 << 0 as u64;
    let mut v70: u64 = v67 | v69;
    let mut v71: u32 = v7 as u32;
    let mut v72: u32 = v70 as u32;
    let mut v73: u32 = (v71 as u64).wrapping_add(v72 as u64) as u32;
    let mut v95: u64 = v73 as u64;
    let mut v96: u32 = v95 as u32;
    let mut v97: u64 = v96 as i32 as u64;
    let mut v98: u64 = 4294967000 as u64 as i32
        as u64;
    let mut v99: u64 = v97.wrapping_mul(v98);
    let mut v100: u32 = v99 as u32;
    let mut v103: u64 = v100 as u64;
    let mut v104: u32 = v17 as u32;
    let mut v105: u32 = v103 as u32;
    let mut v106: u32 = (v104 as u64).wrapping_add(v105 as u64)
        as u32;
    let mut v128: u64 = v106 as u64;
    let mut v129: u64 = v128
        .wrapping_mul(1 as u64 as u64);
    let mut v130: u64 = (293 as u64 as u64)
        .wrapping_add(v129);
    let mut v131: u32 = v130 as u32;
    let mut v132: u64 = v131 as u64;
    let mut v133: u32 = v132 as u32;
    let mut v134: u64 = v133 as i32 as u64;
    let mut v135: u64 = v27.wrapping_mul(1 as u64 as u64);
    let mut v136: u64 = (0 as u64 as u64)
        .wrapping_add(v135);
    let mut v137: u64 = v134
        .wrapping_mul(4 as u64 as u64);
    let mut v138: u64 = v136.wrapping_add(v137);
    let mut v139: u64 = temari_payload_read_sized::<4>(ctx, v138);
    let mut v140: u32 = v139 as u32;
    let mut v141: u64 = v140 as i32 as u64;
    let mut v142: u64 = p1
        .wrapping_add(3935358 as u64 as u64);
    let mut v143: u64 = v142
        .wrapping_mul(1 as u64 as u64);
    let mut v144: u64 = (18446744073709551582 as u64
        as u64)
        .wrapping_add(v143);
    let mut v145: u64 = v141.wrapping_add(v144);
    let mut v146: u8 = ((v145 < v141) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v147: u64 = v141 ^ v144;
    let mut v148: u64 = v147
        ^ 18446744073709551615 as u64 as u64;
    let mut v149: u64 = v141 ^ v145;
    let mut v150: u64 = v148 & v149;
    let mut v151: u64 = v150 >> 63 as u64;
    let mut v152: u8 = ((v151 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v153: u8 = ((v152 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v154: u8 = ((v145 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v155: u64 = v145 >> 63 as u64;
    let mut v156: u8 = ((v155 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v157: u8 = ((v156 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v158: u8 = v145 as u8;
    let mut v159: u8 = (v158 as u64 >> 4 as u64)
        as u8;
    let mut v160: u8 = (v158 as u64 ^ v159 as u64) as u8;
    let mut v161: u8 = (v160 as u64 >> 2 as u64)
        as u8;
    let mut v162: u8 = (v160 as u64 ^ v161 as u64) as u8;
    let mut v163: u8 = (v162 as u64 >> 1 as u64)
        as u8;
    let mut v164: u8 = (v162 as u64 ^ v163 as u64) as u8;
    let mut v165: u8 = (v164 as u64
        & 1 as u64 as u64) as u8;
    let mut v166: u8 = ((v165 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v167: u64 = v13.wrapping_mul(1 as u64 as u64);
    let mut v168: u64 = (18446744073709551552 as u64
        as u64)
        .wrapping_add(v167);
    let mut v169: u64 = temari_payload_read_sized::<8>(ctx, v168);
    let mut v170: u64 = p1
        .wrapping_add(3935392 as u64 as u64);
    let mut v171: u64 = v170
        .wrapping_mul(1 as u64 as u64);
    let mut v172: u64 = (16 as u64 as u64)
        .wrapping_add(v171);
    let mut v173: u64 = v145.wrapping_sub(p1);
    let mut v174: *mut u64 = (p0 as *mut u8)
        .offset((0 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v174 = v145;
    let mut v176: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v176 = 5635791736942221610 as u64 as u64;
    let mut v178: *mut u64 = (p0 as *mut u8)
        .offset((2 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v178 = v144;
    let mut v180: *mut u64 = (p0 as *mut u8)
        .offset((3 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v180 = v95;
    let mut v182: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v182 = 4294967296 as u64 as u64;
    let mut v184: *mut u64 = (p0 as *mut u8)
        .offset((5 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v184 = v169;
    let mut v186: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v186 = v13;
    let mut v188: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v188 = v15;
    let mut v190: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v190 = v128;
    let mut v192: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v192 = v19;
    let mut v194: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v194 = v172;
    let mut v196: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v196 = v23;
    let mut v198: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v198 = v25;
    let mut v200: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v200 = v27;
    let mut v202: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v202 = v29;
    let mut v204: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v204 = v31;
    let mut v206: u64 = v146 as u64;
    let mut v207: u64 = v206 << 0 as u64;
    let mut v208: u64 = 0 as u64 as u64 | v207;
    let mut v209: u64 = 1 as u64 as u64;
    let mut v210: u64 = v209 << 0 as u64;
    let mut v211: u64 = 0 as u64 as u64 | v210;
    let mut v212: u64 = v166 as u64;
    let mut v213: u64 = v212 << 2 as u64;
    let mut v214: u64 = v208 | v213;
    let mut v215: u64 = 1 as u64 as u64;
    let mut v216: u64 = v215 << 2 as u64;
    let mut v217: u64 = v211 | v216;
    let mut v218: u64 = v154 as u64;
    let mut v219: u64 = v218 << 6 as u64;
    let mut v220: u64 = v214 | v219;
    let mut v221: u64 = 1 as u64 as u64;
    let mut v222: u64 = v221 << 6 as u64;
    let mut v223: u64 = v217 | v222;
    let mut v224: u64 = v157 as u64;
    let mut v225: u64 = v224 << 7 as u64;
    let mut v226: u64 = v220 | v225;
    let mut v227: u64 = 1 as u64 as u64;
    let mut v228: u64 = v227 << 7 as u64;
    let mut v229: u64 = v223 | v228;
    let mut v230: u64 = v153 as u64;
    let mut v231: u64 = v230 << 11 as u64;
    let mut v232: u64 = v226 | v231;
    let mut v233: u64 = 1 as u64 as u64;
    let mut v234: u64 = v233 << 11 as u64;
    let mut v235: u64 = v229 | v234;
    let mut v236: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v236 = v232;
    let mut v238: *mut u64 = (p0 as *mut u8)
        .offset((17 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v238 = v235;
    return v173;
}
pub(crate) unsafe fn temari_payload_block_3c0cb0(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v238: u8 = 0;
    let mut v239: u64 = 0;
    let mut v240: u64 = 0;
    let mut v241: u64 = 0;
    let mut v242: u64 = 0;
    let mut v243: u64 = 0;
    let mut v265: u64 = 0;
    let mut v266: u64 = 0;
    let mut v267: u64 = 0;
    let mut v268: u64 = 0;
    let mut v269: u64 = 0;
    let mut v270: u64 = 0;
    let mut v271: u64 = 0;
    let mut v272: u64 = 0;
    let mut v273: u64 = 0;
    let mut v274: u8 = 0;
    let mut v275: u32 = 0;
    let mut v276: u64 = 0;
    let mut v277: u64 = 0;
    let mut v299: u8 = 0;
    let mut v300: u64 = 0;
    let mut v301: u64 = 0;
    let mut v302: u64 = 0;
    let mut v303: u64 = 0;
    let mut v304: u64 = 0;
    let mut v306: u64 = 0;
    let mut v307: u64 = 0;
    let mut v308: u64 = 0;
    let mut v309: u64 = 0;
    let mut v310: u32 = 0;
    let mut v311: u64 = 0;
    let mut v312: u32 = 0;
    let mut v313: u32 = 0;
    let mut v335: u64 = 0;
    let mut v336: u32 = 0;
    let mut v337: u64 = 0;
    let mut v338: u64 = 0;
    let mut v339: u64 = 0;
    let mut v340: u64 = 0;
    let mut v341: u64 = 0;
    let mut v342: u64 = 0;
    let mut v343: u32 = 0;
    let mut v344: u64 = 0;
    let mut v345: u64 = 0;
    let mut v346: u8 = 0;
    let mut v347: u64 = 0;
    let mut v348: u64 = 0;
    let mut v349: u64 = 0;
    let mut v350: u64 = 0;
    let mut v351: u64 = 0;
    let mut v352: u8 = 0;
    let mut v353: u8 = 0;
    let mut v354: u8 = 0;
    let mut v355: u64 = 0;
    let mut v356: u8 = 0;
    let mut v357: u8 = 0;
    let mut v358: u8 = 0;
    let mut v359: u8 = 0;
    let mut v360: u8 = 0;
    let mut v361: u8 = 0;
    let mut v362: u8 = 0;
    let mut v363: u8 = 0;
    let mut v364: u8 = 0;
    let mut v365: u8 = 0;
    let mut v366: u8 = 0;
    let mut v367: u64 = 0;
    let mut v368: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v370: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v372: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v374: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v376: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v378: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v380: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v382: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v384: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v386: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v388: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v390: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v392: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v394: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v396: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v398: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v400: u64 = 0;
    let mut v401: u64 = 0;
    let mut v402: u64 = 0;
    let mut v403: u64 = 0;
    let mut v404: u64 = 0;
    let mut v405: u64 = 0;
    let mut v406: u64 = 0;
    let mut v407: u64 = 0;
    let mut v408: u64 = 0;
    let mut v409: u64 = 0;
    let mut v410: u64 = 0;
    let mut v411: u64 = 0;
    let mut v412: u64 = 0;
    let mut v413: u64 = 0;
    let mut v414: u64 = 0;
    let mut v415: u64 = 0;
    let mut v416: u64 = 0;
    let mut v417: u64 = 0;
    let mut v418: u64 = 0;
    let mut v419: u64 = 0;
    let mut v420: u64 = 0;
    let mut v421: u64 = 0;
    let mut v422: u64 = 0;
    let mut v423: u64 = 0;
    let mut v424: u64 = 0;
    let mut v425: u64 = 0;
    let mut v426: u64 = 0;
    let mut v427: u64 = 0;
    let mut v428: u64 = 0;
    let mut v429: u64 = 0;
    let mut v430: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v432: *mut u64 = ::core::ptr::null_mut::<u64>();
    let mut v234: u64 = 0;
    let mut v235: u8 = 0;
    let mut v99: u64 = 0;
    let mut v100: u64 = 0;
    let mut v122: u64 = 0;
    let mut v123: u64 = 0;
    let mut v124: u64 = 0;
    let mut v125: u64 = 0;
    let mut v126: u64 = 0;
    let mut v127: u64 = 0;
    let mut v128: u64 = 0;
    let mut v129: u64 = 0;
    let mut v130: u64 = 0;
    let mut v131: u8 = 0;
    let mut v132: u32 = 0;
    let mut v133: u64 = 0;
    let mut v134: u64 = 0;
    let mut v156: u8 = 0;
    let mut v157: u64 = 0;
    let mut v158: u64 = 0;
    let mut v159: u64 = 0;
    let mut v160: u64 = 0;
    let mut v161: u64 = 0;
    let mut v163: u32 = 0;
    let mut v164: u32 = 0;
    let mut v186: u64 = 0;
    let mut v187: u64 = 0;
    let mut v188: u64 = 0;
    let mut v189: u64 = 0;
    let mut v190: u64 = 0;
    let mut v191: u32 = 0;
    let mut v192: u32 = 0;
    let mut v193: u32 = 0;
    let mut v207: u64 = 0;
    let mut v208: u32 = 0;
    let mut v209: u32 = 0;
    let mut v210: u8 = 0;
    let mut v217: u8 = 0;
    let mut v230: u64 = 0;
    let mut v231: u8 = 0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((5 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v66: u64 = v23.wrapping_mul(1 as u64 as u64);
    let mut v67: u64 = (18446744073709551615 as u64
        as u64)
        .wrapping_add(v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u64 = v68 as u64;
    let mut v70: u64 = v69.wrapping_mul(1 as u64 as u64);
    let mut v71: u64 = (0 as u64 as u64)
        .wrapping_add(v70);
    let mut v72: u64 = v3.wrapping_mul(1 as u64 as u64);
    let mut v73: u64 = v71.wrapping_add(v72);
    let mut v74: u32 = v69 as u32;
    let mut v76: u8 = ((v74 < 1444339397 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v96: u64 = 0 as u64 as u64;
    let mut v97: u8 = ((1 as u64 as u64
        & 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    if v97 != 0 {
        v99 = if v76 as i32 != 0 { v9 } else { v96 };
        v100 = v99.wrapping_add(v73);
        v122 = v100.wrapping_mul(1 as u64 as u64);
        v123 = (0 as u64 as u64).wrapping_add(v122);
        v124 = v25.wrapping_mul(1 as u64 as u64);
        v125 = v123.wrapping_add(v124);
        v126 = v11.wrapping_mul(1 as u64 as u64);
        v127 = (0 as u64 as u64).wrapping_add(v126);
        v128 = v125.wrapping_mul(1 as u64 as u64);
        v129 = v127.wrapping_add(v128);
        v130 = temari_payload_read_sized::<1>(ctx, v129);
        v131 = v130 as u8;
        v132 = v131 as u32;
        v133 = v132 as u64;
        v134 = v100.wrapping_add(v19);
        v156 = v133 as u8;
        v157 = v29.wrapping_mul(1 as u64 as u64);
        v158 = (0 as u64 as u64).wrapping_add(v157);
        v159 = v134.wrapping_mul(1 as u64 as u64);
        v160 = v158.wrapping_add(v159);
        v161 = v156 as u64;
        temari_payload_write_sized::<1>(ctx, v160, v161);
        v163 = v23 as u32;
        v164 = (v163 as u64)
            .wrapping_add(4294967294 as u64 as u64)
            as u32;
        v186 = v164 as u64;
        v187 = v186.wrapping_mul(1 as u64 as u64);
        v188 = (0 as u64 as u64).wrapping_add(v187);
        v189 = v3.wrapping_mul(1 as u64 as u64);
        v190 = v188.wrapping_add(v189);
        v191 = v133 as u32;
        v192 = v133 as u32;
        v193 = (v191 as u64 ^ v192 as u64) as u32;
        v207 = v193 as u64;
        v208 = v186 as u32;
        v209 = (v208 as u64)
            .wrapping_sub(1444339397 as u64 as u64)
            as u32;
        v210 = ((v208 < 1444339397 as u64 as u32)
            as i32 as u8 as u64
            & 1 as u64) as u8;
        v217 = ((v209 == 0 as u64 as u32) as i32
            as u8 as u64 & 1 as u64)
            as u8;
        v230 = 0 as u64 as u64;
        v231 = ((1 as u64 as u64
            & 1 as u64 as u64) as u8
            as u64 & 1 as u64) as u8;
        if v231 != 0 {
            v234 = if v210 as i32 != 0 { v9 } else { v230 };
            v235 = ((1 as u64 as u64
                & 1 as u64 as u64) as u8
                as u64 & 1 as u64) as u8;
            if v235 != 0 {
                v238 = v217;
                v239 = v207
                    & 18446744073709551360 as u64 as u64;
                v240 = v238 as u64;
                v241 = v240 << 0 as u64;
                v242 = v239 | v241;
                v243 = v234.wrapping_add(v190);
                v265 = v243.wrapping_mul(1 as u64 as u64);
                v266 = (0 as u64 as u64).wrapping_add(v265);
                v267 = v25.wrapping_mul(1 as u64 as u64);
                v268 = v266.wrapping_add(v267);
                v269 = v11.wrapping_mul(1 as u64 as u64);
                v270 = (0 as u64 as u64).wrapping_add(v269);
                v271 = v268.wrapping_mul(1 as u64 as u64);
                v272 = v270.wrapping_add(v271);
                v273 = temari_payload_read_sized::<1>(ctx, v272);
                v274 = v273 as u8;
                v275 = v274 as u32;
                v276 = v275 as u64;
                v277 = v243.wrapping_add(v19);
                v299 = v276 as u8;
                v300 = v29.wrapping_mul(1 as u64 as u64);
                v301 = (0 as u64 as u64).wrapping_add(v300);
                v302 = v277.wrapping_mul(1 as u64 as u64);
                v303 = v301.wrapping_add(v302);
                v304 = v299 as u64;
                temari_payload_write_sized::<1>(ctx, v303, v304);
                v306 = v17.wrapping_mul(1 as u64 as u64);
                v307 = (0 as u64 as u64).wrapping_add(v306);
                v308 = v242.wrapping_mul(1 as u64 as u64);
                v309 = v307.wrapping_add(v308);
                v310 = v309 as u32;
                v311 = v310 as u64;
                v312 = v311 as u32;
                v313 = (v312 as u64)
                    .wrapping_add(291 as u64 as u64)
                    as u32;
                v335 = v313 as u64;
                v336 = v335 as u32;
                v337 = v336 as i32 as u64;
                v338 = v27.wrapping_mul(1 as u64 as u64);
                v339 = (0 as u64 as u64).wrapping_add(v338);
                v340 = v337.wrapping_mul(4 as u64 as u64);
                v341 = v339.wrapping_add(v340);
                v342 = temari_payload_read_sized::<4>(ctx, v341);
                v343 = v342 as u32;
                v344 = v343 as i32 as u64;
                v345 = v344.wrapping_add(v21);
                v346 = ((v345 < v344) as i32 as u8
                    as u64 & 1 as u64)
                    as u8;
                v347 = v344 ^ v21;
                v348 = v347
                    ^ 18446744073709551615 as u64 as u64;
                v349 = v344 ^ v345;
                v350 = v348 & v349;
                v351 = v350 >> 63 as u64;
                v352 = ((v351 == 0 as u64 as u64)
                    as i32 as u8 as u64
                    & 1 as u64) as u8;
                v353 = ((v352 as u64 ^ 1 as u64 as u64)
                    as u8 as u64
                    & 1 as u64) as u8;
                v354 = ((v345 == 0 as u64 as u64)
                    as i32 as u8 as u64
                    & 1 as u64) as u8;
                v355 = v345 >> 63 as u64;
                v356 = ((v355 == 0 as u64 as u64)
                    as i32 as u8 as u64
                    & 1 as u64) as u8;
                v357 = ((v356 as u64 ^ 1 as u64 as u64)
                    as u8 as u64
                    & 1 as u64) as u8;
                v358 = v345 as u8;
                v359 = (v358 as u64 >> 4 as u64) as u8;
                v360 = (v358 as u64 ^ v359 as u64) as u8;
                v361 = (v360 as u64 >> 2 as u64) as u8;
                v362 = (v360 as u64 ^ v361 as u64) as u8;
                v363 = (v362 as u64 >> 1 as u64) as u8;
                v364 = (v362 as u64 ^ v363 as u64) as u8;
                v365 = (v364 as u64 & 1 as u64 as u64)
                    as u8;
                v366 = ((v365 as i32
                    == 0 as u64 as u8 as i32)
                    as i32 as u8 as u64
                    & 1 as u64) as u8;
                v367 = v345.wrapping_sub(p1);
                v368 = (p0 as *mut u8)
                    .offset(
                        (0 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v368 = v345;
                v370 = (p0 as *mut u8)
                    .offset(
                        (1 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v370 = v3;
                v372 = (p0 as *mut u8)
                    .offset(
                        (2 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v372 = v242;
                v374 = (p0 as *mut u8)
                    .offset(
                        (3 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v374 = v277;
                v376 = (p0 as *mut u8)
                    .offset(
                        (4 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v376 = v9;
                v378 = (p0 as *mut u8)
                    .offset(
                        (5 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v378 = v11;
                v380 = (p0 as *mut u8)
                    .offset(
                        (6 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v380 = v13;
                v382 = (p0 as *mut u8)
                    .offset(
                        (7 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v382 = v15;
                v384 = (p0 as *mut u8)
                    .offset(
                        (8 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v384 = v17;
                v386 = (p0 as *mut u8)
                    .offset(
                        (9 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v386 = v19;
                v388 = (p0 as *mut u8)
                    .offset(
                        (10 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v388 = v21;
                v390 = (p0 as *mut u8)
                    .offset(
                        (11 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v390 = v186;
                v392 = (p0 as *mut u8)
                    .offset(
                        (12 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v392 = v25;
                v394 = (p0 as *mut u8)
                    .offset(
                        (13 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v394 = v27;
                v396 = (p0 as *mut u8)
                    .offset(
                        (14 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v396 = v29;
                v398 = (p0 as *mut u8)
                    .offset(
                        (15 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v398 = v31;
                v400 = v346 as u64;
                v401 = v400 << 0 as u64;
                v402 = 0 as u64 as u64 | v401;
                v403 = 1 as u64 as u64;
                v404 = v403 << 0 as u64;
                v405 = 0 as u64 as u64 | v404;
                v406 = v366 as u64;
                v407 = v406 << 2 as u64;
                v408 = v402 | v407;
                v409 = 1 as u64 as u64;
                v410 = v409 << 2 as u64;
                v411 = v405 | v410;
                v412 = v354 as u64;
                v413 = v412 << 6 as u64;
                v414 = v408 | v413;
                v415 = 1 as u64 as u64;
                v416 = v415 << 6 as u64;
                v417 = v411 | v416;
                v418 = v357 as u64;
                v419 = v418 << 7 as u64;
                v420 = v414 | v419;
                v421 = 1 as u64 as u64;
                v422 = v421 << 7 as u64;
                v423 = v417 | v422;
                v424 = v353 as u64;
                v425 = v424 << 11 as u64;
                v426 = v420 | v425;
                v427 = 1 as u64 as u64;
                v428 = v427 << 11 as u64;
                v429 = v423 | v428;
                v430 = (p0 as *mut u8)
                    .offset(
                        (16 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v430 = v426;
                v432 = (p0 as *mut u8)
                    .offset(
                        (17 as u64 as isize * 8 as isize)
                            as isize,
                    ) as *mut u64;
                *v432 = v429;
                return v367;
            } else {
                return 9223372036858711282 as u64
            }
        } else {
            return 9223372036858711278 as u64
        }
    } else {
        return 9223372036858711234 as u64
    };
}
pub(crate) unsafe fn temari_payload_block_3c0d1f(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((3 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((5 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v66: u32 = v17 as u32;
    let mut v67: u32 = (v66 as u64)
        .wrapping_add(298 as u64 as u64) as u32;
    let mut v89: u64 = v67 as u64;
    let mut v90: u32 = v89 as u32;
    let mut v91: u64 = v90 as i32 as u64;
    let mut v92: u64 = v27.wrapping_mul(1 as u64 as u64);
    let mut v93: u64 = (0 as u64 as u64)
        .wrapping_add(v92);
    let mut v94: u64 = v91.wrapping_mul(4 as u64 as u64);
    let mut v95: u64 = v93.wrapping_add(v94);
    let mut v96: u64 = temari_payload_read_sized::<4>(ctx, v95);
    let mut v97: u32 = v96 as u32;
    let mut v98: u64 = v97 as i32 as u64;
    let mut v99: u64 = p1
        .wrapping_add(3935541 as u64 as u64);
    let mut v100: u64 = v99.wrapping_mul(1 as u64 as u64);
    let mut v101: u64 = (18446744073709551594 as u64
        as u64)
        .wrapping_add(v100);
    let mut v102: u64 = v98.wrapping_add(v101);
    let mut v103: u8 = ((v102 < v98) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v104: u64 = v98 ^ v101;
    let mut v105: u64 = v104
        ^ 18446744073709551615 as u64 as u64;
    let mut v106: u64 = v98 ^ v102;
    let mut v107: u64 = v105 & v106;
    let mut v108: u64 = v107 >> 63 as u64;
    let mut v109: u8 = ((v108 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v110: u8 = ((v109 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v111: u8 = ((v102 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v112: u64 = v102 >> 63 as u64;
    let mut v113: u8 = ((v112 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v114: u8 = ((v113 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v115: u8 = v102 as u8;
    let mut v116: u8 = (v115 as u64 >> 4 as u64)
        as u8;
    let mut v117: u8 = (v115 as u64 ^ v116 as u64) as u8;
    let mut v118: u8 = (v117 as u64 >> 2 as u64)
        as u8;
    let mut v119: u8 = (v117 as u64 ^ v118 as u64) as u8;
    let mut v120: u8 = (v119 as u64 >> 1 as u64)
        as u8;
    let mut v121: u8 = (v119 as u64 ^ v120 as u64) as u8;
    let mut v122: u8 = (v121 as u64
        & 1 as u64 as u64) as u8;
    let mut v123: u8 = ((v122 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v124: u64 = v102.wrapping_sub(p1);
    let mut v125: *mut u64 = (p0 as *mut u8)
        .offset((0 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v125 = v102;
    let mut v127: *mut u64 = (p0 as *mut u8)
        .offset((1 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v127 = v3;
    let mut v129: *mut u64 = (p0 as *mut u8)
        .offset((2 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v129 = v101;
    let mut v131: *mut u64 = (p0 as *mut u8)
        .offset((3 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v131 = v7;
    let mut v133: *mut u64 = (p0 as *mut u8)
        .offset((4 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v133 = v9;
    let mut v135: *mut u64 = (p0 as *mut u8)
        .offset((5 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v135 = v11;
    let mut v137: *mut u64 = (p0 as *mut u8)
        .offset((6 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v137 = v13;
    let mut v139: *mut u64 = (p0 as *mut u8)
        .offset((7 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v139 = v15;
    let mut v141: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v141 = v89;
    let mut v143: *mut u64 = (p0 as *mut u8)
        .offset((9 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v143 = v19;
    let mut v145: *mut u64 = (p0 as *mut u8)
        .offset((10 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v145 = v21;
    let mut v147: *mut u64 = (p0 as *mut u8)
        .offset((11 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v147 = v23;
    let mut v149: *mut u64 = (p0 as *mut u8)
        .offset((12 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v149 = v25;
    let mut v151: *mut u64 = (p0 as *mut u8)
        .offset((13 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v151 = v27;
    let mut v153: *mut u64 = (p0 as *mut u8)
        .offset((14 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v153 = v29;
    let mut v155: *mut u64 = (p0 as *mut u8)
        .offset((15 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v155 = v31;
    let mut v157: u64 = v103 as u64;
    let mut v158: u64 = v157 << 0 as u64;
    let mut v159: u64 = 0 as u64 as u64 | v158;
    let mut v160: u64 = 1 as u64 as u64;
    let mut v161: u64 = v160 << 0 as u64;
    let mut v162: u64 = 0 as u64 as u64 | v161;
    let mut v163: u64 = v123 as u64;
    let mut v164: u64 = v163 << 2 as u64;
    let mut v165: u64 = v159 | v164;
    let mut v166: u64 = 1 as u64 as u64;
    let mut v167: u64 = v166 << 2 as u64;
    let mut v168: u64 = v162 | v167;
    let mut v169: u64 = v111 as u64;
    let mut v170: u64 = v169 << 6 as u64;
    let mut v171: u64 = v165 | v170;
    let mut v172: u64 = 1 as u64 as u64;
    let mut v173: u64 = v172 << 6 as u64;
    let mut v174: u64 = v168 | v173;
    let mut v175: u64 = v114 as u64;
    let mut v176: u64 = v175 << 7 as u64;
    let mut v177: u64 = v171 | v176;
    let mut v178: u64 = 1 as u64 as u64;
    let mut v179: u64 = v178 << 7 as u64;
    let mut v180: u64 = v174 | v179;
    let mut v181: u64 = v110 as u64;
    let mut v182: u64 = v181 << 11 as u64;
    let mut v183: u64 = v177 | v182;
    let mut v184: u64 = 1 as u64 as u64;
    let mut v185: u64 = v184 << 11 as u64;
    let mut v186: u64 = v180 | v185;
    let mut v187: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v187 = v183;
    let mut v189: *mut u64 = (p0 as *mut u8)
        .offset((17 as u64 as isize * 8 as isize) as isize)
        as *mut u64;
    *v189 = v186;
    return v124;
}

