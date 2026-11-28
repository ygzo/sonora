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
pub(crate) unsafe fn temari_spc_key_setup_2df480(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v26.wrapping_add(3252846797u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(3287413112u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v36
        .wrapping_mul(125400505 as u64);
    let mut v38: u64 = v37 >> 40 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294958528u32);
    let mut v41: u32 = v35.wrapping_add(v40);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v42 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = v34 << 2 as u64;
    let mut v50: u64 = v44.wrapping_add(v49);
    prefix_write_sized::<4>(ctx, v50, v48);
    let mut v52: u64 = v0 & (4294967295 as u64);
    let mut v53: u8 = ((v52 == (1686300513 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v0.wrapping_add(1 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u32 = v4 as u32;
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
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: u64 = (if v53 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v4);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u32 = v53 as u32;
    let mut v66: u32 = v65.wrapping_add(v56);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v66 as i32 as u64;
    let mut v69: u64 = v68 << 2 as u64;
    let mut v70: u64 = v69.wrapping_add(v10);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 << 32 as u64;
    let mut v73: u64 = (v72 as i64 >> 32 as u64)
        as u64;
    let mut v74: u64 = v73.wrapping_add(v2);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = v2 ^ v73;
    let mut v77: u64 = v76
        ^ (18446744073709551615 as u64);
    let mut v78: u64 = v74 ^ v73;
    let mut v79: u64 = v78 & v77;
    let mut v80: u8 = ((v74 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v81: u8 = v74 as u8;
    let mut v82: u8 = (v81 as u64 >> 4 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 2 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    let mut v86: u8 = (v85 as u64 >> 1 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    *p0 = v55;
    *v61 = v44;
    *v1 = v2;
    *v3 = v64;
    *v60 = v74;
    *v59 = v67;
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
    let mut v104: u8 = v87 << 2 as u64;
    let mut v105: u8 = v104 & 4u8;
    let mut v106: u8 = v75;
    let mut v107: u8 = v105 | v106;
    let mut v108: u8 = v107 ^ 4u8;
    let mut v109: u64 = v108 as u64;
    let mut v110: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v111: u64 = v74 >> 56 as u64;
    let mut v112: u64 = v111 & (128 as u64);
    let mut v113: u64 = v79 >> 52 as u64;
    let mut v114: u64 = v113 & (2048 as u64);
    let mut v115: u64 = v112 | v110;
    let mut v116: u64 = v115 | v114;
    let mut v117: u64 = v116 | v109;
    *v58 = v117;
    *v57 = 2245 as u64;
    let mut v120: u64 = v74.wrapping_sub(p1);
    return v120;
}
pub(crate) unsafe fn temari_spc_key_setup_2df4fa(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v4
        .wrapping_add(4294967294 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v26
        .wrapping_add(1015968901 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709541104 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v28
        .wrapping_add(539800029 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709541144 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v16
        .wrapping_add(226945162 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709546304 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v22
        .wrapping_add(1259833170 as u64);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709541184 as u64);
    prefix_write_sized::<8>(ctx, v49, v48);
    let mut v51: u64 = v24
        .wrapping_add(403752650 as u64);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709541248 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v18
        .wrapping_add(81470393 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709541024 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v20
        .wrapping_add(2122997541 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709541080 as u64);
    prefix_write_sized::<8>(ctx, v61, v60);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 & (2031937802 as u64);
    prefix_write_sized::<4>(ctx, v63, v65);
    let mut v67: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 & (1079600058 as u64);
    prefix_write_sized::<4>(ctx, v67, v69);
    let mut v71: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 & (453890324 as u64);
    prefix_write_sized::<4>(ctx, v71, v73);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709550528 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v76 & (2519666340 as u64);
    prefix_write_sized::<4>(ctx, v75, v77);
    let mut v79: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & (807505300 as u64);
    prefix_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & (162940786 as u64);
    prefix_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (4245995082 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v4 << 32 as u64;
    let mut v92: u64 = (v91 as i64 >> 30 as u64)
        as u64;
    let mut v93: u64 = v14.wrapping_add(v92);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v94 << 32 as u64;
    let mut v96: u64 = (v95 as i64 >> 32 as u64)
        as u64;
    let mut v97: u64 = p1
        .wrapping_add(3011834 as u64);
    let mut v98: u64 = v96.wrapping_add(v97);
    let mut v99: u8 = ((v98 < v97) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v100: u64 = (18446744073706539781 as u64)
        .wrapping_sub(p1);
    let mut v101: u64 = v100 ^ v96;
    let mut v102: u64 = v98 ^ v97;
    let mut v103: u64 = v102 & v101;
    let mut v104: u8 = ((v98 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v105: u8 = v98 as u8;
    let mut v106: u8 = (v105 as u64 >> 4 as u64)
        as u8;
    let mut v107: u8 = v106 ^ v105;
    let mut v108: u8 = (v107 as u64 >> 2 as u64)
        as u8;
    let mut v109: u8 = v108 ^ v107;
    let mut v110: u8 = (v109 as u64 >> 1 as u64)
        as u8;
    let mut v111: u8 = v110 ^ v109;
    let mut v112: u64 = v98.wrapping_sub(p1);
    *p0 = v96;
    *v0 = v1;
    *v2 = v98;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = 660007244 as u64;
    *v17 = v56;
    *v19 = v60;
    *v21 = v48;
    *v23 = v52;
    *v25 = v36;
    *v27 = v40;
    let mut v129: u8 = v111 << 2 as u64;
    let mut v130: u8 = v129 & 4u8;
    let mut v131: u8 = v99;
    let mut v132: u8 = v130 | v131;
    let mut v133: u8 = v132 ^ 4u8;
    let mut v134: u64 = v133 as u64;
    let mut v135: u64 = (if v104 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v136: u64 = v98 >> 56 as u64;
    let mut v137: u64 = v136 & (128 as u64);
    let mut v138: u64 = v103 >> 52 as u64;
    let mut v139: u64 = v138 & (2048 as u64);
    let mut v140: u64 = v137 | v135;
    let mut v141: u64 = v140 | v139;
    let mut v142: u64 = v141 | v134;
    *v29 = v142;
    *v30 = 2245 as u64;
    return v112;
}
pub(crate) unsafe fn temari_spc_key_setup_2df5d0(ctx: *mut super::prefix_context, 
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
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v20: u32 = v11 as u32;
    let mut v21: u32 = v20.wrapping_mul(5621u32);
    let mut v22: u32 = v21.wrapping_add(977219080u32);
    let mut v23: u64 = v22 as u64;
    let mut v24: u64 = v23
        .wrapping_mul(2859588109 as u64);
    let mut v25: u64 = v24 >> 44 as u64;
    let mut v26: u32 = v25 as u32;
    let mut v27: u32 = v26.wrapping_mul(4294961144u32);
    let mut v28: u32 = v27.wrapping_add(v22);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31.wrapping_add(v29);
    let mut v33: u64 = prefix_read_sized::<1>(ctx, v32);
    let mut v34: u64 = v33 & (255 as u64);
    let mut v35: u64 = v34 ^ (2104318948 as u64);
    let mut v36: u64 = v33 << 1 as u64;
    let mut v37: u64 = v36 & (428 as u64);
    let mut v38: u64 = v37 ^ (36 as u64);
    let mut v39: u64 = v38.wrapping_add(v35);
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(6419u32);
    let mut v42: u32 = v41.wrapping_add(48908574u32);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v43
        .wrapping_mul(125400505 as u64);
    let mut v45: u64 = v44 >> 40 as u64;
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46.wrapping_mul(4294958528u32);
    let mut v48: u32 = v47.wrapping_add(v42);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v49 << 2 as u64;
    let mut v53: u64 = v52.wrapping_add(v51);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v6
        .wrapping_add(18446744073709551424 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(2079 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u64 = v58 & (255 as u64);
    let mut v60: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v63
        .wrapping_add(1745 as u64);
    let mut v65: u64 = prefix_read_sized::<1>(ctx, v64);
    let mut v66: u64 = v65 & (255 as u64);
    let mut v67: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(1108 as u64);
    let mut v72: u64 = prefix_read_sized::<1>(ctx, v71);
    let mut v73: u64 = v72 & (255 as u64);
    let mut v74: u64 = v6
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v74, v73);
    let mut v76: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u64 = v77
        .wrapping_add(3581 as u64);
    let mut v79: u64 = prefix_read_sized::<1>(ctx, v78);
    let mut v80: u64 = v79 & (255 as u64);
    let mut v81: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v81, v80);
    let mut v83: u32 = v54 as u32;
    let mut v84: u32 = v83 & 255u32;
    let mut v85: u32 = v84 ^ 21u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 226u32;
    let mut v88: u32 = (v83 as u64 >> 8 as u64)
        as u32;
    let mut v89: u32 = v88 & 255u32;
    let mut v90: u32 = v85.wrapping_add(3754772081u32);
    let mut v91: u32 = v90.wrapping_sub(v87);
    let mut v92: u32 = v89 ^ 149u32;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 362u32;
    let mut v95: u32 = v91 ^ 1741283664u32;
    let mut v96: u32 = v92.wrapping_add(27396789u32);
    let mut v97: u32 = v96.wrapping_sub(v94);
    let mut v98: u32 = v97 ^ 143754239u32;
    let mut v99: u32 = v95 << 1 as u64;
    let mut v100: u32 = (v83 as u64 >> 16 as u64)
        as u32;
    let mut v101: u32 = v100 & 255u32;
    let mut v102: u32 = v101 ^ 22u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v99 & 268454034u32;
    let mut v105: u32 = v103 & 406u32;
    let mut v106: u32 = v102.wrapping_add(844961739u32);
    let mut v107: u32 = v106.wrapping_sub(v105);
    let mut v108: u32 = v98 << 1 as u64;
    let mut v109: u32 = v108 & 6557920u32;
    let mut v110: u32 = v95.wrapping_add(1239950409u32);
    let mut v111: u32 = v110.wrapping_sub(v104);
    let mut v112: u32 = v107 ^ 2420857843u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 1141147362u32;
    let mut v115: u32 = v98.wrapping_add(922122352u32);
    let mut v116: u32 = v115.wrapping_sub(v109);
    let mut v117: u32 = v112.wrapping_add(1003185009u32);
    let mut v118: u32 = v117.wrapping_sub(v114);
    let mut v119: u32 = v118 ^ 2581409712u32;
    let mut v120: u32 = v119.wrapping_mul(5621u32);
    let mut v121: u32 = v116 ^ 1069937008u32;
    let mut v122: u32 = v111 ^ 4058809161u32;
    let mut v123: u32 = v119.wrapping_mul(11242u32);
    let mut v124: u32 = v122.wrapping_mul(5621u32);
    let mut v125: u32 = v124 ^ 1744776639u32;
    let mut v126: u32 = v122.wrapping_mul(11242u32);
    let mut v127: u32 = v120 ^ 3931795901u32;
    let mut v128: u32 = v126 & 1342069630u32;
    let mut v129: u32 = v125.wrapping_add(2582219115u32);
    let mut v130: u32 = v129.wrapping_add(v128);
    let mut v131: u32 = v121.wrapping_mul(5621u32);
    let mut v132: u32 = v123 & 1421140858u32;
    let mut v133: u32 = v131 ^ 3744362463u32;
    let mut v134: u32 = v121.wrapping_mul(11242u32);
    let mut v135: u32 = v134 & 1046273982u32;
    let mut v136: u32 = v127.wrapping_add(395199853u32);
    let mut v137: u32 = v136.wrapping_add(v132);
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = v138
        .wrapping_mul(2859588109 as u64);
    let mut v140: u64 = v139 >> 44 as u64;
    let mut v141: u32 = v133.wrapping_add(582633291u32);
    let mut v142: u32 = v141.wrapping_add(v135);
    let mut v143: u32 = v140 as u32;
    let mut v144: u32 = v143.wrapping_mul(4294961144u32);
    let mut v145: u32 = (v83 as u64 >> 24 as u64)
        as u32;
    let mut v146: u32 = v145 ^ 77u32;
    let mut v147: u32 = v146.wrapping_mul(5621u32);
    let mut v148: u32 = v147 ^ 2041552599u32;
    let mut v149: u32 = v144.wrapping_add(v137);
    let mut v150: u64 = v149 as u64;
    let mut v151: u32 = v146.wrapping_mul(11242u32);
    let mut v152: u32 = v151 & 2047406u32;
    let mut v153: u32 = v148.wrapping_add(2285443155u32);
    let mut v154: u32 = v153.wrapping_add(v152);
    let mut v155: u64 = v130 as u64;
    let mut v156: u64 = v155
        .wrapping_mul(2859588109 as u64);
    let mut v157: u64 = v154 as u64;
    let mut v158: u64 = v157
        .wrapping_mul(2859588109 as u64);
    let mut v159: u64 = v158 >> 44 as u64;
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160.wrapping_mul(4294961144u32);
    let mut v162: u64 = v156 >> 44 as u64;
    let mut v163: u32 = v161.wrapping_add(v154);
    let mut v164: u64 = v163 as u64;
    let mut v165: u64 = v142 as u64;
    let mut v166: u64 = v165
        .wrapping_mul(2859588109 as u64);
    let mut v167: u64 = v166 >> 44 as u64;
    let mut v168: u32 = v162 as u32;
    let mut v169: u32 = v168.wrapping_mul(4294961144u32);
    let mut v170: u32 = v167 as u32;
    let mut v171: u32 = v170.wrapping_mul(4294961144u32);
    let mut v172: u64 = v31.wrapping_add(v150);
    let mut v173: u64 = prefix_read_sized::<1>(ctx, v172);
    let mut v174: u64 = v31.wrapping_add(v164);
    let mut v175: u64 = prefix_read_sized::<1>(ctx, v174);
    let mut v176: u32 = v169.wrapping_add(v130);
    let mut v177: u64 = v176 as u64;
    let mut v178: u32 = v171.wrapping_add(v142);
    let mut v179: u64 = v178 as u64;
    let mut v180: u64 = v31.wrapping_add(v179);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v183: u64 = prefix_read_sized::<8>(ctx, v182);
    let mut v184: u64 = v183
        .wrapping_add(3634 as u64);
    let mut v185: u64 = prefix_read_sized::<1>(ctx, v184);
    let mut v186: u64 = v185 & (255 as u64);
    let mut v187: u64 = v31.wrapping_add(v177);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u64 = v77
        .wrapping_add(2701 as u64);
    let mut v190: u64 = prefix_read_sized::<1>(ctx, v189);
    let mut v191: u64 = v190 & (255 as u64);
    let mut v192: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v193: u64 = prefix_read_sized::<8>(ctx, v192);
    let mut v194: u64 = v193
        .wrapping_add(1859 as u64);
    let mut v195: u64 = prefix_read_sized::<1>(ctx, v194);
    let mut v196: u64 = v195 & (255 as u64);
    let mut v197: u64 = v188 & (255 as u64);
    let mut v198: u64 = v197 ^ (50 as u64);
    let mut v199: u64 = v198 << 1 as u64;
    let mut v200: u64 = v199 & (298 as u64);
    let mut v201: u64 = v198.wrapping_sub(v200);
    let mut v202: u32 = v201 as u32;
    let mut v203: u32 = v202.wrapping_add(1260629653u32);
    let mut v204: u32 = v203 ^ 21u32;
    let mut v205: u64 = v204 as u64;
    let mut v206: u32 = v203 ^ 1260629632u32;
    let mut v207: u32 = v181 as u32;
    let mut v208: u32 = v207 & 255u32;
    let mut v209: u32 = v208 ^ 50u32;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v210 & 212u32;
    let mut v212: u32 = v209.wrapping_add(1669770346u32);
    let mut v213: u32 = v212.wrapping_sub(v211);
    let mut v214: u32 = v213 ^ 1669770346u32;
    let mut v215: u32 = v173 as u32;
    let mut v216: u32 = v215 & 255u32;
    let mut v217: u32 = v216 ^ 50u32;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 142u32;
    let mut v220: u32 = v217.wrapping_sub(v219);
    let mut v221: u32 = v220 << 8 as u64;
    let mut v222: u32 = v221.wrapping_add(735004416u32);
    let mut v223: u32 = v222 ^ 735004416u32;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 50587648u32;
    let mut v226: u32 = v223.wrapping_add(25293894u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u32 = v227 ^ 25293894u32;
    let mut v229: u32 = v175 as u32;
    let mut v230: u32 = v229 & 255u32;
    let mut v231: u32 = v230 ^ 50u32;
    let mut v232: u32 = v231 << 1 as u64;
    let mut v233: u32 = v232 & 498u32;
    let mut v234: u32 = v231.wrapping_sub(v233);
    let mut v235: u32 = v234 << 16 as u64;
    let mut v236: u32 = v235.wrapping_add(1341718528u32);
    let mut v237: u32 = v236 ^ 1341718528u32;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 480509952u32;
    let mut v240: u32 = v237.wrapping_add(240282030u32);
    let mut v241: u32 = v240.wrapping_sub(v239);
    let mut v242: u32 = v241 ^ 240282030u32;
    let mut v243: u32 = v242 | v228;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 23709796u32;
    let mut v246: u32 = v243.wrapping_add(11854898u32);
    let mut v247: u32 = v246.wrapping_sub(v245);
    let mut v248: u32 = v247 ^ 11854898u32;
    let mut v249: u32 = v248 | v214;
    let mut v250: u32 = v249 << 1 as u64;
    let mut v251: u32 = v250 & 10181586u32;
    let mut v252: u32 = v249.wrapping_sub(v251);
    let mut v253: u32 = v252 << 8 as u64;
    let mut v254: u32 = v253.wrapping_add(3450726656u32);
    let mut v255: u32 = v254 ^ 3450726656u32;
    let mut v256: u32 = v255 << 1 as u64;
    let mut v257: u32 = v256 & 1851389952u32;
    let mut v258: u32 = v255.wrapping_add(925695107u32);
    let mut v259: u32 = v258.wrapping_sub(v257);
    let mut v260: u32 = v259 ^ 925695104u32;
    let mut v261: u32 = v260 | v206;
    let mut v262: u64 = v261 as u64;
    let mut v263: u64 = v205 << 58 as u64;
    let mut v264: u64 = v262 << 26 as u64;
    let mut v265: u64 = v264 | v263;
    let mut v266: u64 = v265 >> 32 as u64;
    let mut v267: u32 = v266 as u32;
    let mut v268: u32 = v20.wrapping_mul(6419u32);
    let mut v269: u32 = v268.wrapping_add(2582437914u32);
    let mut v270: u32 = (if 6 as u64
        & 31 as u64 == 0 as u64
    {
        v267 as u64
    } else {
        (v267 as u64)
            << (6 as u64 & 31 as u64)
            | v267 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        6 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v271: u64 = v269 as u64;
    let mut v272: u64 = v271
        .wrapping_mul(125400505 as u64);
    let mut v273: u64 = v272 >> 40 as u64;
    let mut v274: u32 = v273 as u32;
    let mut v275: u32 = v274.wrapping_mul(4294958528u32);
    let mut v276: u64 = v193
        .wrapping_add(4605 as u64);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u32 = v275.wrapping_add(v269);
    let mut v279: u64 = v278 as u64;
    let mut v280: u32 = v270 << 1 as u64;
    let mut v281: u32 = v280 & 2615131752u32;
    let mut v282: u32 = v270.wrapping_add(1307565876u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    let mut v284: u64 = v283 as u64;
    let mut v285: u64 = v183
        .wrapping_add(4423 as u64);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v285);
    let mut v287: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v288: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v289: u64 = v288
        .wrapping_add(1123 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v292: u64 = prefix_read_sized::<8>(ctx, v291);
    let mut v293: u64 = v292
        .wrapping_add(1912 as u64);
    let mut v294: u64 = prefix_read_sized::<1>(ctx, v293);
    let mut v295: u64 = v193
        .wrapping_add(3672 as u64);
    let mut v296: u64 = prefix_read_sized::<1>(ctx, v295);
    let mut v297: u64 = v279 << 2 as u64;
    let mut v298: u64 = v297.wrapping_add(v51);
    prefix_write_sized::<4>(ctx, v298, v284);
    let mut v300: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v301: u64 = prefix_read_sized::<8>(ctx, v300);
    let mut v302: u64 = v11 & (4294967295 as u64);
    let mut v303: u8 = ((v302 == (660007499 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v304: u64 = v11.wrapping_add(1 as u64);
    let mut v305: u64 = v304 & (4294967295 as u64);
    let mut v306: u64 = v296 & (255 as u64);
    let mut v307: u64 = v294 & (255 as u64);
    let mut v308: u64 = v290 & (255 as u64);
    let mut v309: u64 = v286 & (255 as u64);
    let mut v310: u64 = v277 & (255 as u64);
    let mut v311: u64 = (if v303 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v312: u64 = v301.wrapping_add(v311);
    let mut v313: u64 = v312 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v300, v313);
    let mut v315: u64 = v303 as u64;
    let mut v316: u64 = v301.wrapping_add(v315);
    let mut v317: u64 = v316 << 32 as u64;
    let mut v318: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v319: u64 = (v317 as i64 >> 30 as u64)
        as u64;
    let mut v320: u64 = v318.wrapping_add(v319);
    let mut v321: u64 = prefix_read_sized::<4>(ctx, v320);
    let mut v322: u64 = v321 << 32 as u64;
    let mut v323: u64 = (v322 as i64 >> 32 as u64)
        as u64;
    let mut v324: u64 = p1
        .wrapping_add(3012048 as u64);
    let mut v325: u64 = v323.wrapping_add(v324);
    let mut v326: u8 = ((v325 < v323) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v327: u64 = (18446744073706539567 as u64)
        .wrapping_sub(p1);
    let mut v328: u64 = v327 ^ v323;
    let mut v329: u64 = v325 ^ v323;
    let mut v330: u64 = v329 & v328;
    let mut v331: u8 = ((v325 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v332: u8 = v325 as u8;
    let mut v333: u8 = (v332 as u64 >> 4 as u64)
        as u8;
    let mut v334: u8 = v333 ^ v332;
    let mut v335: u8 = (v334 as u64 >> 2 as u64)
        as u8;
    let mut v336: u8 = v335 ^ v334;
    let mut v337: u8 = (v336 as u64 >> 1 as u64)
        as u8;
    let mut v338: u8 = v337 ^ v336;
    *p0 = v191;
    *v0 = v193;
    *v1 = v325;
    *v2 = v324;
    *v3 = v313;
    *v4 = v310;
    *v5 = v6;
    *v7 = v8;
    *v9 = v186;
    *v10 = v305;
    *v12 = v309;
    *v13 = v308;
    *v14 = v307;
    *v15 = v196;
    *v16 = v51;
    *v17 = v306;
    let mut v355: u8 = v338 << 2 as u64;
    let mut v356: u8 = v355 & 4u8;
    let mut v357: u8 = v326;
    let mut v358: u8 = v356 | v357;
    let mut v359: u8 = v358 ^ 4u8;
    let mut v360: u64 = v359 as u64;
    let mut v361: u64 = (if v331 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v362: u64 = v325 >> 56 as u64;
    let mut v363: u64 = v362 & (128 as u64);
    let mut v364: u64 = v330 >> 52 as u64;
    let mut v365: u64 = v364 & (2048 as u64);
    let mut v366: u64 = v363 | v361;
    let mut v367: u64 = v366 | v365;
    let mut v368: u64 = v367 | v360;
    *v18 = v368;
    *v19 = 2245 as u64;
    let mut v371: u64 = v325.wrapping_sub(p1);
    return v371;
}
pub(crate) unsafe fn temari_spc_key_setup_2df9ee(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v8
        .wrapping_add(18446744073709541104 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v8
        .wrapping_add(18446744073709541144 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709546304 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709541184 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v8
        .wrapping_add(18446744073709541248 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v56.wrapping_sub(v58);
    let mut v60: u64 = v59 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v60);
    let mut v62: u64 = v8
        .wrapping_add(18446744073709541024 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v63.wrapping_sub(v65);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v67);
    let mut v69: u64 = v8
        .wrapping_add(18446744073709541080 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v70.wrapping_sub(v72);
    let mut v74: u64 = v73 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v74);
    let mut v76: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u32 = v77 as u32;
    let mut v79: u32 = v78 ^ 50u32;
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v80 & 176u32;
    let mut v82: u32 = v79.wrapping_add(59937624u32);
    let mut v83: u32 = v82.wrapping_sub(v81);
    let mut v84: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u32 = v85 as u32;
    let mut v87: u32 = v86 ^ 50u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 65454u32;
    let mut v90: u32 = v87.wrapping_sub(v89);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v92: u64 = prefix_read_sized::<8>(ctx, v91);
    let mut v93: u32 = v92 as u32;
    let mut v94: u32 = v93 ^ 50u32;
    let mut v95: u32 = v94 << 1 as u64;
    let mut v96: u32 = v95 & 84u32;
    let mut v97: u32 = v94.wrapping_sub(v96);
    let mut v98: u32 = v90 << 16 as u64;
    let mut v99: u32 = v98.wrapping_add(2413232128u32);
    let mut v100: u32 = v99 ^ 2413232128u32;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 3063152640u32;
    let mut v103: u32 = v100.wrapping_add(1531617269u32);
    let mut v104: u32 = v103.wrapping_sub(v102);
    let mut v105: u32 = v97 << 8 as u64;
    let mut v106: u32 = v105.wrapping_add(332933632u32);
    let mut v107: u32 = v106 ^ 332933632u32;
    let mut v108: u32 = v107 << 1 as u64;
    let mut v109: u32 = v108 & 1500127232u32;
    let mut v110: u32 = v107.wrapping_add(750063745u32);
    let mut v111: u32 = v110.wrapping_sub(v109);
    let mut v112: u32 = v104 ^ 1531617269u32;
    let mut v113: u32 = v111 ^ 750063745u32;
    let mut v114: u32 = v113 | v112;
    let mut v115: u32 = v114 << 1 as u64;
    let mut v116: u32 = v115 & 1442534094u32;
    let mut v117: u32 = v114.wrapping_add(721267047u32);
    let mut v118: u32 = v117.wrapping_sub(v116);
    let mut v119: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 ^ 50u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 92u32;
    let mut v125: u32 = v122.wrapping_add(514396462u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u32 = v118 ^ 721267047u32;
    let mut v128: u32 = v126 ^ 514396462u32;
    let mut v129: u32 = v127 | v128;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 164302u32;
    let mut v132: u32 = v129.wrapping_sub(v131);
    let mut v133: u32 = v132 << 8 as u64;
    let mut v134: u32 = v133.wrapping_add(21030656u32);
    let mut v135: u32 = v134 ^ 21030656u32;
    let mut v136: u32 = v135 << 1 as u64;
    let mut v137: u32 = v136 & 3507191296u32;
    let mut v138: u32 = v135.wrapping_add(1753595848u32);
    let mut v139: u32 = v138.wrapping_sub(v137);
    let mut v140: u32 = v139 ^ 1753595848u32;
    let mut v141: u32 = v83 ^ 59937624u32;
    let mut v142: u32 = v140 | v141;
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = v8
        .wrapping_add(18446744073709547048 as u64);
    prefix_write_sized::<8>(ctx, v144, v143);
    let mut v146: u32 = v12 as u32;
    let mut v147: u32 = v146 ^ 50u32;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 44u32;
    let mut v150: u32 = v147.wrapping_sub(v149);
    let mut v151: u32 = v150 << 16 as u64;
    let mut v152: u32 = v0 as u32;
    let mut v153: u32 = v152 ^ 50u32;
    let mut v154: u32 = v153 << 1 as u64;
    let mut v155: u32 = v154 & 216u32;
    let mut v156: u32 = v153.wrapping_sub(v155);
    let mut v157: u32 = v156 << 8 as u64;
    let mut v158: u32 = v151.wrapping_add(3407216640u32);
    let mut v159: u32 = v158 ^ 3407216640u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 1120010240u32;
    let mut v162: u32 = v159.wrapping_add(560036918u32);
    let mut v163: u32 = v162.wrapping_sub(v161);
    let mut v164: u32 = v157.wrapping_add(1291807744u32);
    let mut v165: u32 = v164 ^ 1291807744u32;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 2753901056u32;
    let mut v168: u32 = v165.wrapping_add(1376950552u32);
    let mut v169: u32 = v168.wrapping_sub(v167);
    let mut v170: u32 = v163 ^ 560036918u32;
    let mut v171: u32 = v169 ^ 1376950552u32;
    let mut v172: u32 = v170 | v171;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 75512102u32;
    let mut v175: u32 = v172.wrapping_add(37756051u32);
    let mut v176: u32 = v175.wrapping_sub(v174);
    let mut v177: u32 = v21 as u32;
    let mut v178: u32 = v177 ^ 50u32;
    let mut v179: u32 = v178 << 1 as u64;
    let mut v180: u32 = v179 & 4294967234u32;
    let mut v181: u32 = v178.wrapping_add(761137889u32);
    let mut v182: u32 = v181.wrapping_sub(v180);
    let mut v183: u32 = v176 ^ 37756051u32;
    let mut v184: u32 = v182 ^ 761137889u32;
    let mut v185: u32 = v183 | v184;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 1460340u32;
    let mut v188: u32 = v185.wrapping_sub(v187);
    let mut v189: u32 = v188 << 8 as u64;
    let mut v190: u32 = v189.wrapping_add(186923520u32);
    let mut v191: u32 = v190 ^ 186923520u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 49836544u32;
    let mut v194: u32 = v191.wrapping_add(24918491u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u32 = v17 as u32;
    let mut v197: u32 = v196 ^ 50u32;
    let mut v198: u32 = v197 << 1 as u64;
    let mut v199: u32 = v198 & 16777166u32;
    let mut v200: u32 = v197.wrapping_sub(v199);
    let mut v201: u32 = v200 << 8 as u64;
    let mut v202: u64 = v6 & (4294967295 as u64);
    let mut v203: u64 = v202 ^ (50 as u64);
    let mut v204: u64 = v203 << 1 as u64;
    let mut v205: u64 = v204 & (106 as u64);
    let mut v206: u64 = v203.wrapping_sub(v205);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207.wrapping_add(355151413u32);
    let mut v209: u32 = v195 ^ 24918491u32;
    let mut v210: u32 = v208 ^ 355151413u32;
    let mut v211: u32 = v209 | v210;
    let mut v212: u64 = v211 as u64;
    let mut v213: u32 = v24 as u32;
    let mut v214: u32 = v213 ^ 50u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 65500u32;
    let mut v217: u32 = v214.wrapping_sub(v216);
    let mut v218: u32 = v217 << 16 as u64;
    let mut v219: u32 = v218.wrapping_add(1357774848u32);
    let mut v220: u32 = v219 ^ 1357774848u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 1023016960u32;
    let mut v223: u32 = v220.wrapping_add(511573911u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u32 = v201.wrapping_add(935192320u32);
    let mut v226: u32 = v225 ^ 935192320u32;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u32 = v227 & 2066322944u32;
    let mut v229: u32 = v226.wrapping_add(1033161557u32);
    let mut v230: u32 = v229.wrapping_sub(v228);
    let mut v231: u32 = v224 ^ 511573911u32;
    let mut v232: u32 = v230 ^ 1033161557u32;
    let mut v233: u32 = v231 | v232;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 2586396338u32;
    let mut v236: u32 = v233.wrapping_add(1293198169u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u32 = v15 as u32;
    let mut v239: u32 = v238 ^ 50u32;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 12u32;
    let mut v242: u32 = v239.wrapping_add(55847686u32);
    let mut v243: u32 = v242.wrapping_sub(v241);
    let mut v244: u32 = v237 ^ 1293198169u32;
    let mut v245: u32 = v243 ^ 55847686u32;
    let mut v246: u32 = v244 | v245;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 4506326u32;
    let mut v249: u32 = v246.wrapping_sub(v248);
    let mut v250: u32 = v249 << 8 as u64;
    let mut v251: u32 = v250.wrapping_add(576809728u32);
    let mut v252: u32 = v251 ^ 576809728u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 1062274048u32;
    let mut v255: u32 = v252.wrapping_sub(v254);
    let mut v256: u32 = v255.wrapping_add(531137215u32);
    let mut v257: u32 = v256 & 1048576u32;
    let mut v258: u32 = 2016931u32.wrapping_sub(v257);
    let mut v259: u32 = v258 ^ 1411747u32;
    let mut v260: u32 = v259.wrapping_add(1773483u32);
    let mut v261: u32 = v19 as u32;
    let mut v262: u32 = v261 ^ 50u32;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 226u32;
    let mut v265: u32 = v262.wrapping_add(689732465u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u32 = v260 & 1048576u32;
    let mut v268: u32 = v266 ^ 689732465u32;
    let mut v269: u32 = v267 | v268;
    let mut v270: u32 = v269 << 1 as u64;
    let mut v271: u32 = v270 & 1115090734u32;
    let mut v272: u32 = v269.wrapping_add(557545367u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u32 = v256 & 4260364032u32;
    let mut v275: u32 = v274 ^ 293832960u32;
    let mut v276: u32 = v275 << 1 as u64;
    let mut v277: u32 = v276 & 197399552u32;
    let mut v278: u32 = v275.wrapping_add(99748352u32);
    let mut v279: u32 = v278.wrapping_sub(v277);
    let mut v280: u32 = v279 ^ 63570016u32;
    let mut v281: u32 = v280 << 1 as u64;
    let mut v282: u32 = v281 & 455072896u32;
    let mut v283: u32 = v280.wrapping_add(227536476u32);
    let mut v284: u32 = v283.wrapping_sub(v282);
    let mut v285: u32 = v273 ^ 557545367u32;
    let mut v286: u32 = v284 ^ 127725372u32;
    let mut v287: u32 = v286 | v285;
    let mut v288: u64 = v287 as u64;
    let mut v289: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v290: u64 = prefix_read_sized::<8>(ctx, v289);
    let mut v291: u64 = v290
        .wrapping_add(4423 as u64);
    let mut v292: u64 = prefix_read_sized::<1>(ctx, v291);
    let mut v293: u32 = v292 as u32;
    let mut v294: u32 = v293 & 255u32;
    let mut v295: u64 = v290
        .wrapping_add(1161 as u64);
    let mut v296: u64 = prefix_read_sized::<1>(ctx, v295);
    let mut v297: u32 = v296 as u32;
    let mut v298: u32 = v297 & 255u32;
    let mut v299: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v300: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v301: u64 = v300
        .wrapping_add(2830 as u64);
    let mut v302: u64 = prefix_read_sized::<1>(ctx, v301);
    let mut v303: u64 = v302 & (255 as u64);
    let mut v304: u64 = v8
        .wrapping_add(18446744073709551328 as u64);
    let mut v305: u64 = prefix_read_sized::<8>(ctx, v304);
    let mut v306: u64 = v305
        .wrapping_add(6107 as u64);
    let mut v307: u64 = prefix_read_sized::<1>(ctx, v306);
    let mut v308: u32 = v307 as u32;
    let mut v309: u32 = v308 & 255u32;
    let mut v310: u32 = v309 ^ 50u32;
    let mut v311: u32 = v310 << 1 as u64;
    let mut v312: u32 = v311 & 112u32;
    let mut v313: u32 = v310.wrapping_sub(v312);
    let mut v314: u32 = v313 << 16 as u64;
    let mut v315: u32 = v298 ^ 50u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316 & 444u32;
    let mut v318: u32 = v315.wrapping_sub(v317);
    let mut v319: u32 = v318 << 8 as u64;
    let mut v320: u32 = v314.wrapping_add(3744989184u32);
    let mut v321: u32 = v320 ^ 3744989184u32;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 193069056u32;
    let mut v324: u32 = v321.wrapping_add(1170326232u32);
    let mut v325: u32 = v324.wrapping_sub(v323);
    let mut v326: u32 = v319.wrapping_add(503700992u32);
    let mut v327: u32 = v326 ^ 503700992u32;
    let mut v328: u32 = v327 << 1 as u64;
    let mut v329: u32 = v328 & 1630632960u32;
    let mut v330: u32 = v327.wrapping_add(815316576u32);
    let mut v331: u32 = v330.wrapping_sub(v329);
    let mut v332: u32 = v325 ^ 1170326232u32;
    let mut v333: u32 = v331 ^ 815316576u32;
    let mut v334: u32 = v332 | v333;
    let mut v335: u32 = v334 << 1 as u64;
    let mut v336: u32 = v335 & 3749215264u32;
    let mut v337: u32 = v334.wrapping_add(1874607632u32);
    let mut v338: u32 = v337.wrapping_sub(v336);
    let mut v339: u32 = v294 ^ 50u32;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 382u32;
    let mut v342: u32 = v339.wrapping_add(1692172991u32);
    let mut v343: u32 = v342.wrapping_sub(v341);
    let mut v344: u32 = v338 ^ 1874607632u32;
    let mut v345: u32 = v343 ^ 1692172991u32;
    let mut v346: u32 = v344 | v345;
    let mut v347: u32 = v346 << 1 as u64;
    let mut v348: u32 = v347 & 13493886u32;
    let mut v349: u32 = v346.wrapping_sub(v348);
    let mut v350: u32 = v349 << 8 as u64;
    let mut v351: u32 = v350.wrapping_add(1727217408u32);
    let mut v352: u32 = v351 ^ 1727217408u32;
    let mut v353: u32 = v352 << 1 as u64;
    let mut v354: u32 = v353 & 3822681088u32;
    let mut v355: u32 = v352.wrapping_add(1911340569u32);
    let mut v356: u32 = v355.wrapping_sub(v354);
    let mut v357: u64 = v303 ^ (50 as u64);
    let mut v358: u64 = v357 << 1 as u64;
    let mut v359: u64 = v358 & (308 as u64);
    let mut v360: u64 = v357.wrapping_sub(v359);
    let mut v361: u32 = v360 as u32;
    let mut v362: u32 = v361.wrapping_add(1069035674u32);
    let mut v363: u32 = v356 ^ 1911340569u32;
    let mut v364: u32 = v362 ^ 1069035674u32;
    let mut v365: u32 = v363 | v364;
    let mut v366: u64 = v365 as u64;
    let mut v367: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v368: u64 = prefix_read_sized::<8>(ctx, v367);
    let mut v369: u64 = v368
        .wrapping_add(8 as u64);
    let mut v370: u64 = prefix_read_sized::<1>(ctx, v369);
    let mut v371: u64 = v370 & (255 as u64);
    let mut v372: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v373: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v374: u64 = v373
        .wrapping_add(3892 as u64);
    let mut v375: u64 = prefix_read_sized::<1>(ctx, v374);
    let mut v376: u32 = v375 as u32;
    let mut v377: u32 = v376 & 255u32;
    let mut v378: u64 = v368
        .wrapping_add(3103 as u64);
    let mut v379: u64 = prefix_read_sized::<1>(ctx, v378);
    let mut v380: u32 = v379 as u32;
    let mut v381: u32 = v380 & 255u32;
    let mut v382: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v383: u64 = prefix_read_sized::<8>(ctx, v382);
    let mut v384: u64 = v383
        .wrapping_add(5174 as u64);
    let mut v385: u64 = prefix_read_sized::<1>(ctx, v384);
    let mut v386: u32 = v385 as u32;
    let mut v387: u32 = v386 & 255u32;
    let mut v388: u32 = v381 ^ 50u32;
    let mut v389: u32 = v388 << 1 as u64;
    let mut v390: u32 = v389 & 480u32;
    let mut v391: u32 = v388.wrapping_sub(v390);
    let mut v392: u32 = v391 << 16 as u64;
    let mut v393: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v394: u64 = prefix_read_sized::<8>(ctx, v393);
    let mut v395: u64 = v394
        .wrapping_add(1017 as u64);
    let mut v396: u64 = prefix_read_sized::<1>(ctx, v395);
    let mut v397: u64 = v396 & (255 as u64);
    let mut v398: u32 = v387 ^ 50u32;
    let mut v399: u32 = v398 << 1 as u64;
    let mut v400: u32 = v399 & 316u32;
    let mut v401: u32 = v398.wrapping_sub(v400);
    let mut v402: u32 = v401 << 8 as u64;
    let mut v403: u64 = v371 ^ (50 as u64);
    let mut v404: u64 = v371 << 1 as u64;
    let mut v405: u64 = v404 & (10 as u64);
    let mut v406: u64 = v403.wrapping_sub(v405);
    let mut v407: u32 = v406 as u32;
    let mut v408: u32 = v407.wrapping_add(733711877u32);
    let mut v409: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v410: u64 = prefix_read_sized::<8>(ctx, v409);
    let mut v411: u64 = v410
        .wrapping_add(357 as u64);
    let mut v412: u64 = prefix_read_sized::<1>(ctx, v411);
    let mut v413: u32 = v412 as u32;
    let mut v414: u32 = v413 & 255u32;
    let mut v415: u32 = v392.wrapping_add(1106247680u32);
    let mut v416: u32 = v415 ^ 1106247680u32;
    let mut v417: u32 = v416 << 1 as u64;
    let mut v418: u32 = v417 & 1488715776u32;
    let mut v419: u32 = v416.wrapping_add(744363759u32);
    let mut v420: u32 = v419.wrapping_sub(v418);
    let mut v421: u32 = v402.wrapping_add(3024264704u32);
    let mut v422: u32 = v421 ^ 3024264704u32;
    let mut v423: u32 = v422 << 1 as u64;
    let mut v424: u32 = v423 & 912932864u32;
    let mut v425: u32 = v422.wrapping_add(1530208332u32);
    let mut v426: u32 = v425.wrapping_sub(v424);
    let mut v427: u32 = v420 ^ 744363759u32;
    let mut v428: u32 = v426 ^ 1530208332u32;
    let mut v429: u32 = v428 | v427;
    let mut v430: u32 = v429 << 1 as u64;
    let mut v431: u32 = v430 & 1169143308u32;
    let mut v432: u32 = v429.wrapping_add(1658313478u32);
    let mut v433: u32 = v432.wrapping_sub(v431);
    let mut v434: u32 = v377 ^ 50u32;
    let mut v435: u32 = v434 << 1 as u64;
    let mut v436: u32 = v435 & 454u32;
    let mut v437: u32 = v434.wrapping_add(1661899491u32);
    let mut v438: u32 = v437.wrapping_sub(v436);
    let mut v439: u32 = v433 ^ 1658313478u32;
    let mut v440: u32 = v438 ^ 1661899491u32;
    let mut v441: u32 = v439 | v440;
    let mut v442: u32 = v441 << 1 as u64;
    let mut v443: u32 = v442 & 9967286u32;
    let mut v444: u32 = v441.wrapping_sub(v443);
    let mut v445: u32 = v444 << 8 as u64;
    let mut v446: u32 = v445.wrapping_add(1275812608u32);
    let mut v447: u32 = v446 ^ 1275812608u32;
    let mut v448: u32 = v447 << 1 as u64;
    let mut v449: u32 = v448 & 3863736320u32;
    let mut v450: u32 = v447.wrapping_add(1931868264u32);
    let mut v451: u32 = v450.wrapping_sub(v449);
    let mut v452: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v453: u64 = prefix_read_sized::<8>(ctx, v452);
    let mut v454: u64 = v453
        .wrapping_add(1070 as u64);
    let mut v455: u64 = prefix_read_sized::<1>(ctx, v454);
    let mut v456: u32 = v455 as u32;
    let mut v457: u32 = v456 & 255u32;
    let mut v458: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v459: u64 = prefix_read_sized::<8>(ctx, v458);
    prefix_write_sized::<8>(ctx, v50, v459);
    let mut v461: u64 = v459
        .wrapping_add(2299 as u64);
    let mut v462: u64 = prefix_read_sized::<1>(ctx, v461);
    let mut v463: u32 = v462 as u32;
    let mut v464: u32 = v463 & 255u32;
    let mut v465: u32 = v451 ^ 1931868264u32;
    let mut v466: u32 = v408 ^ 733711877u32;
    let mut v467: u32 = v465 | v466;
    let mut v468: u64 = v467 as u64;
    let mut v469: u32 = v464 ^ 50u32;
    let mut v470: u32 = v469 << 1 as u64;
    let mut v471: u32 = v470 & 300u32;
    let mut v472: u32 = v469.wrapping_sub(v471);
    let mut v473: u32 = v472 << 16 as u64;
    let mut v474: u32 = v457 ^ 50u32;
    let mut v475: u32 = v474 << 1 as u64;
    let mut v476: u32 = v475 & 80u32;
    let mut v477: u32 = v474.wrapping_sub(v476);
    let mut v478: u32 = v477 << 8 as u64;
    let mut v479: u32 = v473.wrapping_add(1117126656u32);
    let mut v480: u32 = v479 ^ 1117126656u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 2119696384u32;
    let mut v483: u32 = v480.wrapping_add(1059861455u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u32 = v478.wrapping_add(2968266752u32);
    let mut v486: u32 = v485 ^ 2968266752u32;
    let mut v487: u32 = v486 << 1 as u64;
    let mut v488: u32 = v487 & 1841395200u32;
    let mut v489: u32 = v486.wrapping_add(920697692u32);
    let mut v490: u32 = v489.wrapping_sub(v488);
    let mut v491: u32 = v484 ^ 1059861455u32;
    let mut v492: u32 = v490 ^ 920697692u32;
    let mut v493: u32 = v491 | v492;
    let mut v494: u32 = v493 << 1 as u64;
    let mut v495: u32 = v494 & 2948553942u32;
    let mut v496: u32 = v493.wrapping_add(1474276971u32);
    let mut v497: u32 = v496.wrapping_sub(v495);
    let mut v498: u32 = v414 ^ 50u32;
    let mut v499: u32 = v498 << 1 as u64;
    let mut v500: u32 = v499 & 78u32;
    let mut v501: u32 = v498.wrapping_add(239526695u32);
    let mut v502: u32 = v501.wrapping_sub(v500);
    let mut v503: u32 = v497 ^ 1474276971u32;
    let mut v504: u32 = v502 ^ 239526695u32;
    let mut v505: u32 = v503 | v504;
    let mut v506: u32 = v505 << 1 as u64;
    let mut v507: u32 = v506 & 907040u32;
    let mut v508: u32 = v505.wrapping_sub(v507);
    let mut v509: u32 = v508 << 8 as u64;
    let mut v510: u32 = v509.wrapping_add(2263584768u32);
    let mut v511: u32 = v510 ^ 2263584768u32;
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 1830149632u32;
    let mut v514: u32 = v511.wrapping_add(915074885u32);
    let mut v515: u32 = v514.wrapping_sub(v513);
    let mut v516: u64 = v397 ^ (50 as u64);
    let mut v517: u64 = v516 << 1 as u64;
    let mut v518: u64 = v517 & (64 as u64);
    let mut v519: u64 = v516.wrapping_sub(v518);
    let mut v520: u32 = v519 as u32;
    let mut v521: u32 = v520.wrapping_add(1542850336u32);
    let mut v522: u32 = v515 ^ 915074885u32;
    let mut v523: u32 = v521 ^ 1542850336u32;
    let mut v524: u32 = v522 | v523;
    let mut v525: u64 = v524 as u64;
    let mut v526: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v527: u64 = v526
        .wrapping_add(5887 as u64);
    let mut v528: u64 = prefix_read_sized::<1>(ctx, v527);
    let mut v529: u32 = v528 as u32;
    let mut v530: u32 = v529 & 255u32;
    let mut v531: u64 = v368
        .wrapping_add(5227 as u64);
    let mut v532: u64 = prefix_read_sized::<1>(ctx, v531);
    let mut v533: u32 = v532 as u32;
    let mut v534: u32 = v533 & 255u32;
    let mut v535: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v536: u64 = prefix_read_sized::<8>(ctx, v535);
    let mut v537: u64 = v536
        .wrapping_add(1912 as u64);
    let mut v538: u64 = prefix_read_sized::<1>(ctx, v537);
    let mut v539: u32 = v538 as u32;
    let mut v540: u32 = v539 & 255u32;
    let mut v541: u32 = v540 ^ 50u32;
    let mut v542: u32 = v541 << 1 as u64;
    let mut v543: u32 = v542 & 382u32;
    let mut v544: u32 = v541.wrapping_sub(v543);
    let mut v545: u32 = v544 << 16 as u64;
    let mut v546: u32 = v530 ^ 50u32;
    let mut v547: u32 = v546 << 1 as u64;
    let mut v548: u32 = v547 & 310u32;
    let mut v549: u32 = v546.wrapping_sub(v548);
    let mut v550: u32 = v549 << 8 as u64;
    let mut v551: u32 = v545.wrapping_add(834600960u32);
    let mut v552: u32 = v551 ^ 834600960u32;
    let mut v553: u32 = v552 << 1 as u64;
    let mut v554: u32 = v553 & 1242562560u32;
    let mut v555: u32 = v552.wrapping_add(621303336u32);
    let mut v556: u32 = v555.wrapping_sub(v554);
    let mut v557: u32 = v550.wrapping_add(3867646720u32);
    let mut v558: u32 = v557 ^ 3867646720u32;
    let mut v559: u32 = v558 << 1 as u64;
    let mut v560: u32 = v559 & 1317904384u32;
    let mut v561: u32 = v558.wrapping_add(1732694184u32);
    let mut v562: u32 = v561.wrapping_sub(v560);
    let mut v563: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v564: u64 = prefix_read_sized::<8>(ctx, v563);
    let mut v565: u64 = v564
        .wrapping_add(3209 as u64);
    let mut v566: u64 = prefix_read_sized::<1>(ctx, v565);
    let mut v567: u64 = v566 & (255 as u64);
    let mut v568: u32 = v556 ^ 621303336u32;
    let mut v569: u32 = v562 ^ 1732694184u32;
    let mut v570: u32 = v568 | v569;
    let mut v571: u32 = v570 << 1 as u64;
    let mut v572: u32 = v571 & 465514738u32;
    let mut v573: u32 = v570.wrapping_add(232757369u32);
    let mut v574: u32 = v573.wrapping_sub(v572);
    let mut v575: u32 = v534 ^ 50u32;
    let mut v576: u32 = v575 << 1 as u64;
    let mut v577: u32 = v576 & 194u32;
    let mut v578: u32 = v575.wrapping_add(2040780129u32);
    let mut v579: u32 = v578.wrapping_sub(v577);
    let mut v580: u32 = v574 ^ 232757369u32;
    let mut v581: u32 = v579 ^ 2040780129u32;
    let mut v582: u32 = v580 | v581;
    let mut v583: u32 = v582 << 1 as u64;
    let mut v584: u32 = v583 & 10353274u32;
    let mut v585: u32 = v582.wrapping_sub(v584);
    let mut v586: u32 = v585 << 8 as u64;
    let mut v587: u32 = v586.wrapping_add(3472702720u32);
    let mut v588: u32 = v587 ^ 3472702720u32;
    let mut v589: u32 = v588 << 1 as u64;
    let mut v590: u32 = v589 & 1243547648u32;
    let mut v591: u32 = v588.wrapping_add(621773912u32);
    let mut v592: u32 = v591.wrapping_sub(v590);
    let mut v593: u64 = v567 ^ (50 as u64);
    let mut v594: u64 = v593 << 1 as u64;
    let mut v595: u64 = v594 & (104 as u64);
    let mut v596: u64 = v593.wrapping_sub(v595);
    let mut v597: u32 = v596 as u32;
    let mut v598: u32 = v597.wrapping_add(858831156u32);
    let mut v599: u32 = v592 ^ 621773912u32;
    let mut v600: u32 = v598 ^ 858831156u32;
    let mut v601: u32 = v599 | v600;
    let mut v602: u64 = v601 as u64;
    let mut v603: u64 = v564
        .wrapping_add(2519 as u64);
    let mut v604: u64 = prefix_read_sized::<1>(ctx, v603);
    let mut v605: u32 = v604 as u32;
    let mut v606: u32 = v605 & 255u32;
    let mut v607: u32 = v606 ^ 50u32;
    let mut v608: u32 = v607 << 1 as u64;
    let mut v609: u32 = v608 & 74u32;
    let mut v610: u32 = v607.wrapping_sub(v609);
    let mut v611: u32 = v610 << 16 as u64;
    let mut v612: u64 = v394
        .wrapping_add(4203 as u64);
    let mut v613: u64 = prefix_read_sized::<1>(ctx, v612);
    let mut v614: u32 = v613 as u32;
    let mut v615: u32 = v614 & 255u32;
    let mut v616: u32 = v615 ^ 50u32;
    let mut v617: u32 = v616 << 1 as u64;
    let mut v618: u32 = v617 & 370u32;
    let mut v619: u32 = v616.wrapping_sub(v618);
    let mut v620: u32 = v619 << 8 as u64;
    let mut v621: u32 = v611.wrapping_add(1948581888u32);
    let mut v622: u32 = v621 ^ 1948581888u32;
    let mut v623: u32 = v622 << 1 as u64;
    let mut v624: u32 = v623 & 722075648u32;
    let mut v625: u32 = v622.wrapping_add(361072600u32);
    let mut v626: u32 = v625.wrapping_sub(v624);
    let mut v627: u32 = v620.wrapping_add(1989196032u32);
    let mut v628: u32 = v627 ^ 1989196032u32;
    let mut v629: u32 = v628 << 1 as u64;
    let mut v630: u32 = v629 & 276852736u32;
    let mut v631: u32 = v628.wrapping_add(1212168315u32);
    let mut v632: u32 = v631.wrapping_sub(v630);
    let mut v633: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v634: u64 = prefix_read_sized::<8>(ctx, v633);
    let mut v635: u64 = v634
        .wrapping_add(5447 as u64);
    let mut v636: u64 = prefix_read_sized::<1>(ctx, v635);
    let mut v637: u32 = v636 as u32;
    let mut v638: u32 = v637 & 255u32;
    let mut v639: u32 = v626 ^ 361072600u32;
    let mut v640: u32 = v632 ^ 1212168315u32;
    let mut v641: u32 = v640 | v639;
    let mut v642: u32 = v641 << 1 as u64;
    let mut v643: u32 = v642 & 1003098946u32;
    let mut v644: u32 = v641.wrapping_add(501549473u32);
    let mut v645: u32 = v644.wrapping_sub(v643);
    let mut v646: u32 = v638 ^ 50u32;
    let mut v647: u32 = v646 << 1 as u64;
    let mut v648: u32 = v647 & 204u32;
    let mut v649: u32 = v646.wrapping_add(182231398u32);
    let mut v650: u32 = v649.wrapping_sub(v648);
    let mut v651: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v652: u64 = prefix_read_sized::<8>(ctx, v651);
    let mut v653: u64 = v652
        .wrapping_add(448 as u64);
    let mut v654: u64 = prefix_read_sized::<1>(ctx, v653);
    let mut v655: u32 = v654 as u32;
    let mut v656: u32 = v655 & 255u32;
    let mut v657: u32 = v645 ^ 501549473u32;
    let mut v658: u32 = v650 ^ 182231398u32;
    let mut v659: u32 = v657 | v658;
    let mut v660: u32 = v659 << 1 as u64;
    let mut v661: u32 = v660 & 11083918u32;
    let mut v662: u32 = v659.wrapping_sub(v661);
    let mut v663: u32 = v662 << 8 as u64;
    let mut v664: u32 = v663.wrapping_add(3566225152u32);
    let mut v665: u32 = v664 ^ 3566225152u32;
    let mut v666: u32 = v665 << 1 as u64;
    let mut v667: u32 = v666 & 2374780416u32;
    let mut v668: u32 = v665.wrapping_add(1187390448u32);
    let mut v669: u32 = v668.wrapping_sub(v667);
    let mut v670: u32 = v656 ^ 50u32;
    let mut v671: u32 = v670 << 1 as u64;
    let mut v672: u32 = v671 & 194u32;
    let mut v673: u32 = v670.wrapping_add(585077857u32);
    let mut v674: u32 = v673.wrapping_sub(v672);
    let mut v675: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v676: u64 = prefix_read_sized::<8>(ctx, v675);
    let mut v677: u64 = v676
        .wrapping_add(4294967294 as u64);
    let mut v678: u64 = v677 & (4294967295 as u64);
    let mut v679: u32 = v669 ^ 1187390448u32;
    let mut v680: u32 = v674 ^ 585077857u32;
    let mut v681: u32 = v679 | v680;
    let mut v682: u64 = v681 as u64;
    let mut v683: u64 = v676 << 32 as u64;
    let mut v684: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v685: u64 = (v683 as i64 >> 30 as u64)
        as u64;
    let mut v686: u64 = v685.wrapping_add(v684);
    let mut v687: u64 = prefix_read_sized::<4>(ctx, v686);
    let mut v688: u64 = v687 << 32 as u64;
    let mut v689: u64 = (v688 as i64 >> 32 as u64)
        as u64;
    let mut v690: u64 = p1
        .wrapping_add(3013102 as u64);
    let mut v691: u64 = v690.wrapping_add(v689);
    let mut v692: u64 = prefix_read_sized::<8>(ctx, v144);
    let mut v693: u64 = v692 << 1 as u64;
    let mut v694: u64 = v693 & (4294967294 as u64);
    let mut v695: u64 = v8
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<4>(ctx, v695, v694);
    let mut v697: u32 = v255.wrapping_add(3642746108u32);
    let mut v698: u8 = ((v255 > 652221187 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v699: u32 = 652221184u32.wrapping_sub(v255);
    let mut v700: u32 = v699 & v255;
    let mut v701: u64 = v697 as u64;
    let mut v702: u64 = v8
        .wrapping_add(18446744073709539012 as u64);
    prefix_write_sized::<4>(ctx, v702, v701);
    let mut v704: u64 = v8
        .wrapping_add(18446744073709550072 as u64);
    prefix_write_sized::<8>(ctx, v704, v212);
    let mut v706: u32 = v211 << 1 as u64;
    let mut v707: u64 = v706 as u64;
    let mut v708: u64 = v8
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<4>(ctx, v708, v707);
    let mut v710: u32 = v287 << 1 as u64;
    let mut v711: u64 = v710 as u64;
    let mut v712: u64 = v8
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<4>(ctx, v712, v711);
    let mut v714: u32 = v365 << 1 as u64;
    let mut v715: u64 = v714 as u64;
    let mut v716: u64 = v8
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<4>(ctx, v716, v715);
    let mut v718: u32 = v467 << 1 as u64;
    let mut v719: u64 = v718 as u64;
    let mut v720: u64 = v8
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<4>(ctx, v720, v719);
    let mut v722: u32 = v524 << 1 as u64;
    let mut v723: u64 = v722 as u64;
    let mut v724: u64 = v8
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<4>(ctx, v724, v723);
    let mut v726: u32 = v601 << 1 as u64;
    let mut v727: u64 = v726 as u64;
    let mut v728: u64 = v8
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<4>(ctx, v728, v727);
    let mut v730: u32 = v681 << 1 as u64;
    let mut v731: u64 = v730 as u64;
    let mut v732: u64 = v8
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<4>(ctx, v732, v731);
    let mut v734: u64 = p1
        .wrapping_add(3015760 as u64);
    let mut v735: u64 = v691.wrapping_sub(p1);
    *p0 = v678;
    *v1 = v602;
    *v2 = 1212196343 as u64;
    *v3 = v734;
    *v4 = v691;
    *v5 = v684;
    *v7 = v8;
    *v9 = v10;
    *v11 = v684;
    *v13 = v682;
    *v14 = v602;
    *v16 = v288;
    *v18 = v366;
    *v20 = v468;
    *v22 = v525;
    *v23 = v692;
    let mut v752: u32 = (v697 as u64 >> 24 as u64)
        as u32;
    let mut v753: u32 = v752 & 128u32;
    let mut v754: u32 = v698 as u32;
    let mut v755: u32 = (v700 as u64 >> 20 as u64)
        as u32;
    let mut v756: u32 = v755 & 2048u32;
    let mut v757: u32 = v753 | v754;
    let mut v758: u32 = v757 | v756;
    let mut v759: u32 = v758 | 4u32;
    let mut v760: u64 = v759 as u64;
    *v25 = v760;
    *v26 = 2245 as u64;
    return v735;
}
pub(crate) unsafe fn temari_spc_key_setup_2e0450(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v2 as u32;
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v26.wrapping_add(1428630633u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(1392414635u32);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v36
        .wrapping_mul(125400505 as u64);
    let mut v38: u64 = v37 >> 40 as u64;
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39.wrapping_mul(4294958528u32);
    let mut v41: u32 = v35.wrapping_add(v40);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v34 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = v42 << 2 as u64;
    let mut v50: u64 = v44.wrapping_add(v49);
    prefix_write_sized::<4>(ctx, v50, v48);
    let mut v52: u64 = v2 & (4294967295 as u64);
    let mut v53: u8 = ((v52 == (1212196598 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v2.wrapping_add(1 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: u64 = (if v53 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v53 as u64;
    let mut v63: u64 = v0.wrapping_add(v62);
    let mut v64: u64 = v61 << 1 as u64;
    let mut v65: u64 = v64.wrapping_add(v0);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = v63 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v10);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v4);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v4 ^ v72;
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
    *p0 = v66;
    *v60 = v44;
    *v1 = v55;
    *v3 = v4;
    *v59 = v73;
    *v58 = v61;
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
    *v57 = v116;
    *v56 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2e04cb(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v0.wrapping_add(1 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v29
        .wrapping_add(886128334 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v11
        .wrapping_add(18446744073709547048 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v11
        .wrapping_add(18446744073709550072 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        .wrapping_add(1381627381 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v43);
    let mut v45: u64 = v21
        .wrapping_add(872243505 as u64);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v11
        .wrapping_add(18446744073709541064 as u64);
    prefix_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = v23
        .wrapping_add(2110586797 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v11
        .wrapping_add(18446744073709541200 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v25
        .wrapping_add(787792122 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u64 = v11
        .wrapping_add(18446744073709541280 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u64 = v27
        .wrapping_add(1028036089 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v11
        .wrapping_add(18446744073709541304 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v19
        .wrapping_add(1291808824 as u64);
    let mut v62: u64 = v61 & (4294967295 as u64);
    let mut v63: u64 = v11
        .wrapping_add(18446744073709541256 as u64);
    prefix_write_sized::<8>(ctx, v63, v62);
    let mut v65: u64 = v17
        .wrapping_add(2010882788 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    let mut v67: u64 = v11
        .wrapping_add(18446744073709541048 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v11
        .wrapping_add(18446744073709550936 as u64);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 & (1772256668 as u64);
    prefix_write_sized::<4>(ctx, v69, v71);
    let mut v73: u64 = v11
        .wrapping_add(18446744073709550968 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 & (2763254762 as u64);
    prefix_write_sized::<4>(ctx, v73, v75);
    let mut v77: u64 = v11
        .wrapping_add(18446744073709551000 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v78 & (1744487010 as u64);
    prefix_write_sized::<4>(ctx, v77, v79);
    let mut v81: u64 = v11
        .wrapping_add(18446744073709550960 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v82 & (4221173594 as u64);
    prefix_write_sized::<4>(ctx, v81, v83);
    let mut v85: u64 = v11
        .wrapping_add(18446744073709551024 as u64);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 & (1575584244 as u64);
    prefix_write_sized::<4>(ctx, v85, v87);
    let mut v89: u64 = v11
        .wrapping_add(18446744073709551080 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v90 & (2056072178 as u64);
    prefix_write_sized::<4>(ctx, v89, v91);
    let mut v93: u64 = v11
        .wrapping_add(18446744073709551016 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v94 & (2583617648 as u64);
    prefix_write_sized::<4>(ctx, v93, v95);
    let mut v97: u64 = v11
        .wrapping_add(18446744073709551056 as u64);
    let mut v98: u64 = prefix_read_sized::<4>(ctx, v97);
    let mut v99: u64 = v98 & (4021765576 as u64);
    prefix_write_sized::<4>(ctx, v97, v99);
    let mut v101: u64 = v0 << 32 as u64;
    let mut v102: u64 = (v101 as i64 >> 30 as u64)
        as u64;
    let mut v103: u64 = v15.wrapping_add(v102);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v105: u64 = v104 << 32 as u64;
    let mut v106: u64 = (v105 as i64 >> 32 as u64)
        as u64;
    let mut v107: u64 = p1
        .wrapping_add(3015883 as u64);
    let mut v108: u64 = v106.wrapping_add(v107);
    let mut v109: u8 = ((v108 < v107) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v110: u64 = (18446744073706535732 as u64)
        .wrapping_sub(p1);
    let mut v111: u64 = v110 ^ v106;
    let mut v112: u64 = v108 ^ v107;
    let mut v113: u64 = v112 & v111;
    let mut v114: u8 = ((v108 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v115: u8 = v108 as u8;
    let mut v116: u8 = (v115 as u64 >> 4 as u64)
        as u8;
    let mut v117: u8 = v116 ^ v115;
    let mut v118: u8 = (v117 as u64 >> 2 as u64)
        as u8;
    let mut v119: u8 = v118 ^ v117;
    let mut v120: u8 = (v119 as u64 >> 1 as u64)
        as u8;
    let mut v121: u8 = v120 ^ v119;
    let mut v122: u64 = v11
        .wrapping_add(18446744073709551528 as u64);
    let mut v123: u64 = prefix_read_sized::<8>(ctx, v122);
    let mut v124: u64 = v108.wrapping_sub(p1);
    *p0 = v106;
    *v1 = v2;
    *v3 = v108;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v66;
    *v18 = v62;
    *v20 = v46;
    *v22 = v50;
    *v24 = v123;
    *v26 = 296893413 as u64;
    *v28 = v37;
    let mut v141: u8 = v121 << 2 as u64;
    let mut v142: u8 = v141 & 4u8;
    let mut v143: u8 = v109;
    let mut v144: u8 = v142 | v143;
    let mut v145: u8 = v144 ^ 4u8;
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = (if v114 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v148: u64 = v108 >> 56 as u64;
    let mut v149: u64 = v148 & (128 as u64);
    let mut v150: u64 = v113 >> 52 as u64;
    let mut v151: u64 = v150 & (2048 as u64);
    let mut v152: u64 = v149 | v147;
    let mut v153: u64 = v152 | v151;
    let mut v154: u64 = v153 | v146;
    *v30 = v154;
    *v31 = 2245 as u64;
    return v124;
}
pub(crate) unsafe fn temari_spc_key_setup_2e05c0(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v7 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(1930597531u32);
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
    let mut v24: u32 = v23 ^ 2818046876u32;
    let mut v25: u32 = v22 << 1 as u64;
    let mut v26: u32 = v25 & 348u32;
    let mut v27: u32 = v26 ^ 68u32;
    let mut v28: u32 = v27.wrapping_add(v24);
    let mut v29: u64 = v5
        .wrapping_add(3725 as u64);
    let mut v30: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v30 & (255 as u64);
    let mut v32: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u32 = v28.wrapping_mul(6419u32);
    let mut v35: u32 = v34.wrapping_add(1369110588u32);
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
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48
        .wrapping_add(4165 as u64);
    let mut v50: u64 = prefix_read_sized::<1>(ctx, v49);
    let mut v51: u64 = v50 & (255 as u64);
    let mut v52: u64 = v1
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v42 << 2 as u64;
    let mut v55: u64 = v54.wrapping_add(v44);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58.wrapping_add(61 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = v60 & (255 as u64);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u32 = v56 as u32;
    let mut v65: u32 = (v64 as u64 >> 8 as u64)
        as u32;
    let mut v66: u32 = v65 & 255u32;
    let mut v67: u32 = v66 ^ 30u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 376u32;
    let mut v70: u64 = v56 & (255 as u64);
    let mut v71: u32 = (v64 as u64 >> 16 as u64)
        as u32;
    let mut v72: u32 = v71 & 255u32;
    let mut v73: u32 = v72 ^ 218u32;
    let mut v74: u32 = v67.wrapping_add(3282229692u32);
    let mut v75: u32 = v74.wrapping_sub(v69);
    let mut v76: u32 = v73 << 1 as u64;
    let mut v77: u32 = v76 & 148u32;
    let mut v78: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79
        .wrapping_add(1108 as u64);
    let mut v81: u64 = prefix_read_sized::<1>(ctx, v80);
    let mut v82: u64 = v81 & (255 as u64);
    let mut v83: u64 = v1
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v83, v82);
    let mut v85: u32 = v73.wrapping_add(659274u32);
    let mut v86: u32 = v85.wrapping_sub(v77);
    let mut v87: u32 = v86 ^ 164443u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v75 ^ 1105869629u32;
    let mut v90: u32 = v88 & 402022u32;
    let mut v91: u32 = v87.wrapping_add(22483251u32);
    let mut v92: u32 = v91.wrapping_sub(v90);
    let mut v93: u32 = v89 << 1 as u64;
    let mut v94: u32 = v93 & 75567338u32;
    let mut v95: u32 = v89.wrapping_add(1189189749u32);
    let mut v96: u32 = v95.wrapping_sub(v94);
    let mut v97: u64 = v70 ^ (178 as u64);
    let mut v98: u64 = v97 << 1 as u64;
    let mut v99: u64 = v98 & (350 as u64);
    let mut v100: u64 = v97.wrapping_sub(v99);
    let mut v101: u32 = v100 as u32;
    let mut v102: u32 = v101.wrapping_add(422062511u32);
    let mut v103: u32 = v102 ^ 161024043u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104 & 537007594u32;
    let mut v106: u32 = v92 ^ 23043095u32;
    let mut v107: u32 = v103.wrapping_add(289643253u32);
    let mut v108: u32 = v107.wrapping_sub(v105);
    let mut v109: u32 = (v64 as u64 >> 24 as u64)
        as u32;
    let mut v110: u32 = v109 ^ 77u32;
    let mut v111: u32 = v110.wrapping_mul(5621u32);
    let mut v112: u32 = v111 ^ 1572761571u32;
    let mut v113: u32 = v110.wrapping_mul(11242u32);
    let mut v114: u32 = v113 & 3989446u32;
    let mut v115: u32 = v112.wrapping_add(2754234183u32);
    let mut v116: u32 = v115.wrapping_add(v114);
    let mut v117: u64 = v116 as u64;
    let mut v118: u64 = v117
        .wrapping_mul(2859588109 as u64);
    let mut v119: u64 = v118 >> 44 as u64;
    let mut v120: u32 = v96 ^ 3299441205u32;
    let mut v121: u32 = v119 as u32;
    let mut v122: u32 = v121.wrapping_mul(4294961144u32);
    let mut v123: u32 = v122.wrapping_add(v116);
    let mut v124: u64 = v123 as u64;
    let mut v125: u32 = v106.wrapping_mul(5621u32);
    let mut v126: u32 = v125 ^ 2128543545u32;
    let mut v127: u32 = v106.wrapping_mul(11242u32);
    let mut v128: u32 = v127 & 2109603442u32;
    let mut v129: u32 = v126.wrapping_add(2198452209u32);
    let mut v130: u32 = v129.wrapping_add(v128);
    let mut v131: u32 = v120.wrapping_mul(5621u32);
    let mut v132: u32 = v131 ^ 3755179517u32;
    let mut v133: u32 = v120.wrapping_mul(11242u32);
    let mut v134: u32 = v133 & 1067908090u32;
    let mut v135: u32 = v134.wrapping_add(571816237u32);
    let mut v136: u32 = v135.wrapping_add(v132);
    let mut v137: u64 = v130 as u64;
    let mut v138: u64 = v137
        .wrapping_mul(2859588109 as u64);
    let mut v139: u64 = v138 >> 44 as u64;
    let mut v140: u32 = v139 as u32;
    let mut v141: u32 = v140.wrapping_mul(4294961144u32);
    let mut v142: u32 = v108 ^ 32685047u32;
    let mut v143: u32 = v141.wrapping_add(v130);
    let mut v144: u64 = v143 as u64;
    let mut v145: u32 = v142.wrapping_mul(5621u32);
    let mut v146: u32 = v142.wrapping_mul(11242u32);
    let mut v147: u32 = v145 ^ 2139093953u32;
    let mut v148: u32 = v146 & 2130704258u32;
    let mut v149: u32 = v148.wrapping_add(2187901801u32);
    let mut v150: u32 = v149.wrapping_add(v147);
    let mut v151: u64 = v136 as u64;
    let mut v152: u64 = v151
        .wrapping_mul(2859588109 as u64);
    let mut v153: u64 = v152 >> 44 as u64;
    let mut v154: u32 = v153 as u32;
    let mut v155: u32 = v154.wrapping_mul(4294961144u32);
    let mut v156: u64 = v19.wrapping_add(v124);
    let mut v157: u64 = prefix_read_sized::<1>(ctx, v156);
    let mut v158: u32 = v157 as u32;
    let mut v159: u32 = v158 & 255u32;
    let mut v160: u32 = v159 ^ 50u32;
    let mut v161: u32 = v155.wrapping_add(v136);
    let mut v162: u64 = v161 as u64;
    let mut v163: u32 = v160 << 1 as u64;
    let mut v164: u32 = v163 & 186u32;
    let mut v165: u32 = v160.wrapping_sub(v164);
    let mut v166: u64 = v150 as u64;
    let mut v167: u64 = v166
        .wrapping_mul(2859588109 as u64);
    let mut v168: u64 = v167 >> 44 as u64;
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169.wrapping_mul(4294961144u32);
    let mut v171: u64 = v19.wrapping_add(v144);
    let mut v172: u64 = prefix_read_sized::<1>(ctx, v171);
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173 & 255u32;
    let mut v175: u32 = v170.wrapping_add(v150);
    let mut v176: u64 = v175 as u64;
    let mut v177: u32 = v165 << 16 as u64;
    let mut v178: u32 = v174 ^ 50u32;
    let mut v179: u32 = v174 << 1 as u64;
    let mut v180: u64 = v19.wrapping_add(v162);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u32 = v181 as u32;
    let mut v183: u32 = v182 & 255u32;
    let mut v184: u32 = v179 & 8u32;
    let mut v185: u32 = v178.wrapping_sub(v184);
    let mut v186: u32 = v185 << 8 as u64;
    let mut v187: u64 = v19.wrapping_add(v176);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u64 = v188 & (255 as u64);
    let mut v190: u32 = v177.wrapping_add(3680305152u32);
    let mut v191: u32 = v190 ^ 3680305152u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 1327759360u32;
    let mut v194: u32 = v186.wrapping_add(2130838528u32);
    let mut v195: u32 = v194 ^ 2130838528u32;
    let mut v196: u32 = v191.wrapping_add(1737622664u32);
    let mut v197: u32 = v196.wrapping_sub(v193);
    let mut v198: u32 = v195 << 1 as u64;
    let mut v199: u32 = v198 & 1294742016u32;
    let mut v200: u32 = v8.wrapping_mul(6419u32);
    let mut v201: u32 = v195.wrapping_add(647371073u32);
    let mut v202: u32 = v201.wrapping_sub(v199);
    let mut v203: u32 = v197 ^ 1737622664u32;
    let mut v204: u32 = v202 ^ 647371073u32;
    let mut v205: u32 = v204 | v203;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 215732184u32;
    let mut v208: u32 = v200.wrapping_add(1242877375u32);
    let mut v209: u64 = v208 as u64;
    let mut v210: u64 = v209
        .wrapping_mul(125400505 as u64);
    let mut v211: u64 = v210 >> 40 as u64;
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212.wrapping_mul(4294958528u32);
    let mut v214: u32 = v205.wrapping_add(107866092u32);
    let mut v215: u32 = v214.wrapping_sub(v207);
    let mut v216: u32 = v213.wrapping_add(v208);
    let mut v217: u64 = v216 as u64;
    let mut v218: u32 = v183 ^ 50u32;
    let mut v219: u32 = v218 << 1 as u64;
    let mut v220: u64 = v48
        .wrapping_add(1419 as u64);
    let mut v221: u64 = prefix_read_sized::<1>(ctx, v220);
    let mut v222: u32 = v219 & 106u32;
    let mut v223: u32 = v218.wrapping_add(242546229u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u64 = v189 ^ (50 as u64);
    let mut v226: u32 = v215 ^ 107866092u32;
    let mut v227: u32 = v224 ^ 242546229u32;
    let mut v228: u64 = v188 << 1 as u64;
    let mut v229: u64 = v228 & (128 as u64);
    let mut v230: u32 = v226 | v227;
    let mut v231: u32 = v230 << 1 as u64;
    let mut v232: u32 = v231 & 4559744u32;
    let mut v233: u32 = v230.wrapping_sub(v232);
    let mut v234: u32 = v233 << 8 as u64;
    let mut v235: u32 = v234.wrapping_add(2731130880u32);
    let mut v236: u64 = v225.wrapping_sub(v229);
    let mut v237: u32 = v236 as u32;
    let mut v238: u32 = v237.wrapping_add(1838586944u32);
    let mut v239: u32 = v235 ^ 2731130880u32;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 1706324992u32;
    let mut v242: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v243: u64 = prefix_read_sized::<8>(ctx, v242);
    let mut v244: u64 = v243
        .wrapping_add(1381 as u64);
    let mut v245: u64 = prefix_read_sized::<1>(ctx, v244);
    let mut v246: u32 = v239.wrapping_add(853162581u32);
    let mut v247: u32 = v246.wrapping_sub(v241);
    let mut v248: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v249: u64 = prefix_read_sized::<8>(ctx, v248);
    let mut v250: u64 = v249
        .wrapping_add(3505 as u64);
    let mut v251: u64 = prefix_read_sized::<1>(ctx, v250);
    let mut v252: u32 = v247 ^ 853162581u32;
    let mut v253: u32 = v238 ^ 1838586944u32;
    let mut v254: u32 = v252 | v253;
    let mut v255: u32 = v254 << 1 as u64;
    let mut v256: u32 = v255 & 2615131752u32;
    let mut v257: u32 = v254.wrapping_add(1307565876u32);
    let mut v258: u32 = v257.wrapping_sub(v256);
    let mut v259: u64 = v258 as u64;
    let mut v260: u64 = v1
        .wrapping_add(18446744073709550880 as u64);
    let mut v261: u64 = prefix_read_sized::<8>(ctx, v260);
    let mut v262: u64 = v261
        .wrapping_add(3247 as u64);
    let mut v263: u64 = prefix_read_sized::<1>(ctx, v262);
    let mut v264: u64 = v5
        .wrapping_add(266 as u64);
    let mut v265: u64 = prefix_read_sized::<1>(ctx, v264);
    let mut v266: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v267: u64 = prefix_read_sized::<8>(ctx, v266);
    let mut v268: u64 = v267
        .wrapping_add(706 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u64 = v269 & (255 as u64);
    let mut v271: u64 = v1
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v271, v270);
    let mut v273: u64 = v243
        .wrapping_add(1563 as u64);
    let mut v274: u64 = prefix_read_sized::<1>(ctx, v273);
    let mut v275: u64 = v48
        .wrapping_add(994 as u64);
    let mut v276: u64 = prefix_read_sized::<1>(ctx, v275);
    let mut v277: u64 = v276 & (255 as u64);
    let mut v278: u64 = v1
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v278, v277);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v281: u64 = prefix_read_sized::<8>(ctx, v280);
    let mut v282: u64 = v281
        .wrapping_add(5174 as u64);
    let mut v283: u64 = prefix_read_sized::<1>(ctx, v282);
    let mut v284: u64 = v283 & (255 as u64);
    let mut v285: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v285, v284);
    let mut v287: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v288: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v289: u64 = v288
        .wrapping_add(5371 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u64 = v290 & (255 as u64);
    let mut v292: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v292, v291);
    let mut v294: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v295: u64 = prefix_read_sized::<8>(ctx, v294);
    let mut v296: u64 = v295
        .wrapping_add(5333 as u64);
    let mut v297: u64 = prefix_read_sized::<1>(ctx, v296);
    let mut v298: u64 = v297 & (255 as u64);
    let mut v299: u64 = v1
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v299, v298);
    let mut v301: u64 = v249
        .wrapping_add(5500 as u64);
    let mut v302: u64 = prefix_read_sized::<1>(ctx, v301);
    let mut v303: u64 = v302 & (255 as u64);
    let mut v304: u64 = v1
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v304, v303);
    let mut v306: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v306);
    let mut v308: u64 = v307
        .wrapping_add(2041 as u64);
    let mut v309: u64 = prefix_read_sized::<1>(ctx, v308);
    let mut v310: u64 = v309 & (255 as u64);
    let mut v311: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v311, v310);
    let mut v313: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    let mut v314: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v315: u64 = v314
        .wrapping_add(5409 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u64 = v316 & (255 as u64);
    let mut v318: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v318, v317);
    let mut v320: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    let mut v321: u64 = prefix_read_sized::<8>(ctx, v320);
    let mut v322: u64 = v321
        .wrapping_add(3050 as u64);
    let mut v323: u64 = prefix_read_sized::<1>(ctx, v322);
    let mut v324: u64 = v323 & (255 as u64);
    let mut v325: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v325, v324);
    let mut v327: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v328: u64 = prefix_read_sized::<8>(ctx, v327);
    let mut v329: u64 = v328
        .wrapping_add(3209 as u64);
    let mut v330: u64 = prefix_read_sized::<1>(ctx, v329);
    let mut v331: u64 = v330 & (255 as u64);
    let mut v332: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v332, v331);
    let mut v334: u64 = v249
        .wrapping_add(1692 as u64);
    let mut v335: u64 = prefix_read_sized::<1>(ctx, v334);
    let mut v336: u64 = v335 & (255 as u64);
    let mut v337: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v337, v336);
    let mut v339: u64 = v295
        .wrapping_add(1912 as u64);
    let mut v340: u64 = prefix_read_sized::<1>(ctx, v339);
    let mut v341: u64 = v340 & (255 as u64);
    let mut v342: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v342, v341);
    let mut v344: u64 = v249
        .wrapping_add(1768 as u64);
    let mut v345: u64 = prefix_read_sized::<1>(ctx, v344);
    let mut v346: u64 = v345 & (255 as u64);
    let mut v347: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v347, v346);
    let mut v349: u64 = v5
        .wrapping_add(486 as u64);
    let mut v350: u64 = prefix_read_sized::<1>(ctx, v349);
    let mut v351: u64 = v350 & (255 as u64);
    let mut v352: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v352, v351);
    let mut v354: u64 = v1
        .wrapping_add(18446744073709551336 as u64);
    let mut v355: u64 = prefix_read_sized::<8>(ctx, v354);
    let mut v356: u64 = v355
        .wrapping_add(463 as u64);
    let mut v357: u64 = prefix_read_sized::<1>(ctx, v356);
    let mut v358: u64 = v357 & (255 as u64);
    let mut v359: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v359, v358);
    let mut v361: u64 = v267
        .wrapping_add(4878 as u64);
    let mut v362: u64 = prefix_read_sized::<1>(ctx, v361);
    let mut v363: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v364: u64 = v217 << 2 as u64;
    let mut v365: u64 = v363.wrapping_add(v364);
    prefix_write_sized::<4>(ctx, v365, v259);
    let mut v367: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v368: u64 = prefix_read_sized::<8>(ctx, v367);
    let mut v369: u64 = v7 & (4294967295 as u64);
    let mut v370: u8 = ((v369 == (296893668 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v371: u64 = v7.wrapping_add(1 as u64);
    let mut v372: u64 = v371 & (4294967295 as u64);
    let mut v373: u64 = v362 & (255 as u64);
    let mut v374: u64 = v274 & (255 as u64);
    let mut v375: u64 = v265 & (255 as u64);
    let mut v376: u64 = v263 & (255 as u64);
    let mut v377: u64 = v251 & (255 as u64);
    let mut v378: u64 = v245 & (255 as u64);
    let mut v379: u64 = v221 & (255 as u64);
    let mut v380: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v381: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v382: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v383: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v384: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v385: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v386: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v387: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v388: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v389: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v390: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v391: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v392: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v393: u64 = (if v370 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v394: u64 = v368.wrapping_add(v393);
    let mut v395: u64 = v394 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v367, v395);
    let mut v397: u64 = v370 as u64;
    let mut v398: u64 = v368.wrapping_add(v397);
    let mut v399: u64 = v398 << 32 as u64;
    let mut v400: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v401: u64 = (v399 as i64 >> 30 as u64)
        as u64;
    let mut v402: u64 = v400.wrapping_add(v401);
    let mut v403: u64 = prefix_read_sized::<4>(ctx, v402);
    let mut v404: u64 = v403 << 32 as u64;
    let mut v405: u64 = (v404 as i64 >> 32 as u64)
        as u64;
    let mut v406: u64 = p1
        .wrapping_add(3016128 as u64);
    let mut v407: u64 = v405.wrapping_add(v406);
    let mut v408: u8 = ((v407 < v405) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v409: u64 = (18446744073706535487 as u64)
        .wrapping_sub(p1);
    let mut v410: u64 = v409 ^ v405;
    let mut v411: u64 = v407 ^ v405;
    let mut v412: u64 = v411 & v410;
    let mut v413: u8 = ((v407 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v414: u8 = v407 as u8;
    let mut v415: u8 = (v414 as u64 >> 4 as u64)
        as u8;
    let mut v416: u8 = v415 ^ v414;
    let mut v417: u8 = (v416 as u64 >> 2 as u64)
        as u8;
    let mut v418: u8 = v417 ^ v416;
    let mut v419: u8 = (v418 as u64 >> 1 as u64)
        as u8;
    let mut v420: u8 = v419 ^ v418;
    *p0 = v407;
    *v392 = v395;
    *v391 = v372;
    *v390 = v373;
    *v389 = v377;
    *v388 = v406;
    *v0 = v1;
    *v2 = v3;
    *v387 = v376;
    *v386 = v217;
    *v385 = v379;
    *v384 = v374;
    *v383 = v378;
    *v4 = v5;
    *v6 = v372;
    *v382 = v375;
    let mut v437: u8 = v420 << 2 as u64;
    let mut v438: u8 = v437 & 4u8;
    let mut v439: u8 = v408;
    let mut v440: u8 = v438 | v439;
    let mut v441: u8 = v440 ^ 4u8;
    let mut v442: u64 = v441 as u64;
    let mut v443: u64 = (if v413 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v444: u64 = v407 >> 56 as u64;
    let mut v445: u64 = v444 & (128 as u64);
    let mut v446: u64 = v412 >> 52 as u64;
    let mut v447: u64 = v446 & (2048 as u64);
    let mut v448: u64 = v445 | v443;
    let mut v449: u64 = v448 | v447;
    let mut v450: u64 = v449 | v442;
    *v381 = v450;
    *v380 = 2245 as u64;
    let mut v453: u64 = v407.wrapping_sub(p1);
    return v453;
}
