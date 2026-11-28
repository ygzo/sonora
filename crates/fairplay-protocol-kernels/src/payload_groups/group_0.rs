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

pub(crate) unsafe fn temari_payload_block_dc7d0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: u64 = v10
        .wrapping_add(18446744073709551608 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v8);
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551600 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v25);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551592 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v32, v23);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709551584 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v34, v19);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709551576 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v36, v1);
    let mut v38: u32 = v6 as u32;
    let mut v39: u32 = (v38 as u64
        ^ 1848994689 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64)
        .wrapping_mul(1893655417 as u64 as u64) as u32;
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v6);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = (v40 as u64).wrapping_add(v42 as u64) as u32;
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v6.wrapping_add(8 as u64 as u64);
    let mut v46: u64 = temari_payload_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46.wrapping_add(8 as u64 as u64);
    let mut v48: u64 = temari_payload_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v46.wrapping_add(16 as u64 as u64);
    let mut v50: u64 = temari_payload_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v46.wrapping_add(24 as u64 as u64);
    let mut v52: u64 = temari_payload_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v43 as i32 as u64;
    let mut v54: u64 = p1
        .wrapping_add(78024 as u64 as u64);
    let mut v55: u64 = v53 << 2 as u64;
    let mut v56: u64 = v55.wrapping_add(v54);
    let mut v57: u64 = temari_payload_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = p1
        .wrapping_add(903165 as u64 as u64);
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u8 = ((v61 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = (18446744073708648450 as u64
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
    let mut v75: u64 = v61.wrapping_sub(p1);
    *p0 = v44;
    *v0 = v6;
    *v2 = v46;
    *v3 = v61;
    *v4 = v59;
    *v5 = v52;
    *v7 = v28;
    *v9 = v36;
    *v11 = v48;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v50;
    *v24 = v54;
    let mut v92: u8 = ((v74 as u64) << 2 as u64)
        as u8;
    let mut v93: u8 = (v92 as u64 & 4 as u64 as u64)
        as u8;
    let mut v94: u8 = v62;
    let mut v95: u8 = (v93 as u64 | v94 as u64) as u8;
    let mut v96: u8 = (v95 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = (if v67 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v99: u64 = v61 >> 56 as u64;
    let mut v100: u64 = v99 & 128 as u64 as u64;
    let mut v101: u64 = v66 >> 52 as u64;
    let mut v102: u64 = v101 & 2048 as u64 as u64;
    let mut v103: u64 = v100 | v98;
    let mut v104: u64 = v103 | v102;
    let mut v105: u64 = v104 | v97;
    *v26 = v105;
    *v27 = 2245 as u64 as u64;
    return v75;
}
pub(crate) unsafe fn temari_payload_block_dc818(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v32: u64 = temari_payload_read_sized::<4>(ctx, v4);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = v33
        .wrapping_add(18446732932564385792 as u64 as u64);
    let mut v35: u64 = (v34 as i64 >> 32 as u64)
        as u64;
    let mut v36: u64 = p1
        .wrapping_add(903192 as u64 as u64);
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u8 = ((v37 < v36) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u64 = (18446744073708648423 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v40: u64 = v39 ^ v35;
    let mut v41: u64 = v37 ^ v36;
    let mut v42: u64 = v41 & v40;
    let mut v43: u8 = ((v37 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v44: u8 = v37 as u8;
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = (v45 as u64 ^ v44 as u64) as u8;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = (v47 as u64 ^ v46 as u64) as u8;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = (v49 as u64 ^ v48 as u64) as u8;
    let mut v51: u64 = v37.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v35;
    *v5 = v37;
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
    let mut v68: u8 = ((v50 as u64) << 2 as u64)
        as u8;
    let mut v69: u8 = (v68 as u64 & 4 as u64 as u64)
        as u8;
    let mut v70: u8 = v38;
    let mut v71: u8 = (v69 as u64 | v70 as u64) as u8;
    let mut v72: u8 = (v71 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v73: u64 = v72 as u64;
    let mut v74: u64 = (if v43 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v75: u64 = v37 >> 56 as u64;
    let mut v76: u64 = v75 & 128 as u64 as u64;
    let mut v77: u64 = v42 >> 52 as u64;
    let mut v78: u64 = v77 & 2048 as u64 as u64;
    let mut v79: u64 = v76 | v74;
    let mut v80: u64 = v79 | v78;
    let mut v81: u64 = v80 | v73;
    *v30 = v81;
    *v31 = 2245 as u64 as u64;
    return v51;
}
pub(crate) unsafe fn temari_payload_block_dc831(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v31: u64 = 0;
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
    let mut v23: u64 = v0 << 32 as u64;
    let mut v24: u64 = v23
        .wrapping_add(1799591297024 as u64 as u64);
    let mut v25: u64 = p1
        .wrapping_add(6880032 as u64 as u64);
    let mut v26: u64 = (v24 as i64 >> 29 as u64)
        as u64;
    let mut v27: u64 = v26.wrapping_add(v25);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u8 = ((v10 == 24 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    if v29 != 0 {
        let mut v33: u64 = v28
            .wrapping_add(18446744072170029841 as u64 as u64);
        let mut v34: u64 = v0
            .wrapping_add(1 as u64 as u64);
        let mut v35: u64 = v34 & 4294967295 as u64 as u64;
        let mut v36: *mut u64 = (p0 as *mut u8)
            .offset(
                (128 as u64 as isize * 1 as isize) as isize,
            ) as *mut u64;
        let mut v37: *mut u64 = (p0 as *mut u8)
            .offset(
                (96 as u64 as isize * 1 as isize) as isize,
            ) as *mut u64;
        let mut v38: *mut u64 = (p0 as *mut u8)
            .offset(
                (40 as u64 as isize * 1 as isize) as isize,
            ) as *mut u64;
        let mut v39: *mut u64 = (p0 as *mut u8)
            .offset(
                (24 as u64 as isize * 1 as isize) as isize,
            ) as *mut u64;
        let mut v40: *mut u64 = (p0 as *mut u8)
            .offset(
                (16 as u64 as isize * 1 as isize) as isize,
            ) as *mut u64;
        *p0 = p4;
        *v1 = v2;
        *v40 = v25;
        *v39 = v33;
        *v3 = v4;
        *v38 = 24 as u64 as u64;
        *v5 = v6;
        *v7 = v8;
        *v9 = 24 as u64 as u64;
        *v11 = v12;
        *v13 = v14;
        *v15 = v16;
        *v37 = v35;
        *v17 = v18;
        *v19 = v20;
        *v21 = v22;
        memset(
            v36 as *mut ::core::ffi::c_void,
            0 as u64 as i32,
            16 as u64 as usize,
        );
        v31 = 903251 as u64 as u64;
    } else {
        v31 = 9223372036855679057 as u64 as u64;
    }
    return v31;
}
pub(crate) unsafe fn temari_payload_block_dc853(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v31: u64 = v23 << 32 as u64;
    let mut v32: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v28.wrapping_add(v32);
    let mut v34: u64 = temari_payload_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(903217 as u64 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073708648398 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v41: u64 = v40 ^ v36;
    let mut v42: u64 = v38 ^ v37;
    let mut v43: u64 = v42 & v41;
    let mut v44: u8 = ((v38 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = v38 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = (v46 as u64 ^ v45 as u64) as u8;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = (v48 as u64 ^ v47 as u64) as u8;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u64 = v38.wrapping_sub(p1);
    *p0 = v36;
    *v1 = v2;
    *v3 = v38;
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
    *v26 = v0;
    *v27 = v28;
    let mut v69: u8 = ((v51 as u64) << 2 as u64)
        as u8;
    let mut v70: u8 = (v69 as u64 & 4 as u64 as u64)
        as u8;
    let mut v71: u8 = v39;
    let mut v72: u8 = (v70 as u64 | v71 as u64) as u8;
    let mut v73: u8 = (v72 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v76: u64 = v38 >> 56 as u64;
    let mut v77: u64 = v76 & 128 as u64 as u64;
    let mut v78: u64 = v43 >> 52 as u64;
    let mut v79: u64 = v78 & 2048 as u64 as u64;
    let mut v80: u64 = v77 | v75;
    let mut v81: u64 = v80 | v79;
    let mut v82: u64 = v81 | v74;
    *v29 = v82;
    *v30 = 2245 as u64 as u64;
    return v52;
}
pub(crate) unsafe fn temari_payload_block_dc8a5(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v32: u64 = v2.wrapping_add(16 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v32, v26);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v13);
    let mut v35: u64 = v13.wrapping_add(8 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v13.wrapping_add(16 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v13.wrapping_add(24 as u64 as u64);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v13.wrapping_add(32 as u64 as u64);
    let mut v42: u64 = temari_payload_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v13.wrapping_add(40 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v13.wrapping_add(48 as u64 as u64);
    let mut v46: u64 = v44.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v34;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v42;
    *v12 = v45;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v36;
    *v23 = v24;
    *v25 = v38;
    *v27 = v40;
    let mut v63: u64 = v29 & 2245 as u64 as u64;
    let mut v64: u64 = v31 & 2245 as u64 as u64;
    *v28 = v63;
    *v30 = v64;
    return v46;
}
pub(crate) unsafe fn temari_payload_block_1b6c69(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: u64 = v2
        .wrapping_mul(6059341076925339427 as u64 as u64);
    let mut v29: u64 = v28
        .wrapping_add(14990643116165868513 as u64 as u64);
    let mut v30: u8 = ((v29 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u64 = v7
        .wrapping_add(18446744073709539256 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v31, v29);
    let mut v33: u8 = ((v30 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        | 14990643116165868288 as u64 as u64;
    let mut v36: u64 = v30 as u64;
    let mut v37: u64 = v21.wrapping_add(v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v17);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(1797225 as u64 as u64);
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u8 = ((v45 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u64 = (18446744073707754390 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v48: u64 = v47 ^ v43;
    let mut v49: u64 = v45 ^ v43;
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
    *p0 = v35;
    *v0 = v44;
    *v1 = v29;
    *v3 = 0 as u64 as u64;
    *v4 = v36;
    *v5 = v45;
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
    let mut v75: u8 = ((v58 as u64) << 2 as u64)
        as u8;
    let mut v76: u8 = (v75 as u64 & 4 as u64 as u64)
        as u8;
    let mut v77: u8 = v46;
    let mut v78: u8 = (v76 as u64 | v77 as u64) as u8;
    let mut v79: u8 = (v78 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v45 >> 56 as u64;
    let mut v83: u64 = v82 & 128 as u64 as u64;
    let mut v84: u64 = v50 >> 52 as u64;
    let mut v85: u64 = v84 & 2048 as u64 as u64;
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v26 = v88;
    *v27 = 2245 as u64 as u64;
    let mut v91: u64 = v45.wrapping_sub(p1);
    return v91;
}
pub(crate) unsafe fn temari_payload_block_1b6cae(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v32: u64 = v6 & 2147483392 as u64 as u64;
    let mut v33: u64 = v0 & 255 as u64 as u64;
    let mut v34: u64 = v32 | v33;
    let mut v35: u32 = v8 as u32;
    let mut v36: u32 = (v35 as u64)
        .wrapping_mul(4294967127 as u64 as u64) as u32;
    let mut v37: u32 = v34 as u32;
    let mut v38: u32 = ((v37 as u64) << 1 as u64)
        as u32;
    let mut v39: u32 = v25 as u32;
    let mut v40: u32 = (v39 as u64).wrapping_sub(v38 as u64) as u32;
    let mut v41: u32 = (v40 as u64).wrapping_add(v36 as u64) as u32;
    let mut v42: u64 = v19
        .wrapping_add(11372210544303434707 as u64 as u64);
    let mut v43: u64 = v41 as i32 as u64;
    let mut v44: u32 = (v41 as u64)
        .wrapping_add(5 as u64 as u64) as u32;
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v21);
    let mut v48: u64 = temari_payload_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(1797294 as u64 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073707754321 as u64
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
    let mut v66: u64 = v11
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v67: u64 = temari_payload_read_sized::<8>(ctx, v66);
    let mut v68: u64 = p1
        .wrapping_add(1797360 as u64 as u64);
    let mut v69: u64 = v52.wrapping_sub(p1);
    *p0 = v67;
    *v1 = v2;
    *v3 = v4;
    *v5 = v52;
    *v7 = v8;
    *v9 = v68;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v42;
    *v20 = v21;
    *v22 = v23;
    *v24 = v45;
    *v26 = v27;
    *v28 = v29;
    let mut v86: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v87: u8 = (v86 as u64 & 4 as u64 as u64)
        as u8;
    let mut v88: u8 = v53;
    let mut v89: u8 = (v87 as u64 | v88 as u64) as u8;
    let mut v90: u8 = (v89 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v52 >> 56 as u64;
    let mut v94: u64 = v93 & 128 as u64 as u64;
    let mut v95: u64 = v57 >> 52 as u64;
    let mut v96: u64 = v95 & 2048 as u64 as u64;
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v30 = v99;
    *v31 = 2245 as u64 as u64;
    return v69;
}
pub(crate) unsafe fn temari_payload_block_1b6cf0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = v4
        .wrapping_add(18446744073709551615 as u64 as u64);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709539256 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v27);
    let mut v30: u64 = v20.wrapping_add(v0);
    let mut v31: u8 = v30 as u8;
    let mut v32: u8 = (v31 as u64
        ^ 186 as u64 as u64) as u8;
    let mut v33: u8 = ((v32 as u64) << 1 as u64)
        as u8;
    let mut v34: u8 = (v33 as u64 & 14 as u64 as u64)
        as u8;
    let mut v35: u8 = v26 as u8;
    let mut v36: u8 = (v32 as u64).wrapping_add(v35 as u64) as u8;
    let mut v37: u8 = (v36 as u64).wrapping_sub(v34 as u64) as u8;
    let mut v38: u8 = (v37 as u64 ^ v35 as u64) as u8;
    let mut v39: u8 = (v31 as u64)
        .wrapping_add(17 as u64 as u64) as u8;
    let mut v40: u8 = (v38 as u64).wrapping_mul(v39 as u64) as u8;
    let mut v41: u8 = ((v40 as u64) << 1 as u64)
        as u8;
    let mut v42: u8 = (v41 as u64
        & 252 as u64 as u64) as u8;
    let mut v43: u8 = (v40 as u64)
        .wrapping_add(254 as u64 as u64) as u8;
    let mut v44: u8 = (v43 as u64).wrapping_sub(v42 as u64) as u8;
    let mut v45: u8 = (v44 as u64
        ^ 254 as u64 as u64) as u8;
    let mut v46: u64 = v27.wrapping_add(v16);
    let mut v47: u64 = v45 as u64;
    temari_payload_write_sized::<1>(ctx, v46, v47);
    let mut v49: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v50: u8 = ((v49 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u64 = v0.wrapping_add(1 as u64 as u64);
    let mut v52: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v53: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: u32 = (if v50 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v50 as u64;
    let mut v59: u32 = v22 as u32;
    let mut v60: u64 = v22.wrapping_add(v58);
    let mut v61: u32 = (v59 as u64).wrapping_sub(v56 as u64) as u32;
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = v60 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 30 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v18);
    let mut v66: u64 = temari_payload_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 32 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v6);
    let mut v70: u8 = ((v69 < v68) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v71: u64 = v6 ^ v68;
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
    *p0 = v51;
    *v1 = v2;
    *v3 = v49;
    *v55 = v69;
    *v54 = v57;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v62;
    *v23 = v24;
    *v25 = v26;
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
    *v53 = v112;
    *v52 = 2245 as u64 as u64;
    let mut v115: u64 = v69.wrapping_sub(p1);
    return v115;
}
pub(crate) unsafe fn temari_payload_block_1b6d64(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709548720 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v23 << 32 as u64;
    let mut v33: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v33.wrapping_add(v19);
    let mut v35: u64 = temari_payload_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(1797476 as u64 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073707754139 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v37;
    let mut v43: u64 = v39 ^ v37;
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
    let mut v53: u64 = v39.wrapping_sub(p1);
    *p0 = v39;
    *v0 = v1;
    *v2 = v38;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v31;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v70: u8 = ((v52 as u64) << 2 as u64)
        as u8;
    let mut v71: u8 = (v70 as u64 & 4 as u64 as u64)
        as u8;
    let mut v72: u8 = v40;
    let mut v73: u8 = (v71 as u64 | v72 as u64) as u8;
    let mut v74: u8 = (v73 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v39 >> 56 as u64;
    let mut v78: u64 = v77 & 128 as u64 as u64;
    let mut v79: u64 = v44 >> 52 as u64;
    let mut v80: u64 = v79 & 2048 as u64 as u64;
    let mut v81: u64 = v78 | v76;
    let mut v82: u64 = v81 | v80;
    let mut v83: u64 = v82 | v75;
    *v28 = v83;
    *v29 = 2245 as u64 as u64;
    return v53;
}
pub(crate) unsafe fn temari_payload_block_1b6d81(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: u64 = v0
        & 18446744073709551360 as u64 as u64;
    let mut v34: u64 = v33 | 1 as u64 as u64;
    let mut v35: u64 = v11
        .wrapping_add(18446744073709551432 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36 & 4294967295 as u64 as u64;
    let mut v38: u64 = v15.wrapping_sub(p1);
    *p0 = v34;
    *v1 = v2;
    *v3 = v37;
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
    *v26 = v36;
    *v27 = v28;
    let mut v55: u64 = v30 & 2245 as u64 as u64;
    let mut v56: u64 = v32 & 2245 as u64 as u64;
    *v29 = v55;
    *v31 = v56;
    return v38;
}
pub(crate) unsafe fn temari_payload_block_1b7433(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v24: u64 = v20
        .wrapping_add(262 as u64 as u64);
    let mut v25: u64 = v24 & 4294967295 as u64 as u64;
    let mut v26: u64 = v9
        .wrapping_add(18446744073709549504 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27
        .wrapping_add(8032528847229668132 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v28, 430649532 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709537600 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 & 4294967295 as u64 as u64;
    let mut v33: u64 = v20 << 32 as u64;
    let mut v34: u64 = v33
        .wrapping_add(44517336023040 as u64 as u64);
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
        .wrapping_add(1799219 as u64 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v41) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073707752396 as u64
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
    let mut v56: u64 = v42.wrapping_sub(p1);
    *p0 = v40;
    *v0 = v1;
    *v2 = v27;
    *v3 = v42;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = 1197956575 as u64 as u64;
    *v13 = 145343976 as u64 as u64;
    *v14 = v32;
    *v15 = v35;
    *v16 = v17;
    *v18 = 1677542183 as u64 as u64;
    *v19 = v20;
    *v21 = v25;
    let mut v73: u8 = ((v55 as u64) << 2 as u64)
        as u8;
    let mut v74: u8 = (v73 as u64 & 4 as u64 as u64)
        as u8;
    let mut v75: u8 = v43;
    let mut v76: u8 = (v74 as u64 | v75 as u64) as u8;
    let mut v77: u8 = (v76 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v42 >> 56 as u64;
    let mut v81: u64 = v80 & 128 as u64 as u64;
    let mut v82: u64 = v47 >> 52 as u64;
    let mut v83: u64 = v82 & 2048 as u64 as u64;
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v22 = v86;
    *v23 = 2245 as u64 as u64;
    return v56;
}
pub(crate) unsafe fn temari_payload_block_3c08ad(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v22.wrapping_add(6 as u64 as u64);
    let mut v26: u64 = v25 & 4294967295 as u64 as u64;
    let mut v27: u64 = v7
        .wrapping_add(18446744073709542672 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v29, v28);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709540328 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v7
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709537668 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = v37
        .wrapping_add(13874573446622478336 as u64 as u64);
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = v39
        ^ 8831276979689021939 as u64 as u64;
    let mut v41: u64 = (v38 as i64 >> 31 as u64)
        as u64;
    let mut v42: u64 = v41
        & 17662553959378043878 as u64 as u64;
    let mut v43: u64 = v40.wrapping_add(v42);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709536280 as u64 as u64);
    let mut v45: u64 = temari_payload_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(13798538699122750577 as u64 as u64);
    let mut v47: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = v43 << 1 as u64;
    let mut v50: u64 = v49
        .wrapping_add(784190114331507738 as u64 as u64);
    let mut v51: u64 = v50
        & 3368234094520777436 as u64 as u64;
    let mut v52: u64 = v43
        .wrapping_add(11299584141280918395 as u64 as u64);
    let mut v53: u64 = v52.wrapping_sub(v51);
    let mut v54: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v22 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 30 as u64)
        as u64;
    let mut v58: u64 = v57.wrapping_add(v15);
    let mut v59: u64 = temari_payload_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v59 << 32 as u64;
    let mut v61: u64 = (v60 as i64 >> 32 as u64)
        as u64;
    let mut v62: u64 = p1
        .wrapping_add(3934381 as u64 as u64);
    let mut v63: u64 = v61.wrapping_add(v62);
    let mut v64: u8 = ((v63 < v62) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v65: u64 = (18446744073705617234 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v66: u64 = v65 ^ v61;
    let mut v67: u64 = v63 ^ v62;
    let mut v68: u64 = v67 & v66;
    let mut v69: u8 = ((v63 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v70: u8 = v63 as u8;
    let mut v71: u8 = (v70 as u64 >> 4 as u64) as u8;
    let mut v72: u8 = (v71 as u64 ^ v70 as u64) as u8;
    let mut v73: u8 = (v72 as u64 >> 2 as u64) as u8;
    let mut v74: u8 = (v73 as u64 ^ v72 as u64) as u8;
    let mut v75: u8 = (v74 as u64 >> 1 as u64) as u8;
    let mut v76: u8 = (v75 as u64 ^ v74 as u64) as u8;
    let mut v77: u64 = p1
        .wrapping_add(3934594 as u64 as u64);
    let mut v78: u64 = p1
        .wrapping_add(3934832 as u64 as u64);
    let mut v79: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v80: u64 = temari_payload_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v63.wrapping_sub(p1);
    *p0 = v80;
    *v0 = v1;
    *v2 = v61;
    *v3 = v63;
    *v4 = 15106099328877752959 as u64 as u64;
    *v5 = 17623295939177188160 as u64 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = v26;
    *v11 = 823448134532363456 as u64 as u64;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v77;
    *v19 = v20;
    *v21 = v78;
    let mut v98: u8 = ((v76 as u64) << 2 as u64)
        as u8;
    let mut v99: u8 = (v98 as u64 & 4 as u64 as u64)
        as u8;
    let mut v100: u8 = v64;
    let mut v101: u8 = (v99 as u64 | v100 as u64) as u8;
    let mut v102: u8 = (v101 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v103: u64 = v102 as u64;
    let mut v104: u64 = (if v69 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v105: u64 = v63 >> 56 as u64;
    let mut v106: u64 = v105 & 128 as u64 as u64;
    let mut v107: u64 = v68 >> 52 as u64;
    let mut v108: u64 = v107 & 2048 as u64 as u64;
    let mut v109: u64 = v106 | v104;
    let mut v110: u64 = v109 | v108;
    let mut v111: u64 = v110 | v103;
    *v23 = v111;
    *v24 = 2245 as u64 as u64;
    return v81;
}
pub(crate) unsafe fn temari_payload_block_3c0982(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v32: u64 = v15.wrapping_add(v7);
    let mut v33: u64 = v32.wrapping_add(v25);
    let mut v34: u64 = v5.wrapping_add(v0);
    let mut v35: u64 = v34.wrapping_add(v21);
    let mut v36: u8 = ((v35 <= v33) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v37: u64 = v36 as u64;
    let mut v38: u8 = ((v36 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v39: u64 = v38 as u64;
    let mut v40: u32 = (if v36 as i32 != 0 {
        0 as u64
    } else {
        8583 as u64
    }) as u32;
    let mut v41: u64 = v40 as u64;
    let mut v42: u32 = (if v36 as i32 != 0 {
        7 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v43: u32 = v13 as u32;
    let mut v44: u32 = (v42 as u64).wrapping_add(v43 as u64) as u32;
    let mut v45: u32 = (v44 as u64).wrapping_add(v40 as u64) as u32;
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v13.wrapping_add(v39);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v49.wrapping_add(v19);
    let mut v51: u64 = temari_payload_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = v53.wrapping_add(v23);
    let mut v55: u8 = ((v54 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v56: u64 = v23 ^ v53;
    let mut v57: u64 = v56
        ^ 18446744073709551615 as u64 as u64;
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
    *p0 = v54;
    *v1 = v37;
    *v2 = v41;
    *v3 = v33;
    *v4 = v46;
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
    *v28 = v97;
    *v29 = 2245 as u64 as u64;
    let mut v100: u64 = v54.wrapping_sub(p1);
    return v100;
}
pub(crate) unsafe fn temari_payload_block_3c09c4(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u32 = v15 as u32;
    let mut v28: u32 = (v27 as u64
        ^ 4057753233 as u64 as u64) as u32;
    let mut v29: u32 = ((v27 as u64) << 1 as u64)
        as u32;
    let mut v30: u32 = (v29 as u64
        & 3623745534 as u64 as u64) as u32;
    let mut v31: u32 = (v30 as u64
        ^ 340079324 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64).wrapping_add(v28 as u64) as u32;
    let mut v33: u32 = (v32 as u64)
        .wrapping_add(756853672 as u64 as u64) as u32;
    let mut v34: u64 = v33 as u64;
    let mut v35: u8 = ((v32 == 3959356415 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v36: u64 = *v11;
    let mut v37: u64 = v36
        & 18446744073709551360 as u64 as u64;
    let mut v38: u8 = ((v35 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v37 | v39;
    let mut v41: u64 = v35 as u64;
    let mut v42: u64 = v4.wrapping_add(v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 30 as u64)
        as u64;
    let mut v45: u64 = v44.wrapping_add(v17);
    let mut v46: u64 = temari_payload_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = p1
        .wrapping_add(3934660 as u64 as u64);
    let mut v50: u64 = v48.wrapping_add(v49);
    let mut v51: u8 = ((v50 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v52: u64 = (18446744073705616955 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v53: u64 = v52 ^ v48;
    let mut v54: u64 = v50 ^ v48;
    let mut v55: u64 = v54 & v53;
    let mut v56: u8 = ((v50 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u8 = v50 as u8;
    let mut v58: u8 = (v57 as u64 >> 4 as u64) as u8;
    let mut v59: u8 = (v58 as u64 ^ v57 as u64) as u8;
    let mut v60: u8 = (v59 as u64 >> 2 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u8 = (v61 as u64 >> 1 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    *p0 = v50;
    *v0 = v41;
    *v1 = 0 as u64 as u64;
    *v2 = v49;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v40;
    *v12 = v13;
    *v14 = v34;
    *v16 = v17;
    *v18 = v19;
    *v20 = v17;
    *v21 = v22;
    *v23 = v24;
    let mut v80: u8 = ((v63 as u64) << 2 as u64)
        as u8;
    let mut v81: u8 = (v80 as u64 & 4 as u64 as u64)
        as u8;
    let mut v82: u8 = v51;
    let mut v83: u8 = (v81 as u64 | v82 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v56 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v50 >> 56 as u64;
    let mut v88: u64 = v87 & 128 as u64 as u64;
    let mut v89: u64 = v55 >> 52 as u64;
    let mut v90: u64 = v89 & 2048 as u64 as u64;
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v25 = v93;
    *v26 = 2245 as u64 as u64;
    let mut v96: u64 = v50.wrapping_sub(p1);
    return v96;
}
pub(crate) unsafe fn temari_payload_block_3c0a14(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v31: u64 = v3 & 4294967040 as u64 as u64;
    let mut v32: u64 = v15 & 255 as u64 as u64;
    let mut v33: u64 = v32 | v31;
    let mut v34: u32 = v1 as u32;
    let mut v35: u32 = (v34 as u64)
        .wrapping_mul(4294958426 as u64 as u64) as u32;
    let mut v36: u32 = v33 as u32;
    let mut v37: u32 = (v36 as u64)
        .wrapping_mul(11 as u64 as u64) as u32;
    let mut v38: u32 = v7 as u32;
    let mut v39: u32 = (v35 as u64).wrapping_add(v38 as u64) as u32;
    let mut v40: u32 = (v39 as u64).wrapping_add(v37 as u64) as u32;
    let mut v41: u64 = v22
        .wrapping_add(12632437493793063210 as u64 as u64);
    let mut v42: u64 = v17
        .wrapping_add(15149634104092498411 as u64 as u64);
    let mut v43: u64 = v40 as i32 as u64;
    let mut v44: u32 = (v40 as u64)
        .wrapping_add(4294967294 as u64 as u64) as u32;
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v24);
    let mut v48: u64 = temari_payload_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(3934740 as u64 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073705616875 as u64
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
    let mut v66: u64 = v11
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v67: u64 = temari_payload_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v52.wrapping_sub(p1);
    *p0 = v52;
    *v0 = v45;
    *v2 = 1616107963 as u64 as u64;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v28;
    *v16 = v42;
    *v18 = v19;
    *v20 = v67;
    *v21 = v41;
    *v23 = v24;
    *v25 = v26;
    *v27 = 2473661833468581786 as u64 as u64;
    let mut v85: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v86: u8 = (v85 as u64 & 4 as u64 as u64)
        as u8;
    let mut v87: u8 = v53;
    let mut v88: u8 = (v86 as u64 | v87 as u64) as u8;
    let mut v89: u8 = (v88 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v90: u64 = v89 as u64;
    let mut v91: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v92: u64 = v52 >> 56 as u64;
    let mut v93: u64 = v92 & 128 as u64 as u64;
    let mut v94: u64 = v57 >> 52 as u64;
    let mut v95: u64 = v94 & 2048 as u64 as u64;
    let mut v96: u64 = v93 | v91;
    let mut v97: u64 = v96 | v95;
    let mut v98: u64 = v97 | v90;
    *v29 = v98;
    *v30 = 2245 as u64 as u64;
    return v68;
}
pub(crate) unsafe fn temari_payload_block_3c0a70(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u32 = v16 as u32;
    let mut v30: u8 = ((v29 < 421242791 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u32 = v3 as u32;
    let mut v32: u8 = ((v31 < 1616107963 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v3 & 4294967295 as u64 as u64;
    let mut v34: u64 = (if v32 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v35: u64 = v34 | v33;
    let mut v36: u64 = v26.wrapping_add(v35);
    let mut v37: u64 = v20.wrapping_add(v18);
    let mut v38: u64 = v37.wrapping_add(v36);
    let mut v39: u64 = temari_payload_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v24.wrapping_add(v14);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = v39 & 255 as u64 as u64;
    temari_payload_write_sized::<1>(ctx, v41, v42);
    let mut v44: u64 = v3.wrapping_add(1 as u64 as u64);
    let mut v45: u64 = v44 & 4294967295 as u64 as u64;
    let mut v46: u32 = (v31 as u64)
        .wrapping_add(3100102125 as u64 as u64) as u32;
    let mut v47: u8 = ((v46 > 421242790 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = ((v47 as u64 ^ v30 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v49: u8 = ((v46 < v29) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = v49 as u64;
    let mut v51: u8 = ((if v48 as i32 != 0 {
        v49 as i32
    } else {
        v30 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v52: u64 = v51 as u64;
    let mut v53: u8 = ((v51 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = (if v51 as i32 != 0 {
        0 as u64
    } else {
        4294958417 as u64
    }) as u64;
    let mut v56: u64 = v55.wrapping_add(v1);
    let mut v57: u64 = v56 & 4294967295 as u64 as u64;
    let mut v58: u64 = v1.wrapping_add(v52);
    let mut v59: u64 = v58 << 32 as u64;
    let mut v60: u64 = (v59 as i64 >> 30 as u64)
        as u64;
    let mut v61: u64 = v60.wrapping_add(v22);
    let mut v62: u64 = temari_payload_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 32 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v12);
    let mut v66: u8 = ((v65 < v64) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v67: u64 = v12 ^ v64;
    let mut v68: u64 = v67
        ^ 18446744073709551615 as u64 as u64;
    let mut v69: u64 = v65 ^ v64;
    let mut v70: u64 = v69 & v68;
    let mut v71: u8 = ((v65 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v72: u8 = v65 as u8;
    let mut v73: u8 = (v72 as u64 >> 4 as u64) as u8;
    let mut v74: u8 = (v73 as u64 ^ v72 as u64) as u8;
    let mut v75: u8 = (v74 as u64 >> 2 as u64) as u8;
    let mut v76: u8 = (v75 as u64 ^ v74 as u64) as u8;
    let mut v77: u8 = (v76 as u64 >> 1 as u64) as u8;
    let mut v78: u8 = (v77 as u64 ^ v76 as u64) as u8;
    *p0 = v45;
    *v0 = v57;
    *v2 = v45;
    *v4 = v65;
    *v5 = v54;
    *v6 = v50;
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
    let mut v95: u8 = ((v78 as u64) << 2 as u64)
        as u8;
    let mut v96: u8 = (v95 as u64 & 4 as u64 as u64)
        as u8;
    let mut v97: u8 = v66;
    let mut v98: u8 = (v96 as u64 | v97 as u64) as u8;
    let mut v99: u8 = (v98 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v100: u64 = v99 as u64;
    let mut v101: u64 = (if v71 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v102: u64 = v65 >> 56 as u64;
    let mut v103: u64 = v102 & 128 as u64 as u64;
    let mut v104: u64 = v70 >> 52 as u64;
    let mut v105: u64 = v104 & 2048 as u64 as u64;
    let mut v106: u64 = v103 | v101;
    let mut v107: u64 = v106 | v105;
    let mut v108: u64 = v107 | v100;
    *v27 = v108;
    *v28 = 2245 as u64 as u64;
    let mut v111: u64 = v65.wrapping_sub(p1);
    return v111;
}
pub(crate) unsafe fn temari_payload_block_3c0afa(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u32 = v1 as u32;
    let mut v31: u32 = (v30 as u64)
        .wrapping_add(8883 as u64 as u64) as u32;
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = v31 as i32 as u64;
    let mut v34: u64 = v33 << 2 as u64;
    let mut v35: u64 = v24.wrapping_add(v34);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(3934970 as u64 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073705616645 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v38;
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
    let mut v54: u64 = v40.wrapping_sub(p1);
    *p0 = v40;
    *v0 = v32;
    *v2 = v39;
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
    *v27 = v14;
    let mut v71: u8 = ((v53 as u64) << 2 as u64)
        as u8;
    let mut v72: u8 = (v71 as u64 & 4 as u64 as u64)
        as u8;
    let mut v73: u8 = v41;
    let mut v74: u8 = (v72 as u64 | v73 as u64) as u8;
    let mut v75: u8 = (v74 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v40 >> 56 as u64;
    let mut v79: u64 = v78 & 128 as u64 as u64;
    let mut v80: u64 = v45 >> 52 as u64;
    let mut v81: u64 = v80 & 2048 as u64 as u64;
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v28 = v84;
    *v29 = 2245 as u64 as u64;
    return v54;
}
pub(crate) unsafe fn temari_payload_block_3c0d40(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: u64 = v9
        .wrapping_add(18446744073709551432 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    let mut v34: u64 = v9
        .wrapping_add(18446744073709547920 as u64 as u64);
    let mut v35: u64 = temari_payload_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v32;
    *v2 = v3;
    *v4 = v33;
    *v5 = v6;
    *v7 = v33;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v22;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v53: u64 = v28 & 2245 as u64 as u64;
    let mut v54: u64 = v30 & 2245 as u64 as u64;
    *v27 = v53;
    *v29 = v54;
    return v36;
}
pub(crate) unsafe fn temari_payload_block_3c1671(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v30: u64 = v9
        .wrapping_add(18446744073709549776 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v30, 2619 as u64);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709549784 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v32, 24 as u64);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = (v35 as u64
        ^ 1848994689 as u64 as u64) as u32;
    let mut v37: u32 = (v36 as u64)
        .wrapping_mul(2401311879 as u64 as u64) as u32;
    let mut v38: u64 = v9
        .wrapping_add(18446744073709551120 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v38, v30);
    let mut v40: u32 = v1 as u32;
    let mut v41: u32 = (v37 as u64).wrapping_add(v40 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(4294967289 as u64 as u64) as u32;
    let mut v43: u8 = ((v41 > 6 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v44: u32 = (6 as u64 as u64)
        .wrapping_sub(v41 as u64) as u32;
    let mut v45: u32 = (v44 as u64 & v41 as u64) as u32;
    let mut v46: u8 = ((v42 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v42 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = (v48 as u64 ^ v47 as u64) as u8;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = (v52 as u64 ^ v51 as u64) as u8;
    let mut v54: u64 = v42 as u64;
    temari_payload_write_sized::<4>(ctx, v34, v54);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709549872 as u64 as u64);
    let mut v57: u64 = temari_payload_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v11
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v59: u64 = p1
        .wrapping_add(3938004 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v58, v59);
    let mut v61: u64 = v57.wrapping_sub(p1);
    *p0 = v54;
    *v0 = v1;
    *v2 = v30;
    *v3 = v4;
    *v5 = v6;
    *v7 = v34;
    *v8 = v9;
    *v10 = v58;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v78: u8 = ((v53 as u64) << 2 as u64)
        as u8;
    let mut v79: u8 = (v78 as u64 & 4 as u64 as u64)
        as u8;
    let mut v80: u8 = v43;
    let mut v81: u8 = (v79 as u64 | v80 as u64) as u8;
    let mut v82: u8 = (v81 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u32 = (v42 as u64 >> 24 as u64)
        as u32;
    let mut v86: u32 = (v85 as u64
        & 128 as u64 as u64) as u32;
    let mut v87: u64 = v86 as u64;
    let mut v88: u32 = (v45 as u64 >> 20 as u64)
        as u32;
    let mut v89: u32 = (v88 as u64
        & 2048 as u64 as u64) as u32;
    let mut v90: u64 = v89 as u64;
    let mut v91: u64 = v84 | v87;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v83;
    *v28 = v93;
    *v29 = 2245 as u64 as u64;
    return v61;
}
pub(crate) unsafe fn temari_payload_block_3c16d4(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v25: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v26: u64 = v8
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709543944 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v28, v27);
    let mut v30: u8 = ((v27 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u64 = v30 as u64;
    let mut v32: u32 = (if v30 as i32 != 0 {
        8133 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = (if v30 as i32 != 0 {
        0 as u64
    } else {
        8707 as u64
    }) as u32;
    let mut v35: u32 = v1 as u32;
    let mut v36: u32 = (v34 as u64).wrapping_add(v35 as u64) as u32;
    let mut v37: u32 = (v36 as u64).wrapping_add(v32 as u64) as u32;
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v1.wrapping_add(v31);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = v40
        .wrapping_add(37400575213568 as u64 as u64);
    let mut v42: u64 = (v41 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v42.wrapping_add(v25);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(3937905 as u64 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073705613710 as u64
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
    let mut v62: u64 = v8
        .wrapping_add(18446744073709551344 as u64 as u64);
    let mut v63: u64 = temari_payload_read_sized::<8>(ctx, v62);
    *p0 = v46;
    *v0 = v1;
    *v2 = v48;
    *v3 = v33;
    *v4 = v5;
    *v6 = 244810618 as u64 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v27;
    *v12 = v13;
    *v14 = v15;
    *v16 = v25;
    *v17 = v63;
    *v18 = v19;
    *v20 = v21;
    *v22 = v38;
    let mut v80: u8 = ((v61 as u64) << 2 as u64)
        as u8;
    let mut v81: u8 = (v80 as u64 & 4 as u64 as u64)
        as u8;
    let mut v82: u8 = v49;
    let mut v83: u8 = (v81 as u64 | v82 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v48 >> 56 as u64;
    let mut v88: u64 = v87 & 128 as u64 as u64;
    let mut v89: u64 = v53 >> 52 as u64;
    let mut v90: u64 = v89 & 2048 as u64 as u64;
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v23 = v93;
    *v24 = 2245 as u64 as u64;
    let mut v96: u64 = v48.wrapping_sub(p1);
    return v96;
}
pub(crate) unsafe fn temari_payload_block_3c1732(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = v9
        .wrapping_add(18446744073709549504 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v28
        .wrapping_add(8032528847229668116 as u64 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709548080 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = p1
        .wrapping_add(4098970 as u64 as u64);
    let mut v33: u64 = v9
        .wrapping_add(18446744073709545752 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709531024 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v24 << 32 as u64;
    let mut v38: u64 = v24
        .wrapping_add(4294958896 as u64 as u64);
    let mut v39: u64 = v38 & 4294967295 as u64 as u64;
    let mut v40: u64 = (v37 as i64 >> 30 as u64)
        as u64;
    let mut v41: u64 = v40.wrapping_add(v17);
    let mut v42: u64 = temari_payload_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 32 as u64)
        as u64;
    let mut v45: u64 = p1
        .wrapping_add(3938098 as u64 as u64);
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u8 = ((v46 < v45) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = (18446744073705613517 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v49: u64 = v48 ^ v44;
    let mut v50: u64 = v46 ^ v45;
    let mut v51: u64 = v50 & v49;
    let mut v52: u8 = ((v46 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u8 = v46 as u8;
    let mut v54: u8 = (v53 as u64 >> 4 as u64) as u8;
    let mut v55: u8 = (v54 as u64 ^ v53 as u64) as u8;
    let mut v56: u8 = (v55 as u64 >> 2 as u64) as u8;
    let mut v57: u8 = (v56 as u64 ^ v55 as u64) as u8;
    let mut v58: u8 = (v57 as u64 >> 1 as u64) as u8;
    let mut v59: u8 = (v58 as u64 ^ v57 as u64) as u8;
    let mut v60: u64 = v9
        .wrapping_add(18446744073709551320 as u64 as u64);
    let mut v61: u64 = temari_payload_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v46.wrapping_sub(p1);
    *p0 = v61;
    *v0 = v36;
    *v1 = v2;
    *v3 = v46;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v31;
    *v15 = v29;
    *v16 = v17;
    *v18 = 1707671640 as u64 as u64;
    *v19 = v20;
    *v21 = v22;
    *v23 = v39;
    let mut v79: u8 = ((v59 as u64) << 2 as u64)
        as u8;
    let mut v80: u8 = (v79 as u64 & 4 as u64 as u64)
        as u8;
    let mut v81: u8 = v47;
    let mut v82: u8 = (v80 as u64 | v81 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v46 >> 56 as u64;
    let mut v87: u64 = v86 & 128 as u64 as u64;
    let mut v88: u64 = v51 >> 52 as u64;
    let mut v89: u64 = v88 & 2048 as u64 as u64;
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v25 = v92;
    *v26 = 2245 as u64 as u64;
    return v62;
}
pub(crate) unsafe fn temari_payload_block_3c17e9(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = temari_payload_read_sized::<4>(ctx, v0);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709551344 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v27 & 707297140 as u64 as u64;
    let mut v32: u64 = v30.wrapping_add(v31);
    let mut v33: u64 = temari_payload_read_sized::<4>(ctx, v32);
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = (v34 as u64
        & 2147483647 as u64 as u64) as u32;
    let mut v36: u32 = (v35 as u64
        ^ 1029727369 as u64 as u64) as u32;
    let mut v37: u32 = v20 as u32;
    let mut v38: u32 = (v35 as u64
        ^ 3265239926 as u64 as u64) as u32;
    let mut v39: u32 = (v37 as u64)
        .wrapping_add(2587295673 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64).wrapping_add(v36 as u64) as u32;
    let mut v41: u32 = (v40 as u64).wrapping_add(v38 as u64) as u32;
    let mut v42: u32 = ((v41 as u64) << 1 as u64)
        as u32;
    let mut v43: u32 = (v42 as u64
        & 4202500314 as u64 as u64) as u32;
    let mut v44: u32 = (v41 as u64)
        .wrapping_add(2101250157 as u64 as u64) as u32;
    let mut v45: u32 = (v44 as u64).wrapping_sub(v43 as u64) as u32;
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v8
        .wrapping_add(18446744073709549808 as u64 as u64);
    let mut v48: u64 = temari_payload_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v14
        .wrapping_add(16690478609534880064 as u64 as u64);
    let mut v50: u8 = ((v49 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u8 = ((v50 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v50 as u64;
    let mut v54: u64 = (if v50 as i32 != 0 {
        82 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v55: u64 = (if v50 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v56: u64 = v55 | v52;
    let mut v57: u64 = v56 << 1 as u64;
    let mut v58: u64 = v24.wrapping_add(v54);
    let mut v59: u64 = v58.wrapping_add(v57);
    let mut v60: u64 = v59 & 4294967295 as u64 as u64;
    let mut v61: u64 = v48.wrapping_add(16 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v47, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709548024 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v63, v12);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709531256 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v65, v2);
    let mut v67: u64 = v8
        .wrapping_add(18446744073709546456 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v67, v12);
    let mut v69: u64 = v24.wrapping_add(v53);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v18);
    let mut v73: u64 = temari_payload_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = p1
        .wrapping_add(3938281 as u64 as u64);
    let mut v77: u64 = v75.wrapping_add(v76);
    let mut v78: u8 = ((v77 < v76) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v79: u64 = (18446744073705613334 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v80: u64 = v79 ^ v75;
    let mut v81: u64 = v77 ^ v76;
    let mut v82: u64 = v81 & v80;
    let mut v83: u8 = ((v77 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v84: u8 = v77 as u8;
    let mut v85: u8 = (v84 as u64 >> 4 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ v84 as u64) as u8;
    let mut v87: u8 = (v86 as u64 >> 2 as u64) as u8;
    let mut v88: u8 = (v87 as u64 ^ v86 as u64) as u8;
    let mut v89: u8 = (v88 as u64 >> 1 as u64) as u8;
    let mut v90: u8 = (v89 as u64 ^ v88 as u64) as u8;
    *p0 = v75;
    *v1 = v2;
    *v3 = 16690478609534880064 as u64 as u64;
    *v4 = v61;
    *v5 = v77;
    *v6 = v48;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v49;
    *v15 = v16;
    *v17 = v18;
    *v19 = v60;
    *v21 = 4294924396 as u64 as u64;
    *v22 = v46;
    *v23 = v24;
    let mut v107: u8 = ((v90 as u64) << 2 as u64)
        as u8;
    let mut v108: u8 = (v107 as u64
        & 4 as u64 as u64) as u8;
    let mut v109: u8 = v78;
    let mut v110: u8 = (v108 as u64 | v109 as u64) as u8;
    let mut v111: u8 = (v110 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = (if v83 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v114: u64 = v77 >> 56 as u64;
    let mut v115: u64 = v114 & 128 as u64 as u64;
    let mut v116: u64 = v82 >> 52 as u64;
    let mut v117: u64 = v116 & 2048 as u64 as u64;
    let mut v118: u64 = v115 | v113;
    let mut v119: u64 = v118 | v117;
    let mut v120: u64 = v119 | v112;
    *v25 = v120;
    *v26 = 2245 as u64 as u64;
    let mut v123: u64 = v77.wrapping_sub(p1);
    return v123;
}
pub(crate) unsafe fn temari_payload_block_3c1899(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709531264 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v15);
    let mut v32: u8 = ((v17 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = (if v32 as i32 != 0 {
        76 as u64
    } else {
        4294967294 as u64
    }) as u64;
    let mut v35: u64 = v34.wrapping_add(v21);
    let mut v36: u64 = v35 & 4294967295 as u64 as u64;
    let mut v37: u64 = v21.wrapping_add(v33);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 30 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v19);
    let mut v41: u64 = temari_payload_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64)
        as u64;
    let mut v44: u64 = p1
        .wrapping_add(3938457 as u64 as u64);
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u8 = ((v45 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v47: u64 = (18446744073705613158 as u64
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
    *p0 = v43;
    *v0 = v1;
    *v2 = v45;
    *v3 = v4;
    *v5 = v36;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v36;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v75: u8 = ((v58 as u64) << 2 as u64)
        as u8;
    let mut v76: u8 = (v75 as u64 & 4 as u64 as u64)
        as u8;
    let mut v77: u8 = v46;
    let mut v78: u8 = (v76 as u64 | v77 as u64) as u8;
    let mut v79: u8 = (v78 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v45 >> 56 as u64;
    let mut v83: u64 = v82 & 128 as u64 as u64;
    let mut v84: u64 = v50 >> 52 as u64;
    let mut v85: u64 = v84 & 2048 as u64 as u64;
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v28 = v88;
    *v29 = 2245 as u64 as u64;
    let mut v91: u64 = v45.wrapping_sub(p1);
    return v91;
}
pub(crate) unsafe fn temari_payload_block_3c18d2(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v31, v1);
    let mut v33: u8 = ((v18 == v14) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v34: u32 = v33 as u32;
    let mut v35: u64 = (if v33 as i32 != 0 {
        85 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v36: u32 = v6 as u32;
    let mut v37: u64 = v35.wrapping_add(v6);
    let mut v38: u64 = v37 & 4294967295 as u64 as u64;
    let mut v39: u32 = (v34 as u64).wrapping_add(v36 as u64) as u32;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v39 as i32 as u64;
    let mut v42: u64 = v41 << 2 as u64;
    let mut v43: u64 = v42.wrapping_add(v20);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(3938514 as u64 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073705613101 as u64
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
    *v2 = v48;
    *v3 = v4;
    *v5 = v40;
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
    *v29 = v91;
    *v30 = 2245 as u64 as u64;
    let mut v94: u64 = v48.wrapping_sub(p1);
    return v94;
}
pub(crate) unsafe fn temari_payload_block_3c1b8e(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709547136 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v17);
    let mut v32: u64 = v1 << 32 as u64;
    let mut v33: u64 = v1
        .wrapping_add(4294967290 as u64 as u64);
    let mut v34: u64 = v33 & 4294967295 as u64 as u64;
    let mut v35: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v19.wrapping_add(v35);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(3939214 as u64 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073705612401 as u64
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
    *v0 = v34;
    *v2 = v41;
    *v3 = v4;
    *v5 = v34;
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
pub(crate) unsafe fn temari_payload_block_3c1bae(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u8 = ((v30 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u8 = ((v13 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u8 = ((v32 as u64 | v31 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v34: u32 = v33 as u32;
    let mut v35: u64 = (if v33 as i32 != 0 {
        80 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v36: u64 = (if v33 as i32 != 0 {
        80 as u64
    } else {
        7 as u64
    }) as u64;
    let mut v37: u32 = v6 as u32;
    let mut v38: u64 = v36.wrapping_add(v6);
    let mut v39: u64 = v38 & 4294967295 as u64 as u64;
    let mut v40: u32 = (v34 as u64).wrapping_add(v37 as u64) as u32;
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v40 as i32 as u64;
    let mut v43: u64 = v42 << 2 as u64;
    let mut v44: u64 = v43.wrapping_add(v19);
    let mut v45: u64 = temari_payload_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 << 32 as u64;
    let mut v47: u64 = (v46 as i64 >> 32 as u64)
        as u64;
    let mut v48: u64 = p1
        .wrapping_add(3939246 as u64 as u64);
    let mut v49: u64 = v47.wrapping_add(v48);
    let mut v50: u8 = ((v49 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u64 = (18446744073705612369 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v52: u64 = v51 ^ v47;
    let mut v53: u64 = v49 ^ v48;
    let mut v54: u64 = v53 & v52;
    let mut v55: u8 = ((v49 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = v49 as u8;
    let mut v57: u8 = (v56 as u64 >> 4 as u64) as u8;
    let mut v58: u8 = (v57 as u64 ^ v56 as u64) as u8;
    let mut v59: u8 = (v58 as u64 >> 2 as u64) as u8;
    let mut v60: u8 = (v59 as u64 ^ v58 as u64) as u8;
    let mut v61: u8 = (v60 as u64 >> 1 as u64) as u8;
    let mut v62: u8 = (v61 as u64 ^ v60 as u64) as u8;
    *p0 = v47;
    *v0 = v1;
    *v2 = v49;
    *v3 = v4;
    *v5 = v41;
    *v7 = v35;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v39;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v79: u8 = ((v62 as u64) << 2 as u64)
        as u8;
    let mut v80: u8 = (v79 as u64 & 4 as u64 as u64)
        as u8;
    let mut v81: u8 = v50;
    let mut v82: u8 = (v80 as u64 | v81 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v55 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v49 >> 56 as u64;
    let mut v87: u64 = v86 & 128 as u64 as u64;
    let mut v88: u64 = v54 >> 52 as u64;
    let mut v89: u64 = v88 & 2048 as u64 as u64;
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v27 = v92;
    *v28 = 2245 as u64 as u64;
    let mut v95: u64 = v49.wrapping_sub(p1);
    return v95;
}
pub(crate) unsafe fn temari_payload_block_3c1bf9(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u32 = v25 as u32;
    let mut v30: u32 = (v29 as u64
        & 15 as u64 as u64) as u32;
    let mut v31: u32 = (v30 as u64
        ^ 4294967291 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64)
        .wrapping_add(1391555728 as u64 as u64) as u32;
    let mut v33: u32 = (v32 as u64
        ^ 466968006 as u64 as u64) as u32;
    let mut v34: u32 = ((v33 as u64) << 1 as u64)
        as u32;
    let mut v35: u32 = (v34 as u64
        & 2181562904 as u64 as u64) as u32;
    let mut v36: u8 = ((v29 == 2101250157 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u32 = (v33 as u64).wrapping_sub(v35 as u64) as u32;
    let mut v38: u8 = ((v37 != 3340511040 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = ((v36 as u64 | v38 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = v39 as u64;
    let mut v41: u8 = ((v39 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = (if v39 as i32 != 0 {
        73 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v44: u64 = v43 as u64;
    let mut v45: u32 = (if v39 as i32 != 0 {
        0 as u64
    } else {
        8 as u64
    }) as u32;
    let mut v46: u32 = v21 as u32;
    let mut v47: u32 = (v42 as u64).wrapping_add(v46 as u64) as u32;
    let mut v48: u32 = (v47 as u64).wrapping_add(v45 as u64) as u32;
    let mut v49: u32 = (v48 as u64).wrapping_add(v43 as u64) as u32;
    let mut v50: u64 = v49 as u64;
    let mut v51: u64 = v21.wrapping_add(v40);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 30 as u64)
        as u64;
    let mut v54: u64 = v53.wrapping_add(v19);
    let mut v55: u64 = temari_payload_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 << 32 as u64;
    let mut v57: u64 = (v56 as i64 >> 32 as u64)
        as u64;
    let mut v58: u64 = p1
        .wrapping_add(3939321 as u64 as u64);
    let mut v59: u64 = v57.wrapping_add(v58);
    let mut v60: u8 = ((v59 < v58) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v61: u64 = (18446744073705612294 as u64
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
    *v0 = v1;
    *v2 = v59;
    *v3 = v4;
    *v5 = v44;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v50;
    *v22 = v23;
    *v24 = v25;
    *v26 = v50;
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
    *v27 = v102;
    *v28 = 2245 as u64 as u64;
    let mut v105: u64 = v59.wrapping_sub(p1);
    return v105;
}
pub(crate) unsafe fn temari_payload_block_3c1c68(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709549104 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v26, v11);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709549480 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = p5;
    *v32 = v29;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v31 = 1032 as u64 as u64;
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
        v30 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 3939453 as u64;
}
pub(crate) unsafe fn temari_payload_block_3c1c7d(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u64 = v10
        .wrapping_add(18446744073709550384 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v27, v0);
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = p6;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v31 = 1028 as u64 as u64;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v30 = v0;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    memset(
        v29 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    return 3939470 as u64;
}
pub(crate) unsafe fn temari_payload_block_3c1c8e(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v29: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709549176 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v30, v0);
    let mut v32: u8 = ((v20 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u8 = ((v0 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u8 = ((v33 as u64 | v32 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = (if v34 as i32 != 0 {
        69 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v37: u64 = v26.wrapping_add(v35);
    let mut v38: u64 = (if v34 as i32 != 0 {
        69 as u64
    } else {
        4294967291 as u64
    }) as u64;
    let mut v39: u64 = v38.wrapping_add(v26);
    let mut v40: u64 = v39 & 4294967295 as u64 as u64;
    let mut v41: u64 = v37 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 30 as u64)
        as u64;
    let mut v43: u64 = v42.wrapping_add(v29);
    let mut v44: u64 = temari_payload_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 << 32 as u64;
    let mut v46: u64 = (v45 as i64 >> 32 as u64)
        as u64;
    let mut v47: u64 = p1
        .wrapping_add(3939432 as u64 as u64);
    let mut v48: u64 = v46.wrapping_add(v47);
    let mut v49: u8 = ((v48 < v47) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = (18446744073705612183 as u64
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
    let mut v62: u64 = v8
        .wrapping_add(18446744073709548840 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v62, v0);
    let mut v64: u64 = v8
        .wrapping_add(18446744073709548784 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v64, v20);
    *p0 = v46;
    *v1 = v2;
    *v3 = v48;
    *v4 = v36;
    *v5 = v29;
    *v6 = v0;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v40;
    let mut v82: u8 = ((v61 as u64) << 2 as u64)
        as u8;
    let mut v83: u8 = (v82 as u64 & 4 as u64 as u64)
        as u8;
    let mut v84: u8 = v49;
    let mut v85: u8 = (v83 as u64 | v84 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v89: u64 = v48 >> 56 as u64;
    let mut v90: u64 = v89 & 128 as u64 as u64;
    let mut v91: u64 = v53 >> 52 as u64;
    let mut v92: u64 = v91 & 2048 as u64 as u64;
    let mut v93: u64 = v90 | v88;
    let mut v94: u64 = v93 | v92;
    let mut v95: u64 = v94 | v87;
    *v27 = v95;
    *v28 = 2245 as u64 as u64;
    let mut v98: u64 = v48.wrapping_sub(p1);
    return v98;
}
pub(crate) unsafe fn temari_payload_block_3c1ce9(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v30: u32 = 0;
    let mut v31: u64 = 0;
    let mut v32: u32 = 0;
    let mut v33: u32 = 0;
    let mut v34: u32 = 0;
    let mut v35: u64 = 0;
    let mut v37: u64 = 0;
    let mut v38: u64 = 0;
    let mut v39: u32 = 0;
    let mut v40: u64 = 0;
    let mut v41: u64 = 0;
    let mut v42: u64 = 0;
    let mut v43: u8 = 0;
    let mut v45: u64 = 0;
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
    let mut v17: u64 = *v16;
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
    let mut v24: u64 = v7
        .wrapping_add(18446744073709549016 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v24, v19);
    let mut v26: u32 = v19 as u32;
    let mut v27: u32 = (v26 as u64 >> 3 as u64)
        as u32;
    let mut v28: u8 = ((v27 == 262656269 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    if v28 != 0 {
        v45 = 9223372036858715424 as u64 as u64;
    } else {
        v30 = (v27 as u64 ^ 262656269 as u64 as u64)
            as u32;
        v31 = v30 as u64;
        v32 = (768537904 as u64 as u64)
            .wrapping_rem(v30 as u64) as u32;
        v33 = ((v30 as u64) << 1 as u64) as u32;
        v34 = (v33 as u64 & 681373178 as u64 as u64)
            as u32;
        v35 = v7
            .wrapping_add(18446744073709551552 as u64 as u64);
        temari_payload_write_sized::<8>(ctx, v35, v31);
        v37 = v7
            .wrapping_add(18446744073709551536 as u64 as u64);
        v38 = temari_payload_read_sized::<8>(ctx, v37);
        v39 = ((v32 as u64) << 3 as u64) as u32;
        v40 = v39 as u64;
        v41 = v38.wrapping_add(v40);
        v42 = temari_payload_read_sized::<8>(ctx, v41);
        v43 = ((v30 == v34) as i32 as u8 as u64
            & 1 as u64) as u8;
        if v43 != 0 {
            v45 = 9223372036858715474 as u64 as u64;
        } else {
            let mut v47: u64 = v34 as u64;
            let mut v48: u64 = v31
                .wrapping_add(
                    365993822235031293 as u64 as u64,
                );
            let mut v49: u64 = v48.wrapping_sub(v47);
            let mut v50: u64 = v49
                ^ 365993822235031293 as u64 as u64;
            let mut v51: u64 = v42
                .wrapping_add(880949321 as u64 as u64);
            let mut v52: u64 = v51.wrapping_rem(v50);
            let mut v53: u64 = v52 << 3 as u64;
            let mut v54: u64 = v53.wrapping_add(v38);
            let mut v55: u64 = temari_payload_read_sized::<8>(ctx, v54);
            let mut v56: u64 = v55
                .wrapping_add(967284873 as u64 as u64);
            let mut v57: u64 = v56.wrapping_rem(v50);
            let mut v58: u64 = v57 << 3 as u64;
            let mut v59: u64 = v58.wrapping_add(v38);
            let mut v60: u64 = temari_payload_read_sized::<8>(ctx, v59);
            let mut v61: u64 = v21
                .wrapping_add(1 as u64 as u64);
            let mut v62: u64 = v61
                & 4294967295 as u64 as u64;
            let mut v63: u64 = v7
                .wrapping_add(
                    18446744073709551440 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v63, v62);
            let mut v65: u64 = v60
                .wrapping_add(60553237 as u64 as u64);
            let mut v66: u64 = v65.wrapping_rem(v50);
            let mut v67: u64 = v66 << 3 as u64;
            let mut v68: u64 = v67.wrapping_add(v38);
            let mut v69: u64 = temari_payload_read_sized::<8>(ctx, v68);
            let mut v70: u64 = v7
                .wrapping_add(
                    18446744073709550792 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v70, v50);
            let mut v72: u64 = v69
                .wrapping_add(399258899 as u64 as u64);
            let mut v73: u64 = v72.wrapping_rem(v50);
            let mut v74: u32 = v73 as u32;
            let mut v75: u32 = ((v74 as u64) << 1 as u64)
                as u32;
            let mut v76: u32 = (v75 as u64
                & 968415414 as u64 as u64) as u32;
            let mut v77: u32 = (v74 as u64).wrapping_sub(v76 as u64)
                as u32;
            let mut v78: u32 = (v77 as u64)
                .wrapping_add(484207707 as u64 as u64)
                as u32;
            let mut v79: u32 = (v78 as u64
                ^ 3850994340 as u64 as u64) as u32;
            let mut v80: u32 = ((v77 as u64) << 1 as u64)
                as u32;
            let mut v81: u32 = (v80 as u64)
                .wrapping_add(968415414 as u64 as u64)
                as u32;
            let mut v82: u32 = (v81 as u64
                & 4071349758 as u64 as u64) as u32;
            let mut v83: u32 = (v82 as u64
                ^ 816371894 as u64 as u64) as u32;
            let mut v84: u32 = (v79 as u64)
                .wrapping_add(1064740658 as u64 as u64)
                as u32;
            let mut v85: u32 = (v84 as u64).wrapping_add(v83 as u64)
                as u32;
            let mut v86: u64 = v85 as u64;
            let mut v87: u64 = v7
                .wrapping_add(
                    18446744073709551472 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v87, v86);
            let mut v89: u64 = v21 << 32 as u64;
            let mut v90: u64 = (v89 as i64 >> 30 as u64)
                as u64;
            let mut v91: u64 = v90.wrapping_add(v4);
            let mut v92: u64 = temari_payload_read_sized::<4>(ctx, v91);
            let mut v93: u64 = v92 << 32 as u64;
            let mut v94: u64 = (v93 as i64 >> 32 as u64)
                as u64;
            let mut v95: u64 = p1
                .wrapping_add(3939561 as u64 as u64);
            let mut v96: u64 = v94.wrapping_add(v95);
            let mut v97: u8 = ((v96 < v95) as i32 as u8
                as u64 & 1 as u64) as u8;
            let mut v98: u64 = (18446744073705612054 as u64
                as u64)
                .wrapping_sub(p1);
            let mut v99: u64 = v98 ^ v94;
            let mut v100: u64 = v96 ^ v95;
            let mut v101: u64 = v100 & v99;
            let mut v102: u8 = ((v96 == 0 as u64 as u64)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            let mut v103: u8 = v96 as u8;
            let mut v104: u8 = (v103 as u64 >> 4 as u64)
                as u8;
            let mut v105: u8 = (v104 as u64 ^ v103 as u64) as u8;
            let mut v106: u8 = (v105 as u64 >> 2 as u64)
                as u8;
            let mut v107: u8 = (v106 as u64 ^ v105 as u64) as u8;
            let mut v108: u8 = (v107 as u64 >> 1 as u64)
                as u8;
            let mut v109: u8 = (v108 as u64 ^ v107 as u64) as u8;
            let mut v110: u64 = v7
                .wrapping_add(
                    18446744073709549104 as u64 as u64,
                );
            let mut v111: u64 = temari_payload_read_sized::<8>(ctx, v110);
            let mut v112: u64 = v7
                .wrapping_add(
                    18446744073709551544 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v112, v111);
            let mut v114: u64 = v96.wrapping_sub(p1);
            *p0 = v111;
            *v0 = v38;
            *v1 = 4078624016158174147 as u64 as u64;
            *v2 = v96;
            *v3 = v4;
            *v5 = 289360691352306692 as u64 as u64;
            *v6 = v7;
            *v8 = v9;
            *v10 = 8589934592 as u64 as u64;
            *v11 = 9969323101144996486 as u64 as u64;
            *v12 = 4984661550572498243 as u64 as u64;
            *v13 = 1220169704 as u64 as u64;
            *v14 = v15;
            *v16 = v17;
            *v18 = v50;
            *v20 = 229126674 as u64 as u64;
            let mut v131: u8 = ((v109 as u64) << 2 as u64)
                as u8;
            let mut v132: u8 = (v131 as u64
                & 4 as u64 as u64) as u8;
            let mut v133: u8 = v97;
            let mut v134: u8 = (v132 as u64 | v133 as u64) as u8;
            let mut v135: u8 = (v134 as u64
                ^ 4 as u64 as u64) as u8;
            let mut v136: u64 = v135 as u64;
            let mut v137: u64 = (if v102 as i32 != 0 {
                64 as u64
            } else {
                0 as u64
            }) as u64;
            let mut v138: u64 = v96 >> 56 as u64;
            let mut v139: u64 = v138 & 128 as u64 as u64;
            let mut v140: u64 = v101 >> 52 as u64;
            let mut v141: u64 = v140 & 2048 as u64 as u64;
            let mut v142: u64 = v139 | v137;
            let mut v143: u64 = v142 | v141;
            let mut v144: u64 = v143 | v136;
            *v22 = v144;
            *v23 = 2245 as u64 as u64;
            v45 = v114;
        }
    }
    return v45;
}
pub(crate) unsafe fn temari_payload_block_3c1e10(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v27: u32 = v24 as u32;
    let mut v28: u64 = v24 & 4294967295 as u64 as u64;
    let mut v29: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v31: u32 = v30 as u32;
    let mut v32: u8 = ((v31 < 952931889 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u8 = ((v27 < 229126674 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = (if v33 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v35: u64 = v34 | v28;
    let mut v36: u64 = v35 << 3 as u64;
    let mut v37: u64 = v36
        .wrapping_add(18446744071876538224 as u64 as u64);
    let mut v38: u64 = v37.wrapping_add(v1);
    let mut v39: u64 = temari_payload_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39 ^ v7;
    let mut v41: u64 = v39.wrapping_mul(v17);
    let mut v42: u64 = v39.wrapping_mul(v15);
    let mut v43: u64 = v42
        & 524030180497462600 as u64 as u64;
    let mut v44: u64 = v41.wrapping_sub(v43);
    let mut v45: u64 = v44
        .wrapping_add(262015090248731300 as u64 as u64);
    let mut v46: u64 = v3 ^ v45;
    let mut v47: u64 = v46
        ^ 5812533438476699359 as u64 as u64;
    let mut v48: u64 = v35
        .wrapping_add(18446744073480424942 as u64 as u64);
    let mut v49: u64 = v48.wrapping_add(v47);
    let mut v50: u64 = v49
        ^ 1152481699791872094 as u64 as u64;
    let mut v51: u64 = v49 << 1 as u64;
    let mut v52: u64 = v51
        & 2304963399583744188 as u64 as u64;
    let mut v53: u64 = v52.wrapping_add(v50);
    let mut v54: u64 = v53
        .wrapping_add(17294262373917679522 as u64 as u64);
    let mut v55: u64 = v54 >> 32 as u64;
    let mut v56: u64 = v55
        ^ 9232379374085897228 as u64 as u64;
    let mut v57: u64 = v55 << 1 as u64;
    let mut v58: u64 = v13
        .wrapping_add(7515080678 as u64 as u64);
    let mut v59: u64 = v57 & v58;
    let mut v60: u64 = v56.wrapping_add(v53);
    let mut v61: u64 = v60.wrapping_sub(v59);
    let mut v62: u64 = v61
        .wrapping_add(8061882999831782294 as u64 as u64);
    let mut v63: u64 = v62 >> 16 as u64;
    let mut v64: u64 = v62 >> 15 as u64;
    let mut v65: u64 = v63
        ^ 2709491162357940 as u64 as u64;
    let mut v66: u64 = v65.wrapping_add(v61);
    let mut v67: u64 = v64
        & 210517209497238 as u64 as u64;
    let mut v68: u64 = v66.wrapping_sub(v67);
    let mut v69: u64 = v68
        .wrapping_add(8059173508669424354 as u64 as u64);
    let mut v70: u64 = v69 >> 8 as u64;
    let mut v71: u64 = v69 >> 7 as u64;
    let mut v72: u64 = v70
        ^ 13907678616605626386 as u64 as u64;
    let mut v73: u64 = v71
        & 142989253504786394 as u64 as u64;
    let mut v74: u64 = v68
        .wrapping_add(12598238965773349584 as u64 as u64);
    let mut v75: u64 = v74.wrapping_add(v72);
    let mut v76: u64 = v75.wrapping_sub(v73);
    let mut v77: u64 = v76 << 1 as u64;
    let mut v78: u64 = v77
        & 16444986670530299892 as u64 as u64;
    let mut v79: u64 = v76.wrapping_sub(v78);
    let mut v80: u64 = v79
        .wrapping_add(8222493335265149946 as u64 as u64);
    let mut v81: u64 = v45 ^ v80;
    let mut v82: u64 = v81
        ^ 8196260267658463582 as u64 as u64;
    let mut v83: u64 = v48.wrapping_add(v82);
    let mut v84: u64 = v83
        ^ 6628700206581792763 as u64 as u64;
    let mut v85: u64 = v83 << 1 as u64;
    let mut v86: u64 = v85
        & 13257400413163585526 as u64 as u64;
    let mut v87: u64 = v86.wrapping_add(v84);
    let mut v88: u64 = v87
        .wrapping_add(11818043867127758853 as u64 as u64);
    let mut v89: u64 = v88 >> 32 as u64;
    let mut v90: u64 = v88 >> 31 as u64;
    let mut v91: u64 = v89
        ^ 13979775779976781954 as u64 as u64;
    let mut v92: u64 = v90 & 96452346 as u64 as u64;
    let mut v93: u64 = v91.wrapping_add(v87);
    let mut v94: u64 = v93.wrapping_sub(v92);
    let mut v95: u64 = v94
        .wrapping_add(16285012160860528515 as u64 as u64);
    let mut v96: u64 = v95 >> 16 as u64;
    let mut v97: u64 = v95 >> 15 as u64;
    let mut v98: u64 = v96
        ^ 17297201661483156640 as u64 as u64;
    let mut v99: u64 = v98.wrapping_add(v94);
    let mut v100: u64 = v97
        & 560164633573054 as u64 as u64;
    let mut v101: u64 = v99.wrapping_sub(v100);
    let mut v102: u64 = v101
        .wrapping_add(17434554573086923491 as u64 as u64);
    let mut v103: u64 = v102 >> 8 as u64;
    let mut v104: u64 = v102 >> 7 as u64;
    let mut v105: u64 = v103
        ^ 9225641961648554496 as u64 as u64;
    let mut v106: u64 = v104
        & 139575338488298494 as u64 as u64;
    let mut v107: u64 = v101
        .wrapping_add(8208912611438368995 as u64 as u64);
    let mut v108: u64 = v107.wrapping_add(v105);
    let mut v109: u64 = v108.wrapping_sub(v106);
    let mut v110: u64 = v109 << 1 as u64;
    let mut v111: u64 = v110
        & 6826718771458327940 as u64 as u64;
    let mut v112: u64 = v109.wrapping_sub(v111);
    let mut v113: u64 = v112
        .wrapping_add(3413359385729163970 as u64 as u64);
    let mut v114: u64 = v45 ^ v113;
    let mut v115: u64 = v114
        ^ 3241585750796445798 as u64 as u64;
    let mut v116: u64 = v48.wrapping_add(v115);
    let mut v117: u64 = v116
        ^ 6392578100575567198 as u64 as u64;
    let mut v118: u64 = v116 << 1 as u64;
    let mut v119: u64 = v118
        & 12785156201151134396 as u64 as u64;
    let mut v120: u64 = v119.wrapping_add(v117);
    let mut v121: u64 = v120
        .wrapping_add(12054165973133984418 as u64 as u64);
    let mut v122: u64 = v121 >> 32 as u64;
    let mut v123: u64 = v122 << 1 as u64;
    let mut v124: u64 = v13
        .wrapping_add(8050954474 as u64 as u64);
    let mut v125: u64 = v123 & v124;
    let mut v126: u64 = v24.wrapping_add(1 as u64 as u64);
    let mut v127: u64 = v126 & 4294967295 as u64 as u64;
    let mut v128: u64 = v122
        ^ 14286054094355306378 as u64 as u64;
    let mut v129: u64 = v128.wrapping_add(v120);
    let mut v130: u64 = v129.wrapping_sub(v125);
    let mut v131: u64 = v130
        .wrapping_add(16214855952488229656 as u64 as u64);
    let mut v132: u64 = v131 >> 16 as u64;
    let mut v133: u64 = v131 >> 15 as u64;
    let mut v134: u64 = v132
        ^ 9664743082587497480 as u64 as u64;
    let mut v135: u64 = v134.wrapping_add(v130);
    let mut v136: u64 = v133
        & 526385452595182 as u64 as u64;
    let mut v137: u64 = v135.wrapping_sub(v136);
    let mut v138: u64 = v137
        .wrapping_add(6550112869900732176 as u64 as u64);
    let mut v139: u64 = v138 >> 8 as u64;
    let mut v140: u64 = v138 >> 7 as u64;
    let mut v141: u64 = v139
        ^ 3676116135880697904 as u64 as u64;
    let mut v142: u64 = v141.wrapping_add(v137);
    let mut v143: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v144: u32 = (v27 as u64)
        .wrapping_add(723805216 as u64 as u64) as u32;
    let mut v145: u8 = ((v144 > 952931888 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v146: u8 = ((v145 as u64 ^ v32 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v147: u32 = v143 as u32;
    let mut v148: u8 = ((v144 < v147) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v149: u64 = v148 as u64;
    let mut v150: u8 = ((if v146 as i32 != 0 {
        v148 as i32
    } else {
        v32 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v151: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v152: u64 = temari_payload_read_sized::<8>(ctx, v151);
    let mut v153: u64 = v37.wrapping_add(v152);
    temari_payload_write_sized::<8>(ctx, v153, v40);
    let mut v155: u32 = v150 as u32;
    let mut v156: u64 = (if v150 as i32 != 0 {
        66 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v157: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v158: u64 = temari_payload_read_sized::<8>(ctx, v157);
    let mut v159: u64 = (if v150 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v160: u64 = v159.wrapping_add(v158);
    let mut v161: u64 = v160.wrapping_add(v156);
    let mut v162: u64 = v161 & 4294967295 as u64 as u64;
    let mut v163: u64 = v140
        & 141757508183109534 as u64 as u64;
    let mut v164: u64 = v142.wrapping_sub(v163);
    let mut v165: u64 = v164 << 1 as u64;
    let mut v166: u64 = v165
        .wrapping_add(5747993468040068544 as u64 as u64);
    let mut v167: u64 = v166
        & 11966400760387016950 as u64 as u64;
    let mut v168: u64 = v164
        .wrapping_add(8857197114213542747 as u64 as u64);
    let mut v169: u64 = v168.wrapping_sub(v167);
    let mut v170: u64 = v80 ^ v19;
    let mut v171: u64 = v170 ^ v113;
    let mut v172: u32 = v158 as u32;
    let mut v173: u32 = (v155 as u64).wrapping_add(v172 as u64)
        as u32;
    let mut v174: u64 = v173 as u64;
    let mut v175: u64 = v171 ^ v169;
    let mut v176: u64 = v175 & 4294967295 as u64 as u64;
    let mut v177: u64 = v176 ^ 3694423363 as u64 as u64;
    let mut v178: u64 = v173 as i32 as u64;
    let mut v179: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v180: u64 = v178 << 2 as u64;
    let mut v181: u64 = v179.wrapping_add(v180);
    let mut v182: u64 = temari_payload_read_sized::<4>(ctx, v181);
    let mut v183: u64 = v182 << 32 as u64;
    let mut v184: u64 = (v183 as i64 >> 32 as u64)
        as u64;
    let mut v185: u64 = p1
        .wrapping_add(3939856 as u64 as u64);
    let mut v186: u64 = v184.wrapping_add(v185);
    let mut v187: u8 = ((v186 < v184) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v188: u64 = (18446744073705611759 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v189: u64 = v188 ^ v184;
    let mut v190: u64 = v186 ^ v184;
    let mut v191: u64 = v190 & v189;
    let mut v192: u8 = ((v186 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v193: u8 = v186 as u8;
    let mut v194: u8 = (v193 as u64 >> 4 as u64)
        as u8;
    let mut v195: u8 = (v194 as u64 ^ v193 as u64) as u8;
    let mut v196: u8 = (v195 as u64 >> 2 as u64)
        as u8;
    let mut v197: u8 = (v196 as u64 ^ v195 as u64) as u8;
    let mut v198: u8 = (v197 as u64 >> 1 as u64)
        as u8;
    let mut v199: u8 = (v198 as u64 ^ v197 as u64) as u8;
    *p0 = v186;
    *v0 = v174;
    *v2 = v169;
    *v4 = v185;
    *v5 = v158;
    *v6 = v149;
    *v8 = v9;
    *v10 = v11;
    *v12 = v163;
    *v14 = v176;
    *v16 = v113;
    *v18 = v177;
    *v20 = v35;
    *v21 = v40;
    *v22 = v162;
    *v23 = v127;
    let mut v216: u8 = ((v199 as u64) << 2 as u64)
        as u8;
    let mut v217: u8 = (v216 as u64
        & 4 as u64 as u64) as u8;
    let mut v218: u8 = v187;
    let mut v219: u8 = (v217 as u64 | v218 as u64) as u8;
    let mut v220: u8 = (v219 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v221: u64 = v220 as u64;
    let mut v222: u64 = (if v192 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v223: u64 = v186 >> 56 as u64;
    let mut v224: u64 = v223 & 128 as u64 as u64;
    let mut v225: u64 = v191 >> 52 as u64;
    let mut v226: u64 = v225 & 2048 as u64 as u64;
    let mut v227: u64 = v224 | v222;
    let mut v228: u64 = v227 | v226;
    let mut v229: u64 = v228 | v221;
    *v25 = v229;
    *v26 = 2245 as u64 as u64;
    let mut v232: u64 = v186.wrapping_sub(p1);
    return v232;
}
pub(crate) unsafe fn temari_payload_block_3c2528(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709531256 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v31, v30);
    let mut v33: u64 = v24 << 32 as u64;
    let mut v34: u64 = v24
        .wrapping_add(4294967291 as u64 as u64);
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    let mut v36: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v37: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u64 = temari_payload_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = (v40 as i64 >> 32 as u64)
        as u64;
    let mut v42: u64 = p1
        .wrapping_add(3941672 as u64 as u64);
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u8 = ((v43 < v42) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v45: u64 = (18446744073705609943 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v46: u64 = v45 ^ v41;
    let mut v47: u64 = v43 ^ v42;
    let mut v48: u64 = v47 & v46;
    let mut v49: u8 = ((v43 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = v43 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = (v51 as u64 ^ v50 as u64) as u8;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = (v53 as u64 ^ v52 as u64) as u8;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = (v55 as u64 ^ v54 as u64) as u8;
    let mut v57: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v57, 7918808702 as u64);
    let mut v59: u64 = v43.wrapping_sub(p1);
    *p0 = 7918808702 as u64 as u64;
    *v0 = v1;
    *v2 = v3;
    *v4 = v41;
    *v5 = v6;
    *v7 = v43;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = 4984661550572498243 as u64 as u64;
    *v21 = v22;
    *v23 = v35;
    *v25 = v26;
    let mut v76: u8 = ((v56 as u64) << 2 as u64)
        as u8;
    let mut v77: u8 = (v76 as u64 & 4 as u64 as u64)
        as u8;
    let mut v78: u8 = v44;
    let mut v79: u8 = (v77 as u64 | v78 as u64) as u8;
    let mut v80: u8 = (v79 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v49 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v43 >> 56 as u64;
    let mut v84: u64 = v83 & 128 as u64 as u64;
    let mut v85: u64 = v48 >> 52 as u64;
    let mut v86: u64 = v85 & 2048 as u64 as u64;
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v27 = v89;
    *v28 = 2245 as u64 as u64;
    return v59;
}
pub(crate) unsafe fn temari_payload_block_3c2580(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v17;
    let mut v21: u32 = v20 as u32;
    let mut v22: u8 = ((v21 < 229126674 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v23: u64 = v20 & 4294967295 as u64 as u64;
    let mut v24: u64 = *v16;
    let mut v25: u64 = *v12;
    let mut v26: u64 = *v1;
    let mut v27: u64 = (if v22 as i32 != 0 {
        4294967296 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v28: u64 = v27 | v23;
    let mut v29: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v28 << 3 as u64;
    let mut v32: u64 = v31
        .wrapping_add(18446744071876538224 as u64 as u64);
    let mut v33: u64 = v32.wrapping_add(v30);
    let mut v34: u64 = temari_payload_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34.wrapping_mul(v14);
    let mut v36: u64 = v34
        .wrapping_mul(745951064290220678 as u64 as u64);
    let mut v37: u64 = v36
        & 1542048186241424794 as u64 as u64;
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38
        .wrapping_add(771024093120712397 as u64 as u64);
    let mut v40: u64 = v26 ^ v39;
    let mut v41: u64 = v40
        ^ 6465941290500539062 as u64 as u64;
    let mut v42: u64 = v28
        .wrapping_add(18446744073480424942 as u64 as u64);
    let mut v43: u64 = v42.wrapping_add(v41);
    let mut v44: u64 = v43
        ^ 18352977447212744090 as u64 as u64;
    let mut v45: u64 = v43 << 1 as u64;
    let mut v46: u64 = v45
        & 18259210820715936564 as u64 as u64;
    let mut v47: u64 = v46.wrapping_add(v44);
    let mut v48: u64 = v47
        .wrapping_add(93766626496807526 as u64 as u64);
    let mut v49: u64 = v48 >> 32 as u64;
    let mut v50: u64 = v49
        ^ 432359033580570816 as u64 as u64;
    let mut v51: u64 = v49 << 1 as u64;
    let mut v52: u64 = v6
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v53: u64 = temari_payload_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v51 & v53;
    let mut v55: u64 = v50.wrapping_add(v47);
    let mut v56: u64 = v55.wrapping_sub(v54);
    let mut v57: u64 = v56
        .wrapping_add(18108151666625788326 as u64 as u64);
    let mut v58: u64 = v57 >> 16 as u64;
    let mut v59: u64 = v57 >> 15 as u64;
    let mut v60: u64 = v58
        ^ 11205281485391667522 as u64 as u64;
    let mut v61: u64 = v60.wrapping_add(v56);
    let mut v62: u64 = v59
        & 474674919095674 as u64 as u64;
    let mut v63: u64 = v61.wrapping_sub(v62);
    let mut v64: u64 = v63
        .wrapping_add(6902870181234120804 as u64 as u64);
    let mut v65: u64 = v64 >> 8 as u64;
    let mut v66: u64 = v64 >> 7 as u64;
    let mut v67: u64 = v65
        ^ 9404078972125886882 as u64 as u64;
    let mut v68: u64 = v66
        & 70931693685345466 as u64 as u64;
    let mut v69: u64 = v63
        .wrapping_add(15945535282817785538 as u64 as u64);
    let mut v70: u64 = v69.wrapping_add(v67);
    let mut v71: u64 = v70.wrapping_sub(v68);
    let mut v72: u64 = v71 << 1 as u64;
    let mut v73: u64 = v72
        & 15506996710492955352 as u64 as u64;
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u64 = v74
        .wrapping_add(7753498355246477676 as u64 as u64);
    let mut v76: u64 = v39 ^ v75;
    let mut v77: u64 = v76
        ^ 7001637265909809057 as u64 as u64;
    let mut v78: u64 = v42.wrapping_add(v77);
    let mut v79: u64 = v78
        ^ 7439865757426253735 as u64 as u64;
    let mut v80: u64 = v78 << 1 as u64;
    let mut v81: u64 = v80
        & 14879731514852507470 as u64 as u64;
    let mut v82: u64 = v81.wrapping_add(v79);
    let mut v83: u64 = v82
        .wrapping_add(11006878316283297881 as u64 as u64);
    let mut v84: u64 = v83 >> 32 as u64;
    let mut v85: u64 = v84
        ^ 867118876839174272 as u64 as u64;
    let mut v86: u64 = v84 << 1 as u64;
    let mut v87: u64 = v86 & 6709722878 as u64 as u64;
    let mut v88: u64 = v85.wrapping_add(v82);
    let mut v89: u64 = v88.wrapping_sub(v87);
    let mut v90: u64 = v89
        .wrapping_add(10139759439444123609 as u64 as u64);
    let mut v91: u64 = v90 >> 16 as u64;
    let mut v92: u64 = v90 >> 15 as u64;
    let mut v93: u64 = v91
        ^ 4702946170794934273 as u64 as u64;
    let mut v94: u64 = v93.wrapping_add(v89);
    let mut v95: u64 = v92
        & 438430126833660 as u64 as u64;
    let mut v96: u64 = v94.wrapping_sub(v95);
    let mut v97: u64 = v96
        .wrapping_add(5436813268649189336 as u64 as u64);
    let mut v98: u64 = v97 >> 8 as u64;
    let mut v99: u64 = v97 >> 7 as u64;
    let mut v100: u64 = v98
        ^ 1708735651418420 as u64 as u64;
    let mut v101: u64 = v99
        & 140697716773019030 as u64 as u64;
    let mut v102: u64 = v96
        .wrapping_add(5435104532997770916 as u64 as u64);
    let mut v103: u64 = v102.wrapping_add(v100);
    let mut v104: u64 = v103.wrapping_sub(v101);
    let mut v105: u64 = v104 << 1 as u64;
    let mut v106: u64 = v105
        & 13514949678273282508 as u64 as u64;
    let mut v107: u64 = v104.wrapping_sub(v106);
    let mut v108: u64 = v107
        .wrapping_add(6757474839136641254 as u64 as u64);
    let mut v109: u64 = v39 ^ v108;
    let mut v110: u64 = v109
        ^ 6301773669389266475 as u64 as u64;
    let mut v111: u64 = v42.wrapping_add(v110);
    let mut v112: u64 = v111
        ^ 5762283865720380395 as u64 as u64;
    let mut v113: u64 = v111 << 1 as u64;
    let mut v114: u64 = v113
        & 11524567731440760790 as u64 as u64;
    let mut v115: u64 = v114.wrapping_add(v112);
    let mut v116: u64 = v115
        .wrapping_add(12684460207989171221 as u64 as u64);
    let mut v117: u64 = v116 >> 32 as u64;
    let mut v118: u64 = v117 << 1 as u64;
    let mut v119: u64 = v118 & 8539594686 as u64 as u64;
    let mut v120: u64 = v117
        ^ 4612392076716281888 as u64 as u64;
    let mut v121: u64 = v120.wrapping_add(v115);
    let mut v122: u64 = v121.wrapping_sub(v119);
    let mut v123: u64 = v122
        .wrapping_add(8072068131272889333 as u64 as u64);
    let mut v124: u64 = v123 >> 16 as u64;
    let mut v125: u64 = v123 >> 15 as u64;
    let mut v126: u64 = v124
        ^ 595337391536939008 as u64 as u64;
    let mut v127: u64 = v126.wrapping_add(v122);
    let mut v128: u64 = v125
        & 527318365618174 as u64 as u64;
    let mut v129: u64 = v127.wrapping_sub(v128);
    let mut v130: u64 = v129
        .wrapping_add(7476730739735950325 as u64 as u64);
    let mut v131: u64 = v130 >> 8 as u64;
    let mut v132: u64 = v130 >> 7 as u64;
    let mut v133: u64 = v131
        ^ 391815927684930352 as u64 as u64;
    let mut v134: u64 = v133.wrapping_add(v129);
    let mut v135: u64 = v34
        ^ 289360691352306692 as u64 as u64;
    let mut v136: u64 = v132
        & 81059273085274526 as u64 as u64;
    let mut v137: u64 = v134.wrapping_sub(v136);
    let mut v138: u64 = v137 << 1 as u64;
    let mut v139: u64 = v138
        .wrapping_add(14169829624102039946 as u64 as u64);
    let mut v140: u64 = v139
        & 11966400760387016950 as u64 as u64;
    let mut v141: u64 = v137
        .wrapping_add(13068115192244528448 as u64 as u64);
    let mut v142: u64 = v141.wrapping_sub(v140);
    let mut v143: u64 = v20.wrapping_add(1 as u64 as u64);
    let mut v144: u64 = v143 & 4294967295 as u64 as u64;
    let mut v145: u32 = (v21 as u64)
        .wrapping_add(4065840623 as u64 as u64) as u32;
    let mut v146: u64 = v75 ^ v25;
    let mut v147: u64 = v146 ^ v108;
    let mut v148: u64 = v147 ^ v142;
    let mut v149: u64 = v148 & 4294967295 as u64 as u64;
    let mut v150: u64 = v149 ^ 2063670769 as u64 as u64;
    let mut v151: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v152: u64 = temari_payload_read_sized::<4>(ctx, v151);
    let mut v153: u32 = v152 as u32;
    let mut v154: u8 = ((v145 < v153) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v155: u64 = v6
        .wrapping_add(18446744073709546456 as u64 as u64);
    let mut v156: u64 = temari_payload_read_sized::<8>(ctx, v155);
    let mut v157: u64 = (if v154 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v158: u8 = ((v154 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v159: u64 = v158 as u64;
    let mut v160: u64 = v157 | v159;
    let mut v161: u64 = v160 << 1 as u64;
    let mut v162: u64 = v161.wrapping_add(v24);
    let mut v163: u64 = v162 & 4294967295 as u64 as u64;
    let mut v164: u64 = v154 as u64;
    let mut v165: u64 = v24.wrapping_add(v164);
    let mut v166: u64 = v32.wrapping_add(v156);
    temari_payload_write_sized::<8>(ctx, v166, v135);
    let mut v168: u64 = v165 << 32 as u64;
    let mut v169: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v170: u64 = (v168 as i64 >> 30 as u64)
        as u64;
    let mut v171: u64 = v169.wrapping_add(v170);
    let mut v172: u64 = temari_payload_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v172 << 32 as u64;
    let mut v174: u64 = (v173 as i64 >> 32 as u64)
        as u64;
    let mut v175: u64 = p1
        .wrapping_add(3941760 as u64 as u64);
    let mut v176: u64 = v174.wrapping_add(v175);
    let mut v177: u8 = ((v176 < v174) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v178: u64 = (18446744073705609855 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v179: u64 = v178 ^ v174;
    let mut v180: u64 = v176 ^ v174;
    let mut v181: u64 = v180 & v179;
    let mut v182: u8 = ((v176 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v183: u8 = v176 as u8;
    let mut v184: u8 = (v183 as u64 >> 4 as u64)
        as u8;
    let mut v185: u8 = (v184 as u64 ^ v183 as u64) as u8;
    let mut v186: u8 = (v185 as u64 >> 2 as u64)
        as u8;
    let mut v187: u8 = (v186 as u64 ^ v185 as u64) as u8;
    let mut v188: u8 = (v187 as u64 >> 1 as u64)
        as u8;
    let mut v189: u8 = (v188 as u64 ^ v187 as u64) as u8;
    *p0 = v144;
    *v0 = v75;
    *v1 = v142;
    *v2 = v176;
    *v3 = v175;
    *v4 = v156;
    *v5 = v6;
    *v7 = v8;
    *v9 = v135;
    *v10 = v110;
    *v11 = v149;
    *v12 = v150;
    *v13 = v14;
    *v15 = v28;
    *v16 = v163;
    *v17 = v144;
    let mut v206: u8 = ((v189 as u64) << 2 as u64)
        as u8;
    let mut v207: u8 = (v206 as u64
        & 4 as u64 as u64) as u8;
    let mut v208: u8 = v177;
    let mut v209: u8 = (v207 as u64 | v208 as u64) as u8;
    let mut v210: u8 = (v209 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v211: u64 = v210 as u64;
    let mut v212: u64 = (if v182 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v213: u64 = v176 >> 56 as u64;
    let mut v214: u64 = v213 & 128 as u64 as u64;
    let mut v215: u64 = v181 >> 52 as u64;
    let mut v216: u64 = v215 & 2048 as u64 as u64;
    let mut v217: u64 = v214 | v212;
    let mut v218: u64 = v217 | v216;
    let mut v219: u64 = v218 | v211;
    *v18 = v219;
    *v19 = 2245 as u64 as u64;
    let mut v222: u64 = v176.wrapping_sub(p1);
    return v222;
}
pub(crate) unsafe fn temari_payload_block_3c2984(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v24: u64 = v20.wrapping_add(3 as u64 as u64);
    let mut v25: u64 = v24 & 4294967295 as u64 as u64;
    let mut v26: u64 = v2 >> 28 as u64;
    let mut v27: u64 = v2 >> 27 as u64;
    let mut v28: u64 = v26
        ^ 18147087607710520931 as u64 as u64;
    let mut v29: u64 = v27 & 136230207484 as u64 as u64;
    let mut v30: u64 = v29 ^ 67461370680 as u64 as u64;
    let mut v31: u64 = v2
        ^ 9216676671683760245 as u64 as u64;
    let mut v32: u64 = v31
        .wrapping_add(299656432872456194 as u64 as u64);
    let mut v33: u64 = v32.wrapping_add(v28);
    let mut v34: u64 = v33.wrapping_add(v30);
    let mut v35: u64 = v34
        ^ 8781733310146280183 as u64 as u64;
    let mut v36: u64 = v34 << 1 as u64;
    let mut v37: u64 = v36
        & 17563466620292560366 as u64 as u64;
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u64 = v38
        .wrapping_add(9665010763563271433 as u64 as u64);
    let mut v40: u64 = v39 >> 14 as u64;
    let mut v41: u64 = v39 >> 13 as u64;
    let mut v42: u64 = v40
        ^ 10558724514140693072 as u64 as u64;
    let mut v43: u64 = v41
        & 2181424272554846 as u64 as u64;
    let mut v44: u64 = v42.wrapping_add(v38);
    let mut v45: u64 = v44.wrapping_sub(v43);
    let mut v46: u64 = v45
        .wrapping_add(17553030323132129977 as u64 as u64);
    let mut v47: u64 = v46 >> 4 as u64;
    let mut v48: u64 = v46 >> 3 as u64;
    let mut v49: u64 = v47
        ^ 597149455158608384 as u64 as u64;
    let mut v50: u64 = v48
        & 1111544098896477182 as u64 as u64;
    let mut v51: u64 = v45
        .wrapping_add(16955880867973521593 as u64 as u64);
    let mut v52: u64 = v51.wrapping_add(v49);
    let mut v53: u64 = v52.wrapping_sub(v50);
    let mut v54: u64 = v53 << 1 as u64;
    let mut v55: u64 = v54
        & 15095900761331622994 as u64 as u64;
    let mut v56: u64 = v53.wrapping_sub(v55);
    let mut v57: u64 = v56
        .wrapping_add(7547950380665811497 as u64 as u64);
    let mut v58: u64 = v57
        ^ 17687935316564321531 as u64 as u64;
    let mut v59: u64 = v58 << 1 as u64;
    let mut v60: u64 = v59
        .wrapping_add(847329516 as u64 as u64);
    let mut v61: u64 = v60
        & 89748019942501136 as u64 as u64;
    let mut v62: u64 = v58
        .wrapping_add(44874010394915326 as u64 as u64);
    let mut v63: u64 = v62.wrapping_sub(v61);
    let mut v64: u64 = v57
        ^ 17687935316677605518 as u64 as u64;
    let mut v65: u64 = v64 << 1 as u64;
    let mut v66: u64 = v65.wrapping_add(2 as u64 as u64);
    let mut v67: u64 = v66
        & 1113243527199146798 as u64 as u64;
    let mut v68: u64 = v64
        .wrapping_add(556621763599573400 as u64 as u64);
    let mut v69: u64 = v68.wrapping_sub(v67);
    let mut v70: u64 = v69 ^ v63;
    let mut v71: u64 = v70 ^ v57;
    let mut v72: u64 = v71
        ^ 982132906081727342 as u64 as u64;
    let mut v73: u64 = v72
        .wrapping_add(423664757 as u64 as u64);
    let mut v74: u64 = v73
        ^ 14942801602027125759 as u64 as u64;
    let mut v75: u64 = v73 << 1 as u64;
    let mut v76: u64 = v75
        & 11438859130344699902 as u64 as u64;
    let mut v77: u64 = v74
        .wrapping_add(3503942471682425857 as u64 as u64);
    let mut v78: u64 = v77.wrapping_add(v76);
    let mut v79: u64 = v78 >> 31 as u64;
    let mut v80: u64 = v78 >> 30 as u64;
    let mut v81: u64 = v79
        ^ 1470730994653856144 as u64 as u64;
    let mut v82: u64 = v80 & 16089349342 as u64 as u64;
    let mut v83: u64 = v57
        ^ 758808757031946097 as u64 as u64;
    let mut v84: u64 = v83
        .wrapping_add(16976013079055695472 as u64 as u64);
    let mut v85: u64 = v84.wrapping_add(v81);
    let mut v86: u64 = v85.wrapping_sub(v82);
    let mut v87: u64 = v86
        ^ 6899345295731570558 as u64 as u64;
    let mut v88: u64 = v86 << 1 as u64;
    let mut v89: u64 = v88
        & 13798690591463141116 as u64 as u64;
    let mut v90: u64 = v89.wrapping_add(v87);
    let mut v91: u64 = v90
        .wrapping_add(11547398777977981058 as u64 as u64);
    let mut v92: u64 = v91 >> 15 as u64;
    let mut v93: u64 = v91 >> 14 as u64;
    let mut v94: u64 = v92
        ^ 1531229682268381824 as u64 as u64;
    let mut v95: u64 = v93
        & 1114281982016254 as u64 as u64;
    let mut v96: u64 = v94.wrapping_add(v90);
    let mut v97: u64 = v96.wrapping_sub(v95);
    let mut v98: u64 = v97
        .wrapping_add(10016169095709599234 as u64 as u64);
    let mut v99: u64 = v98 >> 2 as u64;
    let mut v100: u64 = v98 >> 1 as u64;
    let mut v101: u64 = v99
        ^ 12631576332625768443 as u64 as u64;
    let mut v102: u64 = v100
        & 6816408591541985270 as u64 as u64;
    let mut v103: u64 = v97
        .wrapping_add(10892024815901757757 as u64 as u64);
    let mut v104: u64 = v103.wrapping_add(v101);
    let mut v105: u64 = v104.wrapping_add(v102);
    let mut v106: u64 = v105 << 1 as u64;
    let mut v107: u64 = v106
        .wrapping_add(9878624041783249300 as u64 as u64);
    let mut v108: u64 = v107
        & 16263957000153260320 as u64 as u64;
    let mut v109: u64 = v105.wrapping_sub(v108);
    let mut v110: u64 = v109
        .wrapping_add(13071290520968254810 as u64 as u64);
    let mut v111: u64 = v7
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v112: u64 = temari_payload_read_sized::<8>(ctx, v111);
    let mut v113: u64 = v110
        ^ 12490136290369401766 as u64 as u64;
    let mut v114: u64 = v57 ^ v14;
    let mut v115: u64 = v114 ^ v110;
    let mut v116: u32 = v115 as u32;
    let mut v117: u64 = v110 >> 25 as u64;
    let mut v118: u64 = v110 >> 24 as u64;
    let mut v119: u64 = v117
        ^ 5181087464185731084 as u64 as u64;
    let mut v120: u64 = v118 & 684777469910 as u64 as u64;
    let mut v121: u64 = v120 ^ 606762747846 as u64 as u64;
    let mut v122: u64 = v119.wrapping_add(v113);
    let mut v123: u64 = v122.wrapping_add(v121);
    let mut v124: u64 = v123
        .wrapping_add(13265656374996141077 as u64 as u64);
    let mut v125: u64 = v124
        ^ 16032460149339586013 as u64 as u64;
    let mut v126: u64 = v124 << 1 as u64;
    let mut v127: u64 = v126
        & 13618176224969620410 as u64 as u64;
    let mut v128: u64 = v127.wrapping_add(v125);
    let mut v129: u64 = v128
        .wrapping_add(2414283924369965603 as u64 as u64);
    let mut v130: u64 = v129 >> 15 as u64;
    let mut v131: u64 = v129 >> 14 as u64;
    let mut v132: u64 = v130
        ^ 8574839353804324043 as u64 as u64;
    let mut v133: u64 = v131
        & 1097226488641942 as u64 as u64;
    let mut v134: u64 = v112
        .wrapping_add(9 as u64 as u64);
    let mut v135: u64 = temari_payload_read_sized::<1>(ctx, v134);
    let mut v136: u64 = v132.wrapping_add(v128);
    let mut v137: u64 = v136.wrapping_add(v133);
    let mut v138: u64 = v137
        .wrapping_add(12286188644275193176 as u64 as u64);
    let mut v139: u64 = v138 >> 5 as u64;
    let mut v140: u64 = v138 >> 4 as u64;
    let mut v141: u32 = v139 as u32;
    let mut v142: u32 = (v141 as u64
        ^ 2144726462 as u64 as u64) as u32;
    let mut v143: u64 = v142 as u64;
    let mut v144: u32 = v140 as u32;
    let mut v145: u32 = (v144 as u64
        & 4289452924 as u64 as u64) as u32;
    let mut v146: u64 = v135
        .wrapping_add(10 as u64 as u64);
    let mut v147: u64 = v146 & 15 as u64 as u64;
    let mut v148: u32 = v137 as u32;
    let mut v149: u32 = (v142 as u64).wrapping_add(v148 as u64)
        as u32;
    let mut v150: u32 = (v149 as u64).wrapping_add(v145 as u64)
        as u32;
    let mut v151: u64 = v147.wrapping_add(v112);
    let mut v152: u64 = temari_payload_read_sized::<1>(ctx, v151);
    let mut v153: u32 = ((v150 as u64) << 1 as u64)
        as u32;
    let mut v154: u32 = (v153 as u64)
        .wrapping_add(859844404 as u64 as u64) as u32;
    let mut v155: u32 = (v154 as u64
        & 1991276898 as u64 as u64) as u32;
    let mut v156: u32 = (v150 as u64).wrapping_sub(v155 as u64)
        as u32;
    let mut v157: u32 = (v156 as u64)
        .wrapping_add(3573044299 as u64 as u64) as u32;
    let mut v158: u64 = v157 as u64;
    let mut v159: u64 = v152
        .wrapping_add(13 as u64 as u64);
    let mut v160: u64 = v159 & 15 as u64 as u64;
    let mut v161: u64 = v160.wrapping_add(v112);
    let mut v162: u64 = temari_payload_read_sized::<1>(ctx, v161);
    let mut v163: u64 = v162
        .wrapping_add(9 as u64 as u64);
    let mut v164: u64 = v163 & 15 as u64 as u64;
    let mut v165: u64 = v164.wrapping_add(v112);
    let mut v166: u64 = temari_payload_read_sized::<1>(ctx, v165);
    let mut v167: u64 = v166
        .wrapping_add(15 as u64 as u64);
    let mut v168: u64 = v167 & 15 as u64 as u64;
    let mut v169: u64 = v167 << 1 as u64;
    let mut v170: u64 = v169 & 14 as u64 as u64;
    let mut v171: u64 = v168.wrapping_sub(v170);
    let mut v172: u32 = (v157 as u64 ^ v116 as u64) as u32;
    let mut v173: u32 = (v172 as u64
        ^ 4227957318 as u64 as u64) as u32;
    let mut v174: u64 = v173 as u64;
    let mut v175: u32 = v171 as u32;
    let mut v176: u32 = (v175 as u64)
        .wrapping_add(103 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        ^ 2009978842 as u64 as u64) as u32;
    let mut v178: u32 = ((v176 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 378 as u64 as u64) as u32;
    let mut v180: u32 = (v179 as u64
        ^ 74 as u64 as u64) as u32;
    let mut v181: u32 = (v177 as u64)
        .wrapping_add(3155098247 as u64 as u64) as u32;
    let mut v182: u32 = (v181 as u64).wrapping_add(v180 as u64)
        as u32;
    let mut v183: u64 = v182 as u64;
    let mut v184: u64 = v20 << 32 as u64;
    let mut v185: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v186: u64 = (v184 as i64 >> 30 as u64)
        as u64;
    let mut v187: u64 = v185.wrapping_add(v186);
    let mut v188: u64 = temari_payload_read_sized::<4>(ctx, v187);
    let mut v189: u64 = v188 << 32 as u64;
    let mut v190: u64 = (v189 as i64 >> 32 as u64)
        as u64;
    let mut v191: u64 = p1
        .wrapping_add(3942788 as u64 as u64);
    let mut v192: u64 = v190.wrapping_add(v191);
    let mut v193: u8 = ((v192 < v191) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v194: u64 = (18446744073705608827 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v195: u64 = v194 ^ v190;
    let mut v196: u64 = v192 ^ v191;
    let mut v197: u64 = v196 & v195;
    let mut v198: u8 = ((v192 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v199: u8 = v192 as u8;
    let mut v200: u8 = (v199 as u64 >> 4 as u64)
        as u8;
    let mut v201: u8 = (v200 as u64 ^ v199 as u64) as u8;
    let mut v202: u8 = (v201 as u64 >> 2 as u64)
        as u8;
    let mut v203: u8 = (v202 as u64 ^ v201 as u64) as u8;
    let mut v204: u8 = (v203 as u64 >> 1 as u64)
        as u8;
    let mut v205: u8 = (v204 as u64 ^ v203 as u64) as u8;
    let mut v206: u64 = v192.wrapping_sub(p1);
    *p0 = 214899103 as u64 as u64;
    *v0 = 17179869180 as u64 as u64;
    *v1 = v192;
    *v3 = v143;
    *v4 = v158;
    *v5 = v123;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v112;
    *v13 = v174;
    *v15 = v183;
    *v16 = v25;
    *v17 = v18;
    *v19 = v20;
    *v21 = 1437341558 as u64 as u64;
    let mut v223: u8 = ((v205 as u64) << 2 as u64)
        as u8;
    let mut v224: u8 = (v223 as u64
        & 4 as u64 as u64) as u8;
    let mut v225: u8 = v193;
    let mut v226: u8 = (v224 as u64 | v225 as u64) as u8;
    let mut v227: u8 = (v226 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = (if v198 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v230: u64 = v192 >> 56 as u64;
    let mut v231: u64 = v230 & 128 as u64 as u64;
    let mut v232: u64 = v197 >> 52 as u64;
    let mut v233: u64 = v232 & 2048 as u64 as u64;
    let mut v234: u64 = v231 | v229;
    let mut v235: u64 = v234 | v233;
    let mut v236: u64 = v235 | v228;
    *v22 = v236;
    *v23 = 2245 as u64 as u64;
    return v206;
}
pub(crate) unsafe fn temari_payload_block_3c2dd0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v23: u32 = v15 as u32;
    let mut v24: u8 = ((v23 < 870109764 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v25: u64 = *v20;
    let mut v26: u32 = v25 as u32;
    let mut v27: u64 = *p0;
    let mut v28: u64 = v25
        .wrapping_add(2857625738 as u64 as u64);
    let mut v29: u64 = v28 & 4294967295 as u64 as u64;
    let mut v30: u64 = v29.wrapping_add(v11);
    let mut v31: u64 = temari_payload_read_sized::<1>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = (v32 as u64
        & 255 as u64 as u64) as u32;
    let mut v34: u32 = (v33 as u64
        ^ 4208983679 as u64 as u64) as u32;
    let mut v35: u32 = ((v32 as u64) << 1 as u64)
        as u32;
    let mut v36: u32 = (v35 as u64
        & 254 as u64 as u64) as u32;
    let mut v37: u32 = (v36 as u64).wrapping_add(v34 as u64) as u32;
    let mut v38: u32 = (v37 as u64)
        .wrapping_mul(1232029497 as u64 as u64) as u32;
    let mut v39: u32 = (v37 as u64)
        .wrapping_mul(2464058994 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64)
        .wrapping_add(3908319602 as u64 as u64) as u32;
    let mut v41: u32 = (v40 as u64
        & 2931150350 as u64 as u64) as u32;
    let mut v42: u32 = (v38 as u64).wrapping_sub(v41 as u64) as u32;
    let mut v43: u32 = (v42 as u64)
        .wrapping_add(3419734976 as u64 as u64) as u32;
    let mut v44: u32 = v27 as u32;
    let mut v45: u32 = (v43 as u64 ^ v44 as u64) as u32;
    let mut v46: u32 = (v45 as u64
        ^ 1971649580 as u64 as u64) as u32;
    let mut v47: u32 = (v26 as u64)
        .wrapping_add(2857625738 as u64 as u64) as u32;
    let mut v48: u32 = (v47 as u64).wrapping_add(v46 as u64) as u32;
    let mut v49: u32 = (v48 as u64
        ^ 1744281053 as u64 as u64) as u32;
    let mut v50: u32 = ((v48 as u64) << 1 as u64)
        as u32;
    let mut v51: u32 = (v50 as u64
        & 3488562106 as u64 as u64) as u32;
    let mut v52: u32 = (v51 as u64).wrapping_add(v49 as u64) as u32;
    let mut v53: u32 = (v52 as u64)
        .wrapping_add(2550686243 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64 >> 16 as u64)
        as u32;
    let mut v55: u32 = (v54 as u64
        ^ 3877562213 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64).wrapping_add(v52 as u64) as u32;
    let mut v57: u32 = (v53 as u64 >> 15 as u64)
        as u32;
    let mut v58: u32 = (v57 as u64
        & 118474 as u64 as u64) as u32;
    let mut v59: u32 = (v56 as u64).wrapping_add(v58 as u64) as u32;
    let mut v60: u32 = (v59 as u64)
        .wrapping_add(2968091326 as u64 as u64) as u32;
    let mut v61: u32 = (v60 as u64 >> 8 as u64)
        as u32;
    let mut v62: u32 = (v61 as u64
        ^ 19682387 as u64 as u64) as u32;
    let mut v63: u32 = (v60 as u64 >> 7 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        & 27744088 as u64 as u64) as u32;
    let mut v65: u32 = (v59 as u64)
        .wrapping_add(2948408939 as u64 as u64) as u32;
    let mut v66: u32 = (v65 as u64).wrapping_add(v62 as u64) as u32;
    let mut v67: u32 = (v66 as u64).wrapping_sub(v64 as u64) as u32;
    let mut v68: u32 = ((v67 as u64) << 1 as u64)
        as u32;
    let mut v69: u32 = (v68 as u64
        & 2124460502 as u64 as u64) as u32;
    let mut v70: u32 = (v67 as u64).wrapping_sub(v69 as u64) as u32;
    let mut v71: u32 = (v70 as u64)
        .wrapping_add(1062230251 as u64 as u64) as u32;
    let mut v72: u32 = (v43 as u64 ^ v71 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 1745534956 as u64 as u64) as u32;
    let mut v74: u32 = (v47 as u64).wrapping_add(v73 as u64) as u32;
    let mut v75: u32 = (v74 as u64
        ^ 844578670 as u64 as u64) as u32;
    let mut v76: u32 = ((v74 as u64) << 1 as u64)
        as u32;
    let mut v77: u32 = (v76 as u64
        & 1689157340 as u64 as u64) as u32;
    let mut v78: u32 = (v77 as u64).wrapping_add(v75 as u64) as u32;
    let mut v79: u32 = (v78 as u64)
        .wrapping_add(3450388626 as u64 as u64) as u32;
    let mut v80: u32 = (v79 as u64 >> 16 as u64)
        as u32;
    let mut v81: u32 = (v80 as u64
        ^ 2145794463 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64).wrapping_add(v78 as u64) as u32;
    let mut v83: u32 = (v79 as u64 >> 15 as u64)
        as u32;
    let mut v84: u32 = (v83 as u64
        & 29502 as u64 as u64) as u32;
    let mut v85: u32 = (v82 as u64).wrapping_add(v84 as u64) as u32;
    let mut v86: u32 = (v85 as u64)
        .wrapping_add(1304594163 as u64 as u64) as u32;
    let mut v87: u32 = (v86 as u64 >> 8 as u64)
        as u32;
    let mut v88: u32 = (v87 as u64
        ^ 2432697508 as u64 as u64) as u32;
    let mut v89: u32 = (v86 as u64 >> 7 as u64)
        as u32;
    let mut v90: u32 = (v89 as u64
        & 33552054 as u64 as u64) as u32;
    let mut v91: u32 = (v85 as u64)
        .wrapping_add(3166863951 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_add(v88 as u64) as u32;
    let mut v93: u32 = (v92 as u64).wrapping_sub(v90 as u64) as u32;
    let mut v94: u32 = ((v93 as u64) << 1 as u64)
        as u32;
    let mut v95: u32 = (v94 as u64
        & 2310394378 as u64 as u64) as u32;
    let mut v96: u32 = (v93 as u64).wrapping_sub(v95 as u64) as u32;
    let mut v97: u32 = (v96 as u64)
        .wrapping_add(1155197189 as u64 as u64) as u32;
    let mut v98: u32 = (v43 as u64 ^ v97 as u64) as u32;
    let mut v99: u32 = (v98 as u64
        ^ 327159298 as u64 as u64) as u32;
    let mut v100: u32 = (v47 as u64).wrapping_add(v99 as u64) as u32;
    let mut v101: u32 = (v100 as u64
        ^ 4221501404 as u64 as u64) as u32;
    let mut v102: u32 = ((v100 as u64) << 1 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64
        & 4148035512 as u64 as u64) as u32;
    let mut v104: u32 = (v103 as u64).wrapping_add(v101 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64)
        .wrapping_add(73465892 as u64 as u64) as u32;
    let mut v106: u32 = (v105 as u64 >> 16 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64
        ^ 3183146549 as u64 as u64) as u32;
    let mut v108: u32 = (v107 as u64).wrapping_add(v104 as u64)
        as u32;
    let mut v109: u32 = (v105 as u64 >> 15 as u64)
        as u32;
    let mut v110: u32 = (v109 as u64
        & 126058 as u64 as u64) as u32;
    let mut v111: u64 = v25.wrapping_add(1 as u64 as u64);
    let mut v112: u64 = v111 & 4294967295 as u64 as u64;
    let mut v113: u32 = (v108 as u64).wrapping_add(v110 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64)
        .wrapping_add(1185286639 as u64 as u64) as u32;
    let mut v115: u64 = v113 as u64;
    let mut v116: u32 = (v114 as u64 >> 8 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64
        ^ 1795361312 as u64 as u64) as u32;
    let mut v118: u32 = (v114 as u64 >> 7 as u64)
        as u32;
    let mut v119: u32 = (v118 as u64
        & 33156030 as u64 as u64) as u32;
    let mut v120: u64 = v119 as u64;
    let mut v121: u32 = (v26 as u64)
        .wrapping_add(3727735503 as u64 as u64) as u32;
    let mut v122: u8 = ((v121 > 870109763 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v123: u8 = ((v24 as u64 ^ v122 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v124: u8 = ((v121 < v23) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v125: u8 = ((if v123 as i32 != 0 {
        v124 as i32
    } else {
        v24 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v126: u64 = v125 as u64;
    let mut v127: u32 = v17 as u32;
    let mut v128: u32 = v125 as u32;
    let mut v129: u32 = (v128 as u64).wrapping_add(v127 as u64)
        as u32;
    let mut v130: u64 = v129 as u64;
    let mut v131: u64 = (if v125 as i32 != 0 {
        0 as u64
    } else {
        4 as u64
    }) as u64;
    let mut v132: u64 = v131.wrapping_add(v17);
    let mut v133: u64 = v132 & 4294967295 as u64 as u64;
    let mut v134: u32 = (v117 as u64).wrapping_add(v113 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64).wrapping_sub(v119 as u64)
        as u32;
    let mut v136: u32 = ((v135 as u64) << 1 as u64)
        as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_add(927334302 as u64 as u64) as u32;
    let mut v138: u32 = (v137 as u64
        & 1169962582 as u64 as u64) as u32;
    let mut v139: u32 = v13 as u32;
    let mut v140: u32 = (v71 as u64 ^ v139 as u64) as u32;
    let mut v141: u32 = (v140 as u64 ^ v97 as u64) as u32;
    let mut v142: u32 = (v135 as u64)
        .wrapping_add(4269873914 as u64 as u64) as u32;
    let mut v143: u32 = (v142 as u64).wrapping_sub(v138 as u64)
        as u32;
    let mut v144: u64 = v143 as u64;
    let mut v145: u32 = (v141 as u64 ^ v143 as u64) as u32;
    let mut v146: u64 = v145 as u64;
    let mut v147: u32 = (v145 as u64
        ^ 1498720965 as u64 as u64) as u32;
    let mut v148: u64 = v147 as u64;
    let mut v149: u64 = v129 as i32 as u64;
    let mut v150: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v151: u64 = v149 << 2 as u64;
    let mut v152: u64 = v150.wrapping_add(v151);
    let mut v153: u64 = temari_payload_read_sized::<4>(ctx, v152);
    let mut v154: u64 = v153 << 32 as u64;
    let mut v155: u64 = (v154 as i64 >> 32 as u64)
        as u64;
    let mut v156: u64 = p1
        .wrapping_add(3943888 as u64 as u64);
    let mut v157: u64 = v155.wrapping_add(v156);
    let mut v158: u8 = ((v157 < v155) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v159: u64 = (18446744073705607727 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v160: u64 = v159 ^ v155;
    let mut v161: u64 = v157 ^ v155;
    let mut v162: u64 = v161 & v160;
    let mut v163: u8 = ((v157 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v164: u8 = v157 as u8;
    let mut v165: u8 = (v164 as u64 >> 4 as u64)
        as u8;
    let mut v166: u8 = (v165 as u64 ^ v164 as u64) as u8;
    let mut v167: u8 = (v166 as u64 >> 2 as u64)
        as u8;
    let mut v168: u8 = (v167 as u64 ^ v166 as u64) as u8;
    let mut v169: u8 = (v168 as u64 >> 1 as u64)
        as u8;
    let mut v170: u8 = (v169 as u64 ^ v168 as u64) as u8;
    *p0 = v144;
    *v0 = v130;
    *v1 = v157;
    *v2 = v156;
    *v3 = v120;
    *v4 = v146;
    *v5 = v6;
    *v7 = v8;
    *v9 = v17;
    *v10 = v11;
    *v12 = v148;
    *v14 = v15;
    *v16 = v133;
    *v18 = v115;
    *v19 = v126;
    *v20 = v112;
    let mut v187: u8 = ((v170 as u64) << 2 as u64)
        as u8;
    let mut v188: u8 = (v187 as u64
        & 4 as u64 as u64) as u8;
    let mut v189: u8 = v158;
    let mut v190: u8 = (v188 as u64 | v189 as u64) as u8;
    let mut v191: u8 = (v190 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v192: u64 = v191 as u64;
    let mut v193: u64 = (if v163 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v194: u64 = v157 >> 56 as u64;
    let mut v195: u64 = v194 & 128 as u64 as u64;
    let mut v196: u64 = v162 >> 52 as u64;
    let mut v197: u64 = v196 & 2048 as u64 as u64;
    let mut v198: u64 = v195 | v193;
    let mut v199: u64 = v198 | v197;
    let mut v200: u64 = v199 | v192;
    *v21 = v200;
    *v22 = 2245 as u64 as u64;
    let mut v203: u64 = v157.wrapping_sub(p1);
    return v203;
}
pub(crate) unsafe fn temari_payload_block_3c2ff7(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v26: u64 = v8
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v23 & 4294967295 as u64 as u64;
    let mut v29: u64 = v18 << 32 as u64;
    let mut v30: u64 = v18.wrapping_add(2 as u64 as u64);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v33: u64 = (v29 as i64 >> 30 as u64)
        as u64;
    let mut v34: u64 = v33.wrapping_add(v32);
    let mut v35: u64 = temari_payload_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 << 32 as u64;
    let mut v37: u64 = (v36 as i64 >> 32 as u64)
        as u64;
    let mut v38: u64 = p1
        .wrapping_add(3944439 as u64 as u64);
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u8 = ((v39 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073705607176 as u64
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
    let mut v53: u64 = p1
        .wrapping_add(3944512 as u64 as u64);
    let mut v54: u64 = v39.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v37;
    *v4 = v32;
    *v5 = v28;
    *v6 = v39;
    *v7 = v8;
    *v9 = v10;
    *v11 = v53;
    *v12 = v27;
    *v13 = v14;
    *v15 = v16;
    *v17 = v31;
    *v19 = v20;
    *v21 = v28;
    *v22 = 4294967296 as u64 as u64;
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
    *v24 = v84;
    *v25 = 2245 as u64 as u64;
    return v54;
}
pub(crate) unsafe fn temari_payload_block_3c3040(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v28: u64 = v5
        .wrapping_add(2857625738 as u64 as u64);
    let mut v29: u64 = v28.wrapping_add(v25);
    let mut v30: u64 = v29 & 4294967295 as u64 as u64;
    let mut v31: u64 = v30.wrapping_add(v14);
    let mut v32: u64 = temari_payload_read_sized::<1>(ctx, v31);
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = (v33 as u64
        & 255 as u64 as u64) as u32;
    let mut v35: u32 = (v34 as u64
        ^ 2409080823 as u64 as u64) as u32;
    let mut v36: u32 = ((v33 as u64) << 1 as u64)
        as u32;
    let mut v37: u32 = (v36 as u64
        & 494 as u64 as u64) as u32;
    let mut v38: u32 = (v37 as u64).wrapping_add(v35 as u64) as u32;
    let mut v39: u32 = (v38 as u64)
        .wrapping_mul(1232029497 as u64 as u64) as u32;
    let mut v40: u32 = (v38 as u64)
        .wrapping_mul(2464058994 as u64 as u64) as u32;
    let mut v41: u32 = (v40 as u64)
        .wrapping_add(1763324418 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64
        & 2894373820 as u64 as u64) as u32;
    let mut v43: u32 = (v39 as u64).wrapping_sub(v42 as u64) as u32;
    let mut v44: u32 = (v43 as u64)
        .wrapping_add(181365471 as u64 as u64) as u32;
    let mut v45: u32 = v0 as u32;
    let mut v46: u32 = (v44 as u64 ^ v45 as u64) as u32;
    let mut v47: u32 = (v46 as u64
        ^ 1956399861 as u64 as u64) as u32;
    let mut v48: u32 = v5 as u32;
    let mut v49: u32 = (v48 as u64)
        .wrapping_add(2857625738 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64).wrapping_add(v47 as u64) as u32;
    let mut v51: u32 = (v50 as u64
        ^ 2012405619 as u64 as u64) as u32;
    let mut v52: u32 = ((v50 as u64) << 1 as u64)
        as u32;
    let mut v53: u32 = (v52 as u64
        & 4024811238 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64).wrapping_add(v51 as u64) as u32;
    let mut v55: u32 = (v54 as u64)
        .wrapping_add(2282561677 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64 >> 16 as u64)
        as u32;
    let mut v57: u32 = (v56 as u64
        ^ 1744236287 as u64 as u64) as u32;
    let mut v58: u32 = (v57 as u64).wrapping_add(v54 as u64) as u32;
    let mut v59: u32 = (v55 as u64 >> 15 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64
        & 122366 as u64 as u64) as u32;
    let mut v61: u32 = (v58 as u64).wrapping_add(v60 as u64) as u32;
    let mut v62: u32 = (v61 as u64)
        .wrapping_add(538325390 as u64 as u64) as u32;
    let mut v63: u32 = (v62 as u64 >> 8 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64
        ^ 2686492673 as u64 as u64) as u32;
    let mut v65: u32 = (v62 as u64 >> 7 as u64)
        as u32;
    let mut v66: u32 = (v65 as u64
        & 29278204 as u64 as u64) as u32;
    let mut v67: u32 = (v61 as u64)
        .wrapping_add(2146800013 as u64 as u64) as u32;
    let mut v68: u32 = (v67 as u64).wrapping_add(v64 as u64) as u32;
    let mut v69: u32 = (v68 as u64).wrapping_sub(v66 as u64) as u32;
    let mut v70: u32 = ((v69 as u64) << 1 as u64)
        as u32;
    let mut v71: u32 = (v70 as u64
        & 2675529992 as u64 as u64) as u32;
    let mut v72: u32 = (v69 as u64).wrapping_sub(v71 as u64) as u32;
    let mut v73: u32 = (v72 as u64)
        .wrapping_add(1337764996 as u64 as u64) as u32;
    let mut v74: u32 = (v44 as u64 ^ v73 as u64) as u32;
    let mut v75: u32 = (v74 as u64
        ^ 436141402 as u64 as u64) as u32;
    let mut v76: u32 = (v49 as u64).wrapping_add(v75 as u64) as u32;
    let mut v77: u32 = (v76 as u64
        ^ 1599332159 as u64 as u64) as u32;
    let mut v78: u32 = ((v76 as u64) << 1 as u64)
        as u32;
    let mut v79: u32 = (v78 as u64
        & 3198664318 as u64 as u64) as u32;
    let mut v80: u32 = (v79 as u64).wrapping_add(v77 as u64) as u32;
    let mut v81: u32 = (v80 as u64)
        .wrapping_add(2695635137 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64 >> 16 as u64)
        as u32;
    let mut v83: u32 = (v82 as u64
        ^ 2118078443 as u64 as u64) as u32;
    let mut v84: u32 = (v83 as u64).wrapping_add(v80 as u64) as u32;
    let mut v85: u32 = (v81 as u64 >> 15 as u64)
        as u32;
    let mut v86: u32 = (v85 as u64
        & 40918 as u64 as u64) as u32;
    let mut v87: u32 = (v84 as u64).wrapping_add(v86 as u64) as u32;
    let mut v88: u32 = (v87 as u64)
        .wrapping_add(577556694 as u64 as u64) as u32;
    let mut v89: u32 = (v88 as u64 >> 8 as u64)
        as u32;
    let mut v90: u32 = (v89 as u64
        ^ 37766275 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64).wrapping_add(v87 as u64) as u32;
    let mut v92: u32 = (v88 as u64 >> 7 as u64)
        as u32;
    let mut v93: u32 = (v92 as u64
        & 25130744 as u64 as u64) as u32;
    let mut v94: u32 = (v91 as u64).wrapping_sub(v93 as u64) as u32;
    let mut v95: u32 = ((v94 as u64) << 1 as u64)
        as u32;
    let mut v96: u32 = (v95 as u64)
        .wrapping_add(5839014 as u64 as u64) as u32;
    let mut v97: u32 = (v96 as u64
        & 929624468 as u64 as u64) as u32;
    let mut v98: u32 = (v94 as u64)
        .wrapping_add(1004602653 as u64 as u64) as u32;
    let mut v99: u32 = (v98 as u64).wrapping_sub(v97 as u64) as u32;
    let mut v100: u64 = v99 as u64;
    let mut v101: u32 = (v44 as u64 ^ v99 as u64) as u32;
    let mut v102: u32 = (v101 as u64
        ^ 1307978004 as u64 as u64) as u32;
    let mut v103: u32 = (v49 as u64).wrapping_add(v102 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64
        ^ 4093558643 as u64 as u64) as u32;
    let mut v105: u32 = ((v103 as u64) << 1 as u64)
        as u32;
    let mut v106: u32 = (v105 as u64
        & 3892149990 as u64 as u64) as u32;
    let mut v107: u32 = (v106 as u64).wrapping_add(v104 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64)
        .wrapping_add(201408653 as u64 as u64) as u32;
    let mut v109: u32 = (v108 as u64 >> 16 as u64)
        as u32;
    let mut v110: u32 = (v109 as u64
        ^ 1574895483 as u64 as u64) as u32;
    let mut v111: u32 = (v110 as u64).wrapping_add(v107 as u64)
        as u32;
    let mut v112: u32 = (v108 as u64 >> 15 as u64)
        as u32;
    let mut v113: u32 = (v112 as u64
        & 130806 as u64 as u64) as u32;
    let mut v114: u64 = v23.wrapping_add(1 as u64 as u64);
    let mut v115: u32 = (v111 as u64).wrapping_add(v113 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64)
        .wrapping_add(2921480466 as u64 as u64) as u32;
    let mut v117: u32 = (v116 as u64 >> 8 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        ^ 268550208 as u64 as u64) as u32;
    let mut v119: u32 = (v116 as u64 >> 7 as u64)
        as u32;
    let mut v120: u32 = (v119 as u64
        & 33324926 as u64 as u64) as u32;
    let mut v121: u64 = v120 as u64;
    let mut v122: u32 = (v115 as u64)
        .wrapping_add(2652930258 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64).wrapping_add(v118 as u64)
        as u32;
    let mut v124: u32 = (v123 as u64).wrapping_sub(v120 as u64)
        as u32;
    let mut v125: u32 = ((v124 as u64) << 1 as u64)
        as u32;
    let mut v126: u32 = (v125 as u64
        & 1169962582 as u64 as u64) as u32;
    let mut v127: u32 = (v124 as u64).wrapping_sub(v126 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64)
        .wrapping_add(584981291 as u64 as u64) as u32;
    let mut v129: u64 = v128 as u64;
    let mut v130: u32 = (v48 as u64)
        .wrapping_add(2857625723 as u64 as u64) as u32;
    let mut v131: u8 = ((v130 < 4294967280 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v132: u64 = (if v131 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v133: u64 = v19.wrapping_add(v132);
    let mut v134: u64 = v133 & 4294967295 as u64 as u64;
    let mut v135: u32 = (v48 as u64)
        .wrapping_add(2857625739 as u64 as u64) as u32;
    let mut v136: u8 = ((v135 < 16 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v137: u32 = v16 as u32;
    let mut v138: u32 = (v73 as u64 ^ v137 as u64) as u32;
    let mut v139: u32 = (v138 as u64 ^ v99 as u64) as u32;
    let mut v140: u32 = (v139 as u64 ^ v128 as u64) as u32;
    let mut v141: u32 = (v140 as u64
        ^ 1993789285 as u64 as u64) as u32;
    let mut v142: u64 = v141 as u64;
    let mut v143: u32 = v19 as u32;
    let mut v144: u32 = v136 as u32;
    let mut v145: u32 = (v143 as u64).wrapping_add(v144 as u64)
        as u32;
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = v145 as i32 as u64;
    let mut v148: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v149: u64 = v147 << 2 as u64;
    let mut v150: u64 = v149.wrapping_add(v148);
    let mut v151: u64 = temari_payload_read_sized::<4>(ctx, v150);
    let mut v152: u64 = v151 << 32 as u64;
    let mut v153: u64 = (v152 as i64 >> 32 as u64)
        as u64;
    let mut v154: u64 = v153.wrapping_add(v12);
    let mut v155: u8 = ((v154 < v153) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v156: u64 = v12 ^ v153;
    let mut v157: u64 = v156
        ^ 18446744073709551615 as u64 as u64;
    let mut v158: u64 = v154 ^ v153;
    let mut v159: u64 = v158 & v157;
    let mut v160: u8 = ((v154 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v161: u8 = v154 as u8;
    let mut v162: u8 = (v161 as u64 >> 4 as u64)
        as u8;
    let mut v163: u8 = (v162 as u64 ^ v161 as u64) as u8;
    let mut v164: u8 = (v163 as u64 >> 2 as u64)
        as u8;
    let mut v165: u8 = (v164 as u64 ^ v163 as u64) as u8;
    let mut v166: u8 = (v165 as u64 >> 1 as u64)
        as u8;
    let mut v167: u8 = (v166 as u64 ^ v165 as u64) as u8;
    *p0 = v129;
    *v1 = v100;
    *v2 = v154;
    *v3 = v148;
    *v4 = v114;
    *v6 = v121;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v142;
    *v17 = v146;
    *v18 = v134;
    *v20 = v21;
    *v22 = v114;
    *v24 = v25;
    let mut v184: u8 = ((v167 as u64) << 2 as u64)
        as u8;
    let mut v185: u8 = (v184 as u64
        & 4 as u64 as u64) as u8;
    let mut v186: u8 = v155;
    let mut v187: u8 = (v185 as u64 | v186 as u64) as u8;
    let mut v188: u8 = (v187 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v189: u64 = v188 as u64;
    let mut v190: u64 = (if v160 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v191: u64 = v154 >> 56 as u64;
    let mut v192: u64 = v191 & 128 as u64 as u64;
    let mut v193: u64 = v159 >> 52 as u64;
    let mut v194: u64 = v193 & 2048 as u64 as u64;
    let mut v195: u64 = v192 | v190;
    let mut v196: u64 = v195 | v194;
    let mut v197: u64 = v196 | v189;
    *v26 = v197;
    *v27 = 2245 as u64 as u64;
    let mut v200: u64 = v154.wrapping_sub(p1);
    return v200;
}

