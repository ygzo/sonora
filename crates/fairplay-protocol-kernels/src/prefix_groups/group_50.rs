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
pub(crate) unsafe fn temari_spc_key_setup_2f1360(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(2975047757u32);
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
    let mut v39: u32 = v24.wrapping_add(2945417653u32);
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
    let mut v51: u8 = ((v50 == (893463018 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v44 as u64;
    let mut v54: u64 = v52 & (4294967295 as u64);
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: u64 = (if v51 as i32 != 0 {
        4294967293 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v51 as u64;
    let mut v63: u64 = v2.wrapping_add(v62);
    let mut v64: u64 = v61.wrapping_add(v2);
    let mut v65: u64 = v64 & (4294967295 as u64);
    let mut v66: u64 = v63 << 32 as u64;
    let mut v67: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v68: u64 = (v66 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v67);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v14);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v14 ^ v72;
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
    *p0 = v54;
    *v1 = v65;
    *v60 = v73;
    *v59 = v67;
    *v58 = v53;
    *v57 = v38;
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
    *v56 = v116;
    *v55 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2f13df(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v1
        .wrapping_add(4294967294 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709549432 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31
        .wrapping_add(180434108 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v33);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709548744 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(261849623 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v38);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709549240 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        .wrapping_add(1714642699 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v43);
    let mut v45: u64 = v9
        .wrapping_add(18446744073709548672 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(1728227775 as u64);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v48);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709550848 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(1640283616 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v53);
    let mut v55: u64 = v21
        .wrapping_add(1607553667 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v9
        .wrapping_add(18446744073709547104 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v25
        .wrapping_add(869920888 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    let mut v61: u64 = v9
        .wrapping_add(18446744073709550736 as u64);
    prefix_write_sized::<8>(ctx, v61, v60);
    let mut v63: u64 = v9
        .wrapping_add(18446744073709550448 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(528069 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v66);
    let mut v68: u64 = v9
        .wrapping_add(18446744073709548544 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(1930437416 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v71);
    let mut v73: u64 = v9
        .wrapping_add(18446744073709549064 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74
        .wrapping_add(1192961355 as u64);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v76);
    let mut v78: u64 = v9
        .wrapping_add(18446744073709549528 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79
        .wrapping_add(1824772011 as u64);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v81);
    let mut v83: u64 = v9
        .wrapping_add(18446744073709549424 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v84
        .wrapping_add(1743204993 as u64);
    let mut v86: u64 = v85 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v83, v86);
    let mut v88: u64 = v9
        .wrapping_add(18446744073709550344 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    let mut v90: u64 = v89
        .wrapping_add(219748474 as u64);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v88, v91);
    let mut v93: u64 = v16 & (4242469286 as u64);
    let mut v94: u64 = v9
        .wrapping_add(18446744073709541648 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u64 = v95 & (4294962078 as u64);
    prefix_write_sized::<8>(ctx, v94, v96);
    let mut v98: u64 = v9
        .wrapping_add(18446744073709550496 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v99
        .wrapping_add(1765598444 as u64);
    let mut v101: u64 = v100 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v101);
    let mut v103: u64 = v9
        .wrapping_add(18446744073709548616 as u64);
    let mut v104: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v105: u64 = v104
        .wrapping_add(380023212 as u64);
    let mut v106: u64 = v105 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v103, v106);
    let mut v108: u64 = v9
        .wrapping_add(18446744073709548840 as u64);
    let mut v109: u64 = prefix_read_sized::<8>(ctx, v108);
    let mut v110: u64 = v109
        .wrapping_add(475688648 as u64);
    let mut v111: u64 = v110 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v108, v111);
    let mut v113: u64 = v9
        .wrapping_add(18446744073709549112 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u64 = v114
        .wrapping_add(821791189 as u64);
    let mut v116: u64 = v115 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v113, v116);
    let mut v118: u64 = v9
        .wrapping_add(18446744073709548360 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    let mut v120: u64 = v119
        .wrapping_add(668822145 as u64);
    let mut v121: u64 = v120 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v118, v121);
    let mut v123: u64 = v9
        .wrapping_add(18446744073709549128 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u64 = v124
        .wrapping_add(1024108838 as u64);
    let mut v126: u64 = v125 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v123, v126);
    let mut v128: u64 = v14
        .wrapping_add(1879504186 as u64);
    let mut v129: u64 = v128 & (4294967295 as u64);
    let mut v130: u64 = v9
        .wrapping_add(18446744073709541472 as u64);
    prefix_write_sized::<8>(ctx, v130, v129);
    let mut v132: u64 = v9
        .wrapping_add(18446744073709544344 as u64);
    let mut v133: u64 = prefix_read_sized::<8>(ctx, v132);
    let mut v134: u64 = v133
        .wrapping_add(49562136 as u64);
    let mut v135: u64 = v134 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v132, v135);
    let mut v137: u64 = v9
        .wrapping_add(18446744073709548256 as u64);
    let mut v138: u64 = prefix_read_sized::<8>(ctx, v137);
    let mut v139: u64 = v138
        .wrapping_add(1527094783 as u64);
    let mut v140: u64 = v139 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v137, v140);
    let mut v142: u64 = v9
        .wrapping_add(18446744073709548368 as u64);
    let mut v143: u64 = prefix_read_sized::<8>(ctx, v142);
    let mut v144: u64 = v143
        .wrapping_add(1869982326 as u64);
    let mut v145: u64 = v144 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v142, v145);
    let mut v147: u64 = v9
        .wrapping_add(18446744073709549016 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v148
        .wrapping_add(1394419404 as u64);
    let mut v150: u64 = v149 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v147, v150);
    let mut v152: u64 = v9
        .wrapping_add(18446744073709544360 as u64);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v152);
    let mut v154: u64 = v153
        .wrapping_add(242975526 as u64);
    let mut v155: u64 = v154 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v152, v155);
    let mut v157: u64 = v9
        .wrapping_add(18446744073709544280 as u64);
    let mut v158: u64 = prefix_read_sized::<8>(ctx, v157);
    let mut v159: u64 = v158
        .wrapping_add(1783321593 as u64);
    let mut v160: u64 = v159 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v157, v160);
    let mut v162: u64 = v9
        .wrapping_add(18446744073709544272 as u64);
    let mut v163: u64 = prefix_read_sized::<8>(ctx, v162);
    let mut v164: u64 = v163
        .wrapping_add(207197858 as u64);
    let mut v165: u64 = v164 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v162, v165);
    let mut v167: u64 = v9
        .wrapping_add(18446744073709544352 as u64);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v167);
    let mut v169: u64 = v168
        .wrapping_add(1637604597 as u64);
    let mut v170: u64 = v169 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v167, v170);
    let mut v172: u64 = v9
        .wrapping_add(18446744073709550992 as u64);
    let mut v173: u64 = prefix_read_sized::<4>(ctx, v172);
    let mut v174: u64 = v173 & (360868216 as u64);
    prefix_write_sized::<4>(ctx, v172, v174);
    let mut v176: u64 = v9
        .wrapping_add(18446744073709550936 as u64);
    let mut v177: u64 = prefix_read_sized::<4>(ctx, v176);
    let mut v178: u64 = v177 & (523699246 as u64);
    prefix_write_sized::<4>(ctx, v176, v178);
    let mut v180: u64 = v9
        .wrapping_add(18446744073709550968 as u64);
    let mut v181: u64 = prefix_read_sized::<4>(ctx, v180);
    let mut v182: u64 = v181 & (3429285398 as u64);
    prefix_write_sized::<4>(ctx, v180, v182);
    let mut v184: u64 = v9
        .wrapping_add(18446744073709551000 as u64);
    let mut v185: u64 = prefix_read_sized::<4>(ctx, v184);
    let mut v186: u64 = v185 & (3456455550 as u64);
    prefix_write_sized::<4>(ctx, v184, v186);
    let mut v188: u64 = v9
        .wrapping_add(18446744073709550960 as u64);
    let mut v189: u64 = prefix_read_sized::<4>(ctx, v188);
    let mut v190: u64 = v189 & (3280567232 as u64);
    prefix_write_sized::<4>(ctx, v188, v190);
    let mut v192: u64 = v9
        .wrapping_add(18446744073709551024 as u64);
    let mut v193: u64 = prefix_read_sized::<4>(ctx, v192);
    let mut v194: u64 = v193 & (3215107334 as u64);
    prefix_write_sized::<4>(ctx, v192, v194);
    let mut v196: u64 = v9
        .wrapping_add(18446744073709551080 as u64);
    let mut v197: u64 = prefix_read_sized::<4>(ctx, v196);
    let mut v198: u64 = v197 & (1739841776 as u64);
    prefix_write_sized::<4>(ctx, v196, v198);
    let mut v200: u64 = v9
        .wrapping_add(18446744073709551016 as u64);
    let mut v201: u64 = prefix_read_sized::<4>(ctx, v200);
    let mut v202: u64 = v201 & (1056138 as u64);
    prefix_write_sized::<4>(ctx, v200, v202);
    let mut v204: u64 = v9
        .wrapping_add(18446744073709551056 as u64);
    let mut v205: u64 = prefix_read_sized::<4>(ctx, v204);
    let mut v206: u64 = v205 & (3860874832 as u64);
    prefix_write_sized::<4>(ctx, v204, v206);
    let mut v208: u64 = v9
        .wrapping_add(18446744073709551088 as u64);
    let mut v209: u64 = prefix_read_sized::<4>(ctx, v208);
    let mut v210: u64 = v209 & (2385922710 as u64);
    prefix_write_sized::<4>(ctx, v208, v210);
    let mut v212: u64 = v9
        .wrapping_add(18446744073709551208 as u64);
    let mut v213: u64 = prefix_read_sized::<4>(ctx, v212);
    let mut v214: u64 = v213 & (3649544022 as u64);
    prefix_write_sized::<4>(ctx, v212, v214);
    let mut v216: u64 = v9
        .wrapping_add(18446744073709551184 as u64);
    let mut v217: u64 = prefix_read_sized::<4>(ctx, v216);
    let mut v218: u64 = v217 & (3486409986 as u64);
    prefix_write_sized::<4>(ctx, v216, v218);
    let mut v220: u64 = v9
        .wrapping_add(18446744073709551064 as u64);
    let mut v221: u64 = prefix_read_sized::<4>(ctx, v220);
    let mut v222: u64 = v221 & (439496948 as u64);
    prefix_write_sized::<4>(ctx, v220, v222);
    let mut v224: u64 = v19.wrapping_sub(v93);
    let mut v225: u64 = v224
        .wrapping_add(2121234643 as u64);
    let mut v226: u64 = v225 & (4294967295 as u64);
    let mut v227: u64 = v9
        .wrapping_add(18446744073709541432 as u64);
    prefix_write_sized::<8>(ctx, v227, v226);
    let mut v229: u64 = v9
        .wrapping_add(18446744073709551104 as u64);
    let mut v230: u64 = prefix_read_sized::<4>(ctx, v229);
    let mut v231: u64 = v230 & (3531196888 as u64);
    prefix_write_sized::<4>(ctx, v229, v231);
    let mut v233: u64 = v9
        .wrapping_add(18446744073709551048 as u64);
    let mut v234: u64 = prefix_read_sized::<4>(ctx, v233);
    let mut v235: u64 = v234 & (760046424 as u64);
    prefix_write_sized::<4>(ctx, v233, v235);
    let mut v237: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v238: u64 = prefix_read_sized::<4>(ctx, v237);
    let mut v239: u64 = v238 & (951377296 as u64);
    prefix_write_sized::<4>(ctx, v237, v239);
    let mut v241: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v242: u64 = prefix_read_sized::<4>(ctx, v241);
    let mut v243: u64 = v242 & (1643582378 as u64);
    prefix_write_sized::<4>(ctx, v241, v243);
    let mut v245: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v246: u64 = prefix_read_sized::<4>(ctx, v245);
    let mut v247: u64 = v246 & (1337644290 as u64);
    prefix_write_sized::<4>(ctx, v245, v247);
    let mut v249: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v250: u64 = prefix_read_sized::<4>(ctx, v249);
    let mut v251: u64 = v250 & (2048217676 as u64);
    prefix_write_sized::<4>(ctx, v249, v251);
    let mut v253: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v254: u64 = prefix_read_sized::<4>(ctx, v253);
    let mut v255: u64 = v254 & (3759008372 as u64);
    prefix_write_sized::<4>(ctx, v253, v255);
    let mut v257: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v258: u64 = prefix_read_sized::<4>(ctx, v257);
    let mut v259: u64 = v258 & (99124272 as u64);
    prefix_write_sized::<4>(ctx, v257, v259);
    let mut v261: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v262: u64 = prefix_read_sized::<4>(ctx, v261);
    let mut v263: u64 = v262 & (3054189566 as u64);
    prefix_write_sized::<4>(ctx, v261, v263);
    let mut v265: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v266: u64 = prefix_read_sized::<4>(ctx, v265);
    let mut v267: u64 = v266 & (3739964652 as u64);
    prefix_write_sized::<4>(ctx, v265, v267);
    let mut v269: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v270: u64 = prefix_read_sized::<4>(ctx, v269);
    let mut v271: u64 = v270 & (2788838808 as u64);
    prefix_write_sized::<4>(ctx, v269, v271);
    let mut v273: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v274: u64 = prefix_read_sized::<4>(ctx, v273);
    let mut v275: u64 = v274 & (485951052 as u64);
    prefix_write_sized::<4>(ctx, v273, v275);
    let mut v277: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v278: u64 = prefix_read_sized::<4>(ctx, v277);
    let mut v279: u64 = v278 & (3566643186 as u64);
    prefix_write_sized::<4>(ctx, v277, v279);
    let mut v281: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v282: u64 = prefix_read_sized::<4>(ctx, v281);
    let mut v283: u64 = v282 & (414395716 as u64);
    prefix_write_sized::<4>(ctx, v281, v283);
    let mut v285: u64 = v23 & (3275209194 as u64);
    let mut v286: u64 = v9
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<4>(ctx, v286, v285);
    let mut v288: u64 = v1 << 32 as u64;
    let mut v289: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v290: u64 = (v288 as i64 >> 30 as u64)
        as u64;
    let mut v291: u64 = v290.wrapping_add(v289);
    let mut v292: u64 = prefix_read_sized::<4>(ctx, v291);
    let mut v293: u64 = v292 << 32 as u64;
    let mut v294: u64 = (v293 as i64 >> 32 as u64)
        as u64;
    let mut v295: u64 = p1
        .wrapping_add(3085279 as u64);
    let mut v296: u64 = v294.wrapping_add(v295);
    let mut v297: u8 = ((v296 < v295) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v298: u64 = (18446744073706466336 as u64)
        .wrapping_sub(p1);
    let mut v299: u64 = v298 ^ v294;
    let mut v300: u64 = v296 ^ v295;
    let mut v301: u64 = v300 & v299;
    let mut v302: u8 = ((v296 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v303: u8 = v296 as u8;
    let mut v304: u8 = (v303 as u64 >> 4 as u64)
        as u8;
    let mut v305: u8 = v304 ^ v303;
    let mut v306: u8 = (v305 as u64 >> 2 as u64)
        as u8;
    let mut v307: u8 = v306 ^ v305;
    let mut v308: u8 = (v307 as u64 >> 1 as u64)
        as u8;
    let mut v309: u8 = v308 ^ v307;
    let mut v310: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v311: u64 = prefix_read_sized::<8>(ctx, v310);
    let mut v312: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v313: u64 = prefix_read_sized::<8>(ctx, v312);
    let mut v314: u64 = v296.wrapping_sub(p1);
    *p0 = v289;
    *v0 = v1;
    *v2 = v294;
    *v3 = v296;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v29;
    *v13 = v313;
    *v15 = 1952153378 as u64;
    *v17 = 2859588109 as u64;
    *v18 = v226;
    *v20 = v56;
    *v22 = v311;
    *v24 = v60;
    let mut v331: u8 = v309 << 2 as u64;
    let mut v332: u8 = v331 & 4u8;
    let mut v333: u8 = v297;
    let mut v334: u8 = v332 | v333;
    let mut v335: u8 = v334 ^ 4u8;
    let mut v336: u64 = v335 as u64;
    let mut v337: u64 = (if v302 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v338: u64 = v296 >> 56 as u64;
    let mut v339: u64 = v338 & (128 as u64);
    let mut v340: u64 = v301 >> 52 as u64;
    let mut v341: u64 = v340 & (2048 as u64);
    let mut v342: u64 = v339 | v337;
    let mut v343: u64 = v342 | v341;
    let mut v344: u64 = v343 | v336;
    *v26 = v344;
    *v27 = 2245 as u64;
    return v314;
}
pub(crate) unsafe fn temari_spc_key_setup_2f1760(ctx: *mut super::prefix_context, 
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
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: u32 = v9 as u32;
    let mut v15: u32 = v14.wrapping_mul(5621u32);
    let mut v16: u32 = v15.wrapping_add(613497402u32);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v11.wrapping_mul(v17);
    let mut v19: u64 = v18 >> 44 as u64;
    let mut v20: u32 = v19 as u32;
    let mut v21: u32 = v20.wrapping_mul(4294961144u32);
    let mut v22: u32 = v21.wrapping_add(v16);
    let mut v23: u64 = v22 as u64;
    let mut v24: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25.wrapping_add(v23);
    let mut v27: u64 = prefix_read_sized::<1>(ctx, v26);
    let mut v28: u64 = v27 & (255 as u64);
    let mut v29: u64 = v28 ^ (400522203 as u64);
    let mut v30: u64 = v27 << 1 as u64;
    let mut v31: u64 = v30 & (466 as u64);
    let mut v32: u64 = v31 ^ (64 as u64);
    let mut v33: u64 = v32.wrapping_add(v29);
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34.wrapping_mul(6419u32);
    let mut v36: u32 = v35.wrapping_add(1757974017u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v45);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v49 >> 8 as u64;
    let mut v51: u32 = v50 as u32;
    let mut v52: u32 = v51 & 31u32;
    let mut v53: u32 = v52 ^ 5u32;
    let mut v54: u32 = v53 << 1 as u64;
    let mut v55: u32 = v54 & 42u32;
    let mut v56: u32 = v53.wrapping_add(828914229u32);
    let mut v57: u32 = v56.wrapping_sub(v55);
    let mut v58: u32 = v57 ^ 289953805u32;
    let mut v59: u32 = v51 & 224u32;
    let mut v60: u32 = v48 as u32;
    let mut v61: u32 = (v60 as u64 >> 7 as u64)
        as u32;
    let mut v62: u32 = v61 & 384u32;
    let mut v63: u32 = v58 << 1 as u64;
    let mut v64: u32 = v59.wrapping_sub(v62);
    let mut v65: u32 = v64.wrapping_add(394975432u32);
    let mut v66: u32 = v65 ^ 102942792u32;
    let mut v67: u32 = v63 & 1077937968u32;
    let mut v68: u32 = v66 << 1 as u64;
    let mut v69: u32 = v68 & 33568704u32;
    let mut v70: u32 = v66.wrapping_add(788708335u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v71 ^ 1051372463u32;
    let mut v73: u32 = v60 & 255u32;
    let mut v74: u32 = v58.wrapping_add(803638168u32);
    let mut v75: u32 = v74.wrapping_sub(v67);
    let mut v76: u32 = v73 ^ 217u32;
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u32 = v77 & 366u32;
    let mut v79: u32 = v75 ^ 264694202u32;
    let mut v80: u32 = v76.wrapping_add(3275338167u32);
    let mut v81: u32 = v80.wrapping_sub(v78);
    let mut v82: u32 = v79 | v72;
    let mut v83: u32 = v81 ^ 1176342750u32;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v84 & 4719076u32;
    let mut v86: u32 = v83.wrapping_add(2989277426u32);
    let mut v87: u32 = v86.wrapping_sub(v85);
    let mut v88: u32 = v87 ^ 923328886u32;
    let mut v89: u32 = v88.wrapping_mul(5621u32);
    let mut v90: u32 = v89 ^ 2057264028u32;
    let mut v91: u32 = v88.wrapping_mul(11242u32);
    let mut v92: u32 = v91 & 1967044408u32;
    let mut v93: u32 = (v60 as u64 >> 16 as u64)
        as u32;
    let mut v94: u32 = v93 & 255u32;
    let mut v95: u32 = v90.wrapping_add(2269731726u32);
    let mut v96: u32 = v95.wrapping_add(v92);
    let mut v97: u32 = v94 ^ 145u32;
    let mut v98: u32 = v97 << 1 as u64;
    let mut v99: u32 = v98 & 242u32;
    let mut v100: u32 = v97.wrapping_add(2245753u32);
    let mut v101: u32 = v100.wrapping_sub(v99);
    let mut v102: u32 = v101 ^ 4359785u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 12684744u32;
    let mut v105: u32 = v102.wrapping_add(1669189348u32);
    let mut v106: u32 = v105.wrapping_sub(v104);
    let mut v107: u32 = v82 << 1 as u64;
    let mut v108: u32 = v107 & 745239490u32;
    let mut v109: u64 = v49 >> 24 as u64;
    let mut v110: u32 = v82.wrapping_add(1446361569u32);
    let mut v111: u32 = v110.wrapping_sub(v108);
    let mut v112: u32 = v109 as u32;
    let mut v113: u32 = v112 ^ 77u32;
    let mut v114: u32 = v113.wrapping_mul(5621u32);
    let mut v115: u32 = v114 ^ 2143289306u32;
    let mut v116: u32 = v113.wrapping_mul(11242u32);
    let mut v117: u32 = v116 & 4194228u32;
    let mut v118: u32 = v115.wrapping_add(2183706448u32);
    let mut v119: u32 = v118.wrapping_add(v117);
    let mut v120: u64 = v119 as u64;
    let mut v121: u64 = v11.wrapping_mul(v120);
    let mut v122: u64 = v121 >> 44 as u64;
    let mut v123: u32 = v111 ^ 1446361569u32;
    let mut v124: u32 = v122 as u32;
    let mut v125: u32 = v124.wrapping_mul(4294961144u32);
    let mut v126: u32 = v125.wrapping_add(v119);
    let mut v127: u64 = v126 as u64;
    let mut v128: u32 = v123.wrapping_mul(5621u32);
    let mut v129: u32 = v128 ^ 2005917183u32;
    let mut v130: u32 = v123.wrapping_mul(11242u32);
    let mut v131: u32 = v130 & 1864350718u32;
    let mut v132: u32 = v106 ^ 1662848138u32;
    let mut v133: u32 = v131.wrapping_add(2321078571u32);
    let mut v134: u32 = v133.wrapping_add(v129);
    let mut v135: u32 = v132.wrapping_mul(5621u32);
    let mut v136: u32 = v135 ^ 3757499343u32;
    let mut v137: u32 = v132.wrapping_mul(11242u32);
    let mut v138: u32 = v137 & 1072547742u32;
    let mut v139: u32 = v138.wrapping_add(569496411u32);
    let mut v140: u32 = v139.wrapping_add(v136);
    let mut v141: u64 = v140 as u64;
    let mut v142: u64 = v11.wrapping_mul(v141);
    let mut v143: u64 = v142 >> 44 as u64;
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144.wrapping_mul(4294961144u32);
    let mut v146: u32 = v145.wrapping_add(v140);
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v96 as u64;
    let mut v149: u64 = v11.wrapping_mul(v148);
    let mut v150: u64 = v149 >> 44 as u64;
    let mut v151: u32 = v150 as u32;
    let mut v152: u32 = v151.wrapping_mul(4294961144u32);
    let mut v153: u64 = v25.wrapping_add(v127);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v153);
    let mut v155: u64 = v154 & (255 as u64);
    let mut v156: u64 = v25.wrapping_add(v147);
    let mut v157: u64 = prefix_read_sized::<1>(ctx, v156);
    let mut v158: u32 = v157 as u32;
    let mut v159: u32 = v158 & 255u32;
    let mut v160: u64 = v155 ^ (50 as u64);
    let mut v161: u32 = v152.wrapping_add(v96);
    let mut v162: u64 = v161 as u64;
    let mut v163: u64 = v154 << 1 as u64;
    let mut v164: u64 = v163 & (154 as u64);
    let mut v165: u64 = v160.wrapping_sub(v164);
    let mut v166: u32 = v159 ^ 50u32;
    let mut v167: u32 = v159 << 1 as u64;
    let mut v168: u32 = v167 & 2u32;
    let mut v169: u32 = v166.wrapping_sub(v168);
    let mut v170: u64 = v134 as u64;
    let mut v171: u64 = v11.wrapping_mul(v170);
    let mut v172: u64 = v171 >> 44 as u64;
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173.wrapping_mul(4294961144u32);
    let mut v175: u32 = v165 as u32;
    let mut v176: u32 = v175 << 16 as u64;
    let mut v177: u32 = v174.wrapping_add(v134);
    let mut v178: u64 = v177 as u64;
    let mut v179: u32 = v176.wrapping_add(273481728u32);
    let mut v180: u32 = v179 ^ 273481728u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 2013396992u32;
    let mut v183: u32 = v180.wrapping_add(2080445629u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v186: u64 = prefix_read_sized::<8>(ctx, v185);
    let mut v187: u64 = v186
        .wrapping_add(3194 as u64);
    let mut v188: u64 = prefix_read_sized::<1>(ctx, v187);
    let mut v189: u64 = v25.wrapping_add(v162);
    let mut v190: u64 = prefix_read_sized::<1>(ctx, v189);
    let mut v191: u32 = v190 as u32;
    let mut v192: u32 = v191 & 255u32;
    let mut v193: u32 = v169 << 8 as u64;
    let mut v194: u32 = v193.wrapping_add(3432841472u32);
    let mut v195: u32 = v194 ^ 3432841472u32;
    let mut v196: u64 = v25.wrapping_add(v178);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v196);
    let mut v198: u32 = v197 as u32;
    let mut v199: u32 = v198 & 255u32;
    let mut v200: u32 = v195 << 1 as u64;
    let mut v201: u32 = v200 & 495795200u32;
    let mut v202: u32 = v199 ^ 50u32;
    let mut v203: u32 = v195.wrapping_add(1321639448u32);
    let mut v204: u32 = v203.wrapping_sub(v201);
    let mut v205: u32 = v202 << 1 as u64;
    let mut v206: u32 = v205 & 366u32;
    let mut v207: u32 = v184 ^ 2080445629u32;
    let mut v208: u32 = v204 ^ 1321639448u32;
    let mut v209: u32 = v208 | v207;
    let mut v210: u32 = v202.wrapping_add(1432282551u32);
    let mut v211: u32 = v210.wrapping_sub(v206);
    let mut v212: u32 = v209 << 1 as u64;
    let mut v213: u32 = v212 & 2706140250u32;
    let mut v214: u64 = v7
        .wrapping_add(152 as u64);
    let mut v215: u64 = prefix_read_sized::<1>(ctx, v214);
    let mut v216: u32 = v209.wrapping_add(1353070125u32);
    let mut v217: u32 = v216.wrapping_sub(v213);
    let mut v218: u32 = v217 ^ 1353070125u32;
    let mut v219: u32 = v211 ^ 1432282551u32;
    let mut v220: u32 = v14.wrapping_mul(6419u32);
    let mut v221: u32 = v218 | v219;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 11626014u32;
    let mut v224: u32 = v192 ^ 50u32;
    let mut v225: u32 = v221.wrapping_sub(v223);
    let mut v226: u32 = v224 << 1 as u64;
    let mut v227: u32 = v226 & 438u32;
    let mut v228: u32 = v225 << 8 as u64;
    let mut v229: u32 = v228.wrapping_add(3635613440u32);
    let mut v230: u32 = v229 ^ 3635613440u32;
    let mut v231: u32 = v224.wrapping_add(164955099u32);
    let mut v232: u32 = v231.wrapping_sub(v227);
    let mut v233: u32 = v230 << 1 as u64;
    let mut v234: u32 = v233 & 2579734016u32;
    let mut v235: u32 = v230.wrapping_add(1289867172u32);
    let mut v236: u32 = v235.wrapping_sub(v234);
    let mut v237: u32 = v236 ^ 1289867172u32;
    let mut v238: u32 = v232 ^ 164955099u32;
    let mut v239: u32 = v237 | v238;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 2615131752u32;
    let mut v242: u32 = v220.wrapping_add(1878252344u32);
    let mut v243: u32 = v239.wrapping_add(1307565876u32);
    let mut v244: u32 = v243.wrapping_sub(v241);
    let mut v245: u64 = v244 as u64;
    let mut v246: u64 = v242 as u64;
    let mut v247: u64 = v246
        .wrapping_mul(125400505 as u64);
    let mut v248: u64 = v247 >> 40 as u64;
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249.wrapping_mul(4294958528u32);
    let mut v251: u64 = v13
        .wrapping_add(4423 as u64);
    let mut v252: u64 = prefix_read_sized::<1>(ctx, v251);
    let mut v253: u32 = v250.wrapping_add(v242);
    let mut v254: u64 = v253 as u64;
    let mut v255: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v256: u64 = prefix_read_sized::<8>(ctx, v255);
    let mut v257: u64 = v256
        .wrapping_add(3141 as u64);
    let mut v258: u64 = prefix_read_sized::<1>(ctx, v257);
    let mut v259: u64 = v254 << 2 as u64;
    let mut v260: u64 = v259.wrapping_add(v45);
    prefix_write_sized::<4>(ctx, v260, v245);
    let mut v262: u64 = v9 & (4294967295 as u64);
    let mut v263: u8 = ((v262 == (1952153633 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v264: u64 = v9.wrapping_add(1 as u64);
    let mut v265: u64 = v264 & (4294967295 as u64);
    let mut v266: u64 = v258 & (255 as u64);
    let mut v267: u64 = v252 & (255 as u64);
    let mut v268: u64 = v224 as u64;
    let mut v269: u64 = v215 & (255 as u64);
    let mut v270: u64 = v188 & (255 as u64);
    let mut v271: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v272: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v277: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v278: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v279: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v280: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v281: u64 = (if v263 as i32 != 0 {
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v282: u64 = v281.wrapping_add(v5);
    let mut v283: u64 = v282 & (4294967295 as u64);
    let mut v284: u64 = v263 as u64;
    let mut v285: u64 = v5.wrapping_add(v284);
    let mut v286: u64 = v285 << 32 as u64;
    let mut v287: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v288: u64 = (v286 as i64 >> 30 as u64)
        as u64;
    let mut v289: u64 = v287.wrapping_add(v288);
    let mut v290: u64 = prefix_read_sized::<4>(ctx, v289);
    let mut v291: u64 = v290 << 32 as u64;
    let mut v292: u64 = (v291 as i64 >> 32 as u64)
        as u64;
    let mut v293: u64 = p1
        .wrapping_add(3086176 as u64);
    let mut v294: u64 = v292.wrapping_add(v293);
    let mut v295: u8 = ((v294 < v292) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v296: u64 = (18446744073706465439 as u64)
        .wrapping_sub(p1);
    let mut v297: u64 = v296 ^ v292;
    let mut v298: u64 = v294 ^ v292;
    let mut v299: u64 = v298 & v297;
    let mut v300: u8 = ((v294 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v301: u8 = v294 as u8;
    let mut v302: u8 = (v301 as u64 >> 4 as u64)
        as u8;
    let mut v303: u8 = v302 ^ v301;
    let mut v304: u8 = (v303 as u64 >> 2 as u64)
        as u8;
    let mut v305: u8 = v304 ^ v303;
    let mut v306: u8 = (v305 as u64 >> 1 as u64)
        as u8;
    let mut v307: u8 = v306 ^ v305;
    *p0 = v294;
    *v280 = v269;
    *v279 = v293;
    *v278 = v266;
    *v277 = v267;
    *v276 = v268;
    *v0 = v1;
    *v2 = v3;
    *v4 = v283;
    *v6 = v7;
    *v8 = v265;
    *v10 = v11;
    *v275 = v25;
    *v274 = v270;
    *v12 = v13;
    *v273 = v45;
    let mut v324: u8 = v307 << 2 as u64;
    let mut v325: u8 = v324 & 4u8;
    let mut v326: u8 = v295;
    let mut v327: u8 = v325 | v326;
    let mut v328: u8 = v327 ^ 4u8;
    let mut v329: u64 = v328 as u64;
    let mut v330: u64 = (if v300 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v331: u64 = v294 >> 56 as u64;
    let mut v332: u64 = v331 & (128 as u64);
    let mut v333: u64 = v299 >> 52 as u64;
    let mut v334: u64 = v333 & (2048 as u64);
    let mut v335: u64 = v332 | v330;
    let mut v336: u64 = v335 | v334;
    let mut v337: u64 = v336 | v329;
    *v272 = v337;
    *v271 = 2245 as u64;
    let mut v340: u64 = v294.wrapping_sub(p1);
    return v340;
}
pub(crate) unsafe fn temari_spc_key_setup_2f1b26(ctx: *mut super::prefix_context, 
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
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v9
        .wrapping_add(18446744073709549432 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v9
        .wrapping_add(18446744073709550992 as u64);
    let mut v27: u64 = prefix_read_sized::<4>(ctx, v26);
    let mut v28: u64 = v25.wrapping_sub(v27);
    let mut v29: u64 = v28 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v24, v29);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709548744 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v9
        .wrapping_add(18446744073709550936 as u64);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v32.wrapping_sub(v34);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v36);
    let mut v38: u64 = v9
        .wrapping_add(18446744073709549240 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709550968 as u64);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v43);
    let mut v45: u64 = v9
        .wrapping_add(18446744073709548672 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v9
        .wrapping_add(18446744073709551000 as u64);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v46.wrapping_sub(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v50);
    let mut v52: u64 = v9
        .wrapping_add(18446744073709550848 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v9
        .wrapping_add(18446744073709550960 as u64);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v53.wrapping_sub(v55);
    let mut v57: u64 = v56 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v52, v57);
    let mut v59: u64 = v9
        .wrapping_add(18446744073709547104 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v9
        .wrapping_add(18446744073709551024 as u64);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v60.wrapping_sub(v62);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v59, v64);
    let mut v66: u64 = v9
        .wrapping_add(18446744073709550736 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v9
        .wrapping_add(18446744073709551080 as u64);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v67.wrapping_sub(v69);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v66, v71);
    let mut v73: u64 = v9
        .wrapping_add(18446744073709550448 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v9
        .wrapping_add(18446744073709551016 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v74.wrapping_sub(v76);
    let mut v78: u64 = v77 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v78);
    let mut v80: u64 = v9
        .wrapping_add(18446744073709548544 as u64);
    let mut v81: u64 = prefix_read_sized::<8>(ctx, v80);
    let mut v82: u64 = v9
        .wrapping_add(18446744073709551056 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v81.wrapping_sub(v83);
    let mut v85: u64 = v84 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v80, v85);
    let mut v87: u64 = v9
        .wrapping_add(18446744073709549064 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v9
        .wrapping_add(18446744073709551088 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v88.wrapping_sub(v90);
    let mut v92: u64 = v91 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v87, v92);
    let mut v94: u64 = v9
        .wrapping_add(18446744073709549528 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u64 = v9
        .wrapping_add(18446744073709551208 as u64);
    let mut v97: u64 = prefix_read_sized::<4>(ctx, v96);
    let mut v98: u64 = v95.wrapping_sub(v97);
    let mut v99: u64 = v98 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v94, v99);
    let mut v101: u64 = v9
        .wrapping_add(18446744073709549424 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v9
        .wrapping_add(18446744073709551184 as u64);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v105: u64 = v102.wrapping_sub(v104);
    let mut v106: u64 = v105 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v101, v106);
    let mut v108: u64 = v9
        .wrapping_add(18446744073709550344 as u64);
    let mut v109: u64 = prefix_read_sized::<8>(ctx, v108);
    let mut v110: u64 = v9
        .wrapping_add(18446744073709551064 as u64);
    let mut v111: u64 = prefix_read_sized::<4>(ctx, v110);
    let mut v112: u64 = v109.wrapping_sub(v111);
    let mut v113: u64 = v112 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v108, v113);
    let mut v115: u64 = v9
        .wrapping_add(18446744073709550496 as u64);
    let mut v116: u64 = prefix_read_sized::<8>(ctx, v115);
    let mut v117: u64 = v9
        .wrapping_add(18446744073709551104 as u64);
    let mut v118: u64 = prefix_read_sized::<4>(ctx, v117);
    let mut v119: u64 = v116.wrapping_sub(v118);
    let mut v120: u64 = v119 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v115, v120);
    let mut v122: u64 = v9
        .wrapping_add(18446744073709548616 as u64);
    let mut v123: u64 = prefix_read_sized::<8>(ctx, v122);
    let mut v124: u64 = v9
        .wrapping_add(18446744073709551048 as u64);
    let mut v125: u64 = prefix_read_sized::<4>(ctx, v124);
    let mut v126: u64 = v123.wrapping_sub(v125);
    let mut v127: u64 = v126 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v122, v127);
    let mut v129: u64 = v9
        .wrapping_add(18446744073709548840 as u64);
    let mut v130: u64 = prefix_read_sized::<8>(ctx, v129);
    let mut v131: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v132: u64 = prefix_read_sized::<4>(ctx, v131);
    let mut v133: u64 = v130.wrapping_sub(v132);
    let mut v134: u64 = v133 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v129, v134);
    let mut v136: u64 = v9
        .wrapping_add(18446744073709549112 as u64);
    let mut v137: u64 = prefix_read_sized::<8>(ctx, v136);
    let mut v138: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v139: u64 = prefix_read_sized::<4>(ctx, v138);
    let mut v140: u64 = v137.wrapping_sub(v139);
    let mut v141: u64 = v140 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v136, v141);
    let mut v143: u64 = v9
        .wrapping_add(18446744073709548360 as u64);
    let mut v144: u64 = prefix_read_sized::<8>(ctx, v143);
    let mut v145: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v146: u64 = prefix_read_sized::<4>(ctx, v145);
    let mut v147: u64 = v144.wrapping_sub(v146);
    let mut v148: u64 = v147 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v143, v148);
    let mut v150: u64 = v9
        .wrapping_add(18446744073709549128 as u64);
    let mut v151: u64 = prefix_read_sized::<8>(ctx, v150);
    let mut v152: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v153: u64 = prefix_read_sized::<4>(ctx, v152);
    let mut v154: u64 = v151.wrapping_sub(v153);
    let mut v155: u64 = v154 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v150, v155);
    let mut v157: u64 = v9
        .wrapping_add(18446744073709541472 as u64);
    let mut v158: u64 = prefix_read_sized::<8>(ctx, v157);
    let mut v159: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v160: u64 = prefix_read_sized::<4>(ctx, v159);
    let mut v161: u64 = v158.wrapping_sub(v160);
    let mut v162: u64 = v161 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v157, v162);
    let mut v164: u64 = v9
        .wrapping_add(18446744073709544344 as u64);
    let mut v165: u64 = prefix_read_sized::<8>(ctx, v164);
    let mut v166: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v167: u64 = prefix_read_sized::<4>(ctx, v166);
    let mut v168: u64 = v165.wrapping_sub(v167);
    let mut v169: u64 = v168 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v164, v169);
    let mut v171: u64 = v9
        .wrapping_add(18446744073709548256 as u64);
    let mut v172: u64 = prefix_read_sized::<8>(ctx, v171);
    let mut v173: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v174: u64 = prefix_read_sized::<4>(ctx, v173);
    let mut v175: u64 = v172.wrapping_sub(v174);
    let mut v176: u64 = v175 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v171, v176);
    let mut v178: u64 = v9
        .wrapping_add(18446744073709548368 as u64);
    let mut v179: u64 = prefix_read_sized::<8>(ctx, v178);
    let mut v180: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v181: u64 = prefix_read_sized::<4>(ctx, v180);
    let mut v182: u64 = v179.wrapping_sub(v181);
    let mut v183: u64 = v182 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v178, v183);
    let mut v185: u64 = v9
        .wrapping_add(18446744073709549016 as u64);
    let mut v186: u64 = prefix_read_sized::<8>(ctx, v185);
    let mut v187: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v188: u64 = prefix_read_sized::<4>(ctx, v187);
    let mut v189: u64 = v186.wrapping_sub(v188);
    let mut v190: u64 = v189 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v185, v190);
    let mut v192: u64 = v13.wrapping_add(1 as u64);
    let mut v193: u64 = v192 & (4294967295 as u64);
    let mut v194: u64 = v9
        .wrapping_add(18446744073709542992 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v195 & (4294967295 as u64);
    let mut v197: u64 = v196 ^ (4294964687 as u64);
    prefix_write_sized::<8>(ctx, v194, v197);
    let mut v199: u64 = v9
        .wrapping_add(18446744073709544360 as u64);
    let mut v200: u64 = prefix_read_sized::<8>(ctx, v199);
    let mut v201: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v202: u64 = prefix_read_sized::<4>(ctx, v201);
    let mut v203: u64 = v200.wrapping_sub(v202);
    let mut v204: u64 = v203 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v199, v204);
    let mut v206: u64 = v9
        .wrapping_add(18446744073709544280 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v209: u64 = prefix_read_sized::<4>(ctx, v208);
    let mut v210: u64 = v207.wrapping_sub(v209);
    let mut v211: u64 = v210 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v206, v211);
    let mut v213: u64 = v9
        .wrapping_add(18446744073709544272 as u64);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v215: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v216: u64 = prefix_read_sized::<4>(ctx, v215);
    let mut v217: u64 = v214.wrapping_sub(v216);
    let mut v218: u64 = v217 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v213, v218);
    let mut v220: u64 = v9
        .wrapping_add(18446744073709544352 as u64);
    let mut v221: u64 = prefix_read_sized::<8>(ctx, v220);
    let mut v222: u64 = v9
        .wrapping_add(18446744073709550976 as u64);
    let mut v223: u64 = prefix_read_sized::<4>(ctx, v222);
    let mut v224: u64 = v221.wrapping_sub(v223);
    let mut v225: u64 = v224 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v220, v225);
    let mut v227: u64 = v1 & (4294967295 as u64);
    let mut v228: u64 = v227 ^ (50 as u64);
    let mut v229: u64 = v228 << 1 as u64;
    let mut v230: u64 = v229 & (4294967270 as u64);
    let mut v231: u64 = v228.wrapping_sub(v230);
    let mut v232: u32 = v231 as u32;
    let mut v233: u32 = v232.wrapping_add(784912883u32);
    let mut v234: u32 = v6 as u32;
    let mut v235: u32 = v234 ^ 50u32;
    let mut v236: u32 = v235 << 1 as u64;
    let mut v237: u32 = v236 & 322u32;
    let mut v238: u32 = v235.wrapping_sub(v237);
    let mut v239: u32 = v238 << 16 as u64;
    let mut v240: u32 = v4 as u32;
    let mut v241: u32 = v240 ^ 50u32;
    let mut v242: u32 = v241 << 1 as u64;
    let mut v243: u32 = v242 & 16777100u32;
    let mut v244: u32 = v241.wrapping_sub(v243);
    let mut v245: u32 = v244 << 8 as u64;
    let mut v246: u32 = v239.wrapping_add(1570832384u32);
    let mut v247: u32 = v246 ^ 1570832384u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 1772617728u32;
    let mut v250: u32 = v247.wrapping_add(886357063u32);
    let mut v251: u32 = v250.wrapping_sub(v249);
    let mut v252: u32 = v245.wrapping_add(726320640u32);
    let mut v253: u32 = v252 ^ 726320640u32;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 478004736u32;
    let mut v256: u32 = v253.wrapping_add(239002558u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u32 = v251 ^ 886357063u32;
    let mut v259: u32 = v257 ^ 239002558u32;
    let mut v260: u32 = v258 | v259;
    let mut v261: u32 = v260 << 1 as u64;
    let mut v262: u32 = v261 & 1137711970u32;
    let mut v263: u32 = v260.wrapping_add(568855985u32);
    let mut v264: u32 = v263.wrapping_sub(v262);
    let mut v265: u32 = v264 ^ 568855985u32;
    let mut v266: u32 = v233 ^ 784912883u32;
    let mut v267: u32 = v265 | v266;
    let mut v268: u32 = v267 << 1 as u64;
    let mut v269: u32 = v268 & 13329528u32;
    let mut v270: u32 = v267.wrapping_sub(v269);
    let mut v271: u32 = v270 << 8 as u64;
    let mut v272: u32 = v271.wrapping_add(1706179584u32);
    let mut v273: u32 = v272 ^ 1706179584u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 2100477440u32;
    let mut v276: u32 = v273.wrapping_add(1050238922u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v19 as u32;
    let mut v279: u32 = v278 ^ 50u32;
    let mut v280: u32 = v279 << 1 as u64;
    let mut v281: u32 = v280 & 236u32;
    let mut v282: u32 = v279.wrapping_add(607214966u32);
    let mut v283: u32 = v282.wrapping_sub(v281);
    let mut v284: u32 = v277 ^ 1050238922u32;
    let mut v285: u32 = v283 ^ 607214966u32;
    let mut v286: u32 = v284 | v285;
    let mut v287: u64 = v286 as u64;
    let mut v288: u32 = v286 << 1 as u64;
    let mut v289: u64 = v288 as u64;
    let mut v290: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291
        .wrapping_add(2352 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u32 = v293 as u32;
    let mut v295: u32 = v294 & 255u32;
    let mut v296: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v297: u64 = prefix_read_sized::<8>(ctx, v296);
    let mut v298: u64 = v297
        .wrapping_add(1146 as u64);
    let mut v299: u64 = prefix_read_sized::<1>(ctx, v298);
    let mut v300: u32 = v299 as u32;
    let mut v301: u32 = v300 & 255u32;
    let mut v302: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v303: u64 = prefix_read_sized::<8>(ctx, v302);
    let mut v304: u64 = v303
        .wrapping_add(281 as u64);
    let mut v305: u64 = prefix_read_sized::<1>(ctx, v304);
    let mut v306: u32 = v305 as u32;
    let mut v307: u32 = v306 & 255u32;
    let mut v308: u32 = v307 ^ 50u32;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 340u32;
    let mut v311: u32 = v308.wrapping_sub(v310);
    let mut v312: u32 = v311 << 16 as u64;
    let mut v313: u32 = v301 ^ 50u32;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 232u32;
    let mut v316: u32 = v313.wrapping_add(2074162548u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u64 = v297
        .wrapping_add(4491 as u64);
    let mut v319: u64 = prefix_read_sized::<1>(ctx, v318);
    let mut v320: u32 = v319 as u32;
    let mut v321: u32 = v320 & 255u32;
    let mut v322: u32 = v321 ^ 50u32;
    let mut v323: u32 = v321 << 1 as u64;
    let mut v324: u32 = v323 & 266u32;
    let mut v325: u32 = v322.wrapping_sub(v324);
    let mut v326: u32 = v325 << 8 as u64;
    let mut v327: u32 = v312.wrapping_add(1219100672u32);
    let mut v328: u32 = v327 ^ 1219100672u32;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 1110441984u32;
    let mut v331: u32 = v328.wrapping_add(555277850u32);
    let mut v332: u32 = v331.wrapping_sub(v330);
    let mut v333: u32 = v326.wrapping_add(3366159616u32);
    let mut v334: u32 = v333 ^ 3366159616u32;
    let mut v335: u32 = v334 & 2044189952u32;
    let mut v336: u64 = v335 as u64;
    let mut v337: u32 = v334.wrapping_add(2043141470u32);
    let mut v338: u32 = v335 << 1 as u64;
    let mut v339: u32 = v337.wrapping_sub(v338);
    let mut v340: u32 = v332 ^ 555277850u32;
    let mut v341: u32 = v339 ^ 2043141470u32;
    let mut v342: u32 = v341 | v340;
    let mut v343: u32 = v342 << 1 as u64;
    let mut v344: u32 = v343 & 354966630u32;
    let mut v345: u32 = v342.wrapping_add(1251225139u32);
    let mut v346: u32 = v345.wrapping_sub(v344);
    let mut v347: u32 = v295 ^ 50u32;
    let mut v348: u32 = v346 ^ 1251225139u32;
    let mut v349: u32 = v348 | v347;
    let mut v350: u32 = v349 << 1 as u64;
    let mut v351: u32 = v350 & 13331298u32;
    let mut v352: u32 = v349.wrapping_sub(v351);
    let mut v353: u32 = v352 << 8 as u64;
    let mut v354: u32 = v353.wrapping_add(3853889792u32);
    let mut v355: u32 = v354 ^ 3853889792u32;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 2364616192u32;
    let mut v358: u32 = v355.wrapping_add(1182308345u32);
    let mut v359: u32 = v358.wrapping_sub(v357);
    let mut v360: u32 = v359 ^ 1182308345u32;
    let mut v361: u32 = v317 ^ 2074162548u32;
    let mut v362: u32 = v360 | v361;
    let mut v363: u64 = v362 as u64;
    let mut v364: u32 = v362 << 1 as u64;
    let mut v365: u64 = v364 as u64;
    let mut v366: u64 = v9
        .wrapping_add(18446744073709551368 as u64);
    let mut v367: u64 = prefix_read_sized::<8>(ctx, v366);
    let mut v368: u64 = v367
        .wrapping_add(3429 as u64);
    let mut v369: u64 = prefix_read_sized::<1>(ctx, v368);
    let mut v370: u32 = v369 as u32;
    let mut v371: u32 = v370 & 255u32;
    let mut v372: u32 = v371 ^ 50u32;
    let mut v373: u32 = v372 << 1 as u64;
    let mut v374: u32 = v373 & 180u32;
    let mut v375: u32 = v372.wrapping_add(1768934490u32);
    let mut v376: u32 = v375.wrapping_sub(v374);
    let mut v377: u64 = v303
        .wrapping_add(5265 as u64);
    let mut v378: u64 = prefix_read_sized::<1>(ctx, v377);
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = v379 & 255u32;
    let mut v381: u32 = v380 ^ 50u32;
    let mut v382: u32 = v381 << 1 as u64;
    let mut v383: u32 = v382 & 472u32;
    let mut v384: u32 = v381.wrapping_sub(v383);
    let mut v385: u32 = v384 << 16 as u64;
    let mut v386: u64 = v9
        .wrapping_add(18446744073709551384 as u64);
    let mut v387: u64 = prefix_read_sized::<8>(ctx, v386);
    let mut v388: u64 = v387
        .wrapping_add(4734 as u64);
    let mut v389: u64 = prefix_read_sized::<1>(ctx, v388);
    let mut v390: u32 = v389 as u32;
    let mut v391: u32 = v390 & 255u32;
    let mut v392: u32 = v391 ^ 50u32;
    let mut v393: u32 = v392 << 1 as u64;
    let mut v394: u32 = v393 & 430u32;
    let mut v395: u32 = v392.wrapping_sub(v394);
    let mut v396: u32 = v395 << 8 as u64;
    let mut v397: u32 = v385.wrapping_add(3253469184u32);
    let mut v398: u32 = v397 ^ 3253469184u32;
    let mut v399: u32 = v398 << 1 as u64;
    let mut v400: u32 = v399 & 231735296u32;
    let mut v401: u32 = v398.wrapping_add(1189647304u32);
    let mut v402: u32 = v401.wrapping_sub(v400);
    let mut v403: u32 = v396.wrapping_add(3029587712u32);
    let mut v404: u32 = v403 ^ 3029587712u32;
    let mut v405: u32 = v404 << 1 as u64;
    let mut v406: u32 = v405 & 1137656320u32;
    let mut v407: u32 = v404.wrapping_add(568828236u32);
    let mut v408: u32 = v407.wrapping_sub(v406);
    let mut v409: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    let mut v410: u64 = prefix_read_sized::<8>(ctx, v409);
    let mut v411: u64 = v410
        .wrapping_add(6122 as u64);
    let mut v412: u64 = prefix_read_sized::<1>(ctx, v411);
    let mut v413: u64 = v412 & (255 as u64);
    let mut v414: u32 = v402 ^ 1189647304u32;
    let mut v415: u32 = v408 ^ 568828236u32;
    let mut v416: u32 = v415 | v414;
    let mut v417: u64 = v416 as u64;
    let mut v418: u32 = v416 << 1 as u64;
    let mut v419: u32 = v418 & 2126406616u32;
    let mut v420: u32 = v416.wrapping_add(1063203308u32);
    let mut v421: u32 = v420.wrapping_sub(v419);
    let mut v422: u32 = v421 ^ 1063203308u32;
    let mut v423: u32 = v376 ^ 1768934490u32;
    let mut v424: u32 = v422 | v423;
    let mut v425: u32 = v424 << 1 as u64;
    let mut v426: u32 = v425 & 11176646u32;
    let mut v427: u32 = v424.wrapping_sub(v426);
    let mut v428: u32 = v427 << 8 as u64;
    let mut v429: u32 = v428.wrapping_add(1430610688u32);
    let mut v430: u32 = v429 ^ 1430610688u32;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 1542287872u32;
    let mut v433: u32 = v430.wrapping_add(771144125u32);
    let mut v434: u32 = v433.wrapping_sub(v432);
    let mut v435: u64 = v413 ^ (50 as u64);
    let mut v436: u64 = v435 << 1 as u64;
    let mut v437: u64 = v436 & (460 as u64);
    let mut v438: u64 = (0 as u64)
        .wrapping_sub(v437);
    let mut v439: u64 = v438 & (4294967292 as u64);
    let mut v440: u64 = v435.wrapping_sub(v437);
    let mut v441: u32 = v440 as u32;
    let mut v442: u32 = v441.wrapping_add(773193702u32);
    let mut v443: u32 = v434 ^ 771144125u32;
    let mut v444: u32 = v442 ^ 773193702u32;
    let mut v445: u32 = v443 | v444;
    let mut v446: u64 = v445 as u64;
    let mut v447: u32 = v445 << 1 as u64;
    let mut v448: u64 = v447 as u64;
    prefix_write_sized::<4>(ctx, v215, v448);
    let mut v450: u64 = v13 << 32 as u64;
    let mut v451: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v452: u64 = (v450 as i64 >> 30 as u64)
        as u64;
    let mut v453: u64 = v452.wrapping_add(v451);
    let mut v454: u64 = prefix_read_sized::<4>(ctx, v453);
    let mut v455: u64 = v454 << 32 as u64;
    let mut v456: u64 = (v455 as i64 >> 32 as u64)
        as u64;
    let mut v457: u64 = p1
        .wrapping_add(3087142 as u64);
    let mut v458: u64 = v456.wrapping_add(v457);
    let mut v459: u8 = ((v458 < v457) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v460: u64 = (18446744073706464473 as u64)
        .wrapping_sub(p1);
    let mut v461: u64 = v460 ^ v456;
    let mut v462: u64 = v458 ^ v457;
    let mut v463: u64 = v462 & v461;
    let mut v464: u8 = ((v458 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v465: u8 = v458 as u8;
    let mut v466: u8 = (v465 as u64 >> 4 as u64)
        as u8;
    let mut v467: u8 = v466 ^ v465;
    let mut v468: u8 = (v467 as u64 >> 2 as u64)
        as u8;
    let mut v469: u8 = v468 ^ v467;
    let mut v470: u8 = (v469 as u64 >> 1 as u64)
        as u8;
    let mut v471: u8 = v470 ^ v469;
    let mut v472: u64 = p1
        .wrapping_add(3088560 as u64);
    let mut v473: u64 = v458.wrapping_sub(p1);
    *p0 = 107569773 as u64;
    *v0 = v336;
    *v2 = v410;
    *v3 = v439;
    *v5 = v458;
    *v7 = v417;
    *v8 = v9;
    *v10 = v11;
    *v12 = v472;
    *v14 = v193;
    *v15 = v451;
    *v16 = v363;
    *v17 = v289;
    *v18 = v365;
    *v20 = v446;
    *v21 = v287;
    let mut v490: u8 = v471 << 2 as u64;
    let mut v491: u8 = v490 & 4u8;
    let mut v492: u8 = v459;
    let mut v493: u8 = v491 | v492;
    let mut v494: u8 = v493 ^ 4u8;
    let mut v495: u64 = v494 as u64;
    let mut v496: u64 = (if v464 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v497: u64 = v458 >> 56 as u64;
    let mut v498: u64 = v497 & (128 as u64);
    let mut v499: u64 = v463 >> 52 as u64;
    let mut v500: u64 = v499 & (2048 as u64);
    let mut v501: u64 = v498 | v496;
    let mut v502: u64 = v501 | v500;
    let mut v503: u64 = v502 | v495;
    *v22 = v503;
    *v23 = 2245 as u64;
    return v473;
}
pub(crate) unsafe fn temari_spc_key_setup_2f20b0(ctx: *mut super::prefix_context, 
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
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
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
    let mut v21: u32 = v0 as u32;
    let mut v22: u32 = v21.wrapping_mul(6419u32);
    let mut v23: u32 = v22.wrapping_add(1035577767u32);
    let mut v24: u64 = v23 as u64;
    let mut v25: u64 = v24
        .wrapping_mul(125400505 as u64);
    let mut v26: u64 = v25 >> 40 as u64;
    let mut v27: u32 = v26 as u32;
    let mut v28: u32 = v27.wrapping_mul(4294958528u32);
    let mut v29: u32 = v23.wrapping_add(v28);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v2
        .wrapping_add(18446744073709551096 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v30 << 2 as u64;
    let mut v34: u64 = v32.wrapping_add(v33);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u32 = v22.wrapping_add(1024036405u32);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v38
        .wrapping_mul(125400505 as u64);
    let mut v40: u64 = v39 >> 40 as u64;
    let mut v41: u32 = v40 as u32;
    let mut v42: u32 = v41.wrapping_mul(4294958528u32);
    let mut v43: u32 = v37.wrapping_add(v42);
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v44 << 2 as u64;
    let mut v46: u64 = v32.wrapping_add(v45);
    prefix_write_sized::<4>(ctx, v46, v36);
    let mut v48: u64 = v0 & (4294967295 as u64);
    let mut v49: u8 = ((v48 == (107570028 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u64 = v0.wrapping_add(1 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v8 & (4294967295 as u64);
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
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: u64 = (if v49 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v61: u64 = v8.wrapping_add(v60);
    let mut v62: u64 = v61 & (4294967295 as u64);
    let mut v63: u64 = v49 as u64;
    let mut v64: u64 = v8.wrapping_add(v63);
    let mut v65: u64 = v64 << 32 as u64;
    let mut v66: u64 = (v65 as i64 >> 30 as u64)
        as u64;
    let mut v67: u64 = v66.wrapping_add(v10);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 << 32 as u64;
    let mut v70: u64 = (v69 as i64 >> 32 as u64)
        as u64;
    let mut v71: u64 = v70.wrapping_add(v6);
    let mut v72: u8 = ((v71 < v70) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v73: u64 = v6 ^ v70;
    let mut v74: u64 = v73
        ^ (18446744073709551615 as u64);
    let mut v75: u64 = v71 ^ v70;
    let mut v76: u64 = v75 & v74;
    let mut v77: u8 = ((v71 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v78: u8 = v71 as u8;
    let mut v79: u8 = (v78 as u64 >> 4 as u64) as u8;
    let mut v80: u8 = v79 ^ v78;
    let mut v81: u8 = (v80 as u64 >> 2 as u64) as u8;
    let mut v82: u8 = v81 ^ v80;
    let mut v83: u8 = (v82 as u64 >> 1 as u64) as u8;
    let mut v84: u8 = v83 ^ v82;
    *p0 = v51;
    *v59 = v32;
    *v58 = v44;
    *v57 = v71;
    *v56 = v52;
    *v55 = v36;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v62;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    let mut v101: u8 = v84 << 2 as u64;
    let mut v102: u8 = v101 & 4u8;
    let mut v103: u8 = v72;
    let mut v104: u8 = v102 | v103;
    let mut v105: u8 = v104 ^ 4u8;
    let mut v106: u64 = v105 as u64;
    let mut v107: u64 = (if v77 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v108: u64 = v71 >> 56 as u64;
    let mut v109: u64 = v108 & (128 as u64);
    let mut v110: u64 = v76 >> 52 as u64;
    let mut v111: u64 = v110 & (2048 as u64);
    let mut v112: u64 = v109 | v107;
    let mut v113: u64 = v112 | v111;
    let mut v114: u64 = v113 | v106;
    *v54 = v114;
    *v53 = 2245 as u64;
    let mut v117: u64 = v71.wrapping_sub(p1);
    return v117;
}
pub(crate) unsafe fn temari_spc_key_setup_2f212c(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v28
        .wrapping_add(922389623 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709541616 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v20
        .wrapping_add(102730702 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709541456 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v26
        .wrapping_add(1302414562 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709541512 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v22 & (1844779246 as u64);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<4>(ctx, v44, v43);
    let mut v46: u64 = v24 & (205461404 as u64);
    let mut v47: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<4>(ctx, v47, v46);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 & (2604829124 as u64);
    prefix_write_sized::<4>(ctx, v49, v51);
    let mut v53: u64 = v16 << 32 as u64;
    let mut v54: u64 = v16.wrapping_add(1 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u64 = (v53 as i64 >> 30 as u64)
        as u64;
    let mut v57: u64 = v56.wrapping_add(v18);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 << 32 as u64;
    let mut v60: u64 = (v59 as i64 >> 32 as u64)
        as u64;
    let mut v61: u64 = p1
        .wrapping_add(3088684 as u64);
    let mut v62: u64 = v60.wrapping_add(v61);
    let mut v63: u8 = ((v62 < v61) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v64: u64 = (18446744073706462931 as u64)
        .wrapping_sub(p1);
    let mut v65: u64 = v64 ^ v60;
    let mut v66: u64 = v62 ^ v61;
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
    let mut v76: u64 = p1
        .wrapping_add(3088816 as u64);
    let mut v77: u64 = v62.wrapping_sub(p1);
    *p0 = v60;
    *v0 = v1;
    *v2 = v3;
    *v4 = v62;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v55;
    *v17 = v18;
    *v19 = v76;
    *v21 = 1811086635 as u64;
    *v23 = v46;
    *v25 = 2859588109 as u64;
    *v27 = v32;
    let mut v94: u8 = v75 << 2 as u64;
    let mut v95: u8 = v94 & 4u8;
    let mut v96: u8 = v63;
    let mut v97: u8 = v95 | v96;
    let mut v98: u8 = v97 ^ 4u8;
    let mut v99: u64 = v98 as u64;
    let mut v100: u64 = (if v68 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v101: u64 = v62 >> 56 as u64;
    let mut v102: u64 = v101 & (128 as u64);
    let mut v103: u64 = v67 >> 52 as u64;
    let mut v104: u64 = v103 & (2048 as u64);
    let mut v105: u64 = v102 | v100;
    let mut v106: u64 = v105 | v104;
    let mut v107: u64 = v106 | v99;
    *v29 = v107;
    *v30 = 2245 as u64;
    return v77;
}
pub(crate) unsafe fn temari_spc_key_setup_2f21b0(ctx: *mut super::prefix_context, 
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: u32 = v9 as u32;
    let mut v13: u32 = v12.wrapping_mul(5621u32);
    let mut v14: u32 = v13.wrapping_add(3275677341u32);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v11.wrapping_mul(v15);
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
    let mut v27: u64 = v26 ^ (2012610025 as u64);
    let mut v28: u64 = v25 << 1 as u64;
    let mut v29: u64 = v28 & (438 as u64);
    let mut v30: u64 = v29 ^ (36 as u64);
    let mut v31: u64 = v30.wrapping_add(v27);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(6419u32);
    let mut v34: u32 = v33.wrapping_add(350888810u32);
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
    let mut v51: u32 = v48 ^ 126u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 492u32;
    let mut v54: u32 = v51.wrapping_add(1064454902u32);
    let mut v55: u32 = v54.wrapping_sub(v53);
    let mut v56: u32 = v55 ^ 3742499580u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 1086361636u32;
    let mut v59: u32 = v56.wrapping_add(2809191442u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v60 ^ 1192268882u32;
    let mut v62: u32 = v61.wrapping_mul(5621u32);
    let mut v63: u32 = (v47 as u64 >> 16 as u64)
        as u32;
    let mut v64: u32 = v63 & 255u32;
    let mut v65: u32 = v64 ^ 226u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v61.wrapping_mul(11242u32);
    let mut v68: u32 = v66 & 286u32;
    let mut v69: u32 = v65.wrapping_add(128644751u32);
    let mut v70: u32 = v69.wrapping_sub(v68);
    let mut v71: u32 = v62 ^ 2146656999u32;
    let mut v72: u32 = v70 ^ 65655431u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 8784144u32;
    let mut v75: u32 = v67 & 2145830350u32;
    let mut v76: u32 = v72.wrapping_add(995073160u32);
    let mut v77: u32 = v76.wrapping_sub(v74);
    let mut v78: u32 = v77 ^ 1057798285u32;
    let mut v79: u32 = v75.wrapping_add(2180338755u32);
    let mut v80: u32 = v79.wrapping_add(v71);
    let mut v81: u32 = v78.wrapping_mul(5621u32);
    let mut v82: u32 = v81 ^ 3892284671u32;
    let mut v83: u32 = v78.wrapping_mul(11242u32);
    let mut v84: u32 = v83 & 1342118398u32;
    let mut v85: u32 = v50 ^ 250u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u64 = v80 as u64;
    let mut v88: u64 = v11.wrapping_mul(v87);
    let mut v89: u32 = v86 & 432u32;
    let mut v90: u32 = v85.wrapping_add(738707416u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u32 = v82.wrapping_add(434711083u32);
    let mut v93: u32 = v92.wrapping_add(v84);
    let mut v94: u32 = v91 ^ 1145300728u32;
    let mut v95: u32 = v94 << 1 as u64;
    let mut v96: u32 = v95 & 2002u32;
    let mut v97: u64 = v93 as u64;
    let mut v98: u64 = v11.wrapping_mul(v97);
    let mut v99: u32 = v94.wrapping_add(61866985u32);
    let mut v100: u32 = v99.wrapping_sub(v96);
    let mut v101: u32 = v100 ^ 1811161836u32;
    let mut v102: u64 = v88 >> 44 as u64;
    let mut v103: u32 = v101.wrapping_mul(5621u32);
    let mut v104: u32 = v103 ^ 4294438783u32;
    let mut v105: u32 = v101.wrapping_mul(11242u32);
    let mut v106: u32 = v102 as u32;
    let mut v107: u32 = v106.wrapping_mul(4294961144u32);
    let mut v108: u32 = v105 & 2146426622u32;
    let mut v109: u32 = v108.wrapping_add(32556971u32);
    let mut v110: u32 = v109.wrapping_add(v104);
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = v11.wrapping_mul(v111);
    let mut v113: u64 = v98 >> 44 as u64;
    let mut v114: u64 = v112 >> 44 as u64;
    let mut v115: u32 = v114 as u32;
    let mut v116: u32 = v115.wrapping_mul(6152u32);
    let mut v117: u32 = v113 as u32;
    let mut v118: u32 = v117.wrapping_mul(4294961144u32);
    let mut v119: u32 = (v47 as u64 >> 24 as u64)
        as u32;
    let mut v120: u32 = v119 ^ 77u32;
    let mut v121: u32 = v120.wrapping_mul(5621u32);
    let mut v122: u32 = v121 ^ 2145000303u32;
    let mut v123: u32 = v120.wrapping_mul(11242u32);
    let mut v124: u32 = v107.wrapping_add(v80);
    let mut v125: u64 = v124 as u64;
    let mut v126: u32 = v123 & 3421918u32;
    let mut v127: u32 = v126.wrapping_add(2181995451u32);
    let mut v128: u32 = v127.wrapping_add(v122);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v11.wrapping_mul(v129);
    let mut v131: u32 = v118.wrapping_add(v93);
    let mut v132: u64 = v131 as u64;
    let mut v133: u64 = v130 >> 44 as u64;
    let mut v134: u32 = v133 as u32;
    let mut v135: u32 = v134.wrapping_mul(4294961144u32);
    let mut v136: u32 = v135.wrapping_add(v128);
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = v21.wrapping_add(v132);
    let mut v139: u64 = prefix_read_sized::<1>(ctx, v138);
    let mut v140: u64 = v21.wrapping_add(v137);
    let mut v141: u64 = prefix_read_sized::<1>(ctx, v140);
    let mut v142: u32 = v110.wrapping_sub(v116);
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = v21.wrapping_add(v143);
    let mut v145: u64 = prefix_read_sized::<1>(ctx, v144);
    let mut v146: u64 = v21.wrapping_add(v125);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u32 = v147 as u32;
    let mut v149: u32 = v148 & 255u32;
    let mut v150: u32 = v149 ^ 50u32;
    let mut v151: u32 = v150 << 1 as u64;
    let mut v152: u32 = v151 & 420u32;
    let mut v153: u32 = 0u32.wrapping_sub(v152);
    let mut v154: u32 = v150.wrapping_add(2064413394u32);
    let mut v155: u32 = v154.wrapping_sub(v152);
    let mut v156: u32 = v155 ^ 2064413394u32;
    let mut v157: u32 = v145 as u32;
    let mut v158: u32 = v157 & 255u32;
    let mut v159: u32 = v158 ^ 50u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 104u32;
    let mut v162: u32 = v159.wrapping_add(1874899508u32);
    let mut v163: u32 = v162.wrapping_sub(v161);
    let mut v164: u32 = v163 ^ 1874899508u32;
    let mut v165: u32 = v139 as u32;
    let mut v166: u32 = v165 & 255u32;
    let mut v167: u32 = v166 ^ 50u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 246u32;
    let mut v170: u32 = v167.wrapping_sub(v169);
    let mut v171: u32 = v170 << 8 as u64;
    let mut v172: u32 = v171.wrapping_add(2667477760u32);
    let mut v173: u32 = v172 ^ 2667477760u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174 & 1513422336u32;
    let mut v176: u32 = v173.wrapping_add(756711184u32);
    let mut v177: u32 = v176.wrapping_sub(v175);
    let mut v178: u32 = v177 ^ 756711184u32;
    let mut v179: u32 = v141 as u32;
    let mut v180: u32 = v179 & 255u32;
    let mut v181: u32 = v180 ^ 50u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 170u32;
    let mut v184: u32 = v181.wrapping_sub(v183);
    let mut v185: u32 = v184 << 16 as u64;
    let mut v186: u32 = v185.wrapping_add(2857697280u32);
    let mut v187: u32 = v186 ^ 2857697280u32;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 629800960u32;
    let mut v190: u32 = v187.wrapping_add(1388659672u32);
    let mut v191: u32 = v190.wrapping_sub(v189);
    let mut v192: u32 = v191 ^ 1388659672u32;
    let mut v193: u32 = v192 | v178;
    let mut v194: u32 = v193 << 1 as u64;
    let mut v195: u32 = v194 & 850030872u32;
    let mut v196: u32 = v193.wrapping_add(425015436u32);
    let mut v197: u32 = v196.wrapping_sub(v195);
    let mut v198: u32 = v197 ^ 425015436u32;
    let mut v199: u32 = v198 | v164;
    let mut v200: u32 = v199 << 1 as u64;
    let mut v201: u32 = v200 & 7116462u32;
    let mut v202: u32 = v199.wrapping_sub(v201);
    let mut v203: u32 = v202 << 8 as u64;
    let mut v204: u32 = v203.wrapping_add(910907136u32);
    let mut v205: u32 = v204 ^ 910907136u32;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 851204096u32;
    let mut v208: u32 = v205.wrapping_add(425602214u32);
    let mut v209: u32 = v208.wrapping_sub(v207);
    let mut v210: u32 = v209 ^ 425602214u32;
    let mut v211: u32 = v210 | v156;
    let mut v212: u32 = v211.wrapping_add(1307565876u32);
    let mut v213: u32 = v211 << 1 as u64;
    let mut v214: u32 = v213 & 2615131752u32;
    let mut v215: u32 = v212.wrapping_sub(v214);
    let mut v216: u64 = v215 as u64;
    let mut v217: u64 = v9 & (4294967295 as u64);
    let mut v218: u8 = ((v217 == (1811086890 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v219: u64 = v9.wrapping_add(1 as u64);
    let mut v220: u32 = v12.wrapping_mul(6419u32);
    let mut v221: u32 = v220.wrapping_add(1147576205u32);
    let mut v222: u64 = v221 as u64;
    let mut v223: u64 = v222
        .wrapping_mul(125400505 as u64);
    let mut v224: u64 = v223 >> 40 as u64;
    let mut v225: u32 = v224 as u32;
    let mut v226: u32 = v225.wrapping_mul(4294958528u32);
    let mut v227: u32 = v226.wrapping_add(v221);
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = v153 as u64;
    let mut v230: u64 = v219 & (4294967295 as u64);
    let mut v231: u64 = v116 as u64;
    let mut v232: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v233: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v234: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v235: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v236: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v237: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v238: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v239: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v240: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v241: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v242: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v243: u32 = (if v218 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v244: u64 = v243 as u64;
    let mut v245: u32 = v218 as u32;
    let mut v246: u32 = v5 as u32;
    let mut v247: u32 = v245.wrapping_add(v246);
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = v228 << 2 as u64;
    let mut v250: u64 = v249.wrapping_add(v41);
    prefix_write_sized::<4>(ctx, v250, v216);
    let mut v252: u64 = v247 as i32 as u64;
    let mut v253: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v254: u64 = v252 << 2 as u64;
    let mut v255: u64 = v254.wrapping_add(v253);
    let mut v256: u64 = prefix_read_sized::<4>(ctx, v255);
    let mut v257: u64 = v256 << 32 as u64;
    let mut v258: u64 = (v257 as i64 >> 32 as u64)
        as u64;
    let mut v259: u64 = v258.wrapping_add(v7);
    let mut v260: u32 = v246.wrapping_sub(v243);
    let mut v261: u8 = ((v243 > v246) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v262: u32 = v260 ^ 4294967295u32;
    let mut v263: u32 = v262 & v246;
    let mut v264: u8 = ((v243 == v246) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v265: u8 = v260 as u8;
    let mut v266: u8 = (v265 as u64 >> 4 as u64)
        as u8;
    let mut v267: u8 = v266 ^ v265;
    let mut v268: u8 = (v267 as u64 >> 2 as u64)
        as u8;
    let mut v269: u8 = v268 ^ v267;
    let mut v270: u8 = (v269 as u64 >> 1 as u64)
        as u8;
    let mut v271: u8 = v270 ^ v269;
    let mut v272: u64 = v260 as u64;
    *p0 = v259;
    *v242 = v229;
    *v241 = v253;
    *v240 = v244;
    *v239 = v248;
    *v238 = v230;
    *v0 = v1;
    *v2 = v3;
    *v237 = v21;
    *v4 = v272;
    *v236 = v231;
    *v6 = v7;
    *v8 = v230;
    *v235 = v132;
    *v10 = v11;
    *v234 = v41;
    let mut v289: u8 = v271 << 2 as u64;
    let mut v290: u8 = v289 & 4u8;
    let mut v291: u8 = v261;
    let mut v292: u8 = v290 | v291;
    let mut v293: u8 = v292 ^ 4u8;
    let mut v294: u64 = v293 as u64;
    let mut v295: u64 = (if v264 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v296: u32 = (v260 as u64 >> 24 as u64)
        as u32;
    let mut v297: u32 = v296 & 128u32;
    let mut v298: u64 = v297 as u64;
    let mut v299: u32 = (v263 as u64 >> 20 as u64)
        as u32;
    let mut v300: u32 = v299 & 2048u32;
    let mut v301: u64 = v300 as u64;
    let mut v302: u64 = v295 | v298;
    let mut v303: u64 = v302 | v301;
    let mut v304: u64 = v303 | v294;
    *v233 = v304;
    *v232 = 2245 as u64;
    let mut v307: u64 = v259.wrapping_sub(p1);
    return v307;
}
pub(crate) unsafe fn temari_spc_key_setup_2f24f6(ctx: *mut super::prefix_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u64 = v11.wrapping_add(1 as u64);
    let mut v24: u64 = v23 & (4294967295 as u64);
    let mut v25: u64 = v6
        .wrapping_add(18446744073709541616 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v6
        .wrapping_add(18446744073709541456 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v32.wrapping_sub(v34);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v36);
    let mut v38: u64 = v6
        .wrapping_add(18446744073709541512 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v39.wrapping_sub(v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v43);
    let mut v45: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(774 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u32 = v48 as u32;
    let mut v50: u32 = v49 & 255u32;
    let mut v51: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52
        .wrapping_add(1343 as u64);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55 & 255u32;
    let mut v57: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(1859 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u32 = v60 as u32;
    let mut v62: u32 = v61 & 255u32;
    let mut v63: u32 = v62 ^ 50u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 398u32;
    let mut v66: u32 = v63.wrapping_sub(v65);
    let mut v67: u32 = v66 << 16 as u64;
    let mut v68: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(4643 as u64);
    let mut v71: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v72: u64 = v71 & (255 as u64);
    let mut v73: u32 = v56 ^ 50u32;
    let mut v74: u32 = v73 << 1 as u64;
    let mut v75: u32 = v74 & 328u32;
    let mut v76: u32 = v73.wrapping_sub(v75);
    let mut v77: u32 = v76 << 8 as u64;
    let mut v78: u32 = v67.wrapping_add(247922688u32);
    let mut v79: u32 = v78 ^ 247922688u32;
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v80 & 767295488u32;
    let mut v82: u32 = v79.wrapping_add(383664510u32);
    let mut v83: u32 = v82.wrapping_sub(v81);
    let mut v84: u32 = v77.wrapping_add(142058496u32);
    let mut v85: u32 = v84 ^ 142058496u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 372270080u32;
    let mut v88: u32 = v85.wrapping_add(1259876962u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v83 ^ 383664510u32;
    let mut v91: u32 = v89 ^ 1259876962u32;
    let mut v92: u32 = v90 | v91;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 1379068268u32;
    let mut v95: u32 = v92.wrapping_add(689534134u32);
    let mut v96: u32 = v95.wrapping_sub(v94);
    let mut v97: u32 = v50 ^ 50u32;
    let mut v98: u32 = v97 << 1 as u64;
    let mut v99: u32 = v98 & 328u32;
    let mut v100: u32 = 0u32.wrapping_sub(v99);
    let mut v101: u64 = v100 as u64;
    let mut v102: u32 = v97.wrapping_add(2065658788u32);
    let mut v103: u32 = v102.wrapping_sub(v99);
    let mut v104: u32 = v96 ^ 689534134u32;
    let mut v105: u32 = v103 ^ 2065658788u32;
    let mut v106: u32 = v104 | v105;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 4349484u32;
    let mut v109: u32 = v106.wrapping_sub(v108);
    let mut v110: u32 = v109 << 8 as u64;
    let mut v111: u32 = v110.wrapping_add(556733952u32);
    let mut v112: u32 = v111 ^ 556733952u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 1141089792u32;
    let mut v115: u32 = v112.wrapping_add(570545151u32);
    let mut v116: u32 = v115.wrapping_sub(v114);
    let mut v117: u64 = v72 ^ (50 as u64);
    let mut v118: u64 = v117 << 1 as u64;
    let mut v119: u64 = v118 & (62 as u64);
    let mut v120: u64 = (0 as u64)
        .wrapping_sub(v119);
    let mut v121: u64 = v120 & (4294967294 as u64);
    let mut v122: u64 = v117.wrapping_sub(v119);
    let mut v123: u32 = v122 as u32;
    let mut v124: u32 = v123.wrapping_add(146222879u32);
    let mut v125: u32 = v116 ^ 570545151u32;
    let mut v126: u32 = v124 ^ 146222879u32;
    let mut v127: u32 = v125 | v126;
    let mut v128: u64 = v127 as u64;
    let mut v129: u32 = v127 << 1 as u64;
    let mut v130: u64 = v129 as u64;
    let mut v131: u64 = v11 << 32 as u64;
    let mut v132: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v133: u64 = (v131 as i64 >> 30 as u64)
        as u64;
    let mut v134: u64 = v133.wrapping_add(v132);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v135 << 32 as u64;
    let mut v137: u64 = (v136 as i64 >> 32 as u64)
        as u64;
    let mut v138: u64 = p1
        .wrapping_add(3089654 as u64);
    let mut v139: u64 = v137.wrapping_add(v138);
    let mut v140: u8 = ((v139 < v138) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v141: u64 = (18446744073706461961 as u64)
        .wrapping_sub(p1);
    let mut v142: u64 = v141 ^ v137;
    let mut v143: u64 = v139 ^ v138;
    let mut v144: u64 = v143 & v142;
    let mut v145: u8 = ((v139 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v146: u8 = v139 as u8;
    let mut v147: u8 = (v146 as u64 >> 4 as u64)
        as u8;
    let mut v148: u8 = v147 ^ v146;
    let mut v149: u8 = (v148 as u64 >> 2 as u64)
        as u8;
    let mut v150: u8 = v149 ^ v148;
    let mut v151: u8 = (v150 as u64 >> 1 as u64)
        as u8;
    let mut v152: u8 = v151 ^ v150;
    let mut v153: u64 = p1
        .wrapping_add(3090064 as u64);
    let mut v154: u64 = v139.wrapping_sub(p1);
    *p0 = v132;
    *v0 = v24;
    *v1 = 464563593 as u64;
    *v2 = v121;
    *v3 = v101;
    *v4 = v139;
    *v5 = v6;
    *v7 = v8;
    *v9 = v130;
    *v10 = 2859588109 as u64;
    *v12 = v153;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v128;
    *v20 = v30;
    let mut v171: u8 = v152 << 2 as u64;
    let mut v172: u8 = v171 & 4u8;
    let mut v173: u8 = v140;
    let mut v174: u8 = v172 | v173;
    let mut v175: u8 = v174 ^ 4u8;
    let mut v176: u64 = v175 as u64;
    let mut v177: u64 = (if v145 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v178: u64 = v139 >> 56 as u64;
    let mut v179: u64 = v178 & (128 as u64);
    let mut v180: u64 = v144 >> 52 as u64;
    let mut v181: u64 = v180 & (2048 as u64);
    let mut v182: u64 = v179 | v177;
    let mut v183: u64 = v182 | v181;
    let mut v184: u64 = v183 | v176;
    *v21 = v184;
    *v22 = 2245 as u64;
    return v154;
}
pub(crate) unsafe fn temari_spc_key_setup_2f2690(ctx: *mut super::prefix_context, 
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
    let mut v22: u32 = v3 as u32;
    let mut v23: u32 = v22.wrapping_mul(5621u32);
    let mut v24: u32 = v23.wrapping_add(61683359u32);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v11.wrapping_mul(v25);
    let mut v27: u64 = v26 >> 44 as u64;
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28.wrapping_mul(4294961144u32);
    let mut v30: u32 = v29.wrapping_add(v24);
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33.wrapping_add(v31);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 & (255 as u64);
    let mut v37: u64 = v36 ^ (963625960 as u64);
    let mut v38: u64 = v35 << 1 as u64;
    let mut v39: u64 = v38 & (436 as u64);
    let mut v40: u64 = v39 ^ (36 as u64);
    let mut v41: u64 = v40.wrapping_add(v37);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42.wrapping_mul(6419u32);
    let mut v44: u32 = v43.wrapping_add(3536219109u32);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v45
        .wrapping_mul(125400505 as u64);
    let mut v47: u64 = v46 >> 40 as u64;
    let mut v48: u32 = v47 as u32;
    let mut v49: u32 = v48.wrapping_mul(4294958528u32);
    let mut v50: u32 = v49.wrapping_add(v44);
    let mut v51: u64 = v50 as u64;
    let mut v52: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v51 << 2 as u64;
    let mut v55: u64 = v54.wrapping_add(v53);
    let mut v56: u64 = prefix_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v3 & (4294967295 as u64);
    let mut v58: u8 = ((v57 == (464563720 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u64 = v3.wrapping_add(1 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    let mut v61: u64 = v56 & (255 as u64);
    let mut v62: u64 = v61 ^ (6 as u64);
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v66: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v67: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v68: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v69: u32 = v1 as u32;
    let mut v70: u64 = v1 & (4294967295 as u64);
    let mut v71: u32 = (if v58 as i32 != 0 {
        13 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v72: u32 = v58 as u32;
    let mut v73: u32 = v72.wrapping_add(v69);
    let mut v74: u64 = v73 as u64;
    prefix_write_sized::<1>(ctx, v34, v62);
    let mut v76: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v77: u64 = v73 as i32 as u64;
    let mut v78: u64 = v77 << 2 as u64;
    let mut v79: u64 = v78.wrapping_add(v76);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 << 32 as u64;
    let mut v82: u64 = (v81 as i64 >> 32 as u64)
        as u64;
    let mut v83: u64 = v82.wrapping_add(v13);
    let mut v84: u32 = v71.wrapping_add(v69);
    let mut v85: u8 = ((v84 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v86: u32 = v69 ^ 4294967295u32;
    let mut v87: u32 = v84 & v86;
    let mut v88: u8 = ((v84 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v89: u8 = v84 as u8;
    let mut v90: u8 = (v89 as u64 >> 4 as u64) as u8;
    let mut v91: u8 = v90 ^ v89;
    let mut v92: u8 = (v91 as u64 >> 2 as u64) as u8;
    let mut v93: u8 = v92 ^ v91;
    let mut v94: u8 = (v93 as u64 >> 1 as u64) as u8;
    let mut v95: u8 = v94 ^ v93;
    let mut v96: u64 = v84 as u64;
    *p0 = v83;
    *v0 = v96;
    *v2 = v60;
    *v68 = v62;
    *v67 = v70;
    *v66 = v74;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v65 = v76;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    let mut v113: u8 = v95 << 2 as u64;
    let mut v114: u8 = v113 & 4u8;
    let mut v115: u8 = v85;
    let mut v116: u8 = v114 | v115;
    let mut v117: u8 = v116 ^ 4u8;
    let mut v118: u64 = v117 as u64;
    let mut v119: u64 = (if v88 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v120: u32 = (v84 as u64 >> 24 as u64)
        as u32;
    let mut v121: u32 = v120 & 128u32;
    let mut v122: u64 = v121 as u64;
    let mut v123: u32 = (v87 as u64 >> 20 as u64)
        as u32;
    let mut v124: u32 = v123 & 2048u32;
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = v119 | v122;
    let mut v127: u64 = v126 | v125;
    let mut v128: u64 = v127 | v118;
    *v64 = v128;
    *v63 = 2245 as u64;
    let mut v131: u64 = v83.wrapping_sub(p1);
    return v131;
}
pub(crate) unsafe fn temari_spc_key_setup_2f272c(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v9
        .wrapping_add(18446744073709541616 as u64);
    prefix_write_sized::<8>(ctx, v29, v26);
    let mut v31: u64 = v24
        .wrapping_add(880298197 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v13 & (1760596394 as u64);
    let mut v34: u64 = v1 << 32 as u64;
    let mut v35: u64 = v1
        .wrapping_add(4294967290 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = (v34 as i64 >> 30 as u64)
        as u64;
    let mut v38: u64 = v18.wrapping_add(v37);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v39 << 32 as u64;
    let mut v41: u64 = (v40 as i64 >> 32 as u64)
        as u64;
    let mut v42: u64 = p1
        .wrapping_add(3090220 as u64);
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u8 = ((v43 < v42) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v45: u64 = (18446744073706461395 as u64)
        .wrapping_sub(p1);
    let mut v46: u64 = v45 ^ v41;
    let mut v47: u64 = v43 ^ v42;
    let mut v48: u64 = v47 & v46;
    let mut v49: u8 = ((v43 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = v43 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u64 = p1
        .wrapping_add(3090288 as u64);
    let mut v58: u64 = v43.wrapping_sub(p1);
    *p0 = v41;
    *v0 = v36;
    *v2 = 1718926468 as u64;
    *v3 = v4;
    *v5 = v43;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v33;
    *v14 = v57;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v32;
    *v25 = v26;
    let mut v75: u8 = v56 << 2 as u64;
    let mut v76: u8 = v75 & 4u8;
    let mut v77: u8 = v44;
    let mut v78: u8 = v76 | v77;
    let mut v79: u8 = v78 ^ 4u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v49 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v43 >> 56 as u64;
    let mut v83: u64 = v82 & (128 as u64);
    let mut v84: u64 = v48 >> 52 as u64;
    let mut v85: u64 = v84 & (2048 as u64);
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v27 = v88;
    *v28 = 2245 as u64;
    return v58;
}
pub(crate) unsafe fn temari_spc_key_setup_2f2770(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v25.wrapping_add(18201330u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(125400505 as u64);
    let mut v29: u64 = v28 >> 40 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294958528u32);
    let mut v32: u32 = v26.wrapping_add(v31);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v33 << 2 as u64;
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u32 = v25.wrapping_add(14908383u32);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v41
        .wrapping_mul(125400505 as u64);
    let mut v43: u64 = v42 >> 40 as u64;
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44.wrapping_mul(4294958528u32);
    let mut v46: u32 = v40.wrapping_add(v45);
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v47 << 2 as u64;
    let mut v49: u64 = v35.wrapping_add(v48);
    prefix_write_sized::<4>(ctx, v49, v39);
    let mut v51: u64 = v3 & (4294967295 as u64);
    let mut v52: u8 = ((v51 == (1718926723 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v3.wrapping_add(1 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u64 = v25 as u64;
    let mut v56: u64 = v1 & (4294967295 as u64);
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: u64 = (if v52 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v1);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v52 as u64;
    let mut v66: u64 = v1.wrapping_add(v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v15.wrapping_add(v68);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v11);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v11 ^ v72;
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
    *p0 = v73;
    *v0 = v64;
    *v2 = v54;
    *v61 = v55;
    *v60 = v56;
    *v59 = v39;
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
    *v58 = v116;
    *v57 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2f27e6(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v24.wrapping_sub(v13);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709534536 as u64);
    prefix_write_sized::<8>(ctx, v31, v30);
    let mut v33: u64 = v1 << 32 as u64;
    let mut v34: u64 = v1.wrapping_add(1 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v39: u64 = v19.wrapping_add(v38);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 32 as u64)
        as u64;
    let mut v43: u64 = p1
        .wrapping_add(3090406 as u64);
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u8 = ((v44 < v43) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v46: u64 = (18446744073706461209 as u64)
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
    let mut v58: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v44.wrapping_sub(p1);
    *p0 = v42;
    *v0 = v35;
    *v2 = v44;
    *v3 = 1930437563 as u64;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v59;
    *v21 = v22;
    *v23 = v30;
    *v25 = v26;
    let mut v77: u8 = v57 << 2 as u64;
    let mut v78: u8 = v77 & 4u8;
    let mut v79: u8 = v45;
    let mut v80: u8 = v78 | v79;
    let mut v81: u8 = v80 ^ 4u8;
    let mut v82: u64 = v81 as u64;
    let mut v83: u64 = (if v50 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v84: u64 = v44 >> 56 as u64;
    let mut v85: u64 = v84 & (128 as u64);
    let mut v86: u64 = v49 >> 52 as u64;
    let mut v87: u64 = v86 & (2048 as u64);
    let mut v88: u64 = v85 | v83;
    let mut v89: u64 = v88 | v87;
    let mut v90: u64 = v89 | v82;
    *v27 = v90;
    *v28 = 2245 as u64;
    return v60;
}
pub(crate) unsafe fn temari_spc_key_setup_2f2820(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v1 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(2419009229u32);
    let mut v11: u64 = v10 as u64;
    let mut v12: u64 = v11
        .wrapping_mul(2859588109 as u64);
    let mut v13: u64 = v12 >> 44 as u64;
    let mut v14: u32 = v13 as u32;
    let mut v15: u32 = v14.wrapping_mul(4294961144u32);
    let mut v16: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u32 = v15.wrapping_add(v10);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v17.wrapping_add(v19);
    let mut v21: u64 = prefix_read_sized::<1>(ctx, v20);
    let mut v22: u64 = v21 & (255 as u64);
    let mut v23: u64 = v22 ^ (402587611 as u64);
    let mut v24: u64 = v21 << 1 as u64;
    let mut v25: u64 = v24 & (466 as u64);
    let mut v26: u64 = v25 ^ (64 as u64);
    let mut v27: u64 = v26.wrapping_add(v23);
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28.wrapping_mul(6419u32);
    let mut v30: u32 = v29.wrapping_add(1378436059u32);
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v31
        .wrapping_mul(125400505 as u64);
    let mut v33: u64 = v32 >> 40 as u64;
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34.wrapping_mul(4294958528u32);
    let mut v36: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v3
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u32 = v35.wrapping_add(v30);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v41 << 2 as u64;
    let mut v43: u64 = v42.wrapping_add(v37);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v3
        .wrapping_add(18446744073709551336 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(463 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v3
        .wrapping_add(18446744073709550744 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v3
        .wrapping_add(18446744073709551552 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(3649 as u64);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v55 & (255 as u64);
    let mut v57: u64 = v3
        .wrapping_add(18446744073709550824 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v3
        .wrapping_add(18446744073709551416 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v60
        .wrapping_add(1836 as u64);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v62 & (255 as u64);
    let mut v64: u64 = v3
        .wrapping_add(18446744073709550704 as u64);
    prefix_write_sized::<8>(ctx, v64, v63);
    let mut v66: u64 = v3
        .wrapping_add(18446744073709551496 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v67
        .wrapping_add(395 as u64);
    let mut v69: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v70: u64 = v69 & (255 as u64);
    let mut v71: u64 = v3
        .wrapping_add(18446744073709550888 as u64);
    prefix_write_sized::<8>(ctx, v71, v70);
    let mut v73: u32 = v44 as u32;
    let mut v74: u32 = (v73 as u64 >> 8 as u64)
        as u32;
    let mut v75: u32 = v74 & 255u32;
    let mut v76: u32 = v75 ^ 7u32;
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u32 = v77 & 312u32;
    let mut v79: u32 = v76.wrapping_add(10216348u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v80 ^ 406055580u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 17844928u32;
    let mut v84: u32 = v81.wrapping_add(1183819104u32);
    let mut v85: u32 = v84.wrapping_sub(v83);
    let mut v86: u32 = v73 & 255u32;
    let mut v87: u32 = v86 ^ 73u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 318u32;
    let mut v90: u32 = v87.wrapping_add(176373919u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u32 = v91 ^ 42271739u32;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 38784u32;
    let mut v95: u32 = v92.wrapping_add(1381616576u32);
    let mut v96: u32 = v95.wrapping_sub(v94);
    let mut v97: u32 = (v73 as u64 >> 16 as u64)
        as u32;
    let mut v98: u32 = v97 & 255u32;
    let mut v99: u32 = v98 ^ 19u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v96 ^ 1516210393u32;
    let mut v102: u32 = v100 & 116u32;
    let mut v103: u32 = v99.wrapping_add(1603437882u32);
    let mut v104: u32 = v103.wrapping_sub(v102);
    let mut v105: u32 = v101.wrapping_mul(5621u32);
    let mut v106: u32 = v105 ^ 3355410221u32;
    let mut v107: u32 = v101.wrapping_mul(11242u32);
    let mut v108: u32 = v107 & 2415853146u32;
    let mut v109: u32 = v108.wrapping_add(971585533u32);
    let mut v110: u32 = v109.wrapping_add(v106);
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = v111
        .wrapping_mul(2859588109 as u64);
    let mut v113: u64 = v112 >> 44 as u64;
    let mut v114: u32 = v113 as u32;
    let mut v115: u32 = v114.wrapping_mul(4294961144u32);
    let mut v116: u32 = v115.wrapping_add(v110);
    let mut v117: u64 = v116 as u64;
    let mut v118: u32 = v104 ^ 464772546u32;
    let mut v119: u32 = v118 << 1 as u64;
    let mut v120: u32 = v119 & 134364820u32;
    let mut v121: u64 = v44 >> 24 as u64;
    let mut v122: u32 = v118.wrapping_add(346013514u32);
    let mut v123: u32 = v122.wrapping_sub(v120);
    let mut v124: u32 = v123 ^ 1354688334u32;
    let mut v125: u32 = v124.wrapping_mul(5621u32);
    let mut v126: u32 = v125 ^ 2096687261u32;
    let mut v127: u32 = v124.wrapping_mul(11242u32);
    let mut v128: u32 = v127 & 2045890874u32;
    let mut v129: u32 = v126.wrapping_add(2230308493u32);
    let mut v130: u32 = v129.wrapping_add(v128);
    let mut v131: u64 = v130 as u64;
    let mut v132: u64 = v131
        .wrapping_mul(2859588109 as u64);
    let mut v133: u64 = v132 >> 44 as u64;
    let mut v134: u32 = v133 as u32;
    let mut v135: u32 = v134.wrapping_mul(4294961144u32);
    let mut v136: u32 = v135.wrapping_add(v130);
    let mut v137: u64 = v136 as u64;
    let mut v138: u64 = v121 & (255 as u64);
    let mut v139: u64 = v138 ^ (77 as u64);
    let mut v140: u64 = v139
        .wrapping_mul(5621 as u64);
    let mut v141: u64 = v139
        .wrapping_mul(11242 as u64);
    let mut v142: u64 = v140 ^ (1071759231 as u64);
    let mut v143: u64 = v141 & (229118 as u64);
    let mut v144: u64 = v143.wrapping_add(v142);
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v145.wrapping_add(3255236523u32);
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v147
        .wrapping_mul(2859588109 as u64);
    let mut v149: u32 = v85 ^ 1579658424u32;
    let mut v150: u64 = v148 >> 44 as u64;
    let mut v151: u32 = v150 as u32;
    let mut v152: u32 = v151.wrapping_mul(4294961144u32);
    let mut v153: u32 = v152.wrapping_add(v146);
    let mut v154: u64 = v153 as u64;
    let mut v155: u32 = v149.wrapping_mul(5621u32);
    let mut v156: u32 = v155 ^ 1811675004u32;
    let mut v157: u32 = v149.wrapping_mul(11242u32);
    let mut v158: u32 = v157 & 1475866360u32;
    let mut v159: u64 = v17.wrapping_add(v117);
    let mut v160: u64 = prefix_read_sized::<1>(ctx, v159);
    let mut v161: u32 = v160 as u32;
    let mut v162: u32 = v161 & 255u32;
    let mut v163: u64 = v17.wrapping_add(v137);
    let mut v164: u64 = prefix_read_sized::<1>(ctx, v163);
    let mut v165: u32 = v164 as u32;
    let mut v166: u32 = v165 & 255u32;
    let mut v167: u32 = v156.wrapping_add(2515320750u32);
    let mut v168: u32 = v167.wrapping_add(v158);
    let mut v169: u64 = v168 as u64;
    let mut v170: u64 = v169
        .wrapping_mul(2859588109 as u64);
    let mut v171: u32 = v166 ^ 50u32;
    let mut v172: u64 = v170 >> 44 as u64;
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173.wrapping_mul(4294961144u32);
    let mut v175: u32 = v174.wrapping_add(v168);
    let mut v176: u64 = v175 as u64;
    let mut v177: u32 = v171 << 1 as u64;
    let mut v178: u32 = v177 & 86u32;
    let mut v179: u64 = v17.wrapping_add(v176);
    let mut v180: u64 = prefix_read_sized::<1>(ctx, v179);
    let mut v181: u32 = v180 as u32;
    let mut v182: u32 = v181 & 255u32;
    let mut v183: u64 = v17.wrapping_add(v154);
    let mut v184: u64 = prefix_read_sized::<1>(ctx, v183);
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185 & 255u32;
    let mut v187: u32 = v171.wrapping_sub(v178);
    let mut v188: u32 = v186 ^ 50u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 300u32;
    let mut v191: u32 = v187 << 8 as u64;
    let mut v192: u32 = v188.wrapping_sub(v190);
    let mut v193: u32 = v192 << 16 as u64;
    let mut v194: u32 = v193.wrapping_add(2056650752u32);
    let mut v195: u32 = v194 ^ 2056650752u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 1413873664u32;
    let mut v198: u32 = v195.wrapping_add(706962087u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v191.wrapping_add(3396741888u32);
    let mut v201: u32 = v200 ^ 3396741888u32;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u64 = v3
        .wrapping_add(18446744073709551264 as u64);
    let mut v204: u64 = prefix_read_sized::<8>(ctx, v203);
    let mut v205: u64 = v204
        .wrapping_add(3361 as u64);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v205);
    let mut v207: u64 = v206 & (255 as u64);
    let mut v208: u64 = v3
        .wrapping_add(18446744073709550856 as u64);
    prefix_write_sized::<8>(ctx, v208, v207);
    let mut v210: u32 = v202 & 1938565120u32;
    let mut v211: u32 = v201.wrapping_add(969282574u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v199 ^ 706962087u32;
    let mut v214: u32 = v212 ^ 969282574u32;
    let mut v215: u32 = v213 | v214;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 878356476u32;
    let mut v218: u32 = v182 ^ 50u32;
    let mut v219: u32 = v215.wrapping_add(1512920062u32);
    let mut v220: u32 = v219.wrapping_sub(v217);
    let mut v221: u32 = v218 << 1 as u64;
    let mut v222: u32 = v221 & 222u32;
    let mut v223: u32 = v218.wrapping_add(168109167u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u32 = v220 ^ 1512920062u32;
    let mut v226: u32 = v224 ^ 168109167u32;
    let mut v227: u32 = v225 | v226;
    let mut v228: u32 = v227 << 1 as u64;
    let mut v229: u32 = v8.wrapping_mul(6419u32);
    let mut v230: u32 = v228 & 4248328u32;
    let mut v231: u32 = v227.wrapping_sub(v230);
    let mut v232: u32 = v231 << 8 as u64;
    let mut v233: u64 = v3
        .wrapping_add(18446744073709551544 as u64);
    let mut v234: u64 = prefix_read_sized::<8>(ctx, v233);
    let mut v235: u64 = v234
        .wrapping_add(2663 as u64);
    let mut v236: u64 = prefix_read_sized::<1>(ctx, v235);
    let mut v237: u64 = v236 & (255 as u64);
    let mut v238: u64 = v3
        .wrapping_add(18446744073709550728 as u64);
    prefix_write_sized::<8>(ctx, v238, v237);
    let mut v240: u32 = v232.wrapping_add(543785984u32);
    let mut v241: u32 = v229.wrapping_add(3833115357u32);
    let mut v242: u64 = v241 as u64;
    let mut v243: u64 = v242
        .wrapping_mul(125400505 as u64);
    let mut v244: u32 = v240 ^ 543785984u32;
    let mut v245: u64 = v243 >> 40 as u64;
    let mut v246: u32 = v245 as u32;
    let mut v247: u32 = v246.wrapping_mul(4294958528u32);
    let mut v248: u32 = v162 ^ 50u32;
    let mut v249: u32 = v247.wrapping_add(v241);
    let mut v250: u64 = v249 as u64;
    let mut v251: u32 = v248 << 1 as u64;
    let mut v252: u32 = v251 & 422u32;
    let mut v253: u32 = v248.wrapping_add(1986898899u32);
    let mut v254: u32 = v253.wrapping_sub(v252);
    let mut v255: u32 = v244 << 1 as u64;
    let mut v256: u32 = v255 & 1145267200u32;
    let mut v257: u32 = v244.wrapping_add(572633611u32);
    let mut v258: u32 = v257.wrapping_sub(v256);
    let mut v259: u64 = v53
        .wrapping_add(2534 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u32 = v258 ^ 572633611u32;
    let mut v262: u32 = v254 ^ 1986898899u32;
    let mut v263: u32 = v261 | v262;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u32 = v264 & 2615131752u32;
    let mut v266: u32 = v263.wrapping_add(1307565876u32);
    let mut v267: u32 = v266.wrapping_sub(v265);
    let mut v268: u64 = v267 as u64;
    let mut v269: u64 = v3
        .wrapping_add(18446744073709550944 as u64);
    let mut v270: u64 = prefix_read_sized::<8>(ctx, v269);
    let mut v271: u64 = v270
        .wrapping_add(3960 as u64);
    let mut v272: u64 = prefix_read_sized::<1>(ctx, v271);
    let mut v273: u64 = v272 & (255 as u64);
    let mut v274: u64 = v3
        .wrapping_add(18446744073709550688 as u64);
    prefix_write_sized::<8>(ctx, v274, v273);
    let mut v276: u64 = v3
        .wrapping_add(18446744073709551512 as u64);
    let mut v277: u64 = prefix_read_sized::<8>(ctx, v276);
    let mut v278: u64 = v277
        .wrapping_add(5280 as u64);
    let mut v279: u64 = prefix_read_sized::<1>(ctx, v278);
    let mut v280: u64 = v279 & (255 as u64);
    let mut v281: u64 = v3
        .wrapping_add(18446744073709550792 as u64);
    prefix_write_sized::<8>(ctx, v281, v280);
    let mut v283: u64 = v53
        .wrapping_add(2716 as u64);
    let mut v284: u64 = prefix_read_sized::<1>(ctx, v283);
    let mut v285: u64 = v284 & (255 as u64);
    let mut v286: u64 = v3
        .wrapping_add(18446744073709550680 as u64);
    prefix_write_sized::<8>(ctx, v286, v285);
    let mut v288: u64 = v3
        .wrapping_add(18446744073709551368 as u64);
    let mut v289: u64 = prefix_read_sized::<8>(ctx, v288);
    let mut v290: u64 = v289
        .wrapping_add(2405 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u64 = v291 & (255 as u64);
    let mut v293: u64 = v3
        .wrapping_add(18446744073709550776 as u64);
    prefix_write_sized::<8>(ctx, v293, v292);
    let mut v295: u64 = v234
        .wrapping_add(2352 as u64);
    let mut v296: u64 = prefix_read_sized::<1>(ctx, v295);
    let mut v297: u64 = v296 & (255 as u64);
    let mut v298: u64 = v3
        .wrapping_add(18446744073709550840 as u64);
    prefix_write_sized::<8>(ctx, v298, v297);
    let mut v300: u64 = v7
        .wrapping_add(5705 as u64);
    let mut v301: u64 = prefix_read_sized::<1>(ctx, v300);
    let mut v302: u64 = v301 & (255 as u64);
    let mut v303: u64 = v3
        .wrapping_add(18446744073709550672 as u64);
    prefix_write_sized::<8>(ctx, v303, v302);
    let mut v305: u64 = v3
        .wrapping_add(18446744073709551216 as u64);
    let mut v306: u64 = prefix_read_sized::<8>(ctx, v305);
    let mut v307: u64 = v306
        .wrapping_add(410 as u64);
    let mut v308: u64 = prefix_read_sized::<1>(ctx, v307);
    let mut v309: u64 = v308 & (255 as u64);
    let mut v310: u64 = v3
        .wrapping_add(18446744073709550664 as u64);
    prefix_write_sized::<8>(ctx, v310, v309);
    let mut v312: u64 = v3
        .wrapping_add(18446744073709551528 as u64);
    let mut v313: u64 = prefix_read_sized::<8>(ctx, v312);
    let mut v314: u64 = v313
        .wrapping_add(5720 as u64);
    let mut v315: u64 = prefix_read_sized::<1>(ctx, v314);
    let mut v316: u64 = v315 & (255 as u64);
    let mut v317: u64 = v3
        .wrapping_add(18446744073709550800 as u64);
    prefix_write_sized::<8>(ctx, v317, v316);
    let mut v319: u64 = v53
        .wrapping_add(615 as u64);
    let mut v320: u64 = prefix_read_sized::<1>(ctx, v319);
    let mut v321: u64 = v320 & (255 as u64);
    let mut v322: u64 = v3
        .wrapping_add(18446744073709550656 as u64);
    prefix_write_sized::<8>(ctx, v322, v321);
    let mut v324: u64 = v3
        .wrapping_add(18446744073709551376 as u64);
    let mut v325: u64 = prefix_read_sized::<8>(ctx, v324);
    let mut v326: u64 = v325
        .wrapping_add(84 as u64);
    let mut v327: u64 = prefix_read_sized::<1>(ctx, v326);
    let mut v328: u64 = v327 & (255 as u64);
    let mut v329: u64 = v3
        .wrapping_add(18446744073709550952 as u64);
    prefix_write_sized::<8>(ctx, v329, v328);
    let mut v331: u64 = v3
        .wrapping_add(18446744073709551408 as u64);
    let mut v332: u64 = prefix_read_sized::<8>(ctx, v331);
    let mut v333: u64 = v332
        .wrapping_add(888 as u64);
    let mut v334: u64 = prefix_read_sized::<1>(ctx, v333);
    let mut v335: u64 = v334 & (255 as u64);
    let mut v336: u64 = v3
        .wrapping_add(18446744073709550864 as u64);
    prefix_write_sized::<8>(ctx, v336, v335);
    let mut v338: u64 = v3
        .wrapping_add(18446744073709551536 as u64);
    let mut v339: u64 = prefix_read_sized::<8>(ctx, v338);
    let mut v340: u64 = v339
        .wrapping_add(4256 as u64);
    let mut v341: u64 = prefix_read_sized::<1>(ctx, v340);
    let mut v342: u64 = v341 & (255 as u64);
    let mut v343: u64 = v3
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<8>(ctx, v343, v342);
    let mut v345: u64 = v3
        .wrapping_add(18446744073709551456 as u64);
    let mut v346: u64 = prefix_read_sized::<8>(ctx, v345);
    let mut v347: u64 = v346
        .wrapping_add(2132 as u64);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u64 = v348 & (255 as u64);
    let mut v350: u64 = v3
        .wrapping_add(18446744073709550896 as u64);
    prefix_write_sized::<8>(ctx, v350, v349);
    let mut v352: u64 = v339
        .wrapping_add(5773 as u64);
    let mut v353: u64 = prefix_read_sized::<1>(ctx, v352);
    let mut v354: u64 = v353 & (255 as u64);
    let mut v355: u64 = v3
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<8>(ctx, v355, v354);
    let mut v357: u64 = v3
        .wrapping_add(18446744073709551440 as u64);
    let mut v358: u64 = prefix_read_sized::<8>(ctx, v357);
    let mut v359: u64 = v358
        .wrapping_add(4165 as u64);
    let mut v360: u64 = prefix_read_sized::<1>(ctx, v359);
    let mut v361: u64 = v360 & (255 as u64);
    let mut v362: u64 = v3
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<8>(ctx, v362, v361);
    let mut v364: u64 = v358
        .wrapping_add(2701 as u64);
    let mut v365: u64 = prefix_read_sized::<1>(ctx, v364);
    let mut v366: u64 = v365 & (255 as u64);
    let mut v367: u64 = v3
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<8>(ctx, v367, v366);
    let mut v369: u64 = v3
        .wrapping_add(18446744073709551504 as u64);
    let mut v370: u64 = prefix_read_sized::<8>(ctx, v369);
    let mut v371: u64 = v370
        .wrapping_add(5758 as u64);
    let mut v372: u64 = prefix_read_sized::<1>(ctx, v371);
    let mut v373: u64 = v372 & (255 as u64);
    let mut v374: u64 = v3
        .wrapping_add(18446744073709550992 as u64);
    prefix_write_sized::<8>(ctx, v374, v373);
    let mut v376: u64 = v234
        .wrapping_add(941 as u64);
    let mut v377: u64 = prefix_read_sized::<1>(ctx, v376);
    let mut v378: u64 = v377 & (255 as u64);
    let mut v379: u64 = v3
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<8>(ctx, v379, v378);
    let mut v381: u64 = v346
        .wrapping_add(577 as u64);
    let mut v382: u64 = prefix_read_sized::<1>(ctx, v381);
    let mut v383: u64 = v382 & (255 as u64);
    let mut v384: u64 = v3
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<8>(ctx, v384, v383);
    let mut v386: u64 = v358
        .wrapping_add(2170 as u64);
    let mut v387: u64 = prefix_read_sized::<1>(ctx, v386);
    let mut v388: u64 = v387 & (255 as u64);
    let mut v389: u64 = v3
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<8>(ctx, v389, v388);
    let mut v391: u64 = v3
        .wrapping_add(18446744073709551520 as u64);
    let mut v392: u64 = prefix_read_sized::<8>(ctx, v391);
    let mut v393: u64 = v392
        .wrapping_add(5060 as u64);
    let mut v394: u64 = prefix_read_sized::<1>(ctx, v393);
    let mut v395: u64 = v394 & (255 as u64);
    let mut v396: u64 = v3
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<8>(ctx, v396, v395);
    let mut v398: u64 = v392
        .wrapping_add(5333 as u64);
    let mut v399: u64 = prefix_read_sized::<1>(ctx, v398);
    let mut v400: u64 = v399 & (255 as u64);
    let mut v401: u64 = v3
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v401, v400);
    let mut v403: u64 = v3
        .wrapping_add(18446744073709551400 as u64);
    let mut v404: u64 = prefix_read_sized::<8>(ctx, v403);
    let mut v405: u64 = v404
        .wrapping_add(3467 as u64);
    let mut v406: u64 = prefix_read_sized::<1>(ctx, v405);
    let mut v407: u64 = v406 & (255 as u64);
    let mut v408: u64 = v3
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<8>(ctx, v408, v407);
    let mut v410: u64 = v3
        .wrapping_add(18446744073709551280 as u64);
    let mut v411: u64 = prefix_read_sized::<8>(ctx, v410);
    let mut v412: u64 = v411
        .wrapping_add(5136 as u64);
    let mut v413: u64 = prefix_read_sized::<1>(ctx, v412);
    let mut v414: u64 = v413 & (255 as u64);
    let mut v415: u64 = v3
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v415, v414);
    let mut v417: u64 = v339
        .wrapping_add(3027 as u64);
    let mut v418: u64 = prefix_read_sized::<1>(ctx, v417);
    let mut v419: u64 = v418 & (255 as u64);
    let mut v420: u64 = v3
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v420, v419);
    let mut v422: u64 = v411
        .wrapping_add(1381 as u64);
    let mut v423: u64 = prefix_read_sized::<1>(ctx, v422);
    let mut v424: u64 = v423 & (255 as u64);
    let mut v425: u64 = v3
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v425, v424);
    let mut v427: u64 = v53
        .wrapping_add(2792 as u64);
    let mut v428: u64 = prefix_read_sized::<1>(ctx, v427);
    let mut v429: u64 = v428 & (255 as u64);
    let mut v430: u64 = v3
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v430, v429);
    let mut v432: u64 = v53
        .wrapping_add(5500 as u64);
    let mut v433: u64 = prefix_read_sized::<1>(ctx, v432);
    let mut v434: u64 = v411
        .wrapping_add(3687 as u64);
    let mut v435: u64 = prefix_read_sized::<1>(ctx, v434);
    let mut v436: u64 = v435 & (255 as u64);
    let mut v437: u64 = v3
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v437, v436);
    let mut v439: u64 = v370
        .wrapping_add(4916 as u64);
    let mut v440: u64 = prefix_read_sized::<1>(ctx, v439);
    let mut v441: u64 = v440 & (255 as u64);
    let mut v442: u64 = v3
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v442, v441);
    let mut v444: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v445: u64 = v444
        .wrapping_add(5265 as u64);
    let mut v446: u64 = prefix_read_sized::<1>(ctx, v445);
    let mut v447: u64 = v446 & (255 as u64);
    let mut v448: u64 = v3
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v448, v447);
    let mut v450: u64 = v53
        .wrapping_add(1654 as u64);
    let mut v451: u64 = prefix_read_sized::<1>(ctx, v450);
    let mut v452: u64 = v451 & (255 as u64);
    let mut v453: u64 = v3
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v453, v452);
    let mut v455: u64 = v313
        .wrapping_add(3725 as u64);
    let mut v456: u64 = prefix_read_sized::<1>(ctx, v455);
    let mut v457: u64 = v277
        .wrapping_add(539 as u64);
    let mut v458: u64 = prefix_read_sized::<1>(ctx, v457);
    let mut v459: u64 = v458 & (255 as u64);
    let mut v460: u64 = v3
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v460, v459);
    let mut v462: u64 = v277
        .wrapping_add(4203 as u64);
    let mut v463: u64 = prefix_read_sized::<1>(ctx, v462);
    let mut v464: u64 = v463 & (255 as u64);
    let mut v465: u64 = v3
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v465, v464);
    let mut v467: u64 = v7
        .wrapping_add(4878 as u64);
    let mut v468: u64 = prefix_read_sized::<1>(ctx, v467);
    let mut v469: u64 = v468 & (255 as u64);
    let mut v470: u64 = v3
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v470, v469);
    let mut v472: u64 = v3
        .wrapping_add(18446744073709551464 as u64);
    let mut v473: u64 = prefix_read_sized::<8>(ctx, v472);
    let mut v474: u64 = v473
        .wrapping_add(1085 as u64);
    let mut v475: u64 = prefix_read_sized::<1>(ctx, v474);
    let mut v476: u64 = v475 & (255 as u64);
    let mut v477: u64 = v3
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v477, v476);
    let mut v479: u64 = v358
        .wrapping_add(2807 as u64);
    let mut v480: u64 = prefix_read_sized::<1>(ctx, v479);
    let mut v481: u64 = v480 & (255 as u64);
    let mut v482: u64 = v3
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v482, v481);
    let mut v484: u64 = v313
        .wrapping_add(2610 as u64);
    let mut v485: u64 = prefix_read_sized::<1>(ctx, v484);
    let mut v486: u64 = v485 & (255 as u64);
    let mut v487: u64 = v3
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v487, v486);
    let mut v489: u64 = v53
        .wrapping_add(4347 as u64);
    let mut v490: u64 = prefix_read_sized::<1>(ctx, v489);
    let mut v491: u64 = v490 & (255 as u64);
    let mut v492: u64 = v3
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v492, v491);
    let mut v494: u64 = v53
        .wrapping_add(1783 as u64);
    let mut v495: u64 = prefix_read_sized::<1>(ctx, v494);
    let mut v496: u64 = v339
        .wrapping_add(5538 as u64);
    let mut v497: u64 = prefix_read_sized::<1>(ctx, v496);
    let mut v498: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v499: u64 = v250 << 2 as u64;
    let mut v500: u64 = v498.wrapping_add(v499);
    prefix_write_sized::<4>(ctx, v500, v268);
    let mut v502: u64 = v3
        .wrapping_add(18446744073709551352 as u64);
    let mut v503: u64 = prefix_read_sized::<8>(ctx, v502);
    let mut v504: u64 = v1 & (4294967295 as u64);
    let mut v505: u8 = ((v504 == (1930437818 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v506: u64 = v1.wrapping_add(1 as u64);
    let mut v507: u64 = v506 & (4294967295 as u64);
    let mut v508: u64 = v497 & (255 as u64);
    let mut v509: u64 = v495 & (255 as u64);
    let mut v510: u64 = v456 & (255 as u64);
    let mut v511: u64 = v433 & (255 as u64);
    let mut v512: u64 = v260 & (255 as u64);
    let mut v513: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v514: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v515: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v516: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v517: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v518: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v519: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v520: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v521: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v522: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v523: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v524: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v525: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v526: u64 = (if v505 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v527: u64 = v503.wrapping_add(v526);
    let mut v528: u64 = v527 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v502, v528);
    let mut v530: u64 = v505 as u64;
    let mut v531: u64 = v503.wrapping_add(v530);
    let mut v532: u64 = v531 << 32 as u64;
    let mut v533: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v534: u64 = (v532 as i64 >> 30 as u64)
        as u64;
    let mut v535: u64 = v533.wrapping_add(v534);
    let mut v536: u64 = prefix_read_sized::<4>(ctx, v535);
    let mut v537: u64 = v536 << 32 as u64;
    let mut v538: u64 = (v537 as i64 >> 32 as u64)
        as u64;
    let mut v539: u64 = p1
        .wrapping_add(3090464 as u64);
    let mut v540: u64 = v538.wrapping_add(v539);
    let mut v541: u8 = ((v540 < v538) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v542: u64 = (18446744073706461151 as u64)
        .wrapping_sub(p1);
    let mut v543: u64 = v542 ^ v538;
    let mut v544: u64 = v540 ^ v538;
    let mut v545: u64 = v544 & v543;
    let mut v546: u8 = ((v540 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v547: u8 = v540 as u8;
    let mut v548: u8 = (v547 as u64 >> 4 as u64)
        as u8;
    let mut v549: u8 = v548 ^ v547;
    let mut v550: u8 = (v549 as u64 >> 2 as u64)
        as u8;
    let mut v551: u8 = v550 ^ v549;
    let mut v552: u8 = (v551 as u64 >> 1 as u64)
        as u8;
    let mut v553: u8 = v552 ^ v551;
    *p0 = v540;
    *v525 = v503;
    *v524 = v539;
    *v0 = v507;
    *v523 = v507;
    *v522 = v358;
    *v2 = v3;
    *v4 = v5;
    *v521 = v250;
    *v520 = v1;
    *v519 = v512;
    *v518 = v508;
    *v6 = v7;
    *v517 = v509;
    *v516 = v510;
    *v515 = v511;
    let mut v570: u8 = v553 << 2 as u64;
    let mut v571: u8 = v570 & 4u8;
    let mut v572: u8 = v541;
    let mut v573: u8 = v571 | v572;
    let mut v574: u8 = v573 ^ 4u8;
    let mut v575: u64 = v574 as u64;
    let mut v576: u64 = (if v546 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v577: u64 = v540 >> 56 as u64;
    let mut v578: u64 = v577 & (128 as u64);
    let mut v579: u64 = v545 >> 52 as u64;
    let mut v580: u64 = v579 & (2048 as u64);
    let mut v581: u64 = v578 | v576;
    let mut v582: u64 = v581 | v580;
    let mut v583: u64 = v582 | v575;
    *v514 = v583;
    *v513 = 2245 as u64;
    let mut v586: u64 = v540.wrapping_sub(p1);
    return v586;
}
pub(crate) unsafe fn temari_spc_key_setup_2f2eb7(ctx: *mut super::prefix_context, 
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
    let mut v12: u64 = *v11;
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
    let mut v24: u64 = v6
        .wrapping_add(18446744073709550744 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25 & (4294967295 as u64);
    let mut v27: u64 = v26 ^ (50 as u64);
    let mut v28: u64 = v27 << 1 as u64;
    let mut v29: u64 = v28 & (350 as u64);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_add(1303130031u32);
    let mut v33: u64 = v6
        .wrapping_add(18446744073709550704 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35 ^ 50u32;
    let mut v37: u32 = v36 << 1 as u64;
    let mut v38: u32 = v37 & 278u32;
    let mut v39: u32 = v36.wrapping_sub(v38);
    let mut v40: u64 = v6
        .wrapping_add(18446744073709550824 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42 ^ 50u32;
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v44 & 6u32;
    let mut v46: u32 = v43.wrapping_sub(v45);
    let mut v47: u32 = v46 << 8 as u64;
    let mut v48: u32 = v47.wrapping_add(309330688u32);
    let mut v49: u32 = v48 ^ 309330688u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 626308096u32;
    let mut v52: u32 = v49.wrapping_add(313154229u32);
    let mut v53: u32 = v52.wrapping_sub(v51);
    let mut v54: u32 = v39 << 16 as u64;
    let mut v55: u32 = v54.wrapping_add(797638656u32);
    let mut v56: u32 = v55 ^ 797638656u32;
    let mut v57: u32 = v56.wrapping_add(645937748u32);
    let mut v58: u32 = v57 ^ 645937748u32;
    let mut v59: u32 = v53 ^ 313154229u32;
    let mut v60: u32 = v59 | v58;
    let mut v61: u32 = v60 << 1 as u64;
    let mut v62: u32 = v61 & 3382703716u32;
    let mut v63: u32 = v60.wrapping_add(1691351858u32);
    let mut v64: u32 = v63.wrapping_sub(v62);
    let mut v65: u64 = v6
        .wrapping_add(18446744073709550888 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u32 = v66 as u32;
    let mut v68: u32 = v67 ^ 50u32;
    let mut v69: u32 = v68 << 1 as u64;
    let mut v70: u32 = v69 & 4294967292u32;
    let mut v71: u32 = v68.wrapping_add(1885726718u32);
    let mut v72: u32 = v71.wrapping_sub(v70);
    let mut v73: u32 = v64 ^ 1691351858u32;
    let mut v74: u32 = v72 ^ 1885726718u32;
    let mut v75: u32 = v73 | v74;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 10006596u32;
    let mut v78: u32 = v75.wrapping_sub(v77);
    let mut v79: u32 = v78 << 8 as u64;
    let mut v80: u32 = v79.wrapping_add(3428327936u32);
    let mut v81: u32 = v80 ^ 3428327936u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 1423553024u32;
    let mut v84: u32 = v81.wrapping_add(711776541u32);
    let mut v85: u32 = v84.wrapping_sub(v83);
    let mut v86: u32 = v85 ^ 711776541u32;
    let mut v87: u32 = v32 ^ 1303130031u32;
    let mut v88: u32 = v86 | v87;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = v6
        .wrapping_add(18446744073709545472 as u64);
    prefix_write_sized::<8>(ctx, v90, v89);
    let mut v92: u64 = v6
        .wrapping_add(18446744073709550728 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u32 = v93 as u32;
    let mut v95: u32 = v94 ^ 50u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 190u32;
    let mut v98: u32 = v95.wrapping_sub(v97);
    let mut v99: u64 = v12 & (4294967295 as u64);
    let mut v100: u64 = v99 ^ (50 as u64);
    let mut v101: u64 = v100 << 1 as u64;
    let mut v102: u64 = v101 & (4294967206 as u64);
    let mut v103: u64 = v100.wrapping_sub(v102);
    let mut v104: u32 = v98 << 16 as u64;
    let mut v105: u32 = v104.wrapping_add(274661376u32);
    let mut v106: u32 = v105 ^ 274661376u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 2691039232u32;
    let mut v109: u32 = v106.wrapping_add(1345582253u32);
    let mut v110: u32 = v109.wrapping_sub(v108);
    let mut v111: u32 = v103 as u32;
    let mut v112: u32 = v111.wrapping_add(2139806931u32);
    let mut v113: u32 = v112 << 8 as u64;
    let mut v114: u32 = v113 ^ 2329727744u32;
    let mut v115: u32 = v114 << 1 as u64;
    let mut v116: u32 = v115 & 3740480000u32;
    let mut v117: u32 = v114.wrapping_add(1870240076u32);
    let mut v118: u32 = v117.wrapping_sub(v116);
    let mut v119: u32 = v110 ^ 1345582253u32;
    let mut v120: u32 = v118 ^ 1870240076u32;
    let mut v121: u32 = v119 | v120;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 3036618136u32;
    let mut v124: u32 = v121.wrapping_add(1518309068u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u64 = v6
        .wrapping_add(18446744073709550856 as u64);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v126);
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = v128 ^ 50u32;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 356u32;
    let mut v132: u32 = v129.wrapping_add(729807026u32);
    let mut v133: u32 = v132.wrapping_sub(v131);
    let mut v134: u32 = v125 ^ 1518309068u32;
    let mut v135: u32 = v133 ^ 729807026u32;
    let mut v136: u32 = v134 | v135;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 2337420u32;
    let mut v139: u32 = v136.wrapping_sub(v138);
    let mut v140: u32 = v139 << 8 as u64;
    let mut v141: u32 = v140.wrapping_add(2446673408u32);
    let mut v142: u32 = v141 ^ 2446673408u32;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 4198590976u32;
    let mut v145: u32 = v142.wrapping_add(2099295572u32);
    let mut v146: u32 = v145.wrapping_sub(v144);
    let mut v147: u64 = v6
        .wrapping_add(18446744073709550688 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v148 & (4294967295 as u64);
    let mut v150: u64 = v149 ^ (50 as u64);
    let mut v151: u64 = v150 << 1 as u64;
    let mut v152: u64 = v151 & (4294967290 as u64);
    let mut v153: u64 = v150.wrapping_sub(v152);
    let mut v154: u32 = v153 as u32;
    let mut v155: u32 = v154.wrapping_add(1163832317u32);
    let mut v156: u64 = v6
        .wrapping_add(18446744073709550840 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u32 = v157 as u32;
    let mut v159: u32 = v158 ^ 50u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 20u32;
    let mut v162: u32 = v159.wrapping_sub(v161);
    let mut v163: u64 = v6
        .wrapping_add(18446744073709550776 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u32 = v164 as u32;
    let mut v166: u32 = v165 ^ 50u32;
    let mut v167: u32 = v166 << 1 as u64;
    let mut v168: u32 = v167 & 16777200u32;
    let mut v169: u32 = v166.wrapping_sub(v168);
    let mut v170: u32 = v162 << 16 as u64;
    let mut v171: u32 = v170.wrapping_add(4178182144u32);
    let mut v172: u32 = v171 ^ 4178182144u32;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 328728576u32;
    let mut v175: u32 = v172.wrapping_add(164414730u32);
    let mut v176: u32 = v175.wrapping_sub(v174);
    let mut v177: u32 = v169 << 8 as u64;
    let mut v178: u32 = v177.wrapping_add(896530432u32);
    let mut v179: u32 = v178 ^ 896530432u32;
    let mut v180: u32 = v179 << 1 as u64;
    let mut v181: u32 = v180 & 1944283136u32;
    let mut v182: u32 = v179.wrapping_add(972141788u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u32 = v176 ^ 164414730u32;
    let mut v185: u32 = v183 ^ 972141788u32;
    let mut v186: u32 = v185 | v184;
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187 & 79204912u32;
    let mut v189: u32 = v186.wrapping_add(39602456u32);
    let mut v190: u32 = v189.wrapping_sub(v188);
    let mut v191: u64 = v6
        .wrapping_add(18446744073709550680 as u64);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193 ^ 50u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 382u32;
    let mut v197: u32 = v194.wrapping_add(184100287u32);
    let mut v198: u32 = v197.wrapping_sub(v196);
    let mut v199: u32 = v190 ^ 39602456u32;
    let mut v200: u32 = v198 ^ 184100287u32;
    let mut v201: u32 = v199 | v200;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 16519840u32;
    let mut v204: u32 = v201.wrapping_sub(v203);
    let mut v205: u32 = v204 << 8 as u64;
    let mut v206: u32 = v205.wrapping_add(4262023168u32);
    let mut v207: u32 = v206 ^ 4262023168u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 2711032832u32;
    let mut v210: u32 = v207.wrapping_add(1355516525u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u64 = v6
        .wrapping_add(18446744073709550792 as u64);
    let mut v213: u64 = prefix_read_sized::<8>(ctx, v212);
    let mut v214: u32 = v213 as u32;
    let mut v215: u32 = v214 ^ 50u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 34u32;
    let mut v218: u32 = v215.wrapping_add(866430481u32);
    let mut v219: u32 = v218.wrapping_sub(v217);
    let mut v220: u32 = v216 & 174u32;
    let mut v221: u32 = v215.wrapping_add(1228504151u32);
    let mut v222: u32 = v221.wrapping_sub(v220);
    let mut v223: u32 = v211 ^ 1355516525u32;
    let mut v224: u32 = v222 ^ 1228504151u32;
    let mut v225: u32 = v223 | v224;
    let mut v226: u64 = v225 as u64;
    let mut v227: u64 = v6
        .wrapping_add(18446744073709550664 as u64);
    let mut v228: u64 = prefix_read_sized::<8>(ctx, v227);
    let mut v229: u64 = v228 ^ (50 as u64);
    let mut v230: u64 = v228 << 1 as u64;
    let mut v231: u64 = v230 & (24 as u64);
    let mut v232: u64 = v229.wrapping_sub(v231);
    let mut v233: u64 = v6
        .wrapping_add(18446744073709550656 as u64);
    let mut v234: u64 = prefix_read_sized::<8>(ctx, v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 ^ 50u32;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 292u32;
    let mut v239: u32 = v236.wrapping_sub(v238);
    let mut v240: u64 = v6
        .wrapping_add(18446744073709550672 as u64);
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v240);
    let mut v242: u32 = v241 as u32;
    let mut v243: u32 = v242 ^ 50u32;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 356u32;
    let mut v246: u32 = v243.wrapping_add(1813209266u32);
    let mut v247: u32 = v246.wrapping_sub(v245);
    let mut v248: u32 = v232 as u32;
    let mut v249: u32 = v248 << 16 as u64;
    let mut v250: u32 = v249.wrapping_add(1426849792u32);
    let mut v251: u32 = v250 ^ 1426849792u32;
    let mut v252: u32 = v251 << 1 as u64;
    let mut v253: u32 = v252 & 309460992u32;
    let mut v254: u32 = v251.wrapping_add(154755440u32);
    let mut v255: u32 = v254.wrapping_sub(v253);
    let mut v256: u32 = v239 << 8 as u64;
    let mut v257: u32 = v256.wrapping_add(3527315968u32);
    let mut v258: u32 = v257 ^ 3527315968u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 2269723648u32;
    let mut v261: u32 = v258.wrapping_add(1134862064u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v255 ^ 154755440u32;
    let mut v264: u32 = v262 ^ 1134862064u32;
    let mut v265: u32 = v264 | v263;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 1231788680u32;
    let mut v268: u32 = v265.wrapping_add(615894340u32);
    let mut v269: u32 = v268.wrapping_sub(v267);
    let mut v270: u64 = v6
        .wrapping_add(18446744073709550800 as u64);
    let mut v271: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v272: u32 = v271 as u32;
    let mut v273: u32 = v272 ^ 50u32;
    let mut v274: u32 = v273 << 1 as u64;
    let mut v275: u32 = v274 & 176u32;
    let mut v276: u32 = v273.wrapping_add(1468105560u32);
    let mut v277: u32 = v276.wrapping_sub(v275);
    let mut v278: u32 = v269 ^ 615894340u32;
    let mut v279: u32 = v277 ^ 1468105560u32;
    let mut v280: u32 = v278 | v279;
    let mut v281: u32 = v280 << 1 as u64;
    let mut v282: u32 = v281 & 4878466u32;
    let mut v283: u32 = v280.wrapping_sub(v282);
    let mut v284: u32 = v283 << 8 as u64;
    let mut v285: u32 = v284.wrapping_add(2771927296u32);
    let mut v286: u32 = v285 ^ 2771927296u32;
    let mut v287: u32 = v286 << 1 as u64;
    let mut v288: u32 = v287 & 2161976320u32;
    let mut v289: u32 = v286.wrapping_add(1080988340u32);
    let mut v290: u32 = v289.wrapping_sub(v288);
    let mut v291: u32 = v290 ^ 1080988340u32;
    let mut v292: u32 = v247 ^ 1813209266u32;
    let mut v293: u32 = v291 | v292;
    let mut v294: u64 = v293 as u64;
    let mut v295: u64 = v6
        .wrapping_add(18446744073709544216 as u64);
    prefix_write_sized::<8>(ctx, v295, v294);
    let mut v297: u64 = v6
        .wrapping_add(18446744073709550952 as u64);
    let mut v298: u64 = prefix_read_sized::<8>(ctx, v297);
    let mut v299: u32 = v298 as u32;
    let mut v300: u32 = v299 ^ 50u32;
    let mut v301: u32 = v300 << 1 as u64;
    let mut v302: u32 = v301 & 102u32;
    let mut v303: u32 = v300.wrapping_sub(v302);
    let mut v304: u64 = v6
        .wrapping_add(18446744073709550864 as u64);
    let mut v305: u64 = prefix_read_sized::<8>(ctx, v304);
    let mut v306: u32 = v305 as u32;
    let mut v307: u32 = v306 ^ 50u32;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 65514u32;
    let mut v310: u32 = v307.wrapping_sub(v309);
    let mut v311: u32 = v310 << 16 as u64;
    let mut v312: u32 = v311.wrapping_add(3723821056u32);
    let mut v313: u32 = v312 ^ 3723821056u32;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 3932291072u32;
    let mut v316: u32 = v313.wrapping_add(1966207460u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u32 = v303 << 8 as u64;
    let mut v319: u32 = v318.wrapping_add(4113445632u32);
    let mut v320: u32 = v319 ^ 4113445632u32;
    let mut v321: u32 = v320 << 1 as u64;
    let mut v322: u32 = v321 & 210573312u32;
    let mut v323: u32 = v320.wrapping_add(105286720u32);
    let mut v324: u32 = v323.wrapping_sub(v322);
    let mut v325: u32 = v317 ^ 1966207460u32;
    let mut v326: u32 = v324 ^ 105286720u32;
    let mut v327: u32 = v325 | v326;
    let mut v328: u32 = v327 << 1 as u64;
    let mut v329: u32 = v328 & 2586956306u32;
    let mut v330: u32 = v327.wrapping_add(1293478153u32);
    let mut v331: u32 = v330.wrapping_sub(v329);
    let mut v332: u64 = v6
        .wrapping_add(18446744073709550896 as u64);
    let mut v333: u64 = prefix_read_sized::<8>(ctx, v332);
    let mut v334: u32 = v333 as u32;
    let mut v335: u32 = v334 ^ 50u32;
    let mut v336: u32 = v335 << 1 as u64;
    let mut v337: u32 = v336 & 132u32;
    let mut v338: u32 = v335.wrapping_add(148262210u32);
    let mut v339: u32 = v338.wrapping_sub(v337);
    let mut v340: u32 = v331 ^ 1293478153u32;
    let mut v341: u32 = v339 ^ 148262210u32;
    let mut v342: u32 = v340 | v341;
    let mut v343: u32 = v342 << 1 as u64;
    let mut v344: u32 = v343 & 156234u32;
    let mut v345: u32 = v342.wrapping_sub(v344);
    let mut v346: u32 = v345 << 8 as u64;
    let mut v347: u32 = v346.wrapping_add(2167481600u32);
    let mut v348: u32 = v347 ^ 2167481600u32;
    let mut v349: u32 = v348 & 2130435840u32;
    let mut v350: u32 = v347 & 373442560u32;
    let mut v351: u32 = v349 ^ v350;
    let mut v352: u32 = v348.wrapping_add(1756993471u32);
    let mut v353: u32 = v351 << 1 as u64;
    let mut v354: u32 = v352.wrapping_sub(v353);
    let mut v355: u64 = v6
        .wrapping_add(18446744073709550976 as u64);
    let mut v356: u64 = prefix_read_sized::<8>(ctx, v355);
    let mut v357: u32 = v356 as u32;
    let mut v358: u32 = v357 ^ 50u32;
    let mut v359: u32 = v358 << 1 as u64;
    let mut v360: u32 = v359 & 4294967268u32;
    let mut v361: u32 = v358.wrapping_add(848474866u32);
    let mut v362: u32 = v361.wrapping_sub(v360);
    let mut v363: u32 = v354 ^ 1756993471u32;
    let mut v364: u32 = v362 ^ 848474866u32;
    let mut v365: u32 = v363 | v364;
    let mut v366: u64 = v365 as u64;
    let mut v367: u64 = v6
        .wrapping_add(18446744073709545488 as u64);
    prefix_write_sized::<8>(ctx, v367, v366);
    let mut v369: u64 = v6
        .wrapping_add(18446744073709550992 as u64);
    let mut v370: u64 = prefix_read_sized::<8>(ctx, v369);
    let mut v371: u32 = v370 as u32;
    let mut v372: u32 = v371 ^ 50u32;
    let mut v373: u32 = v372 << 1 as u64;
    let mut v374: u32 = v373 & 172u32;
    let mut v375: u32 = v372.wrapping_add(1688086614u32);
    let mut v376: u32 = v375.wrapping_sub(v374);
    let mut v377: u64 = v6
        .wrapping_add(18446744073709550936 as u64);
    let mut v378: u64 = prefix_read_sized::<8>(ctx, v377);
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = v379 ^ 50u32;
    let mut v381: u32 = v380 << 1 as u64;
    let mut v382: u32 = v381 & 65436u32;
    let mut v383: u32 = v380.wrapping_sub(v382);
    let mut v384: u64 = v6
        .wrapping_add(18446744073709550968 as u64);
    let mut v385: u64 = prefix_read_sized::<8>(ctx, v384);
    let mut v386: u32 = v385 as u32;
    let mut v387: u32 = v386 ^ 50u32;
    let mut v388: u32 = v387 << 1 as u64;
    let mut v389: u32 = v388 & 16777184u32;
    let mut v390: u32 = v387.wrapping_sub(v389);
    let mut v391: u32 = v383 << 16 as u64;
    let mut v392: u32 = v391.wrapping_add(114163712u32);
    let mut v393: u32 = v392 ^ 114163712u32;
    let mut v394: u32 = v393 << 1 as u64;
    let mut v395: u32 = v394 & 1880227840u32;
    let mut v396: u32 = v393.wrapping_add(940132669u32);
    let mut v397: u32 = v396.wrapping_sub(v395);
    let mut v398: u32 = v390 << 8 as u64;
    let mut v399: u32 = v398.wrapping_add(769912832u32);
    let mut v400: u32 = v399 ^ 769912832u32;
    let mut v401: u32 = v400 << 1 as u64;
    let mut v402: u32 = v401 & 3638100480u32;
    let mut v403: u32 = v400.wrapping_add(1819050270u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u32 = v397 ^ 940132669u32;
    let mut v406: u32 = v404 ^ 1819050270u32;
    let mut v407: u32 = v406 | v405;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 2943977554u32;
    let mut v410: u32 = v407.wrapping_add(1471988777u32);
    let mut v411: u32 = v410.wrapping_sub(v409);
    let mut v412: u32 = v411 ^ 1471988777u32;
    let mut v413: u32 = v376 ^ 1688086614u32;
    let mut v414: u32 = v412 | v413;
    let mut v415: u32 = v414 << 1 as u64;
    let mut v416: u32 = v415 & 4522960u32;
    let mut v417: u32 = v414.wrapping_sub(v416);
    let mut v418: u32 = v417 << 8 as u64;
    let mut v419: u32 = v418.wrapping_add(2726422528u32);
    let mut v420: u32 = v419 ^ 2726422528u32;
    let mut v421: u32 = v420 << 1 as u64;
    let mut v422: u32 = v421 & 4056991232u32;
    let mut v423: u32 = v420.wrapping_add(2028495728u32);
    let mut v424: u32 = v423.wrapping_sub(v422);
    let mut v425: u64 = v6
        .wrapping_add(18446744073709551000 as u64);
    let mut v426: u64 = prefix_read_sized::<8>(ctx, v425);
    let mut v427: u32 = v426 as u32;
    let mut v428: u32 = v427 ^ 50u32;
    let mut v429: u32 = v428 << 1 as u64;
    let mut v430: u32 = v429 & 220u32;
    let mut v431: u32 = v428.wrapping_add(1982467694u32);
    let mut v432: u32 = v431.wrapping_sub(v430);
    let mut v433: u32 = v424 ^ 2028495728u32;
    let mut v434: u32 = v432 ^ 1982467694u32;
    let mut v435: u32 = v433 | v434;
    let mut v436: u64 = v435 as u64;
    prefix_write_sized::<8>(ctx, v332, v436);
    let mut v438: u64 = v6
        .wrapping_add(18446744073709550960 as u64);
    let mut v439: u64 = prefix_read_sized::<8>(ctx, v438);
    let mut v440: u64 = v439 & (4294967295 as u64);
    let mut v441: u64 = v440 ^ (50 as u64);
    let mut v442: u64 = v441 << 1 as u64;
    let mut v443: u64 = v442 & (254 as u64);
    let mut v444: u64 = v441.wrapping_sub(v443);
    let mut v445: u32 = v444 as u32;
    let mut v446: u32 = v445.wrapping_add(416362367u32);
    let mut v447: u64 = v6
        .wrapping_add(18446744073709551024 as u64);
    let mut v448: u64 = prefix_read_sized::<8>(ctx, v447);
    let mut v449: u64 = v448 ^ (50 as u64);
    let mut v450: u64 = v448 << 1 as u64;
    let mut v451: u64 = v450 & (264 as u64);
    let mut v452: u64 = v449
        .wrapping_add(1867517572 as u64);
    let mut v453: u64 = v452.wrapping_sub(v451);
    let mut v454: u64 = v453 & (4294967295 as u64);
    let mut v455: u64 = v6
        .wrapping_add(18446744073709544320 as u64);
    prefix_write_sized::<8>(ctx, v455, v454);
    let mut v457: u64 = v6
        .wrapping_add(18446744073709551080 as u64);
    let mut v458: u64 = prefix_read_sized::<8>(ctx, v457);
    let mut v459: u32 = v458 as u32;
    let mut v460: u32 = v459 ^ 50u32;
    let mut v461: u32 = v460 << 1 as u64;
    let mut v462: u32 = v461 & 246u32;
    let mut v463: u32 = v460.wrapping_sub(v462);
    let mut v464: u64 = v6
        .wrapping_add(18446744073709551016 as u64);
    let mut v465: u64 = prefix_read_sized::<8>(ctx, v464);
    let mut v466: u32 = v465 as u32;
    let mut v467: u32 = v466 ^ 50u32;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 84u32;
    let mut v470: u32 = v467.wrapping_sub(v469);
    let mut v471: u32 = v463 << 16 as u64;
    let mut v472: u32 = v471.wrapping_add(1098579968u32);
    let mut v473: u32 = v472 ^ 1098579968u32;
    let mut v474: u32 = v473 << 1 as u64;
    let mut v475: u32 = v474 & 3066167296u32;
    let mut v476: u32 = v473.wrapping_add(1533105759u32);
    let mut v477: u32 = v476.wrapping_sub(v475);
    let mut v478: u32 = v470 << 8 as u64;
    let mut v479: u32 = v478.wrapping_add(1810115072u32);
    let mut v480: u32 = v479 ^ 1810115072u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 913796096u32;
    let mut v483: u32 = v480.wrapping_add(456898118u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u32 = v477 ^ 1533105759u32;
    let mut v486: u32 = v484 ^ 456898118u32;
    let mut v487: u32 = v486 | v485;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 389411042u32;
    let mut v490: u32 = v487.wrapping_add(194705521u32);
    let mut v491: u32 = v490.wrapping_sub(v489);
    let mut v492: u32 = v491 ^ 194705521u32;
    let mut v493: u32 = v446 ^ 416362367u32;
    let mut v494: u32 = v492 | v493;
    let mut v495: u32 = v494 << 1 as u64;
    let mut v496: u32 = v495 & 11058494u32;
    let mut v497: u32 = v494.wrapping_sub(v496);
    let mut v498: u64 = v6
        .wrapping_add(18446744073709551056 as u64);
    let mut v499: u64 = prefix_read_sized::<8>(ctx, v498);
    let mut v500: u32 = v499 as u32;
    let mut v501: u32 = v500 ^ 50u32;
    let mut v502: u32 = v501 << 1 as u64;
    let mut v503: u32 = v502 & 64u32;
    let mut v504: u32 = v501.wrapping_sub(v503);
    let mut v505: u64 = v6
        .wrapping_add(18446744073709551088 as u64);
    let mut v506: u64 = prefix_read_sized::<8>(ctx, v505);
    let mut v507: u64 = v506 ^ (50 as u64);
    let mut v508: u64 = v506 << 1 as u64;
    let mut v509: u64 = v508 & (154 as u64);
    let mut v510: u64 = v507.wrapping_sub(v509);
    let mut v511: u32 = v504 << 16 as u64;
    let mut v512: u32 = v511.wrapping_add(1847590912u32);
    let mut v513: u32 = v512 ^ 1847590912u32;
    let mut v514: u32 = v513 << 1 as u64;
    let mut v515: u32 = v514 & 3031302144u32;
    let mut v516: u32 = v513.wrapping_add(1515700349u32);
    let mut v517: u32 = v516.wrapping_sub(v515);
    let mut v518: u32 = v510 as u32;
    let mut v519: u32 = v518 << 8 as u64;
    let mut v520: u32 = v519.wrapping_add(3761851648u32);
    let mut v521: u32 = v520 ^ 3761851648u32;
    let mut v522: u32 = v521 << 1 as u64;
    let mut v523: u32 = v522 & 1349721088u32;
    let mut v524: u32 = v521.wrapping_add(674860717u32);
    let mut v525: u32 = v524.wrapping_sub(v523);
    let mut v526: u32 = v517 ^ 1515700349u32;
    let mut v527: u32 = v525 ^ 674860717u32;
    let mut v528: u32 = v527 | v526;
    let mut v529: u32 = v528 << 1 as u64;
    let mut v530: u32 = v529 & 3919204874u32;
    let mut v531: u32 = v528.wrapping_add(1959602437u32);
    let mut v532: u32 = v531.wrapping_sub(v530);
    let mut v533: u64 = v6
        .wrapping_add(18446744073709551208 as u64);
    let mut v534: u64 = prefix_read_sized::<8>(ctx, v533);
    let mut v535: u32 = v534 as u32;
    let mut v536: u32 = v535 ^ 50u32;
    let mut v537: u32 = v536 << 1 as u64;
    let mut v538: u32 = v537 & 72u32;
    let mut v539: u32 = v536.wrapping_add(1175155236u32);
    let mut v540: u32 = v539.wrapping_sub(v538);
    let mut v541: u32 = v532 ^ 1959602437u32;
    let mut v542: u32 = v540 ^ 1175155236u32;
    let mut v543: u32 = v541 | v542;
    let mut v544: u32 = v543 << 1 as u64;
    let mut v545: u32 = v544 & 7843688u32;
    let mut v546: u32 = v543.wrapping_sub(v545);
    let mut v547: u64 = v6
        .wrapping_add(18446744073709551184 as u64);
    let mut v548: u64 = prefix_read_sized::<8>(ctx, v547);
    let mut v549: u32 = v548 as u32;
    let mut v550: u32 = v549 ^ 50u32;
    let mut v551: u32 = v550 << 1 as u64;
    let mut v552: u32 = v551 & 316u32;
    let mut v553: u32 = v550.wrapping_sub(v552);
    let mut v554: u32 = v21 as u32;
    let mut v555: u32 = v554 ^ 50u32;
    let mut v556: u32 = v555 << 1 as u64;
    let mut v557: u32 = v556 & 110u32;
    let mut v558: u32 = v555.wrapping_sub(v557);
    let mut v559: u32 = v553 << 16 as u64;
    let mut v560: u32 = v559.wrapping_add(463339520u32);
    let mut v561: u32 = v560 ^ 463339520u32;
    let mut v562: u32 = v561 << 1 as u64;
    let mut v563: u32 = v562 & 1279393792u32;
    let mut v564: u32 = v561.wrapping_add(639755273u32);
    let mut v565: u32 = v564.wrapping_sub(v563);
    let mut v566: u32 = v558 << 8 as u64;
    let mut v567: u32 = v566.wrapping_add(1174091520u32);
    let mut v568: u32 = v567 ^ 1174091520u32;
    let mut v569: u32 = v568 << 1 as u64;
    let mut v570: u32 = v569 & 2700099584u32;
    let mut v571: u32 = v568.wrapping_add(1350049928u32);
    let mut v572: u32 = v571.wrapping_sub(v570);
    let mut v573: u32 = v565 ^ 639755273u32;
    let mut v574: u32 = v572 ^ 1350049928u32;
    let mut v575: u32 = v573 | v574;
    let mut v576: u32 = v575 << 1 as u64;
    let mut v577: u32 = v576 & 3145053066u32;
    let mut v578: u32 = v575.wrapping_add(1572526533u32);
    let mut v579: u32 = v578.wrapping_sub(v577);
    let mut v580: u32 = v546 << 8 as u64;
    let mut v581: u32 = v580.wrapping_add(3151475712u32);
    let mut v582: u32 = v581 ^ 3151475712u32;
    let mut v583: u32 = v582 << 1 as u64;
    let mut v584: u32 = v583 & 1632226816u32;
    let mut v585: u32 = v582.wrapping_add(816113481u32);
    let mut v586: u32 = v585.wrapping_sub(v584);
    let mut v587: u64 = v6
        .wrapping_add(18446744073709551064 as u64);
    let mut v588: u64 = prefix_read_sized::<8>(ctx, v587);
    let mut v589: u32 = v588 as u32;
    let mut v590: u32 = v589 ^ 50u32;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 174u32;
    let mut v593: u32 = v590.wrapping_add(769187927u32);
    let mut v594: u32 = v593.wrapping_sub(v592);
    let mut v595: u32 = v579 ^ 1572526533u32;
    let mut v596: u32 = v594 ^ 769187927u32;
    let mut v597: u32 = v595 | v596;
    let mut v598: u32 = v597 << 1 as u64;
    let mut v599: u32 = v598 & 12939922u32;
    let mut v600: u32 = v597.wrapping_sub(v599);
    let mut v601: u32 = v600 << 8 as u64;
    let mut v602: u32 = v601.wrapping_add(1656310016u32);
    let mut v603: u32 = v602 ^ 1656310016u32;
    let mut v604: u32 = v603 << 1 as u64;
    let mut v605: u32 = v604 & 1534690816u32;
    let mut v606: u32 = v603.wrapping_add(767345515u32);
    let mut v607: u32 = v606.wrapping_sub(v605);
    let mut v608: u64 = v6
        .wrapping_add(18446744073709551104 as u64);
    let mut v609: u64 = prefix_read_sized::<8>(ctx, v608);
    let mut v610: u32 = v609 as u32;
    let mut v611: u32 = v610 ^ 50u32;
    let mut v612: u32 = v611 << 1 as u64;
    let mut v613: u32 = v612 & 262u32;
    let mut v614: u32 = v611.wrapping_add(59428483u32);
    let mut v615: u32 = v614.wrapping_sub(v613);
    let mut v616: u32 = v607 ^ 767345515u32;
    let mut v617: u32 = v615 ^ 59428483u32;
    let mut v618: u32 = v616 | v617;
    let mut v619: u64 = v618 as u64;
    prefix_write_sized::<8>(ctx, v297, v619);
    let mut v621: u64 = v6
        .wrapping_add(18446744073709551048 as u64);
    let mut v622: u64 = prefix_read_sized::<8>(ctx, v621);
    let mut v623: u32 = v622 as u32;
    let mut v624: u32 = v623 ^ 50u32;
    let mut v625: u32 = v624 << 1 as u64;
    let mut v626: u32 = v625 & 346u32;
    let mut v627: u32 = v624.wrapping_add(496606125u32);
    let mut v628: u32 = v627.wrapping_sub(v626);
    let mut v629: u32 = v586 ^ 816113481u32;
    let mut v630: u32 = v628 ^ 496606125u32;
    let mut v631: u32 = v629 | v630;
    let mut v632: u64 = v631 as u64;
    prefix_write_sized::<8>(ctx, v304, v632);
    let mut v634: u32 = v19 as u32;
    let mut v635: u32 = v634 ^ 50u32;
    let mut v636: u32 = v635 << 1 as u64;
    let mut v637: u32 = v636 & 234u32;
    let mut v638: u32 = v635.wrapping_sub(v637);
    let mut v639: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    let mut v640: u64 = prefix_read_sized::<8>(ctx, v639);
    let mut v641: u32 = v640 as u32;
    let mut v642: u32 = v641 ^ 50u32;
    let mut v643: u32 = v642 << 1 as u64;
    let mut v644: u32 = v643 & 330u32;
    let mut v645: u32 = v642.wrapping_sub(v644);
    let mut v646: u32 = v638 << 16 as u64;
    let mut v647: u32 = v646.wrapping_add(2608136192u32);
    let mut v648: u32 = v647 ^ 2608136192u32;
    let mut v649: u32 = v648 << 1 as u64;
    let mut v650: u32 = v649 & 180355072u32;
    let mut v651: u32 = v648.wrapping_add(90183412u32);
    let mut v652: u32 = v651.wrapping_sub(v650);
    let mut v653: u32 = v645 << 8 as u64;
    let mut v654: u32 = v653.wrapping_add(1123919104u32);
    let mut v655: u32 = v654 ^ 1123919104u32;
    let mut v656: u32 = v655 << 1 as u64;
    let mut v657: u32 = v656 & 3444258304u32;
    let mut v658: u32 = v655.wrapping_add(1722129306u32);
    let mut v659: u32 = v658.wrapping_sub(v657);
    let mut v660: u32 = v652 ^ 90183412u32;
    let mut v661: u32 = v659 ^ 1722129306u32;
    let mut v662: u32 = v661 | v660;
    let mut v663: u32 = v662 << 1 as u64;
    let mut v664: u32 = v663 & 3319081186u32;
    let mut v665: u32 = v662.wrapping_add(1659540593u32);
    let mut v666: u32 = v665.wrapping_sub(v664);
    let mut v667: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    let mut v668: u64 = prefix_read_sized::<8>(ctx, v667);
    let mut v669: u32 = v668 as u32;
    let mut v670: u32 = v669 ^ 50u32;
    let mut v671: u32 = v670 << 1 as u64;
    let mut v672: u32 = v671 & 30u32;
    let mut v673: u32 = v670.wrapping_add(604279055u32);
    let mut v674: u32 = v673.wrapping_sub(v672);
    let mut v675: u32 = v666 ^ 1659540593u32;
    let mut v676: u32 = v674 ^ 604279055u32;
    let mut v677: u32 = v675 | v676;
    let mut v678: u32 = v677 << 1 as u64;
    let mut v679: u32 = v678 & 6156502u32;
    let mut v680: u32 = v677.wrapping_sub(v679);
    let mut v681: u32 = v680 << 8 as u64;
    let mut v682: u32 = v681.wrapping_add(2935515904u32);
    let mut v683: u32 = v682 ^ 2935515904u32;
    let mut v684: u32 = v683 << 1 as u64;
    let mut v685: u32 = v684 & 3875418112u32;
    let mut v686: u32 = v683.wrapping_add(1937709145u32);
    let mut v687: u32 = v686.wrapping_sub(v685);
    let mut v688: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    let mut v689: u64 = prefix_read_sized::<8>(ctx, v688);
    let mut v690: u32 = v689 as u32;
    let mut v691: u32 = v690 ^ 50u32;
    let mut v692: u32 = v691 << 1 as u64;
    let mut v693: u32 = v692 & 352u32;
    let mut v694: u32 = v691.wrapping_add(108516272u32);
    let mut v695: u32 = v694.wrapping_sub(v693);
    let mut v696: u32 = v687 ^ 1937709145u32;
    let mut v697: u32 = v695 ^ 108516272u32;
    let mut v698: u32 = v696 | v697;
    let mut v699: u64 = v698 as u64;
    let mut v700: u64 = v6
        .wrapping_add(18446744073709550352 as u64);
    prefix_write_sized::<8>(ctx, v700, v699);
    let mut v702: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    let mut v703: u64 = prefix_read_sized::<8>(ctx, v702);
    let mut v704: u32 = v703 as u32;
    let mut v705: u32 = v704 ^ 50u32;
    let mut v706: u32 = v705 << 1 as u64;
    let mut v707: u32 = v706 & 65524u32;
    let mut v708: u32 = v705.wrapping_sub(v707);
    let mut v709: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    let mut v710: u64 = prefix_read_sized::<8>(ctx, v709);
    let mut v711: u32 = v710 as u32;
    let mut v712: u32 = v711 ^ 50u32;
    let mut v713: u32 = v712 << 1 as u64;
    let mut v714: u32 = v713 & 16777146u32;
    let mut v715: u32 = v712.wrapping_sub(v714);
    let mut v716: u32 = v708 << 16 as u64;
    let mut v717: u32 = v716.wrapping_add(1710882816u32);
    let mut v718: u32 = v717 ^ 1710882816u32;
    let mut v719: u32 = v718 << 1 as u64;
    let mut v720: u32 = v719 & 1243480064u32;
    let mut v721: u32 = v718.wrapping_add(621781729u32);
    let mut v722: u32 = v721.wrapping_sub(v720);
    let mut v723: u32 = v715 << 8 as u64;
    let mut v724: u32 = v723.wrapping_add(1483201792u32);
    let mut v725: u32 = v724 ^ 1483201792u32;
    let mut v726: u32 = v725 << 1 as u64;
    let mut v727: u32 = v726 & 318768640u32;
    let mut v728: u32 = v725.wrapping_add(159384402u32);
    let mut v729: u32 = v728.wrapping_sub(v727);
    let mut v730: u32 = v722 ^ 621781729u32;
    let mut v731: u32 = v729 ^ 159384402u32;
    let mut v732: u32 = v731 | v730;
    let mut v733: u32 = v732 << 1 as u64;
    let mut v734: u32 = v733 & 1161368834u32;
    let mut v735: u32 = v732.wrapping_add(580684417u32);
    let mut v736: u32 = v735.wrapping_sub(v734);
    let mut v737: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    let mut v738: u64 = prefix_read_sized::<8>(ctx, v737);
    let mut v739: u32 = v738 as u32;
    let mut v740: u32 = v739 ^ 50u32;
    let mut v741: u32 = v740 << 1 as u64;
    let mut v742: u32 = v741 & 186u32;
    let mut v743: u32 = v740.wrapping_add(191039581u32);
    let mut v744: u32 = v743.wrapping_sub(v742);
    let mut v745: u32 = v736 ^ 580684417u32;
    let mut v746: u32 = v744 ^ 191039581u32;
    let mut v747: u32 = v745 | v746;
    let mut v748: u32 = v747 << 1 as u64;
    let mut v749: u32 = v748 & 4865420u32;
    let mut v750: u32 = v747.wrapping_sub(v749);
    let mut v751: u32 = v750 << 8 as u64;
    let mut v752: u32 = v751.wrapping_add(622773760u32);
    let mut v753: u32 = v752 ^ 622773760u32;
    let mut v754: u32 = v753 << 1 as u64;
    let mut v755: u32 = v754 & 3588584960u32;
    let mut v756: u32 = v753.wrapping_add(1794292729u32);
    let mut v757: u32 = v756.wrapping_sub(v755);
    let mut v758: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    let mut v759: u64 = prefix_read_sized::<8>(ctx, v758);
    let mut v760: u32 = v759 as u32;
    let mut v761: u32 = v760 ^ 50u32;
    let mut v762: u32 = v761 << 1 as u64;
    let mut v763: u32 = v762 & 198u32;
    let mut v764: u32 = v761.wrapping_add(793789283u32);
    let mut v765: u32 = v764.wrapping_sub(v763);
    let mut v766: u32 = v757 ^ 1794292729u32;
    let mut v767: u32 = v765 ^ 793789283u32;
    let mut v768: u32 = v766 | v767;
    let mut v769: u64 = v768 as u64;
    let mut v770: u64 = v6
        .wrapping_add(18446744073709550320 as u64);
    prefix_write_sized::<8>(ctx, v770, v769);
    let mut v772: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    let mut v773: u64 = prefix_read_sized::<8>(ctx, v772);
    let mut v774: u64 = v773 & (4294967295 as u64);
    let mut v775: u64 = v774 ^ (50 as u64);
    let mut v776: u64 = v775 << 1 as u64;
    let mut v777: u64 = v776 & (306 as u64);
    let mut v778: u64 = v775.wrapping_sub(v777);
    let mut v779: u32 = v778 as u32;
    let mut v780: u32 = v779.wrapping_add(142018969u32);
    let mut v781: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    let mut v782: u64 = prefix_read_sized::<8>(ctx, v781);
    let mut v783: u32 = v782 as u32;
    let mut v784: u32 = v783 ^ 50u32;
    let mut v785: u32 = v784 << 1 as u64;
    let mut v786: u32 = v785 & 380u32;
    let mut v787: u32 = v784.wrapping_sub(v786);
    let mut v788: u32 = v787.wrapping_add(190u32);
    let mut v789: u32 = 1u32.wrapping_sub(v787);
    let mut v790: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    let mut v791: u64 = prefix_read_sized::<8>(ctx, v790);
    let mut v792: u32 = v791 as u32;
    let mut v793: u32 = v792 ^ 50u32;
    let mut v794: u32 = v793 << 1 as u64;
    let mut v795: u32 = v794 & 16777206u32;
    let mut v796: u32 = v793.wrapping_sub(v795);
    let mut v797: u32 = v796 << 8 as u64;
    let mut v798: u32 = v797.wrapping_add(2831678208u32);
    let mut v799: u32 = v798 ^ 2831678208u32;
    let mut v800: u32 = v799 << 1 as u64;
    let mut v801: u32 = v800 & 2160932352u32;
    let mut v802: u32 = v799.wrapping_add(1080466270u32);
    let mut v803: u32 = v802.wrapping_sub(v801);
    let mut v804: u32 = v789 & 16u32;
    let mut v805: u32 = v803 ^ 1080466270u32;
    let mut v806: u32 = v805 | v804;
    let mut v807: u32 = v806 << 1 as u64;
    let mut v808: u32 = v807 & 3955876926u32;
    let mut v809: u32 = v806.wrapping_add(1977938463u32);
    let mut v810: u32 = v809.wrapping_sub(v808);
    let mut v811: u32 = v788 & 239u32;
    let mut v812: u32 = v811 ^ 201u32;
    let mut v813: u32 = v812 << 1 as u64;
    let mut v814: u32 = v813 & 320u32;
    let mut v815: u32 = v812.wrapping_add(1324964512u32);
    let mut v816: u32 = v815.wrapping_sub(v814);
    let mut v817: u32 = v816 ^ 216896436u32;
    let mut v818: u32 = v817 << 1 as u64;
    let mut v819: u32 = v818 & 2149684658u32;
    let mut v820: u32 = v817.wrapping_add(2086329049u32);
    let mut v821: u32 = v820.wrapping_sub(v819);
    let mut v822: u32 = v821 ^ 1045304234u32;
    let mut v823: u32 = v810 ^ 1977938463u32;
    let mut v824: u32 = v823 | v822;
    let mut v825: u32 = v824 << 1 as u64;
    let mut v826: u32 = v825 & 10084u32;
    let mut v827: u32 = v824.wrapping_sub(v826);
    let mut v828: u32 = v17 as u32;
    let mut v829: u32 = v828 ^ 50u32;
    let mut v830: u32 = v829 << 1 as u64;
    let mut v831: u32 = v830 & 188u32;
    let mut v832: u32 = v829.wrapping_sub(v831);
    let mut v833: u32 = v827 << 16 as u64;
    let mut v834: u32 = v833.wrapping_add(330432512u32);
    let mut v835: u32 = v834 ^ 330432512u32;
    let mut v836: u32 = v827 << 17 as u64;
    let mut v837: u32 = v836.wrapping_add(660865024u32);
    let mut v838: u32 = v837 & 2426011648u32;
    let mut v839: u32 = v832 << 8 as u64;
    let mut v840: u32 = v839.wrapping_add(331767296u32);
    let mut v841: u32 = v840 ^ 331767296u32;
    let mut v842: u32 = v841 << 1 as u64;
    let mut v843: u32 = v842 & 3281957888u32;
    let mut v844: u32 = v841.wrapping_add(1640979056u32);
    let mut v845: u32 = v844.wrapping_sub(v843);
    let mut v846: u32 = v835.wrapping_sub(v838);
    let mut v847: u32 = v846.wrapping_add(1213013884u32);
    let mut v848: u32 = v847 ^ 1213013884u32;
    let mut v849: u32 = v845 ^ 1640979056u32;
    let mut v850: u32 = v848 | v849;
    let mut v851: u32 = v850 << 1 as u64;
    let mut v852: u32 = v851 & 2462644672u32;
    let mut v853: u32 = v850.wrapping_add(1231322336u32);
    let mut v854: u32 = v853.wrapping_sub(v852);
    let mut v855: u32 = v854 ^ 1231322336u32;
    let mut v856: u32 = v780 ^ 142018969u32;
    let mut v857: u32 = v855 | v856;
    let mut v858: u64 = v857 as u64;
    prefix_write_sized::<8>(ctx, v40, v858);
    let mut v860: u32 = v14 as u32;
    let mut v861: u32 = v860 ^ 50u32;
    let mut v862: u32 = v861 << 1 as u64;
    let mut v863: u32 = v862 & 16777204u32;
    let mut v864: u32 = v861.wrapping_sub(v863);
    let mut v865: u32 = v112 << 16 as u64;
    let mut v866: u32 = v865 ^ 3704815616u32;
    let mut v867: u32 = v866 << 1 as u64;
    let mut v868: u32 = v867 & 787742720u32;
    let mut v869: u32 = v866.wrapping_add(393909550u32);
    let mut v870: u32 = v869.wrapping_sub(v868);
    let mut v871: u32 = v864 << 8 as u64;
    let mut v872: u32 = v871.wrapping_add(2174941696u32);
    let mut v873: u32 = v872 ^ 2174941696u32;
    let mut v874: u32 = v873 << 1 as u64;
    let mut v875: u32 = v874 & 2011246592u32;
    let mut v876: u32 = v873.wrapping_add(1005623397u32);
    let mut v877: u32 = v876.wrapping_sub(v875);
    let mut v878: u32 = v870 ^ 393909550u32;
    let mut v879: u32 = v877 ^ 1005623397u32;
    let mut v880: u32 = v879 | v878;
    let mut v881: u32 = v880 << 1 as u64;
    let mut v882: u32 = v881 & 7116214u32;
    let mut v883: u32 = v880.wrapping_add(3558107u32);
    let mut v884: u32 = v883.wrapping_sub(v882);
    let mut v885: u32 = v884 ^ 3558107u32;
    let mut v886: u32 = v219 ^ 866430481u32;
    let mut v887: u32 = v886 | v885;
    let mut v888: u32 = v887 << 1 as u64;
    let mut v889: u32 = v888 & 6464406u32;
    let mut v890: u32 = v887.wrapping_sub(v889);
    let mut v891: u32 = v890 << 8 as u64;
    let mut v892: u32 = v891.wrapping_add(827443968u32);
    let mut v893: u32 = v892 ^ 827443968u32;
    let mut v894: u32 = v893 << 1 as u64;
    let mut v895: u32 = v894 & 3363261952u32;
    let mut v896: u32 = v893.wrapping_add(1681631017u32);
    let mut v897: u32 = v896.wrapping_sub(v895);
    let mut v898: u32 = v146 ^ 2099295572u32;
    let mut v899: u32 = v155 ^ 1163832317u32;
    let mut v900: u32 = v898 | v899;
    let mut v901: u64 = v900 as u64;
    prefix_write_sized::<8>(ctx, v233, v901);
    let mut v903: u32 = v897 ^ 1681631017u32;
    let mut v904: u32 = v903 | v899;
    let mut v905: u64 = v904 as u64;
    prefix_write_sized::<8>(ctx, v33, v905);
    let mut v907: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    let mut v908: u64 = prefix_read_sized::<8>(ctx, v907);
    let mut v909: u64 = v908
        .wrapping_add(228 as u64);
    let mut v910: u64 = prefix_read_sized::<1>(ctx, v909);
    let mut v911: u32 = v910 as u32;
    let mut v912: u32 = v911 & 255u32;
    let mut v913: u32 = v912 ^ 50u32;
    let mut v914: u32 = v913 << 1 as u64;
    let mut v915: u32 = v914 & 32u32;
    let mut v916: u32 = v913.wrapping_sub(v915);
    let mut v917: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    let mut v918: u64 = prefix_read_sized::<8>(ctx, v917);
    let mut v919: u64 = v918
        .wrapping_add(1821 as u64);
    let mut v920: u64 = prefix_read_sized::<1>(ctx, v919);
    let mut v921: u32 = v920 as u32;
    let mut v922: u32 = v921 & 255u32;
    let mut v923: u32 = v922 ^ 50u32;
    let mut v924: u32 = v923 << 1 as u64;
    let mut v925: u32 = v924 & 44u32;
    let mut v926: u32 = v923.wrapping_sub(v925);
    let mut v927: u32 = v916 << 16 as u64;
    let mut v928: u32 = v927.wrapping_add(3792699392u32);
    let mut v929: u32 = v928 ^ 3792699392u32;
    let mut v930: u32 = v929 & 867368960u32;
    let mut v931: u32 = v928 & 2097152u32;
    let mut v932: u32 = v930 ^ v931;
    let mut v933: u32 = v929.wrapping_add(865331620u32);
    let mut v934: u32 = v932 << 1 as u64;
    let mut v935: u32 = v933.wrapping_sub(v934);
    let mut v936: u32 = v926 << 8 as u64;
    let mut v937: u32 = v936.wrapping_add(3119060480u32);
    let mut v938: u32 = v937 ^ 3119060480u32;
    let mut v939: u32 = v938 << 1 as u64;
    let mut v940: u32 = v939 & 15292928u32;
    let mut v941: u32 = v938.wrapping_add(1081388293u32);
    let mut v942: u32 = v941.wrapping_sub(v940);
    let mut v943: u32 = v935 ^ 865331620u32;
    let mut v944: u32 = v942 ^ 1081388293u32;
    let mut v945: u32 = v944 | v943;
    let mut v946: u32 = v945 << 1 as u64;
    let mut v947: u32 = v946 & 1524140218u32;
    let mut v948: u32 = v945.wrapping_add(762070109u32);
    let mut v949: u32 = v948.wrapping_sub(v947);
    let mut v950: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    let mut v951: u64 = prefix_read_sized::<8>(ctx, v950);
    let mut v952: u64 = v951
        .wrapping_add(1548 as u64);
    let mut v953: u64 = prefix_read_sized::<1>(ctx, v952);
    let mut v954: u32 = v953 as u32;
    let mut v955: u32 = v954 & 255u32;
    let mut v956: u32 = v955 ^ 50u32;
    let mut v957: u32 = v956 << 1 as u64;
    let mut v958: u32 = v957 & 206u32;
    let mut v959: u32 = v956.wrapping_add(738809191u32);
    let mut v960: u32 = v959.wrapping_sub(v958);
    let mut v961: u32 = v949 ^ 762070109u32;
    let mut v962: u32 = v960 ^ 738809191u32;
    let mut v963: u32 = v961 | v962;
    let mut v964: u32 = v963 << 1 as u64;
    let mut v965: u32 = v964 & 3526836u32;
    let mut v966: u32 = v963.wrapping_sub(v965);
    let mut v967: u32 = v966 << 8 as u64;
    let mut v968: u32 = v967.wrapping_add(451435008u32);
    let mut v969: u32 = v968 ^ 451435008u32;
    let mut v970: u32 = v969 << 1 as u64;
    let mut v971: u32 = v970 & 3941768192u32;
    let mut v972: u32 = v969.wrapping_add(1970884207u32);
    let mut v973: u32 = v972.wrapping_sub(v971);
    let mut v974: u64 = v951
        .wrapping_add(1381 as u64);
    let mut v975: u64 = prefix_read_sized::<1>(ctx, v974);
    let mut v976: u32 = v975 as u32;
    let mut v977: u32 = v976 & 255u32;
    let mut v978: u32 = v977 ^ 50u32;
    let mut v979: u32 = v978 << 1 as u64;
    let mut v980: u32 = v979 & 192u32;
    let mut v981: u32 = v978.wrapping_add(1610638176u32);
    let mut v982: u32 = v981.wrapping_sub(v980);
    let mut v983: u32 = v973 ^ 1970884207u32;
    let mut v984: u32 = v982 ^ 1610638176u32;
    let mut v985: u32 = v983 | v984;
    let mut v986: u64 = v985 as u64;
    prefix_write_sized::<8>(ctx, v270, v986);
    let mut v988: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v989: u64 = prefix_read_sized::<8>(ctx, v988);
    let mut v990: u64 = v989
        .wrapping_add(5758 as u64);
    let mut v991: u64 = prefix_read_sized::<1>(ctx, v990);
    let mut v992: u32 = v991 as u32;
    let mut v993: u32 = v992 & 255u32;
    let mut v994: u32 = v993 ^ 50u32;
    let mut v995: u32 = v994 << 1 as u64;
    let mut v996: u32 = v995 & 334u32;
    let mut v997: u32 = v994.wrapping_sub(v996);
    let mut v998: u64 = v918
        .wrapping_add(5553 as u64);
    let mut v999: u64 = prefix_read_sized::<1>(ctx, v998);
    let mut v1000: u32 = v999 as u32;
    let mut v1001: u32 = v1000 & 255u32;
    let mut v1002: u32 = v1001 ^ 50u32;
    let mut v1003: u32 = v1002 << 1 as u64;
    let mut v1004: u32 = v1003 & 230u32;
    let mut v1005: u32 = v1002.wrapping_sub(v1004);
    let mut v1006: u32 = v997 << 16 as u64;
    let mut v1007: u32 = v1006.wrapping_add(2527526912u32);
    let mut v1008: u32 = v1007 ^ 2527526912u32;
    let mut v1009: u32 = v1008 << 1 as u64;
    let mut v1010: u32 = v1009 & 1708916736u32;
    let mut v1011: u32 = v1008.wrapping_add(854470317u32);
    let mut v1012: u32 = v1011.wrapping_sub(v1010);
    let mut v1013: u32 = v1005 << 8 as u64;
    let mut v1014: u32 = v1013.wrapping_add(198472448u32);
    let mut v1015: u32 = v1014 ^ 198472448u32;
    let mut v1016: u32 = v1015 << 1 as u64;
    let mut v1017: u32 = v1016 & 438904832u32;
    let mut v1018: u32 = v1015.wrapping_add(219452425u32);
    let mut v1019: u32 = v1018.wrapping_sub(v1017);
    let mut v1020: u32 = v1012 ^ 854470317u32;
    let mut v1021: u32 = v1019 ^ 219452425u32;
    let mut v1022: u32 = v1021 | v1020;
    let mut v1023: u32 = v1022 << 1 as u64;
    let mut v1024: u32 = v1023 & 633637288u32;
    let mut v1025: u32 = v1022.wrapping_add(316818644u32);
    let mut v1026: u32 = v1025.wrapping_sub(v1024);
    let mut v1027: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v1028: u64 = prefix_read_sized::<8>(ctx, v1027);
    let mut v1029: u64 = v1028
        .wrapping_add(1434 as u64);
    let mut v1030: u64 = prefix_read_sized::<1>(ctx, v1029);
    let mut v1031: u32 = v1030 as u32;
    let mut v1032: u32 = v1031 & 255u32;
    let mut v1033: u32 = v1032 ^ 50u32;
    let mut v1034: u32 = v1033 << 1 as u64;
    let mut v1035: u32 = v1034 & 294u32;
    let mut v1036: u32 = v1033.wrapping_add(785858963u32);
    let mut v1037: u32 = v1036.wrapping_sub(v1035);
    let mut v1038: u32 = v1026 ^ 316818644u32;
    let mut v1039: u32 = v1037 ^ 785858963u32;
    let mut v1040: u32 = v1038 | v1039;
    let mut v1041: u32 = v1040 << 1 as u64;
    let mut v1042: u32 = v1041 & 4233212u32;
    let mut v1043: u32 = v1040.wrapping_sub(v1042);
    let mut v1044: u32 = v1043 << 8 as u64;
    let mut v1045: u32 = v1044.wrapping_add(2689334784u32);
    let mut v1046: u32 = v1045 ^ 2689334784u32;
    let mut v1047: u32 = v1046 << 1 as u64;
    let mut v1048: u32 = v1047 & 3807563776u32;
    let mut v1049: u32 = v1046.wrapping_add(1903781997u32);
    let mut v1050: u32 = v1049.wrapping_sub(v1048);
    let mut v1051: u64 = v6
        .wrapping_add(18446744073709551464 as u64);
    let mut v1052: u64 = prefix_read_sized::<8>(ctx, v1051);
    let mut v1053: u64 = v1052
        .wrapping_add(926 as u64);
    let mut v1054: u64 = prefix_read_sized::<1>(ctx, v1053);
    let mut v1055: u64 = v1054 & (255 as u64);
    let mut v1056: u64 = v1055 ^ (50 as u64);
    let mut v1057: u64 = v1056 << 1 as u64;
    let mut v1058: u64 = v1057 & (354 as u64);
    let mut v1059: u64 = v1056.wrapping_sub(v1058);
    let mut v1060: u32 = v1059 as u32;
    let mut v1061: u32 = v1060.wrapping_add(356395441u32);
    let mut v1062: u32 = v1050 ^ 1903781997u32;
    let mut v1063: u32 = v1061 ^ 356395441u32;
    let mut v1064: u32 = v1062 | v1063;
    let mut v1065: u64 = v1064 as u64;
    let mut v1066: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v1067: u64 = prefix_read_sized::<8>(ctx, v1066);
    let mut v1068: u64 = v1067
        .wrapping_add(3634 as u64);
    let mut v1069: u64 = prefix_read_sized::<1>(ctx, v1068);
    let mut v1070: u32 = v1069 as u32;
    let mut v1071: u32 = v1070 & 255u32;
    let mut v1072: u32 = v1071 ^ 50u32;
    let mut v1073: u32 = v1072 << 1 as u64;
    let mut v1074: u32 = v1073 & 148u32;
    let mut v1075: u32 = v1072.wrapping_sub(v1074);
    let mut v1076: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v1077: u64 = prefix_read_sized::<8>(ctx, v1076);
    let mut v1078: u64 = v1077
        .wrapping_add(2534 as u64);
    let mut v1079: u64 = prefix_read_sized::<1>(ctx, v1078);
    let mut v1080: u32 = v1079 as u32;
    let mut v1081: u32 = v1080 & 255u32;
    let mut v1082: u32 = v1081 ^ 50u32;
    let mut v1083: u32 = v1082 << 1 as u64;
    let mut v1084: u32 = v1083 & 48u32;
    let mut v1085: u32 = v1082.wrapping_sub(v1084);
    let mut v1086: u32 = v1075 << 16 as u64;
    let mut v1087: u32 = v1086.wrapping_add(1430913024u32);
    let mut v1088: u32 = v1087 ^ 1430913024u32;
    let mut v1089: u32 = v1088 << 1 as u64;
    let mut v1090: u32 = v1089 & 1288962048u32;
    let mut v1091: u32 = v1088.wrapping_add(1718263205u32);
    let mut v1092: u32 = v1091.wrapping_sub(v1090);
    let mut v1093: u32 = v1085 << 8 as u64;
    let mut v1094: u32 = v1093.wrapping_add(3005356032u32);
    let mut v1095: u32 = v1094 ^ 3005356032u32;
    let mut v1096: u32 = v1095 << 1 as u64;
    let mut v1097: u32 = v1096 & 139710976u32;
    let mut v1098: u32 = v1095.wrapping_add(69855716u32);
    let mut v1099: u32 = v1098.wrapping_sub(v1097);
    let mut v1100: u32 = v1092 ^ 1718263205u32;
    let mut v1101: u32 = v1099 ^ 69855716u32;
    let mut v1102: u32 = v1101 | v1100;
    let mut v1103: u32 = v1102 << 1 as u64;
    let mut v1104: u32 = v1103 & 1424726716u32;
    let mut v1105: u32 = v1102.wrapping_add(712363358u32);
    let mut v1106: u32 = v1105.wrapping_sub(v1104);
    let mut v1107: u64 = v918
        .wrapping_add(61 as u64);
    let mut v1108: u64 = prefix_read_sized::<1>(ctx, v1107);
    let mut v1109: u64 = v1108 & (255 as u64);
    let mut v1110: u64 = v1109 ^ (50 as u64);
    let mut v1111: u64 = v1110 << 1 as u64;
    let mut v1112: u64 = v1111 & (364 as u64);
    let mut v1113: u64 = v1110.wrapping_sub(v1112);
    let mut v1114: u32 = v1113 as u32;
    let mut v1115: u32 = v1114.wrapping_add(893903286u32);
    let mut v1116: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    let mut v1117: u64 = prefix_read_sized::<8>(ctx, v1116);
    let mut v1118: u64 = v1117
        .wrapping_add(2610 as u64);
    let mut v1119: u64 = prefix_read_sized::<1>(ctx, v1118);
    let mut v1120: u32 = v1119 as u32;
    let mut v1121: u32 = v1120 & 255u32;
    let mut v1122: u32 = v1121 ^ 50u32;
    let mut v1123: u32 = v1122 << 1 as u64;
    let mut v1124: u32 = v1123 & 28u32;
    let mut v1125: u32 = v1122.wrapping_add(1687488270u32);
    let mut v1126: u32 = v1125.wrapping_sub(v1124);
    let mut v1127: u32 = v1106 ^ 712363358u32;
    let mut v1128: u32 = v1126 ^ 1687488270u32;
    let mut v1129: u32 = v1127 | v1128;
    let mut v1130: u32 = v1129 << 1 as u64;
    let mut v1131: u32 = v1130 & 6647096u32;
    let mut v1132: u32 = v1129.wrapping_sub(v1131);
    let mut v1133: u32 = v1132 << 8 as u64;
    let mut v1134: u32 = v1133.wrapping_add(2998311936u32);
    let mut v1135: u32 = v1134 ^ 2998311936u32;
    let mut v1136: u32 = v1135 << 1 as u64;
    let mut v1137: u32 = v1136 & 2916286976u32;
    let mut v1138: u32 = v1135.wrapping_add(1458143741u32);
    let mut v1139: u32 = v1138.wrapping_sub(v1137);
    let mut v1140: u32 = v1139 ^ 1458143741u32;
    let mut v1141: u32 = v1115 ^ 893903286u32;
    let mut v1142: u32 = v1140 | v1141;
    let mut v1143: u64 = v1142 as u64;
    let mut v1144: u64 = v6
        .wrapping_add(18446744073709551264 as u64);
    let mut v1145: u64 = prefix_read_sized::<8>(ctx, v1144);
    let mut v1146: u64 = v1145
        .wrapping_add(3361 as u64);
    let mut v1147: u64 = prefix_read_sized::<1>(ctx, v1146);
    let mut v1148: u32 = v1147 as u32;
    let mut v1149: u32 = v1148 & 255u32;
    let mut v1150: u32 = v1149 ^ 50u32;
    let mut v1151: u32 = v1150 << 1 as u64;
    let mut v1152: u32 = v1151 & 458u32;
    let mut v1153: u32 = v1150.wrapping_add(1110938597u32);
    let mut v1154: u32 = v1153.wrapping_sub(v1152);
    let mut v1155: u64 = v1028
        .wrapping_add(3983 as u64);
    let mut v1156: u64 = prefix_read_sized::<1>(ctx, v1155);
    let mut v1157: u32 = v1156 as u32;
    let mut v1158: u32 = v1157 & 255u32;
    let mut v1159: u32 = v1158 ^ 50u32;
    let mut v1160: u32 = v1159 << 1 as u64;
    let mut v1161: u32 = v1160 & 192u32;
    let mut v1162: u32 = v1159.wrapping_sub(v1161);
    let mut v1163: u64 = v1077
        .wrapping_add(4605 as u64);
    let mut v1164: u64 = prefix_read_sized::<1>(ctx, v1163);
    let mut v1165: u32 = v1164 as u32;
    let mut v1166: u32 = v1165 & 255u32;
    let mut v1167: u32 = v1166 ^ 50u32;
    let mut v1168: u32 = v1167 << 1 as u64;
    let mut v1169: u32 = v1168 & 126u32;
    let mut v1170: u32 = v1167.wrapping_sub(v1169);
    let mut v1171: u32 = v1162 << 16 as u64;
    let mut v1172: u32 = v1171.wrapping_add(3143630848u32);
    let mut v1173: u32 = v1172 ^ 3143630848u32;
    let mut v1174: u32 = v1173 << 1 as u64;
    let mut v1175: u32 = v1174 & 554303488u32;
    let mut v1176: u32 = v1173.wrapping_add(277196049u32);
    let mut v1177: u32 = v1176.wrapping_sub(v1175);
    let mut v1178: u32 = v1170 << 8 as u64;
    let mut v1179: u32 = v1178.wrapping_add(2682732288u32);
    let mut v1180: u32 = v1179 ^ 2682732288u32;
    let mut v1181: u32 = v1180 << 1 as u64;
    let mut v1182: u32 = v1181 & 1759212544u32;
    let mut v1183: u32 = v1180.wrapping_add(879606272u32);
    let mut v1184: u32 = v1183.wrapping_sub(v1182);
    let mut v1185: u32 = v1177 ^ 277196049u32;
    let mut v1186: u32 = v1184 ^ 879606272u32;
    let mut v1187: u32 = v1186 | v1185;
    let mut v1188: u32 = v1187 << 1 as u64;
    let mut v1189: u32 = v1188 & 1056325202u32;
    let mut v1190: u32 = v1187.wrapping_add(528162601u32);
    let mut v1191: u32 = v1190.wrapping_sub(v1189);
    let mut v1192: u32 = v1191 ^ 528162601u32;
    let mut v1193: u32 = v1154 ^ 1110938597u32;
    let mut v1194: u32 = v1192 | v1193;
    let mut v1195: u32 = v1194 << 1 as u64;
    let mut v1196: u32 = v1195 & 13032424u32;
    let mut v1197: u32 = v1194.wrapping_sub(v1196);
    let mut v1198: u32 = v1197 << 8 as u64;
    let mut v1199: u32 = v1198.wrapping_add(3815633920u32);
    let mut v1200: u32 = v1199 ^ 3815633920u32;
    let mut v1201: u32 = v1200 << 1 as u64;
    let mut v1202: u32 = v1201 & 2737484288u32;
    let mut v1203: u32 = v1200.wrapping_add(1368742265u32);
    let mut v1204: u32 = v1203.wrapping_sub(v1202);
    let mut v1205: u64 = v6
        .wrapping_add(18446744073709551400 as u64);
    let mut v1206: u64 = prefix_read_sized::<8>(ctx, v1205);
    let mut v1207: u64 = v1206
        .wrapping_add(4787 as u64);
    let mut v1208: u64 = prefix_read_sized::<1>(ctx, v1207);
    let mut v1209: u64 = v1208 & (255 as u64);
    let mut v1210: u64 = v1209 ^ (50 as u64);
    let mut v1211: u64 = v1210 << 1 as u64;
    let mut v1212: u64 = v1211 & (38 as u64);
    let mut v1213: u64 = v1210.wrapping_sub(v1212);
    let mut v1214: u32 = v1213 as u32;
    let mut v1215: u32 = v1214.wrapping_add(1459100691u32);
    let mut v1216: u32 = v1204 ^ 1368742265u32;
    let mut v1217: u32 = v1215 ^ 1459100691u32;
    let mut v1218: u32 = v1216 | v1217;
    let mut v1219: u64 = v1218 as u64;
    let mut v1220: u64 = v1077
        .wrapping_add(3763 as u64);
    let mut v1221: u64 = prefix_read_sized::<1>(ctx, v1220);
    let mut v1222: u64 = v1221 & (255 as u64);
    let mut v1223: u64 = v1222 ^ (50 as u64);
    let mut v1224: u64 = v1223 << 1 as u64;
    let mut v1225: u64 = v1224 & (476 as u64);
    let mut v1226: u64 = v1223.wrapping_sub(v1225);
    let mut v1227: u32 = v1226 as u32;
    let mut v1228: u32 = v1227.wrapping_add(1679917550u32);
    let mut v1229: u64 = v1052
        .wrapping_add(2519 as u64);
    let mut v1230: u64 = prefix_read_sized::<1>(ctx, v1229);
    let mut v1231: u32 = v1230 as u32;
    let mut v1232: u32 = v1231 & 255u32;
    let mut v1233: u32 = v1232 ^ 50u32;
    let mut v1234: u32 = v1233 << 1 as u64;
    let mut v1235: u32 = v1234 & 96u32;
    let mut v1236: u32 = v1233.wrapping_sub(v1235);
    let mut v1237: u64 = v1077
        .wrapping_add(3596 as u64);
    let mut v1238: u64 = prefix_read_sized::<1>(ctx, v1237);
    let mut v1239: u32 = v1238 as u32;
    let mut v1240: u32 = v1239 & 255u32;
    let mut v1241: u32 = v1240 ^ 50u32;
    let mut v1242: u32 = v1240 << 1 as u64;
    let mut v1243: u32 = v1242 & 386u32;
    let mut v1244: u32 = v1241.wrapping_sub(v1243);
    let mut v1245: u32 = v1236 << 16 as u64;
    let mut v1246: u32 = v1245.wrapping_add(2133852160u32);
    let mut v1247: u32 = v1246 ^ 2133852160u32;
    let mut v1248: u32 = v1247 << 1 as u64;
    let mut v1249: u32 = v1248 & 1725300736u32;
    let mut v1250: u32 = v1247.wrapping_add(862713540u32);
    let mut v1251: u32 = v1250.wrapping_sub(v1249);
    let mut v1252: u32 = v1244 << 8 as u64;
    let mut v1253: u32 = v1252.wrapping_add(525058304u32);
    let mut v1254: u32 = v1253 ^ 525058304u32;
    let mut v1255: u32 = v1254 << 1 as u64;
    let mut v1256: u32 = v1255 & 1404870656u32;
    let mut v1257: u32 = v1254.wrapping_add(1776177385u32);
    let mut v1258: u32 = v1257.wrapping_sub(v1256);
    let mut v1259: u32 = v1251 ^ 862713540u32;
    let mut v1260: u32 = v1258 ^ 1776177385u32;
    let mut v1261: u32 = v1260 | v1259;
    let mut v1262: u32 = v1261 << 1 as u64;
    let mut v1263: u32 = v1262 & 355774648u32;
    let mut v1264: u32 = v1261.wrapping_add(177887324u32);
    let mut v1265: u32 = v1264.wrapping_sub(v1263);
    let mut v1266: u64 = v1028
        .wrapping_add(5667 as u64);
    let mut v1267: u64 = prefix_read_sized::<1>(ctx, v1266);
    let mut v1268: u32 = v1267 as u32;
    let mut v1269: u32 = v1268 & 255u32;
    let mut v1270: u64 = prefix_read_sized::<8>(ctx, v90);
    let mut v1271: u32 = v1269 ^ 50u32;
    let mut v1272: u32 = v1271 << 1 as u64;
    let mut v1273: u32 = v1272 & 448u32;
    let mut v1274: u32 = v1271.wrapping_add(352836064u32);
    let mut v1275: u32 = v1274.wrapping_sub(v1273);
    let mut v1276: u32 = v1265 ^ 177887324u32;
    let mut v1277: u32 = v1275 ^ 352836064u32;
    let mut v1278: u32 = v1276 | v1277;
    let mut v1279: u32 = v1278 << 1 as u64;
    let mut v1280: u32 = v1279 & 10908622u32;
    let mut v1281: u32 = v1278.wrapping_sub(v1280);
    let mut v1282: u32 = v1281 << 8 as u64;
    let mut v1283: u32 = v1282.wrapping_add(3543787264u32);
    let mut v1284: u32 = v1283 ^ 3543787264u32;
    let mut v1285: u32 = v1284 << 1 as u64;
    let mut v1286: u32 = v1285 & 407532032u32;
    let mut v1287: u32 = v1284.wrapping_add(203766251u32);
    let mut v1288: u32 = v1287.wrapping_sub(v1286);
    let mut v1289: u32 = v1288 ^ 203766251u32;
    let mut v1290: u32 = v1228 ^ 1679917550u32;
    let mut v1291: u32 = v1289 | v1290;
    let mut v1292: u64 = v1291 as u64;
    let mut v1293: u64 = v1077
        .wrapping_add(3505 as u64);
    let mut v1294: u64 = prefix_read_sized::<1>(ctx, v1293);
    let mut v1295: u32 = v1294 as u32;
    let mut v1296: u32 = v1295 & 255u32;
    let mut v1297: u32 = v1296 ^ 50u32;
    let mut v1298: u32 = v1297 << 1 as u64;
    let mut v1299: u32 = v1298 & 232u32;
    let mut v1300: u32 = v1297.wrapping_sub(v1299);
    let mut v1301: u64 = prefix_read_sized::<8>(ctx, v907);
    let mut v1302: u64 = v1301
        .wrapping_add(281 as u64);
    let mut v1303: u64 = prefix_read_sized::<1>(ctx, v1302);
    let mut v1304: u32 = v1303 as u32;
    let mut v1305: u32 = v1304 & 255u32;
    let mut v1306: u32 = v1305 ^ 50u32;
    let mut v1307: u32 = v1306 << 1 as u64;
    let mut v1308: u32 = v1307 & 150u32;
    let mut v1309: u32 = v1306.wrapping_sub(v1308);
    let mut v1310: u32 = v1300 << 16 as u64;
    let mut v1311: u32 = v1310.wrapping_add(846462976u32);
    let mut v1312: u32 = v1311 ^ 846462976u32;
    let mut v1313: u32 = v1312 << 1 as u64;
    let mut v1314: u32 = v1313 & 552337408u32;
    let mut v1315: u32 = v1312.wrapping_add(276189578u32);
    let mut v1316: u32 = v1315.wrapping_sub(v1314);
    let mut v1317: u32 = v1309 << 8 as u64;
    let mut v1318: u32 = v1317.wrapping_add(3939715840u32);
    let mut v1319: u32 = v1318 ^ 3939715840u32;
    let mut v1320: u32 = v1319 << 1 as u64;
    let mut v1321: u32 = v1320 & 1443421696u32;
    let mut v1322: u32 = v1319.wrapping_add(721710919u32);
    let mut v1323: u32 = v1322.wrapping_sub(v1321);
    let mut v1324: u32 = v1316 ^ 276189578u32;
    let mut v1325: u32 = v1323 ^ 721710919u32;
    let mut v1326: u32 = v1325 | v1324;
    let mut v1327: u32 = v1326 << 1 as u64;
    let mut v1328: u32 = v1327 & 356671146u32;
    let mut v1329: u32 = v1326.wrapping_add(178335573u32);
    let mut v1330: u32 = v1329.wrapping_sub(v1328);
    let mut v1331: u64 = v918
        .wrapping_add(941 as u64);
    let mut v1332: u64 = prefix_read_sized::<1>(ctx, v1331);
    let mut v1333: u32 = v1332 as u32;
    let mut v1334: u32 = v1333 & 255u32;
    let mut v1335: u32 = v1334 ^ 50u32;
    let mut v1336: u32 = v1335 << 1 as u64;
    let mut v1337: u32 = v1336 & 428u32;
    let mut v1338: u32 = v1335.wrapping_add(738526934u32);
    let mut v1339: u32 = v1338.wrapping_sub(v1337);
    let mut v1340: u32 = v1330 ^ 178335573u32;
    let mut v1341: u32 = v1339 ^ 738526934u32;
    let mut v1342: u32 = v1340 | v1341;
    let mut v1343: u32 = v1342 << 1 as u64;
    let mut v1344: u32 = v1343 & 9971792u32;
    let mut v1345: u32 = v1342.wrapping_sub(v1344);
    let mut v1346: u32 = v1345 << 8 as u64;
    let mut v1347: u32 = v1346.wrapping_add(1276389376u32);
    let mut v1348: u32 = v1347 ^ 1276389376u32;
    let mut v1349: u32 = v1348 << 1 as u64;
    let mut v1350: u32 = v1349 & 1647781376u32;
    let mut v1351: u32 = v1348.wrapping_add(823890855u32);
    let mut v1352: u32 = v1351.wrapping_sub(v1350);
    let mut v1353: u64 = v1077
        .wrapping_add(3649 as u64);
    let mut v1354: u64 = prefix_read_sized::<1>(ctx, v1353);
    let mut v1355: u32 = v1354 as u32;
    let mut v1356: u32 = v1355 & 255u32;
    let mut v1357: u32 = v1356 ^ 50u32;
    let mut v1358: u32 = v1357 << 1 as u64;
    let mut v1359: u32 = v1358 & 72u32;
    let mut v1360: u32 = v1357.wrapping_add(284236836u32);
    let mut v1361: u32 = v1360.wrapping_sub(v1359);
    let mut v1362: u32 = v1352 ^ 823890855u32;
    let mut v1363: u32 = v1361 ^ 284236836u32;
    let mut v1364: u32 = v1362 | v1363;
    let mut v1365: u64 = v1364 as u64;
    let mut v1366: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    let mut v1367: u64 = prefix_read_sized::<8>(ctx, v1366);
    let mut v1368: u64 = v1367 << 32 as u64;
    let mut v1369: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1370: u64 = (v1368 as i64 >> 30 as u64)
        as u64;
    let mut v1371: u64 = v1370.wrapping_add(v1369);
    let mut v1372: u64 = prefix_read_sized::<4>(ctx, v1371);
    let mut v1373: u64 = v1372 << 32 as u64;
    let mut v1374: u64 = (v1373 as i64 >> 32 as u64)
        as u64;
    let mut v1375: u64 = p1
        .wrapping_add(3092151 as u64);
    let mut v1376: u64 = v1375.wrapping_add(v1374);
    let mut v1377: u64 = v1367
        .wrapping_add(4294967289 as u64);
    let mut v1378: u64 = v1377 & (4294967295 as u64);
    let mut v1379: u32 = v497 << 8 as u64;
    let mut v1380: u32 = v1379.wrapping_add(1415487232u32);
    let mut v1381: u32 = v1380 ^ 1415487232u32;
    let mut v1382: u64 = v1381 as u64;
    let mut v1383: u64 = prefix_read_sized::<8>(ctx, v455);
    let mut v1384: u64 = v1383 & (4294967295 as u64);
    let mut v1385: u64 = v1384 ^ (1867583108 as u64);
    let mut v1386: u64 = v1270 << 1 as u64;
    let mut v1387: u64 = v1386 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v425, v1387);
    let mut v1389: u64 = prefix_read_sized::<8>(ctx, v233);
    let mut v1390: u32 = v1389 as u32;
    let mut v1391: u32 = v1390 << 1 as u64;
    let mut v1392: u32 = v1391 ^ v1390;
    let mut v1393: u8 = ((v1391 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1394: u8 = v1391 as u8;
    let mut v1395: u8 = (v1394 as u64 >> 4 as u64)
        as u8;
    let mut v1396: u8 = v1395 ^ v1394;
    let mut v1397: u8 = (v1396 as u64 >> 2 as u64)
        as u8;
    let mut v1398: u8 = v1397 ^ v1396;
    let mut v1399: u8 = (v1398 as u64 >> 1 as u64)
        as u8;
    let mut v1400: u8 = v1399 ^ v1398;
    let mut v1401: u64 = v1391 as u64;
    prefix_write_sized::<4>(ctx, v438, v1401);
    let mut v1403: u64 = v6
        .wrapping_add(18446744073709544304 as u64);
    prefix_write_sized::<8>(ctx, v1403, v226);
    let mut v1405: u32 = v225 << 1 as u64;
    let mut v1406: u64 = v1405 as u64;
    prefix_write_sized::<4>(ctx, v447, v1406);
    let mut v1408: u64 = prefix_read_sized::<8>(ctx, v295);
    let mut v1409: u64 = v1408 << 1 as u64;
    let mut v1410: u64 = v1409 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v457, v1410);
    let mut v1412: u64 = prefix_read_sized::<8>(ctx, v367);
    let mut v1413: u64 = v1412 << 1 as u64;
    let mut v1414: u64 = v1413 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v464, v1414);
    let mut v1416: u64 = prefix_read_sized::<8>(ctx, v332);
    let mut v1417: u64 = v1416 << 1 as u64;
    let mut v1418: u64 = v1417 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v498, v1418);
    let mut v1420: u64 = v6
        .wrapping_add(18446744073709544312 as u64);
    prefix_write_sized::<8>(ctx, v1420, v1382);
    let mut v1422: u32 = v1381 << 1 as u64;
    let mut v1423: u64 = v1422 as u64;
    prefix_write_sized::<4>(ctx, v505, v1423);
    let mut v1425: u64 = v1385 << 1 as u64;
    let mut v1426: u64 = v1425 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v533, v1426);
    let mut v1428: u64 = prefix_read_sized::<8>(ctx, v297);
    let mut v1429: u64 = v1428 << 1 as u64;
    let mut v1430: u64 = v1429 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v547, v1430);
    let mut v1432: u64 = prefix_read_sized::<8>(ctx, v304);
    let mut v1433: u64 = v1432 << 1 as u64;
    let mut v1434: u64 = v1433 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v587, v1434);
    let mut v1436: u64 = prefix_read_sized::<8>(ctx, v700);
    let mut v1437: u64 = v1436 << 1 as u64;
    let mut v1438: u64 = v1437 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v608, v1438);
    let mut v1440: u64 = prefix_read_sized::<8>(ctx, v770);
    let mut v1441: u64 = v1440 << 1 as u64;
    let mut v1442: u64 = v1441 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v621, v1442);
    let mut v1444: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v1445: u64 = v1444 << 1 as u64;
    let mut v1446: u64 = v1445 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v639, v1446);
    let mut v1448: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v1449: u64 = v1448 << 1 as u64;
    let mut v1450: u64 = v1449 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v667, v1450);
    let mut v1452: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v1453: u64 = v1452 << 1 as u64;
    let mut v1454: u64 = v1453 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v688, v1454);
    let mut v1456: u32 = v1064 << 1 as u64;
    let mut v1457: u64 = v1456 as u64;
    prefix_write_sized::<4>(ctx, v702, v1457);
    let mut v1459: u64 = v6
        .wrapping_add(18446744073709544368 as u64);
    prefix_write_sized::<8>(ctx, v1459, v1143);
    let mut v1461: u32 = v1142 << 1 as u64;
    let mut v1462: u64 = v1461 as u64;
    prefix_write_sized::<4>(ctx, v709, v1462);
    let mut v1464: u64 = v6
        .wrapping_add(18446744073709544288 as u64);
    prefix_write_sized::<8>(ctx, v1464, v1219);
    let mut v1466: u32 = v1218 << 1 as u64;
    let mut v1467: u64 = v1466 as u64;
    prefix_write_sized::<4>(ctx, v737, v1467);
    let mut v1469: u32 = v1291 << 1 as u64;
    let mut v1470: u64 = v1469 as u64;
    prefix_write_sized::<4>(ctx, v758, v1470);
    let mut v1472: u32 = v1364 << 1 as u64;
    let mut v1473: u64 = v1472 as u64;
    prefix_write_sized::<4>(ctx, v772, v1473);
    let mut v1475: u64 = p1
        .wrapping_add(3097696 as u64);
    let mut v1476: u64 = v1376.wrapping_sub(p1);
    *p0 = 1924168913 as u64;
    *v0 = v1143;
    *v1 = v1378;
    *v2 = v1475;
    *v3 = v1376;
    *v4 = v1292;
    *v5 = v6;
    *v7 = v8;
    *v9 = v1365;
    *v10 = v1369;
    *v11 = v1065;
    *v13 = v1385;
    *v15 = v1292;
    *v16 = v1408;
    *v18 = v1270;
    *v20 = v1412;
    let mut v1493: u64 = v1389 >> 31 as u64;
    let mut v1494: u64 = v1493 & (1 as u64);
    let mut v1495: u8 = v1400 << 2 as u64;
    let mut v1496: u8 = v1495 & 4u8;
    let mut v1497: u8 = v1496 ^ 4u8;
    let mut v1498: u64 = v1497 as u64;
    let mut v1499: u64 = (if v1393 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1500: u32 = (v1391 as u64 >> 24 as u64)
        as u32;
    let mut v1501: u32 = v1500 & 128u32;
    let mut v1502: u64 = v1501 as u64;
    let mut v1503: u32 = (v1392 as u64 >> 20 as u64)
        as u32;
    let mut v1504: u32 = v1503 & 2048u32;
    let mut v1505: u64 = v1504 as u64;
    let mut v1506: u64 = v1499 | v1494;
    let mut v1507: u64 = v1506 | v1502;
    let mut v1508: u64 = v1507 | v1505;
    let mut v1509: u64 = v1508 | v1498;
    *v22 = v1509;
    *v23 = 2245 as u64;
    return v1476;
}
pub(crate) unsafe fn temari_spc_key_setup_2f4460(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v26.wrapping_add(1121906747u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(1103779491u32);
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
    let mut v52: u64 = v0 & (4294967295 as u64);
    let mut v53: u8 = ((v52 == (1924169168 as u64))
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
        13 as u64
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
