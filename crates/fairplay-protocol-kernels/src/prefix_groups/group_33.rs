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
pub(crate) unsafe fn temari_spc_key_setup_2d8fb0(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v26.wrapping_add(2157837020u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(2185823860u32);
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
    let mut v53: u8 = ((v52 == (523572429 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v0.wrapping_add(1 as u64);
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
    let mut v61: u32 = (if v53 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = v53 as u64;
    let mut v64: u32 = v4 as u32;
    let mut v65: u64 = v4.wrapping_add(v63);
    let mut v66: u32 = v64.wrapping_sub(v61);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v65 << 32 as u64;
    let mut v69: u64 = (v68 as i64 >> 30 as u64)
        as u64;
    let mut v70: u64 = v16.wrapping_add(v69);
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
    *v60 = v44;
    *v1 = v2;
    *v3 = v67;
    *v59 = v74;
    *v58 = v62;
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
    *v57 = v117;
    *v56 = 2245 as u64;
    let mut v120: u64 = v74.wrapping_sub(p1);
    return v120;
}
pub(crate) unsafe fn temari_spc_key_setup_2d9028(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v4.wrapping_add(7 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v22
        .wrapping_add(1423634734 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709546912 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v18
        .wrapping_add(1076368613 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709547016 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v14 & (1576925694 as u64);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709546976 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v26
        .wrapping_add(1027927279 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709544488 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v28
        .wrapping_add(620523420 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709541152 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v16
        .wrapping_add(757307425 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709540976 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v10
        .wrapping_add(18446744073709550376 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(1933983466 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709550944 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 & (2847269468 as u64);
    prefix_write_sized::<4>(ctx, v63, v65);
    let mut v67: u64 = v10
        .wrapping_add(18446744073709551208 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 & (2152737226 as u64);
    prefix_write_sized::<4>(ctx, v67, v69);
    let mut v71: u64 = v24 & (4294967295 as u64);
    let mut v72: u64 = v71 ^ (788462847 as u64);
    let mut v73: u64 = v10
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709551184 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v76 & (2055854558 as u64);
    prefix_write_sized::<4>(ctx, v75, v77);
    let mut v79: u64 = v10
        .wrapping_add(18446744073709551064 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & (1241046840 as u64);
    prefix_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & (1514614850 as u64);
    prefix_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (3867966932 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v4 << 32 as u64;
    let mut v92: u64 = (v91 as i64 >> 30 as u64)
        as u64;
    let mut v93: u64 = v20.wrapping_add(v92);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v94 << 32 as u64;
    let mut v96: u64 = (v95 as i64 >> 32 as u64)
        as u64;
    let mut v97: u64 = p1
        .wrapping_add(2986024 as u64);
    let mut v98: u64 = v96.wrapping_add(v97);
    let mut v99: u8 = ((v98 < v97) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v100: u64 = (18446744073706565591 as u64)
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
    let mut v112: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v10
        .wrapping_add(18446744073709551408 as u64);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v114);
    let mut v116: u64 = v98.wrapping_sub(p1);
    *p0 = v96;
    *v0 = v1;
    *v2 = v98;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v43;
    *v15 = 1236763630 as u64;
    *v17 = v113;
    *v19 = v115;
    *v21 = v36;
    *v23 = v72;
    *v25 = v47;
    *v27 = v51;
    let mut v133: u8 = v111 << 2 as u64;
    let mut v134: u8 = v133 & 4u8;
    let mut v135: u8 = v99;
    let mut v136: u8 = v134 | v135;
    let mut v137: u8 = v136 ^ 4u8;
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = (if v104 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v140: u64 = v98 >> 56 as u64;
    let mut v141: u64 = v140 & (128 as u64);
    let mut v142: u64 = v103 >> 52 as u64;
    let mut v143: u64 = v142 & (2048 as u64);
    let mut v144: u64 = v141 | v139;
    let mut v145: u64 = v144 | v143;
    let mut v146: u64 = v145 | v138;
    *v29 = v146;
    *v30 = 2245 as u64;
    return v116;
}
pub(crate) unsafe fn temari_spc_key_setup_2d9110(ctx: *mut super::prefix_context, 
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
    let mut v22: u32 = v11 as u32;
    let mut v23: u32 = v22.wrapping_mul(5621u32);
    let mut v24: u32 = v23.wrapping_add(1729875702u32);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v25
        .wrapping_mul(2859588109 as u64);
    let mut v27: u64 = v26 >> 44 as u64;
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28.wrapping_mul(4294961144u32);
    let mut v30: u32 = v29.wrapping_add(v24);
    let mut v31: u32 = v30 ^ 4185112563u32;
    let mut v32: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u32 = v30 << 1 as u64;
    let mut v35: u32 = v34 & 16358u32;
    let mut v36: u32 = v31.wrapping_add(109854733u32);
    let mut v37: u32 = v36.wrapping_add(v35);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v33.wrapping_add(v38);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u32 = v40 as u32;
    let mut v42: u32 = v41 << 1 as u64;
    let mut v43: u32 = v42 & 382u32;
    let mut v44: u32 = v43 ^ 100u32;
    let mut v45: u32 = v41 & 255u32;
    let mut v46: u32 = v45 ^ 3959418765u32;
    let mut v47: u32 = v44.wrapping_add(v46);
    let mut v48: u32 = v47.wrapping_mul(6419u32);
    let mut v49: u32 = v48.wrapping_add(2146599607u32);
    let mut v50: u64 = v49 as u64;
    let mut v51: u64 = v50
        .wrapping_mul(125400505 as u64);
    let mut v52: u64 = v51 >> 41 as u64;
    let mut v53: u32 = v52 as u32;
    let mut v54: u32 = v53.wrapping_mul(4294949760u32);
    let mut v55: u32 = v54.wrapping_add(v49);
    let mut v56: u32 = v55 ^ 1874852862u32;
    let mut v57: u32 = v55 << 1 as u64;
    let mut v58: u32 = v57 & 63484u32;
    let mut v59: u32 = v58.wrapping_add(v56);
    let mut v60: u32 = v59.wrapping_add(2420114434u32);
    let mut v61: u8 = ((v60 < 8768 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u32 = (if v61 as i32 != 0 {
        2420114434 as u64
    } else {
        2420105666 as u64
    }) as u32;
    let mut v63: u32 = v62.wrapping_add(v59);
    let mut v64: u64 = v63 as u64;
    let mut v65: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v6
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v64 << 2 as u64;
    let mut v70: u64 = v69.wrapping_add(v66);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v73
        .wrapping_add(850 as u64);
    let mut v75: u64 = prefix_read_sized::<1>(ctx, v74);
    let mut v76: u64 = v75 & (255 as u64);
    let mut v77: u64 = v6
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, v77, v76);
    let mut v79: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v80
        .wrapping_add(5902 as u64);
    let mut v82: u64 = prefix_read_sized::<1>(ctx, v81);
    let mut v83: u64 = v82 & (255 as u64);
    let mut v84: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v84, v83);
    let mut v86: u64 = v15
        .wrapping_add(3854 as u64);
    let mut v87: u64 = prefix_read_sized::<1>(ctx, v86);
    let mut v88: u64 = v87 & (255 as u64);
    let mut v89: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v89, v88);
    let mut v91: u64 = v13
        .wrapping_add(2572 as u64);
    let mut v92: u64 = prefix_read_sized::<1>(ctx, v91);
    let mut v93: u64 = v92 & (255 as u64);
    let mut v94: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v94, v93);
    let mut v96: u64 = v71 >> 8 as u64;
    let mut v97: u64 = v96 & (255 as u64);
    let mut v98: u64 = v97 ^ (221 as u64);
    let mut v99: u64 = v98 << 1 as u64;
    let mut v100: u64 = v99 & (438 as u64);
    let mut v101: u64 = v98.wrapping_sub(v100);
    let mut v102: u32 = v101 as u32;
    let mut v103: u32 = v102.wrapping_add(32744411u32);
    let mut v104: u32 = v103 ^ 8356827u32;
    let mut v105: u32 = v71 as u32;
    let mut v106: u32 = v105 & 255u32;
    let mut v107: u32 = v104 << 1 as u64;
    let mut v108: u32 = v106 ^ 204u32;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v107 & 33566682u32;
    let mut v111: u32 = v109 & 256u32;
    let mut v112: u32 = v108.wrapping_add(1829241984u32);
    let mut v113: u32 = v112.wrapping_sub(v111);
    let mut v114: u32 = v113 ^ 882607128u32;
    let mut v115: u32 = v114 << 1 as u64;
    let mut v116: u32 = v115 & 2468546266u32;
    let mut v117: u32 = v104.wrapping_add(353425389u32);
    let mut v118: u32 = v117.wrapping_sub(v110);
    let mut v119: u32 = v114.wrapping_add(1339665261u32);
    let mut v120: u32 = v119.wrapping_sub(v116);
    let mut v121: u32 = (v105 as u64 >> 16 as u64)
        as u32;
    let mut v122: u32 = v121 & 255u32;
    let mut v123: u32 = v120 ^ 373959437u32;
    let mut v124: u32 = v122 ^ 2u32;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 308u32;
    let mut v127: u32 = v123.wrapping_mul(5621u32);
    let mut v128: u32 = v124.wrapping_add(2655936666u32);
    let mut v129: u32 = v128.wrapping_sub(v126);
    let mut v130: u32 = v129 ^ 1443523550u32;
    let mut v131: u32 = v123.wrapping_mul(11242u32);
    let mut v132: u32 = v130 << 1 as u64;
    let mut v133: u32 = v132 & 8918862u32;
    let mut v134: u32 = v127 ^ 2134869549u32;
    let mut v135: u32 = v130.wrapping_add(3001535399u32);
    let mut v136: u32 = v135.wrapping_sub(v133);
    let mut v137: u32 = v118 ^ 345831407u32;
    let mut v138: u32 = v137.wrapping_mul(5621u32);
    let mut v139: u32 = v131 & 2122255450u32;
    let mut v140: u32 = v138 ^ 2916064747u32;
    let mut v141: u32 = v137.wrapping_mul(11242u32);
    let mut v142: u32 = v141 & 1537162198u32;
    let mut v143: u32 = v134.wrapping_add(2192126205u32);
    let mut v144: u32 = v143.wrapping_add(v139);
    let mut v145: u32 = v136 ^ 2057551886u32;
    let mut v146: u32 = v145.wrapping_mul(5621u32);
    let mut v147: u32 = v145.wrapping_mul(11242u32);
    let mut v148: u32 = v146 ^ 3990486780u32;
    let mut v149: u32 = v147 & 3686006264u32;
    let mut v150: u32 = v148.wrapping_add(336508974u32);
    let mut v151: u32 = v150.wrapping_add(v149);
    let mut v152: u64 = v151 as u64;
    let mut v153: u64 = v152
        .wrapping_mul(2859588109 as u64);
    let mut v154: u64 = v153 >> 44 as u64;
    let mut v155: u32 = v154 as u32;
    let mut v156: u32 = v155.wrapping_mul(4294961144u32);
    let mut v157: u32 = v140.wrapping_add(1410931007u32);
    let mut v158: u32 = v157.wrapping_add(v142);
    let mut v159: u32 = v156.wrapping_add(v151);
    let mut v160: u64 = v159 as u64;
    let mut v161: u32 = (v105 as u64 >> 24 as u64)
        as u32;
    let mut v162: u32 = v161 ^ 77u32;
    let mut v163: u32 = v162.wrapping_mul(5621u32);
    let mut v164: u32 = v163 ^ 1543241598u32;
    let mut v165: u32 = v162.wrapping_mul(11242u32);
    let mut v166: u64 = v158 as u64;
    let mut v167: u64 = v166
        .wrapping_mul(2859588109 as u64);
    let mut v168: u32 = v165 & 3669756u32;
    let mut v169: u32 = v168.wrapping_add(2783754156u32);
    let mut v170: u32 = v169.wrapping_add(v164);
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = v171
        .wrapping_mul(2859588109 as u64);
    let mut v173: u64 = v167 >> 44 as u64;
    let mut v174: u64 = v172 >> 44 as u64;
    let mut v175: u32 = v174 as u32;
    let mut v176: u32 = v175.wrapping_mul(4294961144u32);
    let mut v177: u32 = v176.wrapping_add(v170);
    let mut v178: u64 = v177 as u64;
    let mut v179: u32 = v173 as u32;
    let mut v180: u32 = v179.wrapping_mul(4294961144u32);
    let mut v181: u64 = v33.wrapping_add(v178);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u64 = v33.wrapping_add(v160);
    let mut v186: u64 = prefix_read_sized::<1>(ctx, v185);
    let mut v187: u32 = v186 as u32;
    let mut v188: u32 = v187 & 255u32;
    let mut v189: u32 = v184 ^ 50u32;
    let mut v190: u32 = v180.wrapping_add(v158);
    let mut v191: u64 = v190 as u64;
    let mut v192: u32 = v189 << 1 as u64;
    let mut v193: u32 = v192 & 432u32;
    let mut v194: u32 = v189.wrapping_sub(v193);
    let mut v195: u32 = v194 << 16 as u64;
    let mut v196: u32 = v188 ^ 50u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 380u32;
    let mut v199: u64 = v33.wrapping_add(v191);
    let mut v200: u64 = prefix_read_sized::<1>(ctx, v199);
    let mut v201: u32 = v200 as u32;
    let mut v202: u32 = v201 & 255u32;
    let mut v203: u32 = v196.wrapping_sub(v198);
    let mut v204: u32 = v203 << 8 as u64;
    let mut v205: u32 = v195.wrapping_add(1742209024u32);
    let mut v206: u32 = v205 ^ 1742209024u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 991035392u32;
    let mut v209: u32 = v206.wrapping_add(1569320376u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u32 = v204.wrapping_add(1930673664u32);
    let mut v212: u32 = v211 ^ 1930673664u32;
    let mut v213: u32 = v212 << 1 as u64;
    let mut v214: u64 = v13
        .wrapping_add(3649 as u64);
    let mut v215: u64 = prefix_read_sized::<1>(ctx, v214);
    let mut v216: u32 = v213 & 569727488u32;
    let mut v217: u32 = v212.wrapping_add(284863869u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u64 = v6
        .wrapping_add(18446744073709551408 as u64);
    let mut v220: u64 = prefix_read_sized::<8>(ctx, v219);
    let mut v221: u32 = v202 ^ 50u32;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 88u32;
    let mut v224: u32 = v221.wrapping_add(805032236u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    let mut v227: u64 = prefix_read_sized::<8>(ctx, v226);
    let mut v228: u64 = v227
        .wrapping_add(4385 as u64);
    let mut v229: u64 = prefix_read_sized::<1>(ctx, v228);
    let mut v230: u32 = v210 ^ 1569320376u32;
    let mut v231: u32 = v218 ^ 284863869u32;
    let mut v232: u32 = v231 | v230;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 517733232u32;
    let mut v235: u32 = v232.wrapping_add(1332608440u32);
    let mut v236: u32 = v235.wrapping_sub(v234);
    let mut v237: u64 = v144 as u64;
    let mut v238: u64 = v237
        .wrapping_mul(2859588109 as u64);
    let mut v239: u64 = v238 >> 44 as u64;
    let mut v240: u32 = v239 as u32;
    let mut v241: u32 = v240.wrapping_mul(4294961144u32);
    let mut v242: u32 = v241.wrapping_add(v144);
    let mut v243: u64 = v242 as u64;
    let mut v244: u32 = v236 ^ 1332608440u32;
    let mut v245: u32 = v225 ^ 805032236u32;
    let mut v246: u32 = v244 | v245;
    let mut v247: u64 = v33.wrapping_add(v243);
    let mut v248: u64 = prefix_read_sized::<1>(ctx, v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249 & 255u32;
    let mut v251: u32 = v246 << 1 as u64;
    let mut v252: u32 = v251 & 15440286u32;
    let mut v253: u32 = v246.wrapping_sub(v252);
    let mut v254: u32 = v22.wrapping_mul(6419u32);
    let mut v255: u32 = v253 << 8 as u64;
    let mut v256: u32 = v255.wrapping_add(4123840256u32);
    let mut v257: u32 = v256 ^ 4123840256u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 3762608640u32;
    let mut v260: u32 = v254.wrapping_add(2645005332u32);
    let mut v261: u64 = v260 as u64;
    let mut v262: u64 = v261
        .wrapping_mul(125400505 as u64);
    let mut v263: u64 = v262 >> 40 as u64;
    let mut v264: u32 = v263 as u32;
    let mut v265: u32 = v264.wrapping_mul(4294958528u32);
    let mut v266: u32 = v265.wrapping_add(v260);
    let mut v267: u64 = v266 as u64;
    let mut v268: u32 = v257.wrapping_add(1881304373u32);
    let mut v269: u32 = v268.wrapping_sub(v259);
    let mut v270: u32 = v250 ^ 50u32;
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 388u32;
    let mut v273: u64 = v227
        .wrapping_add(243 as u64);
    let mut v274: u64 = prefix_read_sized::<1>(ctx, v273);
    let mut v275: u32 = v270.wrapping_add(865797314u32);
    let mut v276: u32 = v275.wrapping_sub(v272);
    let mut v277: u64 = v13
        .wrapping_add(4825 as u64);
    let mut v278: u64 = prefix_read_sized::<1>(ctx, v277);
    let mut v279: u32 = v269 ^ 1881304373u32;
    let mut v280: u32 = v276 ^ 865797314u32;
    let mut v281: u32 = v279 | v280;
    let mut v282: u32 = v281 << 1 as u64;
    let mut v283: u32 = v282 & 2615131752u32;
    let mut v284: u32 = v281.wrapping_add(1307565876u32);
    let mut v285: u32 = v284.wrapping_sub(v283);
    let mut v286: u64 = v285 as u64;
    let mut v287: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v288: u64 = v287
        .wrapping_add(357 as u64);
    let mut v289: u64 = prefix_read_sized::<1>(ctx, v288);
    let mut v290: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291
        .wrapping_add(1146 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u64 = v293 & (255 as u64);
    let mut v295: u64 = v6
        .wrapping_add(18446744073709550880 as u64);
    prefix_write_sized::<8>(ctx, v295, v294);
    let mut v297: u64 = v6
        .wrapping_add(18446744073709551416 as u64);
    let mut v298: u64 = prefix_read_sized::<8>(ctx, v297);
    let mut v299: u64 = v298
        .wrapping_add(3065 as u64);
    let mut v300: u64 = prefix_read_sized::<1>(ctx, v299);
    let mut v301: u64 = v300 & (255 as u64);
    let mut v302: u64 = v6
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v302, v301);
    let mut v304: u64 = v291
        .wrapping_add(4271 as u64);
    let mut v305: u64 = prefix_read_sized::<1>(ctx, v304);
    let mut v306: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v306);
    let mut v308: u64 = v307
        .wrapping_add(1237 as u64);
    let mut v309: u64 = prefix_read_sized::<1>(ctx, v308);
    let mut v310: u64 = v309 & (255 as u64);
    let mut v311: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v311, v310);
    let mut v313: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v314: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v315: u64 = v314
        .wrapping_add(5151 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u64 = v316 & (255 as u64);
    let mut v318: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v318, v317);
    let mut v320: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v321: u64 = prefix_read_sized::<8>(ctx, v320);
    let mut v322: u64 = v321
        .wrapping_add(3027 as u64);
    let mut v323: u64 = prefix_read_sized::<1>(ctx, v322);
    let mut v324: u64 = v323 & (255 as u64);
    let mut v325: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v325, v324);
    let mut v327: u64 = v321
        .wrapping_add(1874 as u64);
    let mut v328: u64 = prefix_read_sized::<1>(ctx, v327);
    let mut v329: u64 = v328 & (255 as u64);
    let mut v330: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v330, v329);
    let mut v332: u64 = v6
        .wrapping_add(18446744073709551264 as u64);
    let mut v333: u64 = prefix_read_sized::<8>(ctx, v332);
    let mut v334: u64 = v333
        .wrapping_add(903 as u64);
    let mut v335: u64 = prefix_read_sized::<1>(ctx, v334);
    let mut v336: u64 = v335 & (255 as u64);
    let mut v337: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v337, v336);
    let mut v339: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v340: u64 = prefix_read_sized::<8>(ctx, v339);
    let mut v341: u64 = v340
        .wrapping_add(2936 as u64);
    let mut v342: u64 = prefix_read_sized::<1>(ctx, v341);
    let mut v343: u64 = v342 & (255 as u64);
    let mut v344: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v344, v343);
    let mut v346: u64 = v220
        .wrapping_add(888 as u64);
    let mut v347: u64 = prefix_read_sized::<1>(ctx, v346);
    let mut v348: u64 = v347 & (255 as u64);
    let mut v349: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v349, v348);
    let mut v351: u64 = v13
        .wrapping_add(1768 as u64);
    let mut v352: u64 = prefix_read_sized::<1>(ctx, v351);
    let mut v353: u64 = v352 & (255 as u64);
    let mut v354: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v354, v353);
    let mut v356: u64 = v307
        .wrapping_add(3869 as u64);
    let mut v357: u64 = prefix_read_sized::<1>(ctx, v356);
    let mut v358: u64 = v357 & (255 as u64);
    let mut v359: u64 = v6
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v359, v358);
    let mut v361: u64 = v307
        .wrapping_add(2807 as u64);
    let mut v362: u64 = prefix_read_sized::<1>(ctx, v361);
    let mut v363: u64 = v362 & (255 as u64);
    let mut v364: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v364, v363);
    let mut v366: u64 = v340
        .wrapping_add(4931 as u64);
    let mut v367: u64 = prefix_read_sized::<1>(ctx, v366);
    let mut v368: u64 = v367 & (255 as u64);
    let mut v369: u64 = v6
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v369, v368);
    let mut v371: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v372: u64 = v267 << 2 as u64;
    let mut v373: u64 = v371.wrapping_add(v372);
    prefix_write_sized::<4>(ctx, v373, v286);
    let mut v375: u64 = v6
        .wrapping_add(18446744073709551392 as u64);
    let mut v376: u64 = prefix_read_sized::<8>(ctx, v375);
    let mut v377: u64 = v11 & (4294967295 as u64);
    let mut v378: u8 = ((v377 == (1236763885 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v379: u64 = v11.wrapping_add(1 as u64);
    let mut v380: u64 = v379 & (4294967295 as u64);
    let mut v381: u64 = v305 & (255 as u64);
    let mut v382: u64 = v289 & (255 as u64);
    let mut v383: u64 = v278 & (255 as u64);
    let mut v384: u64 = v274 & (255 as u64);
    let mut v385: u64 = v229 & (255 as u64);
    let mut v386: u64 = v215 & (255 as u64);
    let mut v387: u64 = (if v378 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v388: u32 = v376 as u32;
    let mut v389: u64 = v376.wrapping_add(v387);
    let mut v390: u64 = v389 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v375, v390);
    let mut v392: u32 = v378 as u32;
    let mut v393: u32 = v388.wrapping_add(v392);
    let mut v394: u64 = v393 as u64;
    let mut v395: u64 = v393 as i32 as u64;
    let mut v396: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v397: u64 = v395 << 2 as u64;
    let mut v398: u64 = v396.wrapping_add(v397);
    let mut v399: u64 = prefix_read_sized::<4>(ctx, v398);
    let mut v400: u64 = v399 << 32 as u64;
    let mut v401: u64 = (v400 as i64 >> 32 as u64)
        as u64;
    let mut v402: u64 = p1
        .wrapping_add(2986256 as u64);
    let mut v403: u64 = v401.wrapping_add(v402);
    let mut v404: u8 = ((v403 < v401) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v405: u64 = (18446744073706565359 as u64)
        .wrapping_sub(p1);
    let mut v406: u64 = v405 ^ v401;
    let mut v407: u64 = v403 ^ v401;
    let mut v408: u64 = v407 & v406;
    let mut v409: u8 = ((v403 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v410: u8 = v403 as u8;
    let mut v411: u8 = (v410 as u64 >> 4 as u64)
        as u8;
    let mut v412: u8 = v411 ^ v410;
    let mut v413: u8 = (v412 as u64 >> 2 as u64)
        as u8;
    let mut v414: u8 = v413 ^ v412;
    let mut v415: u8 = (v414 as u64 >> 1 as u64)
        as u8;
    let mut v416: u8 = v415 ^ v414;
    *p0 = v403;
    *v0 = v382;
    *v1 = v402;
    *v2 = v307;
    *v3 = v383;
    *v4 = v394;
    *v5 = v6;
    *v7 = v8;
    *v9 = v267;
    *v10 = v380;
    *v12 = v13;
    *v14 = v220;
    *v16 = v381;
    *v17 = v384;
    *v18 = v385;
    *v19 = v386;
    let mut v433: u8 = v416 << 2 as u64;
    let mut v434: u8 = v433 & 4u8;
    let mut v435: u8 = v404;
    let mut v436: u8 = v434 | v435;
    let mut v437: u8 = v436 ^ 4u8;
    let mut v438: u64 = v437 as u64;
    let mut v439: u64 = (if v409 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v440: u64 = v403 >> 56 as u64;
    let mut v441: u64 = v440 & (128 as u64);
    let mut v442: u64 = v408 >> 52 as u64;
    let mut v443: u64 = v442 & (2048 as u64);
    let mut v444: u64 = v441 | v439;
    let mut v445: u64 = v444 | v443;
    let mut v446: u64 = v445 | v438;
    *v20 = v446;
    *v21 = 2245 as u64;
    let mut v449: u64 = v403.wrapping_sub(p1);
    return v449;
}
pub(crate) unsafe fn temari_spc_key_setup_2d9626(ctx: *mut super::prefix_context, 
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v8
        .wrapping_add(18446744073709546912 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709547016 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v33.wrapping_sub(v35);
    let mut v37: u64 = v36 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v37);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709546976 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709551088 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v40);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v44);
    let mut v46: u64 = v8
        .wrapping_add(18446744073709544488 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    let mut v49: u64 = prefix_read_sized::<4>(ctx, v48);
    let mut v50: u64 = v47.wrapping_sub(v49);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v51);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709541152 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v54.wrapping_sub(v56);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v58);
    let mut v60: u64 = v8
        .wrapping_add(18446744073709540976 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v61.wrapping_sub(v63);
    let mut v65: u64 = v64 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v60, v65);
    let mut v67: u64 = v8
        .wrapping_add(18446744073709550376 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v68.wrapping_sub(v70);
    let mut v72: u64 = v71 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v67, v72);
    let mut v74: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    let mut v75: u64 = prefix_read_sized::<8>(ctx, v74);
    let mut v76: u32 = v75 as u32;
    let mut v77: u32 = v76 ^ 50u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 65528u32;
    let mut v80: u32 = v77.wrapping_sub(v79);
    let mut v81: u64 = v8
        .wrapping_add(18446744073709551176 as u64);
    let mut v82: u64 = prefix_read_sized::<8>(ctx, v81);
    let mut v83: u32 = v82 as u32;
    let mut v84: u32 = v83 ^ 50u32;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 268u32;
    let mut v87: u32 = v84.wrapping_sub(v86);
    let mut v88: u32 = v80 << 16 as u64;
    let mut v89: u32 = v88.wrapping_add(3304849408u32);
    let mut v90: u32 = v89 ^ 3304849408u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 1142816768u32;
    let mut v93: u32 = v90.wrapping_add(571449865u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v87 << 8 as u64;
    let mut v96: u32 = v95.wrapping_add(4055401984u32);
    let mut v97: u32 = v96 ^ 4055401984u32;
    let mut v98: u32 = v97 << 1 as u64;
    let mut v99: u32 = v98 & 3083528704u32;
    let mut v100: u32 = v97.wrapping_add(1541764508u32);
    let mut v101: u32 = v100.wrapping_sub(v99);
    let mut v102: u32 = v94 ^ 571449865u32;
    let mut v103: u32 = v101 ^ 1541764508u32;
    let mut v104: u32 = v103 | v102;
    let mut v105: u32 = v104 << 1 as u64;
    let mut v106: u32 = v105 & 4271259710u32;
    let mut v107: u32 = v104.wrapping_add(2135629855u32);
    let mut v108: u32 = v107.wrapping_sub(v106);
    let mut v109: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v110: u64 = prefix_read_sized::<8>(ctx, v109);
    let mut v111: u32 = v110 as u32;
    let mut v112: u32 = v111 ^ 50u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 120u32;
    let mut v115: u32 = v112.wrapping_add(709372476u32);
    let mut v116: u32 = v115.wrapping_sub(v114);
    let mut v117: u32 = v108 ^ 2135629855u32;
    let mut v118: u32 = v116 ^ 709372476u32;
    let mut v119: u32 = v117 | v118;
    let mut v120: u32 = v119 << 1 as u64;
    let mut v121: u32 = v120 & 10956558u32;
    let mut v122: u32 = v119.wrapping_sub(v121);
    let mut v123: u32 = v122 << 8 as u64;
    let mut v124: u32 = v123.wrapping_add(1402439424u32);
    let mut v125: u32 = v124 ^ 1402439424u32;
    let mut v126: u32 = v125 << 1 as u64;
    let mut v127: u32 = v126 & 2517984256u32;
    let mut v128: u32 = v125.wrapping_add(1258992375u32);
    let mut v129: u32 = v128.wrapping_sub(v127);
    let mut v130: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v131: u64 = prefix_read_sized::<8>(ctx, v130);
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v132 ^ 50u32;
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134 & 142u32;
    let mut v136: u32 = v133.wrapping_add(1464286279u32);
    let mut v137: u32 = v136.wrapping_sub(v135);
    let mut v138: u32 = v129 ^ 1258992375u32;
    let mut v139: u32 = v137 ^ 1464286279u32;
    let mut v140: u32 = v138 | v139;
    let mut v141: u64 = v140 as u64;
    let mut v142: u32 = v22 as u32;
    let mut v143: u32 = v142 ^ 50u32;
    let mut v144: u32 = v143 << 1 as u64;
    let mut v145: u32 = v144 & 65520u32;
    let mut v146: u32 = v143.wrapping_sub(v145);
    let mut v147: u64 = v20 ^ (50 as u64);
    let mut v148: u64 = v20 << 1 as u64;
    let mut v149: u64 = v148 & (282 as u64);
    let mut v150: u64 = v147.wrapping_sub(v149);
    let mut v151: u32 = v146 << 16 as u64;
    let mut v152: u32 = v151.wrapping_add(3271032832u32);
    let mut v153: u32 = v152 ^ 3271032832u32;
    let mut v154: u32 = v153 << 1 as u64;
    let mut v155: u32 = v154 & 3559915520u32;
    let mut v156: u32 = v153.wrapping_add(1780008485u32);
    let mut v157: u32 = v156.wrapping_sub(v155);
    let mut v158: u32 = v150 as u32;
    let mut v159: u32 = v158 << 8 as u64;
    let mut v160: u32 = v159.wrapping_add(650415360u32);
    let mut v161: u32 = v160 ^ 650415360u32;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v162 & 19163136u32;
    let mut v164: u32 = v161.wrapping_add(9581616u32);
    let mut v165: u32 = v164.wrapping_sub(v163);
    let mut v166: u32 = v157 ^ 1780008485u32;
    let mut v167: u32 = v165 ^ 9581616u32;
    let mut v168: u32 = v166 | v167;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 3725606246u32;
    let mut v171: u32 = v168.wrapping_add(1862803123u32);
    let mut v172: u32 = v171.wrapping_sub(v170);
    let mut v173: u32 = v5 as u32;
    let mut v174: u32 = v173 ^ 50u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 65472u32;
    let mut v177: u32 = v174.wrapping_sub(v176);
    let mut v178: u32 = v18 as u32;
    let mut v179: u32 = v178 ^ 50u32;
    let mut v180: u32 = v178 << 1 as u64;
    let mut v181: u32 = v180 & 152u32;
    let mut v182: u32 = v179.wrapping_add(2103567948u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u32 = v172 ^ 1862803123u32;
    let mut v185: u32 = v183 ^ 2103567948u32;
    let mut v186: u32 = v184 | v185;
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187 & 16544362u32;
    let mut v189: u32 = v186.wrapping_sub(v188);
    let mut v190: u32 = v189 << 8 as u64;
    let mut v191: u32 = v190.wrapping_add(2117678336u32);
    let mut v192: u32 = v191 ^ 2117678336u32;
    let mut v193: u32 = v192 << 1 as u64;
    let mut v194: u32 = v193 & 1105096704u32;
    let mut v195: u32 = v192.wrapping_add(552548353u32);
    let mut v196: u32 = v195.wrapping_sub(v194);
    let mut v197: u32 = v16 as u32;
    let mut v198: u32 = v197 ^ 50u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 16777150u32;
    let mut v201: u32 = v198.wrapping_sub(v200);
    let mut v202: u32 = v177 << 16 as u64;
    let mut v203: u32 = v202.wrapping_add(1272971264u32);
    let mut v204: u32 = v203 ^ 1272971264u32;
    let mut v205: u32 = v204 << 1 as u64;
    let mut v206: u32 = v205 & 3807248384u32;
    let mut v207: u32 = v204.wrapping_add(1903670844u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u32 = v201 << 8 as u64;
    let mut v210: u32 = v209.wrapping_add(3164921600u32);
    let mut v211: u32 = v210 ^ 3164921600u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 1532876288u32;
    let mut v214: u32 = v211.wrapping_add(766438292u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v208 ^ 1903670844u32;
    let mut v217: u32 = v215 ^ 766438292u32;
    let mut v218: u32 = v217 | v216;
    let mut v219: u32 = v218 << 1 as u64;
    let mut v220: u32 = v219 & 2645221294u32;
    let mut v221: u32 = v218.wrapping_add(1322610647u32);
    let mut v222: u32 = v221.wrapping_sub(v220);
    let mut v223: u32 = v1 as u32;
    let mut v224: u32 = v223 ^ 50u32;
    let mut v225: u32 = v224 << 1 as u64;
    let mut v226: u32 = v225 & 176u32;
    let mut v227: u32 = v224.wrapping_add(1184060504u32);
    let mut v228: u32 = v227.wrapping_sub(v226);
    let mut v229: u32 = v196 ^ 552548353u32;
    let mut v230: u32 = v228 ^ 1184060504u32;
    let mut v231: u32 = v229 | v230;
    let mut v232: u64 = v231 as u64;
    let mut v233: u64 = v8
        .wrapping_add(18446744073709550920 as u64);
    let mut v234: u64 = prefix_read_sized::<8>(ctx, v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 ^ 50u32;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 290u32;
    let mut v239: u32 = v236.wrapping_add(546214545u32);
    let mut v240: u32 = v239.wrapping_sub(v238);
    let mut v241: u32 = v222 ^ 1322610647u32;
    let mut v242: u32 = v240 ^ 546214545u32;
    let mut v243: u32 = v242 | v241;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 5320092u32;
    let mut v246: u32 = v243.wrapping_sub(v245);
    let mut v247: u64 = v8
        .wrapping_add(18446744073709550880 as u64);
    let mut v248: u64 = prefix_read_sized::<8>(ctx, v247);
    let mut v249: u64 = v248 & (4294967295 as u64);
    let mut v250: u64 = v249 ^ (50 as u64);
    let mut v251: u64 = v250 << 1 as u64;
    let mut v252: u64 = v251 & (4294967222 as u64);
    let mut v253: u64 = v250.wrapping_sub(v252);
    let mut v254: u32 = v253 as u32;
    let mut v255: u32 = v254.wrapping_add(935178203u32);
    let mut v256: u32 = v246 << 8 as u64;
    let mut v257: u32 = v256.wrapping_add(2828455424u32);
    let mut v258: u32 = v257 ^ 2828455424u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 1288339968u32;
    let mut v261: u32 = v258.wrapping_add(644170080u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v262 ^ 644170080u32;
    let mut v264: u32 = v255 ^ 935178203u32;
    let mut v265: u32 = v263 | v264;
    let mut v266: u64 = v265 as u64;
    let mut v267: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v268: u64 = prefix_read_sized::<8>(ctx, v267);
    let mut v269: u32 = v268 as u32;
    let mut v270: u32 = v269 ^ 50u32;
    let mut v271: u32 = v270 << 1 as u64;
    let mut v272: u32 = v271 & 65484u32;
    let mut v273: u32 = v270.wrapping_sub(v272);
    let mut v274: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v275: u64 = prefix_read_sized::<8>(ctx, v274);
    let mut v276: u32 = v275 as u32;
    let mut v277: u32 = v276 ^ 50u32;
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 338u32;
    let mut v280: u32 = v277.wrapping_sub(v279);
    let mut v281: u32 = v273 << 16 as u64;
    let mut v282: u32 = v281.wrapping_add(2967863296u32);
    let mut v283: u32 = v282 ^ 2967863296u32;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 1573519360u32;
    let mut v286: u32 = v283.wrapping_add(786816574u32);
    let mut v287: u32 = v286.wrapping_sub(v285);
    let mut v288: u32 = v280 << 8 as u64;
    let mut v289: u32 = v288.wrapping_add(1297066240u32);
    let mut v290: u32 = v289 ^ 1297066240u32;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 3427638272u32;
    let mut v293: u32 = v290.wrapping_add(1713819211u32);
    let mut v294: u32 = v293.wrapping_sub(v292);
    let mut v295: u32 = v287 ^ 786816574u32;
    let mut v296: u32 = v294 ^ 1713819211u32;
    let mut v297: u32 = v296 | v295;
    let mut v298: u32 = v297 << 1 as u64;
    let mut v299: u32 = v298 & 2388794340u32;
    let mut v300: u32 = v297.wrapping_add(1194397170u32);
    let mut v301: u32 = v300.wrapping_sub(v299);
    let mut v302: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v303: u64 = prefix_read_sized::<8>(ctx, v302);
    let mut v304: u32 = v303 as u32;
    let mut v305: u32 = v304 ^ 50u32;
    let mut v306: u32 = v304 << 1 as u64;
    let mut v307: u32 = v306 & 4294967176u32;
    let mut v308: u32 = v305.wrapping_add(233832644u32);
    let mut v309: u32 = v308.wrapping_sub(v307);
    let mut v310: u32 = v301 ^ 1194397170u32;
    let mut v311: u32 = v309 ^ 233832644u32;
    let mut v312: u32 = v310 | v311;
    let mut v313: u32 = v312 << 1 as u64;
    let mut v314: u32 = v313 & 6042628u32;
    let mut v315: u32 = v312.wrapping_sub(v314);
    let mut v316: u32 = v315 << 8 as u64;
    let mut v317: u32 = v316.wrapping_add(2920940032u32);
    let mut v318: u32 = v317 ^ 2920940032u32;
    let mut v319: u32 = v318 << 1 as u64;
    let mut v320: u32 = v319 & 2743979008u32;
    let mut v321: u32 = v318.wrapping_add(1371989561u32);
    let mut v322: u32 = v321.wrapping_sub(v320);
    let mut v323: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v324: u64 = prefix_read_sized::<8>(ctx, v323);
    let mut v325: u32 = v324 as u32;
    let mut v326: u32 = v325 ^ 50u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 134u32;
    let mut v329: u32 = v326.wrapping_add(939929411u32);
    let mut v330: u32 = v329.wrapping_sub(v328);
    let mut v331: u32 = v322 ^ 1371989561u32;
    let mut v332: u32 = v330 ^ 939929411u32;
    let mut v333: u32 = v331 | v332;
    let mut v334: u64 = v333 as u64;
    let mut v335: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v336: u64 = prefix_read_sized::<8>(ctx, v335);
    let mut v337: u32 = v336 as u32;
    let mut v338: u32 = v337 ^ 50u32;
    let mut v339: u32 = v338 << 1 as u64;
    let mut v340: u32 = v339 & 16777094u32;
    let mut v341: u32 = v338.wrapping_sub(v340);
    let mut v342: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v343: u64 = prefix_read_sized::<8>(ctx, v342);
    let mut v344: u32 = v343 as u32;
    let mut v345: u32 = v344 ^ 50u32;
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346 & 65492u32;
    let mut v348: u32 = v345.wrapping_sub(v347);
    let mut v349: u32 = v348 << 16 as u64;
    let mut v350: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v351: u64 = prefix_read_sized::<8>(ctx, v350);
    let mut v352: u32 = v351 as u32;
    let mut v353: u32 = v352 ^ 50u32;
    let mut v354: u32 = v353 << 1 as u64;
    let mut v355: u32 = v354 & 382u32;
    let mut v356: u32 = v353.wrapping_sub(v355);
    let mut v357: u32 = v349.wrapping_add(2263482368u32);
    let mut v358: u32 = v357 ^ 2263482368u32;
    let mut v359: u32 = v358 & 1735327744u32;
    let mut v360: u32 = v357 & 553910272u32;
    let mut v361: u32 = v359 ^ v360;
    let mut v362: u32 = v341 << 8 as u64;
    let mut v363: u32 = v358.wrapping_add(1181442419u32);
    let mut v364: u32 = v361 << 1 as u64;
    let mut v365: u32 = v363.wrapping_sub(v364);
    let mut v366: u32 = v362.wrapping_add(1157874432u32);
    let mut v367: u32 = v366 ^ 1157874432u32;
    let mut v368: u32 = v367 << 1 as u64;
    let mut v369: u32 = v368 & 2555057664u32;
    let mut v370: u32 = v367.wrapping_add(1277528972u32);
    let mut v371: u32 = v370.wrapping_sub(v369);
    let mut v372: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v373: u64 = prefix_read_sized::<8>(ctx, v372);
    let mut v374: u64 = v373
        .wrapping_add(1 as u64);
    let mut v375: u64 = v374 & (4294967295 as u64);
    let mut v376: u32 = v356 << 16 as u64;
    let mut v377: u32 = v365 ^ 1181442419u32;
    let mut v378: u32 = v371 ^ 1277528972u32;
    let mut v379: u32 = v377 | v378;
    let mut v380: u32 = v379 << 1 as u64;
    let mut v381: u32 = v380 & 1446891734u32;
    let mut v382: u32 = v379.wrapping_add(723445867u32);
    let mut v383: u32 = v382.wrapping_sub(v381);
    let mut v384: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v385: u64 = prefix_read_sized::<8>(ctx, v384);
    let mut v386: u32 = v385 as u32;
    let mut v387: u32 = v386 ^ 50u32;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 16777196u32;
    let mut v390: u32 = v387.wrapping_sub(v389);
    let mut v391: u32 = v390 << 8 as u64;
    let mut v392: u32 = v376.wrapping_add(1874788352u32);
    let mut v393: u32 = v392 ^ 1874788352u32;
    let mut v394: u32 = v393 << 1 as u64;
    let mut v395: u32 = v394 & 1307049984u32;
    let mut v396: u32 = v393.wrapping_add(653565142u32);
    let mut v397: u32 = v396.wrapping_sub(v395);
    let mut v398: u32 = v391.wrapping_add(443151872u32);
    let mut v399: u32 = v398 ^ 443151872u32;
    let mut v400: u32 = v399 << 1 as u64;
    let mut v401: u32 = v400 & 714572800u32;
    let mut v402: u32 = v399.wrapping_add(357286437u32);
    let mut v403: u32 = v402.wrapping_sub(v401);
    let mut v404: u32 = v140 << 1 as u64;
    let mut v405: u64 = v404 as u64;
    let mut v406: u32 = v397 ^ 653565142u32;
    let mut v407: u32 = v403 ^ 357286437u32;
    let mut v408: u32 = v407 | v406;
    let mut v409: u32 = v408 << 1 as u64;
    let mut v410: u32 = v409 & 3188751006u32;
    let mut v411: u32 = v408.wrapping_add(1594375503u32);
    let mut v412: u32 = v411.wrapping_sub(v410);
    let mut v413: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v414: u64 = prefix_read_sized::<8>(ctx, v413);
    let mut v415: u32 = v414 as u32;
    let mut v416: u32 = v415 ^ 50u32;
    let mut v417: u32 = v416 << 1 as u64;
    let mut v418: u32 = v417 & 182u32;
    let mut v419: u32 = v416.wrapping_add(1004980571u32);
    let mut v420: u32 = v419.wrapping_sub(v418);
    let mut v421: u32 = v383 ^ 723445867u32;
    let mut v422: u32 = v420 ^ 1004980571u32;
    let mut v423: u64 = v422 as u64;
    let mut v424: u32 = v421 | v422;
    let mut v425: u32 = v424 << 1 as u64;
    let mut v426: u32 = v425 & 13693986u32;
    let mut v427: u32 = v424.wrapping_sub(v426);
    let mut v428: u32 = v427 << 8 as u64;
    let mut v429: u32 = v428.wrapping_add(1752830208u32);
    let mut v430: u32 = v429 ^ 1752830208u32;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 2171546112u32;
    let mut v433: u32 = v430.wrapping_add(1085773120u32);
    let mut v434: u32 = v433.wrapping_sub(v432);
    let mut v435: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v436: u64 = prefix_read_sized::<8>(ctx, v435);
    let mut v437: u32 = v436 as u32;
    let mut v438: u32 = v437 ^ 50u32;
    let mut v439: u32 = v438 << 1 as u64;
    let mut v440: u32 = v439 & 34u32;
    let mut v441: u32 = v438.wrapping_add(747179793u32);
    let mut v442: u32 = v441.wrapping_sub(v440);
    let mut v443: u64 = v8
        .wrapping_add(18446744073709550160 as u64);
    prefix_write_sized::<8>(ctx, v443, v232);
    let mut v445: u32 = v231 << 1 as u64;
    let mut v446: u64 = v445 as u64;
    let mut v447: u64 = v8
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<4>(ctx, v447, v446);
    let mut v449: u32 = v434 ^ 1085773120u32;
    let mut v450: u32 = v442 ^ 747179793u32;
    let mut v451: u32 = v449 | v450;
    let mut v452: u64 = v451 as u64;
    let mut v453: u32 = v265 << 1 as u64;
    let mut v454: u64 = v453 as u64;
    let mut v455: u64 = v8
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<4>(ctx, v455, v454);
    let mut v457: u32 = v412 ^ 1594375503u32;
    let mut v458: u32 = v457 | v422;
    let mut v459: u32 = v458 << 1 as u64;
    let mut v460: u32 = v459 & 1245218u32;
    let mut v461: u32 = v458.wrapping_sub(v460);
    let mut v462: u32 = v461 << 8 as u64;
    let mut v463: u32 = v462.wrapping_add(2306871552u32);
    let mut v464: u32 = v463 ^ 2306871552u32;
    let mut v465: u32 = v464 << 1 as u64;
    let mut v466: u32 = v465 & 1874665472u32;
    let mut v467: u32 = v464.wrapping_add(937332842u32);
    let mut v468: u32 = v467.wrapping_sub(v466);
    let mut v469: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v470: u64 = prefix_read_sized::<8>(ctx, v469);
    let mut v471: u32 = v470 as u32;
    let mut v472: u32 = v471 ^ 50u32;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 104u32;
    let mut v475: u32 = v472.wrapping_add(1826136628u32);
    let mut v476: u32 = v475.wrapping_sub(v474);
    let mut v477: u32 = v333 << 1 as u64;
    let mut v478: u64 = v477 as u64;
    let mut v479: u64 = v8
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<4>(ctx, v479, v478);
    let mut v481: u32 = v468 ^ 937332842u32;
    let mut v482: u32 = v476 ^ 1826136628u32;
    let mut v483: u32 = v481 | v482;
    let mut v484: u64 = v483 as u64;
    let mut v485: u64 = v373 << 32 as u64;
    let mut v486: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v487: u64 = (v485 as i64 >> 30 as u64)
        as u64;
    let mut v488: u64 = v487.wrapping_add(v486);
    let mut v489: u64 = prefix_read_sized::<4>(ctx, v488);
    let mut v490: u64 = v489 << 32 as u64;
    let mut v491: u64 = (v490 as i64 >> 32 as u64)
        as u64;
    let mut v492: u64 = p1
        .wrapping_add(2987558 as u64);
    let mut v493: u64 = v491.wrapping_add(v492);
    let mut v494: u8 = ((v493 < v492) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v495: u64 = (18446744073706564057 as u64)
        .wrapping_sub(p1);
    let mut v496: u64 = v495 ^ v491;
    let mut v497: u64 = v493 ^ v492;
    let mut v498: u64 = v497 & v496;
    let mut v499: u8 = ((v493 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v500: u8 = v493 as u8;
    let mut v501: u8 = (v500 as u64 >> 4 as u64)
        as u8;
    let mut v502: u8 = v501 ^ v500;
    let mut v503: u8 = (v502 as u64 >> 2 as u64)
        as u8;
    let mut v504: u8 = v503 ^ v502;
    let mut v505: u8 = (v504 as u64 >> 1 as u64)
        as u8;
    let mut v506: u8 = v505 ^ v504;
    let mut v507: u32 = v451 << 1 as u64;
    let mut v508: u64 = v507 as u64;
    let mut v509: u64 = v8
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<4>(ctx, v509, v508);
    let mut v511: u32 = v483 << 1 as u64;
    let mut v512: u64 = v511 as u64;
    let mut v513: u64 = v8
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<4>(ctx, v513, v512);
    let mut v515: u64 = p1
        .wrapping_add(2989344 as u64);
    let mut v516: u64 = v493.wrapping_sub(p1);
    *p0 = 1713888077 as u64;
    *v0 = v452;
    *v2 = v375;
    *v3 = v484;
    *v4 = v493;
    *v6 = v423;
    *v7 = v8;
    *v9 = v10;
    *v11 = v515;
    *v12 = v486;
    *v13 = v141;
    *v14 = v334;
    *v15 = v484;
    *v17 = v405;
    *v19 = v452;
    *v21 = v266;
    let mut v533: u8 = v506 << 2 as u64;
    let mut v534: u8 = v533 & 4u8;
    let mut v535: u8 = v494;
    let mut v536: u8 = v534 | v535;
    let mut v537: u8 = v536 ^ 4u8;
    let mut v538: u64 = v537 as u64;
    let mut v539: u64 = (if v499 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v540: u64 = v493 >> 56 as u64;
    let mut v541: u64 = v540 & (128 as u64);
    let mut v542: u64 = v498 >> 52 as u64;
    let mut v543: u64 = v542 & (2048 as u64);
    let mut v544: u64 = v541 | v539;
    let mut v545: u64 = v544 | v543;
    let mut v546: u64 = v545 | v538;
    *v23 = v546;
    *v24 = 2245 as u64;
    return v516;
}
pub(crate) unsafe fn temari_spc_key_setup_2d9d20(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(2294862087u32);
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
    let mut v39: u32 = v24.wrapping_add(2298161453u32);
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
    let mut v51: u8 = ((v50 == (1713888332 as u64))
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
    let mut v60: u64 = (if v51 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v61: u64 = v51 as u64;
    let mut v62: u64 = v2.wrapping_add(v61);
    let mut v63: u64 = v60 << 1 as u64;
    let mut v64: u64 = v63.wrapping_add(v2);
    let mut v65: u64 = v64 & (4294967295 as u64);
    let mut v66: u64 = v62 << 32 as u64;
    let mut v67: u64 = (v66 as i64 >> 30 as u64)
        as u64;
    let mut v68: u64 = v67.wrapping_add(v10);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 32 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v8);
    let mut v73: u8 = ((v72 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v74: u64 = v8 ^ v71;
    let mut v75: u64 = v74
        ^ (18446744073709551615 as u64);
    let mut v76: u64 = v72 ^ v71;
    let mut v77: u64 = v76 & v75;
    let mut v78: u8 = ((v72 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v79: u8 = v72 as u8;
    let mut v80: u8 = (v79 as u64 >> 4 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 2 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u8 = (v83 as u64 >> 1 as u64) as u8;
    let mut v85: u8 = v84 ^ v83;
    *p0 = v53;
    *v59 = v34;
    *v1 = v65;
    *v58 = v72;
    *v57 = v60;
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
    let mut v102: u8 = v85 << 2 as u64;
    let mut v103: u8 = v102 & 4u8;
    let mut v104: u8 = v73;
    let mut v105: u8 = v103 | v104;
    let mut v106: u8 = v105 ^ 4u8;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = (if v78 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v109: u64 = v72 >> 56 as u64;
    let mut v110: u64 = v109 & (128 as u64);
    let mut v111: u64 = v77 >> 52 as u64;
    let mut v112: u64 = v111 & (2048 as u64);
    let mut v113: u64 = v110 | v108;
    let mut v114: u64 = v113 | v112;
    let mut v115: u64 = v114 | v107;
    *v55 = v115;
    *v54 = 2245 as u64;
    let mut v118: u64 = v72.wrapping_sub(p1);
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2d9d99(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v3
        .wrapping_add(4294967292 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v19
        .wrapping_add(2012106070 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v11
        .wrapping_add(18446744073709540816 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v11
        .wrapping_add(18446744073709550160 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        .wrapping_add(1117373624 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v43);
    let mut v45: u64 = v29
        .wrapping_add(1855697497 as u64);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v11
        .wrapping_add(18446744073709540992 as u64);
    prefix_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = v21
        .wrapping_add(1816768921 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v11
        .wrapping_add(18446744073709540920 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v27
        .wrapping_add(485835862 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u64 = v11
        .wrapping_add(18446744073709540952 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u64 = v23
        .wrapping_add(1782409577 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v11
        .wrapping_add(18446744073709550696 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v25 & (4024212140 as u64);
    let mut v62: u64 = v11
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<4>(ctx, v62, v61);
    let mut v64: u64 = v11
        .wrapping_add(18446744073709551056 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v65 & (2234747248 as u64);
    prefix_write_sized::<4>(ctx, v64, v66);
    let mut v68: u64 = v11
        .wrapping_add(18446744073709551016 as u64);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 & (3711394994 as u64);
    prefix_write_sized::<4>(ctx, v68, v70);
    let mut v72: u64 = v11
        .wrapping_add(18446744073709551080 as u64);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 & (3633537842 as u64);
    prefix_write_sized::<4>(ctx, v72, v74);
    let mut v76: u64 = v11
        .wrapping_add(18446744073709550960 as u64);
    let mut v77: u64 = prefix_read_sized::<4>(ctx, v76);
    let mut v78: u64 = v77 & (971671724 as u64);
    prefix_write_sized::<4>(ctx, v76, v78);
    let mut v80: u64 = v11
        .wrapping_add(18446744073709551024 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v81 & (3564819154 as u64);
    prefix_write_sized::<4>(ctx, v80, v82);
    let mut v84: u64 = v3 << 32 as u64;
    let mut v85: u64 = (v84 as i64 >> 30 as u64)
        as u64;
    let mut v86: u64 = v17.wrapping_add(v85);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 << 32 as u64;
    let mut v89: u64 = (v88 as i64 >> 32 as u64)
        as u64;
    let mut v90: u64 = p1
        .wrapping_add(2989465 as u64);
    let mut v91: u64 = v89.wrapping_add(v90);
    let mut v92: u8 = ((v91 < v90) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v93: u64 = (18446744073706562150 as u64)
        .wrapping_sub(p1);
    let mut v94: u64 = v93 ^ v89;
    let mut v95: u64 = v91 ^ v90;
    let mut v96: u64 = v95 & v94;
    let mut v97: u8 = ((v91 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v98: u8 = v91 as u8;
    let mut v99: u8 = (v98 as u64 >> 4 as u64) as u8;
    let mut v100: u8 = v99 ^ v98;
    let mut v101: u8 = (v100 as u64 >> 2 as u64)
        as u8;
    let mut v102: u8 = v101 ^ v100;
    let mut v103: u8 = (v102 as u64 >> 1 as u64)
        as u8;
    let mut v104: u8 = v103 ^ v102;
    let mut v105: u64 = v11
        .wrapping_add(18446744073709551504 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u64 = v91.wrapping_sub(p1);
    *p0 = v89;
    *v0 = v1;
    *v2 = v91;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v37;
    *v20 = v50;
    *v22 = 620719301 as u64;
    *v24 = v61;
    *v26 = v54;
    *v28 = v106;
    let mut v124: u8 = v104 << 2 as u64;
    let mut v125: u8 = v124 & 4u8;
    let mut v126: u8 = v92;
    let mut v127: u8 = v125 | v126;
    let mut v128: u8 = v127 ^ 4u8;
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = (if v97 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v131: u64 = v91 >> 56 as u64;
    let mut v132: u64 = v131 & (128 as u64);
    let mut v133: u64 = v96 >> 52 as u64;
    let mut v134: u64 = v133 & (2048 as u64);
    let mut v135: u64 = v132 | v130;
    let mut v136: u64 = v135 | v134;
    let mut v137: u64 = v136 | v129;
    *v30 = v137;
    *v31 = 2245 as u64;
    return v107;
}
pub(crate) unsafe fn temari_spc_key_setup_2d9e60(ctx: *mut super::prefix_context, 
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v5 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(2771414587u32);
    let mut v11: u64 = v10 as u64;
    let mut v12: u64 = v11
        .wrapping_mul(2859588109 as u64);
    let mut v13: u64 = v12 >> 44 as u64;
    let mut v14: u32 = v13 as u32;
    let mut v15: u32 = v14.wrapping_mul(4294961144u32);
    let mut v16: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u32 = v15.wrapping_add(v10);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v17.wrapping_add(v19);
    let mut v21: u64 = prefix_read_sized::<1>(ctx, v20);
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22 & 255u32;
    let mut v24: u32 = v23 ^ 3017759562u32;
    let mut v25: u32 = v22 << 1 as u64;
    let mut v26: u32 = v25 & 240u32;
    let mut v27: u32 = v26 ^ 96u32;
    let mut v28: u32 = v27.wrapping_add(v24);
    let mut v29: u64 = v7.wrapping_add(152 as u64);
    let mut v30: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v30 & (255 as u64);
    let mut v32: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u32 = v28.wrapping_mul(6419u32);
    let mut v35: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(3892 as u64);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u64 = v38 & (255 as u64);
    let mut v40: u64 = v1
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u32 = v34.wrapping_add(3651299846u32);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v43
        .wrapping_mul(125400505 as u64);
    let mut v45: u64 = v44 >> 40 as u64;
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46.wrapping_mul(4294958528u32);
    let mut v48: u32 = v47.wrapping_add(v42);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v49 << 2 as u64;
    let mut v55: u64 = v54.wrapping_add(v51);
    let mut v56: u64 = prefix_read_sized::<4>(ctx, v55);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(5538 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = v60 & (255 as u64);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v36
        .wrapping_add(2701 as u64);
    let mut v65: u64 = prefix_read_sized::<1>(ctx, v64);
    let mut v66: u64 = v65 & (255 as u64);
    let mut v67: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u32 = v56 as u32;
    let mut v70: u32 = (v69 as u64 >> 8 as u64)
        as u32;
    let mut v71: u32 = v70 & 255u32;
    let mut v72: u32 = v71 ^ 152u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 382u32;
    let mut v75: u32 = v72.wrapping_add(10335935u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u32 = v76 ^ 37537464u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v69 & 255u32;
    let mut v80: u32 = v78 & 83943536u32;
    let mut v81: u32 = v79 ^ 218u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 362u32;
    let mut v84: u32 = v81.wrapping_add(558907573u32);
    let mut v85: u32 = v84.wrapping_sub(v83);
    let mut v86: u32 = v85 ^ 1379000991u32;
    let mut v87: u32 = v77.wrapping_add(664302648u32);
    let mut v88: u32 = v87.wrapping_sub(v80);
    let mut v89: u32 = v86 << 1 as u64;
    let mut v90: u32 = v89 & 8480282u32;
    let mut v91: u64 = v56 >> 14 as u64;
    let mut v92: u64 = v91 & (261120 as u64);
    let mut v93: u64 = v92 ^ (1927803 as u64);
    let mut v94: u32 = (v69 as u64 >> 16 as u64)
        as u32;
    let mut v95: u32 = v94 & 255u32;
    let mut v96: u32 = v86.wrapping_add(5944077u32);
    let mut v97: u32 = v96.wrapping_sub(v90);
    let mut v98: u32 = v95 ^ 71u32;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 86u32;
    let mut v101: u32 = v98.wrapping_add(1221104427u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u32 = v102 ^ 6036235u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v88 ^ 624493688u32;
    let mut v106: u32 = v104 & 285744302u32;
    let mut v107: u32 = v103.wrapping_add(480718423u32);
    let mut v108: u32 = v107.wrapping_sub(v106);
    let mut v109: u32 = v105.wrapping_mul(5621u32);
    let mut v110: u64 = v56 >> 13 as u64;
    let mut v111: u64 = v110 & (47104 as u64);
    let mut v112: u64 = v111 ^ (10240 as u64);
    let mut v113: u32 = v105.wrapping_mul(11242u32);
    let mut v114: u64 = v93
        .wrapping_add(3975557 as u64);
    let mut v115: u64 = v114.wrapping_add(v112);
    let mut v116: u64 = v115 >> 10 as u64;
    let mut v117: u64 = v115 >> 9 as u64;
    let mut v118: u32 = v109 ^ 4160601831u32;
    let mut v119: u64 = v117 & (7592 as u64);
    let mut v120: u64 = v116.wrapping_sub(v119);
    let mut v121: u32 = v113 & 1878752718u32;
    let mut v122: u32 = v120 as u32;
    let mut v123: u32 = v122.wrapping_add(1073458900u32);
    let mut v124: u32 = v123 ^ 1073458900u32;
    let mut v125: u32 = v124.wrapping_mul(5621u32);
    let mut v126: u32 = v125 ^ 4294442979u32;
    let mut v127: u32 = v121.wrapping_add(166393923u32);
    let mut v128: u32 = v127.wrapping_add(v118);
    let mut v129: u32 = v124.wrapping_mul(11242u32);
    let mut v130: u32 = v129 & 2146435014u32;
    let mut v131: u32 = v130.wrapping_add(524317u32);
    let mut v132: u32 = v131.wrapping_add(v126);
    let mut v133: u64 = v128 as u64;
    let mut v134: u64 = v133
        .wrapping_mul(2859588109 as u64);
    let mut v135: u64 = v132 as u64;
    let mut v136: u64 = v135
        .wrapping_mul(2859588109 as u64);
    let mut v137: u64 = v136 >> 44 as u64;
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138.wrapping_mul(4294961144u32);
    let mut v140: u64 = v134 >> 44 as u64;
    let mut v141: u32 = v139.wrapping_add(v132);
    let mut v142: u64 = v141 as u64;
    let mut v143: u32 = v97 ^ 1933251017u32;
    let mut v144: u32 = v143.wrapping_mul(5621u32);
    let mut v145: u32 = v140 as u32;
    let mut v146: u32 = v145.wrapping_mul(4294961144u32);
    let mut v147: u32 = v144 ^ 2011381183u32;
    let mut v148: u32 = v143.wrapping_mul(11242u32);
    let mut v149: u32 = v148 & 1875278718u32;
    let mut v150: u64 = v17.wrapping_add(v142);
    let mut v151: u64 = prefix_read_sized::<1>(ctx, v150);
    let mut v152: u32 = v151 as u32;
    let mut v153: u32 = v152 & 255u32;
    let mut v154: u32 = v147.wrapping_add(2315614571u32);
    let mut v155: u32 = v154.wrapping_add(v149);
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = v156
        .wrapping_mul(2859588109 as u64);
    let mut v158: u64 = v157 >> 44 as u64;
    let mut v159: u32 = v146.wrapping_add(v128);
    let mut v160: u64 = v159 as u64;
    let mut v161: u32 = v158 as u32;
    let mut v162: u32 = v161.wrapping_mul(4294961144u32);
    let mut v163: u32 = v162.wrapping_add(v155);
    let mut v164: u64 = v163 as u64;
    let mut v165: u32 = v108 ^ 1412671199u32;
    let mut v166: u32 = v153 ^ 50u32;
    let mut v167: u32 = v165.wrapping_mul(5621u32);
    let mut v168: u32 = v167 ^ 1098366711u32;
    let mut v169: u32 = v165.wrapping_mul(11242u32);
    let mut v170: u32 = v166 << 1 as u64;
    let mut v171: u32 = v169 & 49249774u32;
    let mut v172: u32 = v171.wrapping_add(3228629043u32);
    let mut v173: u32 = v172.wrapping_add(v168);
    let mut v174: u64 = v173 as u64;
    let mut v175: u64 = v174
        .wrapping_mul(2859588109 as u64);
    let mut v176: u32 = v170 & 458u32;
    let mut v177: u64 = v175 >> 44 as u64;
    let mut v178: u32 = v177 as u32;
    let mut v179: u32 = v178.wrapping_mul(4294961144u32);
    let mut v180: u32 = v179.wrapping_add(v173);
    let mut v181: u64 = v180 as u64;
    let mut v182: u32 = v166.wrapping_sub(v176);
    let mut v183: u64 = v17.wrapping_add(v181);
    let mut v184: u64 = prefix_read_sized::<1>(ctx, v183);
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185 & 255u32;
    let mut v187: u32 = v186 ^ 50u32;
    let mut v188: u32 = v186 << 1 as u64;
    let mut v189: u32 = v182 << 16 as u64;
    let mut v190: u32 = v188 & 256u32;
    let mut v191: u32 = v187.wrapping_sub(v190);
    let mut v192: u32 = v191 << 8 as u64;
    let mut v193: u64 = v17.wrapping_add(v160);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 & 255u32;
    let mut v197: u32 = v189.wrapping_add(4075094016u32);
    let mut v198: u32 = v197 ^ 4075094016u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 429260800u32;
    let mut v201: u32 = v192.wrapping_add(4254957568u32);
    let mut v202: u32 = v201 ^ 4254957568u32;
    let mut v203: u32 = v198.wrapping_add(214661080u32);
    let mut v204: u32 = v203.wrapping_sub(v200);
    let mut v205: u32 = v202 << 1 as u64;
    let mut v206: u32 = v205 & 812897280u32;
    let mut v207: u64 = v36
        .wrapping_add(2170 as u64);
    let mut v208: u64 = prefix_read_sized::<1>(ctx, v207);
    let mut v209: u64 = v208 & (255 as u64);
    let mut v210: u64 = v1
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v210, v209);
    let mut v212: u32 = v202.wrapping_add(406448748u32);
    let mut v213: u32 = v212.wrapping_sub(v206);
    let mut v214: u32 = v204 ^ 214661080u32;
    let mut v215: u32 = v213 ^ 406448748u32;
    let mut v216: u32 = v8.wrapping_mul(6419u32);
    let mut v217: u32 = v215 | v214;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 835151736u32;
    let mut v220: u32 = v217.wrapping_add(417575868u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u32 = v196 ^ 50u32;
    let mut v223: u32 = v222 << 1 as u64;
    let mut v224: u32 = v216.wrapping_add(1368673567u32);
    let mut v225: u32 = v223 & 344u32;
    let mut v226: u32 = v222.wrapping_add(2086190508u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u64 = v224 as u64;
    let mut v229: u64 = v228
        .wrapping_mul(125400505 as u64);
    let mut v230: u64 = v229 >> 40 as u64;
    let mut v231: u32 = v221 ^ 417575868u32;
    let mut v232: u32 = v227 ^ 2086190508u32;
    let mut v233: u64 = v17.wrapping_add(v164);
    let mut v234: u64 = prefix_read_sized::<1>(ctx, v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 & 255u32;
    let mut v237: u32 = v231 | v232;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 3425620u32;
    let mut v240: u32 = v230 as u32;
    let mut v241: u32 = v240.wrapping_mul(4294958528u32);
    let mut v242: u32 = v237.wrapping_sub(v239);
    let mut v243: u32 = v242 << 8 as u64;
    let mut v244: u32 = v243.wrapping_add(2585963008u32);
    let mut v245: u32 = v241.wrapping_add(v224);
    let mut v246: u64 = v245 as u64;
    let mut v247: u32 = v244 ^ 2585963008u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 2771767808u32;
    let mut v250: u32 = v247.wrapping_add(1385884088u32);
    let mut v251: u32 = v250.wrapping_sub(v249);
    let mut v252: u32 = v236 ^ 50u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v255: u64 = prefix_read_sized::<8>(ctx, v254);
    let mut v256: u64 = v255
        .wrapping_add(8 as u64);
    let mut v257: u64 = prefix_read_sized::<1>(ctx, v256);
    let mut v258: u32 = v253 & 424u32;
    let mut v259: u32 = v252.wrapping_add(1224442068u32);
    let mut v260: u32 = v259.wrapping_sub(v258);
    let mut v261: u32 = v251 ^ 1385884088u32;
    let mut v262: u32 = v260 ^ 1224442068u32;
    let mut v263: u32 = v261 | v262;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v266: u64 = prefix_read_sized::<8>(ctx, v265);
    let mut v267: u64 = v266
        .wrapping_add(4787 as u64);
    let mut v268: u64 = prefix_read_sized::<1>(ctx, v267);
    let mut v269: u32 = v264 & 2615131752u32;
    let mut v270: u32 = v263.wrapping_add(1307565876u32);
    let mut v271: u32 = v270.wrapping_sub(v269);
    let mut v272: u64 = v271 as u64;
    let mut v273: u64 = v255
        .wrapping_add(6122 as u64);
    let mut v274: u64 = prefix_read_sized::<1>(ctx, v273);
    let mut v275: u64 = v255
        .wrapping_add(2572 as u64);
    let mut v276: u64 = prefix_read_sized::<1>(ctx, v275);
    let mut v277: u64 = v255
        .wrapping_add(1783 as u64);
    let mut v278: u64 = prefix_read_sized::<1>(ctx, v277);
    let mut v279: u64 = v278 & (255 as u64);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v280, v279);
    let mut v282: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v283: u64 = prefix_read_sized::<8>(ctx, v282);
    let mut v284: u64 = v283
        .wrapping_add(4112 as u64);
    let mut v285: u64 = prefix_read_sized::<1>(ctx, v284);
    let mut v286: u64 = v285 & (255 as u64);
    let mut v287: u64 = v1
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v287, v286);
    let mut v289: u64 = v7
        .wrapping_add(5174 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u64 = v290 & (255 as u64);
    let mut v292: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v292, v291);
    let mut v294: u64 = v283
        .wrapping_add(1199 as u64);
    let mut v295: u64 = prefix_read_sized::<1>(ctx, v294);
    let mut v296: u64 = v295 & (255 as u64);
    let mut v297: u64 = v1
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v297, v296);
    let mut v299: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v300: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v301: u64 = v300
        .wrapping_add(372 as u64);
    let mut v302: u64 = prefix_read_sized::<1>(ctx, v301);
    let mut v303: u64 = v302 & (255 as u64);
    let mut v304: u64 = v1
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v304, v303);
    let mut v306: u64 = v7
        .wrapping_add(5902 as u64);
    let mut v307: u64 = prefix_read_sized::<1>(ctx, v306);
    let mut v308: u64 = v307 & (255 as u64);
    let mut v309: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v309, v308);
    let mut v311: u64 = v1
        .wrapping_add(18446744073709551376 as u64);
    let mut v312: u64 = prefix_read_sized::<8>(ctx, v311);
    let mut v313: u64 = v312
        .wrapping_add(2056 as u64);
    let mut v314: u64 = prefix_read_sized::<1>(ctx, v313);
    let mut v315: u64 = v314 & (255 as u64);
    let mut v316: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v316, v315);
    let mut v318: u64 = v255
        .wrapping_add(3414 as u64);
    let mut v319: u64 = prefix_read_sized::<1>(ctx, v318);
    let mut v320: u64 = v319 & (255 as u64);
    let mut v321: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v321, v320);
    let mut v323: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v324: u64 = prefix_read_sized::<8>(ctx, v323);
    let mut v325: u64 = v324
        .wrapping_add(1070 as u64);
    let mut v326: u64 = prefix_read_sized::<1>(ctx, v325);
    let mut v327: u64 = v326 & (255 as u64);
    let mut v328: u64 = v1
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, v328, v327);
    let mut v330: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v331: u64 = prefix_read_sized::<8>(ctx, v330);
    let mut v332: u64 = v331
        .wrapping_add(4529 as u64);
    let mut v333: u64 = prefix_read_sized::<1>(ctx, v332);
    let mut v334: u64 = v333 & (255 as u64);
    let mut v335: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v335, v334);
    let mut v337: u64 = v266
        .wrapping_add(3467 as u64);
    let mut v338: u64 = prefix_read_sized::<1>(ctx, v337);
    let mut v339: u64 = v338 & (255 as u64);
    let mut v340: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v340, v339);
    let mut v342: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v343: u64 = prefix_read_sized::<8>(ctx, v342);
    let mut v344: u64 = v343
        .wrapping_add(1563 as u64);
    let mut v345: u64 = prefix_read_sized::<1>(ctx, v344);
    let mut v346: u64 = v345 & (255 as u64);
    let mut v347: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v347, v346);
    let mut v349: u64 = v36
        .wrapping_add(3869 as u64);
    let mut v350: u64 = prefix_read_sized::<1>(ctx, v349);
    let mut v351: u64 = v350 & (255 as u64);
    let mut v352: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v352, v351);
    let mut v354: u64 = v283
        .wrapping_add(706 as u64);
    let mut v355: u64 = prefix_read_sized::<1>(ctx, v354);
    let mut v356: u64 = v355 & (255 as u64);
    let mut v357: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v357, v356);
    let mut v359: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    let mut v360: u64 = prefix_read_sized::<8>(ctx, v359);
    let mut v361: u64 = v360
        .wrapping_add(2845 as u64);
    let mut v362: u64 = prefix_read_sized::<1>(ctx, v361);
    let mut v363: u64 = v362 & (255 as u64);
    let mut v364: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v364, v363);
    let mut v366: u64 = v1
        .wrapping_add(18446744073709551368 as u64);
    let mut v367: u64 = prefix_read_sized::<8>(ctx, v366);
    let mut v368: u64 = v367
        .wrapping_add(3429 as u64);
    let mut v369: u64 = prefix_read_sized::<1>(ctx, v368);
    let mut v370: u64 = v369 & (255 as u64);
    let mut v371: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v371, v370);
    let mut v373: u64 = v283
        .wrapping_add(5811 as u64);
    let mut v374: u64 = prefix_read_sized::<1>(ctx, v373);
    let mut v375: u64 = v374 & (255 as u64);
    let mut v376: u64 = v1
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v376, v375);
    let mut v378: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v379: u64 = v378
        .wrapping_add(4423 as u64);
    let mut v380: u64 = prefix_read_sized::<1>(ctx, v379);
    let mut v381: u64 = v17
        .wrapping_add(3247 as u64);
    let mut v382: u64 = prefix_read_sized::<1>(ctx, v381);
    let mut v383: u64 = v7
        .wrapping_add(4916 as u64);
    let mut v384: u64 = prefix_read_sized::<1>(ctx, v383);
    let mut v385: u64 = v384 & (255 as u64);
    let mut v386: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v386, v385);
    let mut v388: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v389: u64 = v246 << 2 as u64;
    let mut v390: u64 = v388.wrapping_add(v389);
    prefix_write_sized::<4>(ctx, v390, v272);
    let mut v392: u64 = v5 & (4294967295 as u64);
    let mut v393: u8 = ((v392 == (620719556 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v394: u64 = v5.wrapping_add(1 as u64);
    let mut v395: u64 = v394 & (4294967295 as u64);
    let mut v396: u64 = v382 & (255 as u64);
    let mut v397: u64 = v380 & (255 as u64);
    let mut v398: u64 = v276 & (255 as u64);
    let mut v399: u64 = v274 & (255 as u64);
    let mut v400: u64 = v268 & (255 as u64);
    let mut v401: u64 = v257 & (255 as u64);
    let mut v402: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v403: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v404: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v405: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v406: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v407: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v408: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v409: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v410: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v411: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v412: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v413: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v414: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v415: u32 = (if v393 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v416: u64 = v415 as u64;
    let mut v417: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    let mut v418: u64 = prefix_read_sized::<8>(ctx, v417);
    let mut v419: u64 = v393 as u64;
    let mut v420: u32 = v418 as u32;
    let mut v421: u64 = v418.wrapping_add(v419);
    let mut v422: u32 = v420.wrapping_sub(v415);
    let mut v423: u64 = v422 as u64;
    prefix_write_sized::<8>(ctx, v417, v423);
    let mut v425: u64 = v421 << 32 as u64;
    let mut v426: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v427: u64 = (v425 as i64 >> 30 as u64)
        as u64;
    let mut v428: u64 = v426.wrapping_add(v427);
    let mut v429: u64 = prefix_read_sized::<4>(ctx, v428);
    let mut v430: u64 = v429 << 32 as u64;
    let mut v431: u64 = (v430 as i64 >> 32 as u64)
        as u64;
    let mut v432: u64 = p1
        .wrapping_add(2989664 as u64);
    let mut v433: u64 = v431.wrapping_add(v432);
    let mut v434: u8 = ((v433 < v431) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v435: u64 = (18446744073706561951 as u64)
        .wrapping_sub(p1);
    let mut v436: u64 = v435 ^ v431;
    let mut v437: u64 = v433 ^ v431;
    let mut v438: u64 = v437 & v436;
    let mut v439: u8 = ((v433 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v440: u8 = v433 as u8;
    let mut v441: u8 = (v440 as u64 >> 4 as u64)
        as u8;
    let mut v442: u8 = v441 ^ v440;
    let mut v443: u8 = (v442 as u64 >> 2 as u64)
        as u8;
    let mut v444: u8 = v443 ^ v442;
    let mut v445: u8 = (v444 as u64 >> 1 as u64)
        as u8;
    let mut v446: u8 = v445 ^ v444;
    *p0 = v399;
    *v414 = v397;
    *v413 = v432;
    *v412 = v395;
    *v411 = v433;
    *v410 = v416;
    *v0 = v1;
    *v2 = v3;
    *v409 = v401;
    *v408 = v246;
    *v407 = v398;
    *v406 = v400;
    *v4 = v395;
    *v405 = v17;
    *v404 = v396;
    *v6 = v7;
    let mut v463: u8 = v446 << 2 as u64;
    let mut v464: u8 = v463 & 4u8;
    let mut v465: u8 = v434;
    let mut v466: u8 = v464 | v465;
    let mut v467: u8 = v466 ^ 4u8;
    let mut v468: u64 = v467 as u64;
    let mut v469: u64 = (if v439 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v470: u64 = v433 >> 56 as u64;
    let mut v471: u64 = v470 & (128 as u64);
    let mut v472: u64 = v438 >> 52 as u64;
    let mut v473: u64 = v472 & (2048 as u64);
    let mut v474: u64 = v471 | v469;
    let mut v475: u64 = v474 | v473;
    let mut v476: u64 = v475 | v468;
    *v403 = v476;
    *v402 = 2245 as u64;
    let mut v479: u64 = v433.wrapping_sub(p1);
    return v479;
}
pub(crate) unsafe fn temari_spc_key_setup_2da3ef(ctx: *mut super::prefix_context, 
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
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: u64 = v4
        .wrapping_add(18446744073709550880 as u64);
    prefix_write_sized::<8>(ctx, v17, v14);
    let mut v19: u64 = v4
        .wrapping_add(18446744073709540816 as u64);
    let mut v20: u64 = prefix_read_sized::<8>(ctx, v19);
    let mut v21: u64 = v4
        .wrapping_add(18446744073709551000 as u64);
    let mut v22: u64 = prefix_read_sized::<4>(ctx, v21);
    let mut v23: u64 = v20.wrapping_sub(v22);
    let mut v24: u64 = v23 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v19, v24);
    let mut v26: u64 = v4
        .wrapping_add(18446744073709550160 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v4
        .wrapping_add(18446744073709551056 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u64 = v4
        .wrapping_add(18446744073709540992 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v4
        .wrapping_add(18446744073709551016 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v34.wrapping_sub(v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v38);
    let mut v40: u64 = v4
        .wrapping_add(18446744073709540920 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v4
        .wrapping_add(18446744073709551080 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v41.wrapping_sub(v43);
    let mut v45: u64 = v44 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v45);
    let mut v47: u64 = v4
        .wrapping_add(18446744073709540952 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v4
        .wrapping_add(18446744073709550960 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v48.wrapping_sub(v50);
    let mut v52: u64 = v51 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v52);
    let mut v54: u64 = v4
        .wrapping_add(18446744073709550696 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v4
        .wrapping_add(18446744073709551024 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v55.wrapping_sub(v57);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v54, v59);
    let mut v61: u64 = v4
        .wrapping_add(18446744073709551104 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v4
        .wrapping_add(18446744073709550944 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v4
        .wrapping_add(18446744073709551040 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v12 & (4294967295 as u64);
    let mut v68: u64 = v67 ^ (50 as u64);
    let mut v69: u64 = v68 << 1 as u64;
    let mut v70: u64 = v69 & (340 as u64);
    let mut v71: u64 = v68.wrapping_sub(v70);
    let mut v72: u64 = v4
        .wrapping_add(18446744073709551088 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v10 ^ (50 as u64);
    let mut v75: u64 = v10 << 1 as u64;
    let mut v76: u64 = v75 & (26 as u64);
    let mut v77: u64 = v74.wrapping_sub(v76);
    let mut v78: u64 = v4
        .wrapping_add(18446744073709551232 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79 & (4294967295 as u64);
    let mut v81: u64 = v80 ^ (50 as u64);
    let mut v82: u64 = v81 << 1 as u64;
    let mut v83: u64 = v82 & (320 as u64);
    let mut v84: u64 = v81.wrapping_sub(v83);
    let mut v85: u32 = v84 as u32;
    let mut v86: u32 = v85.wrapping_add(1647602592u32);
    let mut v87: u64 = v0 ^ (50 as u64);
    let mut v88: u64 = v0 << 1 as u64;
    let mut v89: u64 = v88 & (272 as u64);
    let mut v90: u64 = v87.wrapping_sub(v89);
    let mut v91: u32 = v77 as u32;
    let mut v92: u32 = v91 << 16 as u64;
    let mut v93: u32 = v92.wrapping_add(1057816576u32);
    let mut v94: u32 = v93 ^ 1057816576u32;
    let mut v95: u32 = v94 << 1 as u64;
    let mut v96: u32 = v95 & 518914048u32;
    let mut v97: u32 = v94.wrapping_add(259515004u32);
    let mut v98: u32 = v97.wrapping_sub(v96);
    let mut v99: u32 = v90 as u32;
    let mut v100: u32 = v99 << 8 as u64;
    let mut v101: u32 = v100.wrapping_add(435587072u32);
    let mut v102: u32 = v101 ^ 435587072u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 4097264640u32;
    let mut v105: u32 = v102.wrapping_add(2048632467u32);
    let mut v106: u32 = v105.wrapping_sub(v104);
    let mut v107: u32 = v98 ^ 259515004u32;
    let mut v108: u32 = v106 ^ 2048632467u32;
    let mut v109: u32 = v107 | v108;
    let mut v110: u32 = v109 << 1 as u64;
    let mut v111: u32 = v110 & 2973520982u32;
    let mut v112: u32 = v109.wrapping_add(1486760491u32);
    let mut v113: u32 = v112.wrapping_sub(v111);
    let mut v114: u64 = v4
        .wrapping_add(18446744073709551208 as u64);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v114);
    let mut v116: u32 = v115 as u32;
    let mut v117: u32 = v116 ^ 50u32;
    let mut v118: u32 = v116 << 1 as u64;
    let mut v119: u32 = v118 & 4294967178u32;
    let mut v120: u32 = v117.wrapping_add(1233812933u32);
    let mut v121: u32 = v120.wrapping_sub(v119);
    let mut v122: u32 = v113 ^ 1486760491u32;
    let mut v123: u32 = v121 ^ 1233812933u32;
    let mut v124: u32 = v123 | v122;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 9456616u32;
    let mut v127: u32 = v124.wrapping_sub(v126);
    let mut v128: u32 = v127 << 8 as u64;
    let mut v129: u32 = v128.wrapping_add(3357930496u32);
    let mut v130: u32 = v129 ^ 3357930496u32;
    let mut v131: u32 = v130 << 1 as u64;
    let mut v132: u32 = v131 & 675176960u32;
    let mut v133: u32 = v130.wrapping_add(337588638u32);
    let mut v134: u32 = v133.wrapping_sub(v132);
    let mut v135: u64 = v4
        .wrapping_add(18446744073709551184 as u64);
    let mut v136: u64 = prefix_read_sized::<8>(ctx, v135);
    let mut v137: u32 = v136 as u32;
    let mut v138: u32 = v137 ^ 50u32;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 68u32;
    let mut v141: u32 = v138.wrapping_add(1726622242u32);
    let mut v142: u32 = v141.wrapping_sub(v140);
    let mut v143: u32 = v134 ^ 337588638u32;
    let mut v144: u32 = v142 ^ 1726622242u32;
    let mut v145: u32 = v143 | v144;
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = v4
        .wrapping_add(18446744073709546240 as u64);
    prefix_write_sized::<8>(ctx, v147, v146);
    let mut v149: u64 = v4
        .wrapping_add(18446744073709551064 as u64);
    let mut v150: u64 = prefix_read_sized::<8>(ctx, v149);
    let mut v151: u64 = v4
        .wrapping_add(18446744073709551048 as u64);
    let mut v152: u64 = prefix_read_sized::<8>(ctx, v151);
    let mut v153: u32 = v86 ^ 1647602592u32;
    let mut v154: u64 = v4
        .wrapping_add(18446744073709550920 as u64);
    let mut v155: u64 = prefix_read_sized::<8>(ctx, v154);
    let mut v156: u64 = v4
        .wrapping_add(18446744073709551176 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v4
        .wrapping_add(18446744073709551168 as u64);
    let mut v159: u64 = prefix_read_sized::<8>(ctx, v158);
    let mut v160: u64 = v4
        .wrapping_add(18446744073709550528 as u64);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v160);
    let mut v162: u64 = v4
        .wrapping_add(18446744073709550576 as u64);
    let mut v163: u64 = prefix_read_sized::<8>(ctx, v162);
    let mut v164: u64 = v4
        .wrapping_add(18446744073709551200 as u64);
    let mut v165: u64 = prefix_read_sized::<8>(ctx, v164);
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 ^ 50u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 16777196u32;
    let mut v170: u32 = v167.wrapping_sub(v169);
    let mut v171: u32 = v71 as u32;
    let mut v172: u32 = v171.wrapping_add(483989674u32);
    let mut v173: u32 = v172 << 16 as u64;
    let mut v174: u32 = v173 ^ 413794304u32;
    let mut v175: u32 = v174 << 1 as u64;
    let mut v176: u32 = v175 & 565837824u32;
    let mut v177: u32 = v174.wrapping_add(282952782u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v170 << 8 as u64;
    let mut v180: u32 = v179.wrapping_add(3249141248u32);
    let mut v181: u32 = v180 ^ 3249141248u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 792591360u32;
    let mut v184: u32 = v181.wrapping_add(396295891u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v178 ^ 282952782u32;
    let mut v187: u32 = v185 ^ 396295891u32;
    let mut v188: u32 = v187 | v186;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 2138579736u32;
    let mut v191: u32 = v188.wrapping_add(1069289868u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u64 = v4
        .wrapping_add(18446744073709551224 as u64);
    let mut v194: u64 = prefix_read_sized::<8>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 ^ 50u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 94u32;
    let mut v199: u32 = v196.wrapping_add(97550127u32);
    let mut v200: u32 = v199.wrapping_sub(v198);
    let mut v201: u32 = v192 ^ 1069289868u32;
    let mut v202: u32 = v200 ^ 97550127u32;
    let mut v203: u32 = v201 | v202;
    let mut v204: u32 = v203 << 1 as u64;
    let mut v205: u32 = v204 & 10472628u32;
    let mut v206: u32 = v203.wrapping_sub(v205);
    let mut v207: u32 = v206 << 8 as u64;
    let mut v208: u32 = v207.wrapping_add(1340496384u32);
    let mut v209: u32 = v208 ^ 1340496384u32;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v210 & 3585232896u32;
    let mut v212: u32 = v209.wrapping_add(1792616507u32);
    let mut v213: u32 = v212.wrapping_sub(v211);
    let mut v214: u64 = v4
        .wrapping_add(18446744073709551192 as u64);
    let mut v215: u64 = prefix_read_sized::<8>(ctx, v214);
    let mut v216: u64 = v4
        .wrapping_add(18446744073709551072 as u64);
    let mut v217: u64 = prefix_read_sized::<8>(ctx, v216);
    let mut v218: u64 = v4
        .wrapping_add(18446744073709551272 as u64);
    let mut v219: u64 = prefix_read_sized::<8>(ctx, v218);
    let mut v220: u32 = v213 ^ 1792616507u32;
    let mut v221: u32 = v220 | v153;
    let mut v222: u64 = v221 as u64;
    let mut v223: u64 = v4
        .wrapping_add(18446744073709550080 as u64);
    prefix_write_sized::<8>(ctx, v223, v222);
    let mut v225: u64 = v4
        .wrapping_add(18446744073709551248 as u64);
    let mut v226: u64 = prefix_read_sized::<8>(ctx, v225);
    let mut v227: u64 = v4
        .wrapping_add(18446744073709551352 as u64);
    let mut v228: u64 = prefix_read_sized::<8>(ctx, v227);
    let mut v229: u64 = v4
        .wrapping_add(18446744073709551256 as u64);
    let mut v230: u64 = prefix_read_sized::<8>(ctx, v229);
    let mut v231: u64 = v4
        .wrapping_add(18446744073709551216 as u64);
    let mut v232: u64 = prefix_read_sized::<8>(ctx, v231);
    let mut v233: u64 = v4
        .wrapping_add(18446744073709551416 as u64);
    let mut v234: u64 = prefix_read_sized::<8>(ctx, v233);
    let mut v235: u64 = v234
        .wrapping_add(4529 as u64);
    let mut v236: u64 = prefix_read_sized::<1>(ctx, v235);
    let mut v237: u64 = v4
        .wrapping_add(18446744073709551496 as u64);
    let mut v238: u64 = prefix_read_sized::<8>(ctx, v237);
    let mut v239: u64 = v238
        .wrapping_add(5265 as u64);
    let mut v240: u64 = prefix_read_sized::<1>(ctx, v239);
    let mut v241: u64 = v4
        .wrapping_add(18446744073709551552 as u64);
    let mut v242: u64 = prefix_read_sized::<8>(ctx, v241);
    let mut v243: u64 = v242
        .wrapping_add(5500 as u64);
    let mut v244: u64 = prefix_read_sized::<1>(ctx, v243);
    let mut v245: u64 = v242
        .wrapping_add(1692 as u64);
    let mut v246: u64 = prefix_read_sized::<1>(ctx, v245);
    let mut v247: u64 = v4
        .wrapping_add(18446744073709551400 as u64);
    let mut v248: u64 = prefix_read_sized::<8>(ctx, v247);
    let mut v249: u64 = v248
        .wrapping_add(4089 as u64);
    let mut v250: u64 = prefix_read_sized::<1>(ctx, v249);
    let mut v251: u64 = v4
        .wrapping_add(18446744073709551280 as u64);
    let mut v252: u64 = prefix_read_sized::<8>(ctx, v251);
    let mut v253: u64 = v252
        .wrapping_add(2830 as u64);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u64 = v254 & (255 as u64);
    let mut v256: u32 = v250 as u32;
    let mut v257: u32 = v256 << 1 as u64;
    let mut v258: u32 = v257 & 230u32;
    let mut v259: u32 = v258 ^ 100u32;
    let mut v260: u32 = v256 & 255u32;
    let mut v261: u32 = v260 ^ 2079308609u32;
    let mut v262: u32 = v259.wrapping_add(v261);
    let mut v263: u64 = v236 & (255 as u64);
    let mut v264: u64 = v263 ^ (50 as u64);
    let mut v265: u64 = v264 << 1 as u64;
    let mut v266: u64 = v265 & (466 as u64);
    let mut v267: u64 = v264.wrapping_sub(v266);
    let mut v268: u32 = v267 as u32;
    let mut v269: u32 = v268.wrapping_add(319634665u32);
    let mut v270: u32 = v269 ^ 319634665u32;
    let mut v271: u32 = v246 as u32;
    let mut v272: u32 = v271 & 255u32;
    let mut v273: u32 = v272 ^ 50u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 168u32;
    let mut v276: u32 = v273.wrapping_add(1663903828u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v277 ^ 1663903828u32;
    let mut v279: u32 = v244 as u32;
    let mut v280: u32 = v279 & 255u32;
    let mut v281: u32 = v280 ^ 50u32;
    let mut v282: u32 = v281 << 1 as u64;
    let mut v283: u32 = v282 & 172u32;
    let mut v284: u32 = v281.wrapping_sub(v283);
    let mut v285: u32 = v284 << 8 as u64;
    let mut v286: u32 = v285.wrapping_add(2184009216u32);
    let mut v287: u32 = v286 ^ 2184009216u32;
    let mut v288: u32 = v287 << 1 as u64;
    let mut v289: u32 = v288 & 460055040u32;
    let mut v290: u32 = v287.wrapping_add(230027697u32);
    let mut v291: u32 = v290.wrapping_sub(v289);
    let mut v292: u32 = v291 ^ 230027697u32;
    let mut v293: u32 = v240 as u32;
    let mut v294: u32 = v293 & 255u32;
    let mut v295: u32 = v294 ^ 50u32;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 = v296 & 450u32;
    let mut v298: u32 = v295.wrapping_sub(v297);
    let mut v299: u32 = v298 << 16 as u64;
    let mut v300: u32 = v299.wrapping_add(719388672u32);
    let mut v301: u32 = v300 ^ 719388672u32;
    let mut v302: u32 = v301 << 1 as u64;
    let mut v303: u32 = v302 & 1837236224u32;
    let mut v304: u32 = v301.wrapping_add(918639686u32);
    let mut v305: u32 = v304.wrapping_sub(v303);
    let mut v306: u32 = v305 ^ 918639686u32;
    let mut v307: u32 = v292 | v306;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 2098247742u32;
    let mut v310: u32 = v307.wrapping_add(1049123871u32);
    let mut v311: u32 = v310.wrapping_sub(v309);
    let mut v312: u32 = v311 ^ 1049123871u32;
    let mut v313: u32 = v312 | v278;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 7274548u32;
    let mut v316: u32 = v313.wrapping_sub(v315);
    let mut v317: u32 = v316 << 8 as u64;
    let mut v318: u32 = v317.wrapping_add(931142144u32);
    let mut v319: u32 = v318 ^ 931142144u32;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 3288794112u32;
    let mut v322: u32 = v319.wrapping_add(1644397110u32);
    let mut v323: u32 = v322.wrapping_sub(v321);
    let mut v324: u32 = v323 ^ 1644397110u32;
    let mut v325: u32 = v324 | v270;
    let mut v326: u64 = v325 as u64;
    let mut v327: u64 = v226 & (4294967295 as u64);
    let mut v328: u64 = v327 ^ (50 as u64);
    let mut v329: u64 = v328 << 1 as u64;
    let mut v330: u64 = v329 & (4294967242 as u64);
    let mut v331: u64 = v328.wrapping_sub(v330);
    let mut v332: u32 = v331 as u32;
    let mut v333: u32 = v332.wrapping_add(509778149u32);
    let mut v334: u32 = v333 ^ 509778149u32;
    let mut v335: u32 = v2 as u32;
    let mut v336: u32 = v335 ^ 50u32;
    let mut v337: u32 = v336 << 1 as u64;
    let mut v338: u32 = v337 & 240u32;
    let mut v339: u32 = v336.wrapping_add(1022911096u32);
    let mut v340: u32 = v339.wrapping_sub(v338);
    let mut v341: u32 = v340 ^ 1022911096u32;
    let mut v342: u32 = v232 as u32;
    let mut v343: u32 = v342 ^ 50u32;
    let mut v344: u32 = v343 << 1 as u64;
    let mut v345: u32 = v344 & 328u32;
    let mut v346: u32 = v343.wrapping_sub(v345);
    let mut v347: u32 = v346 << 8 as u64;
    let mut v348: u32 = v347.wrapping_add(1078699008u32);
    let mut v349: u32 = v348 ^ 1078699008u32;
    let mut v350: u32 = v349 << 1 as u64;
    let mut v351: u32 = v350 & 2780854272u32;
    let mut v352: u32 = v349.wrapping_add(1390427309u32);
    let mut v353: u32 = v352.wrapping_sub(v351);
    let mut v354: u32 = v353 ^ 1390427309u32;
    let mut v355: u32 = v228 as u32;
    let mut v356: u32 = v355 ^ 50u32;
    let mut v357: u32 = v356 << 1 as u64;
    let mut v358: u32 = v357 & 34u32;
    let mut v359: u32 = v356.wrapping_sub(v358);
    let mut v360: u32 = v359 << 16 as u64;
    let mut v361: u32 = v360.wrapping_add(17891328u32);
    let mut v362: u32 = v361 ^ 17891328u32;
    let mut v363: u32 = v361 & 134742016u32;
    let mut v364: u32 = v362 & 433717248u32;
    let mut v365: u32 = v364 ^ v363;
    let mut v366: u32 = v362.wrapping_add(298976024u32);
    let mut v367: u32 = v365 << 1 as u64;
    let mut v368: u32 = v366.wrapping_sub(v367);
    let mut v369: u32 = v368 ^ 298976024u32;
    let mut v370: u32 = v354 | v369;
    let mut v371: u32 = v370 << 1 as u64;
    let mut v372: u32 = v371 & 3725566418u32;
    let mut v373: u32 = v370.wrapping_add(1862783209u32);
    let mut v374: u32 = v373.wrapping_sub(v372);
    let mut v375: u32 = v374 ^ 1862783209u32;
    let mut v376: u32 = v375 | v341;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 13328300u32;
    let mut v379: u32 = v376.wrapping_sub(v378);
    let mut v380: u32 = v379 << 8 as u64;
    let mut v381: u32 = v380.wrapping_add(3853506048u32);
    let mut v382: u32 = v381 ^ 3853506048u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 136529920u32;
    let mut v385: u32 = v382.wrapping_add(68265091u32);
    let mut v386: u32 = v385.wrapping_sub(v384);
    let mut v387: u32 = v386 ^ 68265091u32;
    let mut v388: u32 = v387 | v334;
    let mut v389: u64 = v388 as u64;
    let mut v390: u64 = v230 ^ (50 as u64);
    let mut v391: u64 = v230 << 1 as u64;
    let mut v392: u64 = v391 & (152 as u64);
    let mut v393: u64 = v390.wrapping_sub(v392);
    let mut v394: u32 = v393 as u32;
    let mut v395: u32 = v394.wrapping_add(1207337804u32);
    let mut v396: u32 = v395 ^ 1207337804u32;
    let mut v397: u32 = v219 as u32;
    let mut v398: u32 = v397 ^ 50u32;
    let mut v399: u32 = v397 << 1 as u64;
    let mut v400: u32 = v399 & 272u32;
    let mut v401: u32 = v398.wrapping_add(1234917000u32);
    let mut v402: u32 = v401.wrapping_sub(v400);
    let mut v403: u32 = v402 ^ 1234917000u32;
    let mut v404: u32 = v217 as u32;
    let mut v405: u32 = v404 ^ 50u32;
    let mut v406: u32 = v405 << 1 as u64;
    let mut v407: u32 = v406 & 334u32;
    let mut v408: u32 = v405.wrapping_sub(v407);
    let mut v409: u32 = v408 << 8 as u64;
    let mut v410: u32 = v409.wrapping_add(4056852224u32);
    let mut v411: u32 = v410 ^ 4056852224u32;
    let mut v412: u32 = v411 << 1 as u64;
    let mut v413: u32 = v412 & 1282420736u32;
    let mut v414: u32 = v411.wrapping_add(641210428u32);
    let mut v415: u32 = v414.wrapping_sub(v413);
    let mut v416: u32 = v415 ^ 641210428u32;
    let mut v417: u64 = v215 ^ (50 as u64);
    let mut v418: u64 = v215 << 1 as u64;
    let mut v419: u64 = v418 & (258 as u64);
    let mut v420: u64 = v417.wrapping_sub(v419);
    let mut v421: u32 = v420 as u32;
    let mut v422: u32 = v421 << 16 as u64;
    let mut v423: u32 = v422.wrapping_add(75563008u32);
    let mut v424: u32 = v423 ^ 75563008u32;
    let mut v425: u32 = v424 << 1 as u64;
    let mut v426: u32 = v425 & 238944256u32;
    let mut v427: u32 = v424.wrapping_add(119514570u32);
    let mut v428: u32 = v427.wrapping_sub(v426);
    let mut v429: u32 = v428 ^ 119514570u32;
    let mut v430: u32 = v416 | v429;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 3356464972u32;
    let mut v433: u32 = v430.wrapping_add(1678232486u32);
    let mut v434: u32 = v433.wrapping_sub(v432);
    let mut v435: u32 = v434 ^ 1678232486u32;
    let mut v436: u32 = v435 | v403;
    let mut v437: u32 = v436 << 1 as u64;
    let mut v438: u32 = v437 & 6360910u32;
    let mut v439: u32 = v436.wrapping_sub(v438);
    let mut v440: u32 = v439 << 8 as u64;
    let mut v441: u32 = v440.wrapping_add(2961680128u32);
    let mut v442: u32 = v441 ^ 2961680128u32;
    let mut v443: u32 = v442 << 1 as u64;
    let mut v444: u32 = v443 & 1149158400u32;
    let mut v445: u32 = v442.wrapping_add(574579420u32);
    let mut v446: u32 = v445.wrapping_sub(v444);
    let mut v447: u32 = v446 ^ 574579420u32;
    let mut v448: u32 = v447 | v396;
    let mut v449: u64 = v448 as u64;
    let mut v450: u32 = v73 as u32;
    let mut v451: u32 = v450 ^ 50u32;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 188u32;
    let mut v454: u32 = v451.wrapping_add(541949790u32);
    let mut v455: u32 = v454.wrapping_sub(v453);
    let mut v456: u32 = v455 ^ 541949790u32;
    let mut v457: u32 = v172 << 8 as u64;
    let mut v458: u32 = v457 ^ 3642272256u32;
    let mut v459: u32 = v458 << 1 as u64;
    let mut v460: u32 = v459 & 2253124608u32;
    let mut v461: u32 = v458.wrapping_add(1126562448u32);
    let mut v462: u32 = v461.wrapping_sub(v460);
    let mut v463: u32 = v462 ^ 1126562448u32;
    let mut v464: u32 = v8 as u32;
    let mut v465: u32 = v464 ^ 50u32;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 164u32;
    let mut v468: u32 = v465.wrapping_sub(v467);
    let mut v469: u32 = v468 << 16 as u64;
    let mut v470: u32 = v469.wrapping_add(4233232384u32);
    let mut v471: u32 = v470 ^ 4233232384u32;
    let mut v472: u32 = v471 << 1 as u64;
    let mut v473: u32 = v472 & 3787849728u32;
    let mut v474: u32 = v471.wrapping_add(1893986370u32);
    let mut v475: u32 = v474.wrapping_sub(v473);
    let mut v476: u32 = v475 ^ 1893986370u32;
    let mut v477: u32 = v463 | v476;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 3475514244u32;
    let mut v480: u32 = v477.wrapping_add(1737757122u32);
    let mut v481: u32 = v480.wrapping_sub(v479);
    let mut v482: u32 = v481 ^ 1737757122u32;
    let mut v483: u32 = v456 | v482;
    let mut v484: u32 = v483 << 1 as u64;
    let mut v485: u32 = v484 & 3320840u32;
    let mut v486: u32 = v483.wrapping_sub(v485);
    let mut v487: u32 = v486 << 8 as u64;
    let mut v488: u32 = v487.wrapping_add(2572551168u32);
    let mut v489: u32 = v488 ^ 2572551168u32;
    let mut v490: u32 = v489 << 1 as u64;
    let mut v491: u32 = v490 & 4089491456u32;
    let mut v492: u32 = v489.wrapping_add(2044745942u32);
    let mut v493: u32 = v492.wrapping_sub(v491);
    let mut v494: u32 = v493 ^ 2044745942u32;
    let mut v495: u32 = v494 | v153;
    let mut v496: u64 = v495 as u64;
    let mut v497: u64 = v163 & (4294967295 as u64);
    let mut v498: u64 = v497 ^ (50 as u64);
    let mut v499: u64 = v498 << 1 as u64;
    let mut v500: u64 = v499 & (322 as u64);
    let mut v501: u64 = v498.wrapping_sub(v500);
    let mut v502: u32 = v501 as u32;
    let mut v503: u32 = v502.wrapping_add(270578081u32);
    let mut v504: u32 = v503 ^ 270578081u32;
    let mut v505: u32 = v161 as u32;
    let mut v506: u32 = v505 ^ 50u32;
    let mut v507: u32 = v506 << 1 as u64;
    let mut v508: u32 = v507 & 356u32;
    let mut v509: u32 = v506.wrapping_add(1764406450u32);
    let mut v510: u32 = v509.wrapping_sub(v508);
    let mut v511: u32 = v510 ^ 1764406450u32;
    let mut v512: u32 = v159 as u32;
    let mut v513: u32 = v512 ^ 50u32;
    let mut v514: u32 = v513 << 1 as u64;
    let mut v515: u32 = v514 & 16777168u32;
    let mut v516: u32 = v513.wrapping_sub(v515);
    let mut v517: u32 = v516 << 8 as u64;
    let mut v518: u32 = v517.wrapping_add(2006640640u32);
    let mut v519: u32 = v518 ^ 2006640640u32;
    let mut v520: u32 = v519 << 1 as u64;
    let mut v521: u32 = v520 & 2580597760u32;
    let mut v522: u32 = v519.wrapping_add(1290298967u32);
    let mut v523: u32 = v522.wrapping_sub(v521);
    let mut v524: u32 = v523 ^ 1290298967u32;
    let mut v525: u32 = v157 as u32;
    let mut v526: u32 = v525 ^ 50u32;
    let mut v527: u32 = v526 << 1 as u64;
    let mut v528: u32 = v527 & 354u32;
    let mut v529: u32 = v526.wrapping_sub(v528);
    let mut v530: u32 = v529 << 16 as u64;
    let mut v531: u32 = v530.wrapping_add(2226192384u32);
    let mut v532: u32 = v531 ^ 2226192384u32;
    let mut v533: u32 = v532 << 1 as u64;
    let mut v534: u32 = v533 & 4135190528u32;
    let mut v535: u32 = v532.wrapping_add(1497224002u32);
    let mut v536: u32 = v535.wrapping_sub(v534);
    let mut v537: u32 = v536 ^ 1497224002u32;
    let mut v538: u32 = v524 | v537;
    let mut v539: u32 = v538 << 1 as u64;
    let mut v540: u32 = v539 & 1176958094u32;
    let mut v541: u32 = v538.wrapping_add(588479047u32);
    let mut v542: u32 = v541.wrapping_sub(v540);
    let mut v543: u32 = v542 ^ 588479047u32;
    let mut v544: u32 = v543 | v511;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 5148232u32;
    let mut v547: u32 = v544.wrapping_sub(v546);
    let mut v548: u32 = v547 << 8 as u64;
    let mut v549: u32 = v548.wrapping_add(658973696u32);
    let mut v550: u32 = v549 ^ 658973696u32;
    let mut v551: u32 = v550 << 1 as u64;
    let mut v552: u32 = v551 & 1949598720u32;
    let mut v553: u32 = v550.wrapping_add(974799585u32);
    let mut v554: u32 = v553.wrapping_sub(v552);
    let mut v555: u32 = v554 ^ 974799585u32;
    let mut v556: u32 = v555 | v504;
    let mut v557: u64 = v556 as u64;
    let mut v558: u32 = v155 as u32;
    let mut v559: u32 = v558 ^ 50u32;
    let mut v560: u32 = v559 << 1 as u64;
    let mut v561: u32 = v560 & 186u32;
    let mut v562: u32 = v559.wrapping_add(15092573u32);
    let mut v563: u32 = v562.wrapping_sub(v561);
    let mut v564: u32 = v563 ^ 15092573u32;
    let mut v565: u32 = v152 as u32;
    let mut v566: u32 = v565 ^ 50u32;
    let mut v567: u32 = v566 << 1 as u64;
    let mut v568: u32 = v567 & 322u32;
    let mut v569: u32 = v566.wrapping_sub(v568);
    let mut v570: u32 = v569 << 8 as u64;
    let mut v571: u32 = v570.wrapping_add(3517882624u32);
    let mut v572: u32 = v571 ^ 3517882624u32;
    let mut v573: u32 = v572 << 1 as u64;
    let mut v574: u32 = v573 & 3104540672u32;
    let mut v575: u32 = v572.wrapping_add(1552270446u32);
    let mut v576: u32 = v575.wrapping_sub(v574);
    let mut v577: u32 = v576 ^ 1552270446u32;
    let mut v578: u32 = v150 as u32;
    let mut v579: u32 = v578 ^ 50u32;
    let mut v580: u32 = v579 << 1 as u64;
    let mut v581: u32 = v580 & 238u32;
    let mut v582: u32 = v579.wrapping_sub(v581);
    let mut v583: u32 = v582 << 16 as u64;
    let mut v584: u32 = v583.wrapping_add(242679808u32);
    let mut v585: u32 = v584 ^ 242679808u32;
    let mut v586: u32 = v585 << 1 as u64;
    let mut v587: u32 = v586 & 813301760u32;
    let mut v588: u32 = v585.wrapping_add(406656719u32);
    let mut v589: u32 = v588.wrapping_sub(v587);
    let mut v590: u32 = v589 ^ 406656719u32;
    let mut v591: u32 = v577 | v590;
    let mut v592: u32 = v591 << 1 as u64;
    let mut v593: u32 = v592 & 3615090610u32;
    let mut v594: u32 = v591.wrapping_add(1807545305u32);
    let mut v595: u32 = v594.wrapping_sub(v593);
    let mut v596: u32 = v595 ^ 1807545305u32;
    let mut v597: u32 = v596 | v153;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 16191528u32;
    let mut v600: u32 = v597.wrapping_sub(v599);
    let mut v601: u32 = v600 << 8 as u64;
    let mut v602: u32 = v601.wrapping_add(4219999232u32);
    let mut v603: u32 = v602 ^ 4219999232u32;
    let mut v604: u32 = v603 << 1 as u64;
    let mut v605: u32 = v604 & 1183002112u32;
    let mut v606: u32 = v603.wrapping_add(591501301u32);
    let mut v607: u32 = v606.wrapping_sub(v605);
    let mut v608: u32 = v607 ^ 591501301u32;
    let mut v609: u32 = v608 | v564;
    let mut v610: u64 = v609 as u64;
    let mut v611: u64 = v66 & (4294967295 as u64);
    let mut v612: u64 = v611 ^ (50 as u64);
    let mut v613: u64 = v612 << 1 as u64;
    let mut v614: u64 = v613 & (4294967286 as u64);
    let mut v615: u64 = v612.wrapping_sub(v614);
    let mut v616: u32 = v615 as u32;
    let mut v617: u32 = v616.wrapping_add(884006651u32);
    let mut v618: u32 = v617 ^ 884006651u32;
    let mut v619: u32 = v64 as u32;
    let mut v620: u32 = v619 ^ 50u32;
    let mut v621: u32 = v620 << 1 as u64;
    let mut v622: u32 = v621 & 302u32;
    let mut v623: u32 = v620.wrapping_add(1042312087u32);
    let mut v624: u32 = v623.wrapping_sub(v622);
    let mut v625: u32 = v624 ^ 1042312087u32;
    let mut v626: u32 = v62 as u32;
    let mut v627: u32 = v626 ^ 50u32;
    let mut v628: u32 = v627 << 1 as u64;
    let mut v629: u32 = v628 & 16777208u32;
    let mut v630: u32 = v627.wrapping_sub(v629);
    let mut v631: u32 = v630 << 8 as u64;
    let mut v632: u32 = v631.wrapping_add(3363306496u32);
    let mut v633: u32 = v632 ^ 3363306496u32;
    let mut v634: u32 = v633 << 1 as u64;
    let mut v635: u32 = v634 & 803387904u32;
    let mut v636: u32 = v633.wrapping_add(401694117u32);
    let mut v637: u32 = v636.wrapping_sub(v635);
    let mut v638: u32 = v637 ^ 401694117u32;
    let mut v639: u32 = v16 as u32;
    let mut v640: u32 = v639 ^ 50u32;
    let mut v641: u32 = v640 << 1 as u64;
    let mut v642: u32 = v641 & 65490u32;
    let mut v643: u32 = v640.wrapping_sub(v642);
    let mut v644: u32 = v643 << 16 as u64;
    let mut v645: u32 = v644.wrapping_add(2917728256u32);
    let mut v646: u32 = v645 ^ 2917728256u32;
    let mut v647: u32 = v646 << 1 as u64;
    let mut v648: u32 = v647 & 375128064u32;
    let mut v649: u32 = v646.wrapping_add(187621700u32);
    let mut v650: u32 = v649.wrapping_sub(v648);
    let mut v651: u32 = v650 ^ 187621700u32;
    let mut v652: u32 = v638 | v651;
    let mut v653: u32 = v652 << 1 as u64;
    let mut v654: u32 = v653 & 3073705216u32;
    let mut v655: u32 = v652.wrapping_add(1536852608u32);
    let mut v656: u32 = v655.wrapping_sub(v654);
    let mut v657: u32 = v656 ^ 1536852608u32;
    let mut v658: u32 = v657 | v625;
    let mut v659: u32 = v658 << 1 as u64;
    let mut v660: u32 = v659 & 11001522u32;
    let mut v661: u32 = v658.wrapping_sub(v660);
    let mut v662: u32 = v661 << 8 as u64;
    let mut v663: u32 = v662.wrapping_add(3555678464u32);
    let mut v664: u32 = v663 ^ 3555678464u32;
    let mut v665: u32 = v664 << 1 as u64;
    let mut v666: u32 = v665 & 1969396736u32;
    let mut v667: u32 = v664.wrapping_add(984698448u32);
    let mut v668: u32 = v667.wrapping_sub(v666);
    let mut v669: u32 = v668 ^ 984698448u32;
    let mut v670: u32 = v669 | v618;
    let mut v671: u64 = v670 as u64;
    let mut v672: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v673: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v674: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v675: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v676: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v677: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v678: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v679: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v680: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v681: u32 = v262 << 1 as u64;
    let mut v682: u32 = v681.wrapping_add(26u32);
    let mut v683: u32 = v682 & 128u32;
    let mut v684: u32 = v683 ^ 128u32;
    let mut v685: u32 = v262.wrapping_add(2215658573u32);
    let mut v686: u32 = v685.wrapping_add(v684);
    let mut v687: u32 = v686 << 1 as u64;
    let mut v688: u32 = v687 & 3857032826u32;
    let mut v689: u32 = v686.wrapping_sub(v688);
    let mut v690: u64 = v255 ^ (50 as u64);
    let mut v691: u64 = v254 << 1 as u64;
    let mut v692: u64 = v691 & (128 as u64);
    let mut v693: u64 = v690.wrapping_sub(v692);
    let mut v694: u64 = v4
        .wrapping_add(18446744073709551472 as u64);
    let mut v695: u64 = prefix_read_sized::<8>(ctx, v694);
    let mut v696: u64 = v695
        .wrapping_add(4127 as u64);
    let mut v697: u64 = prefix_read_sized::<1>(ctx, v696);
    let mut v698: u32 = v697 as u32;
    let mut v699: u32 = v698 & 255u32;
    let mut v700: u32 = v699 ^ 50u32;
    let mut v701: u32 = v700 << 1 as u64;
    let mut v702: u32 = v701 & 40u32;
    let mut v703: u32 = v700.wrapping_sub(v702);
    let mut v704: u32 = v693 as u32;
    let mut v705: u32 = v704 << 16 as u64;
    let mut v706: u32 = v705.wrapping_add(2319450112u32);
    let mut v707: u32 = v706 ^ 2319450112u32;
    let mut v708: u32 = v707 << 1 as u64;
    let mut v709: u32 = v708 & 821821440u32;
    let mut v710: u32 = v707.wrapping_add(1484678329u32);
    let mut v711: u32 = v710.wrapping_sub(v709);
    let mut v712: u32 = v703 << 8 as u64;
    let mut v713: u32 = v712.wrapping_add(3611104256u32);
    let mut v714: u32 = v713 ^ 3611104256u32;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 1505292800u32;
    let mut v717: u32 = v714.wrapping_add(752646610u32);
    let mut v718: u32 = v717.wrapping_sub(v716);
    let mut v719: u32 = v711 ^ 1484678329u32;
    let mut v720: u32 = v718 ^ 752646610u32;
    let mut v721: u32 = v720 | v719;
    let mut v722: u32 = v721 << 1 as u64;
    let mut v723: u32 = v722 & 1093510344u32;
    let mut v724: u32 = v721.wrapping_add(546755172u32);
    let mut v725: u32 = v724.wrapping_sub(v723);
    let mut v726: u64 = v4
        .wrapping_add(18446744073709551304 as u64);
    let mut v727: u64 = prefix_read_sized::<8>(ctx, v726);
    prefix_write_sized::<8>(ctx, v231, v727);
    let mut v729: u64 = v727
        .wrapping_add(410 as u64);
    let mut v730: u64 = prefix_read_sized::<1>(ctx, v729);
    let mut v731: u32 = v730 as u32;
    let mut v732: u32 = v731 & 255u32;
    let mut v733: u32 = v732 ^ 50u32;
    let mut v734: u32 = v733 << 1 as u64;
    let mut v735: u32 = v734 & 82u32;
    let mut v736: u32 = v733.wrapping_add(127286057u32);
    let mut v737: u32 = v736.wrapping_sub(v735);
    let mut v738: u32 = v725 ^ 546755172u32;
    let mut v739: u32 = v737 ^ 127286057u32;
    let mut v740: u32 = v738 | v739;
    let mut v741: u32 = v740 << 1 as u64;
    let mut v742: u32 = v741 & 10376698u32;
    let mut v743: u32 = v740.wrapping_sub(v742);
    let mut v744: u32 = v743 << 8 as u64;
    let mut v745: u32 = v744.wrapping_add(3475700992u32);
    let mut v746: u32 = v745 ^ 3475700992u32;
    let mut v747: u32 = v746 << 1 as u64;
    let mut v748: u32 = v747 & 2951631360u32;
    let mut v749: u32 = v746.wrapping_add(1475815879u32);
    let mut v750: u32 = v749.wrapping_sub(v748);
    let mut v751: u32 = v689.wrapping_add(1928516413u32);
    let mut v752: u32 = v751 ^ 1928516413u32;
    let mut v753: u32 = v750 ^ 1475815879u32;
    let mut v754: u32 = v753 & v752;
    let mut v755: u32 = v754 << 1 as u64;
    let mut v756: u32 = v755 & 305169176u32;
    let mut v757: u32 = v754.wrapping_sub(v756);
    let mut v758: u32 = v751 ^ 1928516477u32;
    let mut v759: u32 = v753.wrapping_add(v758);
    let mut v760: u32 = v759 ^ 1068867323u32;
    let mut v761: u32 = v759 << 1 as u64;
    let mut v762: u32 = v761 & 2137734646u32;
    let mut v763: u32 = v762.wrapping_add(v760);
    let mut v764: u32 = v757 << 1 as u64;
    let mut v765: u32 = v764.wrapping_add(2452652824u32);
    let mut v766: u32 = v765 ^ 1842314470u32;
    let mut v767: u32 = v766.wrapping_add(2u32);
    let mut v768: u32 = v767 ^ 2012953341u32;
    let mut v769: u32 = v763.wrapping_add(v768);
    let mut v770: u32 = v767 << 1 as u64;
    let mut v771: u32 = v770 & 4025906680u32;
    let mut v772: u32 = v769.wrapping_add(v771);
    let mut v773: u64 = v772 as u64;
    let mut v774: u64 = v242
        .wrapping_add(1654 as u64);
    let mut v775: u64 = prefix_read_sized::<1>(ctx, v774);
    let mut v776: u32 = v775 as u32;
    let mut v777: u32 = v776 & 255u32;
    let mut v778: u32 = v777 ^ 50u32;
    let mut v779: u32 = v777 << 1 as u64;
    let mut v780: u32 = v779 & 258u32;
    let mut v781: u32 = v778.wrapping_sub(v780);
    let mut v782: u64 = v4
        .wrapping_add(18446744073709551440 as u64);
    let mut v783: u64 = prefix_read_sized::<8>(ctx, v782);
    let mut v784: u64 = v783
        .wrapping_add(2170 as u64);
    let mut v785: u64 = prefix_read_sized::<1>(ctx, v784);
    let mut v786: u32 = v785 as u32;
    let mut v787: u32 = v786 & 255u32;
    let mut v788: u32 = v787 ^ 50u32;
    let mut v789: u32 = v788 << 1 as u64;
    let mut v790: u32 = v789 & 276u32;
    let mut v791: u32 = v788.wrapping_sub(v790);
    let mut v792: u32 = v781 << 16 as u64;
    let mut v793: u32 = v792.wrapping_add(3732996096u32);
    let mut v794: u32 = v793 ^ 3732996096u32;
    let mut v795: u32 = v794 << 1 as u64;
    let mut v796: u32 = v795 & 762970112u32;
    let mut v797: u32 = v794.wrapping_add(1455236431u32);
    let mut v798: u32 = v797.wrapping_sub(v796);
    let mut v799: u32 = v791 << 8 as u64;
    let mut v800: u32 = v799.wrapping_add(291539456u32);
    let mut v801: u32 = v800 ^ 291539456u32;
    let mut v802: u32 = v800 & 16640u32;
    let mut v803: u32 = v801 & 788527872u32;
    let mut v804: u32 = v803 ^ v802;
    let mut v805: u32 = v801.wrapping_add(142588617u32);
    let mut v806: u32 = v804 << 1 as u64;
    let mut v807: u32 = v805.wrapping_sub(v806);
    let mut v808: u32 = v798 ^ 1455236431u32;
    let mut v809: u32 = v807 ^ 142588617u32;
    let mut v810: u32 = v809 | v808;
    let mut v811: u32 = v810 << 1 as u64;
    let mut v812: u32 = v811 & 1186312910u32;
    let mut v813: u32 = v810.wrapping_add(593156455u32);
    let mut v814: u32 = v813.wrapping_sub(v812);
    let mut v815: u64 = v783
        .wrapping_add(683 as u64);
    let mut v816: u64 = prefix_read_sized::<1>(ctx, v815);
    let mut v817: u32 = v816 as u32;
    let mut v818: u32 = v817 & 255u32;
    let mut v819: u32 = v818 ^ 50u32;
    let mut v820: u32 = v819 << 1 as u64;
    let mut v821: u32 = v820 & 318u32;
    let mut v822: u32 = v819.wrapping_add(1159925407u32);
    let mut v823: u32 = v822.wrapping_sub(v821);
    let mut v824: u32 = v814 ^ 593156455u32;
    let mut v825: u32 = v823 ^ 1159925407u32;
    let mut v826: u32 = v824 | v825;
    let mut v827: u32 = v826 << 1 as u64;
    let mut v828: u32 = v827 & 1229332u32;
    let mut v829: u32 = v826.wrapping_sub(v828);
    let mut v830: u32 = v829 << 8 as u64;
    let mut v831: u32 = v830.wrapping_add(157354496u32);
    let mut v832: u32 = v831 ^ 157354496u32;
    let mut v833: u32 = v832 << 1 as u64;
    let mut v834: u32 = v833 & 253275136u32;
    let mut v835: u32 = v832.wrapping_add(126637735u32);
    let mut v836: u32 = v835.wrapping_sub(v834);
    let mut v837: u64 = v242
        .wrapping_add(3558 as u64);
    let mut v838: u64 = prefix_read_sized::<1>(ctx, v837);
    let mut v839: u32 = v838 as u32;
    let mut v840: u32 = v839 & 255u32;
    let mut v841: u32 = v840 ^ 50u32;
    let mut v842: u32 = v841 << 1 as u64;
    let mut v843: u32 = v842 & 300u32;
    let mut v844: u32 = v841.wrapping_add(1537651350u32);
    let mut v845: u32 = v844.wrapping_sub(v843);
    let mut v846: u32 = v836 ^ 126637735u32;
    let mut v847: u32 = v845 ^ 1537651350u32;
    let mut v848: u32 = v846 | v847;
    let mut v849: u64 = v848 as u64;
    let mut v850: u64 = v4
        .wrapping_add(18446744073709551392 as u64);
    let mut v851: u64 = prefix_read_sized::<8>(ctx, v850);
    let mut v852: u32 = v851 as u32;
    let mut v853: u64 = v851 << 32 as u64;
    let mut v854: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v855: u64 = (v853 as i64 >> 30 as u64)
        as u64;
    let mut v856: u64 = v855.wrapping_add(v854);
    let mut v857: u64 = prefix_read_sized::<4>(ctx, v856);
    let mut v858: u64 = v857 << 32 as u64;
    let mut v859: u64 = (v858 as i64 >> 32 as u64)
        as u64;
    let mut v860: u64 = p1
        .wrapping_add(2991087 as u64);
    let mut v861: u64 = v860.wrapping_add(v859);
    let mut v862: u32 = v852.wrapping_add(6u32);
    let mut v863: u8 = ((v852 > 4294967289 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v864: u32 = v852 ^ 4294967295u32;
    let mut v865: u32 = v862 & v864;
    let mut v866: u8 = ((v862 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v867: u8 = v862 as u8;
    let mut v868: u8 = (v867 as u64 >> 4 as u64)
        as u8;
    let mut v869: u8 = v868 ^ v867;
    let mut v870: u8 = (v869 as u64 >> 2 as u64)
        as u8;
    let mut v871: u8 = v870 ^ v869;
    let mut v872: u8 = (v871 as u64 >> 1 as u64)
        as u8;
    let mut v873: u8 = v872 ^ v871;
    let mut v874: u64 = v862 as u64;
    let mut v875: u32 = v670 << 1 as u64;
    let mut v876: u64 = v875 as u64;
    prefix_write_sized::<4>(ctx, v160, v876);
    let mut v878: u32 = v495 << 1 as u64;
    let mut v879: u64 = v878 as u64;
    prefix_write_sized::<4>(ctx, v162, v879);
    let mut v881: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v882: u64 = v881 << 1 as u64;
    let mut v883: u64 = v882 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v78, v883);
    let mut v885: u32 = v609 << 1 as u64;
    let mut v886: u64 = v885 as u64;
    prefix_write_sized::<4>(ctx, v164, v886);
    let mut v888: u32 = v556 << 1 as u64;
    let mut v889: u64 = v888 as u64;
    prefix_write_sized::<4>(ctx, v193, v889);
    let mut v891: u64 = prefix_read_sized::<8>(ctx, v223);
    let mut v892: u64 = v891 << 1 as u64;
    let mut v893: u64 = v892 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v214, v893);
    let mut v895: u64 = v4
        .wrapping_add(18446744073709546280 as u64);
    prefix_write_sized::<8>(ctx, v895, v449);
    let mut v897: u32 = v448 << 1 as u64;
    let mut v898: u64 = v897 as u64;
    prefix_write_sized::<4>(ctx, v216, v898);
    let mut v900: u32 = v388 << 1 as u64;
    let mut v901: u64 = v900 as u64;
    prefix_write_sized::<4>(ctx, v218, v901);
    let mut v903: u32 = v325 << 1 as u64;
    let mut v904: u64 = v903 as u64;
    prefix_write_sized::<4>(ctx, v225, v904);
    let mut v906: u64 = v4
        .wrapping_add(18446744073709550168 as u64);
    prefix_write_sized::<8>(ctx, v906, v773);
    let mut v908: u32 = v772 << 1 as u64;
    let mut v909: u32 = v908.wrapping_add(2426293264u32);
    let mut v910: u64 = v909 as u64;
    prefix_write_sized::<4>(ctx, v229, v910);
    let mut v912: u64 = v4
        .wrapping_add(18446744073709550040 as u64);
    prefix_write_sized::<8>(ctx, v912, v849);
    let mut v914: u32 = v848 << 1 as u64;
    let mut v915: u64 = v914 as u64;
    prefix_write_sized::<4>(ctx, v227, v915);
    let mut v917: u64 = p1
        .wrapping_add(2994432 as u64);
    *p0 = 492834327 as u64;
    *v1 = v449;
    *v680 = v874;
    *v679 = v917;
    *v678 = v861;
    *v677 = v773;
    *v3 = v4;
    *v5 = v6;
    *v7 = v557;
    *v676 = v854;
    *v9 = v881;
    *v11 = v671;
    *v675 = v326;
    *v13 = v610;
    *v15 = v496;
    *v674 = v389;
    let mut v934: u8 = v873 << 2 as u64;
    let mut v935: u8 = v934 & 4u8;
    let mut v936: u8 = v863;
    let mut v937: u8 = v935 | v936;
    let mut v938: u8 = v937 ^ 4u8;
    let mut v939: u64 = v938 as u64;
    let mut v940: u64 = (if v866 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v941: u32 = (v862 as u64 >> 24 as u64)
        as u32;
    let mut v942: u32 = v941 & 128u32;
    let mut v943: u64 = v942 as u64;
    let mut v944: u32 = (v865 as u64 >> 20 as u64)
        as u32;
    let mut v945: u32 = v944 & 2048u32;
    let mut v946: u64 = v945 as u64;
    let mut v947: u64 = v940 | v943;
    let mut v948: u64 = v947 | v946;
    let mut v949: u64 = v948 | v939;
    *v673 = v949;
    *v672 = 2245 as u64;
    let mut v952: u64 = v861.wrapping_sub(p1);
    return v952;
}
pub(crate) unsafe fn temari_spc_key_setup_2db100(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v26.wrapping_add(1940103481u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(1923568137u32);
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
    let mut v53: u8 = ((v52 == (492834582 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u64 = v0.wrapping_add(1 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u32 = v2 as u32;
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
        11 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v2);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u32 = v53 as u32;
    let mut v66: u32 = v65.wrapping_add(v56);
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v66 as i32 as u64;
    let mut v69: u64 = v68 << 2 as u64;
    let mut v70: u64 = v12.wrapping_add(v69);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 << 32 as u64;
    let mut v73: u64 = (v72 as i64 >> 32 as u64)
        as u64;
    let mut v74: u64 = v73.wrapping_add(v4);
    let mut v75: u8 = ((v74 < v73) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = v4 ^ v73;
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
    *v1 = v64;
    *v3 = v4;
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
pub(crate) unsafe fn temari_spc_key_setup_2db17f(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v3
        .wrapping_add(4294967288 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v21
        .wrapping_add(1410425282 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v11
        .wrapping_add(18446744073709541032 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v27
        .wrapping_add(1754533102 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v11
        .wrapping_add(18446744073709541136 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v19
        .wrapping_add(1743353411 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v11
        .wrapping_add(18446744073709546240 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v25
        .wrapping_add(856814914 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v11
        .wrapping_add(18446744073709540944 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v15
        .wrapping_add(120724743 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v11
        .wrapping_add(18446744073709540848 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v11
        .wrapping_add(18446744073709550080 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(2126282721 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v59);
    let mut v61: u64 = v11
        .wrapping_add(18446744073709546280 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(49455030 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v64);
    let mut v66: u64 = v29
        .wrapping_add(736265110 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v11
        .wrapping_add(18446744073709541088 as u64);
    prefix_write_sized::<8>(ctx, v68, v67);
    let mut v70: u64 = v23
        .wrapping_add(1513227830 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    let mut v72: u64 = v11
        .wrapping_add(18446744073709541096 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u64 = v11
        .wrapping_add(18446744073709550168 as u64);
    let mut v75: u64 = prefix_read_sized::<8>(ctx, v74);
    let mut v76: u64 = v75
        .wrapping_add(3130042159 as u64);
    let mut v77: u64 = v76 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v74, v77);
    let mut v79: u64 = v11
        .wrapping_add(18446744073709550040 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v80
        .wrapping_add(1657240834 as u64);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v79, v82);
    let mut v84: u64 = v11
        .wrapping_add(18446744073709550528 as u64);
    let mut v85: u64 = prefix_read_sized::<4>(ctx, v84);
    let mut v86: u64 = v85 & (2820850564 as u64);
    prefix_write_sized::<4>(ctx, v84, v86);
    let mut v88: u64 = v11
        .wrapping_add(18446744073709550576 as u64);
    let mut v89: u64 = prefix_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v89 & (3509066204 as u64);
    prefix_write_sized::<4>(ctx, v88, v90);
    let mut v92: u64 = v11
        .wrapping_add(18446744073709551232 as u64);
    let mut v93: u64 = prefix_read_sized::<4>(ctx, v92);
    let mut v94: u64 = v93 & (3486706822 as u64);
    prefix_write_sized::<4>(ctx, v92, v94);
    let mut v96: u64 = v11
        .wrapping_add(18446744073709551200 as u64);
    let mut v97: u64 = prefix_read_sized::<4>(ctx, v96);
    let mut v98: u64 = v97 & (1713629828 as u64);
    prefix_write_sized::<4>(ctx, v96, v98);
    let mut v100: u64 = v11
        .wrapping_add(18446744073709551224 as u64);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v101 & (241449486 as u64);
    prefix_write_sized::<4>(ctx, v100, v102);
    let mut v104: u64 = v11
        .wrapping_add(18446744073709551192 as u64);
    let mut v105: u64 = prefix_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v105 & (4252565442 as u64);
    prefix_write_sized::<4>(ctx, v104, v106);
    let mut v108: u64 = v11
        .wrapping_add(18446744073709551072 as u64);
    let mut v109: u64 = prefix_read_sized::<4>(ctx, v108);
    let mut v110: u64 = v109 & (98910060 as u64);
    prefix_write_sized::<4>(ctx, v108, v110);
    let mut v112: u64 = v11
        .wrapping_add(18446744073709551272 as u64);
    let mut v113: u64 = prefix_read_sized::<4>(ctx, v112);
    let mut v114: u64 = v113 & (1472530220 as u64);
    prefix_write_sized::<4>(ctx, v112, v114);
    let mut v116: u64 = v11
        .wrapping_add(18446744073709551248 as u64);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v117 & (3026455660 as u64);
    prefix_write_sized::<4>(ctx, v116, v118);
    let mut v120: u64 = v11
        .wrapping_add(18446744073709551256 as u64);
    let mut v121: u64 = prefix_read_sized::<4>(ctx, v120);
    let mut v122: u64 = v121 & (3833791054 as u64);
    prefix_write_sized::<4>(ctx, v120, v122);
    let mut v124: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    let mut v125: u64 = prefix_read_sized::<4>(ctx, v124);
    let mut v126: u64 = v125 & (3314481668 as u64);
    prefix_write_sized::<4>(ctx, v124, v126);
    let mut v128: u64 = v3 << 32 as u64;
    let mut v129: u64 = (v128 as i64 >> 30 as u64)
        as u64;
    let mut v130: u64 = v17.wrapping_add(v129);
    let mut v131: u64 = prefix_read_sized::<4>(ctx, v130);
    let mut v132: u64 = v131 << 32 as u64;
    let mut v133: u64 = (v132 as i64 >> 32 as u64)
        as u64;
    let mut v134: u64 = p1
        .wrapping_add(2994559 as u64);
    let mut v135: u64 = v133.wrapping_add(v134);
    let mut v136: u8 = ((v135 < v134) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v137: u64 = (18446744073706557056 as u64)
        .wrapping_sub(p1);
    let mut v138: u64 = v137 ^ v133;
    let mut v139: u64 = v135 ^ v134;
    let mut v140: u64 = v139 & v138;
    let mut v141: u8 = ((v135 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v142: u8 = v135 as u8;
    let mut v143: u8 = (v142 as u64 >> 4 as u64)
        as u8;
    let mut v144: u8 = v143 ^ v142;
    let mut v145: u8 = (v144 as u64 >> 2 as u64)
        as u8;
    let mut v146: u8 = v145 ^ v144;
    let mut v147: u8 = (v146 as u64 >> 1 as u64)
        as u8;
    let mut v148: u8 = v147 ^ v146;
    let mut v149: u64 = v135.wrapping_sub(p1);
    *p0 = v133;
    *v0 = v1;
    *v2 = v135;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = 866686938 as u64;
    *v16 = v17;
    *v18 = v45;
    *v20 = v37;
    *v22 = v71;
    *v24 = v49;
    *v26 = v41;
    *v28 = v67;
    let mut v166: u8 = v148 << 2 as u64;
    let mut v167: u8 = v166 & 4u8;
    let mut v168: u8 = v136;
    let mut v169: u8 = v167 | v168;
    let mut v170: u8 = v169 ^ 4u8;
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = (if v141 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v173: u64 = v135 >> 56 as u64;
    let mut v174: u64 = v173 & (128 as u64);
    let mut v175: u64 = v140 >> 52 as u64;
    let mut v176: u64 = v175 & (2048 as u64);
    let mut v177: u64 = v174 | v172;
    let mut v178: u64 = v177 | v176;
    let mut v179: u64 = v178 | v171;
    *v30 = v179;
    *v31 = 2245 as u64;
    return v149;
}
pub(crate) unsafe fn temari_spc_key_setup_2db2d0(ctx: *mut super::prefix_context, 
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
    let mut v6: u32 = v5 as u32;
    let mut v7: u32 = v6.wrapping_mul(5621u32);
    let mut v8: u32 = v7.wrapping_add(3166796322u32);
    let mut v9: u64 = v8 as u64;
    let mut v10: u64 = v9
        .wrapping_mul(2859588109 as u64);
    let mut v11: u64 = v10 >> 44 as u64;
    let mut v12: u32 = v11 as u32;
    let mut v13: u32 = v12.wrapping_mul(4294961144u32);
    let mut v14: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v15: u64 = prefix_read_sized::<8>(ctx, v14);
    let mut v16: u32 = v13.wrapping_add(v8);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v15.wrapping_add(v17);
    let mut v19: u64 = prefix_read_sized::<1>(ctx, v18);
    let mut v20: u32 = v19 as u32;
    let mut v21: u32 = v20 & 255u32;
    let mut v22: u32 = v21 ^ 4293844469u32;
    let mut v23: u32 = v20 << 1 as u64;
    let mut v24: u32 = v23 & 398u32;
    let mut v25: u32 = v24 ^ 4u32;
    let mut v26: u32 = v25.wrapping_add(v22);
    let mut v27: u32 = v26.wrapping_mul(6419u32);
    let mut v28: u32 = v27.wrapping_add(2960524689u32);
    let mut v29: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30
        .wrapping_add(2883 as u64);
    let mut v32: u64 = prefix_read_sized::<1>(ctx, v31);
    let mut v33: u64 = v28 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 40 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294958528u32);
    let mut v38: u32 = v37.wrapping_add(v28);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v39 << 2 as u64;
    let mut v43: u64 = v42.wrapping_add(v41);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45 & 255u32;
    let mut v47: u32 = (v45 as u64 >> 8 as u64)
        as u32;
    let mut v48: u32 = v47 & 255u32;
    let mut v49: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50
        .wrapping_add(4165 as u64);
    let mut v52: u64 = prefix_read_sized::<1>(ctx, v51);
    let mut v53: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1510 as u64);
    let mut v56: u64 = prefix_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(4423 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = v60 & (255 as u64);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u32 = v46 ^ 33u32;
    let mut v65: u32 = v64 << 1 as u64;
    let mut v66: u32 = v65 & 448u32;
    let mut v67: u32 = v64.wrapping_add(3554950368u32);
    let mut v68: u32 = v67.wrapping_sub(v66);
    let mut v69: u32 = v48 ^ 45u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 94u32;
    let mut v72: u32 = v69.wrapping_add(704047u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u32 = v68 ^ 1401174244u32;
    let mut v75: u32 = v74 << 1 as u64;
    let mut v76: u32 = v75 & 12584744u32;
    let mut v77: u32 = v74.wrapping_add(4085238676u32);
    let mut v78: u32 = v77.wrapping_sub(v76);
    let mut v79: u32 = (v45 as u64 >> 16 as u64)
        as u32;
    let mut v80: u32 = v79 & 255u32;
    let mut v81: u32 = v80 ^ 148u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v73 ^ 453821u32;
    let mut v84: u32 = v82 & 90u32;
    let mut v85: u32 = v81.wrapping_add(2637152813u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v83 << 1 as u64;
    let mut v88: u32 = v87 & 1091264u32;
    let mut v89: u32 = v86 ^ 493183535u32;
    let mut v90: u32 = v83.wrapping_add(240801632u32);
    let mut v91: u32 = v90.wrapping_sub(v88);
    let mut v92: u32 = v89 << 1 as u64;
    let mut v93: u32 = v92 & 9520674u32;
    let mut v94: u32 = v78 ^ 1931464581u32;
    let mut v95: u32 = v89.wrapping_add(3435789073u32);
    let mut v96: u32 = v95.wrapping_sub(v93);
    let mut v97: u32 = v94.wrapping_mul(5621u32);
    let mut v98: u32 = v94.wrapping_mul(11242u32);
    let mut v99: u32 = v97 ^ 1073676015u32;
    let mut v100: u32 = v98 & 2147352030u32;
    let mut v101: u32 = v96 ^ 1283677032u32;
    let mut v102: u32 = v100.wrapping_add(3253319739u32);
    let mut v103: u32 = v102.wrapping_add(v99);
    let mut v104: u32 = v101.wrapping_mul(5621u32);
    let mut v105: u32 = v104 ^ 1868545214u32;
    let mut v106: u32 = v101.wrapping_mul(11242u32);
    let mut v107: u32 = v106 & 1589606780u32;
    let mut v108: u32 = v107.wrapping_add(2458450540u32);
    let mut v109: u32 = v108.wrapping_add(v105);
    let mut v110: u32 = (v45 as u64 >> 24 as u64)
        as u32;
    let mut v111: u32 = v110 ^ 77u32;
    let mut v112: u32 = v111.wrapping_mul(5621u32);
    let mut v113: u32 = v112 ^ 1878331903u32;
    let mut v114: u32 = v91 ^ 240518400u32;
    let mut v115: u32 = v111.wrapping_mul(11242u32);
    let mut v116: u32 = v115 & 2761726u32;
    let mut v117: u32 = v116.wrapping_add(2448663851u32);
    let mut v118: u32 = v117.wrapping_add(v113);
    let mut v119: u32 = v114.wrapping_mul(5621u32);
    let mut v120: u32 = v119 ^ 519957237u32;
    let mut v121: u32 = v114.wrapping_mul(11242u32);
    let mut v122: u32 = v121 & 1039914474u32;
    let mut v123: u32 = v122.wrapping_add(3807038517u32);
    let mut v124: u32 = v123.wrapping_add(v120);
    let mut v125: u64 = v103 as u64;
    let mut v126: u64 = v125
        .wrapping_mul(2859588109 as u64);
    let mut v127: u64 = v126 >> 44 as u64;
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = v128.wrapping_mul(4294961144u32);
    let mut v130: u32 = v129.wrapping_add(v103);
    let mut v131: u64 = v130 as u64;
    let mut v132: u64 = v124 as u64;
    let mut v133: u64 = v132
        .wrapping_mul(2859588109 as u64);
    let mut v134: u64 = v133 >> 44 as u64;
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = v135.wrapping_mul(4294961144u32);
    let mut v137: u32 = v136.wrapping_add(v124);
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = v109 as u64;
    let mut v140: u64 = v139
        .wrapping_mul(2859588109 as u64);
    let mut v141: u64 = v140 >> 44 as u64;
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142.wrapping_mul(4294961144u32);
    let mut v144: u32 = v143.wrapping_add(v109);
    let mut v145: u64 = v144 as u64;
    let mut v146: u64 = v118 as u64;
    let mut v147: u64 = v146
        .wrapping_mul(2859588109 as u64);
    let mut v148: u64 = v147 >> 44 as u64;
    let mut v149: u32 = v148 as u32;
    let mut v150: u32 = v149.wrapping_mul(4294961144u32);
    let mut v151: u64 = v15.wrapping_add(v145);
    let mut v152: u64 = prefix_read_sized::<1>(ctx, v151);
    let mut v153: u32 = v152 as u32;
    let mut v154: u32 = v153 & 255u32;
    let mut v155: u32 = v150.wrapping_add(v118);
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = v15.wrapping_add(v156);
    let mut v158: u64 = prefix_read_sized::<1>(ctx, v157);
    let mut v159: u32 = v158 as u32;
    let mut v160: u32 = v159 & 255u32;
    let mut v161: u32 = v160 ^ 50u32;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v162 & 174u32;
    let mut v164: u32 = v161.wrapping_sub(v163);
    let mut v165: u32 = v164 << 16 as u64;
    let mut v166: u64 = v15.wrapping_add(v131);
    let mut v167: u64 = prefix_read_sized::<1>(ctx, v166);
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = v168 & 255u32;
    let mut v170: u32 = v154 ^ 50u32;
    let mut v171: u32 = v170 << 1 as u64;
    let mut v172: u32 = v171 & 260u32;
    let mut v173: u64 = v15.wrapping_add(v138);
    let mut v174: u64 = prefix_read_sized::<1>(ctx, v173);
    let mut v175: u64 = v174 & (255 as u64);
    let mut v176: u32 = v170.wrapping_sub(v172);
    let mut v177: u32 = v176 << 8 as u64;
    let mut v178: u32 = v165.wrapping_add(3663134720u32);
    let mut v179: u32 = v178 ^ 3663134720u32;
    let mut v180: u32 = v179 << 1 as u64;
    let mut v181: u32 = v180 & 1599340544u32;
    let mut v182: u32 = v179.wrapping_add(799702587u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u32 = v177.wrapping_add(2693104128u32);
    let mut v185: u32 = v184 ^ 2693104128u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v188: u64 = prefix_read_sized::<8>(ctx, v187);
    let mut v189: u64 = v188
        .wrapping_add(3983 as u64);
    let mut v190: u64 = prefix_read_sized::<1>(ctx, v189);
    let mut v191: u32 = v186 & 1384331264u32;
    let mut v192: u32 = v185.wrapping_add(1765907669u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v183 ^ 799702587u32;
    let mut v195: u32 = v193 ^ 1765907669u32;
    let mut v196: u32 = v194 | v195;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 914486046u32;
    let mut v199: u64 = v175 ^ (50 as u64);
    let mut v200: u64 = v199 << 1 as u64;
    let mut v201: u32 = v196.wrapping_add(457243023u32);
    let mut v202: u32 = v201.wrapping_sub(v198);
    let mut v203: u64 = v200 & (466 as u64);
    let mut v204: u64 = v199.wrapping_sub(v203);
    let mut v205: u32 = v204 as u32;
    let mut v206: u32 = v205.wrapping_add(781922281u32);
    let mut v207: u32 = v202 ^ 457243023u32;
    let mut v208: u32 = v206 ^ 781922281u32;
    let mut v209: u32 = v207 | v208;
    let mut v210: u32 = v209 << 1 as u64;
    let mut v211: u32 = v6.wrapping_mul(6419u32);
    let mut v212: u32 = v210 & 3876834u32;
    let mut v213: u32 = v209.wrapping_sub(v212);
    let mut v214: u32 = v213 << 8 as u64;
    let mut v215: u64 = v1
        .wrapping_add(18446744073709551328 as u64);
    let mut v216: u64 = prefix_read_sized::<8>(ctx, v215);
    let mut v217: u64 = v216
        .wrapping_add(6107 as u64);
    let mut v218: u64 = prefix_read_sized::<1>(ctx, v217);
    let mut v219: u32 = v214.wrapping_add(496234752u32);
    let mut v220: u32 = v219 ^ 496234752u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 1243867136u32;
    let mut v223: u32 = v220.wrapping_add(621933631u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u32 = v169 ^ 50u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 156u32;
    let mut v228: u32 = v225.wrapping_add(73791054u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u64 = v231
        .wrapping_add(4711 as u64);
    let mut v233: u64 = prefix_read_sized::<1>(ctx, v232);
    let mut v234: u32 = v224 ^ 621933631u32;
    let mut v235: u32 = v229 ^ 73791054u32;
    let mut v236: u32 = v211.wrapping_add(3050376592u32);
    let mut v237: u32 = v234 | v235;
    let mut v238: u64 = v236 as u64;
    let mut v239: u64 = v238
        .wrapping_mul(125400505 as u64);
    let mut v240: u64 = v239 >> 40 as u64;
    let mut v241: u32 = v240 as u32;
    let mut v242: u32 = v241.wrapping_mul(4294958528u32);
    let mut v243: u32 = v242.wrapping_add(v236);
    let mut v244: u64 = v243 as u64;
    let mut v245: u32 = v237 << 1 as u64;
    let mut v246: u32 = v245 & 2615131752u32;
    let mut v247: u32 = v237.wrapping_add(1307565876u32);
    let mut v248: u32 = v247.wrapping_sub(v246);
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v251: u64 = prefix_read_sized::<8>(ctx, v250);
    let mut v252: u64 = v251
        .wrapping_add(1381 as u64);
    let mut v253: u64 = prefix_read_sized::<1>(ctx, v252);
    let mut v254: u64 = v244 << 2 as u64;
    let mut v255: u64 = v254.wrapping_add(v41);
    prefix_write_sized::<4>(ctx, v255, v249);
    let mut v257: u64 = v1
        .wrapping_add(18446744073709551392 as u64);
    let mut v258: u64 = prefix_read_sized::<8>(ctx, v257);
    let mut v259: u64 = v5 & (4294967295 as u64);
    let mut v260: u8 = ((v259 == (866687193 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v261: u64 = v5.wrapping_add(1 as u64);
    let mut v262: u64 = v261 & (4294967295 as u64);
    let mut v263: u64 = v253 & (255 as u64);
    let mut v264: u64 = v233 & (255 as u64);
    let mut v265: u64 = v218 & (255 as u64);
    let mut v266: u64 = (0 as u64)
        .wrapping_sub(v203);
    let mut v267: u64 = v266 & (4294967294 as u64);
    let mut v268: u64 = v190 & (255 as u64);
    let mut v269: u64 = v56 & (255 as u64);
    let mut v270: u64 = v52 & (255 as u64);
    let mut v271: u64 = v32 & (255 as u64);
    let mut v272: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v277: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v278: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v279: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v280: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v281: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v282: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v283: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v284: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v285: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v286: u64 = (if v260 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v287: u64 = v258.wrapping_add(v286);
    let mut v288: u64 = v287 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v257, v288);
    let mut v290: u64 = v260 as u64;
    let mut v291: u64 = v258.wrapping_add(v290);
    let mut v292: u64 = v291 << 32 as u64;
    let mut v293: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v294: u64 = (v292 as i64 >> 30 as u64)
        as u64;
    let mut v295: u64 = v293.wrapping_add(v294);
    let mut v296: u64 = prefix_read_sized::<4>(ctx, v295);
    let mut v297: u64 = v296 << 32 as u64;
    let mut v298: u64 = (v297 as i64 >> 32 as u64)
        as u64;
    let mut v299: u64 = p1
        .wrapping_add(2994896 as u64);
    let mut v300: u64 = v298.wrapping_add(v299);
    let mut v301: u8 = ((v300 < v298) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v302: u64 = (18446744073706556719 as u64)
        .wrapping_sub(p1);
    let mut v303: u64 = v302 ^ v298;
    let mut v304: u64 = v300 ^ v298;
    let mut v305: u64 = v304 & v303;
    let mut v306: u8 = ((v300 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v307: u8 = v300 as u8;
    let mut v308: u8 = (v307 as u64 >> 4 as u64)
        as u8;
    let mut v309: u8 = v308 ^ v307;
    let mut v310: u8 = (v309 as u64 >> 2 as u64)
        as u8;
    let mut v311: u8 = v310 ^ v309;
    let mut v312: u8 = (v311 as u64 >> 1 as u64)
        as u8;
    let mut v313: u8 = v312 ^ v311;
    *p0 = v300;
    *v285 = v265;
    *v284 = v299;
    *v283 = v288;
    *v282 = v267;
    *v281 = v263;
    *v0 = v1;
    *v2 = v3;
    *v4 = v262;
    *v280 = v244;
    *v279 = v271;
    *v278 = v270;
    *v277 = v268;
    *v276 = v264;
    *v275 = v269;
    *v274 = v41;
    let mut v330: u8 = v313 << 2 as u64;
    let mut v331: u8 = v330 & 4u8;
    let mut v332: u8 = v301;
    let mut v333: u8 = v331 | v332;
    let mut v334: u8 = v333 ^ 4u8;
    let mut v335: u64 = v334 as u64;
    let mut v336: u64 = (if v306 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v337: u64 = v300 >> 56 as u64;
    let mut v338: u64 = v337 & (128 as u64);
    let mut v339: u64 = v305 >> 52 as u64;
    let mut v340: u64 = v339 & (2048 as u64);
    let mut v341: u64 = v338 | v336;
    let mut v342: u64 = v341 | v340;
    let mut v343: u64 = v342 | v335;
    *v273 = v343;
    *v272 = 2245 as u64;
    let mut v346: u64 = v300.wrapping_sub(p1);
    return v346;
}
pub(crate) unsafe fn temari_spc_key_setup_2db685(ctx: *mut super::prefix_context, 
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
    let mut v26: u64 = v8
        .wrapping_add(18446744073709541032 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709541136 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v34.wrapping_sub(v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v38);
    let mut v40: u64 = v8
        .wrapping_add(18446744073709546240 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v41.wrapping_sub(v43);
    let mut v45: u64 = v44 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v45);
    let mut v47: u64 = v8
        .wrapping_add(18446744073709540944 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v48.wrapping_sub(v50);
    let mut v52: u64 = v51 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v52);
    let mut v54: u64 = v8
        .wrapping_add(18446744073709540848 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v55.wrapping_sub(v57);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v54, v59);
    let mut v61: u64 = v8
        .wrapping_add(18446744073709550080 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v62.wrapping_sub(v64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v66);
    let mut v68: u64 = v8
        .wrapping_add(18446744073709546280 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v69.wrapping_sub(v71);
    let mut v73: u64 = v72 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v73);
    let mut v75: u64 = v8
        .wrapping_add(18446744073709541088 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v76.wrapping_sub(v78);
    let mut v80: u64 = v79 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v75, v80);
    let mut v82: u64 = v8
        .wrapping_add(18446744073709541096 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v85: u64 = prefix_read_sized::<4>(ctx, v84);
    let mut v86: u64 = v83.wrapping_sub(v85);
    let mut v87: u64 = v86 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v82, v87);
    let mut v89: u64 = v8
        .wrapping_add(18446744073709550168 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v90.wrapping_sub(v92);
    let mut v94: u64 = v93 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v89, v94);
    let mut v96: u64 = v8
        .wrapping_add(18446744073709550040 as u64);
    let mut v97: u64 = prefix_read_sized::<8>(ctx, v96);
    let mut v98: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v97.wrapping_sub(v99);
    let mut v101: u64 = v100 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v96, v101);
    let mut v103: u64 = v14 & (4294967295 as u64);
    let mut v104: u64 = v103 ^ (50 as u64);
    let mut v105: u64 = v104 << 1 as u64;
    let mut v106: u64 = v105 & (72 as u64);
    let mut v107: u64 = v104.wrapping_sub(v106);
    let mut v108: u32 = v107 as u32;
    let mut v109: u32 = v108.wrapping_add(1509804068u32);
    let mut v110: u32 = v22 as u32;
    let mut v111: u32 = v110 ^ 50u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 314u32;
    let mut v114: u32 = v111.wrapping_sub(v113);
    let mut v115: u32 = v114 << 16 as u64;
    let mut v116: u32 = v16 as u32;
    let mut v117: u32 = v116 ^ 50u32;
    let mut v118: u32 = v117 << 1 as u64;
    let mut v119: u32 = v118 & 16777116u32;
    let mut v120: u32 = v117.wrapping_sub(v119);
    let mut v121: u32 = v120 << 8 as u64;
    let mut v122: u32 = v115.wrapping_add(3902603264u32);
    let mut v123: u32 = v122 ^ 3902603264u32;
    let mut v124: u32 = v123 << 1 as u64;
    let mut v125: u32 = v124 & 3256614912u32;
    let mut v126: u32 = v123.wrapping_add(1628366786u32);
    let mut v127: u32 = v126.wrapping_sub(v125);
    let mut v128: u32 = v121.wrapping_add(2521353728u32);
    let mut v129: u32 = v128 ^ 2521353728u32;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 2670349312u32;
    let mut v132: u32 = v129.wrapping_add(1335174783u32);
    let mut v133: u32 = v132.wrapping_sub(v131);
    let mut v134: u32 = v127 ^ 1628366786u32;
    let mut v135: u32 = v133 ^ 1335174783u32;
    let mut v136: u32 = v134 | v135;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 3797469002u32;
    let mut v139: u32 = v136.wrapping_add(1898734501u32);
    let mut v140: u32 = v139.wrapping_sub(v138);
    let mut v141: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v142: u64 = prefix_read_sized::<8>(ctx, v141);
    let mut v143: u32 = v142 as u32;
    let mut v144: u32 = v143 ^ 50u32;
    let mut v145: u32 = v143 << 1 as u64;
    let mut v146: u32 = v145 & 24u32;
    let mut v147: u32 = v144.wrapping_add(616137996u32);
    let mut v148: u32 = v147.wrapping_sub(v146);
    let mut v149: u32 = v140 ^ 1898734501u32;
    let mut v150: u32 = v148 ^ 616137996u32;
    let mut v151: u32 = v150 | v149;
    let mut v152: u32 = v151 << 1 as u64;
    let mut v153: u32 = v152 & 6960800u32;
    let mut v154: u32 = v151.wrapping_sub(v153);
    let mut v155: u32 = v154 << 8 as u64;
    let mut v156: u32 = v155.wrapping_add(3038466048u32);
    let mut v157: u32 = v156 ^ 3038466048u32;
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 3620097536u32;
    let mut v160: u32 = v157.wrapping_add(1810048769u32);
    let mut v161: u32 = v160.wrapping_sub(v159);
    let mut v162: u32 = v1 as u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 200u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u32 = v166 << 16 as u64;
    let mut v168: u32 = v18 as u32;
    let mut v169: u32 = v168 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 358u32;
    let mut v172: u32 = v169.wrapping_sub(v171);
    let mut v173: u32 = v172 << 8 as u64;
    let mut v174: u32 = v167.wrapping_add(845414400u32);
    let mut v175: u32 = v174 ^ 845414400u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 2261123072u32;
    let mut v178: u32 = v175.wrapping_add(1130565351u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v173.wrapping_add(967815936u32);
    let mut v181: u32 = v180 ^ 967815936u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 137810944u32;
    let mut v184: u32 = v181.wrapping_add(68905549u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v179 ^ 1130565351u32;
    let mut v187: u32 = v185 ^ 68905549u32;
    let mut v188: u32 = v187 | v186;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 1895972644u32;
    let mut v191: u32 = v188.wrapping_add(947986322u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u32 = v161 ^ 1810048769u32;
    let mut v194: u32 = v109 ^ 1509804068u32;
    let mut v195: u32 = v193 | v194;
    let mut v196: u64 = v195 as u64;
    let mut v197: u64 = v8
        .wrapping_add(18446744073709546960 as u64);
    prefix_write_sized::<8>(ctx, v197, v196);
    let mut v199: u64 = v20 & (4294967295 as u64);
    let mut v200: u64 = v199 ^ (50 as u64);
    let mut v201: u64 = v200 << 1 as u64;
    let mut v202: u64 = v201 & (322 as u64);
    let mut v203: u64 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203 as u32;
    let mut v205: u32 = v204.wrapping_add(1765837729u32);
    let mut v206: u32 = v6 as u32;
    let mut v207: u32 = v206 ^ 50u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 316u32;
    let mut v210: u32 = v207.wrapping_add(1839573662u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u32 = v192 ^ 947986322u32;
    let mut v213: u32 = v211 ^ 1839573662u32;
    let mut v214: u32 = v212 | v213;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 4129110u32;
    let mut v217: u32 = v214.wrapping_sub(v216);
    let mut v218: u32 = v217 << 8 as u64;
    let mut v219: u32 = v218.wrapping_add(528526080u32);
    let mut v220: u32 = v219 ^ 528526080u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 3301739520u32;
    let mut v223: u32 = v220.wrapping_add(1650869984u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u32 = v224 ^ 1650869984u32;
    let mut v226: u32 = v205 ^ 1765837729u32;
    let mut v227: u32 = v225 | v226;
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = v8
        .wrapping_add(18446744073709551496 as u64);
    let mut v230: u64 = prefix_read_sized::<8>(ctx, v229);
    let mut v231: u64 = v230
        .wrapping_add(395 as u64);
    let mut v232: u64 = prefix_read_sized::<1>(ctx, v231);
    let mut v233: u32 = v232 as u32;
    let mut v234: u32 = v233 & 255u32;
    let mut v235: u64 = v8
        .wrapping_add(18446744073709551512 as u64);
    let mut v236: u64 = prefix_read_sized::<8>(ctx, v235);
    let mut v237: u64 = v236
        .wrapping_add(5280 as u64);
    let mut v238: u64 = prefix_read_sized::<1>(ctx, v237);
    let mut v239: u32 = v238 as u32;
    let mut v240: u32 = v239 & 255u32;
    let mut v241: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v242: u64 = prefix_read_sized::<8>(ctx, v241);
    let mut v243: u64 = v242
        .wrapping_add(4658 as u64);
    let mut v244: u64 = prefix_read_sized::<1>(ctx, v243);
    let mut v245: u32 = v244 as u32;
    let mut v246: u32 = v245 & 255u32;
    let mut v247: u32 = v246 ^ 50u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 238u32;
    let mut v250: u32 = v247.wrapping_sub(v249);
    let mut v251: u32 = v250 << 16 as u64;
    let mut v252: u32 = v234 ^ 50u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 464u32;
    let mut v255: u32 = v252.wrapping_sub(v254);
    let mut v256: u32 = v255 << 8 as u64;
    let mut v257: u32 = v251.wrapping_add(3665231872u32);
    let mut v258: u32 = v257 ^ 3665231872u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 663224320u32;
    let mut v261: u32 = v258.wrapping_add(331647604u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v256.wrapping_add(1994188800u32);
    let mut v264: u32 = v263 ^ 1994188800u32;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 251412992u32;
    let mut v267: u32 = v264.wrapping_add(1199448343u32);
    let mut v268: u32 = v267.wrapping_sub(v266);
    let mut v269: u32 = v262 ^ 331647604u32;
    let mut v270: u32 = v268 ^ 1199448343u32;
    let mut v271: u32 = v269 | v270;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 1705041512u32;
    let mut v274: u32 = v271.wrapping_add(1926262580u32);
    let mut v275: u32 = v274.wrapping_sub(v273);
    let mut v276: u32 = v240 ^ 50u32;
    let mut v277: u32 = v239 << 1 as u64;
    let mut v278: u32 = v277 & 136u32;
    let mut v279: u32 = v276.wrapping_sub(v278);
    let mut v280: u32 = v279.wrapping_add(569135940u32);
    let mut v281: u32 = v275 ^ 1926262580u32;
    let mut v282: u32 = v280 ^ 569135940u32;
    let mut v283: u32 = v281 | v282;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 8696436u32;
    let mut v286: u32 = v283.wrapping_sub(v285);
    let mut v287: u32 = v286 << 8 as u64;
    let mut v288: u32 = v287.wrapping_add(1113143808u32);
    let mut v289: u32 = v288 ^ 1113143808u32;
    let mut v290: u32 = v289 << 1 as u64;
    let mut v291: u32 = v290 & 3142533120u32;
    let mut v292: u32 = v289.wrapping_add(1571266564u32);
    let mut v293: u32 = v292.wrapping_sub(v291);
    let mut v294: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    let mut v295: u64 = prefix_read_sized::<8>(ctx, v294);
    let mut v296: u64 = v295
        .wrapping_add(357 as u64);
    let mut v297: u64 = prefix_read_sized::<1>(ctx, v296);
    let mut v298: u32 = v297 as u32;
    let mut v299: u32 = v298 & 255u32;
    let mut v300: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v301: u64 = prefix_read_sized::<8>(ctx, v300);
    let mut v302: u64 = v301
        .wrapping_add(2974 as u64);
    let mut v303: u64 = prefix_read_sized::<1>(ctx, v302);
    let mut v304: u32 = v303 as u32;
    let mut v305: u32 = v304 & 255u32;
    let mut v306: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v306);
    prefix_write_sized::<8>(ctx, v141, v307);
    let mut v309: u64 = v307
        .wrapping_add(3778 as u64);
    let mut v310: u64 = prefix_read_sized::<1>(ctx, v309);
    let mut v311: u64 = v310 & (255 as u64);
    let mut v312: u64 = v311 ^ (50 as u64);
    let mut v313: u64 = v310 << 1 as u64;
    let mut v314: u64 = v313 & (128 as u64);
    let mut v315: u64 = v312.wrapping_sub(v314);
    let mut v316: u32 = v315 as u32;
    let mut v317: u32 = v316 << 8 as u64;
    let mut v318: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v319: u64 = prefix_read_sized::<8>(ctx, v318);
    let mut v320: u64 = v319
        .wrapping_add(4074 as u64);
    let mut v321: u64 = prefix_read_sized::<1>(ctx, v320);
    let mut v322: u64 = v321 & (255 as u64);
    let mut v323: u64 = v236
        .wrapping_add(3983 as u64);
    let mut v324: u64 = prefix_read_sized::<1>(ctx, v323);
    let mut v325: u32 = v324 as u32;
    let mut v326: u32 = v325 & 255u32;
    let mut v327: u32 = v326 ^ 50u32;
    let mut v328: u32 = v326 << 1 as u64;
    let mut v329: u32 = v328 & 16u32;
    let mut v330: u32 = v327.wrapping_sub(v329);
    let mut v331: u32 = v330 << 16 as u64;
    let mut v332: u32 = v331.wrapping_add(940048384u32);
    let mut v333: u32 = v332 ^ 940048384u32;
    let mut v334: u32 = v333 & 2129199104u32;
    let mut v335: u32 = v332 & 106954752u32;
    let mut v336: u32 = v334 ^ v335;
    let mut v337: u32 = v333.wrapping_add(2022260562u32);
    let mut v338: u32 = v336 << 1 as u64;
    let mut v339: u32 = v337.wrapping_sub(v338);
    let mut v340: u32 = v317.wrapping_add(3996401664u32);
    let mut v341: u32 = v340 ^ 3996401664u32;
    let mut v342: u32 = v341 << 1 as u64;
    let mut v343: u32 = v342 & 2031636480u32;
    let mut v344: u32 = v341.wrapping_add(2089560194u32);
    let mut v345: u32 = v344.wrapping_sub(v343);
    let mut v346: u32 = v339 ^ 2022260562u32;
    let mut v347: u32 = v345 ^ 2089560194u32;
    let mut v348: u32 = v346 | v347;
    let mut v349: u32 = v348 << 1 as u64;
    let mut v350: u32 = v349 & 1646743618u32;
    let mut v351: u32 = v348.wrapping_add(823371809u32);
    let mut v352: u32 = v351.wrapping_sub(v350);
    let mut v353: u32 = v299 ^ 50u32;
    let mut v354: u32 = v353 << 1 as u64;
    let mut v355: u32 = v354 & 494u32;
    let mut v356: u32 = v353.wrapping_add(437122551u32);
    let mut v357: u32 = v356.wrapping_sub(v355);
    let mut v358: u32 = v352 ^ 823371809u32;
    let mut v359: u32 = v357 ^ 437122551u32;
    let mut v360: u32 = v358 | v359;
    let mut v361: u32 = v360 << 1 as u64;
    let mut v362: u32 = v361 & 6711622u32;
    let mut v363: u32 = v360.wrapping_sub(v362);
    let mut v364: u32 = v363 << 8 as u64;
    let mut v365: u32 = v364.wrapping_add(3006571264u32);
    let mut v366: u32 = v365 ^ 3006571264u32;
    let mut v367: u32 = v366 << 1 as u64;
    let mut v368: u32 = v367 & 4163289600u32;
    let mut v369: u32 = v366.wrapping_add(2081644847u32);
    let mut v370: u32 = v369.wrapping_sub(v368);
    let mut v371: u64 = v322 ^ (50 as u64);
    let mut v372: u64 = v371 << 1 as u64;
    let mut v373: u64 = v372 & (298 as u64);
    let mut v374: u64 = v371.wrapping_sub(v373);
    let mut v375: u32 = v374 as u32;
    let mut v376: u32 = v375.wrapping_add(1020110997u32);
    let mut v377: u32 = v293 ^ 1571266564u32;
    let mut v378: u32 = v376 ^ 1020110997u32;
    let mut v379: u32 = v377 | v378;
    let mut v380: u64 = v379 as u64;
    let mut v381: u64 = v301
        .wrapping_add(4643 as u64);
    let mut v382: u64 = prefix_read_sized::<1>(ctx, v381);
    let mut v383: u32 = v382 as u32;
    let mut v384: u32 = v383 & 255u32;
    let mut v385: u32 = v305 ^ 50u32;
    let mut v386: u32 = v385 << 1 as u64;
    let mut v387: u32 = v386 & 202u32;
    let mut v388: u32 = v385.wrapping_add(419525477u32);
    let mut v389: u32 = v388.wrapping_sub(v387);
    let mut v390: u32 = v370 ^ 2081644847u32;
    let mut v391: u32 = v389 ^ 419525477u32;
    let mut v392: u32 = v390 | v391;
    let mut v393: u64 = v392 as u64;
    let mut v394: u32 = v384 ^ 50u32;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 = v395 & 62u32;
    let mut v397: u32 = v394.wrapping_sub(v396);
    let mut v398: u32 = v397 << 8 as u64;
    let mut v399: u32 = v398.wrapping_add(4154662656u32);
    let mut v400: u32 = v399 ^ 4154662656u32;
    let mut v401: u32 = v400 << 1 as u64;
    let mut v402: u32 = v401 & 276169216u32;
    let mut v403: u32 = v400.wrapping_add(1211826511u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    let mut v406: u64 = prefix_read_sized::<8>(ctx, v405);
    let mut v407: u64 = v406
        .wrapping_add(1161 as u64);
    let mut v408: u64 = prefix_read_sized::<1>(ctx, v407);
    let mut v409: u32 = v408 as u32;
    let mut v410: u32 = v409 & 255u32;
    let mut v411: u64 = v230
        .wrapping_add(228 as u64);
    let mut v412: u64 = prefix_read_sized::<1>(ctx, v411);
    let mut v413: u32 = v412 as u32;
    let mut v414: u32 = v413 & 255u32;
    let mut v415: u32 = v410 ^ 50u32;
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 36u32;
    let mut v418: u32 = v415.wrapping_add(18u32);
    let mut v419: u32 = v418.wrapping_sub(v417);
    let mut v420: u32 = v409 & 1u32;
    let mut v421: u32 = 587490323u32.wrapping_sub(v420);
    let mut v422: u32 = v404 ^ 1211826511u32;
    let mut v423: u32 = v421 ^ 587490323u32;
    let mut v424: u32 = v422 | v423;
    let mut v425: u32 = v422 << 1 as u64;
    let mut v426: u32 = v425 & 21314940u32;
    let mut v427: u32 = v424.wrapping_add(10657470u32);
    let mut v428: u32 = v427.wrapping_sub(v426);
    let mut v429: u32 = v419 & 254u32;
    let mut v430: u32 = v429 ^ 234u32;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 316u32;
    let mut v433: u32 = v430.wrapping_add(139667359u32);
    let mut v434: u32 = v433.wrapping_sub(v432);
    let mut v435: u32 = v434 ^ 290006711u32;
    let mut v436: u32 = v435 << 1 as u64;
    let mut v437: u32 = v436 & 805594356u32;
    let mut v438: u32 = v435.wrapping_add(442692219u32);
    let mut v439: u32 = v438.wrapping_sub(v437);
    let mut v440: u32 = v428 ^ 10657470u32;
    let mut v441: u32 = v439 ^ 58258347u32;
    let mut v442: u32 = v441 | v440;
    let mut v443: u32 = v442 << 1 as u64;
    let mut v444: u32 = v443 & 15180u32;
    let mut v445: u32 = v442.wrapping_sub(v444);
    let mut v446: u32 = v445 << 16 as u64;
    let mut v447: u64 = v8
        .wrapping_add(18446744073709551032 as u64);
    let mut v448: u64 = prefix_read_sized::<8>(ctx, v447);
    let mut v449: u64 = v448
        .wrapping_add(3285 as u64);
    let mut v450: u64 = prefix_read_sized::<1>(ctx, v449);
    let mut v451: u32 = v450 as u32;
    let mut v452: u32 = v451 & 255u32;
    let mut v453: u32 = v452 ^ 50u32;
    let mut v454: u32 = v452 << 1 as u64;
    let mut v455: u32 = v454 & 392u32;
    let mut v456: u32 = v453.wrapping_sub(v455);
    let mut v457: u32 = v456 << 8 as u64;
    let mut v458: u32 = v446.wrapping_add(497418240u32);
    let mut v459: u32 = v458 ^ 497418240u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 563347456u32;
    let mut v462: u32 = v459.wrapping_add(281673999u32);
    let mut v463: u32 = v462.wrapping_sub(v461);
    let mut v464: u32 = v457.wrapping_add(1489421312u32);
    let mut v465: u32 = v464 ^ 1489421312u32;
    let mut v466: u32 = v465 << 1 as u64;
    let mut v467: u32 = v466 & 414736896u32;
    let mut v468: u32 = v465.wrapping_add(1281110499u32);
    let mut v469: u32 = v468.wrapping_sub(v467);
    let mut v470: u32 = v463 ^ 281673999u32;
    let mut v471: u32 = v469 ^ 1281110499u32;
    let mut v472: u32 = v470 | v471;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 2043453888u32;
    let mut v475: u32 = v472.wrapping_add(1021726944u32);
    let mut v476: u32 = v475.wrapping_sub(v474);
    let mut v477: u32 = v414 ^ 50u32;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 148u32;
    let mut v480: u32 = v477.wrapping_add(1485452106u32);
    let mut v481: u32 = v480.wrapping_sub(v479);
    let mut v482: u32 = v476 ^ 1021726944u32;
    let mut v483: u32 = v481 ^ 1485452106u32;
    let mut v484: u32 = v482 | v483;
    let mut v485: u64 = v484 as u64;
    let mut v486: u64 = v295
        .wrapping_add(61 as u64);
    let mut v487: u64 = prefix_read_sized::<1>(ctx, v486);
    let mut v488: u32 = v487 as u32;
    let mut v489: u32 = v488 & 255u32;
    let mut v490: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v491: u64 = prefix_read_sized::<8>(ctx, v490);
    let mut v492: u64 = v491
        .wrapping_add(3361 as u64);
    let mut v493: u64 = prefix_read_sized::<1>(ctx, v492);
    let mut v494: u32 = v493 as u32;
    let mut v495: u32 = v494 & 255u32;
    let mut v496: u32 = v495 ^ 50u32;
    let mut v497: u32 = v496 << 1 as u64;
    let mut v498: u32 = v497 & 436u32;
    let mut v499: u32 = v496.wrapping_sub(v498);
    let mut v500: u32 = v499 << 16 as u64;
    let mut v501: u64 = v406
        .wrapping_add(3634 as u64);
    let mut v502: u64 = prefix_read_sized::<1>(ctx, v501);
    let mut v503: u32 = v502 as u32;
    let mut v504: u32 = v503 & 255u32;
    let mut v505: u32 = v504 ^ 50u32;
    let mut v506: u32 = v505 << 1 as u64;
    let mut v507: u32 = v506 & 360u32;
    let mut v508: u32 = v505.wrapping_sub(v507);
    let mut v509: u32 = v508 << 8 as u64;
    let mut v510: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v511: u64 = prefix_read_sized::<8>(ctx, v510);
    let mut v512: u64 = v511
        .wrapping_add(2170 as u64);
    let mut v513: u64 = prefix_read_sized::<1>(ctx, v512);
    let mut v514: u32 = v513 as u32;
    let mut v515: u32 = v514 & 255u32;
    let mut v516: u32 = v500.wrapping_add(1893335040u32);
    let mut v517: u32 = v516 ^ 1893335040u32;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 437649408u32;
    let mut v520: u32 = v517.wrapping_add(1292620754u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u32 = v509.wrapping_add(4231246848u32);
    let mut v523: u32 = v522 ^ 4231246848u32;
    let mut v524: u32 = v523 << 1 as u64;
    let mut v525: u32 = v524 & 1872919040u32;
    let mut v526: u32 = v523.wrapping_add(936459765u32);
    let mut v527: u32 = v526.wrapping_sub(v525);
    let mut v528: u32 = v521 ^ 1292620754u32;
    let mut v529: u32 = v527 ^ 936459765u32;
    let mut v530: u32 = v529 | v528;
    let mut v531: u32 = v530 << 1 as u64;
    let mut v532: u32 = v531 & 4183544906u32;
    let mut v533: u32 = v530.wrapping_add(2091772453u32);
    let mut v534: u32 = v533.wrapping_sub(v532);
    let mut v535: u32 = v515 ^ 50u32;
    let mut v536: u32 = v535 << 1 as u64;
    let mut v537: u32 = v536 & 304u32;
    let mut v538: u32 = v535.wrapping_add(1447649944u32);
    let mut v539: u32 = v538.wrapping_sub(v537);
    let mut v540: u32 = v534 ^ 2091772453u32;
    let mut v541: u32 = v539 ^ 1447649944u32;
    let mut v542: u32 = v540 | v541;
    let mut v543: u32 = v542 << 1 as u64;
    let mut v544: u32 = v543 & 4414234u32;
    let mut v545: u32 = v542.wrapping_sub(v544);
    let mut v546: u32 = v545 << 8 as u64;
    let mut v547: u32 = v546.wrapping_add(565021952u32);
    let mut v548: u32 = v547 ^ 565021952u32;
    let mut v549: u32 = v548 << 1 as u64;
    let mut v550: u32 = v549 & 1935983104u32;
    let mut v551: u32 = v548.wrapping_add(967991644u32);
    let mut v552: u32 = v551.wrapping_sub(v550);
    let mut v553: u32 = v489 ^ 50u32;
    let mut v554: u32 = v553 << 1 as u64;
    let mut v555: u32 = v554 & 174u32;
    let mut v556: u32 = v553.wrapping_add(1778691927u32);
    let mut v557: u32 = v556.wrapping_sub(v555);
    let mut v558: u32 = v552 ^ 967991644u32;
    let mut v559: u32 = v557 ^ 1778691927u32;
    let mut v560: u32 = v558 | v559;
    let mut v561: u64 = v560 as u64;
    let mut v562: u64 = v511
        .wrapping_add(1616 as u64);
    let mut v563: u64 = prefix_read_sized::<1>(ctx, v562);
    let mut v564: u32 = v563 as u32;
    let mut v565: u32 = v564 & 255u32;
    let mut v566: u64 = v511
        .wrapping_add(1343 as u64);
    let mut v567: u64 = prefix_read_sized::<1>(ctx, v566);
    let mut v568: u32 = v567 as u32;
    let mut v569: u32 = v568 & 255u32;
    let mut v570: u64 = v8
        .wrapping_add(18446744073709551456 as u64);
    let mut v571: u64 = prefix_read_sized::<8>(ctx, v570);
    let mut v572: u64 = v571
        .wrapping_add(1305 as u64);
    let mut v573: u64 = prefix_read_sized::<1>(ctx, v572);
    let mut v574: u32 = v573 as u32;
    let mut v575: u32 = v574 & 255u32;
    let mut v576: u32 = v575 ^ 50u32;
    let mut v577: u32 = v575 << 1 as u64;
    let mut v578: u32 = v577 & 280u32;
    let mut v579: u32 = v576.wrapping_sub(v578);
    let mut v580: u32 = v579 << 8 as u64;
    let mut v581: u64 = v301
        .wrapping_add(3323 as u64);
    let mut v582: u64 = prefix_read_sized::<1>(ctx, v581);
    let mut v583: u32 = v582 as u32;
    let mut v584: u32 = v583 & 255u32;
    let mut v585: u32 = v584 ^ 50u32;
    let mut v586: u32 = v585 << 1 as u64;
    let mut v587: u32 = v586 & 188u32;
    let mut v588: u32 = v585.wrapping_sub(v587);
    let mut v589: u32 = v588 << 16 as u64;
    let mut v590: u32 = v589.wrapping_add(1985871872u32);
    let mut v591: u32 = v590 ^ 1985871872u32;
    let mut v592: u32 = v591 << 1 as u64;
    let mut v593: u32 = v592 & 1128136704u32;
    let mut v594: u32 = v591.wrapping_add(1637835385u32);
    let mut v595: u32 = v594.wrapping_sub(v593);
    let mut v596: u32 = v580.wrapping_add(2334362624u32);
    let mut v597: u32 = v596 ^ 2334362624u32;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 687389184u32;
    let mut v600: u32 = v597.wrapping_add(343694759u32);
    let mut v601: u32 = v600.wrapping_sub(v599);
    let mut v602: u32 = v595 ^ 1637835385u32;
    let mut v603: u32 = v601 ^ 343694759u32;
    let mut v604: u32 = v602 | v603;
    let mut v605: u32 = v604 << 1 as u64;
    let mut v606: u32 = v605 & 63899042u32;
    let mut v607: u32 = v604.wrapping_add(1105691345u32);
    let mut v608: u32 = v607.wrapping_sub(v606);
    let mut v609: u32 = v569 ^ 50u32;
    let mut v610: u32 = v609 << 1 as u64;
    let mut v611: u32 = v610 & 378u32;
    let mut v612: u32 = v609.wrapping_add(127608253u32);
    let mut v613: u32 = v612.wrapping_sub(v611);
    let mut v614: u32 = v608 ^ 1105691345u32;
    let mut v615: u32 = v613 ^ 127608253u32;
    let mut v616: u32 = v614 | v615;
    let mut v617: u32 = v616 << 1 as u64;
    let mut v618: u32 = v617 & 3943726u32;
    let mut v619: u32 = v616.wrapping_sub(v618);
    let mut v620: u32 = v619 << 8 as u64;
    let mut v621: u32 = v620.wrapping_add(2652280576u32);
    let mut v622: u32 = v621 ^ 2652280576u32;
    let mut v623: u32 = v622 << 1 as u64;
    let mut v624: u32 = v623 & 719108096u32;
    let mut v625: u32 = v622.wrapping_add(359554094u32);
    let mut v626: u32 = v625.wrapping_sub(v624);
    let mut v627: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    let mut v628: u64 = prefix_read_sized::<8>(ctx, v627);
    let mut v629: u64 = v628
        .wrapping_add(5007 as u64);
    let mut v630: u64 = prefix_read_sized::<1>(ctx, v629);
    let mut v631: u32 = v630 as u32;
    let mut v632: u32 = v631 & 255u32;
    let mut v633: u32 = v565 ^ 50u32;
    let mut v634: u32 = v633 << 1 as u64;
    let mut v635: u32 = v634 & 432u32;
    let mut v636: u32 = v633.wrapping_add(1495377624u32);
    let mut v637: u32 = v636.wrapping_sub(v635);
    let mut v638: u32 = v626 ^ 359554094u32;
    let mut v639: u32 = v637 ^ 1495377624u32;
    let mut v640: u32 = v638 | v639;
    let mut v641: u64 = v640 as u64;
    let mut v642: u64 = prefix_read_sized::<8>(ctx, v229);
    let mut v643: u64 = v642
        .wrapping_add(281 as u64);
    let mut v644: u64 = prefix_read_sized::<1>(ctx, v643);
    let mut v645: u32 = v644 as u32;
    let mut v646: u32 = v645 & 255u32;
    let mut v647: u32 = v632 ^ 50u32;
    let mut v648: u32 = v647 << 1 as u64;
    let mut v649: u32 = v648 & 192u32;
    let mut v650: u32 = v647.wrapping_sub(v649);
    let mut v651: u32 = v650 << 16 as u64;
    let mut v652: u32 = v646 ^ 50u32;
    let mut v653: u32 = v652 << 1 as u64;
    let mut v654: u32 = v653 & 390u32;
    let mut v655: u32 = v652.wrapping_sub(v654);
    let mut v656: u32 = v655 << 8 as u64;
    let mut v657: u32 = v651.wrapping_add(1784676352u32);
    let mut v658: u32 = v657 ^ 1784676352u32;
    let mut v659: u32 = v658 << 1 as u64;
    let mut v660: u32 = v659 & 246415360u32;
    let mut v661: u32 = v658.wrapping_add(1196998166u32);
    let mut v662: u32 = v661.wrapping_sub(v660);
    let mut v663: u32 = v656.wrapping_add(1126810368u32);
    let mut v664: u32 = v663 ^ 1126810368u32;
    let mut v665: u32 = v664 << 1 as u64;
    let mut v666: u32 = v665 & 343235584u32;
    let mut v667: u32 = v664.wrapping_add(1245359846u32);
    let mut v668: u32 = v667.wrapping_sub(v666);
    let mut v669: u32 = v662 ^ 1196998166u32;
    let mut v670: u32 = v668 ^ 1245359846u32;
    let mut v671: u32 = v670 | v669;
    let mut v672: u32 = v671 << 1 as u64;
    let mut v673: u32 = v672 & 519180276u32;
    let mut v674: u32 = v671.wrapping_add(259590138u32);
    let mut v675: u32 = v674.wrapping_sub(v673);
    let mut v676: u64 = v236
        .wrapping_add(4840 as u64);
    let mut v677: u64 = prefix_read_sized::<1>(ctx, v676);
    let mut v678: u32 = v677 as u32;
    let mut v679: u32 = v678 & 255u32;
    let mut v680: u32 = v679 ^ 50u32;
    let mut v681: u32 = v680 << 1 as u64;
    let mut v682: u32 = v681 & 82u32;
    let mut v683: u32 = v680.wrapping_add(400122921u32);
    let mut v684: u32 = v683.wrapping_sub(v682);
    let mut v685: u32 = v675 ^ 259590138u32;
    let mut v686: u32 = v684 ^ 400122921u32;
    let mut v687: u32 = v685 | v686;
    let mut v688: u32 = v687 << 1 as u64;
    let mut v689: u32 = v688 & 3276782u32;
    let mut v690: u32 = v687.wrapping_sub(v689);
    let mut v691: u32 = v690 << 8 as u64;
    let mut v692: u32 = v691.wrapping_add(2566911744u32);
    let mut v693: u32 = v692 ^ 2566911744u32;
    let mut v694: u32 = v693 << 1 as u64;
    let mut v695: u32 = v694 & 20272128u32;
    let mut v696: u32 = v693.wrapping_add(10136119u32);
    let mut v697: u32 = v696.wrapping_sub(v695);
    let mut v698: u32 = v697 ^ 10136119u32;
    let mut v699: u32 = v698 | v639;
    let mut v700: u64 = v699 as u64;
    let mut v701: u64 = v8
        .wrapping_add(18446744073709551416 as u64);
    let mut v702: u64 = prefix_read_sized::<8>(ctx, v701);
    let mut v703: u64 = v702
        .wrapping_add(2898 as u64);
    let mut v704: u64 = prefix_read_sized::<1>(ctx, v703);
    let mut v705: u32 = v704 as u32;
    let mut v706: u32 = v705 & 255u32;
    let mut v707: u64 = v236
        .wrapping_add(6069 as u64);
    let mut v708: u64 = prefix_read_sized::<1>(ctx, v707);
    let mut v709: u32 = v708 as u32;
    let mut v710: u32 = v709 & 255u32;
    let mut v711: u32 = v710 ^ 50u32;
    let mut v712: u32 = v711 << 1 as u64;
    let mut v713: u32 = v712 & 50u32;
    let mut v714: u32 = v711.wrapping_sub(v713);
    let mut v715: u32 = v714 << 16 as u64;
    let mut v716: u32 = v706 ^ 50u32;
    let mut v717: u32 = v716 << 1 as u64;
    let mut v718: u32 = v717 & 398u32;
    let mut v719: u32 = v716.wrapping_sub(v718);
    let mut v720: u32 = v719 << 8 as u64;
    let mut v721: u32 = v715.wrapping_add(2266562560u32);
    let mut v722: u32 = v721 ^ 2266562560u32;
    let mut v723: u32 = v722 << 1 as u64;
    let mut v724: u32 = v723 & 1385037824u32;
    let mut v725: u32 = v722.wrapping_add(1766303961u32);
    let mut v726: u32 = v725.wrapping_sub(v724);
    let mut v727: u32 = v720.wrapping_add(3640772352u32);
    let mut v728: u32 = v727 ^ 3640772352u32;
    let mut v729: u32 = v728 << 1 as u64;
    let mut v730: u32 = v729 & 669132288u32;
    let mut v731: u32 = v728.wrapping_add(1408308165u32);
    let mut v732: u32 = v731.wrapping_sub(v730);
    let mut v733: u64 = v295
        .wrapping_add(1821 as u64);
    let mut v734: u64 = prefix_read_sized::<1>(ctx, v733);
    let mut v735: u32 = v734 as u32;
    let mut v736: u32 = v735 & 255u32;
    let mut v737: u64 = prefix_read_sized::<8>(ctx, v197);
    let mut v738: u32 = v726 ^ 1766303961u32;
    let mut v739: u32 = v732 ^ 1408308165u32;
    let mut v740: u32 = v738 | v739;
    let mut v741: u32 = v740 << 1 as u64;
    let mut v742: u32 = v741 & 346691104u32;
    let mut v743: u32 = v740.wrapping_add(1247087376u32);
    let mut v744: u32 = v743.wrapping_sub(v742);
    let mut v745: u32 = v736 ^ 50u32;
    let mut v746: u32 = v745 << 1 as u64;
    let mut v747: u32 = v746 & 382u32;
    let mut v748: u32 = v745.wrapping_add(590729919u32);
    let mut v749: u32 = v748.wrapping_sub(v747);
    let mut v750: u32 = v744 ^ 1247087376u32;
    let mut v751: u32 = v749 ^ 590729919u32;
    let mut v752: u32 = v750 | v751;
    let mut v753: u32 = v752 << 1 as u64;
    let mut v754: u32 = v753 & 11357520u32;
    let mut v755: u32 = v752.wrapping_sub(v754);
    let mut v756: u32 = v755 << 8 as u64;
    let mut v757: u32 = v756.wrapping_add(3601246208u32);
    let mut v758: u32 = v757 ^ 3601246208u32;
    let mut v759: u32 = v758 << 1 as u64;
    let mut v760: u32 = v759 & 380595712u32;
    let mut v761: u32 = v758.wrapping_add(190298054u32);
    let mut v762: u32 = v761.wrapping_sub(v760);
    let mut v763: u64 = prefix_read_sized::<8>(ctx, v318);
    let mut v764: u64 = v763
        .wrapping_add(3505 as u64);
    let mut v765: u64 = prefix_read_sized::<1>(ctx, v764);
    let mut v766: u32 = v765 as u32;
    let mut v767: u32 = v766 & 255u32;
    let mut v768: u32 = v767 ^ 50u32;
    let mut v769: u32 = v768 << 1 as u64;
    let mut v770: u32 = v769 & 204u32;
    let mut v771: u32 = v768.wrapping_add(2116196198u32);
    let mut v772: u32 = v771.wrapping_sub(v770);
    let mut v773: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v774: u64 = prefix_read_sized::<8>(ctx, v773);
    let mut v775: u64 = v774
        .wrapping_add(1 as u64);
    let mut v776: u64 = v775 & (4294967295 as u64);
    let mut v777: u32 = v762 ^ 190298054u32;
    let mut v778: u32 = v772 ^ 2116196198u32;
    let mut v779: u32 = v777 | v778;
    let mut v780: u64 = v779 as u64;
    let mut v781: u64 = v774 << 32 as u64;
    let mut v782: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v783: u64 = (v781 as i64 >> 30 as u64)
        as u64;
    let mut v784: u64 = v783.wrapping_add(v782);
    let mut v785: u64 = prefix_read_sized::<4>(ctx, v784);
    let mut v786: u64 = v785 << 32 as u64;
    let mut v787: u64 = (v786 as i64 >> 32 as u64)
        as u64;
    let mut v788: u64 = p1
        .wrapping_add(2995845 as u64);
    let mut v789: u64 = v787.wrapping_add(v788);
    let mut v790: u8 = ((v789 < v788) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v791: u64 = (18446744073706555770 as u64)
        .wrapping_sub(p1);
    let mut v792: u64 = v791 ^ v787;
    let mut v793: u64 = v789 ^ v788;
    let mut v794: u64 = v793 & v792;
    let mut v795: u8 = ((v789 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v796: u8 = v789 as u8;
    let mut v797: u8 = (v796 as u64 >> 4 as u64)
        as u8;
    let mut v798: u8 = v797 ^ v796;
    let mut v799: u8 = (v798 as u64 >> 2 as u64)
        as u8;
    let mut v800: u8 = v799 ^ v798;
    let mut v801: u8 = (v800 as u64 >> 1 as u64)
        as u8;
    let mut v802: u8 = v801 ^ v800;
    let mut v803: u64 = v737 << 1 as u64;
    let mut v804: u64 = v803 & (4294967294 as u64);
    let mut v805: u64 = v8
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<4>(ctx, v805, v804);
    let mut v807: u64 = v8
        .wrapping_add(18446744073709550088 as u64);
    prefix_write_sized::<8>(ctx, v807, v228);
    let mut v809: u32 = v227 << 1 as u64;
    let mut v810: u64 = v809 as u64;
    let mut v811: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<4>(ctx, v811, v810);
    let mut v813: u64 = v8
        .wrapping_add(18446744073709546272 as u64);
    prefix_write_sized::<8>(ctx, v813, v380);
    let mut v815: u32 = v379 << 1 as u64;
    let mut v816: u64 = v815 as u64;
    let mut v817: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<4>(ctx, v817, v816);
    let mut v819: u32 = v392 << 1 as u64;
    let mut v820: u64 = v819 as u64;
    let mut v821: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<4>(ctx, v821, v820);
    let mut v823: u32 = v484 << 1 as u64;
    let mut v824: u64 = v823 as u64;
    let mut v825: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<4>(ctx, v825, v824);
    let mut v827: u32 = v560 << 1 as u64;
    let mut v828: u64 = v827 as u64;
    let mut v829: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<4>(ctx, v829, v828);
    let mut v831: u32 = v640 << 1 as u64;
    let mut v832: u64 = v831 as u64;
    let mut v833: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<4>(ctx, v833, v832);
    let mut v835: u64 = v8
        .wrapping_add(18446744073709549992 as u64);
    prefix_write_sized::<8>(ctx, v835, v700);
    let mut v837: u32 = v699 << 1 as u64;
    let mut v838: u64 = v837 as u64;
    let mut v839: u64 = v8
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<4>(ctx, v839, v838);
    let mut v841: u32 = v779 << 1 as u64;
    let mut v842: u64 = v841 as u64;
    let mut v843: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<4>(ctx, v843, v842);
    let mut v845: u64 = p1
        .wrapping_add(2998800 as u64);
    let mut v846: u64 = v789.wrapping_sub(p1);
    *p0 = 1430915283 as u64;
    *v0 = v561;
    *v2 = v776;
    *v3 = v774;
    *v4 = v789;
    *v5 = v700;
    *v7 = v8;
    *v9 = v10;
    *v11 = v845;
    *v12 = v782;
    *v13 = v641;
    *v15 = v561;
    *v17 = v485;
    *v19 = v780;
    *v21 = v393;
    *v23 = v737;
    let mut v863: u8 = v802 << 2 as u64;
    let mut v864: u8 = v863 & 4u8;
    let mut v865: u8 = v790;
    let mut v866: u8 = v864 | v865;
    let mut v867: u8 = v866 ^ 4u8;
    let mut v868: u64 = v867 as u64;
    let mut v869: u64 = (if v795 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v870: u64 = v789 >> 56 as u64;
    let mut v871: u64 = v870 & (128 as u64);
    let mut v872: u64 = v794 >> 52 as u64;
    let mut v873: u64 = v872 & (2048 as u64);
    let mut v874: u64 = v871 | v869;
    let mut v875: u64 = v874 | v873;
    let mut v876: u64 = v875 | v868;
    *v24 = v876;
    *v25 = 2245 as u64;
    return v846;
}
pub(crate) unsafe fn temari_spc_key_setup_2dc210(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(1926060565u32);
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
    let mut v39: u32 = v24.wrapping_add(1937614765u32);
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
    let mut v51: u8 = ((v50 == (1430915538 as u64))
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
        4 as u64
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
