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
pub(crate) unsafe fn temari_spc_key_setup_2d12c0(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v26.wrapping_add(2355771349u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(2331071037u32);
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
    let mut v53: u8 = ((v52 == (2113332882 as u64))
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
        5 as u64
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
    let mut v70: u64 = v69.wrapping_add(v10);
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
pub(crate) unsafe fn temari_spc_key_setup_2d133b(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v3.wrapping_add(1 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v27
        .wrapping_add(347058638 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709546888 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v25
        .wrapping_add(1174580068 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v9
        .wrapping_add(18446744073709547192 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v15
        .wrapping_add(1301675599 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709547536 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709549920 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(213711085 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v47);
    let mut v49: u64 = v9
        .wrapping_add(18446744073709550872 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50
        .wrapping_add(524818154 as u64);
    let mut v52: u64 = v51 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v52);
    let mut v54: u64 = v23
        .wrapping_add(39608544 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709550304 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v9
        .wrapping_add(18446744073709550784 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(1941878009 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v9
        .wrapping_add(18446744073709549760 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(1720737190 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v66);
    let mut v68: u64 = v9
        .wrapping_add(18446744073709549728 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(1442364183 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v71);
    let mut v73: u64 = v9
        .wrapping_add(18446744073709550808 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74
        .wrapping_add(261289376 as u64);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v76);
    let mut v78: u64 = v17
        .wrapping_add(2135614879 as u64);
    let mut v79: u64 = v78 & (4294967295 as u64);
    let mut v80: u64 = v9
        .wrapping_add(18446744073709547568 as u64);
    prefix_write_sized::<8>(ctx, v80, v79);
    let mut v82: u64 = v9
        .wrapping_add(18446744073709550752 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(271465224 as u64);
    let mut v85: u64 = v84 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v82, v85);
    let mut v87: u64 = v9
        .wrapping_add(18446744073709549696 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v88
        .wrapping_add(1846686411 as u64);
    let mut v90: u64 = v89 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v87, v90);
    let mut v92: u64 = v9
        .wrapping_add(18446744073709550360 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v93
        .wrapping_add(992264595 as u64);
    let mut v95: u64 = v94 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v92, v95);
    let mut v97: u64 = v9
        .wrapping_add(18446744073709550272 as u64);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v97);
    let mut v99: u64 = v98
        .wrapping_add(1159862108 as u64);
    let mut v100: u64 = v99 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v97, v100);
    let mut v102: u64 = v9
        .wrapping_add(18446744073709550712 as u64);
    let mut v103: u64 = prefix_read_sized::<8>(ctx, v102);
    let mut v104: u64 = v103
        .wrapping_add(1107122843 as u64);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v102, v105);
    let mut v107: u64 = v9
        .wrapping_add(18446744073709549816 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v108
        .wrapping_add(1925972011 as u64);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v107, v110);
    let mut v112: u64 = v9
        .wrapping_add(18446744073709549856 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113
        .wrapping_add(1356369336 as u64);
    let mut v115: u64 = v114 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v112, v115);
    let mut v117: u64 = v9
        .wrapping_add(18446744073709546968 as u64);
    let mut v118: u64 = prefix_read_sized::<8>(ctx, v117);
    let mut v119: u64 = v118
        .wrapping_add(1565388874 as u64);
    let mut v120: u64 = v119 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v117, v120);
    let mut v122: u64 = v9
        .wrapping_add(18446744073709546944 as u64);
    let mut v123: u64 = prefix_read_sized::<8>(ctx, v122);
    let mut v124: u64 = v123
        .wrapping_add(619397818 as u64);
    let mut v125: u64 = v124 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v122, v125);
    let mut v127: u64 = v19
        .wrapping_add(529781089 as u64);
    let mut v128: u64 = v127 & (4294967295 as u64);
    let mut v129: u64 = v9
        .wrapping_add(18446744073709540736 as u64);
    prefix_write_sized::<8>(ctx, v129, v128);
    let mut v131: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v132: u64 = prefix_read_sized::<4>(ctx, v131);
    let mut v133: u64 = v132 & (694117276 as u64);
    prefix_write_sized::<4>(ctx, v131, v133);
    let mut v135: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v136: u64 = prefix_read_sized::<4>(ctx, v135);
    let mut v137: u64 = v136 & (2349160136 as u64);
    prefix_write_sized::<4>(ctx, v135, v137);
    let mut v139: u64 = v9
        .wrapping_add(18446744073709551032 as u64);
    let mut v140: u64 = prefix_read_sized::<4>(ctx, v139);
    let mut v141: u64 = v140 & (2603351198 as u64);
    prefix_write_sized::<4>(ctx, v139, v141);
    let mut v143: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v144: u64 = prefix_read_sized::<4>(ctx, v143);
    let mut v145: u64 = v144 & (427422170 as u64);
    prefix_write_sized::<4>(ctx, v143, v145);
    let mut v147: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v148: u64 = prefix_read_sized::<4>(ctx, v147);
    let mut v149: u64 = v148 & (1049636308 as u64);
    prefix_write_sized::<4>(ctx, v147, v149);
    let mut v151: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v152: u64 = prefix_read_sized::<4>(ctx, v151);
    let mut v153: u64 = v152 & (79217088 as u64);
    prefix_write_sized::<4>(ctx, v151, v153);
    let mut v155: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v156: u64 = prefix_read_sized::<4>(ctx, v155);
    let mut v157: u64 = v156 & (3883756018 as u64);
    prefix_write_sized::<4>(ctx, v155, v157);
    let mut v159: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v160: u64 = prefix_read_sized::<4>(ctx, v159);
    let mut v161: u64 = v160 & (3441474380 as u64);
    prefix_write_sized::<4>(ctx, v159, v161);
    let mut v163: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v164: u64 = prefix_read_sized::<4>(ctx, v163);
    let mut v165: u64 = v164 & (2884728366 as u64);
    prefix_write_sized::<4>(ctx, v163, v165);
    let mut v167: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u64 = v168 & (522578752 as u64);
    prefix_write_sized::<4>(ctx, v167, v169);
    let mut v171: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v172: u64 = prefix_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v172 & (4271229758 as u64);
    prefix_write_sized::<4>(ctx, v171, v173);
    let mut v175: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v176: u64 = prefix_read_sized::<4>(ctx, v175);
    let mut v177: u64 = v176 & (542930448 as u64);
    prefix_write_sized::<4>(ctx, v175, v177);
    let mut v179: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v180: u64 = prefix_read_sized::<4>(ctx, v179);
    let mut v181: u64 = v180 & (3693372822 as u64);
    prefix_write_sized::<4>(ctx, v179, v181);
    let mut v183: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v184: u64 = prefix_read_sized::<4>(ctx, v183);
    let mut v185: u64 = v184 & (1984529190 as u64);
    prefix_write_sized::<4>(ctx, v183, v185);
    let mut v187: u64 = v9
        .wrapping_add(18446744073709551216 as u64);
    let mut v188: u64 = prefix_read_sized::<4>(ctx, v187);
    let mut v189: u64 = v188 & (2319724216 as u64);
    prefix_write_sized::<4>(ctx, v187, v189);
    let mut v191: u64 = v9
        .wrapping_add(18446744073709551240 as u64);
    let mut v192: u64 = prefix_read_sized::<4>(ctx, v191);
    let mut v193: u64 = v192 & (2214245686 as u64);
    prefix_write_sized::<4>(ctx, v191, v193);
    let mut v195: u64 = v9
        .wrapping_add(18446744073709551336 as u64);
    let mut v196: u64 = prefix_read_sized::<4>(ctx, v195);
    let mut v197: u64 = v196 & (3851944022 as u64);
    prefix_write_sized::<4>(ctx, v195, v197);
    let mut v199: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v200: u64 = prefix_read_sized::<4>(ctx, v199);
    let mut v201: u64 = v200 & (2712738672 as u64);
    prefix_write_sized::<4>(ctx, v199, v201);
    let mut v203: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    let mut v204: u64 = prefix_read_sized::<4>(ctx, v203);
    let mut v205: u64 = v204 & (3130777748 as u64);
    prefix_write_sized::<4>(ctx, v203, v205);
    let mut v207: u64 = v9
        .wrapping_add(18446744073709551360 as u64);
    let mut v208: u64 = prefix_read_sized::<4>(ctx, v207);
    let mut v209: u64 = v208 & (1238795636 as u64);
    prefix_write_sized::<4>(ctx, v207, v209);
    let mut v211: u64 = v21 & (1059562178 as u64);
    let mut v212: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<4>(ctx, v212, v211);
    let mut v214: u64 = v3 << 32 as u64;
    let mut v215: u64 = (v214 as i64 >> 30 as u64)
        as u64;
    let mut v216: u64 = v13.wrapping_add(v215);
    let mut v217: u64 = prefix_read_sized::<4>(ctx, v216);
    let mut v218: u64 = v217 << 32 as u64;
    let mut v219: u64 = (v218 as i64 >> 32 as u64)
        as u64;
    let mut v220: u64 = p1
        .wrapping_add(2954043 as u64);
    let mut v221: u64 = v219.wrapping_add(v220);
    let mut v222: u8 = ((v221 < v220) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v223: u64 = (18446744073706597572 as u64)
        .wrapping_sub(p1);
    let mut v224: u64 = v223 ^ v219;
    let mut v225: u64 = v221 ^ v220;
    let mut v226: u64 = v225 & v224;
    let mut v227: u8 = ((v221 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v228: u8 = v221 as u8;
    let mut v229: u8 = (v228 as u64 >> 4 as u64)
        as u8;
    let mut v230: u8 = v229 ^ v228;
    let mut v231: u8 = (v230 as u64 >> 2 as u64)
        as u8;
    let mut v232: u8 = v231 ^ v230;
    let mut v233: u8 = (v232 as u64 >> 1 as u64)
        as u8;
    let mut v234: u8 = v233 ^ v232;
    let mut v235: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v236: u64 = prefix_read_sized::<8>(ctx, v235);
    let mut v237: u64 = v221.wrapping_sub(p1);
    *p0 = v219;
    *v0 = v1;
    *v2 = v3;
    *v4 = v221;
    *v5 = v6;
    *v7 = v31;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = 1495117189 as u64;
    *v16 = v236;
    *v18 = v128;
    *v20 = v211;
    *v22 = v55;
    *v24 = v37;
    *v26 = v33;
    let mut v254: u8 = v234 << 2 as u64;
    let mut v255: u8 = v254 & 4u8;
    let mut v256: u8 = v222;
    let mut v257: u8 = v255 | v256;
    let mut v258: u8 = v257 ^ 4u8;
    let mut v259: u64 = v258 as u64;
    let mut v260: u64 = (if v227 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v261: u64 = v221 >> 56 as u64;
    let mut v262: u64 = v261 & (128 as u64);
    let mut v263: u64 = v226 >> 52 as u64;
    let mut v264: u64 = v263 & (2048 as u64);
    let mut v265: u64 = v262 | v260;
    let mut v266: u64 = v265 | v264;
    let mut v267: u64 = v266 | v259;
    *v28 = v267;
    *v29 = 2245 as u64;
    return v237;
}
pub(crate) unsafe fn temari_spc_key_setup_2d15b0(ctx: *mut super::prefix_context, 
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u32 = v7 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(1223472763u32);
    let mut v13: u64 = v12 as u64;
    let mut v14: u64 = v13
        .wrapping_mul(2859588109 as u64);
    let mut v15: u64 = v14 >> 44 as u64;
    let mut v16: u32 = v15 as u32;
    let mut v17: u32 = v16.wrapping_mul(4294961144u32);
    let mut v18: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v19: u64 = prefix_read_sized::<8>(ctx, v18);
    let mut v20: u32 = v17.wrapping_add(v12);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v19.wrapping_add(v21);
    let mut v23: u64 = prefix_read_sized::<1>(ctx, v22);
    let mut v24: u64 = v23 & (255 as u64);
    let mut v25: u64 = v24 ^ (796304141 as u64);
    let mut v26: u64 = v23 << 1 as u64;
    let mut v27: u64 = v26 & (126 as u64);
    let mut v28: u64 = v27 ^ (100 as u64);
    let mut v29: u64 = v28.wrapping_add(v25);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(6419u32);
    let mut v32: u32 = v31.wrapping_add(3855765407u32);
    let mut v33: u64 = v3
        .wrapping_add(18446744073709551440 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34
        .wrapping_add(3581 as u64);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u64 = v36 & (255 as u64);
    let mut v38: u64 = v3
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v32 as u64;
    let mut v41: u64 = v40
        .wrapping_mul(125400505 as u64);
    let mut v42: u64 = v41 >> 40 as u64;
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v43.wrapping_mul(4294958528u32);
    let mut v45: u32 = v44.wrapping_add(v32);
    let mut v46: u64 = v45 as u64;
    let mut v47: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v46 << 2 as u64;
    let mut v50: u64 = v49.wrapping_add(v48);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u32 = v51 as u32;
    let mut v53: u32 = (v52 as u64 >> 8 as u64)
        as u32;
    let mut v54: u32 = v53 & 255u32;
    let mut v55: u32 = v52 & 255u32;
    let mut v56: u32 = v54 ^ 111u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 186u32;
    let mut v59: u32 = v56.wrapping_add(1974362717u32);
    let mut v60: u32 = v59.wrapping_sub(v58);
    let mut v61: u32 = v60 ^ 2637100893u32;
    let mut v62: u64 = v34
        .wrapping_add(1343 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v3
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u64 = v9
        .wrapping_add(4385 as u64);
    let mut v68: u64 = prefix_read_sized::<1>(ctx, v67);
    let mut v69: u64 = v3
        .wrapping_add(18446744073709551400 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(2390 as u64);
    let mut v72: u64 = prefix_read_sized::<1>(ctx, v71);
    let mut v73: u64 = v72 & (255 as u64);
    let mut v74: u64 = v3
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v74, v73);
    let mut v76: u32 = v61 << 1 as u64;
    let mut v77: u32 = v55 ^ 29u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 288u32;
    let mut v80: u32 = v76 & 1073750292u32;
    let mut v81: u32 = v77.wrapping_add(1126413712u32);
    let mut v82: u32 = v81.wrapping_sub(v79);
    let mut v83: u32 = v82 ^ 61187472u32;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v84 & 2148278798u32;
    let mut v86: u32 = v61.wrapping_add(2707363978u32);
    let mut v87: u32 = v86.wrapping_sub(v80);
    let mut v88: u32 = v83.wrapping_add(1196882183u32);
    let mut v89: u32 = v88.wrapping_sub(v85);
    let mut v90: u32 = v89 ^ 131131694u32;
    let mut v91: u32 = v90.wrapping_mul(5621u32);
    let mut v92: u32 = v91 ^ 1038873967u32;
    let mut v93: u32 = v90.wrapping_mul(11242u32);
    let mut v94: u32 = v87 ^ 1239387450u32;
    let mut v95: u32 = v94.wrapping_mul(5621u32);
    let mut v96: u32 = v93 & 2077747934u32;
    let mut v97: u32 = v95 ^ 4024302483u32;
    let mut v98: u32 = v94.wrapping_mul(11242u32);
    let mut v99: u32 = v92.wrapping_add(3288121787u32);
    let mut v100: u32 = v99.wrapping_add(v96);
    let mut v101: u32 = (v52 as u64 >> 24 as u64)
        as u32;
    let mut v102: u32 = v101 ^ 77u32;
    let mut v103: u32 = v102.wrapping_mul(5621u32);
    let mut v104: u32 = v103 ^ 4025347056u32;
    let mut v105: u32 = v102.wrapping_mul(11242u32);
    let mut v106: u32 = v98 & 1606154022u32;
    let mut v107: u32 = v105 & 1824736u32;
    let mut v108: u32 = v104.wrapping_add(301648698u32);
    let mut v109: u32 = v108.wrapping_add(v107);
    let mut v110: u64 = v109 as u64;
    let mut v111: u64 = v110
        .wrapping_mul(2859588109 as u64);
    let mut v112: u32 = v106.wrapping_add(302693271u32);
    let mut v113: u32 = v112.wrapping_add(v97);
    let mut v114: u64 = v111 >> 44 as u64;
    let mut v115: u32 = v114 as u32;
    let mut v116: u32 = v115.wrapping_mul(4294961144u32);
    let mut v117: u32 = v116.wrapping_add(v109);
    let mut v118: u64 = v117 as u64;
    let mut v119: u64 = v100 as u64;
    let mut v120: u64 = v119
        .wrapping_mul(2859588109 as u64);
    let mut v121: u64 = v19.wrapping_add(v118);
    let mut v122: u64 = prefix_read_sized::<1>(ctx, v121);
    let mut v123: u32 = v122 as u32;
    let mut v124: u32 = v123 & 255u32;
    let mut v125: u32 = (v52 as u64 >> 16 as u64)
        as u32;
    let mut v126: u32 = v125 & 255u32;
    let mut v127: u32 = v126 ^ 135u32;
    let mut v128: u64 = v120 >> 44 as u64;
    let mut v129: u32 = v127 << 1 as u64;
    let mut v130: u32 = v129 & 188u32;
    let mut v131: u32 = v128 as u32;
    let mut v132: u32 = v131.wrapping_mul(4294961144u32);
    let mut v133: u32 = v127.wrapping_add(363158110u32);
    let mut v134: u32 = v133.wrapping_sub(v130);
    let mut v135: u64 = v113 as u64;
    let mut v136: u64 = v135
        .wrapping_mul(2859588109 as u64);
    let mut v137: u32 = v134 ^ 2694945662u32;
    let mut v138: u32 = v132.wrapping_add(v100);
    let mut v139: u64 = v138 as u64;
    let mut v140: u32 = v137 << 1 as u64;
    let mut v141: u32 = v140 & 1107363620u32;
    let mut v142: u64 = v136 >> 44 as u64;
    let mut v143: u32 = v137.wrapping_add(3779308434u32);
    let mut v144: u32 = v143.wrapping_sub(v141);
    let mut v145: u32 = v124 ^ 50u32;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 88u32;
    let mut v148: u32 = v145.wrapping_sub(v147);
    let mut v149: u32 = v144 ^ 1413966554u32;
    let mut v150: u32 = v149.wrapping_mul(5621u32);
    let mut v151: u32 = v142 as u32;
    let mut v152: u32 = v151.wrapping_mul(4294961144u32);
    let mut v153: u32 = v150 ^ 3051814889u32;
    let mut v154: u32 = v149.wrapping_mul(11242u32);
    let mut v155: u32 = v154 & 1808662482u32;
    let mut v156: u32 = v152.wrapping_add(v113);
    let mut v157: u64 = v156 as u64;
    let mut v158: u32 = v153.wrapping_add(1275180865u32);
    let mut v159: u32 = v158.wrapping_add(v155);
    let mut v160: u64 = v159 as u64;
    let mut v161: u64 = v160
        .wrapping_mul(2859588109 as u64);
    let mut v162: u64 = v161 >> 44 as u64;
    let mut v163: u64 = v3
        .wrapping_add(18446744073709551424 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u64 = v164
        .wrapping_add(2079 as u64);
    let mut v166: u64 = prefix_read_sized::<1>(ctx, v165);
    let mut v167: u32 = v162 as u32;
    let mut v168: u32 = v167.wrapping_mul(4294961144u32);
    let mut v169: u32 = v168.wrapping_add(v159);
    let mut v170: u64 = v169 as u64;
    let mut v171: u64 = v19.wrapping_add(v170);
    let mut v172: u64 = prefix_read_sized::<1>(ctx, v171);
    let mut v173: u32 = v172 as u32;
    let mut v174: u32 = v173 & 255u32;
    let mut v175: u32 = v148 << 16 as u64;
    let mut v176: u32 = v174 ^ 50u32;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 192u32;
    let mut v179: u64 = v19.wrapping_add(v157);
    let mut v180: u64 = prefix_read_sized::<1>(ctx, v179);
    let mut v181: u64 = v180 & (255 as u64);
    let mut v182: u32 = v176.wrapping_sub(v178);
    let mut v183: u32 = v182 << 8 as u64;
    let mut v184: u32 = v175.wrapping_add(3677093888u32);
    let mut v185: u32 = v184 ^ 3677093888u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 152829952u32;
    let mut v188: u32 = v185.wrapping_add(76414980u32);
    let mut v189: u32 = v188.wrapping_sub(v187);
    let mut v190: u32 = v183.wrapping_add(1719230464u32);
    let mut v191: u32 = v190 ^ 1719230464u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u64 = v19.wrapping_add(v139);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 & 255u32;
    let mut v197: u32 = v192 & 2025456640u32;
    let mut v198: u32 = v191.wrapping_add(2086470185u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v189 ^ 76414980u32;
    let mut v201: u32 = v199 ^ 2086470185u32;
    let mut v202: u32 = v201 | v200;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 1367409538u32;
    let mut v205: u64 = v181 ^ (50 as u64);
    let mut v206: u64 = v205 << 1 as u64;
    let mut v207: u32 = v202.wrapping_add(683704769u32);
    let mut v208: u32 = v207.wrapping_sub(v204);
    let mut v209: u64 = v206 & (116 as u64);
    let mut v210: u64 = v205.wrapping_sub(v209);
    let mut v211: u32 = v210 as u32;
    let mut v212: u32 = v211.wrapping_add(451298618u32);
    let mut v213: u32 = v208 ^ 683704769u32;
    let mut v214: u32 = v212 ^ 451298618u32;
    let mut v215: u32 = v213 | v214;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v10.wrapping_mul(6419u32);
    let mut v218: u32 = v216 & 4106690u32;
    let mut v219: u32 = v215.wrapping_sub(v218);
    let mut v220: u32 = v219 << 8 as u64;
    let mut v221: u64 = v9
        .wrapping_add(1988 as u64);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v221);
    let mut v223: u32 = v220.wrapping_add(525656320u32);
    let mut v224: u32 = v223 ^ 525656320u32;
    let mut v225: u32 = v224 << 1 as u64;
    let mut v226: u32 = v225 & 1910302208u32;
    let mut v227: u32 = v224.wrapping_add(955151336u32);
    let mut v228: u32 = v227.wrapping_sub(v226);
    let mut v229: u32 = v196 ^ 50u32;
    let mut v230: u32 = v196 << 1 as u64;
    let mut v231: u32 = v230 & 392u32;
    let mut v232: u32 = v229.wrapping_add(1062423748u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u64 = v19
        .wrapping_add(5940 as u64);
    let mut v235: u64 = prefix_read_sized::<1>(ctx, v234);
    let mut v236: u32 = v217.wrapping_add(2130886367u32);
    let mut v237: u32 = v228 ^ 955151336u32;
    let mut v238: u32 = v233 ^ 1062423748u32;
    let mut v239: u32 = v237 | v238;
    let mut v240: u64 = v236 as u64;
    let mut v241: u64 = v240
        .wrapping_mul(125400505 as u64);
    let mut v242: u64 = v241 >> 40 as u64;
    let mut v243: u32 = v242 as u32;
    let mut v244: u32 = v243.wrapping_mul(4294958528u32);
    let mut v245: u32 = v244.wrapping_add(v236);
    let mut v246: u64 = v245 as u64;
    let mut v247: u32 = v239 << 1 as u64;
    let mut v248: u32 = v247 & 2615131752u32;
    let mut v249: u32 = v239.wrapping_add(1307565876u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u64 = v250 as u64;
    let mut v252: u64 = v3
        .wrapping_add(18446744073709551528 as u64);
    let mut v253: u64 = prefix_read_sized::<8>(ctx, v252);
    let mut v254: u64 = v253
        .wrapping_add(592 as u64);
    let mut v255: u64 = prefix_read_sized::<1>(ctx, v254);
    let mut v256: u64 = v246 << 2 as u64;
    let mut v257: u64 = v256.wrapping_add(v48);
    prefix_write_sized::<4>(ctx, v257, v251);
    let mut v259: u64 = v7 & (4294967295 as u64);
    let mut v260: u8 = ((v259 == (1495117444 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v261: u64 = v7.wrapping_add(1 as u64);
    let mut v262: u64 = v261 & (4294967295 as u64);
    let mut v263: u64 = v255 & (255 as u64);
    let mut v264: u64 = v235 & (255 as u64);
    let mut v265: u64 = v222 & (255 as u64);
    let mut v266: u64 = v191 as u64;
    let mut v267: u64 = v166 & (255 as u64);
    let mut v268: u64 = v68 & (255 as u64);
    let mut v269: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v270: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v271: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v272: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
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
    let mut v281: u64 = (if v260 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v282: u64 = v260 as u64;
    let mut v283: u64 = v1.wrapping_add(v282);
    let mut v284: u64 = v281.wrapping_add(v1);
    let mut v285: u64 = v284 & (4294967295 as u64);
    let mut v286: u64 = v283 << 32 as u64;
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
        .wrapping_add(2954672 as u64);
    let mut v294: u64 = v292.wrapping_add(v293);
    let mut v295: u8 = ((v294 < v292) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v296: u64 = (18446744073706596943 as u64)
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
    *v280 = v266;
    *v279 = v293;
    *v278 = v246;
    *v277 = v19;
    *v0 = v285;
    *v2 = v3;
    *v4 = v5;
    *v276 = v268;
    *v6 = v262;
    *v8 = v9;
    *v275 = v267;
    *v274 = v263;
    *v273 = v264;
    *v272 = v48;
    *v271 = v265;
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
    *v270 = v337;
    *v269 = 2245 as u64;
    let mut v340: u64 = v294.wrapping_sub(p1);
    return v340;
}
pub(crate) unsafe fn temari_spc_key_setup_2d1975(ctx: *mut super::prefix_context, 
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<8>(ctx, v26, v4);
    let mut v28: u64 = v8
        .wrapping_add(18446744073709546888 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v8
        .wrapping_add(18446744073709551176 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v29.wrapping_sub(v31);
    let mut v33: u64 = v32 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v28, v33);
    let mut v35: u64 = v8
        .wrapping_add(18446744073709547192 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v36.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v35, v40);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709547536 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709551032 as u64);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v43.wrapping_sub(v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v42, v47);
    let mut v49: u64 = v8
        .wrapping_add(18446744073709549920 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v8
        .wrapping_add(18446744073709550528 as u64);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v50.wrapping_sub(v52);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v49, v54);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709550872 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v57.wrapping_sub(v59);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709550304 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v64.wrapping_sub(v66);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v68);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709550784 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v71.wrapping_sub(v73);
    let mut v75: u64 = v74 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v70, v75);
    let mut v77: u64 = v8
        .wrapping_add(18446744073709549760 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v78.wrapping_sub(v80);
    let mut v82: u64 = v81 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v77, v82);
    let mut v84: u64 = v8
        .wrapping_add(18446744073709549728 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v85.wrapping_sub(v87);
    let mut v89: u64 = v88 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v84, v89);
    let mut v91: u64 = v8
        .wrapping_add(18446744073709550808 as u64);
    let mut v92: u64 = prefix_read_sized::<8>(ctx, v91);
    let mut v93: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u64 = v92.wrapping_sub(v94);
    let mut v96: u64 = v95 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v91, v96);
    let mut v98: u64 = v8
        .wrapping_add(18446744073709547568 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v99.wrapping_sub(v101);
    let mut v103: u64 = v102 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v103);
    let mut v105: u64 = v8
        .wrapping_add(18446744073709550752 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v106.wrapping_sub(v108);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v105, v110);
    let mut v112: u64 = v8
        .wrapping_add(18446744073709549696 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v113.wrapping_sub(v115);
    let mut v117: u64 = v116 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v112, v117);
    let mut v119: u64 = v8
        .wrapping_add(18446744073709550360 as u64);
    let mut v120: u64 = prefix_read_sized::<8>(ctx, v119);
    let mut v121: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v122: u64 = prefix_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v120.wrapping_sub(v122);
    let mut v124: u64 = v123 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v119, v124);
    let mut v126: u64 = v8
        .wrapping_add(18446744073709550272 as u64);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v126);
    let mut v128: u64 = v8
        .wrapping_add(18446744073709551216 as u64);
    let mut v129: u64 = prefix_read_sized::<4>(ctx, v128);
    let mut v130: u64 = v127.wrapping_sub(v129);
    let mut v131: u64 = v130 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v126, v131);
    let mut v133: u64 = v8
        .wrapping_add(18446744073709550712 as u64);
    let mut v134: u64 = prefix_read_sized::<8>(ctx, v133);
    let mut v135: u64 = v8
        .wrapping_add(18446744073709551240 as u64);
    let mut v136: u64 = prefix_read_sized::<4>(ctx, v135);
    let mut v137: u64 = v134.wrapping_sub(v136);
    let mut v138: u64 = v137 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v133, v138);
    let mut v140: u64 = v8
        .wrapping_add(18446744073709549816 as u64);
    let mut v141: u64 = prefix_read_sized::<8>(ctx, v140);
    let mut v142: u64 = v8
        .wrapping_add(18446744073709551336 as u64);
    let mut v143: u64 = prefix_read_sized::<4>(ctx, v142);
    let mut v144: u64 = v141.wrapping_sub(v143);
    let mut v145: u64 = v144 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v140, v145);
    let mut v147: u64 = v8
        .wrapping_add(18446744073709549856 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v8
        .wrapping_add(18446744073709551264 as u64);
    let mut v150: u64 = prefix_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v148.wrapping_sub(v150);
    let mut v152: u64 = v151 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v147, v152);
    let mut v154: u64 = v6.wrapping_add(1 as u64);
    let mut v155: u64 = v154 & (4294967295 as u64);
    let mut v156: u64 = v8
        .wrapping_add(18446744073709546968 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v8
        .wrapping_add(18446744073709551392 as u64);
    let mut v159: u64 = prefix_read_sized::<4>(ctx, v158);
    let mut v160: u64 = v157.wrapping_sub(v159);
    let mut v161: u64 = v160 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v156, v161);
    let mut v163: u64 = v8
        .wrapping_add(18446744073709546944 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u64 = v8
        .wrapping_add(18446744073709551360 as u64);
    let mut v166: u64 = prefix_read_sized::<4>(ctx, v165);
    let mut v167: u64 = v164.wrapping_sub(v166);
    let mut v168: u64 = v167 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v163, v168);
    let mut v170: u64 = v8
        .wrapping_add(18446744073709540736 as u64);
    let mut v171: u64 = prefix_read_sized::<8>(ctx, v170);
    let mut v172: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    let mut v173: u64 = prefix_read_sized::<4>(ctx, v172);
    let mut v174: u64 = v171.wrapping_sub(v173);
    let mut v175: u64 = v174 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v170, v175);
    let mut v177: u64 = v8
        .wrapping_add(18446744073709551368 as u64);
    let mut v178: u64 = prefix_read_sized::<8>(ctx, v177);
    let mut v179: u32 = v178 as u32;
    let mut v180: u32 = v179 ^ 50u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 4294967210u32;
    let mut v183: u32 = v180.wrapping_add(1980276693u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u32 = v12 as u32;
    let mut v186: u32 = v185 ^ 50u32;
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187 & 298u32;
    let mut v189: u32 = v186.wrapping_sub(v188);
    let mut v190: u32 = v189 << 16 as u64;
    let mut v191: u64 = v8
        .wrapping_add(18446744073709551408 as u64);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193 ^ 50u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 76u32;
    let mut v197: u32 = v194.wrapping_sub(v196);
    let mut v198: u32 = v197 << 8 as u64;
    let mut v199: u32 = v190.wrapping_add(1184169984u32);
    let mut v200: u32 = v199 ^ 1184169984u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 957743104u32;
    let mut v203: u32 = v200.wrapping_add(478899650u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u32 = v198.wrapping_add(3364169216u32);
    let mut v206: u32 = v205 ^ 3364169216u32;
    let mut v207: u32 = v205 & 54001664u32;
    let mut v208: u32 = v206 & 1610589952u32;
    let mut v209: u32 = v208 ^ v207;
    let mut v210: u32 = v206.wrapping_add(1288152871u32);
    let mut v211: u32 = v209 << 1 as u64;
    let mut v212: u32 = v210.wrapping_sub(v211);
    let mut v213: u32 = v204 ^ 478899650u32;
    let mut v214: u32 = v212 ^ 1288152871u32;
    let mut v215: u32 = v214 | v213;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 3986062420u32;
    let mut v218: u32 = v215.wrapping_add(1993031210u32);
    let mut v219: u32 = v218.wrapping_sub(v217);
    let mut v220: u32 = v219 ^ 1993031210u32;
    let mut v221: u32 = v184 ^ 1980276693u32;
    let mut v222: u32 = v220 | v221;
    let mut v223: u32 = v222 << 1 as u64;
    let mut v224: u32 = v223 & 6955116u32;
    let mut v225: u32 = v222.wrapping_sub(v224);
    let mut v226: u32 = v225 << 8 as u64;
    let mut v227: u32 = v226.wrapping_add(890254848u32);
    let mut v228: u32 = v227 ^ 890254848u32;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 3760603648u32;
    let mut v231: u32 = v228.wrapping_add(1880301840u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u64 = v23 ^ (50 as u64);
    let mut v234: u64 = v23 << 1 as u64;
    let mut v235: u64 = v234 & (146 as u64);
    let mut v236: u64 = v233.wrapping_sub(v235);
    let mut v237: u32 = v236 as u32;
    let mut v238: u32 = v237 << 16 as u64;
    let mut v239: u32 = v20 as u32;
    let mut v240: u32 = v239 ^ 50u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 148u32;
    let mut v243: u32 = v240.wrapping_add(904574794u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u32 = v16 as u32;
    let mut v246: u32 = v245 ^ 50u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 16777148u32;
    let mut v249: u32 = v246.wrapping_sub(v248);
    let mut v250: u32 = v249 << 8 as u64;
    let mut v251: u32 = v238.wrapping_add(2890465280u32);
    let mut v252: u32 = v251 ^ 2890465280u32;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 3711434752u32;
    let mut v255: u32 = v252.wrapping_add(1855737429u32);
    let mut v256: u32 = v255.wrapping_sub(v254);
    let mut v257: u32 = v250.wrapping_add(4034780672u32);
    let mut v258: u32 = v257 ^ 4034780672u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 1367696384u32;
    let mut v261: u32 = v258.wrapping_add(683848345u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u32 = v256 ^ 1855737429u32;
    let mut v264: u32 = v262 ^ 683848345u32;
    let mut v265: u32 = v263 | v264;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 3470897220u32;
    let mut v268: u32 = v265.wrapping_add(1735448610u32);
    let mut v269: u32 = v268.wrapping_sub(v267);
    let mut v270: u32 = v18 as u32;
    let mut v271: u32 = v270 ^ 50u32;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 378u32;
    let mut v274: u32 = v271.wrapping_add(413350845u32);
    let mut v275: u32 = v274.wrapping_sub(v273);
    let mut v276: u32 = v269 ^ 1735448610u32;
    let mut v277: u32 = v275 ^ 413350845u32;
    let mut v278: u32 = v276 | v277;
    let mut v279: u32 = v278 << 1 as u64;
    let mut v280: u32 = v279 & 10885870u32;
    let mut v281: u32 = v278.wrapping_sub(v280);
    let mut v282: u32 = v281 << 8 as u64;
    let mut v283: u32 = v282.wrapping_add(1393391360u32);
    let mut v284: u32 = v283 ^ 1393391360u32;
    let mut v285: u32 = v284 << 1 as u64;
    let mut v286: u32 = v285 & 2879899136u32;
    let mut v287: u32 = v284.wrapping_add(1439949788u32);
    let mut v288: u32 = v287.wrapping_sub(v286);
    let mut v289: u64 = v8
        .wrapping_add(18446744073709551504 as u64);
    let mut v290: u64 = prefix_read_sized::<8>(ctx, v289);
    let mut v291: u32 = v290 as u32;
    let mut v292: u32 = v291 ^ 50u32;
    let mut v293: u32 = v292 << 1 as u64;
    let mut v294: u32 = v293 & 82u32;
    let mut v295: u32 = v292.wrapping_add(804399913u32);
    let mut v296: u32 = v295.wrapping_sub(v294);
    let mut v297: u32 = v232 ^ 1880301840u32;
    let mut v298: u32 = v296 ^ 804399913u32;
    let mut v299: u32 = v297 | v298;
    let mut v300: u64 = v299 as u64;
    let mut v301: u64 = v8
        .wrapping_add(18446744073709550256 as u64);
    prefix_write_sized::<8>(ctx, v301, v300);
    let mut v303: u32 = v299 << 1 as u64;
    let mut v304: u64 = v303 as u64;
    prefix_write_sized::<4>(ctx, v289, v304);
    let mut v306: u32 = v288 ^ 1439949788u32;
    let mut v307: u32 = v244 ^ 904574794u32;
    let mut v308: u32 = v306 | v307;
    let mut v309: u64 = v308 as u64;
    let mut v310: u64 = v8
        .wrapping_add(18446744073709550280 as u64);
    prefix_write_sized::<8>(ctx, v310, v309);
    let mut v312: u32 = v308 << 1 as u64;
    let mut v313: u64 = v312 as u64;
    prefix_write_sized::<4>(ctx, v191, v313);
    let mut v315: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    let mut v316: u64 = prefix_read_sized::<8>(ctx, v315);
    let mut v317: u64 = v316
        .wrapping_add(3323 as u64);
    let mut v318: u64 = prefix_read_sized::<1>(ctx, v317);
    let mut v319: u32 = v318 as u32;
    let mut v320: u32 = v319 & 255u32;
    let mut v321: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    let mut v322: u64 = prefix_read_sized::<8>(ctx, v321);
    let mut v323: u64 = v322
        .wrapping_add(5500 as u64);
    let mut v324: u64 = prefix_read_sized::<1>(ctx, v323);
    let mut v325: u64 = v324 & (255 as u64);
    let mut v326: u64 = v8
        .wrapping_add(18446744073709551464 as u64);
    let mut v327: u64 = prefix_read_sized::<8>(ctx, v326);
    let mut v328: u64 = v327
        .wrapping_add(926 as u64);
    let mut v329: u64 = prefix_read_sized::<1>(ctx, v328);
    let mut v330: u32 = v329 as u32;
    let mut v331: u32 = v330 & 255u32;
    let mut v332: u32 = v331 ^ 50u32;
    let mut v333: u32 = v331 << 1 as u64;
    let mut v334: u32 = v333 & 2u32;
    let mut v335: u32 = v332.wrapping_sub(v334);
    let mut v336: u32 = v335 << 16 as u64;
    let mut v337: u64 = v8
        .wrapping_add(18446744073709551304 as u64);
    let mut v338: u64 = prefix_read_sized::<8>(ctx, v337);
    let mut v339: u64 = v338
        .wrapping_add(3429 as u64);
    let mut v340: u64 = prefix_read_sized::<1>(ctx, v339);
    let mut v341: u32 = v340 as u32;
    let mut v342: u32 = v341 & 255u32;
    let mut v343: u32 = v342 ^ 50u32;
    let mut v344: u32 = v343 << 1 as u64;
    let mut v345: u32 = v344 & 86u32;
    let mut v346: u32 = v343.wrapping_sub(v345);
    let mut v347: u32 = v346 << 8 as u64;
    let mut v348: u32 = v336.wrapping_add(587268096u32);
    let mut v349: u32 = v348 ^ 587268096u32;
    let mut v350: u32 = v348 & 271187968u32;
    let mut v351: u32 = v349 & 1962868736u32;
    let mut v352: u32 = v351 ^ v350;
    let mut v353: u32 = v349.wrapping_add(1691701545u32);
    let mut v354: u32 = v352 << 1 as u64;
    let mut v355: u32 = v353.wrapping_sub(v354);
    let mut v356: u32 = v347.wrapping_add(2976393984u32);
    let mut v357: u32 = v356 ^ 2976393984u32;
    let mut v358: u32 = v357 << 1 as u64;
    let mut v359: u32 = v358 & 476897792u32;
    let mut v360: u32 = v357.wrapping_add(1312190872u32);
    let mut v361: u32 = v360.wrapping_sub(v359);
    let mut v362: u32 = v355 ^ 1691701545u32;
    let mut v363: u32 = v361 ^ 1312190872u32;
    let mut v364: u32 = v363 | v362;
    let mut v365: u32 = v364 << 1 as u64;
    let mut v366: u32 = v365 & 115719154u32;
    let mut v367: u32 = v364.wrapping_add(57859577u32);
    let mut v368: u32 = v367.wrapping_sub(v366);
    let mut v369: u64 = v8
        .wrapping_add(18446744073709551280 as u64);
    let mut v370: u64 = prefix_read_sized::<8>(ctx, v369);
    let mut v371: u64 = v370
        .wrapping_add(5136 as u64);
    let mut v372: u64 = prefix_read_sized::<1>(ctx, v371);
    let mut v373: u32 = v372 as u32;
    let mut v374: u32 = v373 & 255u32;
    let mut v375: u32 = v320 ^ 50u32;
    let mut v376: u32 = v320 << 1 as u64;
    let mut v377: u32 = v376 & 272u32;
    let mut v378: u32 = v375.wrapping_add(1577732488u32);
    let mut v379: u32 = v378.wrapping_sub(v377);
    let mut v380: u32 = v368 ^ 57859577u32;
    let mut v381: u32 = v379 ^ 1577732488u32;
    let mut v382: u32 = v380 | v381;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 11303276u32;
    let mut v385: u32 = v382.wrapping_sub(v384);
    let mut v386: u32 = v385 << 8 as u64;
    let mut v387: u32 = v386.wrapping_add(1446819328u32);
    let mut v388: u32 = v387 ^ 1446819328u32;
    let mut v389: u32 = v388 << 1 as u64;
    let mut v390: u32 = v389 & 1784910336u32;
    let mut v391: u32 = v388.wrapping_add(892455336u32);
    let mut v392: u32 = v391.wrapping_sub(v390);
    let mut v393: u64 = v325 ^ (50 as u64);
    let mut v394: u64 = v393 << 1 as u64;
    let mut v395: u64 = v394 & (296 as u64);
    let mut v396: u64 = v393.wrapping_sub(v395);
    let mut v397: u32 = v396 as u32;
    let mut v398: u32 = v397.wrapping_add(1799184788u32);
    let mut v399: u32 = v392 ^ 892455336u32;
    let mut v400: u32 = v398 ^ 1799184788u32;
    let mut v401: u32 = v399 | v400;
    let mut v402: u64 = v401 as u64;
    let mut v403: u64 = v370
        .wrapping_add(5849 as u64);
    let mut v404: u64 = prefix_read_sized::<1>(ctx, v403);
    let mut v405: u32 = v404 as u32;
    let mut v406: u32 = v405 & 255u32;
    let mut v407: u32 = v406 ^ 50u32;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 12u32;
    let mut v410: u32 = v407.wrapping_sub(v409);
    let mut v411: u32 = v410 << 16 as u64;
    let mut v412: u64 = v338
        .wrapping_add(2405 as u64);
    let mut v413: u64 = prefix_read_sized::<1>(ctx, v412);
    let mut v414: u32 = v413 as u32;
    let mut v415: u32 = v414 & 255u32;
    let mut v416: u32 = v415 ^ 50u32;
    let mut v417: u32 = v416 << 1 as u64;
    let mut v418: u32 = v417 & 162u32;
    let mut v419: u32 = v416.wrapping_sub(v418);
    let mut v420: u32 = v419 << 8 as u64;
    let mut v421: u32 = v411.wrapping_add(3724935168u32);
    let mut v422: u32 = v421 ^ 3724935168u32;
    let mut v423: u32 = v422 << 1 as u64;
    let mut v424: u32 = v423 & 1202454528u32;
    let mut v425: u32 = v422.wrapping_add(601247309u32);
    let mut v426: u32 = v425.wrapping_sub(v424);
    let mut v427: u32 = v420.wrapping_add(2953466112u32);
    let mut v428: u32 = v427 ^ 2953466112u32;
    let mut v429: u32 = v427 & 273408u32;
    let mut v430: u32 = v428 & 2063597312u32;
    let mut v431: u32 = v430 ^ v429;
    let mut v432: u32 = v401 << 1 as u64;
    let mut v433: u64 = v432 as u64;
    prefix_write_sized::<4>(ctx, v165, v433);
    let mut v435: u32 = v431.wrapping_mul(4294967294u32);
    let mut v436: u64 = v435 as u64;
    let mut v437: u32 = v428.wrapping_add(2027672409u32);
    let mut v438: u32 = v437.wrapping_add(v435);
    let mut v439: u32 = v426 ^ 601247309u32;
    let mut v440: u32 = v438 ^ 2027672409u32;
    let mut v441: u32 = v440 | v439;
    let mut v442: u32 = v441 << 1 as u64;
    let mut v443: u32 = v442 & 1604859836u32;
    let mut v444: u32 = v441.wrapping_add(802429918u32);
    let mut v445: u32 = v444.wrapping_sub(v443);
    let mut v446: u64 = v338
        .wrapping_add(2223 as u64);
    let mut v447: u64 = prefix_read_sized::<1>(ctx, v446);
    let mut v448: u32 = v447 as u32;
    let mut v449: u32 = v448 & 255u32;
    let mut v450: u32 = v449 ^ 50u32;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 160u32;
    let mut v453: u32 = v450.wrapping_add(107561808u32);
    let mut v454: u32 = v453.wrapping_sub(v452);
    let mut v455: u32 = v445 ^ 802429918u32;
    let mut v456: u32 = v454 ^ 107561808u32;
    let mut v457: u32 = v455 | v456;
    let mut v458: u32 = v457 << 1 as u64;
    let mut v459: u32 = v458 & 2754542u32;
    let mut v460: u32 = v457.wrapping_sub(v459);
    let mut v461: u32 = v460 << 8 as u64;
    let mut v462: u32 = v461.wrapping_add(2500065024u32);
    let mut v463: u32 = v462 ^ 2500065024u32;
    let mut v464: u32 = v463 << 1 as u64;
    let mut v465: u32 = v464 & 1933870080u32;
    let mut v466: u32 = v463.wrapping_add(966935237u32);
    let mut v467: u32 = v466.wrapping_sub(v465);
    let mut v468: u32 = v374 ^ 50u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 210u32;
    let mut v471: u32 = v468.wrapping_add(544100969u32);
    let mut v472: u32 = v471.wrapping_sub(v470);
    let mut v473: u32 = v467 ^ 966935237u32;
    let mut v474: u32 = v472 ^ 544100969u32;
    let mut v475: u32 = v473 | v474;
    let mut v476: u64 = v475 as u64;
    let mut v477: u64 = v322
        .wrapping_add(3505 as u64);
    let mut v478: u64 = prefix_read_sized::<1>(ctx, v477);
    let mut v479: u32 = v478 as u32;
    let mut v480: u32 = v479 & 255u32;
    let mut v481: u32 = v480 ^ 50u32;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 84u32;
    let mut v484: u32 = v481.wrapping_sub(v483);
    let mut v485: u32 = v484 << 16 as u64;
    let mut v486: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v487: u64 = prefix_read_sized::<8>(ctx, v486);
    let mut v488: u64 = v487
        .wrapping_add(5993 as u64);
    let mut v489: u64 = prefix_read_sized::<1>(ctx, v488);
    let mut v490: u32 = v489 as u32;
    let mut v491: u32 = v490 & 255u32;
    let mut v492: u32 = v491 ^ 50u32;
    let mut v493: u32 = v492 << 1 as u64;
    let mut v494: u32 = v493 & 468u32;
    let mut v495: u32 = v492.wrapping_sub(v494);
    let mut v496: u32 = v495 << 8 as u64;
    let mut v497: u32 = v485.wrapping_add(3878289408u32);
    let mut v498: u32 = v497 ^ 3878289408u32;
    let mut v499: u32 = v498 << 1 as u64;
    let mut v500: u32 = v499 & 1823080448u32;
    let mut v501: u32 = v498.wrapping_add(1985287344u32);
    let mut v502: u32 = v501.wrapping_sub(v500);
    let mut v503: u32 = v496.wrapping_add(2478303744u32);
    let mut v504: u32 = v503 ^ 2478303744u32;
    let mut v505: u32 = v504 << 1 as u64;
    let mut v506: u32 = v505 & 1586840064u32;
    let mut v507: u32 = v504.wrapping_add(793420094u32);
    let mut v508: u32 = v507.wrapping_sub(v506);
    let mut v509: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    let mut v510: u64 = prefix_read_sized::<8>(ctx, v509);
    let mut v511: u64 = v510
        .wrapping_add(1146 as u64);
    let mut v512: u64 = prefix_read_sized::<1>(ctx, v511);
    let mut v513: u32 = v512 as u32;
    let mut v514: u32 = v513 & 255u32;
    let mut v515: u32 = v502 ^ 1985287344u32;
    let mut v516: u32 = v508 ^ 793420094u32;
    let mut v517: u32 = v516 | v515;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 2027582692u32;
    let mut v520: u32 = v517.wrapping_add(1013791346u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u32 = v514 ^ 50u32;
    let mut v523: u32 = v514 << 1 as u64;
    let mut v524: u32 = v523 & 280u32;
    let mut v525: u32 = v522.wrapping_add(1374867852u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u64 = v322
        .wrapping_add(4711 as u64);
    let mut v528: u64 = prefix_read_sized::<1>(ctx, v527);
    let mut v529: u32 = v528 as u32;
    let mut v530: u32 = v529 & 255u32;
    let mut v531: u32 = v521 ^ 1013791346u32;
    let mut v532: u32 = v526 ^ 1374867852u32;
    let mut v533: u32 = v531 | v532;
    let mut v534: u32 = v533 << 1 as u64;
    let mut v535: u32 = v534 & 16554746u32;
    let mut v536: u32 = v533.wrapping_sub(v535);
    let mut v537: u32 = v536 << 8 as u64;
    let mut v538: u32 = v537.wrapping_add(2119007488u32);
    let mut v539: u32 = v538 ^ 2119007488u32;
    let mut v540: u32 = v539 << 1 as u64;
    let mut v541: u32 = v540 & 1217135616u32;
    let mut v542: u32 = v539.wrapping_add(608567825u32);
    let mut v543: u32 = v542.wrapping_sub(v541);
    let mut v544: u32 = v530 ^ 50u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 206u32;
    let mut v547: u32 = v544.wrapping_add(900019559u32);
    let mut v548: u32 = v547.wrapping_sub(v546);
    let mut v549: u32 = v475 << 1 as u64;
    let mut v550: u64 = v549 as u64;
    let mut v551: u32 = v543 ^ 608567825u32;
    let mut v552: u32 = v548 ^ 900019559u32;
    let mut v553: u32 = v551 | v552;
    let mut v554: u64 = v553 as u64;
    let mut v555: u64 = v6 << 32 as u64;
    let mut v556: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v557: u64 = (v555 as i64 >> 30 as u64)
        as u64;
    let mut v558: u64 = v557.wrapping_add(v556);
    let mut v559: u64 = prefix_read_sized::<4>(ctx, v558);
    let mut v560: u64 = v559 << 32 as u64;
    let mut v561: u64 = (v560 as i64 >> 32 as u64)
        as u64;
    let mut v562: u64 = p1
        .wrapping_add(2955637 as u64);
    let mut v563: u64 = v561.wrapping_add(v562);
    let mut v564: u8 = ((v563 < v562) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v565: u64 = (18446744073706595978 as u64)
        .wrapping_sub(p1);
    let mut v566: u64 = v565 ^ v561;
    let mut v567: u64 = v563 ^ v562;
    let mut v568: u64 = v567 & v566;
    let mut v569: u8 = ((v563 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v570: u8 = v563 as u8;
    let mut v571: u8 = (v570 as u64 >> 4 as u64)
        as u8;
    let mut v572: u8 = v571 ^ v570;
    let mut v573: u8 = (v572 as u64 >> 2 as u64)
        as u8;
    let mut v574: u8 = v573 ^ v572;
    let mut v575: u8 = (v574 as u64 >> 1 as u64)
        as u8;
    let mut v576: u8 = v575 ^ v574;
    let mut v577: u32 = v553 << 1 as u64;
    let mut v578: u64 = v577 as u64;
    let mut v579: u64 = p1
        .wrapping_add(2957552 as u64);
    let mut v580: u64 = v563.wrapping_sub(p1);
    *p0 = 657470722 as u64;
    *v0 = v370;
    *v1 = v579;
    *v2 = v563;
    *v3 = v476;
    *v5 = v436;
    *v7 = v8;
    *v9 = v10;
    *v11 = v554;
    *v13 = v155;
    *v14 = v338;
    *v15 = v550;
    *v17 = v476;
    *v19 = v556;
    *v21 = v578;
    *v22 = v402;
    let mut v597: u8 = v576 << 2 as u64;
    let mut v598: u8 = v597 & 4u8;
    let mut v599: u8 = v564;
    let mut v600: u8 = v598 | v599;
    let mut v601: u8 = v600 ^ 4u8;
    let mut v602: u64 = v601 as u64;
    let mut v603: u64 = (if v569 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v604: u64 = v563 >> 56 as u64;
    let mut v605: u64 = v604 & (128 as u64);
    let mut v606: u64 = v568 >> 52 as u64;
    let mut v607: u64 = v606 & (2048 as u64);
    let mut v608: u64 = v605 | v603;
    let mut v609: u64 = v608 | v607;
    let mut v610: u64 = v609 | v602;
    *v24 = v610;
    *v25 = 2245 as u64;
    return v580;
}
pub(crate) unsafe fn temari_spc_key_setup_2d20f0(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(1674605350u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u32 = v24.wrapping_add(1684503448u32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        .wrapping_mul(125400505 as u64);
    let mut v36: u64 = v35 >> 40 as u64;
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_mul(4294958528u32);
    let mut v39: u32 = v33.wrapping_add(v38);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v40 << 2 as u64;
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v32 << 2 as u64;
    let mut v48: u64 = v42.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v48, v46);
    let mut v50: u64 = v0 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (657470977 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u32 = v10 as u32;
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
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: u64 = (if v51 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v10.wrapping_add(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u32 = v51 as u32;
    let mut v65: u32 = v54.wrapping_add(v64);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v65 as i32 as u64;
    let mut v68: u64 = v67 << 2 as u64;
    let mut v69: u64 = v18.wrapping_add(v68);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v2);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v2 ^ v72;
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
    *v60 = v42;
    *v1 = v2;
    *v59 = v73;
    *v58 = v66;
    *v57 = v32;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v63;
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
pub(crate) unsafe fn temari_spc_key_setup_2d2171(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v30, v17);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709550256 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(913346496 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v35);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709550280 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38
        .wrapping_add(154206614 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v40);
    let mut v42: u64 = v27
        .wrapping_add(833746636 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709540760 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v21
        .wrapping_add(1508688844 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709540832 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v13
        .wrapping_add(679546621 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v9
        .wrapping_add(18446744073709540784 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v55: u64 = prefix_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 & (1826692992 as u64);
    prefix_write_sized::<4>(ctx, v54, v56);
    let mut v58: u64 = v9
        .wrapping_add(18446744073709551408 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u64 = v59 & (308413228 as u64);
    prefix_write_sized::<4>(ctx, v58, v60);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551360 as u64);
    let mut v63: u64 = prefix_read_sized::<4>(ctx, v62);
    let mut v64: u64 = v63 & (1667493272 as u64);
    prefix_write_sized::<4>(ctx, v62, v64);
    let mut v66: u64 = v19 & (3017377688 as u64);
    let mut v67: u64 = v25 & (1359093242 as u64);
    let mut v68: u64 = v15 << 32 as u64;
    let mut v69: u64 = v15.wrapping_add(1 as u64);
    let mut v70: u64 = v69 & (4294967295 as u64);
    let mut v71: u64 = (v68 as i64 >> 30 as u64)
        as u64;
    let mut v72: u64 = v23.wrapping_add(v71);
    let mut v73: u64 = prefix_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 << 32 as u64;
    let mut v75: u64 = (v74 as i64 >> 32 as u64)
        as u64;
    let mut v76: u64 = p1
        .wrapping_add(2957681 as u64);
    let mut v77: u64 = v75.wrapping_add(v76);
    let mut v78: u8 = ((v77 < v76) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v79: u64 = (18446744073706593934 as u64)
        .wrapping_sub(p1);
    let mut v80: u64 = v79 ^ v75;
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
    let mut v91: u64 = p1
        .wrapping_add(2957944 as u64);
    let mut v92: u64 = v77.wrapping_sub(p1);
    *p0 = v75;
    *v0 = v1;
    *v2 = v77;
    *v3 = v4;
    *v5 = 34081624 as u64;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v51;
    *v14 = v70;
    *v16 = v17;
    *v18 = v66;
    *v20 = v47;
    *v22 = 2859588109 as u64;
    *v24 = v67;
    *v26 = v91;
    let mut v109: u8 = v90 << 2 as u64;
    let mut v110: u8 = v109 & 4u8;
    let mut v111: u8 = v78;
    let mut v112: u8 = v110 | v111;
    let mut v113: u8 = v112 ^ 4u8;
    let mut v114: u64 = v113 as u64;
    let mut v115: u64 = (if v83 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v116: u64 = v77 >> 56 as u64;
    let mut v117: u64 = v116 & (128 as u64);
    let mut v118: u64 = v82 >> 52 as u64;
    let mut v119: u64 = v118 & (2048 as u64);
    let mut v120: u64 = v117 | v115;
    let mut v121: u64 = v120 | v119;
    let mut v122: u64 = v121 | v114;
    *v28 = v122;
    *v29 = 2245 as u64;
    return v92;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2220(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2957872 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2230(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v8 & (4294967295 as u64);
    let mut v42: u8 = ((v41 == (34081879 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v43: u64 = v8.wrapping_add(1 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v34 as u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: u64 = (if v42 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v50: u64 = v16.wrapping_add(v49);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v42 as u64;
    let mut v53: u64 = v16.wrapping_add(v52);
    let mut v54: u64 = v53 << 32 as u64;
    let mut v55: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v56: u64 = (v54 as i64 >> 30 as u64)
        as u64;
    let mut v57: u64 = v56.wrapping_add(v55);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 << 32 as u64;
    let mut v60: u64 = (v59 as i64 >> 32 as u64)
        as u64;
    let mut v61: u64 = v60.wrapping_add(v28);
    let mut v62: u8 = ((v61 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = v28 ^ v60;
    let mut v64: u64 = v63
        ^ (18446744073709551615 as u64);
    let mut v65: u64 = v61 ^ v60;
    let mut v66: u64 = v65 & v64;
    let mut v67: u8 = ((v61 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v68: u8 = v61 as u8;
    let mut v69: u8 = (v68 as u64 >> 4 as u64) as u8;
    let mut v70: u8 = v69 ^ v68;
    let mut v71: u8 = (v70 as u64 >> 2 as u64) as u8;
    let mut v72: u8 = v71 ^ v70;
    let mut v73: u8 = (v72 as u64 >> 1 as u64) as u8;
    let mut v74: u8 = v73 ^ v72;
    *p0 = v51;
    *v1 = v2;
    *v3 = v61;
    *v5 = v55;
    *v7 = v44;
    *v48 = v45;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v51;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v91: u8 = v74 << 2 as u64;
    let mut v92: u8 = v91 & 4u8;
    let mut v93: u8 = v62;
    let mut v94: u8 = v92 | v93;
    let mut v95: u8 = v94 ^ 4u8;
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = (if v67 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v98: u64 = v61 >> 56 as u64;
    let mut v99: u64 = v98 & (128 as u64);
    let mut v100: u64 = v66 >> 52 as u64;
    let mut v101: u64 = v100 & (2048 as u64);
    let mut v102: u64 = v99 | v97;
    let mut v103: u64 = v102 | v101;
    let mut v104: u64 = v103 | v96;
    *v47 = v104;
    *v46 = 2245 as u64;
    let mut v107: u64 = v61.wrapping_sub(p1);
    return v107;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2278(ctx: *mut super::prefix_context, 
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: u32 = v1 as u32;
    let mut v19: u32 = v18.wrapping_mul(5621u32);
    let mut v20: u32 = v19.wrapping_add(1726913676u32);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v13.wrapping_mul(v21);
    let mut v23: u64 = v22 >> 44 as u64;
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24.wrapping_mul(4294961144u32);
    let mut v26: u32 = v25.wrapping_add(v20);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v5
        .wrapping_add(18446744073709551304 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29.wrapping_add(v27);
    let mut v31: u64 = prefix_read_sized::<1>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32 & 255u32;
    let mut v34: u32 = v33 ^ 3953130081u32;
    let mut v35: u32 = v32 << 1 as u64;
    let mut v36: u32 = v35 & 166u32;
    let mut v37: u32 = v36 ^ 36u32;
    let mut v38: u32 = v37.wrapping_add(v34);
    let mut v39: u32 = v38.wrapping_mul(5621u32);
    let mut v40: u32 = v39.wrapping_add(1637019675u32);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v13.wrapping_mul(v41);
    let mut v43: u64 = v42 >> 44 as u64;
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = v44.wrapping_mul(4294961144u32);
    let mut v46: u32 = v45.wrapping_add(v40);
    let mut v47: u64 = v46 as u64;
    let mut v48: u32 = v18.wrapping_mul(6419u32);
    let mut v49: u64 = v29.wrapping_add(v47);
    let mut v50: u64 = prefix_read_sized::<1>(ctx, v49);
    let mut v51: u32 = v48.wrapping_add(309603638u32);
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v52
        .wrapping_mul(125400505 as u64);
    let mut v54: u64 = v53 >> 40 as u64;
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55.wrapping_mul(4294958528u32);
    let mut v57: u32 = v56.wrapping_add(v51);
    let mut v58: u64 = v57 as u64;
    let mut v59: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v58 << 2 as u64;
    let mut v62: u64 = v60.wrapping_add(v61);
    prefix_write_sized::<4>(ctx, v62, 1307565876 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v65: u64 = v64.wrapping_add(v61);
    let mut v66: u64 = prefix_read_sized::<1>(ctx, v65);
    let mut v67: u64 = v50 & (1 as u64);
    let mut v68: u8 = v67 as u8;
    let mut v69: u64 = v67 << 1 as u64;
    let mut v70: u8 = v69 as u8;
    let mut v71: u8 = v68.wrapping_sub(v70);
    let mut v72: u8 = (v71 as u64 >> 4 as u64) as u8;
    let mut v73: u8 = v72 ^ v71;
    let mut v74: u8 = (v73 as u64 >> 2 as u64) as u8;
    let mut v75: u8 = v74 ^ v73;
    let mut v76: u8 = (v75 as u64 >> 1 as u64) as u8;
    let mut v77: u8 = v76 ^ v75;
    let mut v78: u64 = v66 & (255 as u64);
    let mut v79: u64 = v50 & (255 as u64);
    let mut v80: u64 = v79 ^ (50 as u64);
    let mut v81: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v82: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v83: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v84: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v85: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v86: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v87: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v88: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v58;
    *v88 = v80;
    *v87 = v78;
    *v86 = v60;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v85 = v67;
    *v8 = v9;
    *v84 = v79;
    *v10 = v11;
    *v83 = v69;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    let mut v105: u8 = v77 << 2 as u64;
    let mut v106: u8 = v105 & 4u8;
    let mut v107: u8 = v106 ^ 4u8;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = v67 << 6 as u64;
    let mut v110: u64 = v109 | v108;
    let mut v111: u8 = v71 & 128u8;
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = v110 | v112;
    let mut v114: u64 = v113 | v67;
    let mut v115: u64 = v114 ^ (64 as u64);
    *v82 = v115;
    *v81 = 2245 as u64;
    let mut v118: u8 = ((v67 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v119: u64 = (if v118 as i32 != 0 {
        2958144 as u64
    } else {
        2958118 as u64
    }) as u64;
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2326(ctx: *mut super::prefix_context, 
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
        .wrapping_add(5163 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958147 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2340(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958147 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2343(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v2 & (2 as u64);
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v7 = v8;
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
        2958224 as u64
    } else {
        2958195 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2373(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958227 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2390(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958227 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2393(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v18 & (4 as u64);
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v7 = v8;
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
        2958304 as u64
    } else {
        2958276 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d23c4(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958307 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d23e0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958307 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d23e3(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v7 = v8;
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
        2958384 as u64
    } else {
        2958356 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2414(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958387 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2430(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958387 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2433(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v2 & (16 as u64);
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v7 = v8;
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
        2958464 as u64
    } else {
        2958435 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2463(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958467 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2480(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958467 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2483(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v2 & (32 as u64);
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v7 = v8;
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
        2958544 as u64
    } else {
        2958515 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d24b3(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2508 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958547 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d24d0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958547 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d24d3(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v18 & (64 as u64);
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
    *p0 = v0;
    *v1 = v2;
    *v3 = v47;
    *v5 = v6;
    *v7 = v8;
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
        2958624 as u64
    } else {
        2958596 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2504(ctx: *mut super::prefix_context, 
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
        .wrapping_add(1977 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v4;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 3u8;
    let mut v39: u8 = ((v37 as i32
        == 3 as u64 as u8 as i32)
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
    return 2958627 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2520(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2958627 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2523(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v4 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u32 = v30 ^ 5u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0 << 2 as u64;
    let mut v39: u64 = v6.wrapping_add(v38);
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
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v53;
    *v5 = v6;
    *v7 = v8;
    *v57 = v54;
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
        2957856 as u64
    } else {
        2958675 as u64
    }) as u64;
    return v85;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2553(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 49u8;
    let mut v6: u8 = ((v4 as i32
        == 49 as u64 as u8 as i32)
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
    return 2957872 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2d255c(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v9
        .wrapping_add(18446744073709550256 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709550280 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551408 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709540760 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v9
        .wrapping_add(18446744073709551360 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709540832 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49.wrapping_sub(v16);
    let mut v51: u64 = v50 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v51);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709540784 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54.wrapping_sub(v22);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v56);
    let mut v58: u64 = v0 << 32 as u64;
    let mut v59: u64 = v0.wrapping_add(7 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    let mut v61: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v62: u64 = (v58 as i64 >> 30 as u64)
        as u64;
    let mut v63: u64 = v62.wrapping_add(v61);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v64 << 32 as u64;
    let mut v66: u64 = (v65 as i64 >> 32 as u64)
        as u64;
    let mut v67: u64 = p1
        .wrapping_add(2958684 as u64);
    let mut v68: u64 = v66.wrapping_add(v67);
    let mut v69: u8 = ((v68 < v67) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v70: u64 = (18446744073706592931 as u64)
        .wrapping_sub(p1);
    let mut v71: u64 = v70 ^ v66;
    let mut v72: u64 = v68 ^ v67;
    let mut v73: u64 = v72 & v71;
    let mut v74: u8 = ((v68 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v75: u8 = v68 as u8;
    let mut v76: u8 = (v75 as u64 >> 4 as u64) as u8;
    let mut v77: u8 = v76 ^ v75;
    let mut v78: u8 = (v77 as u64 >> 2 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    let mut v80: u8 = (v79 as u64 >> 1 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u64 = p1
        .wrapping_add(2958832 as u64);
    let mut v83: u64 = v68.wrapping_sub(p1);
    *p0 = v60;
    *v1 = v2;
    *v3 = v66;
    *v4 = v5;
    *v6 = 143957657 as u64;
    *v7 = v68;
    *v8 = v9;
    *v10 = v11;
    *v12 = 2859588109 as u64;
    *v13 = v82;
    *v14 = v61;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v100: u8 = v81 << 2 as u64;
    let mut v101: u8 = v100 & 4u8;
    let mut v102: u8 = v69;
    let mut v103: u8 = v101 | v102;
    let mut v104: u8 = v103 ^ 4u8;
    let mut v105: u64 = v104 as u64;
    let mut v106: u64 = (if v74 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v107: u64 = v68 >> 56 as u64;
    let mut v108: u64 = v107 & (128 as u64);
    let mut v109: u64 = v73 >> 52 as u64;
    let mut v110: u64 = v109 & (2048 as u64);
    let mut v111: u64 = v108 | v106;
    let mut v112: u64 = v111 | v110;
    let mut v113: u64 = v112 | v105;
    *v25 = v113;
    *v26 = 2245 as u64;
    return v83;
}
pub(crate) unsafe fn temari_spc_key_setup_2d25f0(ctx: *mut super::prefix_context, 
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
    let mut v26: u32 = v24.wrapping_add(2583165725u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v8.wrapping_mul(v27);
    let mut v29: u64 = v28 >> 44 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294961144u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = v25.wrapping_add(3684951651u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u32 = v39.wrapping_add(v34);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v4
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v41 << 2 as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<1>(ctx, v45);
    let mut v47: u64 = v4
        .wrapping_add(18446744073709551304 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48.wrapping_add(v33);
    let mut v50: u64 = v46 & (255 as u64);
    let mut v51: u64 = v50 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v49, v51);
    let mut v53: u32 = v23.wrapping_add(4151009640u32);
    let mut v54: u32 = v53 ^ 2933784223u32;
    let mut v55: u32 = v54.wrapping_add(1505140730u32);
    let mut v56: u32 = v53 & 786300575u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v55.wrapping_add(v57);
    let mut v59: u64 = v58 as u64;
    let mut v60: u64 = v56 as u64;
    let mut v61: u32 = v0 as u32;
    let mut v62: u64 = v0 & (4294967295 as u64);
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v66: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v67: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v68: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v69: u32 = v23.wrapping_add(4151009384u32);
    let mut v70: u8 = ((v69 < 4294967040 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v71: u32 = v70 as u32;
    let mut v72: u32 = v61.wrapping_sub(v71);
    let mut v73: u64 = v72 as u64;
    let mut v74: u32 = v71.wrapping_add(v61);
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = v74 as i32 as u64;
    let mut v77: u64 = v76 << 2 as u64;
    let mut v78: u64 = v77.wrapping_add(v12);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 << 32 as u64;
    let mut v81: u64 = (v80 as i64 >> 32 as u64)
        as u64;
    let mut v82: u64 = v81.wrapping_add(v10);
    let mut v83: u8 = ((v82 < v81) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v84: u64 = v10 ^ v81;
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
    *p0 = v73;
    *v68 = v75;
    *v67 = v82;
    *v66 = v60;
    *v1 = v59;
    *v65 = v62;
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
    *v64 = v125;
    *v63 = 2245 as u64;
    let mut v128: u64 = v82.wrapping_sub(p1);
    return v128;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2681(ctx: *mut super::prefix_context, 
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
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v21: u64 = v0
        .wrapping_add(4294967294 as u64);
    let mut v22: u64 = v21 & (4294967295 as u64);
    let mut v23: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v23, v22);
    let mut v25: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v26.wrapping_add(84 as u64);
    let mut v28: u64 = prefix_read_sized::<1>(ctx, v27);
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29 & 255u32;
    let mut v31: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(4567 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v35 & 255u32;
    let mut v37: u32 = v30 ^ 50u32;
    let mut v38: u32 = v37 << 1 as u64;
    let mut v39: u32 = v38 & 198u32;
    let mut v40: u32 = v37.wrapping_sub(v39);
    let mut v41: u32 = v40 << 16 as u64;
    let mut v42: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(577 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46 & 255u32;
    let mut v48: u32 = v36 ^ 50u32;
    let mut v49: u32 = v48 << 1 as u64;
    let mut v50: u32 = v49 & 132u32;
    let mut v51: u32 = v48.wrapping_sub(v50);
    let mut v52: u32 = v51 << 8 as u64;
    let mut v53: u32 = v41.wrapping_add(2304966656u32);
    let mut v54: u32 = v53 ^ 2304966656u32;
    let mut v55: u32 = v54 << 1 as u64;
    let mut v56: u32 = v55 & 1444937728u32;
    let mut v57: u32 = v54.wrapping_add(1796242157u32);
    let mut v58: u32 = v57.wrapping_sub(v56);
    let mut v59: u32 = v52.wrapping_add(3899998720u32);
    let mut v60: u32 = v59 ^ 3899998720u32;
    let mut v61: u32 = v60 << 1 as u64;
    let mut v62: u32 = v61 & 857922560u32;
    let mut v63: u32 = v60.wrapping_add(428961300u32);
    let mut v64: u32 = v63.wrapping_sub(v62);
    let mut v65: u32 = v58 ^ 1796242157u32;
    let mut v66: u32 = v64 ^ 428961300u32;
    let mut v67: u32 = v66 | v65;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 841322336u32;
    let mut v70: u32 = v67.wrapping_add(1494402992u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v47 ^ 50u32;
    let mut v73: u32 = v72 << 1 as u64;
    let mut v74: u32 = v73 & 248u32;
    let mut v75: u32 = v72.wrapping_add(596868732u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u32 = v71 ^ 1494402992u32;
    let mut v78: u32 = v76 ^ 596868732u32;
    let mut v79: u32 = v77 | v78;
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v80 & 12809778u32;
    let mut v82: u32 = v79.wrapping_sub(v81);
    let mut v83: u32 = v82 << 8 as u64;
    let mut v84: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v85
        .wrapping_add(5409 as u64);
    let mut v87: u64 = prefix_read_sized::<1>(ctx, v86);
    let mut v88: u32 = v87 as u32;
    let mut v89: u32 = v88 & 255u32;
    let mut v90: u32 = v83.wrapping_add(3787135232u32);
    let mut v91: u32 = v90 ^ 3787135232u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 629825024u32;
    let mut v94: u32 = v91.wrapping_add(314912551u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u32 = v89 ^ 50u32;
    let mut v97: u32 = v89 << 1 as u64;
    let mut v98: u32 = v97 & 256u32;
    let mut v99: u32 = v96.wrapping_add(86624384u32);
    let mut v100: u32 = v99.wrapping_sub(v98);
    let mut v101: u32 = v95 ^ 314912551u32;
    let mut v102: u32 = v100 ^ 86624384u32;
    let mut v103: u32 = v101 | v102;
    let mut v104: u64 = v103 as u64;
    let mut v105: u64 = v7
        .wrapping_add(18446744073709547008 as u64);
    prefix_write_sized::<8>(ctx, v105, v104);
    let mut v107: u32 = v103 << 1 as u64;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = v7
        .wrapping_add(18446744073709550496 as u64);
    prefix_write_sized::<4>(ctx, v109, v108);
    let mut v111: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v112: u64 = prefix_read_sized::<8>(ctx, v111);
    let mut v113: u64 = v112
        .wrapping_add(1912 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u32 = v114 as u32;
    let mut v116: u32 = v115 & 255u32;
    let mut v117: u64 = v85
        .wrapping_add(721 as u64);
    let mut v118: u64 = prefix_read_sized::<1>(ctx, v117);
    let mut v119: u32 = v118 as u32;
    let mut v120: u32 = v119 & 255u32;
    let mut v121: u64 = v7
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<8>(ctx, v121, v85);
    let mut v123: u64 = v85
        .wrapping_add(2845 as u64);
    let mut v124: u64 = prefix_read_sized::<1>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v125 & 255u32;
    let mut v127: u32 = v116 ^ 50u32;
    let mut v128: u32 = v127 << 1 as u64;
    let mut v129: u32 = v128 & 90u32;
    let mut v130: u32 = v127.wrapping_sub(v129);
    let mut v131: u32 = v130 << 16 as u64;
    let mut v132: u32 = v120 ^ 50u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 40u32;
    let mut v135: u32 = v132.wrapping_sub(v134);
    let mut v136: u32 = v135 << 8 as u64;
    let mut v137: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v138: u64 = prefix_read_sized::<8>(ctx, v137);
    let mut v139: u64 = v138
        .wrapping_add(3452 as u64);
    let mut v140: u64 = prefix_read_sized::<1>(ctx, v139);
    let mut v141: u32 = v140 as u32;
    let mut v142: u32 = v141 & 255u32;
    let mut v143: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v144: u64 = prefix_read_sized::<8>(ctx, v143);
    let mut v145: u64 = v144
        .wrapping_add(2830 as u64);
    let mut v146: u64 = prefix_read_sized::<1>(ctx, v145);
    let mut v147: u32 = v146 as u32;
    let mut v148: u32 = v147 & 255u32;
    let mut v149: u32 = v131.wrapping_add(1160577024u32);
    let mut v150: u32 = v149 ^ 1160577024u32;
    let mut v151: u32 = v150 & 1055064064u32;
    let mut v152: u32 = v149 & 176291840u32;
    let mut v153: u32 = v151 ^ v152;
    let mut v154: u32 = v150.wrapping_add(878784725u32);
    let mut v155: u32 = v153 << 1 as u64;
    let mut v156: u32 = v154.wrapping_sub(v155);
    let mut v157: u32 = v136.wrapping_add(2582451200u32);
    let mut v158: u32 = v157 ^ 2582451200u32;
    let mut v159: u32 = v158 << 1 as u64;
    let mut v160: u32 = v159 & 370511872u32;
    let mut v161: u32 = v158.wrapping_add(185256170u32);
    let mut v162: u32 = v161.wrapping_sub(v160);
    let mut v163: u32 = v156 ^ 878784725u32;
    let mut v164: u32 = v162 ^ 185256170u32;
    let mut v165: u32 = v164 | v163;
    let mut v166: u32 = v165 << 1 as u64;
    let mut v167: u32 = v166 & 1300859634u32;
    let mut v168: u32 = v165.wrapping_add(1724171641u32);
    let mut v169: u32 = v168.wrapping_sub(v167);
    let mut v170: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v171: u64 = prefix_read_sized::<8>(ctx, v170);
    let mut v172: u64 = v171
        .wrapping_add(2610 as u64);
    let mut v173: u64 = prefix_read_sized::<1>(ctx, v172);
    let mut v174: u32 = v173 as u32;
    let mut v175: u32 = v174 & 255u32;
    let mut v176: u32 = v142 ^ 50u32;
    let mut v177: u64 = v176 as u64;
    let mut v178: u32 = v142 << 1 as u64;
    let mut v179: u32 = v178 & 24u32;
    let mut v180: u32 = v176.wrapping_add(1031768588u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u32 = v169 ^ 1724171641u32;
    let mut v183: u32 = v181 ^ 1031768588u32;
    let mut v184: u32 = v182 | v183;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 8500180u32;
    let mut v187: u32 = v184.wrapping_sub(v186);
    let mut v188: u32 = v187 << 8 as u64;
    let mut v189: u64 = v26
        .wrapping_add(2056 as u64);
    let mut v190: u64 = prefix_read_sized::<1>(ctx, v189);
    let mut v191: u32 = v190 as u32;
    let mut v192: u32 = v191 & 255u32;
    let mut v193: u32 = v188.wrapping_add(3235506688u32);
    let mut v194: u32 = v193 ^ 3235506688u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 3482477056u32;
    let mut v197: u32 = v194.wrapping_add(1741238772u32);
    let mut v198: u32 = v197.wrapping_sub(v196);
    let mut v199: u32 = v126 ^ 50u32;
    let mut v200: u64 = v199 as u64;
    let mut v201: u32 = v199 << 1 as u64;
    let mut v202: u32 = v201 & 186u32;
    let mut v203: u32 = v199.wrapping_add(1647736413u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u32 = v198 ^ 1741238772u32;
    let mut v206: u32 = v204 ^ 1647736413u32;
    let mut v207: u32 = v205 | v206;
    let mut v208: u64 = v207 as u64;
    let mut v209: u64 = v7
        .wrapping_add(18446744073709550288 as u64);
    prefix_write_sized::<8>(ctx, v209, v208);
    let mut v211: u32 = v207 << 1 as u64;
    let mut v212: u64 = v211 as u64;
    let mut v213: u64 = v7
        .wrapping_add(18446744073709550512 as u64);
    prefix_write_sized::<4>(ctx, v213, v212);
    let mut v215: u32 = v175 ^ 50u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 166u32;
    let mut v218: u32 = v215.wrapping_sub(v217);
    let mut v219: u32 = v218 << 16 as u64;
    let mut v220: u32 = v148 ^ 50u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 388u32;
    let mut v223: u32 = v220.wrapping_sub(v222);
    let mut v224: u32 = v223 << 8 as u64;
    let mut v225: u64 = v138
        .wrapping_add(1601 as u64);
    let mut v226: u64 = prefix_read_sized::<1>(ctx, v225);
    let mut v227: u32 = v226 as u32;
    let mut v228: u32 = v227 & 255u32;
    let mut v229: u32 = v219.wrapping_add(3830644736u32);
    let mut v230: u32 = v229 ^ 3830644736u32;
    let mut v231: u32 = v230 << 1 as u64;
    let mut v232: u32 = v231 & 1784020992u32;
    let mut v233: u32 = v230.wrapping_add(892031028u32);
    let mut v234: u32 = v233.wrapping_sub(v232);
    let mut v235: u32 = v224.wrapping_add(1681506816u32);
    let mut v236: u32 = v235 ^ 1681506816u32;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 = v237 & 1222651904u32;
    let mut v239: u32 = 0u32.wrapping_sub(v238);
    let mut v240: u64 = v239 as u64;
    let mut v241: u32 = v236.wrapping_add(611325971u32);
    let mut v242: u32 = v241.wrapping_sub(v238);
    let mut v243: u32 = v234 ^ 892031028u32;
    let mut v244: u32 = v242 ^ 611325971u32;
    let mut v245: u32 = v243 | v244;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 15245392u32;
    let mut v248: u32 = v245.wrapping_add(7622696u32);
    let mut v249: u32 = v248.wrapping_sub(v247);
    let mut v250: u32 = v228 ^ 50u32;
    let mut v251: u32 = v250 << 1 as u64;
    let mut v252: u32 = v251 & 14u32;
    let mut v253: u32 = v250.wrapping_add(880374023u32);
    let mut v254: u32 = v253.wrapping_sub(v252);
    let mut v255: u32 = v249 ^ 7622696u32;
    let mut v256: u32 = v254 ^ 880374023u32;
    let mut v257: u32 = v255 | v256;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 519464u32;
    let mut v260: u32 = v257.wrapping_sub(v259);
    let mut v261: u32 = v260 << 8 as u64;
    let mut v262: u32 = v261.wrapping_add(2213975040u32);
    let mut v263: u32 = v262 ^ 2213975040u32;
    let mut v264: u32 = v263 << 1 as u64;
    let mut v265: u32 = v264 & 3620713984u32;
    let mut v266: u32 = v263.wrapping_add(1810357141u32);
    let mut v267: u32 = v266.wrapping_sub(v265);
    let mut v268: u64 = v171
        .wrapping_add(3376 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u32 = v269 as u32;
    let mut v271: u32 = v270 & 255u32;
    let mut v272: u32 = v192 ^ 50u32;
    let mut v273: u32 = v192 << 1 as u64;
    let mut v274: u32 = v273 & 266u32;
    let mut v275: u32 = v272.wrapping_add(1888480645u32);
    let mut v276: u32 = v275.wrapping_sub(v274);
    let mut v277: u32 = v267 ^ 1810357141u32;
    let mut v278: u32 = v276 ^ 1888480645u32;
    let mut v279: u32 = v277 | v278;
    let mut v280: u64 = v279 as u64;
    let mut v281: u64 = v7
        .wrapping_add(18446744073709546896 as u64);
    prefix_write_sized::<8>(ctx, v281, v280);
    let mut v283: u32 = v279 << 1 as u64;
    let mut v284: u64 = v283 as u64;
    let mut v285: u64 = v7
        .wrapping_add(18446744073709550720 as u64);
    prefix_write_sized::<4>(ctx, v285, v284);
    let mut v287: u64 = v112
        .wrapping_add(4385 as u64);
    let mut v288: u64 = prefix_read_sized::<1>(ctx, v287);
    let mut v289: u32 = v288 as u32;
    let mut v290: u32 = v289 & 255u32;
    let mut v291: u32 = v290 ^ 50u32;
    let mut v292: u32 = v291 << 1 as u64;
    let mut v293: u32 = v292 & 200u32;
    let mut v294: u32 = v291.wrapping_sub(v293);
    let mut v295: u32 = v294 << 16 as u64;
    let mut v296: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v297: u64 = prefix_read_sized::<8>(ctx, v296);
    let mut v298: u64 = v297
        .wrapping_add(2701 as u64);
    let mut v299: u64 = prefix_read_sized::<1>(ctx, v298);
    let mut v300: u64 = v299 & (255 as u64);
    let mut v301: u64 = v300 ^ (50 as u64);
    let mut v302: u64 = v299 << 1 as u64;
    let mut v303: u64 = v302 & (146 as u64);
    let mut v304: u64 = v301.wrapping_sub(v303);
    let mut v305: u32 = v304 as u32;
    let mut v306: u32 = v305 << 8 as u64;
    let mut v307: u32 = v295.wrapping_add(1147404288u32);
    let mut v308: u32 = v307 ^ 1147404288u32;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 977797120u32;
    let mut v311: u32 = v308.wrapping_add(488938309u32);
    let mut v312: u32 = v311.wrapping_sub(v310);
    let mut v313: u32 = v306.wrapping_add(2014791936u32);
    let mut v314: u32 = v313 ^ 2014791936u32;
    let mut v315: u32 = v314 << 1 as u64;
    let mut v316: u32 = v315 & 625253888u32;
    let mut v317: u32 = v314.wrapping_add(312627189u32);
    let mut v318: u32 = v317.wrapping_sub(v316);
    let mut v319: u64 = v144
        .wrapping_add(1381 as u64);
    let mut v320: u64 = prefix_read_sized::<1>(ctx, v319);
    let mut v321: u32 = v320 as u32;
    let mut v322: u32 = v321 & 255u32;
    let mut v323: u32 = v312 ^ 488938309u32;
    let mut v324: u32 = v318 ^ 312627189u32;
    let mut v325: u32 = v324 | v323;
    let mut v326: u32 = v325 << 1 as u64;
    let mut v327: u32 = v326 & 1258885286u32;
    let mut v328: u32 = v325.wrapping_add(629442643u32);
    let mut v329: u32 = v328.wrapping_sub(v327);
    let mut v330: u32 = v271 ^ 50u32;
    let mut v331: u32 = v330 << 1 as u64;
    let mut v332: u32 = v331 & 404u32;
    let mut v333: u32 = 0u32.wrapping_sub(v332);
    let mut v334: u64 = v333 as u64;
    let mut v335: u32 = v330.wrapping_add(57874122u32);
    let mut v336: u32 = v335.wrapping_sub(v332);
    let mut v337: u32 = v329 ^ 629442643u32;
    let mut v338: u32 = v336 ^ 57874122u32;
    let mut v339: u32 = v337 | v338;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 7935480u32;
    let mut v342: u32 = v339.wrapping_sub(v341);
    let mut v343: u32 = v342 << 8 as u64;
    let mut v344: u32 = v343.wrapping_add(1015741440u32);
    let mut v345: u32 = v344 ^ 1015741440u32;
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346 & 2614656512u32;
    let mut v348: u32 = v345.wrapping_add(1307328320u32);
    let mut v349: u32 = v348.wrapping_sub(v347);
    let mut v350: u32 = v322 ^ 50u32;
    let mut v351: u32 = v350 << 1 as u64;
    let mut v352: u32 = v351 & 228u32;
    let mut v353: u32 = v350.wrapping_add(993572466u32);
    let mut v354: u32 = v353.wrapping_sub(v352);
    let mut v355: u32 = v349 ^ 1307328320u32;
    let mut v356: u32 = v354 ^ 993572466u32;
    let mut v357: u32 = v355 | v356;
    let mut v358: u64 = v357 as u64;
    let mut v359: u64 = v7
        .wrapping_add(18446744073709546928 as u64);
    prefix_write_sized::<8>(ctx, v359, v358);
    let mut v361: u32 = v357 << 1 as u64;
    let mut v362: u64 = v361 as u64;
    let mut v363: u64 = v7
        .wrapping_add(18446744073709550592 as u64);
    prefix_write_sized::<4>(ctx, v363, v362);
    let mut v365: u64 = v0 << 32 as u64;
    let mut v366: u64 = (v365 as i64 >> 30 as u64)
        as u64;
    let mut v367: u64 = v13.wrapping_add(v366);
    let mut v368: u64 = prefix_read_sized::<4>(ctx, v367);
    let mut v369: u64 = v368 << 32 as u64;
    let mut v370: u64 = (v369 as i64 >> 32 as u64)
        as u64;
    let mut v371: u64 = p1
        .wrapping_add(2958977 as u64);
    let mut v372: u64 = v370.wrapping_add(v371);
    let mut v373: u8 = ((v372 < v371) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v374: u64 = (18446744073706592638 as u64)
        .wrapping_sub(p1);
    let mut v375: u64 = v374 ^ v370;
    let mut v376: u64 = v372 ^ v371;
    let mut v377: u64 = v376 & v375;
    let mut v378: u8 = ((v372 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v379: u8 = v372 as u8;
    let mut v380: u8 = (v379 as u64 >> 4 as u64)
        as u8;
    let mut v381: u8 = v380 ^ v379;
    let mut v382: u8 = (v381 as u64 >> 2 as u64)
        as u8;
    let mut v383: u8 = v382 ^ v381;
    let mut v384: u8 = (v383 as u64 >> 1 as u64)
        as u8;
    let mut v385: u8 = v384 ^ v383;
    let mut v386: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v387: u64 = prefix_read_sized::<8>(ctx, v386);
    let mut v388: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v389: u64 = prefix_read_sized::<8>(ctx, v388);
    let mut v390: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    let mut v391: u64 = prefix_read_sized::<8>(ctx, v390);
    let mut v392: u64 = v372.wrapping_sub(p1);
    *p0 = v370;
    *v1 = v240;
    *v2 = v372;
    *v3 = v358;
    *v4 = 919403205 as u64;
    *v5 = v334;
    *v6 = v7;
    *v8 = v9;
    *v10 = v200;
    *v11 = v177;
    *v12 = v387;
    *v14 = v26;
    *v15 = v389;
    *v16 = v171;
    *v17 = v391;
    *v18 = v138;
    let mut v409: u8 = v385 << 2 as u64;
    let mut v410: u8 = v409 & 4u8;
    let mut v411: u8 = v373;
    let mut v412: u8 = v410 | v411;
    let mut v413: u8 = v412 ^ 4u8;
    let mut v414: u64 = v413 as u64;
    let mut v415: u64 = (if v378 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v416: u64 = v372 >> 56 as u64;
    let mut v417: u64 = v416 & (128 as u64);
    let mut v418: u64 = v377 >> 52 as u64;
    let mut v419: u64 = v418 & (2048 as u64);
    let mut v420: u64 = v417 | v415;
    let mut v421: u64 = v420 | v419;
    let mut v422: u64 = v421 | v414;
    *v19 = v422;
    *v20 = 2245 as u64;
    return v392;
}
pub(crate) unsafe fn temari_spc_key_setup_2d2b80(ctx: *mut super::prefix_context, 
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
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u32 = v4 as u32;
    let mut v24: u32 = v23.wrapping_mul(5621u32);
    let mut v25: u64 = v4 & (4294967295 as u64);
    let mut v26: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<4>(ctx, v26, v25);
    let mut v28: u32 = v24.wrapping_add(3201402939u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_mul(2859588109 as u64);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u32 = v33.wrapping_add(v28);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v35.wrapping_add(v37);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40 & 255u32;
    let mut v42: u32 = v41 ^ 3959324525u32;
    let mut v43: u32 = v40 << 1 as u64;
    let mut v44: u32 = v43 & 190u32;
    let mut v45: u32 = v44 ^ 36u32;
    let mut v46: u32 = v45.wrapping_add(v42);
    let mut v47: u32 = v46.wrapping_mul(5621u32);
    let mut v48: u32 = v47.wrapping_add(1182167078u32);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v49
        .wrapping_mul(2859588109 as u64);
    let mut v51: u64 = v50 >> 44 as u64;
    let mut v52: u32 = v51 as u32;
    let mut v53: u32 = v52.wrapping_mul(4294961144u32);
    let mut v54: u32 = v23.wrapping_mul(6419u32);
    let mut v55: u32 = v53.wrapping_add(v48);
    let mut v56: u64 = v55 as u64;
    let mut v57: u32 = v54.wrapping_add(3967075103u32);
    let mut v58: u64 = v57 as u64;
    let mut v59: u64 = v58
        .wrapping_mul(125400505 as u64);
    let mut v60: u64 = v59 >> 40 as u64;
    let mut v61: u64 = v35.wrapping_add(v56);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u32 = v60 as u32;
    let mut v64: u32 = v63.wrapping_mul(4294958528u32);
    let mut v65: u32 = v64.wrapping_add(v57);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v68: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v69: u64 = v66 << 2 as u64;
    let mut v70: u64 = v69.wrapping_add(v68);
    prefix_write_sized::<4>(ctx, v70, 1307565876 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v73: u64 = v72
        .wrapping_add(5163 as u64);
    let mut v74: u64 = prefix_read_sized::<1>(ctx, v73);
    let mut v75: u8 = v74 as u8;
    let mut v76: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v75 as u64
    } else {
        (v75 as u64)
            << (2 as u64 & 7 as u64)
            | v75 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v77: u8 = v76 ^ 200u8;
    let mut v78: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v77 as u64
    } else {
        (v77 as u64)
            << (6 as u64 & 7 as u64)
            | v77 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v80: u64 = v62 & (1 as u64);
    let mut v81: u8 = ((v80 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v82: u8 = (if v81 as i32 != 0 {
        0 as u64
    } else {
        v78 as u64
    }) as u8;
    let mut v83: u64 = v79.wrapping_add(v69);
    let mut v84: u64 = prefix_read_sized::<1>(ctx, v83);
    let mut v85: u8 = v84 as u8;
    let mut v86: u32 = v65 & 1048575u32;
    let mut v87: u8 = v82 ^ v85;
    let mut v88: u8 = v87 ^ 52u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = v89 << 1 as u64;
    let mut v91: u64 = v86 as u64;
    let mut v92: u64 = v90 & (104 as u64);
    let mut v93: u64 = v89
        .wrapping_add(1307565876 as u64);
    let mut v94: u64 = v93.wrapping_sub(v92);
    let mut v95: u64 = v91 << 2 as u64;
    let mut v96: u64 = v79.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v96, v94);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v99: u64 = v98
        .wrapping_add(4632 as u64);
    let mut v100: u64 = prefix_read_sized::<1>(ctx, v99);
    let mut v101: u8 = v100 as u8;
    let mut v102: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v101 as u64
    } else {
        (v101 as u64)
            << (2 as u64 & 7 as u64)
            | v101 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v103: u8 = v102 ^ 200u8;
    let mut v104: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v103 as u64
    } else {
        (v103 as u64)
            << (6 as u64 & 7 as u64)
            | v103 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v105: u64 = v62 ^ (50 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v107: u64 = v105 & (2 as u64);
    let mut v108: u8 = ((v107 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v109: u8 = (if v108 as i32 != 0 {
        0 as u64
    } else {
        v104 as u64
    }) as u8;
    let mut v110: u64 = v106.wrapping_add(v69);
    let mut v111: u64 = prefix_read_sized::<1>(ctx, v110);
    let mut v112: u8 = v111 as u8;
    let mut v113: u8 = v109 ^ v112;
    let mut v114: u8 = v113 ^ 52u8;
    let mut v115: u64 = v114 as u64;
    let mut v116: u64 = v115 << 1 as u64;
    let mut v117: u64 = v116 & (104 as u64);
    let mut v118: u64 = v115
        .wrapping_add(1307565876 as u64);
    let mut v119: u64 = v118.wrapping_sub(v117);
    let mut v120: u64 = v106.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v120, v119);
    let mut v122: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v123: u64 = v122
        .wrapping_add(4101 as u64);
    let mut v124: u64 = prefix_read_sized::<1>(ctx, v123);
    let mut v125: u8 = v124 as u8;
    let mut v126: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v125 as u64
    } else {
        (v125 as u64)
            << (2 as u64 & 7 as u64)
            | v125 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v127: u8 = v126 ^ 200u8;
    let mut v128: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v129: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v127 as u64
    } else {
        (v127 as u64)
            << (6 as u64 & 7 as u64)
            | v127 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v130: u64 = v62 & (4 as u64);
    let mut v131: u8 = ((v130 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v132: u8 = (if v131 as i32 != 0 {
        0 as u64
    } else {
        v129 as u64
    }) as u8;
    let mut v133: u64 = v128.wrapping_add(v69);
    let mut v134: u64 = prefix_read_sized::<1>(ctx, v133);
    let mut v135: u8 = v134 as u8;
    let mut v136: u8 = v132 ^ v135;
    let mut v137: u8 = v136 ^ 52u8;
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = v138 << 1 as u64;
    let mut v140: u64 = v139 & (104 as u64);
    let mut v141: u64 = v138
        .wrapping_add(1307565876 as u64);
    let mut v142: u64 = v141.wrapping_sub(v140);
    let mut v143: u64 = v128.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v143, v142);
    let mut v145: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v146: u64 = v145
        .wrapping_add(3570 as u64);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u8 = v147 as u8;
    let mut v149: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v148 as u64
    } else {
        (v148 as u64)
            << (2 as u64 & 7 as u64)
            | v148 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v150: u8 = v149 ^ 200u8;
    let mut v151: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v150 as u64
    } else {
        (v150 as u64)
            << (6 as u64 & 7 as u64)
            | v150 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v152: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v153: u64 = v62 & (8 as u64);
    let mut v154: u8 = ((v153 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v155: u8 = (if v154 as i32 != 0 {
        0 as u64
    } else {
        v151 as u64
    }) as u8;
    let mut v156: u64 = v152.wrapping_add(v69);
    let mut v157: u64 = prefix_read_sized::<1>(ctx, v156);
    let mut v158: u8 = v157 as u8;
    let mut v159: u8 = v155 ^ v158;
    let mut v160: u8 = v159 ^ 52u8;
    let mut v161: u64 = v160 as u64;
    let mut v162: u64 = v161 << 1 as u64;
    let mut v163: u64 = v162 & (104 as u64);
    let mut v164: u64 = v161
        .wrapping_add(1307565876 as u64);
    let mut v165: u64 = v164.wrapping_sub(v163);
    let mut v166: u64 = v152.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v166, v165);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v169: u64 = v168
        .wrapping_add(3039 as u64);
    let mut v170: u64 = prefix_read_sized::<1>(ctx, v169);
    let mut v171: u8 = v170 as u8;
    let mut v172: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v171 as u64
    } else {
        (v171 as u64)
            << (2 as u64 & 7 as u64)
            | v171 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v173: u8 = v172 ^ 200u8;
    let mut v174: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v175: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v173 as u64
    } else {
        (v173 as u64)
            << (6 as u64 & 7 as u64)
            | v173 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v176: u64 = v105 << 59 as u64;
    let mut v177: u64 = (v176 as i64 >> 63 as u64)
        as u64;
    let mut v178: u8 = v177 as u8;
    let mut v179: u8 = v175 & v178;
    let mut v180: u64 = v174.wrapping_add(v69);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u8 = v181 as u8;
    let mut v183: u8 = v179 ^ v182;
    let mut v184: u8 = v183 ^ 52u8;
    let mut v185: u64 = v184 as u64;
    let mut v186: u64 = v185 << 1 as u64;
    let mut v187: u64 = v186 & (104 as u64);
    let mut v188: u64 = v185
        .wrapping_add(1307565876 as u64);
    let mut v189: u64 = v188.wrapping_sub(v187);
    let mut v190: u64 = v174.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v190, v189);
    let mut v192: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v193: u64 = v192
        .wrapping_add(2508 as u64);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u8 = v194 as u8;
    let mut v196: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v195 as u64
    } else {
        (v195 as u64)
            << (2 as u64 & 7 as u64)
            | v195 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v197: u8 = v196 ^ 200u8;
    let mut v198: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v197 as u64
    } else {
        (v197 as u64)
            << (6 as u64 & 7 as u64)
            | v197 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v199: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v200: u64 = v105 & (32 as u64);
    let mut v201: u8 = ((v200 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v202: u8 = (if v201 as i32 != 0 {
        0 as u64
    } else {
        v198 as u64
    }) as u8;
    let mut v203: u64 = v199.wrapping_add(v69);
    let mut v204: u64 = prefix_read_sized::<1>(ctx, v203);
    let mut v205: u8 = v204 as u8;
    let mut v206: u8 = v202 ^ v205;
    let mut v207: u8 = v206 ^ 52u8;
    let mut v208: u64 = v207 as u64;
    let mut v209: u64 = v208 << 1 as u64;
    let mut v210: u64 = v209 & (104 as u64);
    let mut v211: u64 = v208
        .wrapping_add(1307565876 as u64);
    let mut v212: u64 = v211.wrapping_sub(v210);
    let mut v213: u64 = v7
        .wrapping_add(18446744073709551264 as u64);
    prefix_write_sized::<8>(ctx, v213, v91);
    let mut v215: u64 = v199.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v215, v212);
    let mut v217: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v218: u64 = v217
        .wrapping_add(1977 as u64);
    let mut v219: u64 = prefix_read_sized::<1>(ctx, v218);
    let mut v220: u8 = v219 as u8;
    let mut v221: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v220 as u64
    } else {
        (v220 as u64)
            << (2 as u64 & 7 as u64)
            | v220 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v222: u8 = v221 ^ 200u8;
    let mut v223: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v224: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v222 as u64
    } else {
        (v222 as u64)
            << (6 as u64 & 7 as u64)
            | v222 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v225: u64 = v62 << 57 as u64;
    let mut v226: u64 = (v225 as i64 >> 63 as u64)
        as u64;
    let mut v227: u8 = v226 as u8;
    let mut v228: u8 = v224 & v227;
    let mut v229: u64 = v223.wrapping_add(v69);
    let mut v230: u64 = prefix_read_sized::<1>(ctx, v229);
    let mut v231: u8 = v230 as u8;
    let mut v232: u8 = v228 ^ v231;
    let mut v233: u8 = v232 ^ 52u8;
    let mut v234: u64 = v233 as u64;
    let mut v235: u64 = v234 << 1 as u64;
    let mut v236: u64 = v235 & (104 as u64);
    let mut v237: u64 = v234
        .wrapping_add(1307565876 as u64);
    let mut v238: u64 = v237.wrapping_sub(v236);
    let mut v239: u64 = v223.wrapping_add(v95);
    prefix_write_sized::<4>(ctx, v239, v238);
    let mut v241: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v242: u64 = v241
        .wrapping_add(1446 as u64);
    let mut v243: u64 = prefix_read_sized::<1>(ctx, v242);
    let mut v244: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v245: u64 = prefix_read_sized::<8>(ctx, v244);
    let mut v246: u64 = v245
        .wrapping_add(2443 as u64);
    let mut v247: u64 = prefix_read_sized::<1>(ctx, v246);
    let mut v248: u64 = v247 & (255 as u64);
    let mut v249: u64 = v7
        .wrapping_add(18446744073709550488 as u64);
    prefix_write_sized::<8>(ctx, v249, v248);
    let mut v251: u64 = v13
        .wrapping_add(1161 as u64);
    let mut v252: u64 = prefix_read_sized::<1>(ctx, v251);
    let mut v253: u64 = v252 & (255 as u64);
    let mut v254: u64 = v7
        .wrapping_add(18446744073709550544 as u64);
    prefix_write_sized::<8>(ctx, v254, v253);
    let mut v256: u64 = prefix_read_sized::<8>(ctx, v67);
    let mut v257: u64 = v7
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, v257, v256);
    let mut v259: u64 = v16
        .wrapping_add(1290 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u64 = v260 & (255 as u64);
    let mut v262: u64 = v7
        .wrapping_add(18446744073709550328 as u64);
    prefix_write_sized::<8>(ctx, v262, v261);
    let mut v264: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v265: u64 = prefix_read_sized::<8>(ctx, v264);
    let mut v266: u64 = v265
        .wrapping_add(3892 as u64);
    let mut v267: u64 = prefix_read_sized::<1>(ctx, v266);
    let mut v268: u64 = v267 & (255 as u64);
    let mut v269: u64 = v7
        .wrapping_add(18446744073709550376 as u64);
    prefix_write_sized::<8>(ctx, v269, v268);
    let mut v271: u64 = v265
        .wrapping_add(994 as u64);
    let mut v272: u64 = prefix_read_sized::<1>(ctx, v271);
    let mut v273: u64 = v272 & (255 as u64);
    let mut v274: u64 = v7
        .wrapping_add(18446744073709550696 as u64);
    prefix_write_sized::<8>(ctx, v274, v273);
    let mut v276: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v277: u64 = prefix_read_sized::<8>(ctx, v276);
    let mut v278: u64 = v277
        .wrapping_add(190 as u64);
    let mut v279: u64 = prefix_read_sized::<1>(ctx, v278);
    let mut v280: u64 = v279 & (255 as u64);
    let mut v281: u64 = v7
        .wrapping_add(18446744073709550760 as u64);
    prefix_write_sized::<8>(ctx, v281, v280);
    let mut v283: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v284: u64 = prefix_read_sized::<8>(ctx, v283);
    let mut v285: u64 = v284
        .wrapping_add(1085 as u64);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v285);
    let mut v287: u64 = v286 & (255 as u64);
    let mut v288: u64 = v7
        .wrapping_add(18446744073709550928 as u64);
    prefix_write_sized::<8>(ctx, v288, v287);
    let mut v290: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v291
        .wrapping_add(2132 as u64);
    let mut v293: u64 = prefix_read_sized::<1>(ctx, v292);
    let mut v294: u64 = v293 & (255 as u64);
    let mut v295: u64 = v7
        .wrapping_add(18446744073709550616 as u64);
    prefix_write_sized::<8>(ctx, v295, v294);
    let mut v297: u8 = v243 as u8;
    let mut v298: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v297 as u64
    } else {
        (v297 as u64)
            << (2 as u64 & 7 as u64)
            | v297 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v299: u8 = v298 ^ 200u8;
    let mut v300: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v299 as u64
    } else {
        (v299 as u64)
            << (6 as u64 & 7 as u64)
            | v299 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v301: u8 = v300 ^ 52u8;
    let mut v302: u64 = v62 & (128 as u64);
    let mut v303: u8 = ((v302 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v304: u8 = (if v303 as i32 != 0 {
        52 as u64
    } else {
        v301 as u64
    }) as u8;
    let mut v305: u64 = v256.wrapping_add(v69);
    let mut v306: u64 = prefix_read_sized::<1>(ctx, v305);
    let mut v307: u8 = v306 as u8;
    let mut v308: u8 = v304 ^ v307;
    let mut v309: u64 = v308 as u64;
    let mut v310: u64 = v309 << 1 as u64;
    let mut v311: u64 = v310 & (104 as u64);
    let mut v312: u64 = v309.wrapping_sub(v311);
    let mut v313: u64 = v312
        .wrapping_add(1307565876 as u64);
    let mut v314: u64 = v284
        .wrapping_add(3209 as u64);
    let mut v315: u64 = prefix_read_sized::<1>(ctx, v314);
    let mut v316: u64 = v315 & (255 as u64);
    let mut v317: u64 = v7
        .wrapping_add(18446744073709550600 as u64);
    prefix_write_sized::<8>(ctx, v317, v316);
    let mut v319: u64 = v16
        .wrapping_add(4696 as u64);
    let mut v320: u64 = prefix_read_sized::<1>(ctx, v319);
    let mut v321: u64 = v320 & (255 as u64);
    let mut v322: u64 = v7
        .wrapping_add(18446744073709550560 as u64);
    prefix_write_sized::<8>(ctx, v322, v321);
    let mut v324: u64 = v245
        .wrapping_add(5356 as u64);
    let mut v325: u64 = prefix_read_sized::<1>(ctx, v324);
    let mut v326: u64 = v325 & (255 as u64);
    let mut v327: u64 = v7
        .wrapping_add(18446744073709550768 as u64);
    prefix_write_sized::<8>(ctx, v327, v326);
    let mut v329: u64 = v284
        .wrapping_add(2519 as u64);
    let mut v330: u64 = prefix_read_sized::<1>(ctx, v329);
    let mut v331: u64 = v330 & (255 as u64);
    let mut v332: u64 = v7
        .wrapping_add(18446744073709550912 as u64);
    prefix_write_sized::<8>(ctx, v332, v331);
    let mut v334: u64 = v277
        .wrapping_add(5318 as u64);
    let mut v335: u64 = prefix_read_sized::<1>(ctx, v334);
    let mut v336: u64 = v335 & (255 as u64);
    let mut v337: u64 = v7
        .wrapping_add(18446744073709550640 as u64);
    prefix_write_sized::<8>(ctx, v337, v336);
    let mut v339: u64 = v16
        .wrapping_add(2534 as u64);
    let mut v340: u64 = prefix_read_sized::<1>(ctx, v339);
    let mut v341: u64 = v340 & (255 as u64);
    let mut v342: u64 = v7
        .wrapping_add(18446744073709550728 as u64);
    prefix_write_sized::<8>(ctx, v342, v341);
    let mut v344: u64 = v13
        .wrapping_add(2625 as u64);
    let mut v345: u64 = prefix_read_sized::<1>(ctx, v344);
    let mut v346: u64 = v345 & (255 as u64);
    let mut v347: u64 = v7
        .wrapping_add(18446744073709550736 as u64);
    prefix_write_sized::<8>(ctx, v347, v346);
    let mut v349: u64 = v245
        .wrapping_add(706 as u64);
    let mut v350: u64 = prefix_read_sized::<1>(ctx, v349);
    let mut v351: u64 = v350 & (255 as u64);
    let mut v352: u64 = v7
        .wrapping_add(18446744073709550840 as u64);
    prefix_write_sized::<8>(ctx, v352, v351);
    let mut v354: u64 = v16
        .wrapping_add(1654 as u64);
    let mut v355: u64 = prefix_read_sized::<1>(ctx, v354);
    let mut v356: u64 = v355 & (255 as u64);
    let mut v357: u64 = v7
        .wrapping_add(18446744073709550856 as u64);
    prefix_write_sized::<8>(ctx, v357, v356);
    let mut v359: u64 = v19
        .wrapping_add(4089 as u64);
    let mut v360: u64 = prefix_read_sized::<1>(ctx, v359);
    let mut v361: u64 = v360 & (255 as u64);
    let mut v362: u64 = v7
        .wrapping_add(18446744073709550680 as u64);
    prefix_write_sized::<8>(ctx, v362, v361);
    let mut v364: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v365: u64 = prefix_read_sized::<8>(ctx, v364);
    let mut v366: u64 = v365
        .wrapping_add(5060 as u64);
    let mut v367: u64 = prefix_read_sized::<1>(ctx, v366);
    let mut v368: u64 = v367 & (255 as u64);
    let mut v369: u64 = v7
        .wrapping_add(18446744073709550776 as u64);
    prefix_write_sized::<8>(ctx, v369, v368);
    let mut v371: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v372: u64 = prefix_read_sized::<8>(ctx, v371);
    let mut v373: u64 = v372
        .wrapping_add(5447 as u64);
    let mut v374: u64 = prefix_read_sized::<1>(ctx, v373);
    let mut v375: u64 = v374 & (255 as u64);
    let mut v376: u64 = v7
        .wrapping_add(18446744073709550744 as u64);
    prefix_write_sized::<8>(ctx, v376, v375);
    let mut v378: u64 = v365
        .wrapping_add(1912 as u64);
    let mut v379: u64 = prefix_read_sized::<1>(ctx, v378);
    let mut v380: u64 = v379 & (255 as u64);
    let mut v381: u64 = v7
        .wrapping_add(18446744073709550792 as u64);
    prefix_write_sized::<8>(ctx, v381, v380);
    let mut v383: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v384: u64 = prefix_read_sized::<8>(ctx, v383);
    let mut v385: u64 = v384
        .wrapping_add(5667 as u64);
    let mut v386: u64 = prefix_read_sized::<1>(ctx, v385);
    let mut v387: u64 = v386 & (255 as u64);
    let mut v388: u64 = v7
        .wrapping_add(18446744073709550672 as u64);
    prefix_write_sized::<4>(ctx, v388, v387);
    let mut v390: u64 = v372
        .wrapping_add(3376 as u64);
    let mut v391: u64 = prefix_read_sized::<1>(ctx, v390);
    let mut v392: u64 = v391 & (255 as u64);
    let mut v393: u64 = v7
        .wrapping_add(18446744073709550656 as u64);
    prefix_write_sized::<8>(ctx, v393, v392);
    let mut v395: u64 = v372
        .wrapping_add(5098 as u64);
    let mut v396: u64 = prefix_read_sized::<1>(ctx, v395);
    let mut v397: u64 = v396 & (255 as u64);
    let mut v398: u64 = v7
        .wrapping_add(18446744073709550824 as u64);
    prefix_write_sized::<8>(ctx, v398, v397);
    let mut v400: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v401: u64 = prefix_read_sized::<8>(ctx, v400);
    let mut v402: u64 = v401
        .wrapping_add(395 as u64);
    let mut v403: u64 = prefix_read_sized::<1>(ctx, v402);
    let mut v404: u64 = v403 & (255 as u64);
    let mut v405: u64 = v7
        .wrapping_add(18446744073709550704 as u64);
    prefix_write_sized::<8>(ctx, v405, v404);
    let mut v407: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v408: u64 = prefix_read_sized::<8>(ctx, v407);
    let mut v409: u64 = v408
        .wrapping_add(4180 as u64);
    let mut v410: u64 = prefix_read_sized::<1>(ctx, v409);
    let mut v411: u64 = v410 & (255 as u64);
    let mut v412: u64 = v7
        .wrapping_add(18446744073709550664 as u64);
    prefix_write_sized::<8>(ctx, v412, v411);
    let mut v414: u64 = v277
        .wrapping_add(668 as u64);
    let mut v415: u64 = prefix_read_sized::<1>(ctx, v414);
    let mut v416: u64 = v415 & (255 as u64);
    let mut v417: u64 = v7
        .wrapping_add(18446744073709550888 as u64);
    prefix_write_sized::<8>(ctx, v417, v416);
    let mut v419: u64 = v245
        .wrapping_add(5576 as u64);
    let mut v420: u64 = prefix_read_sized::<1>(ctx, v419);
    let mut v421: u64 = v420 & (255 as u64);
    let mut v422: u64 = v7
        .wrapping_add(18446744073709550952 as u64);
    prefix_write_sized::<8>(ctx, v422, v421);
    let mut v424: u64 = v16
        .wrapping_add(5227 as u64);
    let mut v425: u64 = prefix_read_sized::<1>(ctx, v424);
    let mut v426: u64 = v425 & (255 as u64);
    let mut v427: u64 = v7
        .wrapping_add(18446744073709550800 as u64);
    prefix_write_sized::<8>(ctx, v427, v426);
    let mut v429: u64 = v7
        .wrapping_add(18446744073709551368 as u64);
    let mut v430: u64 = prefix_read_sized::<8>(ctx, v429);
    let mut v431: u64 = v430
        .wrapping_add(2405 as u64);
    let mut v432: u64 = prefix_read_sized::<1>(ctx, v431);
    let mut v433: u64 = v432 & (255 as u64);
    let mut v434: u64 = v7
        .wrapping_add(18446744073709550864 as u64);
    prefix_write_sized::<8>(ctx, v434, v433);
    let mut v436: u64 = v365
        .wrapping_add(2754 as u64);
    let mut v437: u64 = prefix_read_sized::<1>(ctx, v436);
    let mut v438: u64 = v437 & (255 as u64);
    let mut v439: u64 = v7
        .wrapping_add(18446744073709550976 as u64);
    prefix_write_sized::<8>(ctx, v439, v438);
    let mut v441: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    let mut v442: u64 = prefix_read_sized::<8>(ctx, v441);
    let mut v443: u64 = v442
        .wrapping_add(372 as u64);
    let mut v444: u64 = prefix_read_sized::<1>(ctx, v443);
    let mut v445: u64 = v444 & (255 as u64);
    let mut v446: u64 = v7
        .wrapping_add(18446744073709550896 as u64);
    prefix_write_sized::<8>(ctx, v446, v445);
    let mut v448: u64 = v245
        .wrapping_add(2974 as u64);
    let mut v449: u64 = prefix_read_sized::<1>(ctx, v448);
    let mut v450: u64 = v449 & (255 as u64);
    let mut v451: u64 = v7
        .wrapping_add(18446744073709550992 as u64);
    prefix_write_sized::<8>(ctx, v451, v450);
    let mut v453: u64 = v13
        .wrapping_add(3156 as u64);
    let mut v454: u64 = prefix_read_sized::<1>(ctx, v453);
    let mut v455: u64 = v454 & (255 as u64);
    let mut v456: u64 = v7
        .wrapping_add(18446744073709550936 as u64);
    prefix_write_sized::<8>(ctx, v456, v455);
    let mut v458: u64 = v245
        .wrapping_add(4878 as u64);
    let mut v459: u64 = prefix_read_sized::<1>(ctx, v458);
    let mut v460: u64 = v459 & (255 as u64);
    let mut v461: u64 = v7
        .wrapping_add(18446744073709550968 as u64);
    prefix_write_sized::<8>(ctx, v461, v460);
    let mut v463: u64 = v372
        .wrapping_add(4491 as u64);
    let mut v464: u64 = prefix_read_sized::<1>(ctx, v463);
    let mut v465: u64 = v464 & (255 as u64);
    let mut v466: u64 = v7
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<8>(ctx, v466, v465);
    let mut v468: u64 = v401
        .wrapping_add(797 as u64);
    let mut v469: u64 = prefix_read_sized::<1>(ctx, v468);
    let mut v470: u64 = v469 & (255 as u64);
    let mut v471: u64 = v7
        .wrapping_add(18446744073709550960 as u64);
    prefix_write_sized::<8>(ctx, v471, v470);
    let mut v473: u64 = v384
        .wrapping_add(539 as u64);
    let mut v474: u64 = prefix_read_sized::<1>(ctx, v473);
    let mut v475: u64 = v474 & (255 as u64);
    let mut v476: u64 = v7
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<8>(ctx, v476, v475);
    let mut v478: u64 = v241
        .wrapping_add(5902 as u64);
    let mut v479: u64 = prefix_read_sized::<1>(ctx, v478);
    let mut v480: u64 = v479 & (255 as u64);
    let mut v481: u64 = v7
        .wrapping_add(18446744073709550648 as u64);
    prefix_write_sized::<8>(ctx, v481, v480);
    let mut v483: u64 = v372
        .wrapping_add(3816 as u64);
    let mut v484: u64 = prefix_read_sized::<1>(ctx, v483);
    let mut v485: u64 = v484 & (255 as u64);
    let mut v486: u64 = v7
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<8>(ctx, v486, v485);
    let mut v488: u64 = v13
        .wrapping_add(1874 as u64);
    let mut v489: u64 = prefix_read_sized::<1>(ctx, v488);
    let mut v490: u64 = v489 & (255 as u64);
    let mut v491: u64 = v7
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<8>(ctx, v491, v490);
    let mut v493: u64 = v16
        .wrapping_add(615 as u64);
    let mut v494: u64 = prefix_read_sized::<1>(ctx, v493);
    let mut v495: u64 = v494 & (255 as u64);
    let mut v496: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<8>(ctx, v496, v495);
    let mut v498: u64 = v241
        .wrapping_add(2883 as u64);
    let mut v499: u64 = prefix_read_sized::<1>(ctx, v498);
    let mut v500: u64 = v7
        .wrapping_add(18446744073709551376 as u64);
    let mut v501: u64 = prefix_read_sized::<8>(ctx, v500);
    let mut v502: u64 = v501
        .wrapping_add(319 as u64);
    let mut v503: u64 = prefix_read_sized::<1>(ctx, v502);
    let mut v504: u64 = v503 & (255 as u64);
    let mut v505: u64 = v7
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v505, v504);
    let mut v507: u64 = v365
        .wrapping_add(5333 as u64);
    let mut v508: u64 = prefix_read_sized::<1>(ctx, v507);
    let mut v509: u64 = v508 & (255 as u64);
    let mut v510: u64 = v7
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v510, v509);
    let mut v512: u64 = v7
        .wrapping_add(18446744073709551328 as u64);
    let mut v513: u64 = prefix_read_sized::<8>(ctx, v512);
    let mut v514: u64 = v513
        .wrapping_add(2678 as u64);
    let mut v515: u64 = prefix_read_sized::<1>(ctx, v514);
    let mut v516: u64 = v515 & (255 as u64);
    let mut v517: u64 = v7
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v517, v516);
    let mut v519: u64 = v241
        .wrapping_add(1472 as u64);
    let mut v520: u64 = prefix_read_sized::<1>(ctx, v519);
    let mut v521: u64 = v520 & (255 as u64);
    let mut v522: u64 = v7
        .wrapping_add(18446744073709550848 as u64);
    prefix_write_sized::<8>(ctx, v522, v521);
    let mut v524: u64 = v13
        .wrapping_add(5538 as u64);
    let mut v525: u64 = prefix_read_sized::<1>(ctx, v524);
    let mut v526: u64 = v525 & (255 as u64);
    let mut v527: u64 = v7
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v527, v526);
    let mut v529: u64 = v384
        .wrapping_add(1017 as u64);
    let mut v530: u64 = prefix_read_sized::<1>(ctx, v529);
    let mut v531: u64 = v530 & (255 as u64);
    let mut v532: u64 = v7
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v532, v531);
    let mut v534: u64 = v245
        .wrapping_add(4931 as u64);
    let mut v535: u64 = prefix_read_sized::<1>(ctx, v534);
    let mut v536: u64 = v535 & (255 as u64);
    let mut v537: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v537, v536);
    let mut v539: u64 = v241
        .wrapping_add(4309 as u64);
    let mut v540: u64 = prefix_read_sized::<1>(ctx, v539);
    let mut v541: u64 = v540 & (255 as u64);
    let mut v542: u64 = v7
        .wrapping_add(18446744073709550688 as u64);
    prefix_write_sized::<8>(ctx, v542, v541);
    let mut v544: u64 = v408
        .wrapping_add(5136 as u64);
    let mut v545: u64 = prefix_read_sized::<1>(ctx, v544);
    let mut v546: u64 = v545 & (255 as u64);
    let mut v547: u64 = v7
        .wrapping_add(18446744073709550880 as u64);
    prefix_write_sized::<8>(ctx, v547, v546);
    let mut v549: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v550: u64 = prefix_read_sized::<8>(ctx, v549);
    let mut v551: u64 = v550
        .wrapping_add(4567 as u64);
    let mut v552: u64 = prefix_read_sized::<1>(ctx, v551);
    let mut v553: u64 = v552 & (255 as u64);
    let mut v554: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v554, v553);
    let mut v556: u64 = v245
        .wrapping_add(3194 as u64);
    let mut v557: u64 = prefix_read_sized::<1>(ctx, v556);
    let mut v558: u64 = v557 & (255 as u64);
    let mut v559: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v559, v558);
    let mut v561: u64 = v241
        .wrapping_add(1745 as u64);
    let mut v562: u64 = prefix_read_sized::<1>(ctx, v561);
    let mut v563: u64 = v277
        .wrapping_add(3452 as u64);
    let mut v564: u64 = prefix_read_sized::<1>(ctx, v563);
    let mut v565: u64 = v564 & (255 as u64);
    let mut v566: u64 = v7
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<8>(ctx, v566, v565);
    let mut v568: u64 = v372
        .wrapping_add(1146 as u64);
    let mut v569: u64 = prefix_read_sized::<1>(ctx, v568);
    let mut v570: u64 = v569 & (255 as u64);
    let mut v571: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v571, v570);
    let mut v573: u64 = v365
        .wrapping_add(630 as u64);
    let mut v574: u64 = prefix_read_sized::<1>(ctx, v573);
    let mut v575: u64 = v574 & (255 as u64);
    let mut v576: u64 = v7
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, v576, v575);
    let mut v578: u64 = v241
        .wrapping_add(4916 as u64);
    let mut v579: u64 = prefix_read_sized::<1>(ctx, v578);
    let mut v580: u64 = v579 & (255 as u64);
    let mut v581: u64 = v7
        .wrapping_add(18446744073709551000 as u64);
    prefix_write_sized::<8>(ctx, v581, v580);
    let mut v583: u64 = v13
        .wrapping_add(3740 as u64);
    let mut v584: u64 = prefix_read_sized::<1>(ctx, v583);
    let mut v585: u64 = v584 & (255 as u64);
    let mut v586: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v586, v585);
    let mut v588: u64 = v365
        .wrapping_add(3907 as u64);
    let mut v589: u64 = prefix_read_sized::<1>(ctx, v588);
    let mut v590: u64 = v589 & (255 as u64);
    let mut v591: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v591, v590);
    let mut v593: u64 = v13
        .wrapping_add(4423 as u64);
    let mut v594: u64 = prefix_read_sized::<1>(ctx, v593);
    let mut v595: u64 = v594 & (255 as u64);
    let mut v596: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v596, v595);
    let mut v598: u64 = v241
        .wrapping_add(5174 as u64);
    let mut v599: u64 = prefix_read_sized::<1>(ctx, v598);
    let mut v600: u64 = v599 & (255 as u64);
    let mut v601: u64 = v7
        .wrapping_add(18446744073709551024 as u64);
    prefix_write_sized::<8>(ctx, v601, v600);
    let mut v603: u64 = v245
        .wrapping_add(5811 as u64);
    let mut v604: u64 = prefix_read_sized::<1>(ctx, v603);
    let mut v605: u64 = v604 & (255 as u64);
    let mut v606: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v606, v605);
    let mut v608: u64 = prefix_read_sized::<8>(ctx, v264);
    let mut v609: u64 = v608
        .wrapping_add(4165 as u64);
    let mut v610: u64 = prefix_read_sized::<1>(ctx, v609);
    let mut v611: u64 = v610 & (255 as u64);
    let mut v612: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v612, v611);
    let mut v614: u64 = v16
        .wrapping_add(3558 as u64);
    let mut v615: u64 = prefix_read_sized::<1>(ctx, v614);
    let mut v616: u64 = v615 & (255 as u64);
    let mut v617: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v617, v616);
    let mut v619: u64 = v241
        .wrapping_add(152 as u64);
    let mut v620: u64 = prefix_read_sized::<1>(ctx, v619);
    let mut v621: u64 = v620 & (255 as u64);
    let mut v622: u64 = v7
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<8>(ctx, v622, v621);
    let mut v624: u64 = v16
        .wrapping_add(3505 as u64);
    let mut v625: u64 = prefix_read_sized::<1>(ctx, v624);
    let mut v626: u64 = v625 & (255 as u64);
    let mut v627: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v627, v626);
    let mut v629: u64 = v19
        .wrapping_add(3467 as u64);
    let mut v630: u64 = prefix_read_sized::<1>(ctx, v629);
    let mut v631: u64 = v630 & (255 as u64);
    let mut v632: u64 = v7
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v632, v631);
    let mut v634: u64 = v291
        .wrapping_add(979 as u64);
    let mut v635: u64 = prefix_read_sized::<1>(ctx, v634);
    let mut v636: u64 = v635 & (255 as u64);
    let mut v637: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v637, v636);
    let mut v639: u64 = v241
        .wrapping_add(5758 as u64);
    let mut v640: u64 = prefix_read_sized::<1>(ctx, v639);
    let mut v641: u64 = v640 & (255 as u64);
    let mut v642: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v642, v641);
    let mut v644: u64 = v16
        .wrapping_add(3596 as u64);
    let mut v645: u64 = prefix_read_sized::<1>(ctx, v644);
    let mut v646: u64 = v645 & (255 as u64);
    let mut v647: u64 = v7
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v647, v646);
    let mut v649: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v650: u64 = prefix_read_sized::<8>(ctx, v257);
    let mut v651: u64 = v649 << 2 as u64;
    let mut v652: u64 = v650.wrapping_add(v651);
    prefix_write_sized::<4>(ctx, v652, v313);
    let mut v654: u64 = prefix_read_sized::<4>(ctx, v26);
    let mut v655: u64 = v654 & (4294967295 as u64);
    let mut v656: u8 = ((v655 == (919403460 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v657: u64 = v654
        .wrapping_add(1 as u64);
    let mut v658: u64 = v657 & (4294967295 as u64);
    let mut v659: u64 = v562 & (255 as u64);
    let mut v660: u64 = v499 & (255 as u64);
    let mut v661: u64 = (if v656 as i32 != 0 {
        4294967293 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v662: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v663: u64 = prefix_read_sized::<8>(ctx, v662);
    let mut v664: u64 = v656 as u64;
    let mut v665: u64 = v663.wrapping_add(v664);
    let mut v666: u64 = v661.wrapping_add(v663);
    let mut v667: u64 = v666 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v662, v667);
    let mut v669: u64 = v665 << 32 as u64;
    let mut v670: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v671: u64 = (v669 as i64 >> 30 as u64)
        as u64;
    let mut v672: u64 = v671.wrapping_add(v670);
    let mut v673: u64 = prefix_read_sized::<4>(ctx, v672);
    let mut v674: u64 = v673 << 32 as u64;
    let mut v675: u64 = (v674 as i64 >> 32 as u64)
        as u64;
    let mut v676: u64 = p1
        .wrapping_add(2960256 as u64);
    let mut v677: u64 = v675.wrapping_add(v676);
    let mut v678: u8 = ((v677 < v675) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v679: u64 = (18446744073706591359 as u64)
        .wrapping_sub(p1);
    let mut v680: u64 = v679 ^ v675;
    let mut v681: u64 = v677 ^ v675;
    let mut v682: u64 = v681 & v680;
    let mut v683: u8 = ((v677 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v684: u8 = v677 as u8;
    let mut v685: u8 = (v684 as u64 >> 4 as u64)
        as u8;
    let mut v686: u8 = v685 ^ v684;
    let mut v687: u8 = (v686 as u64 >> 2 as u64)
        as u8;
    let mut v688: u8 = v687 ^ v686;
    let mut v689: u8 = (v688 as u64 >> 1 as u64)
        as u8;
    let mut v690: u8 = v689 ^ v688;
    *p0 = v659;
    *v0 = v670;
    *v1 = v676;
    *v2 = v677;
    *v3 = v658;
    *v5 = v241;
    *v6 = v7;
    *v8 = v9;
    *v10 = v245;
    *v11 = v372;
    *v12 = v13;
    *v14 = v660;
    *v15 = v16;
    *v17 = v313;
    *v18 = v19;
    *v20 = v291;
    let mut v707: u8 = v690 << 2 as u64;
    let mut v708: u8 = v707 & 4u8;
    let mut v709: u8 = v678;
    let mut v710: u8 = v708 | v709;
    let mut v711: u8 = v710 ^ 4u8;
    let mut v712: u64 = v711 as u64;
    let mut v713: u64 = (if v683 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v714: u64 = v677 >> 56 as u64;
    let mut v715: u64 = v714 & (128 as u64);
    let mut v716: u64 = v682 >> 52 as u64;
    let mut v717: u64 = v716 & (2048 as u64);
    let mut v718: u64 = v715 | v713;
    let mut v719: u64 = v718 | v717;
    let mut v720: u64 = v719 | v712;
    *v21 = v720;
    *v22 = 2245 as u64;
    let mut v723: u64 = v677.wrapping_sub(p1);
    return v723;
}
