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
pub(crate) unsafe fn temari_spc_key_setup_2f7860(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v0 as u32;
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v25.wrapping_mul(5621u32);
    let mut v28: u32 = v27.wrapping_add(2593592318u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v10.wrapping_mul(v29);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v26.wrapping_add(4121624484u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v49 ^ (6 as u64);
    let mut v51: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52.wrapping_add(v35);
    prefix_write_sized::<1>(ctx, v53, v50);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (1575099581 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v0.wrapping_add(1 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v4 & (4294967295 as u64);
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: u64 = (if v56 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v66: u64 = v65.wrapping_add(v4);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v56 as u64;
    let mut v69: u64 = v4.wrapping_add(v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v14.wrapping_add(v71);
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
    *v64 = v50;
    *v63 = v76;
    *v1 = v2;
    *v62 = v59;
    *v3 = v67;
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
    *v61 = v119;
    *v60 = 2245 as u64;
    let mut v122: u64 = v76.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_key_setup_2f78d9(ctx: *mut super::prefix_context, 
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
    let mut v26: u64 = v5.wrapping_add(5 as u64);
    let mut v27: u64 = v26 & (4294967295 as u64);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709544456 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29
        .wrapping_add(400533332 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v31);
    let mut v33: u64 = v23
        .wrapping_add(1622108801 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709541656 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709544448 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38
        .wrapping_add(78142408 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v40);
    let mut v42: u64 = v19
        .wrapping_add(1771810138 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709541672 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v12
        .wrapping_add(567529331 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v7
        .wrapping_add(18446744073709541520 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v21
        .wrapping_add(913209230 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709541600 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v16
        .wrapping_add(39460649 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709541528 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v7
        .wrapping_add(18446744073709544464 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(105915008 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 & (801066664 as u64);
    prefix_write_sized::<4>(ctx, v63, v65);
    let mut v67: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 & (3244217602 as u64);
    prefix_write_sized::<4>(ctx, v67, v69);
    let mut v71: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72 & (156284816 as u64);
    prefix_write_sized::<4>(ctx, v71, v73);
    let mut v75: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u64 = v76 & (3543620276 as u64);
    prefix_write_sized::<4>(ctx, v75, v77);
    let mut v79: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 & (1135058662 as u64);
    prefix_write_sized::<4>(ctx, v79, v81);
    let mut v83: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v84: u64 = prefix_read_sized::<4>(ctx, v83);
    let mut v85: u64 = v84 & (1826418460 as u64);
    prefix_write_sized::<4>(ctx, v83, v85);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (78921298 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v92 & (211830016 as u64);
    prefix_write_sized::<4>(ctx, v91, v93);
    let mut v95: u64 = v7
        .wrapping_add(18446744073709551312 as u64);
    let mut v96: u64 = prefix_read_sized::<8>(ctx, v95);
    let mut v97: u64 = v96
        .wrapping_add(5940 as u64);
    let mut v98: u64 = prefix_read_sized::<1>(ctx, v97);
    let mut v99: u32 = v98 as u32;
    let mut v100: u32 = v99 & 255u32;
    let mut v101: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v102
        .wrapping_add(2587 as u64);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105 & 255u32;
    let mut v107: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v108
        .wrapping_add(1912 as u64);
    let mut v110: u64 = prefix_read_sized::<1>(ctx, v109);
    let mut v111: u32 = v110 as u32;
    let mut v112: u32 = v111 & 255u32;
    let mut v113: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v114: u64 = prefix_read_sized::<8>(ctx, v113);
    let mut v115: u64 = v114
        .wrapping_add(2663 as u64);
    let mut v116: u64 = prefix_read_sized::<1>(ctx, v115);
    let mut v117: u32 = v116 as u32;
    let mut v118: u32 = v117 & 255u32;
    let mut v119: u32 = v112 ^ 50u32;
    let mut v120: u32 = v119 << 1 as u64;
    let mut v121: u32 = v120 & 84u32;
    let mut v122: u32 = v119.wrapping_sub(v121);
    let mut v123: u32 = v122 << 16 as u64;
    let mut v124: u32 = v118 ^ 50u32;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 178u32;
    let mut v127: u32 = v124.wrapping_sub(v126);
    let mut v128: u32 = v127 << 8 as u64;
    let mut v129: u32 = v123.wrapping_add(2703884288u32);
    let mut v130: u32 = v129 ^ 2703884288u32;
    let mut v131: u32 = v129 & 310378496u32;
    let mut v132: u32 = v130 & 2012479488u32;
    let mut v133: u32 = v132 ^ v131;
    let mut v134: u32 = v130.wrapping_add(628379476u32);
    let mut v135: u32 = v133 << 1 as u64;
    let mut v136: u32 = v134.wrapping_sub(v135);
    let mut v137: u32 = v128.wrapping_add(2081249536u32);
    let mut v138: u32 = v137 ^ 2081249536u32;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 1690563584u32;
    let mut v141: u32 = v138.wrapping_add(1919023638u32);
    let mut v142: u32 = v141.wrapping_sub(v140);
    let mut v143: u32 = v136 ^ 628379476u32;
    let mut v144: u32 = v142 ^ 1919023638u32;
    let mut v145: u32 = v144 | v143;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 1704480614u32;
    let mut v148: u32 = v145.wrapping_add(1925982131u32);
    let mut v149: u32 = v148.wrapping_sub(v147);
    let mut v150: u32 = v106 ^ 50u32;
    let mut v151: u32 = v150 << 1 as u64;
    let mut v152: u32 = v151 & 276u32;
    let mut v153: u32 = v150.wrapping_add(289657482u32);
    let mut v154: u32 = v153.wrapping_sub(v152);
    let mut v155: u32 = v149 ^ 1925982131u32;
    let mut v156: u32 = v154 ^ 289657482u32;
    let mut v157: u32 = v155 | v156;
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 9005212u32;
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u32 = v160 << 8 as u64;
    let mut v162: u32 = v161.wrapping_add(1152667136u32);
    let mut v163: u32 = v162 ^ 1152667136u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 1982618624u32;
    let mut v166: u32 = v163.wrapping_add(991309529u32);
    let mut v167: u32 = v166.wrapping_sub(v165);
    let mut v168: u32 = v100 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 458u32;
    let mut v171: u32 = v168.wrapping_add(1431450597u32);
    let mut v172: u32 = v171.wrapping_sub(v170);
    let mut v173: u32 = v167 ^ 991309529u32;
    let mut v174: u32 = v172 ^ 1431450597u32;
    let mut v175: u32 = v173 | v174;
    let mut v176: u64 = v175 as u64;
    let mut v177: u64 = v7
        .wrapping_add(18446744073709544472 as u64);
    prefix_write_sized::<8>(ctx, v177, v176);
    let mut v179: u32 = v175 << 1 as u64;
    let mut v180: u64 = v179 as u64;
    let mut v181: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<4>(ctx, v181, v180);
    let mut v183: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v184: u64 = prefix_read_sized::<8>(ctx, v183);
    let mut v185: u64 = v184
        .wrapping_add(888 as u64);
    let mut v186: u64 = prefix_read_sized::<1>(ctx, v185);
    let mut v187: u32 = v186 as u32;
    let mut v188: u32 = v187 & 255u32;
    let mut v189: u64 = v7
        .wrapping_add(18446744073709550624 as u64);
    let mut v190: u64 = prefix_read_sized::<8>(ctx, v189);
    let mut v191: u64 = v190
        .wrapping_add(2185 as u64);
    let mut v192: u64 = prefix_read_sized::<1>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193 & 255u32;
    let mut v195: u32 = v188 ^ 50u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 22u32;
    let mut v198: u32 = v195.wrapping_sub(v197);
    let mut v199: u32 = v198 << 16 as u64;
    let mut v200: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v200);
    let mut v202: u64 = v201
        .wrapping_add(4112 as u64);
    let mut v203: u64 = prefix_read_sized::<1>(ctx, v202);
    let mut v204: u32 = v203 as u32;
    let mut v205: u32 = v204 & 255u32;
    let mut v206: u64 = v114
        .wrapping_add(6016 as u64);
    let mut v207: u64 = prefix_read_sized::<1>(ctx, v206);
    let mut v208: u32 = v207 as u32;
    let mut v209: u32 = v208 & 255u32;
    let mut v210: u32 = v205 ^ 50u32;
    let mut v211: u32 = v210 << 1 as u64;
    let mut v212: u32 = v211 & 14u32;
    let mut v213: u32 = v210.wrapping_add(1748479495u32);
    let mut v214: u32 = v213.wrapping_sub(v212);
    let mut v215: u32 = v209 ^ 50u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 240u32;
    let mut v218: u32 = v215.wrapping_sub(v217);
    let mut v219: u32 = v218 << 8 as u64;
    let mut v220: u32 = v199.wrapping_add(2903179264u32);
    let mut v221: u32 = v220 ^ 2903179264u32;
    let mut v222: u32 = v221 & 2112684032u32;
    let mut v223: u32 = v220 & 278921216u32;
    let mut v224: u32 = v222 ^ v223;
    let mut v225: u32 = v221.wrapping_add(1833766950u32);
    let mut v226: u32 = v224 << 1 as u64;
    let mut v227: u32 = v225.wrapping_sub(v226);
    let mut v228: u32 = v219.wrapping_add(3093460992u32);
    let mut v229: u32 = v228 ^ 3093460992u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 32685568u32;
    let mut v232: u32 = v229.wrapping_add(1090084853u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u32 = v227 ^ 1833766950u32;
    let mut v235: u32 = v233 ^ 1090084853u32;
    let mut v236: u32 = v235 | v234;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 314551302u32;
    let mut v239: u32 = v236.wrapping_add(157275651u32);
    let mut v240: u32 = v239.wrapping_sub(v238);
    let mut v241: u32 = v240 ^ 157275651u32;
    let mut v242: u32 = v214 ^ 1748479495u32;
    let mut v243: u32 = v241 | v242;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 1093500u32;
    let mut v246: u32 = v243.wrapping_sub(v245);
    let mut v247: u32 = v246 << 8 as u64;
    let mut v248: u32 = v247.wrapping_add(139968000u32);
    let mut v249: u32 = v248 ^ 139968000u32;
    let mut v250: u32 = v249 << 1 as u64;
    let mut v251: u32 = v250 & 272498176u32;
    let mut v252: u32 = v249.wrapping_add(136249235u32);
    let mut v253: u32 = v252.wrapping_sub(v251);
    let mut v254: u32 = v194 ^ 50u32;
    let mut v255: u32 = v254 << 1 as u64;
    let mut v256: u32 = v255 & 162u32;
    let mut v257: u32 = v254.wrapping_add(149590097u32);
    let mut v258: u32 = v257.wrapping_sub(v256);
    let mut v259: u32 = v253 ^ 136249235u32;
    let mut v260: u32 = v258 ^ 149590097u32;
    let mut v261: u32 = v259 | v260;
    let mut v262: u64 = v261 as u64;
    let mut v263: u64 = v7
        .wrapping_add(18446744073709541688 as u64);
    prefix_write_sized::<8>(ctx, v263, v262);
    let mut v265: u32 = v261 << 1 as u64;
    let mut v266: u64 = v265 as u64;
    let mut v267: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<4>(ctx, v267, v266);
    let mut v269: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v270: u64 = prefix_read_sized::<8>(ctx, v269);
    let mut v271: u64 = v270
        .wrapping_add(4514 as u64);
    let mut v272: u64 = prefix_read_sized::<1>(ctx, v271);
    let mut v273: u32 = v272 as u32;
    let mut v274: u32 = v273 & 255u32;
    let mut v275: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v276: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v277: u64 = v276
        .wrapping_add(797 as u64);
    let mut v278: u64 = prefix_read_sized::<1>(ctx, v277);
    let mut v279: u32 = v278 as u32;
    let mut v280: u32 = v279 & 255u32;
    let mut v281: u32 = v280 ^ 50u32;
    let mut v282: u32 = v281 << 1 as u64;
    let mut v283: u32 = v282 & 88u32;
    let mut v284: u32 = v281.wrapping_sub(v283);
    let mut v285: u32 = v284 << 16 as u64;
    let mut v286: u64 = v108
        .wrapping_add(46 as u64);
    let mut v287: u64 = prefix_read_sized::<1>(ctx, v286);
    let mut v288: u64 = v287 & (255 as u64);
    let mut v289: u64 = v288 ^ (50 as u64);
    let mut v290: u64 = v289 << 1 as u64;
    let mut v291: u64 = v290 & (326 as u64);
    let mut v292: u64 = v289.wrapping_sub(v291);
    let mut v293: u32 = v292 as u32;
    let mut v294: u32 = v293.wrapping_add(853927843u32);
    let mut v295: u32 = v285.wrapping_add(3341549568u32);
    let mut v296: u32 = v295 ^ 3341549568u32;
    let mut v297: u32 = v296 << 1 as u64;
    let mut v298: u32 = v297 & 1889009664u32;
    let mut v299: u32 = v296.wrapping_add(944544836u32);
    let mut v300: u32 = v299.wrapping_sub(v298);
    let mut v301: u32 = v294 << 8 as u64;
    let mut v302: u32 = v301 ^ 3857163008u32;
    let mut v303: u32 = v302 << 1 as u64;
    let mut v304: u32 = v303 & 868673024u32;
    let mut v305: u32 = v302.wrapping_add(434336552u32);
    let mut v306: u32 = v305.wrapping_sub(v304);
    let mut v307: u32 = v300 ^ 944544836u32;
    let mut v308: u32 = v306 ^ 434336552u32;
    let mut v309: u32 = v308 | v307;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 1168033192u32;
    let mut v312: u32 = v309.wrapping_add(584016596u32);
    let mut v313: u32 = v312.wrapping_sub(v311);
    let mut v314: u32 = v274 ^ 50u32;
    let mut v315: u32 = v314 << 1 as u64;
    let mut v316: u32 = v315 & 252u32;
    let mut v317: u32 = v314.wrapping_add(710797182u32);
    let mut v318: u32 = v317.wrapping_sub(v316);
    let mut v319: u32 = v313 ^ 584016596u32;
    let mut v320: u32 = v318 ^ 710797182u32;
    let mut v321: u32 = v319 | v320;
    let mut v322: u32 = v321 << 1 as u64;
    let mut v323: u32 = v322 & 13190806u32;
    let mut v324: u32 = v321.wrapping_sub(v323);
    let mut v325: u32 = v324 << 8 as u64;
    let mut v326: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v327: u64 = prefix_read_sized::<8>(ctx, v326);
    let mut v328: u64 = v327
        .wrapping_add(4347 as u64);
    let mut v329: u64 = prefix_read_sized::<1>(ctx, v328);
    let mut v330: u32 = v329 as u32;
    let mut v331: u32 = v330 & 255u32;
    let mut v332: u32 = v325.wrapping_add(3835906816u32);
    let mut v333: u32 = v332 ^ 3835906816u32;
    let mut v334: u32 = v333 << 1 as u64;
    let mut v335: u32 = v334 & 3241410560u32;
    let mut v336: u32 = v333.wrapping_add(1620705502u32);
    let mut v337: u32 = v336.wrapping_sub(v335);
    let mut v338: u64 = v201
        .wrapping_add(5796 as u64);
    let mut v339: u64 = prefix_read_sized::<1>(ctx, v338);
    let mut v340: u32 = v339 as u32;
    let mut v341: u32 = v340 & 255u32;
    let mut v342: u32 = v341 ^ 50u32;
    let mut v343: u32 = v342 << 1 as u64;
    let mut v344: u32 = v343 & 210u32;
    let mut v345: u32 = v342.wrapping_sub(v344);
    let mut v346: u32 = v345 << 16 as u64;
    let mut v347: u64 = v108
        .wrapping_add(2147 as u64);
    let mut v348: u64 = prefix_read_sized::<1>(ctx, v347);
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = v349 & 255u32;
    let mut v351: u64 = v201
        .wrapping_add(4931 as u64);
    let mut v352: u64 = prefix_read_sized::<1>(ctx, v351);
    let mut v353: u32 = v352 as u32;
    let mut v354: u32 = v353 & 255u32;
    let mut v355: u32 = v350 ^ 50u32;
    let mut v356: u32 = v355 << 1 as u64;
    let mut v357: u32 = v356 & 288u32;
    let mut v358: u32 = v355.wrapping_sub(v357);
    let mut v359: u32 = v358 << 8 as u64;
    let mut v360: u32 = v346.wrapping_add(2892562432u32);
    let mut v361: u32 = v360 ^ 2892562432u32;
    let mut v362: u32 = v361 << 1 as u64;
    let mut v363: u32 = v362 & 1056309248u32;
    let mut v364: u32 = v361.wrapping_add(528164800u32);
    let mut v365: u32 = v364.wrapping_sub(v363);
    let mut v366: u32 = v359.wrapping_add(959877120u32);
    let mut v367: u32 = v366 ^ 959877120u32;
    let mut v368: u64 = v367 as u64;
    let mut v369: u32 = v367 << 1 as u64;
    let mut v370: u32 = v369 & 2086444032u32;
    let mut v371: u32 = v367.wrapping_add(1043222159u32);
    let mut v372: u32 = v371.wrapping_sub(v370);
    let mut v373: u32 = v365 ^ 528164800u32;
    let mut v374: u32 = v372 ^ 1043222159u32;
    let mut v375: u32 = v374 | v373;
    let mut v376: u32 = v375 << 1 as u64;
    let mut v377: u32 = v376 & 1457891780u32;
    let mut v378: u32 = v375.wrapping_add(728945890u32);
    let mut v379: u32 = v378.wrapping_sub(v377);
    let mut v380: u32 = v354 ^ 50u32;
    let mut v381: u64 = v380 as u64;
    let mut v382: u32 = v380 << 1 as u64;
    let mut v383: u32 = v382 & 118u32;
    let mut v384: u32 = v380.wrapping_add(26683707u32);
    let mut v385: u32 = v384.wrapping_sub(v383);
    let mut v386: u32 = v379 ^ 728945890u32;
    let mut v387: u32 = v385 ^ 26683707u32;
    let mut v388: u32 = v386 | v387;
    let mut v389: u32 = v388 << 1 as u64;
    let mut v390: u32 = v389 & 2903602u32;
    let mut v391: u32 = v388.wrapping_sub(v390);
    let mut v392: u32 = v391 << 8 as u64;
    let mut v393: u32 = v392.wrapping_add(371661056u32);
    let mut v394: u32 = v393 ^ 371661056u32;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 = v395 & 2712102400u32;
    let mut v397: u32 = v394.wrapping_add(1356051422u32);
    let mut v398: u32 = v397.wrapping_sub(v396);
    let mut v399: u32 = v331 ^ 50u32;
    let mut v400: u64 = v399 as u64;
    let mut v401: u32 = v399 << 1 as u64;
    let mut v402: u32 = v401 & 426u32;
    let mut v403: u32 = v399.wrapping_add(48218581u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u32 = v398 ^ 1356051422u32;
    let mut v406: u32 = v404 ^ 48218581u32;
    let mut v407: u32 = v405 | v406;
    let mut v408: u64 = v407 as u64;
    let mut v409: u64 = v7
        .wrapping_add(18446744073709541632 as u64);
    prefix_write_sized::<8>(ctx, v409, v408);
    let mut v411: u32 = v407 << 1 as u64;
    let mut v412: u64 = v411 as u64;
    let mut v413: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<4>(ctx, v413, v412);
    let mut v415: u32 = v337 ^ 1620705502u32;
    let mut v416: u32 = v294 ^ 853927843u32;
    let mut v417: u32 = v415 | v416;
    let mut v418: u64 = v417 as u64;
    let mut v419: u64 = v7
        .wrapping_add(18446744073709541536 as u64);
    prefix_write_sized::<8>(ctx, v419, v418);
    let mut v421: u32 = v417 << 1 as u64;
    let mut v422: u64 = v421 as u64;
    let mut v423: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<4>(ctx, v423, v422);
    let mut v425: u64 = v5 << 32 as u64;
    let mut v426: u64 = (v425 as i64 >> 30 as u64)
        as u64;
    let mut v427: u64 = v14.wrapping_add(v426);
    let mut v428: u64 = prefix_read_sized::<4>(ctx, v427);
    let mut v429: u64 = v428 << 32 as u64;
    let mut v430: u64 = (v429 as i64 >> 32 as u64)
        as u64;
    let mut v431: u64 = p1
        .wrapping_add(3111129 as u64);
    let mut v432: u64 = v430.wrapping_add(v431);
    let mut v433: u8 = ((v432 < v431) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v434: u64 = (18446744073706440486 as u64)
        .wrapping_sub(p1);
    let mut v435: u64 = v434 ^ v430;
    let mut v436: u64 = v432 ^ v431;
    let mut v437: u64 = v436 & v435;
    let mut v438: u8 = ((v432 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v439: u8 = v432 as u8;
    let mut v440: u8 = (v439 as u64 >> 4 as u64)
        as u8;
    let mut v441: u8 = v440 ^ v439;
    let mut v442: u8 = (v441 as u64 >> 2 as u64)
        as u8;
    let mut v443: u8 = v442 ^ v441;
    let mut v444: u8 = (v443 as u64 >> 1 as u64)
        as u8;
    let mut v445: u8 = v444 ^ v443;
    let mut v446: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v447: u64 = prefix_read_sized::<8>(ctx, v446);
    let mut v448: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v449: u64 = prefix_read_sized::<8>(ctx, v448);
    let mut v450: u64 = v7
        .wrapping_add(18446744073709551368 as u64);
    let mut v451: u64 = prefix_read_sized::<8>(ctx, v450);
    let mut v452: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v453: u64 = prefix_read_sized::<8>(ctx, v452);
    let mut v454: u64 = v432.wrapping_sub(p1);
    *p0 = v430;
    *v0 = v368;
    *v1 = v432;
    *v2 = v400;
    *v3 = v381;
    *v4 = 676683641 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = v453;
    *v11 = v451;
    *v13 = v14;
    *v15 = v108;
    *v17 = v27;
    *v18 = v447;
    *v20 = v418;
    *v22 = v449;
    let mut v471: u8 = v445 << 2 as u64;
    let mut v472: u8 = v471 & 4u8;
    let mut v473: u8 = v433;
    let mut v474: u8 = v472 | v473;
    let mut v475: u8 = v474 ^ 4u8;
    let mut v476: u64 = v475 as u64;
    let mut v477: u64 = (if v438 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v478: u64 = v432 >> 56 as u64;
    let mut v479: u64 = v478 & (128 as u64);
    let mut v480: u64 = v437 >> 52 as u64;
    let mut v481: u64 = v480 & (2048 as u64);
    let mut v482: u64 = v479 | v477;
    let mut v483: u64 = v482 | v481;
    let mut v484: u64 = v483 | v476;
    *v24 = v484;
    *v25 = 2245 as u64;
    return v454;
}
pub(crate) unsafe fn temari_spc_key_setup_2f7e70(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v5 as u32;
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v26.wrapping_add(1728472055u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(2859588109 as u64);
    let mut v30: u64 = v29 >> 44 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294961144u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36.wrapping_add(v34);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u64 = v38 & (255 as u64);
    let mut v40: u32 = v25.wrapping_mul(6419u32);
    let mut v41: u32 = v40.wrapping_add(2910827971u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v42
        .wrapping_mul(125400505 as u64);
    let mut v44: u64 = v43 >> 40 as u64;
    let mut v45: u64 = v39 ^ (1799159213 as u64);
    let mut v46: u32 = v44 as u32;
    let mut v47: u32 = v46.wrapping_mul(4294958528u32);
    let mut v48: u64 = v38 << 1 as u64;
    let mut v49: u64 = v48 & (318 as u64);
    let mut v50: u64 = v49 ^ (36 as u64);
    let mut v51: u64 = v50.wrapping_add(v45);
    let mut v52: u32 = v51 as u32;
    let mut v53: u32 = v52.wrapping_mul(5621u32);
    let mut v54: u32 = v53.wrapping_add(1581364349u32);
    let mut v55: u32 = v47.wrapping_add(v41);
    let mut v56: u64 = v55 as u64;
    let mut v57: u64 = v54 as u64;
    let mut v58: u64 = v57
        .wrapping_mul(2859588109 as u64);
    let mut v59: u64 = v58 >> 44 as u64;
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = v60.wrapping_mul(4294961144u32);
    let mut v62: u32 = v61.wrapping_add(v54);
    let mut v63: u64 = v62 as u64;
    let mut v64: u64 = v36.wrapping_add(v63);
    let mut v65: u64 = prefix_read_sized::<1>(ctx, v64);
    let mut v66: u8 = v65 as u8;
    let mut v67: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v56 << 2 as u64;
    let mut v70: u64 = v68.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v70, 1307565876 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v73: u64 = v72
        .wrapping_add(5163 as u64);
    let mut v74: u64 = prefix_read_sized::<1>(ctx, v73);
    let mut v75: u64 = v65 & (1 as u64);
    let mut v76: u8 = ((v75 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v77: u32 = v74 as u32;
    let mut v78: u32 = v77 & 255u32;
    let mut v79: u32 = v78 ^ 50u32;
    let mut v80: u32 = (if v76 as i32 != 0 {
        0 as u64
    } else {
        v79 as u64
    }) as u32;
    let mut v81: u32 = v80 << 1 as u64;
    let mut v82: u32 = v81 & 104u32;
    let mut v83: u32 = v80.wrapping_add(1307565876u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v87: u64 = v65 ^ (50 as u64);
    let mut v88: u64 = v86.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v88, v85);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v92: u64 = v90
        .wrapping_add(4632 as u64);
    let mut v93: u64 = prefix_read_sized::<1>(ctx, v92);
    let mut v94: u64 = v91 ^ v93;
    let mut v95: u64 = v94 ^ (13 as u64);
    let mut v96: u64 = v91 ^ (63 as u64);
    let mut v97: u64 = v87 & (2 as u64);
    let mut v98: u8 = ((v97 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v99: u64 = if v98 as i32 != 0 { v96 } else { v95 };
    let mut v100: u32 = v99 as u32;
    let mut v101: u32 = v100 & 255u32;
    let mut v102: u32 = v101 ^ 11u32;
    let mut v103: u32 = v101 << 1 as u64;
    let mut v104: u32 = v103 & 104u32;
    let mut v105: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v106: u32 = v102.wrapping_add(1307565876u32);
    let mut v107: u32 = v106.wrapping_sub(v104);
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = v105.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v109, v108);
    let mut v111: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v112: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v113: u64 = v111
        .wrapping_add(4101 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u64 = v112 ^ v114;
    let mut v116: u64 = v115 ^ (13 as u64);
    let mut v117: u64 = v112 ^ (63 as u64);
    let mut v118: u8 = v66 & 4u8;
    let mut v119: u8 = ((v118 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v120: u64 = if v119 as i32 != 0 { v117 } else { v116 };
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 & 255u32;
    let mut v123: u32 = v122 ^ 11u32;
    let mut v124: u32 = v122 << 1 as u64;
    let mut v125: u32 = v124 & 104u32;
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v127: u32 = v123.wrapping_add(1307565876u32);
    let mut v128: u32 = v127.wrapping_sub(v125);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v126.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v130, v129);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v133: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v134: u64 = v132
        .wrapping_add(3570 as u64);
    let mut v135: u64 = prefix_read_sized::<1>(ctx, v134);
    let mut v136: u64 = v133 ^ v135;
    let mut v137: u64 = v136 ^ (13 as u64);
    let mut v138: u64 = v133 ^ (63 as u64);
    let mut v139: u8 = v66 & 8u8;
    let mut v140: u8 = ((v139 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v141: u64 = if v140 as i32 != 0 { v138 } else { v137 };
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142 & 255u32;
    let mut v144: u32 = v143 ^ 11u32;
    let mut v145: u32 = v143 << 1 as u64;
    let mut v146: u32 = v145 & 104u32;
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v148: u32 = v144.wrapping_add(1307565876u32);
    let mut v149: u32 = v148.wrapping_sub(v146);
    let mut v150: u64 = v149 as u64;
    let mut v151: u64 = v147.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v151, v150);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v155: u64 = v153
        .wrapping_add(3039 as u64);
    let mut v156: u64 = prefix_read_sized::<1>(ctx, v155);
    let mut v157: u64 = v154 ^ v156;
    let mut v158: u64 = v157 ^ (13 as u64);
    let mut v159: u64 = v154 ^ (63 as u64);
    let mut v160: u64 = v87 & (16 as u64);
    let mut v161: u8 = ((v160 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v162: u64 = if v161 as i32 != 0 { v159 } else { v158 };
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = v163 & 255u32;
    let mut v165: u32 = v164 ^ 11u32;
    let mut v166: u32 = v164 << 1 as u64;
    let mut v167: u32 = v166 & 104u32;
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v169: u32 = v165.wrapping_add(1307565876u32);
    let mut v170: u32 = v169.wrapping_sub(v167);
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = v168.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v172, v171);
    let mut v174: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v175: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v176: u64 = v174
        .wrapping_add(2508 as u64);
    let mut v177: u64 = prefix_read_sized::<1>(ctx, v176);
    let mut v178: u64 = v175 ^ v177;
    let mut v179: u64 = v178 ^ (13 as u64);
    let mut v180: u64 = v175 ^ (63 as u64);
    let mut v181: u64 = v87 & (32 as u64);
    let mut v182: u8 = ((v181 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v183: u64 = if v182 as i32 != 0 { v180 } else { v179 };
    let mut v184: u32 = v183 as u32;
    let mut v185: u32 = v184 & 255u32;
    let mut v186: u32 = v185 ^ 11u32;
    let mut v187: u32 = v185 << 1 as u64;
    let mut v188: u32 = v187 & 104u32;
    let mut v189: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v190: u32 = v186.wrapping_add(1307565876u32);
    let mut v191: u32 = v190.wrapping_sub(v188);
    let mut v192: u64 = v191 as u64;
    let mut v193: u64 = v189.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v193, v192);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v196: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v197: u64 = v195
        .wrapping_add(1977 as u64);
    let mut v198: u64 = prefix_read_sized::<1>(ctx, v197);
    let mut v199: u64 = v196 ^ v198;
    let mut v200: u64 = v199 ^ (13 as u64);
    let mut v201: u64 = v196 ^ (63 as u64);
    let mut v202: u8 = v66 & 64u8;
    let mut v203: u8 = ((v202 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v204: u64 = if v203 as i32 != 0 { v201 } else { v200 };
    let mut v205: u32 = v204 as u32;
    let mut v206: u32 = v205 & 255u32;
    let mut v207: u32 = v206 ^ 11u32;
    let mut v208: u32 = v206 << 1 as u64;
    let mut v209: u32 = v208 & 104u32;
    let mut v210: u32 = v207.wrapping_add(1307565876u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u64 = v211 as u64;
    let mut v213: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v214: u64 = v213.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v214, v212);
    let mut v216: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v218: u64 = v19
        .wrapping_add(3156 as u64);
    let mut v219: u64 = prefix_read_sized::<1>(ctx, v218);
    let mut v220: u64 = v219 & (255 as u64);
    let mut v221: u64 = v216
        .wrapping_add(1446 as u64);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v221);
    let mut v223: u64 = v13
        .wrapping_add(2405 as u64);
    let mut v224: u64 = prefix_read_sized::<1>(ctx, v223);
    let mut v225: u64 = v224 & (255 as u64);
    let mut v226: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v227: u64 = v11
        .wrapping_add(4916 as u64);
    let mut v228: u64 = prefix_read_sized::<1>(ctx, v227);
    let mut v229: u64 = v228 & (255 as u64);
    let mut v230: u64 = v217 ^ v222;
    let mut v231: u64 = v230 ^ (13 as u64);
    let mut v232: u64 = v217 ^ (63 as u64);
    let mut v233: u8 = (((v66 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v234: u64 = if v233 as i32 != 0 { v231 } else { v232 };
    let mut v235: u64 = v22
        .wrapping_add(5280 as u64);
    let mut v236: u64 = prefix_read_sized::<1>(ctx, v235);
    let mut v237: u32 = v234 as u32;
    let mut v238: u32 = v237 & 255u32;
    let mut v239: u32 = v238 ^ 11u32;
    let mut v240: u32 = v238 << 1 as u64;
    let mut v241: u32 = v240 & 104u32;
    let mut v242: u32 = v239.wrapping_add(1307565876u32);
    let mut v243: u32 = v242.wrapping_sub(v241);
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v246: u64 = v245.wrapping_add(v69);
    prefix_write_sized::<4>(ctx, v246, v244);
    let mut v248: u64 = v5 & (4294967295 as u64);
    let mut v249: u8 = ((v248 == (676683896 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v250: u64 = v5.wrapping_add(1 as u64);
    let mut v251: u64 = v250 & (4294967295 as u64);
    let mut v252: u64 = v236 & (255 as u64);
    let mut v253: u64 = (if v249 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v254: u64 = v17.wrapping_add(v253);
    let mut v255: u64 = v254 & (4294967295 as u64);
    let mut v256: u64 = v249 as u64;
    let mut v257: u64 = v17.wrapping_add(v256);
    let mut v258: u64 = v257 << 32 as u64;
    let mut v259: u64 = (v258 as i64 >> 30 as u64)
        as u64;
    let mut v260: u64 = v259.wrapping_add(v226);
    let mut v261: u64 = prefix_read_sized::<4>(ctx, v260);
    let mut v262: u64 = v261 << 32 as u64;
    let mut v263: u64 = (v262 as i64 >> 32 as u64)
        as u64;
    let mut v264: u64 = p1
        .wrapping_add(3112560 as u64);
    let mut v265: u64 = v263.wrapping_add(v264);
    let mut v266: u8 = ((v265 < v263) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v267: u64 = (18446744073706439055 as u64)
        .wrapping_sub(p1);
    let mut v268: u64 = v267 ^ v263;
    let mut v269: u64 = v265 ^ v263;
    let mut v270: u64 = v269 & v268;
    let mut v271: u8 = ((v265 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v272: u8 = v265 as u8;
    let mut v273: u8 = (v272 as u64 >> 4 as u64)
        as u8;
    let mut v274: u8 = v273 ^ v272;
    let mut v275: u8 = (v274 as u64 >> 2 as u64)
        as u8;
    let mut v276: u8 = v275 ^ v274;
    let mut v277: u8 = (v276 as u64 >> 1 as u64)
        as u8;
    let mut v278: u8 = v277 ^ v276;
    *p0 = v229;
    *v0 = v264;
    *v1 = v265;
    *v2 = v225;
    *v3 = v252;
    *v4 = v251;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v56;
    *v15 = v226;
    *v16 = v255;
    *v18 = v19;
    *v20 = v220;
    *v21 = v22;
    let mut v295: u8 = v278 << 2 as u64;
    let mut v296: u8 = v295 & 4u8;
    let mut v297: u8 = v266;
    let mut v298: u8 = v296 | v297;
    let mut v299: u8 = v298 ^ 4u8;
    let mut v300: u64 = v299 as u64;
    let mut v301: u64 = (if v271 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v302: u64 = v265 >> 56 as u64;
    let mut v303: u64 = v302 & (128 as u64);
    let mut v304: u64 = v270 >> 52 as u64;
    let mut v305: u64 = v304 & (2048 as u64);
    let mut v306: u64 = v303 | v301;
    let mut v307: u64 = v306 | v305;
    let mut v308: u64 = v307 | v300;
    *v23 = v308;
    *v24 = 2245 as u64;
    let mut v311: u64 = v265.wrapping_sub(p1);
    return v311;
}
pub(crate) unsafe fn temari_spc_key_setup_2f819a(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v10
        .wrapping_add(18446744073709544456 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709541656 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709544448 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709541672 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709541520 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v56.wrapping_sub(v58);
    let mut v60: u64 = v59 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v60);
    let mut v62: u64 = v10
        .wrapping_add(18446744073709541600 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v63.wrapping_sub(v65);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v67);
    let mut v69: u64 = v10
        .wrapping_add(18446744073709541528 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v70.wrapping_sub(v72);
    let mut v74: u64 = v73 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v74);
    let mut v76: u64 = v20
        .wrapping_add(4294967290 as u64);
    let mut v77: u64 = v76 & (4294967295 as u64);
    let mut v78: u64 = v10
        .wrapping_add(18446744073709544464 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v10
        .wrapping_add(18446744073709544472 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v86
        .wrapping_add(694006831 as u64);
    let mut v88: u64 = v87 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v85, v88);
    let mut v90: u64 = v10
        .wrapping_add(18446744073709541688 as u64);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v90);
    let mut v92: u64 = v91
        .wrapping_add(2106616657 as u64);
    let mut v93: u64 = v92 & (4294967295 as u64);
    let mut v94: u64 = v10
        .wrapping_add(18446744073709541632 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u64 = v95
        .wrapping_add(365601798 as u64);
    let mut v97: u64 = v96 & (4294967295 as u64);
    let mut v98: u64 = v10
        .wrapping_add(18446744073709541536 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v99
        .wrapping_add(469960427 as u64);
    let mut v101: u64 = v100 & (4294967295 as u64);
    let mut v102: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 & (1388013662 as u64);
    prefix_write_sized::<4>(ctx, v102, v104);
    let mut v106: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, v106);
    let mut v108: u64 = v107 & (4213233314 as u64);
    prefix_write_sized::<4>(ctx, v106, v108);
    let mut v110: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    let mut v111: u64 = prefix_read_sized::<4>(ctx, v110);
    let mut v112: u64 = v111 & (731203596 as u64);
    prefix_write_sized::<4>(ctx, v110, v112);
    let mut v114: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v115 & (939920854 as u64);
    prefix_write_sized::<4>(ctx, v114, v116);
    let mut v118: u32 = v0 as u32;
    let mut v119: u32 = v118 ^ 50u32;
    let mut v120: u32 = v119 << 1 as u64;
    let mut v121: u32 = v120 & 65412u32;
    let mut v122: u32 = v119.wrapping_sub(v121);
    let mut v123: u32 = v122 << 16 as u64;
    let mut v124: u64 = v7 ^ (50 as u64);
    let mut v125: u64 = v7 << 1 as u64;
    let mut v126: u64 = v125 & (8 as u64);
    let mut v127: u64 = v124.wrapping_sub(v126);
    let mut v128: u32 = v127 as u32;
    let mut v129: u32 = v128 << 8 as u64;
    let mut v130: u32 = v123.wrapping_add(4207017984u32);
    let mut v131: u32 = v130 ^ 4207017984u32;
    let mut v132: u32 = v131 << 1 as u64;
    let mut v133: u32 = v132 & 108920832u32;
    let mut v134: u32 = v131.wrapping_add(54510401u32);
    let mut v135: u32 = v134.wrapping_sub(v133);
    let mut v136: u32 = v129.wrapping_add(1035404288u32);
    let mut v137: u32 = v136 ^ 1035404288u32;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 2553638400u32;
    let mut v140: u32 = v137.wrapping_add(1276819334u32);
    let mut v141: u32 = v140.wrapping_sub(v139);
    let mut v142: u32 = v135 ^ 54510401u32;
    let mut v143: u32 = v141 ^ 1276819334u32;
    let mut v144: u32 = v143 | v142;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 1405400612u32;
    let mut v147: u32 = v144.wrapping_add(702700306u32);
    let mut v148: u32 = v147.wrapping_sub(v146);
    let mut v149: u32 = v5 as u32;
    let mut v150: u32 = v149 ^ 50u32;
    let mut v151: u32 = v150 << 1 as u64;
    let mut v152: u32 = v151 & 4294967202u32;
    let mut v153: u32 = v150.wrapping_add(615536081u32);
    let mut v154: u32 = v153.wrapping_sub(v152);
    let mut v155: u32 = v148 ^ 702700306u32;
    let mut v156: u32 = v154 ^ 615536081u32;
    let mut v157: u32 = v155 | v156;
    let mut v158: u32 = v157 << 1 as u64;
    let mut v159: u32 = v158 & 3674186u32;
    let mut v160: u32 = v157.wrapping_sub(v159);
    let mut v161: u32 = v160 << 8 as u64;
    let mut v162: u32 = v161.wrapping_add(470295808u32);
    let mut v163: u32 = v162 ^ 470295808u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 3770820608u32;
    let mut v166: u32 = v163.wrapping_add(1885410526u32);
    let mut v167: u32 = v166.wrapping_sub(v165);
    let mut v168: u32 = v23 as u32;
    let mut v169: u32 = v168 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 376u32;
    let mut v172: u32 = 0u32.wrapping_sub(v171);
    let mut v173: u64 = v172 as u64;
    let mut v174: u32 = v169.wrapping_add(537182908u32);
    let mut v175: u32 = v174.wrapping_sub(v171);
    let mut v176: u32 = v167 ^ 1885410526u32;
    let mut v177: u32 = v175 ^ 537182908u32;
    let mut v178: u32 = v176 | v177;
    let mut v179: u64 = v178 as u64;
    let mut v180: u32 = v178 << 1 as u64;
    let mut v181: u64 = v180 as u64;
    prefix_write_sized::<4>(ctx, v80, v181);
    let mut v183: u64 = v20 << 32 as u64;
    let mut v184: u64 = (v183 as i64 >> 30 as u64)
        as u64;
    let mut v185: u64 = v184.wrapping_add(v18);
    let mut v186: u64 = prefix_read_sized::<4>(ctx, v185);
    let mut v187: u64 = v186 << 32 as u64;
    let mut v188: u64 = (v187 as i64 >> 32 as u64)
        as u64;
    let mut v189: u64 = p1
        .wrapping_add(3113370 as u64);
    let mut v190: u64 = v188.wrapping_add(v189);
    let mut v191: u8 = ((v190 < v189) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v192: u64 = (18446744073706438245 as u64)
        .wrapping_sub(p1);
    let mut v193: u64 = v192 ^ v188;
    let mut v194: u64 = v190 ^ v189;
    let mut v195: u64 = v194 & v193;
    let mut v196: u8 = ((v190 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v197: u8 = v190 as u8;
    let mut v198: u8 = (v197 as u64 >> 4 as u64)
        as u8;
    let mut v199: u8 = v198 ^ v197;
    let mut v200: u8 = (v199 as u64 >> 2 as u64)
        as u8;
    let mut v201: u8 = v200 ^ v199;
    let mut v202: u8 = (v201 as u64 >> 1 as u64)
        as u8;
    let mut v203: u8 = v202 ^ v201;
    let mut v204: u64 = p1
        .wrapping_add(3113920 as u64);
    let mut v205: u64 = v190.wrapping_sub(p1);
    *p0 = 1398389655 as u64;
    *v1 = v2;
    *v3 = v173;
    *v4 = v204;
    *v6 = v190;
    *v8 = v77;
    *v9 = v10;
    *v11 = v12;
    *v13 = 2859588109 as u64;
    *v14 = v101;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v93;
    *v22 = v179;
    *v24 = v97;
    let mut v222: u8 = v203 << 2 as u64;
    let mut v223: u8 = v222 & 4u8;
    let mut v224: u8 = v191;
    let mut v225: u8 = v223 | v224;
    let mut v226: u8 = v225 ^ 4u8;
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = (if v196 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v229: u64 = v190 >> 56 as u64;
    let mut v230: u64 = v229 & (128 as u64);
    let mut v231: u64 = v195 >> 52 as u64;
    let mut v232: u64 = v231 & (2048 as u64);
    let mut v233: u64 = v230 | v228;
    let mut v234: u64 = v233 | v232;
    let mut v235: u64 = v234 | v227;
    *v25 = v235;
    *v26 = 2245 as u64;
    return v205;
}
pub(crate) unsafe fn temari_spc_key_setup_2f83c0(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v0 as u32;
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v26.wrapping_add(3744108069u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v10.wrapping_mul(v28);
    let mut v30: u64 = v29 >> 44 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294961144u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v25.wrapping_mul(6419u32);
    let mut v36: u32 = v35.wrapping_add(254669193u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50.wrapping_add(v34);
    let mut v52: u64 = v48 & (255 as u64);
    let mut v53: u64 = v52 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v51, v53);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (1398389910 as u64))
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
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
    let mut v67: u32 = v4 as u32;
    let mut v68: u64 = v4.wrapping_add(v66);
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
    let mut v77: u64 = v76.wrapping_add(v2);
    let mut v78: u8 = ((v77 < v76) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v79: u64 = v2 ^ v76;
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
    *v63 = v34;
    *v62 = v77;
    *v1 = v2;
    *v61 = v65;
    *v3 = v70;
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
pub(crate) unsafe fn temari_spc_key_setup_2f8437(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = v5.wrapping_add(4 as u64);
    let mut v26: u64 = v25 & (4294967295 as u64);
    let mut v27: u64 = v7
        .wrapping_add(18446744073709544472 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v18.wrapping_sub(v35);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709541688 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v22.wrapping_sub(v41);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709541632 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v12.wrapping_sub(v47);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709541536 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v20
        .wrapping_add(520870089 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v7
        .wrapping_add(18446744073709541560 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 & (1041740178 as u64);
    prefix_write_sized::<4>(ctx, v56, v58);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(1510 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64 & 255u32;
    let mut v66: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v67
        .wrapping_add(4165 as u64);
    let mut v69: u64 = prefix_read_sized::<1>(ctx, v68);
    let mut v70: u64 = v69 & (255 as u64);
    let mut v71: u64 = v70 ^ (50 as u64);
    let mut v72: u64 = v71 << 1 as u64;
    let mut v73: u64 = v72 & (292 as u64);
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u32 = v74 as u32;
    let mut v76: u32 = v75.wrapping_add(1572147346u32);
    let mut v77: u32 = v65 ^ 50u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 398u32;
    let mut v80: u32 = v77.wrapping_sub(v79);
    let mut v81: u32 = v80 << 16 as u64;
    let mut v82: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(1730 as u64);
    let mut v85: u64 = prefix_read_sized::<1>(ctx, v84);
    let mut v86: u32 = v85 as u32;
    let mut v87: u32 = v86 & 255u32;
    let mut v88: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    let mut v90: u64 = v89
        .wrapping_add(372 as u64);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v90);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 & 255u32;
    let mut v94: u32 = v87 ^ 50u32;
    let mut v95: u32 = v94 << 1 as u64;
    let mut v96: u32 = v95 & 448u32;
    let mut v97: u32 = v94.wrapping_sub(v96);
    let mut v98: u32 = v97 << 8 as u64;
    let mut v99: u32 = v81.wrapping_add(3469148160u32);
    let mut v100: u32 = v99 ^ 3469148160u32;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 2109865984u32;
    let mut v103: u32 = v100.wrapping_add(2128731851u32);
    let mut v104: u32 = v103.wrapping_sub(v102);
    let mut v105: u32 = v98.wrapping_add(2285953024u32);
    let mut v106: u32 = v105 ^ 2285953024u32;
    let mut v107: u32 = v105 & 1115136u32;
    let mut v108: u32 = v106 & 2078273280u32;
    let mut v109: u32 = v108 ^ v107;
    let mut v110: u32 = v106.wrapping_add(1271851878u32);
    let mut v111: u32 = v109 << 1 as u64;
    let mut v112: u32 = v110.wrapping_sub(v111);
    let mut v113: u32 = v104 ^ 2128731851u32;
    let mut v114: u32 = v112 ^ 1271851878u32;
    let mut v115: u32 = v114 | v113;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 2179331614u32;
    let mut v118: u32 = v115.wrapping_add(1089665807u32);
    let mut v119: u32 = v118.wrapping_sub(v117);
    let mut v120: u32 = v93 ^ 50u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 452u32;
    let mut v123: u32 = v120.wrapping_sub(v122);
    let mut v124: u32 = v123.wrapping_add(1551796194u32);
    let mut v125: u32 = v119 ^ 1089665807u32;
    let mut v126: u32 = v124 ^ 1551796194u32;
    let mut v127: u32 = v125 | v126;
    let mut v128: u32 = v127 << 1 as u64;
    let mut v129: u32 = v128 & 14010880u32;
    let mut v130: u32 = v127.wrapping_sub(v129);
    let mut v131: u32 = v130 << 8 as u64;
    let mut v132: u32 = v131.wrapping_add(1793392640u32);
    let mut v133: u32 = v132 ^ 1793392640u32;
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134 & 1301286400u32;
    let mut v136: u32 = v133.wrapping_add(650643396u32);
    let mut v137: u32 = v136.wrapping_sub(v135);
    let mut v138: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v139: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v140: u64 = v139
        .wrapping_add(46 as u64);
    let mut v141: u64 = prefix_read_sized::<1>(ctx, v140);
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142 & 255u32;
    let mut v144: u32 = v137 ^ 650643396u32;
    let mut v145: u32 = v76 ^ 1572147346u32;
    let mut v146: u32 = v144 | v145;
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v7
        .wrapping_add(18446744073709541568 as u64);
    prefix_write_sized::<8>(ctx, v148, v147);
    let mut v150: u32 = v146 << 1 as u64;
    let mut v151: u64 = v150 as u64;
    let mut v152: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<4>(ctx, v152, v151);
    let mut v154: u64 = v83
        .wrapping_add(1457 as u64);
    let mut v155: u64 = prefix_read_sized::<1>(ctx, v154);
    let mut v156: u32 = v155 as u32;
    let mut v157: u32 = v156 & 255u32;
    let mut v158: u32 = v157 ^ 50u32;
    let mut v159: u32 = v158 << 1 as u64;
    let mut v160: u32 = v159 & 314u32;
    let mut v161: u32 = v158.wrapping_sub(v160);
    let mut v162: u32 = v161 << 8 as u64;
    let mut v163: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u64 = v164
        .wrapping_add(1290 as u64);
    let mut v166: u64 = prefix_read_sized::<1>(ctx, v165);
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = v167 & 255u32;
    let mut v169: u32 = v168 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 98u32;
    let mut v172: u32 = v169.wrapping_sub(v171);
    let mut v173: u32 = v172 << 16 as u64;
    let mut v174: u32 = v173.wrapping_add(1680932864u32);
    let mut v175: u32 = v174 ^ 1680932864u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 2032009216u32;
    let mut v178: u32 = v175.wrapping_add(2089760999u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v162.wrapping_add(4234648832u32);
    let mut v181: u32 = v180 ^ 4234648832u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 77865984u32;
    let mut v184: u32 = v181.wrapping_add(38933182u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v179 ^ 2089760999u32;
    let mut v187: u32 = v185 ^ 38933182u32;
    let mut v188: u32 = v186 | v187;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 4011946416u32;
    let mut v191: u32 = v188.wrapping_add(2005973208u32);
    let mut v192: u32 = v191.wrapping_sub(v190);
    let mut v193: u32 = v143 ^ 50u32;
    let mut v194: u32 = v143 << 1 as u64;
    let mut v195: u32 = v194 & 392u32;
    let mut v196: u32 = v193.wrapping_add(507906500u32);
    let mut v197: u32 = v196.wrapping_sub(v195);
    let mut v198: u32 = v192 ^ 2005973208u32;
    let mut v199: u32 = v197 ^ 507906500u32;
    let mut v200: u32 = v198 | v199;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 7659436u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203 << 8 as u64;
    let mut v205: u64 = v89
        .wrapping_add(2079 as u64);
    let mut v206: u64 = prefix_read_sized::<1>(ctx, v205);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207 & 255u32;
    let mut v209: u32 = v204.wrapping_add(3127891456u32);
    let mut v210: u32 = v209 ^ 3127891456u32;
    let mut v211: u32 = v210 << 1 as u64;
    let mut v212: u32 = v211 & 3178897920u32;
    let mut v213: u32 = v210.wrapping_add(1589449148u32);
    let mut v214: u32 = v213.wrapping_sub(v212);
    let mut v215: u32 = v208 ^ 50u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 462u32;
    let mut v218: u32 = v215.wrapping_add(127407335u32);
    let mut v219: u32 = v218.wrapping_sub(v217);
    let mut v220: u32 = v214 ^ 1589449148u32;
    let mut v221: u32 = v219 ^ 127407335u32;
    let mut v222: u32 = v220 | v221;
    let mut v223: u64 = v222 as u64;
    let mut v224: u64 = v7
        .wrapping_add(18446744073709541680 as u64);
    prefix_write_sized::<8>(ctx, v224, v223);
    let mut v226: u32 = v222 << 1 as u64;
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<4>(ctx, v228, v227);
    let mut v230: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u64 = v231
        .wrapping_add(395 as u64);
    let mut v233: u64 = prefix_read_sized::<1>(ctx, v232);
    let mut v234: u32 = v233 as u32;
    let mut v235: u32 = v234 & 255u32;
    let mut v236: u32 = v235 ^ 50u32;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 76u32;
    let mut v239: u32 = v236.wrapping_sub(v238);
    let mut v240: u32 = v239 << 16 as u64;
    let mut v241: u64 = v164
        .wrapping_add(4074 as u64);
    let mut v242: u64 = prefix_read_sized::<1>(ctx, v241);
    let mut v243: u32 = v242 as u32;
    let mut v244: u32 = v243 & 255u32;
    let mut v245: u32 = v240.wrapping_add(3894804480u32);
    let mut v246: u32 = v245 ^ 3894804480u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 249036800u32;
    let mut v249: u32 = v246.wrapping_add(1198289580u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v124 << 8 as u64;
    let mut v252: u32 = v251 ^ 2122834432u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 874562048u32;
    let mut v255: u32 = v252.wrapping_add(437281116u32);
    let mut v256: u32 = v255.wrapping_sub(v254);
    let mut v257: u32 = v250 ^ 1198289580u32;
    let mut v258: u32 = v256 ^ 437281116u32;
    let mut v259: u32 = v257 | v258;
    let mut v260: u32 = v259 << 1 as u64;
    let mut v261: u32 = v260 & 855302684u32;
    let mut v262: u32 = v259.wrapping_add(427651342u32);
    let mut v263: u32 = v262.wrapping_sub(v261);
    let mut v264: u32 = v244 ^ 50u32;
    let mut v265: u32 = v264 << 1 as u64;
    let mut v266: u32 = v265 & 182u32;
    let mut v267: u32 = v264.wrapping_add(242835547u32);
    let mut v268: u32 = v267.wrapping_sub(v266);
    let mut v269: u32 = v263 ^ 427651342u32;
    let mut v270: u32 = v268 ^ 242835547u32;
    let mut v271: u32 = v269 | v270;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 15629532u32;
    let mut v274: u32 = v271.wrapping_sub(v273);
    let mut v275: u32 = v274 << 8 as u64;
    let mut v276: u32 = v275.wrapping_add(4148063744u32);
    let mut v277: u32 = v276 ^ 4148063744u32;
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 578580992u32;
    let mut v280: u32 = v277.wrapping_add(289290566u32);
    let mut v281: u32 = v280.wrapping_sub(v279);
    let mut v282: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v283: u64 = prefix_read_sized::<8>(ctx, v282);
    let mut v284: u64 = v283
        .wrapping_add(3050 as u64);
    let mut v285: u64 = prefix_read_sized::<1>(ctx, v284);
    let mut v286: u32 = v285 as u32;
    let mut v287: u32 = v286 & 255u32;
    let mut v288: u32 = v287 ^ 50u32;
    let mut v289: u32 = v288 << 1 as u64;
    let mut v290: u32 = v289 & 328u32;
    let mut v291: u32 = v288.wrapping_add(14967972u32);
    let mut v292: u32 = v291.wrapping_sub(v290);
    let mut v293: u32 = v281 ^ 289290566u32;
    let mut v294: u32 = v292 ^ 14967972u32;
    let mut v295: u32 = v293 | v294;
    let mut v296: u64 = v295 as u64;
    let mut v297: u64 = v7
        .wrapping_add(18446744073709541624 as u64);
    prefix_write_sized::<8>(ctx, v297, v296);
    let mut v299: u32 = v295 << 1 as u64;
    let mut v300: u64 = v299 as u64;
    let mut v301: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<4>(ctx, v301, v300);
    let mut v303: u64 = v164
        .wrapping_add(2792 as u64);
    let mut v304: u64 = prefix_read_sized::<1>(ctx, v303);
    let mut v305: u8 = v304 as u8;
    let mut v306: u8 = (if 4 as u64
        & 7 as u64 == 0 as u64
    {
        v305 as u64
    } else {
        (v305 as u64)
            << (4 as u64 & 7 as u64)
            | v305 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        4 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v307: u8 = v306 ^ 35u8;
    let mut v308: u8 = (if 4 as u64
        & 7 as u64 == 0 as u64
    {
        v307 as u64
    } else {
        (v307 as u64)
            << (4 as u64 & 7 as u64)
            | v307 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        4 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v309: u32 = v308 as u32;
    let mut v310: u32 = v309 << 1 as u64;
    let mut v311: u32 = v310 & 406u32;
    let mut v312: u32 = v309.wrapping_sub(v311);
    let mut v313: u32 = v312 << 16 as u64;
    let mut v314: u64 = v83
        .wrapping_add(5705 as u64);
    let mut v315: u64 = prefix_read_sized::<1>(ctx, v314);
    let mut v316: u32 = v315 as u32;
    let mut v317: u32 = v316 & 255u32;
    let mut v318: u32 = v317 ^ 50u32;
    let mut v319: u32 = v318 << 1 as u64;
    let mut v320: u32 = v319 & 426u32;
    let mut v321: u32 = v318.wrapping_add(1350387413u32);
    let mut v322: u32 = v321.wrapping_sub(v320);
    let mut v323: u64 = v61
        .wrapping_add(1601 as u64);
    let mut v324: u64 = prefix_read_sized::<1>(ctx, v323);
    let mut v325: u32 = v324 as u32;
    let mut v326: u32 = v325 & 255u32;
    let mut v327: u32 = v326 ^ 50u32;
    let mut v328: u32 = v326 << 1 as u64;
    let mut v329: u32 = v328 & 266u32;
    let mut v330: u32 = v327.wrapping_sub(v329);
    let mut v331: u32 = v330 << 8 as u64;
    let mut v332: u32 = v313.wrapping_add(2714435584u32);
    let mut v333: u32 = v332 ^ 2714435584u32;
    let mut v334: u32 = v333 << 1 as u64;
    let mut v335: u32 = v334 & 925892608u32;
    let mut v336: u32 = v333.wrapping_add(1536696713u32);
    let mut v337: u32 = v336.wrapping_sub(v335);
    let mut v338: u32 = v331.wrapping_add(4211377408u32);
    let mut v339: u32 = v338 ^ 4211377408u32;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 1569441792u32;
    let mut v342: u32 = v339.wrapping_add(784721118u32);
    let mut v343: u32 = v342.wrapping_sub(v341);
    let mut v344: u32 = v337 ^ 1536696713u32;
    let mut v345: u32 = v343 ^ 784721118u32;
    let mut v346: u32 = v344 | v345;
    let mut v347: u32 = v346 << 1 as u64;
    let mut v348: u32 = v347 & 1312253804u32;
    let mut v349: u32 = v346.wrapping_add(656126902u32);
    let mut v350: u32 = v349.wrapping_sub(v348);
    let mut v351: u64 = v61
        .wrapping_add(2663 as u64);
    let mut v352: u64 = prefix_read_sized::<1>(ctx, v351);
    let mut v353: u64 = v352 & (255 as u64);
    let mut v354: u32 = v350 ^ 656126902u32;
    let mut v355: u32 = v322 ^ 1350387413u32;
    let mut v356: u32 = v354 | v355;
    let mut v357: u32 = v356 << 1 as u64;
    let mut v358: u32 = v357 & 13159076u32;
    let mut v359: u32 = v356.wrapping_sub(v358);
    let mut v360: u32 = v359 << 8 as u64;
    let mut v361: u32 = v360.wrapping_add(1684361728u32);
    let mut v362: u32 = v361 ^ 1684361728u32;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 & 4074816512u32;
    let mut v365: u32 = v362.wrapping_add(2037408392u32);
    let mut v366: u32 = v365.wrapping_sub(v364);
    let mut v367: u64 = v353 ^ (50 as u64);
    let mut v368: u64 = v367 << 1 as u64;
    let mut v369: u64 = v368 & (120 as u64);
    let mut v370: u64 = v367.wrapping_sub(v369);
    let mut v371: u32 = v370 as u32;
    let mut v372: u32 = v371.wrapping_add(781168956u32);
    let mut v373: u32 = v366 ^ 2037408392u32;
    let mut v374: u32 = v372 ^ 781168956u32;
    let mut v375: u32 = v373 | v374;
    let mut v376: u64 = v375 as u64;
    let mut v377: u64 = v83
        .wrapping_add(5356 as u64);
    let mut v378: u64 = prefix_read_sized::<1>(ctx, v377);
    let mut v379: u32 = v378 as u32;
    let mut v380: u32 = v379 & 255u32;
    let mut v381: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v382: u64 = prefix_read_sized::<8>(ctx, v381);
    let mut v383: u64 = v382
        .wrapping_add(2883 as u64);
    let mut v384: u64 = prefix_read_sized::<1>(ctx, v383);
    let mut v385: u32 = v384 as u32;
    let mut v386: u32 = v385 & 255u32;
    let mut v387: u64 = v164
        .wrapping_add(1768 as u64);
    let mut v388: u64 = prefix_read_sized::<1>(ctx, v387);
    let mut v389: u32 = v388 as u32;
    let mut v390: u32 = v389 & 255u32;
    let mut v391: u32 = v390 ^ 50u32;
    let mut v392: u32 = v391 << 1 as u64;
    let mut v393: u32 = v392 & 332u32;
    let mut v394: u32 = v391.wrapping_add(313527462u32);
    let mut v395: u32 = v394.wrapping_sub(v393);
    let mut v396: u32 = v386 ^ 50u32;
    let mut v397: u32 = v396 << 1 as u64;
    let mut v398: u32 = v397 & 490u32;
    let mut v399: u32 = v396.wrapping_sub(v398);
    let mut v400: u32 = v399 << 16 as u64;
    let mut v401: u32 = v380 ^ 50u32;
    let mut v402: u32 = v401 << 1 as u64;
    let mut v403: u32 = v402 & 416u32;
    let mut v404: u32 = v401.wrapping_sub(v403);
    let mut v405: u32 = v404 << 8 as u64;
    let mut v406: u32 = v400.wrapping_add(2633302016u32);
    let mut v407: u32 = v406 ^ 2633302016u32;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 1945632768u32;
    let mut v410: u32 = v407.wrapping_add(972873379u32);
    let mut v411: u32 = v410.wrapping_sub(v409);
    let mut v412: u32 = v405.wrapping_add(2394607616u32);
    let mut v413: u32 = v412 ^ 2394607616u32;
    let mut v414: u32 = v413 << 1 as u64;
    let mut v415: u32 = v414 & 1288994304u32;
    let mut v416: u32 = v413.wrapping_add(1718239051u32);
    let mut v417: u32 = v416.wrapping_sub(v415);
    let mut v418: u64 = v67
        .wrapping_add(1343 as u64);
    let mut v419: u64 = prefix_read_sized::<1>(ctx, v418);
    let mut v420: u64 = v419 & (255 as u64);
    let mut v421: u32 = v411 ^ 972873379u32;
    let mut v422: u32 = v417 ^ 1718239051u32;
    let mut v423: u32 = v421 | v422;
    let mut v424: u32 = v423 << 1 as u64;
    let mut v425: u32 = v424 & 1350343012u32;
    let mut v426: u32 = v423.wrapping_add(675171506u32);
    let mut v427: u32 = v426.wrapping_sub(v425);
    let mut v428: u32 = v427 ^ 675171506u32;
    let mut v429: u32 = v395 ^ 313527462u32;
    let mut v430: u32 = v428 | v429;
    let mut v431: u32 = v430 << 1 as u64;
    let mut v432: u32 = v431 & 2701548u32;
    let mut v433: u32 = v430.wrapping_sub(v432);
    let mut v434: u32 = v433 << 8 as u64;
    let mut v435: u64 = v420 ^ (50 as u64);
    let mut v436: u64 = v435 << 1 as u64;
    let mut v437: u64 = v436 & (470 as u64);
    let mut v438: u64 = v435.wrapping_sub(v437);
    let mut v439: u32 = v438 as u32;
    let mut v440: u32 = v439.wrapping_add(1741572075u32);
    let mut v441: u32 = v434.wrapping_add(2493281792u32);
    let mut v442: u32 = v441 ^ 2493281792u32;
    let mut v443: u32 = v442 << 1 as u64;
    let mut v444: u32 = v443 & 1424755712u32;
    let mut v445: u32 = v442.wrapping_add(712377940u32);
    let mut v446: u32 = v445.wrapping_sub(v444);
    let mut v447: u32 = v446 ^ 712377940u32;
    let mut v448: u32 = v440 ^ 1741572075u32;
    let mut v449: u32 = v447 | v448;
    let mut v450: u64 = v449 as u64;
    let mut v451: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v452: u64 = prefix_read_sized::<8>(ctx, v451);
    let mut v453: u64 = v452
        .wrapping_add(1639 as u64);
    let mut v454: u64 = prefix_read_sized::<1>(ctx, v453);
    let mut v455: u32 = v454 as u32;
    let mut v456: u32 = v455 & 255u32;
    let mut v457: u64 = v7
        .wrapping_add(18446744073709550920 as u64);
    let mut v458: u64 = prefix_read_sized::<8>(ctx, v457);
    let mut v459: u64 = v458
        .wrapping_add(1950 as u64);
    let mut v460: u64 = prefix_read_sized::<1>(ctx, v459);
    let mut v461: u32 = v460 as u32;
    let mut v462: u32 = v461 & 255u32;
    let mut v463: u32 = v456 ^ 50u32;
    let mut v464: u32 = v463 << 1 as u64;
    let mut v465: u32 = v464 & 498u32;
    let mut v466: u32 = v463.wrapping_sub(v465);
    let mut v467: u32 = v466 << 16 as u64;
    let mut v468: u32 = v462 ^ 50u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 420u32;
    let mut v471: u32 = v468.wrapping_sub(v470);
    let mut v472: u32 = v471 << 8 as u64;
    let mut v473: u32 = v467.wrapping_add(2616786944u32);
    let mut v474: u32 = v473 ^ 2616786944u32;
    let mut v475: u32 = v474 << 1 as u64;
    let mut v476: u32 = v475 & 154009600u32;
    let mut v477: u32 = v474.wrapping_add(77012067u32);
    let mut v478: u32 = v477.wrapping_sub(v476);
    let mut v479: u32 = v472.wrapping_add(4160279040u32);
    let mut v480: u32 = v479 ^ 4160279040u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 536226816u32;
    let mut v483: u32 = v480.wrapping_add(1341855402u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v486: u64 = prefix_read_sized::<8>(ctx, v485);
    let mut v487: u64 = v486
        .wrapping_add(5591 as u64);
    let mut v488: u64 = prefix_read_sized::<1>(ctx, v487);
    let mut v489: u32 = v488 as u32;
    let mut v490: u32 = v489 & 255u32;
    let mut v491: u32 = v478 ^ 77012067u32;
    let mut v492: u32 = v484 ^ 1341855402u32;
    let mut v493: u32 = v492 | v491;
    let mut v494: u32 = v493 << 1 as u64;
    let mut v495: u32 = v494 & 951699926u32;
    let mut v496: u32 = v493.wrapping_add(475849963u32);
    let mut v497: u32 = v496.wrapping_sub(v495);
    let mut v498: u32 = v490 ^ 50u32;
    let mut v499: u32 = v498 << 1 as u64;
    let mut v500: u32 = v499 & 428u32;
    let mut v501: u32 = v498.wrapping_add(1741414358u32);
    let mut v502: u32 = v501.wrapping_sub(v500);
    let mut v503: u64 = v452
        .wrapping_add(3209 as u64);
    let mut v504: u64 = prefix_read_sized::<1>(ctx, v503);
    let mut v505: u32 = v504 as u32;
    let mut v506: u32 = v505 & 255u32;
    let mut v507: u32 = v497 ^ 475849963u32;
    let mut v508: u32 = v502 ^ 1741414358u32;
    let mut v509: u32 = v507 | v508;
    let mut v510: u32 = v509 << 1 as u64;
    let mut v511: u32 = v510 & 7527226u32;
    let mut v512: u32 = v509.wrapping_sub(v511);
    let mut v513: u32 = v512 << 8 as u64;
    let mut v514: u32 = v513.wrapping_add(963484928u32);
    let mut v515: u32 = v514 ^ 963484928u32;
    let mut v516: u32 = v515 << 1 as u64;
    let mut v517: u32 = v516 & 4149071360u32;
    let mut v518: u32 = v515.wrapping_add(2074535747u32);
    let mut v519: u32 = v518.wrapping_sub(v517);
    let mut v520: u32 = v506 ^ 50u32;
    let mut v521: u32 = v520 << 1 as u64;
    let mut v522: u32 = v521 & 330u32;
    let mut v523: u32 = v520.wrapping_add(711514277u32);
    let mut v524: u32 = v523.wrapping_sub(v522);
    let mut v525: u64 = v7
        .wrapping_add(18446744073709541576 as u64);
    prefix_write_sized::<8>(ctx, v525, v376);
    let mut v527: u32 = v375 << 1 as u64;
    let mut v528: u64 = v527 as u64;
    let mut v529: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<4>(ctx, v529, v528);
    let mut v531: u32 = v519 ^ 2074535747u32;
    let mut v532: u32 = v524 ^ 711514277u32;
    let mut v533: u32 = v531 | v532;
    let mut v534: u64 = v533 as u64;
    let mut v535: u64 = v5 << 32 as u64;
    let mut v536: u64 = (v535 as i64 >> 30 as u64)
        as u64;
    let mut v537: u64 = v15.wrapping_add(v536);
    let mut v538: u64 = prefix_read_sized::<4>(ctx, v537);
    let mut v539: u64 = v538 << 32 as u64;
    let mut v540: u64 = (v539 as i64 >> 32 as u64)
        as u64;
    let mut v541: u64 = p1
        .wrapping_add(3114039 as u64);
    let mut v542: u64 = v540.wrapping_add(v541);
    let mut v543: u8 = ((v542 < v541) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v544: u64 = (18446744073706437576 as u64)
        .wrapping_sub(p1);
    let mut v545: u64 = v544 ^ v540;
    let mut v546: u64 = v542 ^ v541;
    let mut v547: u64 = v546 & v545;
    let mut v548: u8 = ((v542 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v549: u8 = v542 as u8;
    let mut v550: u8 = (v549 as u64 >> 4 as u64)
        as u8;
    let mut v551: u8 = v550 ^ v549;
    let mut v552: u8 = (v551 as u64 >> 2 as u64)
        as u8;
    let mut v553: u8 = v552 ^ v551;
    let mut v554: u8 = (v553 as u64 >> 1 as u64)
        as u8;
    let mut v555: u8 = v554 ^ v553;
    let mut v556: u64 = v7
        .wrapping_add(18446744073709544440 as u64);
    prefix_write_sized::<8>(ctx, v556, v450);
    let mut v558: u32 = v449 << 1 as u64;
    let mut v559: u64 = v558 as u64;
    let mut v560: u64 = v7
        .wrapping_add(18446744073709541640 as u64);
    prefix_write_sized::<8>(ctx, v560, v534);
    let mut v562: u32 = v533 << 1 as u64;
    let mut v563: u64 = v562 as u64;
    let mut v564: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<4>(ctx, v564, v563);
    let mut v566: u64 = p1
        .wrapping_add(3116023 as u64);
    let mut v567: u64 = v542.wrapping_sub(p1);
    *p0 = v563;
    *v0 = v450;
    *v1 = v542;
    *v2 = v534;
    *v3 = v452;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v164;
    *v11 = 2859588109 as u64;
    *v13 = v26;
    *v14 = v15;
    *v16 = v559;
    *v17 = v566;
    *v19 = v67;
    *v21 = 2085547485 as u64;
    let mut v584: u8 = v555 << 2 as u64;
    let mut v585: u8 = v584 & 4u8;
    let mut v586: u8 = v543;
    let mut v587: u8 = v585 | v586;
    let mut v588: u8 = v587 ^ 4u8;
    let mut v589: u64 = v588 as u64;
    let mut v590: u64 = (if v548 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v591: u64 = v542 >> 56 as u64;
    let mut v592: u64 = v591 & (128 as u64);
    let mut v593: u64 = v547 >> 52 as u64;
    let mut v594: u64 = v593 & (2048 as u64);
    let mut v595: u64 = v592 | v590;
    let mut v596: u64 = v595 | v594;
    let mut v597: u64 = v596 | v589;
    *v23 = v597;
    *v24 = 2245 as u64;
    return v567;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8ba0(ctx: *mut super::prefix_context, 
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
        .wrapping_add(1446 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3115952 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8bb0(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 88u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v8 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v28 & (4294967295 as u64);
    let mut v42: u8 = ((v41 == (2085547740 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v43: u64 = v28.wrapping_add(1 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v34 as u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: u64 = (if v42 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v50: u64 = v49.wrapping_add(v18);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v42 as u64;
    let mut v53: u64 = v18.wrapping_add(v52);
    let mut v54: u64 = v53 << 32 as u64;
    let mut v55: u64 = (v54 as i64 >> 30 as u64)
        as u64;
    let mut v56: u64 = v55.wrapping_add(v20);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = v59.wrapping_add(v24);
    let mut v61: u8 = ((v60 < v59) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v62: u64 = v24 ^ v59;
    let mut v63: u64 = v62
        ^ (18446744073709551615 as u64);
    let mut v64: u64 = v60 ^ v59;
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
    *p0 = v51;
    *v1 = v2;
    *v3 = v60;
    *v48 = v45;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v51;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v44;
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
    *v47 = v103;
    *v46 = 2245 as u64;
    let mut v106: u64 = v60.wrapping_sub(p1);
    return v106;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8bf7(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: u32 = v15 as u32;
    let mut v17: u32 = v16.wrapping_mul(5621u32);
    let mut v18: u32 = v17.wrapping_add(2424498755u32);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v7.wrapping_mul(v19);
    let mut v21: u64 = v20 >> 44 as u64;
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22.wrapping_mul(4294961144u32);
    let mut v24: u32 = v23.wrapping_add(v18);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27.wrapping_add(v25);
    let mut v29: u64 = prefix_read_sized::<1>(ctx, v28);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v16.wrapping_mul(6419u32);
    let mut v33: u32 = v32.wrapping_add(319971415u32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        .wrapping_mul(125400505 as u64);
    let mut v36: u64 = v35 >> 40 as u64;
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_mul(4294958528u32);
    let mut v39: u32 = v38.wrapping_add(v33);
    let mut v40: u64 = v39 as u64;
    let mut v41: u32 = v31 ^ 3219975116u32;
    let mut v42: u32 = v30 << 1 as u64;
    let mut v43: u32 = v42 & 508u32;
    let mut v44: u32 = v43 ^ 100u32;
    let mut v45: u32 = v44.wrapping_add(v41);
    let mut v46: u32 = v45.wrapping_mul(5621u32);
    let mut v47: u32 = v46.wrapping_add(3824175275u32);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v7.wrapping_mul(v48);
    let mut v50: u64 = v49 >> 44 as u64;
    let mut v51: u32 = v50 as u32;
    let mut v52: u32 = v51.wrapping_mul(4294961144u32);
    let mut v53: u32 = v52.wrapping_add(v47);
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v27.wrapping_add(v54);
    let mut v56: u64 = prefix_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v40 << 2 as u64;
    let mut v60: u64 = v59.wrapping_add(v58);
    prefix_write_sized::<4>(ctx, v60, 1307565876 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v63: u64 = v59.wrapping_add(v62);
    let mut v64: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v65: u64 = v56 & (1 as u64);
    let mut v66: u8 = v65 as u8;
    let mut v67: u64 = v65 << 1 as u64;
    let mut v68: u8 = v67 as u8;
    let mut v69: u8 = v66.wrapping_sub(v68);
    let mut v70: u8 = (v69 as u64 >> 4 as u64) as u8;
    let mut v71: u8 = v70 ^ v69;
    let mut v72: u8 = (v71 as u64 >> 2 as u64) as u8;
    let mut v73: u8 = v72 ^ v71;
    let mut v74: u8 = (v73 as u64 >> 1 as u64) as u8;
    let mut v75: u8 = v74 ^ v73;
    let mut v76: u64 = v64 & (255 as u64);
    let mut v77: u64 = v56 & (255 as u64);
    let mut v78: u64 = v77 ^ (50 as u64);
    let mut v79: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v80: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v81: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v82: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v83: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v84: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v85: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v86: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v87: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v58;
    *v87 = v76;
    *v86 = v65;
    *v85 = v77;
    *v0 = v1;
    *v84 = v40;
    *v2 = v3;
    *v4 = v5;
    *v83 = v62;
    *v6 = v7;
    *v8 = v9;
    *v82 = v67;
    *v10 = v11;
    *v12 = v13;
    *v81 = v78;
    *v14 = v15;
    let mut v104: u8 = v75 << 2 as u64;
    let mut v105: u8 = v104 & 4u8;
    let mut v106: u8 = v105 ^ 4u8;
    let mut v107: u64 = v106 as u64;
    let mut v108: u64 = v65 << 6 as u64;
    let mut v109: u64 = v108 | v107;
    let mut v110: u8 = v69 & 128u8;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = v109 | v111;
    let mut v113: u64 = v112 | v65;
    let mut v114: u64 = v113 ^ (64 as u64);
    *v80 = v114;
    *v79 = 2245 as u64;
    let mut v117: u8 = ((v65 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v118: u64 = (if v117 as i32 != 0 {
        3116224 as u64
    } else {
        3116201 as u64
    }) as u64;
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8ca9(ctx: *mut super::prefix_context, 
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
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v2;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v2
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v48;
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
    return 3116227 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8cc0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116227 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8cc3(ctx: *mut super::prefix_context, 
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u64 = *v2;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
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
    let mut v25: u32 = v24 & 255u32;
    let mut v26: u32 = v25 ^ 88u32;
    let mut v27: u32 = v26 << 1 as u64;
    let mut v28: u32 = v27 & 104u32;
    let mut v29: u32 = v26.wrapping_add(1307565876u32);
    let mut v30: u32 = v29.wrapping_sub(v28);
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v5 << 2 as u64;
    let mut v33: u64 = v11.wrapping_add(v32);
    prefix_write_sized::<4>(ctx, v33, v31);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36.wrapping_add(v32);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v40: u64 = v21 & (4294967042 as u64);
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
    let mut v54: u64 = v38 & (255 as u64);
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v40;
    *v0 = v36;
    *v59 = v54;
    *v2 = v3;
    *v58 = v53;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v57 = v39;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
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
        3116320 as u64
    } else {
        3116291 as u64
    }) as u64;
    return v89;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8d03(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3116323 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8d20(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116323 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8d23(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v29 ^ 88u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v7 << 2 as u64;
    let mut v37: u64 = v36.wrapping_add(v1);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v5 & (4294967044 as u64);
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
    let mut v56: u64 = v45 & (4294966792 as u64);
    let mut v57: u64 = v42 & (255 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v43;
    *v0 = v40;
    *v2 = v57;
    *v4 = v5;
    *v60 = v56;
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
        3116400 as u64
    } else {
        3116377 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8d59(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v3;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3116403 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8d70(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116403 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8d73(ctx: *mut super::prefix_context, 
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
    let mut v32: u32 = v31 ^ 88u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v1);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v5 & (8 as u64);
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
    *v0 = v42;
    *v2 = v47;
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
    let mut v66: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v66;
    *v48 = 2245 as u64;
    let mut v69: u64 = (if v46 as i32 != 0 {
        3116480 as u64
    } else {
        3116450 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8da2(ctx: *mut super::prefix_context, 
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
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3116483 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8dc0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116483 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8dc3(ctx: *mut super::prefix_context, 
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
    let mut v32: u32 = v31 ^ 88u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v1);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v27 & (16 as u64);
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
    *v0 = v42;
    *v2 = v47;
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
    let mut v66: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v66;
    *v48 = 2245 as u64;
    let mut v69: u64 = (if v46 as i32 != 0 {
        3116560 as u64
    } else {
        3116531 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8df3(ctx: *mut super::prefix_context, 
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
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3116563 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8e10(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116563 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8e13(ctx: *mut super::prefix_context, 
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
    let mut v32: u32 = v31 ^ 88u32;
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33 & 104u32;
    let mut v35: u32 = v32.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v34);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v9 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v1);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v27
        & (18446744073709551392 as u64);
    let mut v46: u8 = v45 as u8;
    let mut v47: u64 = v27 << 1 as u64;
    let mut v48: u64 = v47 & (4294966848 as u64);
    let mut v49: u8 = v48 as u8;
    let mut v50: u8 = v46.wrapping_sub(v49);
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 | v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u8 = ((v46 as i32 == v49 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u8 = (((v46 as i32) < v49 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u64 = v44 & (255 as u64);
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v48;
    *v0 = v42;
    *v2 = v59;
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
    *v26 = v45;
    *v28 = v29;
    let mut v78: u8 = v56 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v58;
    let mut v81: u8 = v79 | v80;
    let mut v82: u8 = v81 ^ 4u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u8 = v50 & 128u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = v84 | v86;
    let mut v88: u64 = v87 | v83;
    *v61 = v88;
    *v60 = 2245 as u64;
    let mut v91: u64 = (if v57 as i32 != 0 {
        3116640 as u64
    } else {
        3116614 as u64
    }) as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8e46(ctx: *mut super::prefix_context, 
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
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3116643 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8e60(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116643 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8e63(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v29 ^ 88u32;
    let mut v31: u32 = v30 << 1 as u64;
    let mut v32: u32 = v31 & 104u32;
    let mut v33: u32 = v30.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v7 << 2 as u64;
    let mut v37: u64 = v36.wrapping_add(v1);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v5 & (4294967104 as u64);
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
    let mut v55: u8 = v47 & v46;
    let mut v56: u8 = (((v44 as i32) < v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v57: u64 = v45 & (4294966912 as u64);
    let mut v58: u64 = v42 & (255 as u64);
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v40;
    *v0 = v57;
    *v2 = v58;
    *v4 = v5;
    *v61 = v43;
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
    let mut v78: u8 = v53 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v56;
    let mut v81: u8 = v79 | v80;
    let mut v82: u8 = v81 ^ 4u8;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = (if v54 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v85: u8 = v47 & 128u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u8 = (v55 as u64 >> 7 as u64) as u8;
    let mut v88: u64 = v87 as u64;
    let mut v89: u64 = v88 << 11 as u64;
    let mut v90: u64 = v84 | v86;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v83;
    *v60 = v92;
    *v59 = 2245 as u64;
    let mut v95: u64 = (if v54 as i32 != 0 {
        3116720 as u64
    } else {
        3116694 as u64
    }) as u64;
    return v95;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8e96(ctx: *mut super::prefix_context, 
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
    let mut v38: u8 = v37 ^ 94u8;
    let mut v39: u8 = ((v37 as i32
        == 94 as u64 as u8 as i32)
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
    return 3116723 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8eb0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3116723 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8eb3(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 88u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v8 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u8 = v6 as u8;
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
    *p0 = v42;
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
    let mut v79: u64 = v6 & (128 as u64);
    let mut v80: u64 = v78 | v79;
    let mut v81: u64 = v80 | v77;
    *v56 = v81;
    *v55 = 2245 as u64;
    let mut v84: u8 = (((v45 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u64 = (if v84 as i32 != 0 {
        3115936 as u64
    } else {
        3116770 as u64
    }) as u64;
    return v85;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8ee2(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 108u8;
    let mut v6: u8 = ((v4 as i32
        == 108 as u64 as u8 as i32)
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
    return 3115952 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8eed(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = v0.wrapping_add(7 as u64);
    let mut v24: u64 = v23 & (4294967295 as u64);
    let mut v25: u64 = v8
        .wrapping_add(18446744073709541560 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709541568 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(70349244 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v8
        .wrapping_add(18446744073709541680 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        .wrapping_add(1892780332 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v8
        .wrapping_add(18446744073709541624 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41
        .wrapping_add(1388589296 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709541576 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1328249597 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709544440 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49
        .wrapping_add(1314139838 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v51);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709541640 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(1549045956 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 & (140698488 as u64);
    prefix_write_sized::<4>(ctx, v57, v59);
    let mut v61: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 & (3785560664 as u64);
    prefix_write_sized::<4>(ctx, v61, v63);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 & (2777178592 as u64);
    prefix_write_sized::<4>(ctx, v65, v67);
    let mut v69: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 & (2656499194 as u64);
    prefix_write_sized::<4>(ctx, v69, v71);
    let mut v73: u64 = v17 & (2628279676 as u64);
    let mut v74: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v75 & (3098091912 as u64);
    prefix_write_sized::<4>(ctx, v74, v76);
    let mut v78: u64 = v0 << 32 as u64;
    let mut v79: u64 = (v78 as i64 >> 30 as u64)
        as u64;
    let mut v80: u64 = v15.wrapping_add(v79);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v81 << 32 as u64;
    let mut v83: u64 = (v82 as i64 >> 32 as u64)
        as u64;
    let mut v84: u64 = p1
        .wrapping_add(3116781 as u64);
    let mut v85: u64 = v83.wrapping_add(v84);
    let mut v86: u8 = ((v85 < v84) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v87: u64 = (18446744073706434834 as u64)
        .wrapping_sub(p1);
    let mut v88: u64 = v87 ^ v83;
    let mut v89: u64 = v85 ^ v84;
    let mut v90: u64 = v89 & v88;
    let mut v91: u8 = ((v85 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v92: u8 = v85 as u8;
    let mut v93: u8 = (v92 as u64 >> 4 as u64) as u8;
    let mut v94: u8 = v93 ^ v92;
    let mut v95: u8 = (v94 as u64 >> 2 as u64) as u8;
    let mut v96: u8 = v95 ^ v94;
    let mut v97: u8 = (v96 as u64 >> 1 as u64) as u8;
    let mut v98: u8 = v97 ^ v96;
    let mut v99: u64 = p1
        .wrapping_add(3116992 as u64);
    let mut v100: u64 = v85.wrapping_sub(p1);
    *p0 = 820023231 as u64;
    *v1 = v2;
    *v3 = v35;
    *v4 = v51;
    *v5 = v99;
    *v6 = v85;
    *v7 = v8;
    *v9 = v10;
    *v11 = 2859588109 as u64;
    *v12 = v47;
    *v13 = v43;
    *v14 = v15;
    *v16 = v73;
    *v18 = v39;
    *v19 = v24;
    *v20 = v56;
    let mut v117: u8 = v98 << 2 as u64;
    let mut v118: u8 = v117 & 4u8;
    let mut v119: u8 = v86;
    let mut v120: u8 = v118 | v119;
    let mut v121: u8 = v120 ^ 4u8;
    let mut v122: u64 = v121 as u64;
    let mut v123: u64 = (if v91 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v124: u64 = v85 >> 56 as u64;
    let mut v125: u64 = v124 & (128 as u64);
    let mut v126: u64 = v90 >> 52 as u64;
    let mut v127: u64 = v126 & (2048 as u64);
    let mut v128: u64 = v125 | v123;
    let mut v129: u64 = v128 | v127;
    let mut v130: u64 = v129 | v122;
    *v21 = v130;
    *v22 = 2245 as u64;
    return v100;
}
pub(crate) unsafe fn temari_spc_key_setup_2f8fc0(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v26.wrapping_add(1937001105u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v32.wrapping_add(v27);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v25.wrapping_mul(5621u32);
    let mut v36: u32 = v35.wrapping_add(3461725174u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v10.wrapping_mul(v37);
    let mut v39: u64 = v38 >> 44 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294961144u32);
    let mut v42: u32 = v41.wrapping_add(v36);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v34 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v48 & (255 as u64);
    let mut v50: u64 = v49 ^ (6 as u64);
    let mut v51: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52.wrapping_add(v43);
    prefix_write_sized::<1>(ctx, v53, v50);
    let mut v55: u64 = v0 & (4294967295 as u64);
    let mut v56: u8 = ((v55 == (820023486 as u64))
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
        4 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v65: u64 = v64 as u64;
    let mut v66: u64 = v56 as u64;
    let mut v67: u32 = v22 as u32;
    let mut v68: u64 = v22.wrapping_add(v66);
    let mut v69: u32 = v67.wrapping_sub(v64);
    let mut v70: u64 = v69 as u64;
    let mut v71: u64 = v68 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v16);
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
    *v1 = v2;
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
    *v21 = v70;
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
pub(crate) unsafe fn temari_spc_key_setup_2f903c(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v3.wrapping_sub(v32);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709541568 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v24.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709541680 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v18.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v10
        .wrapping_add(18446744073709541624 as u64);
    prefix_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v16.wrapping_sub(v50);
    let mut v52: u64 = v51 & (4294967295 as u64);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709541576 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709544440 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56.wrapping_sub(v22);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v58);
    let mut v60: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v28.wrapping_sub(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v10
        .wrapping_add(18446744073709541640 as u64);
    prefix_write_sized::<8>(ctx, v64, v63);
    let mut v66: u64 = v26 << 32 as u64;
    let mut v67: u64 = v26
        .wrapping_add(4294967294 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    let mut v69: u64 = (v66 as i64 >> 30 as u64)
        as u64;
    let mut v70: u64 = v69.wrapping_add(v20);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 << 32 as u64;
    let mut v73: u64 = (v72 as i64 >> 32 as u64)
        as u64;
    let mut v74: u64 = p1
        .wrapping_add(3117116 as u64);
    let mut v75: u64 = v73.wrapping_add(v74);
    let mut v76: u8 = ((v75 < v74) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v77: u64 = (18446744073706434499 as u64)
        .wrapping_sub(p1);
    let mut v78: u64 = v77 ^ v73;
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
    let mut v89: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v75.wrapping_sub(p1);
    *p0 = v73;
    *v0 = v1;
    *v2 = v34;
    *v4 = v75;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v52;
    *v17 = 2859588109 as u64;
    *v19 = 1585471376 as u64;
    *v21 = v90;
    *v23 = v40;
    *v25 = v68;
    *v27 = v63;
    let mut v108: u8 = v88 << 2 as u64;
    let mut v109: u8 = v108 & 4u8;
    let mut v110: u8 = v76;
    let mut v111: u8 = v109 | v110;
    let mut v112: u8 = v111 ^ 4u8;
    let mut v113: u64 = v112 as u64;
    let mut v114: u64 = (if v81 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v115: u64 = v75 >> 56 as u64;
    let mut v116: u64 = v115 & (128 as u64);
    let mut v117: u64 = v80 >> 52 as u64;
    let mut v118: u64 = v117 & (2048 as u64);
    let mut v119: u64 = v116 | v114;
    let mut v120: u64 = v119 | v118;
    let mut v121: u64 = v120 | v113;
    *v29 = v121;
    *v30 = 2245 as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2f90c0(ctx: *mut super::prefix_context, 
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
        .wrapping_add(1446 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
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
    return 3117264 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f90d0(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = v8
        .wrapping_add(18446744073709551400 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u32 = v4 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 62u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = 0u32.wrapping_sub(v31);
    let mut v33: u32 = v29.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v31);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v0 << 2 as u64;
    let mut v37: u64 = v6.wrapping_add(v36);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v18 & (4294967295 as u64);
    let mut v40: u8 = ((v39 == (1585471631 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v41: u64 = v18.wrapping_add(1 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v32 as u64;
    let mut v44: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v45: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: u64 = (if v40 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v50: u64 = v49.wrapping_add(v22);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v40 as u64;
    let mut v53: u64 = v22.wrapping_add(v52);
    let mut v54: u64 = v53 << 32 as u64;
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
        .wrapping_add(3117355 as u64);
    let mut v62: u64 = v60.wrapping_add(v61);
    let mut v63: u8 = ((v62 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v64: u64 = (18446744073706434260 as u64)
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
    *p0 = v51;
    *v1 = v2;
    *v48 = v61;
    *v3 = v62;
    *v5 = v6;
    *v47 = v43;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v42;
    *v46 = v26;
    *v19 = v20;
    *v21 = v51;
    *v23 = v24;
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
    *v45 = v105;
    *v44 = 2245 as u64;
    let mut v108: u64 = v62.wrapping_sub(p1);
    return v108;
}
pub(crate) unsafe fn temari_spc_key_setup_2f912b(ctx: *mut super::prefix_context, 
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: u32 = v7 as u32;
    let mut v13: u32 = v12.wrapping_mul(5621u32);
    let mut v14: u32 = v13.wrapping_add(148728564u32);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v5.wrapping_mul(v15);
    let mut v17: u64 = v16 >> 44 as u64;
    let mut v18: u32 = v17 as u32;
    let mut v19: u32 = v18.wrapping_mul(4294961144u32);
    let mut v20: u32 = v19.wrapping_add(v14);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v23
        .wrapping_add(1639 as u64);
    let mut v25: u64 = prefix_read_sized::<1>(ctx, v24);
    let mut v26: u64 = v25 & (255 as u64);
    let mut v27: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<4>(ctx, v27, v26);
    let mut v29: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30
        .wrapping_add(774 as u64);
    let mut v32: u64 = prefix_read_sized::<1>(ctx, v31);
    let mut v33: u64 = v32 & (255 as u64);
    let mut v34: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v21);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40 & 255u32;
    let mut v42: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(5796 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(1988 as u64);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(501 as u64);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u64 = v53 & (255 as u64);
    let mut v55: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58
        .wrapping_add(5485 as u64);
    let mut v60: u64 = prefix_read_sized::<1>(ctx, v59);
    let mut v61: u64 = v60 & (255 as u64);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v9
        .wrapping_add(2041 as u64);
    let mut v65: u64 = prefix_read_sized::<1>(ctx, v64);
    let mut v66: u64 = v65 & (255 as u64);
    let mut v67: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(448 as u64);
    let mut v72: u64 = prefix_read_sized::<1>(ctx, v71);
    let mut v73: u64 = v72 & (255 as u64);
    let mut v74: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v74, v73);
    let mut v76: u64 = v51
        .wrapping_add(1017 as u64);
    let mut v77: u64 = prefix_read_sized::<1>(ctx, v76);
    let mut v78: u64 = v77 & (255 as u64);
    let mut v79: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v79, v78);
    let mut v81: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v82: u64 = prefix_read_sized::<8>(ctx, v81);
    let mut v83: u64 = v82
        .wrapping_add(5318 as u64);
    let mut v84: u64 = prefix_read_sized::<1>(ctx, v83);
    let mut v85: u64 = v84 & (255 as u64);
    let mut v86: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v86, v85);
    let mut v88: u32 = v41 ^ 3186351393u32;
    let mut v89: u32 = v40 << 1 as u64;
    let mut v90: u32 = v89 & 38u32;
    let mut v91: u32 = v90 ^ 36u32;
    let mut v92: u32 = v91.wrapping_add(v88);
    let mut v93: u32 = v92.wrapping_mul(5621u32);
    let mut v94: u32 = v93.wrapping_add(3850749955u32);
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = v5.wrapping_mul(v95);
    let mut v97: u64 = v96 >> 44 as u64;
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = v98.wrapping_mul(4294961144u32);
    let mut v100: u32 = v99.wrapping_add(v94);
    let mut v101: u64 = v100 as u64;
    let mut v102: u32 = v12.wrapping_mul(6419u32);
    let mut v103: u64 = v37.wrapping_add(v101);
    let mut v104: u64 = prefix_read_sized::<1>(ctx, v103);
    let mut v105: u32 = v102.wrapping_add(1967944974u32);
    let mut v106: u64 = v105 as u64;
    let mut v107: u64 = v106
        .wrapping_mul(125400505 as u64);
    let mut v108: u64 = v107 >> 40 as u64;
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = v109.wrapping_mul(4294958528u32);
    let mut v111: u32 = v110.wrapping_add(v105);
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = v58
        .wrapping_add(4074 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u64 = v114 & (255 as u64);
    let mut v116: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v116, v115);
    let mut v118: u64 = v47
        .wrapping_add(5007 as u64);
    let mut v119: u64 = prefix_read_sized::<1>(ctx, v118);
    let mut v120: u64 = v119 & (255 as u64);
    let mut v121: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v121, v120);
    let mut v123: u64 = v43
        .wrapping_add(3998 as u64);
    let mut v124: u64 = prefix_read_sized::<1>(ctx, v123);
    let mut v125: u64 = v124 & (255 as u64);
    let mut v126: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v126, v125);
    let mut v128: u64 = v51
        .wrapping_add(539 as u64);
    let mut v129: u64 = prefix_read_sized::<1>(ctx, v128);
    let mut v130: u64 = v129 & (255 as u64);
    let mut v131: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v131, v130);
    let mut v133: u64 = v30
        .wrapping_add(4180 as u64);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u64 = v134 & (255 as u64);
    let mut v136: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v136, v135);
    let mut v138: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v139: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v140: u64 = v112 << 2 as u64;
    let mut v141: u64 = v139.wrapping_add(v140);
    prefix_write_sized::<4>(ctx, v141, 1307565876 as u64);
    let mut v143: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v144: u64 = v143.wrapping_add(v140);
    let mut v145: u64 = prefix_read_sized::<1>(ctx, v144);
    let mut v146: u8 = v104 as u8;
    let mut v147: u8 = v146 & 1u8;
    let mut v148: u64 = v145 & (255 as u64);
    let mut v149: u64 = v104 & (255 as u64);
    let mut v150: u64 = v149 ^ (50 as u64);
    let mut v151: u64 = v49 & (255 as u64);
    let mut v152: u64 = v45 & (255 as u64);
    let mut v153: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v154: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v155: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v156: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v157: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v158: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v159: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v160: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v161: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v162: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v163: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v112;
    *v163 = v51;
    *v162 = v135;
    *v161 = v148;
    *v160 = v101;
    *v159 = v58;
    *v0 = v1;
    *v2 = v3;
    *v158 = v151;
    *v157 = v152;
    *v4 = v5;
    *v6 = v7;
    *v8 = v149;
    *v156 = v143;
    *v10 = v11;
    *v155 = v150;
    let mut v180: u8 = v147.wrapping_mul(68u8);
    let mut v181: u8 = v180 ^ 68u8;
    let mut v182: u64 = v181 as u64;
    *v154 = v182;
    *v153 = 2245 as u64;
    let mut v185: u8 = ((v147 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v186: u64 = (if v185 as i32 != 0 {
        3117792 as u64
    } else {
        3117767 as u64
    }) as u64;
    return v186;
}
pub(crate) unsafe fn temari_spc_key_setup_2f92c7(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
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
    return 3117795 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f92e0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3117795 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f92e3(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v6 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 62u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v0 << 2 as u64;
    let mut v38: u64 = v24.wrapping_add(v37);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v41.wrapping_add(v37);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v28 & (2 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v46;
    *v49 = v41;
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
        3117872 as u64
    } else {
        3117846 as u64
    }) as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9316(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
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
    return 3117875 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9330(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3117875 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9333(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v28 ^ 62u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v0 << 2 as u64;
    let mut v36: u64 = v6.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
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
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v60 = v55;
    *v1 = v2;
    *v3 = v56;
    *v5 = v39;
    *v59 = v42;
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
        3117952 as u64
    } else {
        3117929 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9369(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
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
    return 3117955 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9380(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3117955 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9383(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v28 ^ 62u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v0 << 2 as u64;
    let mut v36: u64 = v6.wrapping_add(v35);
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
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v60 = v55;
    *v1 = v2;
    *v3 = v56;
    *v5 = v39;
    *v59 = v42;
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
        3118032 as u64
    } else {
        3118009 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2f93b9(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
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
    return 3118035 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f93d0(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 10u8;
    let mut v6: u8 = ((v4 as i32
        == 10 as u64 as u8 as i32)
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
    return 3118035 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2f93d3(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v28 ^ 62u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v0 << 2 as u64;
    let mut v36: u64 = v6.wrapping_add(v35);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v26 & (4294967056 as u64);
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
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v60 = v55;
    *v1 = v2;
    *v3 = v56;
    *v5 = v39;
    *v59 = v42;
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
        3118112 as u64
    } else {
        3118089 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2f9409(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 56u8;
    let mut v39: u8 = ((v37 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v38 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v38;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v6
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v48;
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
    return 3118115 as u64;
}
