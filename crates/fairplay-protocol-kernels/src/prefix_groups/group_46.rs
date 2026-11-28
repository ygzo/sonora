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
pub(crate) unsafe fn temari_spc_key_setup_2ee930(ctx: *mut super::prefix_context, 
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
    let mut v24: u32 = v23.wrapping_mul(6419u32);
    let mut v25: u32 = v24.wrapping_add(3073357675u32);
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
    let mut v39: u32 = v24.wrapping_add(3065102841u32);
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
    let mut v50: u64 = v2 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (621792192 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v2.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = v0 & (4294967295 as u64);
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
        15 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v61.wrapping_add(v0);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v51 as u64;
    let mut v65: u64 = v0.wrapping_add(v64);
    let mut v66: u64 = v65 << 32 as u64;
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
    *p0 = v63;
    *v60 = v34;
    *v1 = v53;
    *v59 = v72;
    *v58 = v54;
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
    *v56 = v115;
    *v55 = 2245 as u64;
    let mut v118: u64 = v72.wrapping_sub(p1);
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2ee9ad(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v0
        .wrapping_add(4294967292 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v11
        .wrapping_add(18446744073709549008 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37
        .wrapping_add(29065378 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v39);
    let mut v41: u64 = v19
        .wrapping_add(216760723 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v11
        .wrapping_add(18446744073709546376 as u64);
    prefix_write_sized::<8>(ctx, v43, v42);
    let mut v45: u64 = v11
        .wrapping_add(18446744073709549384 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46
        .wrapping_add(237540190 as u64);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v45, v48);
    let mut v50: u64 = v11
        .wrapping_add(18446744073709549096 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(627678552 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v53);
    let mut v55: u64 = v25
        .wrapping_add(775507342 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v11
        .wrapping_add(18446744073709546384 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v11
        .wrapping_add(18446744073709550760 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v60
        .wrapping_add(1301930036 as u64);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v59, v62);
    let mut v64: u64 = v11
        .wrapping_add(18446744073709549104 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v65
        .wrapping_add(1511963745 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v67);
    let mut v69: u64 = v11
        .wrapping_add(18446744073709549264 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(618210229 as u64);
    let mut v72: u64 = v71 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v72);
    let mut v74: u64 = v29
        .wrapping_add(1611201246 as u64);
    let mut v75: u64 = v74 & (4294967295 as u64);
    let mut v76: u64 = v11
        .wrapping_add(18446744073709545432 as u64);
    prefix_write_sized::<8>(ctx, v76, v75);
    let mut v78: u64 = v11
        .wrapping_add(18446744073709549152 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79
        .wrapping_add(1354372137 as u64);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v81);
    let mut v83: u64 = v11
        .wrapping_add(18446744073709549136 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v84
        .wrapping_add(1300630257 as u64);
    let mut v86: u64 = v85 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v83, v86);
    let mut v88: u64 = v11
        .wrapping_add(18446744073709549280 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    let mut v90: u64 = v89
        .wrapping_add(515009668 as u64);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v88, v91);
    let mut v93: u64 = v27
        .wrapping_add(1519282291 as u64);
    let mut v94: u64 = v93 & (4294967295 as u64);
    let mut v95: u64 = v11
        .wrapping_add(18446744073709550640 as u64);
    prefix_write_sized::<8>(ctx, v95, v94);
    let mut v97: u64 = v11
        .wrapping_add(18446744073709549056 as u64);
    let mut v98: u64 = prefix_read_sized::<8>(ctx, v97);
    let mut v99: u64 = v98
        .wrapping_add(1406855817 as u64);
    let mut v100: u64 = v99 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v97, v100);
    let mut v102: u64 = v11
        .wrapping_add(18446744073709549072 as u64);
    let mut v103: u64 = prefix_read_sized::<8>(ctx, v102);
    let mut v104: u64 = v103
        .wrapping_add(1155003871 as u64);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v102, v105);
    let mut v107: u64 = v11
        .wrapping_add(18446744073709549080 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v108
        .wrapping_add(291551534 as u64);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v107, v110);
    let mut v112: u64 = v21
        .wrapping_add(1877605283 as u64);
    let mut v113: u64 = v112 & (4294967295 as u64);
    let mut v114: u64 = v11
        .wrapping_add(18446744073709541416 as u64);
    prefix_write_sized::<8>(ctx, v114, v113);
    let mut v116: u64 = v11
        .wrapping_add(18446744073709549312 as u64);
    let mut v117: u64 = prefix_read_sized::<8>(ctx, v116);
    let mut v118: u64 = v117
        .wrapping_add(1560982492 as u64);
    let mut v119: u64 = v118 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v116, v119);
    let mut v121: u64 = v11
        .wrapping_add(18446744073709550928 as u64);
    let mut v122: u64 = prefix_read_sized::<8>(ctx, v121);
    let mut v123: u64 = v122
        .wrapping_add(666194017 as u64);
    let mut v124: u64 = v123 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v121, v124);
    let mut v126: u64 = v11
        .wrapping_add(18446744073709544200 as u64);
    let mut v127: u64 = prefix_read_sized::<8>(ctx, v126);
    let mut v128: u64 = v127
        .wrapping_add(1074738230 as u64);
    let mut v129: u64 = v128 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v126, v129);
    let mut v131: u64 = v11
        .wrapping_add(18446744073709548784 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v132
        .wrapping_add(987562741 as u64);
    let mut v134: u64 = v133 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v131, v134);
    let mut v136: u64 = v11
        .wrapping_add(18446744073709549344 as u64);
    let mut v137: u64 = prefix_read_sized::<8>(ctx, v136);
    let mut v138: u64 = v137
        .wrapping_add(1081986454 as u64);
    let mut v139: u64 = v138 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v136, v139);
    let mut v141: u64 = v23
        .wrapping_add(1471703957 as u64);
    let mut v142: u64 = v141 & (4294967295 as u64);
    let mut v143: u64 = v11
        .wrapping_add(18446744073709541464 as u64);
    prefix_write_sized::<8>(ctx, v143, v142);
    let mut v145: u64 = v11
        .wrapping_add(18446744073709544208 as u64);
    let mut v146: u64 = prefix_read_sized::<8>(ctx, v145);
    let mut v147: u64 = v146
        .wrapping_add(955103538 as u64);
    let mut v148: u64 = v147 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v145, v148);
    let mut v150: u64 = v11
        .wrapping_add(18446744073709544328 as u64);
    let mut v151: u64 = prefix_read_sized::<8>(ctx, v150);
    let mut v152: u64 = v151
        .wrapping_add(81542847 as u64);
    let mut v153: u64 = v152 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v150, v153);
    let mut v155: u64 = v11
        .wrapping_add(18446744073709550864 as u64);
    let mut v156: u64 = prefix_read_sized::<4>(ctx, v155);
    let mut v157: u64 = v156 & (58130756 as u64);
    prefix_write_sized::<4>(ctx, v155, v157);
    let mut v159: u64 = v11
        .wrapping_add(18446744073709550952 as u64);
    let mut v160: u64 = prefix_read_sized::<4>(ctx, v159);
    let mut v161: u64 = v160 & (433521446 as u64);
    prefix_write_sized::<4>(ctx, v159, v161);
    let mut v163: u64 = v11
        .wrapping_add(18446744073709550896 as u64);
    let mut v164: u64 = prefix_read_sized::<4>(ctx, v163);
    let mut v165: u64 = v164 & (475080380 as u64);
    prefix_write_sized::<4>(ctx, v163, v165);
    let mut v167: u64 = v11
        .wrapping_add(18446744073709550976 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u64 = v168 & (1255357104 as u64);
    prefix_write_sized::<4>(ctx, v167, v169);
    let mut v171: u64 = v11
        .wrapping_add(18446744073709550992 as u64);
    let mut v172: u64 = prefix_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v172 & (1551014684 as u64);
    prefix_write_sized::<4>(ctx, v171, v173);
    let mut v175: u64 = v11
        .wrapping_add(18446744073709550936 as u64);
    let mut v176: u64 = prefix_read_sized::<4>(ctx, v175);
    let mut v177: u64 = v176 & (2603860072 as u64);
    prefix_write_sized::<4>(ctx, v175, v177);
    let mut v179: u64 = v11
        .wrapping_add(18446744073709550968 as u64);
    let mut v180: u64 = prefix_read_sized::<4>(ctx, v179);
    let mut v181: u64 = v180 & (3023927490 as u64);
    prefix_write_sized::<4>(ctx, v179, v181);
    let mut v183: u64 = v11
        .wrapping_add(18446744073709551000 as u64);
    let mut v184: u64 = prefix_read_sized::<4>(ctx, v183);
    let mut v185: u64 = v184 & (1236420458 as u64);
    prefix_write_sized::<4>(ctx, v183, v185);
    let mut v187: u64 = v11
        .wrapping_add(18446744073709550960 as u64);
    let mut v188: u64 = prefix_read_sized::<4>(ctx, v187);
    let mut v189: u64 = v188 & (3222402492 as u64);
    prefix_write_sized::<4>(ctx, v187, v189);
    let mut v191: u64 = v11
        .wrapping_add(18446744073709551024 as u64);
    let mut v192: u64 = prefix_read_sized::<4>(ctx, v191);
    let mut v193: u64 = v192 & (2708744274 as u64);
    prefix_write_sized::<4>(ctx, v191, v193);
    let mut v195: u64 = v11
        .wrapping_add(18446744073709551080 as u64);
    let mut v196: u64 = prefix_read_sized::<4>(ctx, v195);
    let mut v197: u64 = v196 & (2601260514 as u64);
    prefix_write_sized::<4>(ctx, v195, v197);
    let mut v199: u64 = v11
        .wrapping_add(18446744073709551016 as u64);
    let mut v200: u64 = prefix_read_sized::<4>(ctx, v199);
    let mut v201: u64 = v200 & (1030019336 as u64);
    prefix_write_sized::<4>(ctx, v199, v201);
    let mut v203: u64 = v11
        .wrapping_add(18446744073709551056 as u64);
    let mut v204: u64 = prefix_read_sized::<4>(ctx, v203);
    let mut v205: u64 = v204 & (3038564582 as u64);
    prefix_write_sized::<4>(ctx, v203, v205);
    let mut v207: u64 = v11
        .wrapping_add(18446744073709551088 as u64);
    let mut v208: u64 = prefix_read_sized::<4>(ctx, v207);
    let mut v209: u64 = v208 & (2813711634 as u64);
    prefix_write_sized::<4>(ctx, v207, v209);
    let mut v211: u64 = v11
        .wrapping_add(18446744073709551208 as u64);
    let mut v212: u64 = prefix_read_sized::<4>(ctx, v211);
    let mut v213: u64 = v212 & (2310007742 as u64);
    prefix_write_sized::<4>(ctx, v211, v213);
    let mut v215: u64 = v11
        .wrapping_add(18446744073709551184 as u64);
    let mut v216: u64 = prefix_read_sized::<4>(ctx, v215);
    let mut v217: u64 = v216 & (583103068 as u64);
    prefix_write_sized::<4>(ctx, v215, v217);
    let mut v219: u64 = v11
        .wrapping_add(18446744073709551064 as u64);
    let mut v220: u64 = prefix_read_sized::<4>(ctx, v219);
    let mut v221: u64 = v220 & (3755210566 as u64);
    prefix_write_sized::<4>(ctx, v219, v221);
    let mut v223: u64 = v11
        .wrapping_add(18446744073709551104 as u64);
    let mut v224: u64 = prefix_read_sized::<4>(ctx, v223);
    let mut v225: u64 = v224 & (3121964984 as u64);
    prefix_write_sized::<4>(ctx, v223, v225);
    let mut v227: u64 = v11
        .wrapping_add(18446744073709551048 as u64);
    let mut v228: u64 = prefix_read_sized::<4>(ctx, v227);
    let mut v229: u64 = v228 & (1332388034 as u64);
    prefix_write_sized::<4>(ctx, v227, v229);
    let mut v231: u64 = v11
        .wrapping_add(18446744073709551040 as u64);
    let mut v232: u64 = prefix_read_sized::<4>(ctx, v231);
    let mut v233: u64 = v232 & (2149476460 as u64);
    prefix_write_sized::<4>(ctx, v231, v233);
    let mut v235: u64 = v11
        .wrapping_add(18446744073709551176 as u64);
    let mut v236: u64 = prefix_read_sized::<4>(ctx, v235);
    let mut v237: u64 = v236 & (1975125482 as u64);
    prefix_write_sized::<4>(ctx, v235, v237);
    let mut v239: u64 = v11
        .wrapping_add(18446744073709551168 as u64);
    let mut v240: u64 = prefix_read_sized::<4>(ctx, v239);
    let mut v241: u64 = v240 & (2163972908 as u64);
    prefix_write_sized::<4>(ctx, v239, v241);
    let mut v243: u64 = v11
        .wrapping_add(18446744073709550576 as u64);
    let mut v244: u64 = prefix_read_sized::<4>(ctx, v243);
    let mut v245: u64 = v244 & (2943407914 as u64);
    prefix_write_sized::<4>(ctx, v243, v245);
    let mut v247: u64 = v11
        .wrapping_add(18446744073709551232 as u64);
    let mut v248: u64 = prefix_read_sized::<4>(ctx, v247);
    let mut v249: u64 = v248 & (1910207076 as u64);
    prefix_write_sized::<4>(ctx, v247, v249);
    let mut v251: u64 = v11
        .wrapping_add(18446744073709551200 as u64);
    let mut v252: u64 = prefix_read_sized::<4>(ctx, v251);
    let mut v253: u64 = v252 & (163085694 as u64);
    prefix_write_sized::<4>(ctx, v251, v253);
    let mut v255: u64 = v0 << 32 as u64;
    let mut v256: u64 = (v255 as i64 >> 30 as u64)
        as u64;
    let mut v257: u64 = v17.wrapping_add(v256);
    let mut v258: u64 = prefix_read_sized::<4>(ctx, v257);
    let mut v259: u64 = v258 << 32 as u64;
    let mut v260: u64 = (v259 as i64 >> 32 as u64)
        as u64;
    let mut v261: u64 = p1
        .wrapping_add(3074477 as u64);
    let mut v262: u64 = v260.wrapping_add(v261);
    let mut v263: u8 = ((v262 < v261) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v264: u64 = (18446744073706477138 as u64)
        .wrapping_sub(p1);
    let mut v265: u64 = v264 ^ v260;
    let mut v266: u64 = v262 ^ v261;
    let mut v267: u64 = v266 & v265;
    let mut v268: u8 = ((v262 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v269: u8 = v262 as u8;
    let mut v270: u8 = (v269 as u64 >> 4 as u64)
        as u8;
    let mut v271: u8 = v270 ^ v269;
    let mut v272: u8 = (v271 as u64 >> 2 as u64)
        as u8;
    let mut v273: u8 = v272 ^ v271;
    let mut v274: u8 = (v273 as u64 >> 1 as u64)
        as u8;
    let mut v275: u8 = v274 ^ v273;
    let mut v276: u64 = v262.wrapping_sub(p1);
    *p0 = v260;
    *v1 = v2;
    *v3 = v262;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v42;
    *v20 = v113;
    *v22 = v142;
    *v24 = v56;
    *v26 = 306596434 as u64;
    *v28 = 2859588109 as u64;
    let mut v293: u8 = v275 << 2 as u64;
    let mut v294: u8 = v293 & 4u8;
    let mut v295: u8 = v263;
    let mut v296: u8 = v294 | v295;
    let mut v297: u8 = v296 ^ 4u8;
    let mut v298: u64 = v297 as u64;
    let mut v299: u64 = (if v268 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v300: u64 = v262 >> 56 as u64;
    let mut v301: u64 = v300 & (128 as u64);
    let mut v302: u64 = v267 >> 52 as u64;
    let mut v303: u64 = v302 & (2048 as u64);
    let mut v304: u64 = v301 | v299;
    let mut v305: u64 = v304 | v303;
    let mut v306: u64 = v305 | v298;
    *v30 = v306;
    *v31 = 2245 as u64;
    return v276;
}
pub(crate) unsafe fn temari_spc_key_setup_2eecb0(ctx: *mut super::prefix_context, 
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: u64 = *v4;
    let mut v6: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v5 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(3224491338u32);
    let mut v11: u64 = v10 as u64;
    let mut v12: u64 = v7.wrapping_mul(v11);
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
    let mut v24: u32 = v23 ^ 2547636173u32;
    let mut v25: u32 = v23 << 1 as u64;
    let mut v26: u32 = v25 ^ 100u32;
    let mut v27: u32 = v26.wrapping_add(v24);
    let mut v28: u32 = v27.wrapping_mul(6419u32);
    let mut v29: u32 = v28.wrapping_add(1965133625u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v30
        .wrapping_mul(125400505 as u64);
    let mut v32: u64 = v31 >> 40 as u64;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33.wrapping_mul(4294958528u32);
    let mut v35: u64 = v1
        .wrapping_add(18446744073709551336 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(463 as u64);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u64 = v38 & (255 as u64);
    let mut v40: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u32 = v34.wrapping_add(v29);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v43 << 2 as u64;
    let mut v49: u64 = v48.wrapping_add(v45);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u32 = v50 as u32;
    let mut v52: u32 = v51 & 255u32;
    let mut v53: u32 = (v51 as u64 >> 8 as u64)
        as u32;
    let mut v54: u32 = v53 & 255u32;
    let mut v55: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(3983 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u32 = (v51 as u64 >> 16 as u64)
        as u32;
    let mut v60: u32 = v59 & 255u32;
    let mut v61: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(5682 as u64);
    let mut v64: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v65: u32 = v60 ^ 156u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v66 & 288u32;
    let mut v68: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(3505 as u64);
    let mut v71: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v72: u64 = v71 & (255 as u64);
    let mut v73: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u32 = v65.wrapping_add(2744540048u32);
    let mut v76: u32 = v75.wrapping_sub(v67);
    let mut v77: u32 = v76 ^ 542925954u32;
    let mut v78: u64 = v69
        .wrapping_add(3763 as u64);
    let mut v79: u64 = prefix_read_sized::<1>(ctx, v78);
    let mut v80: u64 = v79 & (255 as u64);
    let mut v81: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v81, v80);
    let mut v83: u32 = v77 << 1 as u64;
    let mut v84: u32 = v83 & 100670792u32;
    let mut v85: u32 = v77.wrapping_add(3341930148u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v52 ^ 248u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 480u32;
    let mut v90: u32 = v87.wrapping_add(922712048u32);
    let mut v91: u32 = v90.wrapping_sub(v89);
    let mut v92: u32 = v91 ^ 106900792u32;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 1631620990u32;
    let mut v95: u32 = v54 ^ 229u32;
    let mut v96: u32 = v92.wrapping_add(816727999u32);
    let mut v97: u32 = v96.wrapping_sub(v94);
    let mut v98: u32 = v95 << 1 as u64;
    let mut v99: u32 = v98 & 242u32;
    let mut v100: u32 = v86 ^ 1157362117u32;
    let mut v101: u32 = v95.wrapping_add(1380976761u32);
    let mut v102: u32 = v101.wrapping_sub(v99);
    let mut v103: u32 = v102 ^ 273877339u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v100.wrapping_mul(5621u32);
    let mut v106: u32 = v104 & 67374484u32;
    let mut v107: u32 = v103.wrapping_add(64153290u32);
    let mut v108: u32 = v107.wrapping_sub(v106);
    let mut v109: u32 = v100.wrapping_mul(11242u32);
    let mut v110: u32 = v108 ^ 1104275410u32;
    let mut v111: u32 = v110.wrapping_mul(5621u32);
    let mut v112: u32 = v111 ^ 4143962463u32;
    let mut v113: u32 = v105 ^ 4271497183u32;
    let mut v114: u32 = v110.wrapping_mul(11242u32);
    let mut v115: u32 = v114 & 1845473982u32;
    let mut v116: u32 = v115.wrapping_add(183033291u32);
    let mut v117: u32 = v116.wrapping_add(v112);
    let mut v118: u32 = (v51 as u64 >> 24 as u64)
        as u32;
    let mut v119: u32 = v118 ^ 77u32;
    let mut v120: u32 = v119.wrapping_mul(5621u32);
    let mut v121: u32 = v120 ^ 2085707575u32;
    let mut v122: u32 = v119.wrapping_mul(11242u32);
    let mut v123: u32 = v109 & 2100543422u32;
    let mut v124: u32 = v122 & 2276974u32;
    let mut v125: u32 = v124.wrapping_add(2241288179u32);
    let mut v126: u32 = v125.wrapping_add(v121);
    let mut v127: u64 = v126 as u64;
    let mut v128: u64 = v7.wrapping_mul(v127);
    let mut v129: u32 = v97 ^ 925115u32;
    let mut v130: u64 = v128 >> 44 as u64;
    let mut v131: u32 = v130 as u32;
    let mut v132: u32 = v131.wrapping_mul(4294961144u32);
    let mut v133: u32 = v132.wrapping_add(v126);
    let mut v134: u64 = v133 as u64;
    let mut v135: u32 = v129.wrapping_mul(5621u32);
    let mut v136: u32 = v135 ^ 1834741463u32;
    let mut v137: u32 = v129.wrapping_mul(11242u32);
    let mut v138: u32 = v137 & 1521999278u32;
    let mut v139: u32 = v138.wrapping_add(2492254291u32);
    let mut v140: u32 = v139.wrapping_add(v136);
    let mut v141: u32 = v113.wrapping_add(55498571u32);
    let mut v142: u32 = v141.wrapping_add(v123);
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = v7.wrapping_mul(v143);
    let mut v145: u64 = v144 >> 44 as u64;
    let mut v146: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v147: u64 = prefix_read_sized::<8>(ctx, v146);
    let mut v148: u64 = v147
        .wrapping_add(1108 as u64);
    let mut v149: u64 = prefix_read_sized::<1>(ctx, v148);
    let mut v150: u64 = v149 & (255 as u64);
    let mut v151: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v151, v150);
    let mut v153: u32 = v145 as u32;
    let mut v154: u32 = v153.wrapping_mul(4294961144u32);
    let mut v155: u32 = v154.wrapping_add(v142);
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = v117 as u64;
    let mut v158: u64 = v7.wrapping_mul(v157);
    let mut v159: u64 = v158 >> 44 as u64;
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160.wrapping_mul(4294961144u32);
    let mut v162: u64 = v19.wrapping_add(v134);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v164 & 255u32;
    let mut v166: u32 = v165 ^ 50u32;
    let mut v167: u32 = v161.wrapping_add(v117);
    let mut v168: u64 = v167 as u64;
    let mut v169: u32 = v166 << 1 as u64;
    let mut v170: u32 = v169 & 390u32;
    let mut v171: u32 = v166.wrapping_sub(v170);
    let mut v172: u64 = v140 as u64;
    let mut v173: u64 = v7.wrapping_mul(v172);
    let mut v174: u64 = v173 >> 44 as u64;
    let mut v175: u32 = v174 as u32;
    let mut v176: u32 = v175.wrapping_mul(4294961144u32);
    let mut v177: u64 = v19.wrapping_add(v156);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v177);
    let mut v179: u32 = v178 as u32;
    let mut v180: u32 = v179 & 255u32;
    let mut v181: u32 = v176.wrapping_add(v140);
    let mut v182: u64 = v181 as u64;
    let mut v183: u32 = v171 << 16 as u64;
    let mut v184: u32 = v180 ^ 50u32;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u64 = v19.wrapping_add(v182);
    let mut v187: u64 = prefix_read_sized::<1>(ctx, v186);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = v188 & 255u32;
    let mut v190: u32 = v185 & 32u32;
    let mut v191: u32 = v184.wrapping_sub(v190);
    let mut v192: u32 = v191 << 8 as u64;
    let mut v193: u64 = v19.wrapping_add(v168);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 & 255u32;
    let mut v197: u32 = v183.wrapping_add(1824718848u32);
    let mut v198: u32 = v197 ^ 1824718848u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 528744448u32;
    let mut v201: u32 = v192.wrapping_add(1399394304u32);
    let mut v202: u32 = v201 ^ 1399394304u32;
    let mut v203: u32 = v198.wrapping_add(1338156752u32);
    let mut v204: u32 = v203.wrapping_sub(v200);
    let mut v205: u32 = v202 << 1 as u64;
    let mut v206: u32 = v205 & 918691840u32;
    let mut v207: u64 = v56
        .wrapping_add(4400 as u64);
    let mut v208: u64 = prefix_read_sized::<1>(ctx, v207);
    let mut v209: u32 = v202.wrapping_add(459346054u32);
    let mut v210: u32 = v209.wrapping_sub(v206);
    let mut v211: u32 = v204 ^ 1338156752u32;
    let mut v212: u32 = v210 ^ 459346054u32;
    let mut v213: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v214: u64 = prefix_read_sized::<8>(ctx, v213);
    let mut v215: u64 = v214
        .wrapping_add(228 as u64);
    let mut v216: u64 = prefix_read_sized::<1>(ctx, v215);
    let mut v217: u32 = v212 | v211;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 1240530566u32;
    let mut v220: u32 = v217.wrapping_add(620265283u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u32 = v196 ^ 50u32;
    let mut v223: u32 = v189 ^ 50u32;
    let mut v224: u32 = v222 << 1 as u64;
    let mut v225: u32 = v224 & 232u32;
    let mut v226: u32 = v222.wrapping_add(7894132u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u32 = v189 << 1 as u64;
    let mut v229: u32 = v228 & 264u32;
    let mut v230: u32 = v221 ^ 620265283u32;
    let mut v231: u32 = v227 ^ 7894132u32;
    let mut v232: u32 = v230 | v231;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 11723742u32;
    let mut v235: u32 = v223.wrapping_add(2096160644u32);
    let mut v236: u32 = v235.wrapping_sub(v229);
    let mut v237: u32 = v232.wrapping_sub(v234);
    let mut v238: u32 = v237 << 8 as u64;
    let mut v239: u32 = v238.wrapping_add(3648122624u32);
    let mut v240: u32 = v239 ^ 3648122624u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 541666816u32;
    let mut v243: u32 = v240.wrapping_add(270833655u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u32 = v244 ^ 270833655u32;
    let mut v246: u32 = v236 ^ 2096160644u32;
    let mut v247: u32 = v245 | v246;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 2615131752u32;
    let mut v250: u32 = v8.wrapping_mul(6419u32);
    let mut v251: u32 = v247.wrapping_add(1307565876u32);
    let mut v252: u32 = v251.wrapping_sub(v249);
    let mut v253: u64 = v252 as u64;
    let mut v254: u32 = v250.wrapping_add(3383695016u32);
    let mut v255: u64 = v254 as u64;
    let mut v256: u64 = v255
        .wrapping_mul(125400505 as u64);
    let mut v257: u64 = v256 >> 40 as u64;
    let mut v258: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v259: u64 = prefix_read_sized::<8>(ctx, v258);
    let mut v260: u64 = v259
        .wrapping_add(759 as u64);
    let mut v261: u64 = prefix_read_sized::<1>(ctx, v260);
    let mut v262: u32 = v257 as u32;
    let mut v263: u32 = v262.wrapping_mul(4294958528u32);
    let mut v264: u32 = v263.wrapping_add(v254);
    let mut v265: u64 = v264 as u64;
    let mut v266: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v267: u64 = prefix_read_sized::<8>(ctx, v266);
    let mut v268: u64 = v267
        .wrapping_add(4931 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v271: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v272: u64 = v271
        .wrapping_add(4916 as u64);
    let mut v273: u64 = prefix_read_sized::<1>(ctx, v272);
    let mut v274: u64 = v1
        .wrapping_add(18446744073709551368 as u64);
    let mut v275: u64 = prefix_read_sized::<8>(ctx, v274);
    let mut v276: u64 = v275
        .wrapping_add(2405 as u64);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v279: u64 = v265 << 2 as u64;
    let mut v280: u64 = v278.wrapping_add(v279);
    prefix_write_sized::<4>(ctx, v280, v253);
    let mut v282: u64 = v5 & (4294967295 as u64);
    let mut v283: u8 = ((v282 == (306596689 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v284: u64 = v5.wrapping_add(1 as u64);
    let mut v285: u64 = v284 & (4294967295 as u64);
    let mut v286: u64 = v277 & (255 as u64);
    let mut v287: u64 = v273 & (255 as u64);
    let mut v288: u64 = v269 & (255 as u64);
    let mut v289: u64 = v261 & (255 as u64);
    let mut v290: u64 = v216 & (255 as u64);
    let mut v291: u64 = v208 & (255 as u64);
    let mut v292: u64 = v64 & (255 as u64);
    let mut v293: u64 = v58 & (255 as u64);
    let mut v294: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v295: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v296: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v297: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v298: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v299: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v300: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v301: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v302: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v303: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v304: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v305: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v306: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v307: u64 = (if v283 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v308: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v309: u64 = prefix_read_sized::<8>(ctx, v308);
    let mut v310: u64 = v283 as u64;
    let mut v311: u64 = v309.wrapping_add(v310);
    let mut v312: u64 = v309.wrapping_add(v307);
    let mut v313: u64 = v312 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v308, v313);
    let mut v315: u64 = v311 << 32 as u64;
    let mut v316: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v317: u64 = (v315 as i64 >> 30 as u64)
        as u64;
    let mut v318: u64 = v316.wrapping_add(v317);
    let mut v319: u64 = prefix_read_sized::<4>(ctx, v318);
    let mut v320: u64 = v319 << 32 as u64;
    let mut v321: u64 = (v320 as i64 >> 32 as u64)
        as u64;
    let mut v322: u64 = p1
        .wrapping_add(3075248 as u64);
    let mut v323: u64 = v321.wrapping_add(v322);
    let mut v324: u8 = ((v323 < v321) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v325: u64 = (18446744073706476367 as u64)
        .wrapping_sub(p1);
    let mut v326: u64 = v325 ^ v321;
    let mut v327: u64 = v323 ^ v321;
    let mut v328: u64 = v327 & v326;
    let mut v329: u8 = ((v323 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v330: u8 = v323 as u8;
    let mut v331: u8 = (v330 as u64 >> 4 as u64)
        as u8;
    let mut v332: u8 = v331 ^ v330;
    let mut v333: u8 = (v332 as u64 >> 2 as u64)
        as u8;
    let mut v334: u8 = v333 ^ v332;
    let mut v335: u8 = (v334 as u64 >> 1 as u64)
        as u8;
    let mut v336: u8 = v335 ^ v334;
    *p0 = v323;
    *v306 = v289;
    *v305 = v322;
    *v304 = v287;
    *v303 = v313;
    *v302 = v259;
    *v0 = v1;
    *v2 = v3;
    *v301 = v291;
    *v300 = v293;
    *v299 = v286;
    *v298 = v292;
    *v297 = v290;
    *v296 = v288;
    *v4 = v285;
    *v6 = v7;
    let mut v353: u8 = v336 << 2 as u64;
    let mut v354: u8 = v353 & 4u8;
    let mut v355: u8 = v324;
    let mut v356: u8 = v354 | v355;
    let mut v357: u8 = v356 ^ 4u8;
    let mut v358: u64 = v357 as u64;
    let mut v359: u64 = (if v329 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v360: u64 = v323 >> 56 as u64;
    let mut v361: u64 = v360 & (128 as u64);
    let mut v362: u64 = v328 >> 52 as u64;
    let mut v363: u64 = v362 & (2048 as u64);
    let mut v364: u64 = v361 | v359;
    let mut v365: u64 = v364 | v363;
    let mut v366: u64 = v365 | v358;
    *v295 = v366;
    *v294 = 2245 as u64;
    let mut v369: u64 = v323.wrapping_sub(p1);
    return v369;
}
