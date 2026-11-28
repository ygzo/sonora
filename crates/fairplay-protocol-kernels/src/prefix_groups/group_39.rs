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
pub(crate) unsafe fn temari_spc_key_setup_2e2240(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(2031213644u32);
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
    let mut v39: u32 = v24.wrapping_add(2004870068u32);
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
    let mut v51: u8 = ((v50 == (577793797 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v2.wrapping_add(1 as u64);
    let mut v53: u64 = v24 as u64;
    let mut v54: u64 = v52 & (4294967295 as u64);
    let mut v55: u64 = v0 & (4294967295 as u64);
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: u64 = (if v51 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v0);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v51 as u64;
    let mut v66: u64 = v0.wrapping_add(v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v10);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v12);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v12 ^ v72;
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
    *p0 = v64;
    *v61 = v38;
    *v60 = v73;
    *v1 = v54;
    *v59 = v53;
    *v58 = v55;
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
    *v57 = v116;
    *v56 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2e22b7(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v0
        .wrapping_add(4294967289 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v22
        .wrapping_add(115745071 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709547032 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v18
        .wrapping_add(341827824 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709547040 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709549584 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(517200453 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v42);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709549688 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1446134874 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v47);
    let mut v49: u64 = v20
        .wrapping_add(1953098801 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v8
        .wrapping_add(18446744073709547072 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709549704 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v54
        .wrapping_add(421548348 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v53, v56);
    let mut v58: u64 = v8
        .wrapping_add(18446744073709549408 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v59
        .wrapping_add(199321782 as u64);
    let mut v61: u64 = v60 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v61);
    let mut v63: u64 = v8
        .wrapping_add(18446744073709549288 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(2117924101 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v66);
    let mut v68: u64 = v8
        .wrapping_add(18446744073709549400 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(2008697355 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v71);
    let mut v73: u64 = v8
        .wrapping_add(18446744073709549720 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74
        .wrapping_add(1564208601 as u64);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v76);
    let mut v78: u64 = v8
        .wrapping_add(18446744073709549664 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79
        .wrapping_add(1463168171 as u64);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v81);
    let mut v83: u64 = v8
        .wrapping_add(18446744073709549392 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u64 = v84
        .wrapping_add(1642143423 as u64);
    let mut v86: u64 = v85 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v83, v86);
    let mut v88: u64 = v8
        .wrapping_add(18446744073709549576 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    let mut v90: u64 = v89
        .wrapping_add(135480184 as u64);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v88, v91);
    let mut v93: u64 = v8
        .wrapping_add(18446744073709546256 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v94
        .wrapping_add(170463291 as u64);
    let mut v96: u64 = v95 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v93, v96);
    let mut v98: u64 = v8
        .wrapping_add(18446744073709546328 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v99
        .wrapping_add(1941165763 as u64);
    let mut v101: u64 = v100 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v101);
    let mut v103: u32 = v12 as u32;
    let mut v104: u32 = v103 & 3723767808u32;
    let mut v105: u64 = v12 & (3723767808 as u64);
    let mut v106: u64 = v8
        .wrapping_add(18446744073709551352 as u64);
    let mut v107: u64 = prefix_read_sized::<8>(ctx, v106);
    let mut v108: u32 = v107 as u32;
    let mut v109: u64 = v8
        .wrapping_add(18446744073709551088 as u64);
    let mut v110: u64 = prefix_read_sized::<4>(ctx, v109);
    let mut v111: u32 = v110 as u32;
    let mut v112: u32 = v111 ^ 433277024u32;
    let mut v113: u64 = v112 as u64;
    let mut v114: u64 = v8
        .wrapping_add(18446744073709545280 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v115 & (4294967295 as u64);
    let mut v117: u64 = v116 ^ (4 as u64);
    prefix_write_sized::<4>(ctx, v114, v117);
    let mut v119: u64 = v24
        .wrapping_add(1385733050 as u64);
    let mut v120: u64 = v119 & (4294967295 as u64);
    let mut v121: u64 = v8
        .wrapping_add(18446744073709541176 as u64);
    prefix_write_sized::<8>(ctx, v121, v120);
    let mut v123: u64 = v8
        .wrapping_add(18446744073709547088 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u64 = v124
        .wrapping_add(640345910 as u64);
    let mut v126: u64 = v125 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v123, v126);
    let mut v128: u64 = v8
        .wrapping_add(18446744073709546216 as u64);
    let mut v129: u64 = prefix_read_sized::<8>(ctx, v128);
    let mut v130: u64 = v129
        .wrapping_add(1258388936 as u64);
    let mut v131: u64 = v130 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v128, v131);
    let mut v133: u64 = v26
        .wrapping_add(1428293540 as u64);
    let mut v134: u64 = v133 & (4294967295 as u64);
    let mut v135: u64 = v8
        .wrapping_add(18446744073709541352 as u64);
    prefix_write_sized::<8>(ctx, v135, v134);
    let mut v137: u64 = v8
        .wrapping_add(18446744073709551208 as u64);
    let mut v138: u64 = prefix_read_sized::<4>(ctx, v137);
    let mut v139: u64 = v138 & (231490142 as u64);
    prefix_write_sized::<4>(ctx, v137, v139);
    let mut v141: u64 = v8
        .wrapping_add(18446744073709551184 as u64);
    let mut v142: u64 = prefix_read_sized::<4>(ctx, v141);
    let mut v143: u64 = v142 & (683655648 as u64);
    prefix_write_sized::<4>(ctx, v141, v143);
    let mut v145: u64 = v8
        .wrapping_add(18446744073709551064 as u64);
    let mut v146: u64 = prefix_read_sized::<4>(ctx, v145);
    let mut v147: u64 = v146 & (1034400906 as u64);
    prefix_write_sized::<4>(ctx, v145, v147);
    let mut v149: u64 = v8
        .wrapping_add(18446744073709551104 as u64);
    let mut v150: u64 = prefix_read_sized::<4>(ctx, v149);
    let mut v151: u64 = v150 & (2892269748 as u64);
    prefix_write_sized::<4>(ctx, v149, v151);
    let mut v153: u64 = v8
        .wrapping_add(18446744073709551048 as u64);
    let mut v154: u64 = prefix_read_sized::<4>(ctx, v153);
    let mut v155: u64 = v154 & (3906197602 as u64);
    prefix_write_sized::<4>(ctx, v153, v155);
    let mut v157: u64 = v8
        .wrapping_add(18446744073709550944 as u64);
    let mut v158: u64 = prefix_read_sized::<4>(ctx, v157);
    let mut v159: u64 = v158 & (843096696 as u64);
    prefix_write_sized::<4>(ctx, v157, v159);
    let mut v161: u64 = v8
        .wrapping_add(18446744073709550920 as u64);
    let mut v162: u64 = prefix_read_sized::<4>(ctx, v161);
    let mut v163: u64 = v162 & (398643564 as u64);
    prefix_write_sized::<4>(ctx, v161, v163);
    let mut v165: u64 = v8
        .wrapping_add(18446744073709551040 as u64);
    let mut v166: u64 = prefix_read_sized::<4>(ctx, v165);
    let mut v167: u64 = v166 & (4235848202 as u64);
    prefix_write_sized::<4>(ctx, v165, v167);
    let mut v169: u64 = v8
        .wrapping_add(18446744073709551176 as u64);
    let mut v170: u64 = prefix_read_sized::<4>(ctx, v169);
    let mut v171: u64 = v170 & (4017394710 as u64);
    prefix_write_sized::<4>(ctx, v169, v171);
    let mut v173: u64 = v8
        .wrapping_add(18446744073709551168 as u64);
    let mut v174: u64 = prefix_read_sized::<4>(ctx, v173);
    let mut v175: u64 = v174 & (3128417202 as u64);
    prefix_write_sized::<4>(ctx, v173, v175);
    let mut v177: u64 = v8
        .wrapping_add(18446744073709550576 as u64);
    let mut v178: u64 = prefix_read_sized::<4>(ctx, v177);
    let mut v179: u64 = v178 & (2926336342 as u64);
    prefix_write_sized::<4>(ctx, v177, v179);
    let mut v181: u64 = v8
        .wrapping_add(18446744073709551232 as u64);
    let mut v182: u64 = prefix_read_sized::<4>(ctx, v181);
    let mut v183: u64 = v182 & (3284286846 as u64);
    prefix_write_sized::<4>(ctx, v181, v183);
    let mut v185: u64 = v8
        .wrapping_add(18446744073709551200 as u64);
    let mut v186: u64 = prefix_read_sized::<4>(ctx, v185);
    let mut v187: u64 = v186 & (270960368 as u64);
    prefix_write_sized::<4>(ctx, v185, v187);
    let mut v189: u64 = v8
        .wrapping_add(18446744073709551224 as u64);
    let mut v190: u64 = prefix_read_sized::<4>(ctx, v189);
    let mut v191: u64 = v190 & (340926582 as u64);
    prefix_write_sized::<4>(ctx, v189, v191);
    let mut v193: u64 = v8
        .wrapping_add(18446744073709551192 as u64);
    let mut v194: u64 = prefix_read_sized::<4>(ctx, v193);
    let mut v195: u64 = v194 & (3882331526 as u64);
    prefix_write_sized::<4>(ctx, v193, v195);
    let mut v197: u32 = v108.wrapping_sub(v104);
    let mut v198: u32 = v197.wrapping_add(1861884138u32);
    let mut v199: u32 = v198 ^ 1861884136u32;
    let mut v200: u32 = v199 | v112;
    let mut v201: u64 = v200 as u64;
    prefix_write_sized::<8>(ctx, v106, v201);
    let mut v203: u64 = v8
        .wrapping_add(18446744073709551072 as u64);
    let mut v204: u64 = prefix_read_sized::<4>(ctx, v203);
    let mut v205: u64 = v204 & (2771466100 as u64);
    prefix_write_sized::<4>(ctx, v203, v205);
    let mut v207: u64 = v8
        .wrapping_add(18446744073709551272 as u64);
    let mut v208: u64 = prefix_read_sized::<4>(ctx, v207);
    let mut v209: u64 = v208 & (1280691820 as u64);
    prefix_write_sized::<4>(ctx, v207, v209);
    let mut v211: u64 = v8
        .wrapping_add(18446744073709551248 as u64);
    let mut v212: u64 = prefix_read_sized::<4>(ctx, v211);
    let mut v213: u64 = v212 & (2516777872 as u64);
    prefix_write_sized::<4>(ctx, v211, v213);
    let mut v215: u64 = v8
        .wrapping_add(18446744073709551256 as u64);
    let mut v216: u64 = prefix_read_sized::<4>(ctx, v215);
    let mut v217: u64 = v216 & (2856587080 as u64);
    prefix_write_sized::<4>(ctx, v215, v217);
    let mut v219: u64 = v0 << 32 as u64;
    let mut v220: u64 = (v219 as i64 >> 30 as u64)
        as u64;
    let mut v221: u64 = v14.wrapping_add(v220);
    let mut v222: u64 = prefix_read_sized::<4>(ctx, v221);
    let mut v223: u64 = v222 << 32 as u64;
    let mut v224: u64 = (v223 as i64 >> 32 as u64)
        as u64;
    let mut v225: u64 = p1
        .wrapping_add(3023543 as u64);
    let mut v226: u64 = v224.wrapping_add(v225);
    let mut v227: u8 = ((v226 < v225) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v228: u64 = (18446744073706528072 as u64)
        .wrapping_sub(p1);
    let mut v229: u64 = v228 ^ v224;
    let mut v230: u64 = v226 ^ v225;
    let mut v231: u64 = v230 & v229;
    let mut v232: u8 = ((v226 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v233: u8 = v226 as u8;
    let mut v234: u8 = (v233 as u64 >> 4 as u64)
        as u8;
    let mut v235: u8 = v234 ^ v233;
    let mut v236: u8 = (v235 as u64 >> 2 as u64)
        as u8;
    let mut v237: u8 = v236 ^ v235;
    let mut v238: u8 = (v237 as u64 >> 1 as u64)
        as u8;
    let mut v239: u8 = v238 ^ v237;
    let mut v240: u64 = v226.wrapping_sub(p1);
    *p0 = v224;
    *v1 = v2;
    *v3 = v226;
    *v4 = v201;
    *v5 = v30;
    *v6 = v113;
    *v7 = v8;
    *v9 = v10;
    *v11 = v105;
    *v13 = 44044698 as u64;
    *v15 = v16;
    *v17 = v36;
    *v19 = 2859588109 as u64;
    *v21 = v32;
    *v23 = v120;
    *v25 = v134;
    let mut v257: u8 = v239 << 2 as u64;
    let mut v258: u8 = v257 & 4u8;
    let mut v259: u8 = v227;
    let mut v260: u8 = v258 | v259;
    let mut v261: u8 = v260 ^ 4u8;
    let mut v262: u64 = v261 as u64;
    let mut v263: u64 = (if v232 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v264: u64 = v226 >> 56 as u64;
    let mut v265: u64 = v264 & (128 as u64);
    let mut v266: u64 = v231 >> 52 as u64;
    let mut v267: u64 = v266 & (2048 as u64);
    let mut v268: u64 = v265 | v263;
    let mut v269: u64 = v268 | v267;
    let mut v270: u64 = v269 | v262;
    *v27 = v270;
    *v28 = 2245 as u64;
    return v240;
}
pub(crate) unsafe fn temari_spc_key_setup_2e2530(ctx: *mut super::prefix_context, 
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u32 = v7 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(1559049570u32);
    let mut v13: u64 = v12 as u64;
    let mut v14: u64 = v9.wrapping_mul(v13);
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
    let mut v25: u64 = v24 ^ (2012215177 as u64);
    let mut v26: u64 = v23 << 1 as u64;
    let mut v27: u64 = v26 & (374 as u64);
    let mut v28: u64 = v27 ^ (100 as u64);
    let mut v29: u64 = v28.wrapping_add(v25);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(6419u32);
    let mut v32: u32 = v31.wrapping_add(2886656989u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 40 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294958528u32);
    let mut v38: u64 = v3
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u32 = v37.wrapping_add(v32);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v41 << 2 as u64;
    let mut v43: u64 = v42.wrapping_add(v39);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45 & 255u32;
    let mut v47: u32 = v46 ^ 208u32;
    let mut v48: u32 = v47 << 1 as u64;
    let mut v49: u32 = v48 & 406u32;
    let mut v50: u32 = v47.wrapping_add(2084710603u32);
    let mut v51: u32 = v50.wrapping_sub(v49);
    let mut v52: u32 = v51 ^ 764374191u32;
    let mut v53: u32 = (v45 as u64 >> 8 as u64)
        as u32;
    let mut v54: u32 = v53 & 255u32;
    let mut v55: u32 = v54 ^ 140u32;
    let mut v56: u32 = v52 << 1 as u64;
    let mut v57: u32 = (v45 as u64 >> 7 as u64)
        as u32;
    let mut v58: u32 = v57 & 100u32;
    let mut v59: u32 = v56 & 2692748960u32;
    let mut v60: u32 = v55.wrapping_sub(v58);
    let mut v61: u32 = v60.wrapping_add(1472724786u32);
    let mut v62: u32 = v61 ^ 532938609u32;
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v63 & 6951342u32;
    let mut v65: u32 = v62.wrapping_add(926222551u32);
    let mut v66: u32 = v65.wrapping_sub(v64);
    let mut v67: u32 = v52.wrapping_add(1984957264u32);
    let mut v68: u32 = v67.wrapping_sub(v59);
    let mut v69: u32 = v66 ^ 2133919943u32;
    let mut v70: u32 = v69.wrapping_mul(5621u32);
    let mut v71: u64 = v44 >> 24 as u64;
    let mut v72: u32 = v69.wrapping_mul(11242u32);
    let mut v73: u32 = (v45 as u64 >> 16 as u64)
        as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v74 ^ 43589773u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v70 ^ 1323136600u32;
    let mut v78: u32 = v76 & 3162512u32;
    let mut v79: u32 = v75.wrapping_add(473480904u32);
    let mut v80: u32 = v79.wrapping_sub(v78);
    let mut v81: u32 = v72 & 2646273200u32;
    let mut v82: u32 = v80 ^ 513908394u32;
    let mut v83: u32 = v82.wrapping_mul(5621u32);
    let mut v84: u32 = v83 ^ 1027534719u32;
    let mut v85: u32 = v77.wrapping_add(3003859154u32);
    let mut v86: u32 = v85.wrapping_add(v81);
    let mut v87: u32 = v82.wrapping_mul(11242u32);
    let mut v88: u32 = v87 & 2055069438u32;
    let mut v89: u32 = v84.wrapping_add(3299461035u32);
    let mut v90: u32 = v89.wrapping_add(v88);
    let mut v91: u64 = v86 as u64;
    let mut v92: u64 = v9.wrapping_mul(v91);
    let mut v93: u64 = v90 as u64;
    let mut v94: u64 = v9.wrapping_mul(v93);
    let mut v95: u64 = v94 >> 44 as u64;
    let mut v96: u32 = v68 ^ 664621008u32;
    let mut v97: u32 = v95 as u32;
    let mut v98: u32 = v97.wrapping_mul(4294961144u32);
    let mut v99: u32 = v96.wrapping_mul(5621u32);
    let mut v100: u32 = v99 ^ 4018143159u32;
    let mut v101: u32 = v96.wrapping_mul(11242u32);
    let mut v102: u64 = v92 >> 44 as u64;
    let mut v103: u32 = v101 & 1593835374u32;
    let mut v104: u64 = v71 & (255 as u64);
    let mut v105: u64 = v104 ^ (77 as u64);
    let mut v106: u64 = v105
        .wrapping_mul(5621 as u64);
    let mut v107: u32 = v102 as u32;
    let mut v108: u32 = v107.wrapping_mul(4294961144u32);
    let mut v109: u64 = v106 ^ (3754876591 as u64);
    let mut v110: u64 = v105
        .wrapping_mul(11242 as u64);
    let mut v111: u64 = v110 & (1949022 as u64);
    let mut v112: u32 = v98.wrapping_add(v90);
    let mut v113: u64 = v112 as u64;
    let mut v114: u32 = v100.wrapping_add(308852595u32);
    let mut v115: u32 = v114.wrapping_add(v103);
    let mut v116: u64 = v115 as u64;
    let mut v117: u64 = v9.wrapping_mul(v116);
    let mut v118: u64 = v117 >> 44 as u64;
    let mut v119: u64 = v19.wrapping_add(v113);
    let mut v120: u64 = prefix_read_sized::<1>(ctx, v119);
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 & 255u32;
    let mut v123: u64 = v111.wrapping_add(v109);
    let mut v124: u32 = v123 as u32;
    let mut v125: u32 = v124.wrapping_add(572119163u32);
    let mut v126: u64 = v125 as u64;
    let mut v127: u64 = v9.wrapping_mul(v126);
    let mut v128: u64 = v127 >> 44 as u64;
    let mut v129: u32 = v118 as u32;
    let mut v130: u32 = v129.wrapping_mul(6152u32);
    let mut v131: u32 = v128 as u32;
    let mut v132: u32 = v131.wrapping_mul(4294961144u32);
    let mut v133: u32 = v132.wrapping_add(v125);
    let mut v134: u64 = v133 as u64;
    let mut v135: u64 = v19.wrapping_add(v134);
    let mut v136: u64 = prefix_read_sized::<1>(ctx, v135);
    let mut v137: u32 = v136 as u32;
    let mut v138: u32 = v137 & 255u32;
    let mut v139: u32 = v108.wrapping_add(v86);
    let mut v140: u64 = v139 as u64;
    let mut v141: u32 = v138 ^ 50u32;
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 = v142 & 126u32;
    let mut v144: u64 = v19.wrapping_add(v140);
    let mut v145: u64 = prefix_read_sized::<1>(ctx, v144);
    let mut v146: u32 = v145 as u32;
    let mut v147: u32 = v146 & 255u32;
    let mut v148: u32 = v141.wrapping_sub(v143);
    let mut v149: u32 = v122 ^ 50u32;
    let mut v150: u32 = v148 << 16 as u64;
    let mut v151: u32 = v149 << 1 as u64;
    let mut v152: u32 = v151 & 204u32;
    let mut v153: u32 = v149.wrapping_sub(v152);
    let mut v154: u32 = v153 << 8 as u64;
    let mut v155: u32 = v150.wrapping_add(2503933952u32);
    let mut v156: u32 = v155 ^ 2503933952u32;
    let mut v157: u32 = v156 << 1 as u64;
    let mut v158: u32 = v157 & 1208352768u32;
    let mut v159: u32 = v154.wrapping_add(4286342656u32);
    let mut v160: u32 = v159 ^ 4286342656u32;
    let mut v161: u32 = v160 << 1 as u64;
    let mut v162: u32 = v156.wrapping_add(1677969210u32);
    let mut v163: u32 = v162.wrapping_sub(v158);
    let mut v164: u32 = v161 & 1702100480u32;
    let mut v165: u32 = v160.wrapping_add(1924792296u32);
    let mut v166: u32 = v165.wrapping_sub(v164);
    let mut v167: u32 = v147 ^ 50u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 108u32;
    let mut v170: u32 = v163 ^ 1677969210u32;
    let mut v171: u32 = v166 ^ 1924792296u32;
    let mut v172: u32 = v170 | v171;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v167.wrapping_add(1182358582u32);
    let mut v175: u32 = v174.wrapping_sub(v169);
    let mut v176: u32 = v173 & 377313238u32;
    let mut v177: u32 = v172.wrapping_add(188656619u32);
    let mut v178: u32 = v177.wrapping_sub(v176);
    let mut v179: u32 = v115.wrapping_sub(v130);
    let mut v180: u64 = v179 as u64;
    let mut v181: u32 = v178 ^ 188656619u32;
    let mut v182: u32 = v175 ^ 1182358582u32;
    let mut v183: u32 = v181 | v182;
    let mut v184: u64 = v19.wrapping_add(v180);
    let mut v185: u64 = prefix_read_sized::<1>(ctx, v184);
    let mut v186: u32 = v185 as u32;
    let mut v187: u32 = v186 & 255u32;
    let mut v188: u32 = v183 << 1 as u64;
    let mut v189: u32 = v188 & 14559010u32;
    let mut v190: u32 = v183.wrapping_sub(v189);
    let mut v191: u32 = v190 << 8 as u64;
    let mut v192: u32 = v191.wrapping_add(1863553280u32);
    let mut v193: u32 = v192 ^ 1863553280u32;
    let mut v194: u32 = v193 << 1 as u64;
    let mut v195: u32 = v194 & 2493006336u32;
    let mut v196: u32 = v187 ^ 50u32;
    let mut v197: u32 = v193.wrapping_add(1246503392u32);
    let mut v198: u32 = v197.wrapping_sub(v195);
    let mut v199: u32 = v196 << 1 as u64;
    let mut v200: u32 = v199 & 172u32;
    let mut v201: u32 = v196.wrapping_add(1636545110u32);
    let mut v202: u32 = v201.wrapping_sub(v200);
    let mut v203: u32 = v198 ^ 1246503392u32;
    let mut v204: u32 = v202 ^ 1636545110u32;
    let mut v205: u32 = v203 | v204;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 2615131752u32;
    let mut v208: u32 = v10.wrapping_mul(6419u32);
    let mut v209: u32 = v208.wrapping_add(781141072u32);
    let mut v210: u64 = v209 as u64;
    let mut v211: u64 = v210
        .wrapping_mul(125400505 as u64);
    let mut v212: u64 = v211 >> 40 as u64;
    let mut v213: u32 = v212 as u32;
    let mut v214: u32 = v213.wrapping_mul(8768u32);
    let mut v215: u32 = v209.wrapping_sub(v214);
    let mut v216: u64 = v215 as u64;
    let mut v217: u32 = v205.wrapping_add(1307565876u32);
    let mut v218: u32 = v217.wrapping_sub(v207);
    let mut v219: u64 = v218 as u64;
    let mut v220: u64 = v216 << 2 as u64;
    let mut v221: u64 = v220.wrapping_add(v39);
    prefix_write_sized::<4>(ctx, v221, v219);
    let mut v223: u64 = v7 & (4294967295 as u64);
    let mut v224: u8 = ((v223 == (44044953 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v225: u64 = v7.wrapping_add(1 as u64);
    let mut v226: u64 = v225 & (4294967295 as u64);
    let mut v227: u64 = v214 as u64;
    let mut v228: u64 = v172 as u64;
    let mut v229: u64 = v160 as u64;
    let mut v230: u64 = v156 as u64;
    let mut v231: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v232: u64 = v130 as u64;
    let mut v233: u32 = v1 as u32;
    let mut v234: u64 = v1 & (4294967295 as u64);
    let mut v235: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v236: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v237: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v238: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v239: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v240: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v241: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v242: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v243: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v244: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v245: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v246: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v247: u64 = v224 as u64;
    let mut v248: u64 = v1.wrapping_add(v247);
    let mut v249: u32 = (if v224 as i32 != 0 {
        15 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v250: u64 = v248 << 32 as u64;
    let mut v251: u64 = (v250 as i64 >> 30 as u64)
        as u64;
    let mut v252: u64 = v251.wrapping_add(v231);
    let mut v253: u64 = prefix_read_sized::<4>(ctx, v252);
    let mut v254: u64 = v253 << 32 as u64;
    let mut v255: u64 = (v254 as i64 >> 32 as u64)
        as u64;
    let mut v256: u64 = p1
        .wrapping_add(3024176 as u64);
    let mut v257: u64 = v255.wrapping_add(v256);
    let mut v258: u32 = v249.wrapping_add(v233);
    let mut v259: u8 = ((v258 < v249) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v260: u32 = v233 ^ 4294967295u32;
    let mut v261: u32 = v258 & v260;
    let mut v262: u8 = ((v258 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v263: u8 = v258 as u8;
    let mut v264: u8 = (v263 as u64 >> 4 as u64)
        as u8;
    let mut v265: u8 = v264 ^ v263;
    let mut v266: u8 = (v265 as u64 >> 2 as u64)
        as u8;
    let mut v267: u8 = v266 ^ v265;
    let mut v268: u8 = (v267 as u64 >> 1 as u64)
        as u8;
    let mut v269: u8 = v268 ^ v267;
    let mut v270: u64 = v258 as u64;
    *p0 = v257;
    *v246 = v228;
    *v245 = v234;
    *v244 = v256;
    *v0 = v270;
    *v243 = v227;
    *v2 = v3;
    *v4 = v5;
    *v242 = v19;
    *v6 = v226;
    *v241 = v229;
    *v240 = v231;
    *v8 = v9;
    *v239 = v39;
    *v238 = v232;
    *v237 = v230;
    let mut v287: u8 = v269 << 2 as u64;
    let mut v288: u8 = v287 & 4u8;
    let mut v289: u8 = v259;
    let mut v290: u8 = v288 | v289;
    let mut v291: u8 = v290 ^ 4u8;
    let mut v292: u64 = v291 as u64;
    let mut v293: u64 = (if v262 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v294: u32 = (v258 as u64 >> 24 as u64)
        as u32;
    let mut v295: u32 = v294 & 128u32;
    let mut v296: u64 = v295 as u64;
    let mut v297: u32 = (v261 as u64 >> 20 as u64)
        as u32;
    let mut v298: u32 = v297 & 2048u32;
    let mut v299: u64 = v298 as u64;
    let mut v300: u64 = v293 | v296;
    let mut v301: u64 = v300 | v299;
    let mut v302: u64 = v301 | v292;
    *v236 = v302;
    *v235 = 2245 as u64;
    let mut v305: u64 = v257.wrapping_sub(p1);
    return v305;
}
pub(crate) unsafe fn temari_spc_key_setup_2e2884(ctx: *mut super::prefix_context, 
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u64 = v3
        .wrapping_add(18446744073709547032 as u64);
    let mut v9: u64 = prefix_read_sized::<8>(ctx, v8);
    let mut v10: u64 = v3
        .wrapping_add(18446744073709551208 as u64);
    let mut v11: u64 = prefix_read_sized::<4>(ctx, v10);
    let mut v12: u64 = v9.wrapping_sub(v11);
    let mut v13: u64 = v12 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v8, v13);
    let mut v15: u64 = v3
        .wrapping_add(18446744073709547040 as u64);
    let mut v16: u64 = prefix_read_sized::<8>(ctx, v15);
    let mut v17: u64 = v3
        .wrapping_add(18446744073709551184 as u64);
    let mut v18: u64 = prefix_read_sized::<4>(ctx, v17);
    let mut v19: u64 = v16.wrapping_sub(v18);
    let mut v20: u64 = v19 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v15, v20);
    let mut v22: u64 = v3
        .wrapping_add(18446744073709549584 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v3
        .wrapping_add(18446744073709551064 as u64);
    let mut v25: u64 = prefix_read_sized::<4>(ctx, v24);
    let mut v26: u64 = v23.wrapping_sub(v25);
    let mut v27: u64 = v26 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v22, v27);
    let mut v29: u64 = v3
        .wrapping_add(18446744073709549688 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v3
        .wrapping_add(18446744073709551104 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v30.wrapping_sub(v32);
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v29, v34);
    let mut v36: u64 = v3
        .wrapping_add(18446744073709547072 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v3
        .wrapping_add(18446744073709551048 as u64);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v37.wrapping_sub(v39);
    let mut v41: u64 = v40 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v41);
    let mut v43: u64 = v3
        .wrapping_add(18446744073709549704 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v3
        .wrapping_add(18446744073709550944 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v43, v48);
    let mut v50: u64 = v3
        .wrapping_add(18446744073709549408 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v3
        .wrapping_add(18446744073709550920 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v55);
    let mut v57: u64 = v3
        .wrapping_add(18446744073709549288 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v3
        .wrapping_add(18446744073709551040 as u64);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v58.wrapping_sub(v60);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v57, v62);
    let mut v64: u64 = v3
        .wrapping_add(18446744073709549400 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v3
        .wrapping_add(18446744073709551176 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65.wrapping_sub(v67);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v69);
    let mut v71: u64 = v3
        .wrapping_add(18446744073709549720 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v3
        .wrapping_add(18446744073709551168 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v3
        .wrapping_add(18446744073709549664 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v3
        .wrapping_add(18446744073709550576 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v3
        .wrapping_add(18446744073709549392 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u64 = v3
        .wrapping_add(18446744073709551232 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v86.wrapping_sub(v88);
    let mut v90: u64 = v89 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v85, v90);
    let mut v92: u64 = v3
        .wrapping_add(18446744073709549576 as u64);
    let mut v93: u64 = prefix_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v3
        .wrapping_add(18446744073709551200 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v93.wrapping_sub(v95);
    let mut v97: u64 = v96 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v92, v97);
    let mut v99: u64 = v3
        .wrapping_add(18446744073709546256 as u64);
    let mut v100: u64 = prefix_read_sized::<8>(ctx, v99);
    let mut v101: u64 = v3
        .wrapping_add(18446744073709551224 as u64);
    let mut v102: u64 = prefix_read_sized::<4>(ctx, v101);
    let mut v103: u64 = v100.wrapping_sub(v102);
    let mut v104: u64 = v103 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v99, v104);
    let mut v106: u64 = v3
        .wrapping_add(18446744073709551352 as u64);
    let mut v107: u64 = prefix_read_sized::<8>(ctx, v106);
    let mut v108: u64 = v3
        .wrapping_add(18446744073709545280 as u64);
    let mut v109: u64 = prefix_read_sized::<4>(ctx, v108);
    let mut v110: u64 = v1.wrapping_add(1 as u64);
    let mut v111: u64 = v110 & (4294967295 as u64);
    let mut v112: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v113: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v114: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v115: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v116: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v117: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v118: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v119: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v120: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v121: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v122: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v123: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v124: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v125: u64 = v109 << 61 as u64;
    let mut v126: u64 = v107 << 29 as u64;
    let mut v127: u64 = v126
        & (2305843004918726656 as u64);
    let mut v128: u64 = v125 | v127;
    let mut v129: u64 = v128 >> 32 as u64;
    prefix_write_sized::<4>(ctx, v108, v129);
    let mut v131: u64 = v3
        .wrapping_add(18446744073709546328 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v3
        .wrapping_add(18446744073709551192 as u64);
    let mut v134: u64 = prefix_read_sized::<4>(ctx, v133);
    let mut v135: u64 = v132.wrapping_sub(v134);
    let mut v136: u64 = v135 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v131, v136);
    let mut v138: u64 = v3
        .wrapping_add(18446744073709541176 as u64);
    let mut v139: u64 = prefix_read_sized::<8>(ctx, v138);
    let mut v140: u64 = v3
        .wrapping_add(18446744073709551072 as u64);
    let mut v141: u64 = prefix_read_sized::<4>(ctx, v140);
    let mut v142: u64 = v139.wrapping_sub(v141);
    let mut v143: u64 = v142 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v138, v143);
    let mut v145: u64 = v3
        .wrapping_add(18446744073709547088 as u64);
    let mut v146: u64 = prefix_read_sized::<8>(ctx, v145);
    let mut v147: u64 = v3
        .wrapping_add(18446744073709551272 as u64);
    let mut v148: u64 = prefix_read_sized::<4>(ctx, v147);
    let mut v149: u64 = v146.wrapping_sub(v148);
    let mut v150: u64 = v149 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v145, v150);
    let mut v152: u64 = v3
        .wrapping_add(18446744073709546216 as u64);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v152);
    let mut v154: u64 = v3
        .wrapping_add(18446744073709551248 as u64);
    let mut v155: u64 = prefix_read_sized::<4>(ctx, v154);
    let mut v156: u64 = v153.wrapping_sub(v155);
    let mut v157: u64 = v156 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v152, v157);
    let mut v159: u64 = v3
        .wrapping_add(18446744073709541352 as u64);
    let mut v160: u64 = prefix_read_sized::<8>(ctx, v159);
    let mut v161: u64 = v3
        .wrapping_add(18446744073709551256 as u64);
    let mut v162: u64 = prefix_read_sized::<4>(ctx, v161);
    let mut v163: u64 = v160.wrapping_sub(v162);
    let mut v164: u64 = v163 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v159, v164);
    let mut v166: u64 = v3
        .wrapping_add(18446744073709551400 as u64);
    let mut v167: u64 = prefix_read_sized::<8>(ctx, v166);
    let mut v168: u64 = v167
        .wrapping_add(2390 as u64);
    let mut v169: u64 = prefix_read_sized::<1>(ctx, v168);
    let mut v170: u32 = v169 as u32;
    let mut v171: u32 = v170 & 255u32;
    let mut v172: u64 = v3
        .wrapping_add(18446744073709551384 as u64);
    let mut v173: u64 = prefix_read_sized::<8>(ctx, v172);
    let mut v174: u64 = v173
        .wrapping_add(4734 as u64);
    let mut v175: u64 = prefix_read_sized::<1>(ctx, v174);
    let mut v176: u32 = v175 as u32;
    let mut v177: u32 = v176 & 255u32;
    let mut v178: u64 = v3
        .wrapping_add(18446744073709551552 as u64);
    let mut v179: u64 = prefix_read_sized::<8>(ctx, v178);
    let mut v180: u64 = v179
        .wrapping_add(3672 as u64);
    let mut v181: u64 = prefix_read_sized::<1>(ctx, v180);
    let mut v182: u64 = v3
        .wrapping_add(18446744073709551528 as u64);
    let mut v183: u64 = prefix_read_sized::<8>(ctx, v182);
    let mut v184: u64 = v183
        .wrapping_add(486 as u64);
    let mut v185: u64 = prefix_read_sized::<1>(ctx, v184);
    let mut v186: u32 = v185 as u32;
    let mut v187: u32 = v186 & 255u32;
    let mut v188: u32 = v187 ^ 50u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u32 = v189 & 66u32;
    let mut v191: u32 = v188.wrapping_sub(v190);
    let mut v192: u32 = v191 << 8 as u64;
    let mut v193: u32 = v181 as u32;
    let mut v194: u32 = v193 << 16 as u64;
    let mut v195: u32 = v194 & 16711680u32;
    let mut v196: u32 = v195 ^ 3276800u32;
    let mut v197: u32 = v196.wrapping_add(629145600u32);
    let mut v198: u32 = v197 ^ 629145600u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 105250816u32;
    let mut v201: u32 = v198.wrapping_add(992201986u32);
    let mut v202: u32 = v201.wrapping_sub(v200);
    let mut v203: u32 = v192.wrapping_add(589046016u32);
    let mut v204: u32 = v203 ^ 589046016u32;
    let mut v205: u32 = v204 << 1 as u64;
    let mut v206: u32 = v205 & 1095776768u32;
    let mut v207: u32 = v204.wrapping_add(547888526u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u32 = v202 ^ 992201986u32;
    let mut v210: u32 = v208 ^ 547888526u32;
    let mut v211: u32 = v210 | v209;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 559071802u32;
    let mut v214: u32 = v211.wrapping_add(279535901u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u32 = v171 ^ 50u32;
    let mut v217: u32 = v171 << 1 as u64;
    let mut v218: u32 = v217 & 274u32;
    let mut v219: u32 = v216.wrapping_add(1588199561u32);
    let mut v220: u32 = v219.wrapping_sub(v218);
    let mut v221: u32 = v215 ^ 279535901u32;
    let mut v222: u32 = v220 ^ 1588199561u32;
    let mut v223: u32 = v221 | v222;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 4732372u32;
    let mut v226: u32 = v223.wrapping_sub(v225);
    let mut v227: u32 = v226 << 8 as u64;
    let mut v228: u32 = v227.wrapping_add(2753227264u32);
    let mut v229: u32 = v228 ^ 2753227264u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 = v230 & 3659051520u32;
    let mut v232: u32 = v229.wrapping_add(1829525784u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u32 = v177 ^ 50u32;
    let mut v235: u32 = v233 ^ 1829525784u32;
    let mut v236: u32 = v235 | v234;
    let mut v237: u64 = v236 as u64;
    let mut v238: u64 = v3
        .wrapping_add(18446744073709546440 as u64);
    prefix_write_sized::<8>(ctx, v238, v237);
    let mut v240: u32 = v236 << 1 as u64;
    let mut v241: u64 = v240 as u64;
    prefix_write_sized::<4>(ctx, v106, v241);
    let mut v243: u64 = v3
        .wrapping_add(18446744073709551520 as u64);
    let mut v244: u64 = prefix_read_sized::<8>(ctx, v243);
    let mut v245: u64 = v244
        .wrapping_add(630 as u64);
    let mut v246: u64 = prefix_read_sized::<1>(ctx, v245);
    let mut v247: u64 = v246 & (255 as u64);
    let mut v248: u64 = v3
        .wrapping_add(18446744073709551544 as u64);
    let mut v249: u64 = prefix_read_sized::<8>(ctx, v248);
    let mut v250: u64 = v249
        .wrapping_add(1510 as u64);
    let mut v251: u64 = prefix_read_sized::<1>(ctx, v250);
    let mut v252: u32 = v251 as u32;
    let mut v253: u32 = v252 & 255u32;
    let mut v254: u64 = v3
        .wrapping_add(18446744073709551472 as u64);
    let mut v255: u64 = prefix_read_sized::<8>(ctx, v254);
    let mut v256: u64 = v255
        .wrapping_add(1457 as u64);
    let mut v257: u64 = prefix_read_sized::<1>(ctx, v256);
    let mut v258: u32 = v257 as u32;
    let mut v259: u32 = v258 & 255u32;
    let mut v260: u64 = v3
        .wrapping_add(18446744073709551440 as u64);
    let mut v261: u64 = prefix_read_sized::<8>(ctx, v260);
    let mut v262: u64 = v261
        .wrapping_add(1343 as u64);
    let mut v263: u64 = prefix_read_sized::<1>(ctx, v262);
    let mut v264: u32 = v263 as u32;
    let mut v265: u32 = v264 & 255u32;
    let mut v266: u32 = v259 ^ 50u32;
    let mut v267: u32 = v266 << 1 as u64;
    let mut v268: u32 = v267 & 380u32;
    let mut v269: u32 = v266.wrapping_sub(v268);
    let mut v270: u32 = v269 << 16 as u64;
    let mut v271: u32 = v265 ^ 50u32;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 36u32;
    let mut v274: u32 = v271.wrapping_sub(v273);
    let mut v275: u32 = v274 << 8 as u64;
    let mut v276: u32 = v270.wrapping_add(767426560u32);
    let mut v277: u32 = v276 ^ 767426560u32;
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 1834483712u32;
    let mut v280: u32 = v277.wrapping_add(1991045026u32);
    let mut v281: u32 = v280.wrapping_sub(v279);
    let mut v282: u32 = v275.wrapping_add(2315719168u32);
    let mut v283: u32 = v282 ^ 2315719168u32;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 1907837440u32;
    let mut v286: u32 = v283.wrapping_add(2027660672u32);
    let mut v287: u32 = v286.wrapping_sub(v285);
    let mut v288: u32 = v281 ^ 1991045026u32;
    let mut v289: u32 = v287 ^ 2027660672u32;
    let mut v290: u32 = v289 | v288;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 1764908400u32;
    let mut v293: u32 = v290.wrapping_add(882454200u32);
    let mut v294: u32 = v293.wrapping_sub(v292);
    let mut v295: u32 = v253 ^ 50u32;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 = v296 & 234u32;
    let mut v298: u32 = v295.wrapping_add(630909045u32);
    let mut v299: u32 = v298.wrapping_sub(v297);
    let mut v300: u32 = v294 ^ 882454200u32;
    let mut v301: u32 = v299 ^ 630909045u32;
    let mut v302: u32 = v300 | v301;
    let mut v303: u32 = v302 << 1 as u64;
    let mut v304: u32 = v303 & 1590468u32;
    let mut v305: u32 = v302.wrapping_sub(v304);
    let mut v306: u32 = v305 << 8 as u64;
    let mut v307: u32 = v306.wrapping_add(2351063552u32);
    let mut v308: u32 = v307 ^ 2351063552u32;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 771314688u32;
    let mut v311: u32 = v308.wrapping_add(385657449u32);
    let mut v312: u32 = v311.wrapping_sub(v310);
    let mut v313: u64 = v247 ^ (50 as u64);
    let mut v314: u64 = v313 << 1 as u64;
    let mut v315: u64 = v314 & (346 as u64);
    let mut v316: u64 = v313.wrapping_sub(v315);
    let mut v317: u32 = v316 as u32;
    let mut v318: u32 = v317.wrapping_add(2062752429u32);
    let mut v319: u32 = v312 ^ 385657449u32;
    let mut v320: u32 = v318 ^ 2062752429u32;
    let mut v321: u32 = v319 | v320;
    let mut v322: u64 = v321 as u64;
    let mut v323: u32 = v321 << 1 as u64;
    let mut v324: u64 = v323 as u64;
    prefix_write_sized::<4>(ctx, v161, v324);
    let mut v326: u64 = v249
        .wrapping_add(5022 as u64);
    let mut v327: u64 = prefix_read_sized::<1>(ctx, v326);
    let mut v328: u32 = v327 as u32;
    let mut v329: u32 = v328 & 255u32;
    let mut v330: u64 = v3
        .wrapping_add(18446744073709550528 as u64);
    let mut v331: u64 = prefix_read_sized::<8>(ctx, v330);
    let mut v332: u64 = v331
        .wrapping_add(2299 as u64);
    let mut v333: u64 = prefix_read_sized::<1>(ctx, v332);
    let mut v334: u32 = v333 as u32;
    let mut v335: u32 = v334 & 255u32;
    let mut v336: u64 = v255
        .wrapping_add(5705 as u64);
    let mut v337: u64 = prefix_read_sized::<1>(ctx, v336);
    let mut v338: u64 = v337 & (255 as u64);
    let mut v339: u32 = v335 ^ 50u32;
    let mut v340: u32 = v339 << 1 as u64;
    let mut v341: u32 = v340 & 164u32;
    let mut v342: u32 = v339.wrapping_add(759415890u32);
    let mut v343: u32 = v342.wrapping_sub(v341);
    let mut v344: u64 = v338 ^ (50 as u64);
    let mut v345: u64 = v344 << 1 as u64;
    let mut v346: u64 = v345 & (28 as u64);
    let mut v347: u64 = v344.wrapping_sub(v346);
    let mut v348: u32 = v347 as u32;
    let mut v349: u32 = v348.wrapping_add(14771470u32);
    let mut v350: u64 = v179
        .wrapping_add(5500 as u64);
    let mut v351: u64 = prefix_read_sized::<1>(ctx, v350);
    let mut v352: u32 = v351 as u32;
    let mut v353: u32 = v352 & 255u32;
    let mut v354: u32 = v353 ^ 50u32;
    let mut v355: u32 = v354 << 1 as u64;
    let mut v356: u32 = v355 & 110u32;
    let mut v357: u32 = v354.wrapping_sub(v356);
    let mut v358: u32 = v357 << 8 as u64;
    let mut v359: u32 = v349 << 16 as u64;
    let mut v360: u32 = v359 ^ 1695416320u32;
    let mut v361: u32 = v360 | 1768892671u32;
    let mut v362: u32 = v361 ^ v359;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 ^ 3879579137u32;
    let mut v365: u64 = v364 as u64;
    let mut v366: u32 = v360.wrapping_add(1768884349u32);
    let mut v367: u32 = v366.wrapping_add(v364);
    let mut v368: u32 = v358.wrapping_add(873412352u32);
    let mut v369: u32 = v368 ^ 873412352u32;
    let mut v370: u32 = v369 << 1 as u64;
    let mut v371: u32 = v370 & 773181952u32;
    let mut v372: u32 = v369.wrapping_add(1460332945u32);
    let mut v373: u32 = v372.wrapping_sub(v371);
    let mut v374: u32 = v367 ^ 1768884348u32;
    let mut v375: u32 = v373 ^ 1460332945u32;
    let mut v376: u32 = v374 | v375;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 212083942u32;
    let mut v379: u32 = v376.wrapping_add(1179783795u32);
    let mut v380: u32 = v379.wrapping_sub(v378);
    let mut v381: u32 = v380 ^ 1179783795u32;
    let mut v382: u32 = v343 ^ 759415890u32;
    let mut v383: u32 = v381 | v382;
    let mut v384: u32 = v383 << 1 as u64;
    let mut v385: u32 = v384 & 5620718u32;
    let mut v386: u32 = v383.wrapping_sub(v385);
    let mut v387: u32 = v386 << 8 as u64;
    let mut v388: u32 = v387.wrapping_add(2866935552u32);
    let mut v389: u32 = v388 ^ 2866935552u32;
    let mut v390: u32 = v389 << 1 as u64;
    let mut v391: u32 = v390 & 1961907712u32;
    let mut v392: u32 = v389.wrapping_add(980954056u32);
    let mut v393: u32 = v392.wrapping_sub(v391);
    let mut v394: u32 = v329 ^ 50u32;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 = v395 & 216u32;
    let mut v397: u32 = v394.wrapping_add(526658924u32);
    let mut v398: u32 = v397.wrapping_sub(v396);
    let mut v399: u32 = v393 ^ 980954056u32;
    let mut v400: u32 = v398 ^ 526658924u32;
    let mut v401: u32 = v399 | v400;
    let mut v402: u64 = v401 as u64;
    let mut v403: u32 = v401 << 1 as u64;
    let mut v404: u64 = v403 as u64;
    prefix_write_sized::<4>(ctx, v154, v404);
    let mut v406: u64 = v255
        .wrapping_add(2974 as u64);
    let mut v407: u64 = prefix_read_sized::<1>(ctx, v406);
    let mut v408: u32 = v407 as u32;
    let mut v409: u32 = v408 & 255u32;
    let mut v410: u64 = v3
        .wrapping_add(18446744073709551368 as u64);
    let mut v411: u64 = prefix_read_sized::<8>(ctx, v410);
    let mut v412: u64 = v411
        .wrapping_add(3429 as u64);
    let mut v413: u64 = prefix_read_sized::<1>(ctx, v412);
    let mut v414: u32 = v413 as u32;
    let mut v415: u32 = v414 & 255u32;
    let mut v416: u32 = v415 ^ 50u32;
    let mut v417: u32 = v416 << 1 as u64;
    let mut v418: u32 = v417 & 316u32;
    let mut v419: u32 = v416.wrapping_add(1221442974u32);
    let mut v420: u32 = v419.wrapping_sub(v418);
    let mut v421: u32 = v409 ^ 50u32;
    let mut v422: u32 = v421 << 1 as u64;
    let mut v423: u32 = v422 & 474u32;
    let mut v424: u32 = v421.wrapping_sub(v423);
    let mut v425: u32 = v424 << 16 as u64;
    let mut v426: u64 = v3
        .wrapping_add(18446744073709551416 as u64);
    let mut v427: u64 = prefix_read_sized::<8>(ctx, v426);
    let mut v428: u64 = v427
        .wrapping_add(2898 as u64);
    let mut v429: u64 = prefix_read_sized::<1>(ctx, v428);
    let mut v430: u32 = v429 as u32;
    let mut v431: u32 = v430 & 255u32;
    let mut v432: u32 = v431 ^ 50u32;
    let mut v433: u32 = v432 << 1 as u64;
    let mut v434: u32 = v433 & 102u32;
    let mut v435: u32 = v432.wrapping_sub(v434);
    let mut v436: u32 = v435 << 8 as u64;
    let mut v437: u32 = v425.wrapping_add(4243390464u32);
    let mut v438: u32 = v437 ^ 4243390464u32;
    let mut v439: u32 = v438 << 1 as u64;
    let mut v440: u32 = v439 & 1357774848u32;
    let mut v441: u32 = v438.wrapping_add(1752681970u32);
    let mut v442: u32 = v441.wrapping_sub(v440);
    let mut v443: u32 = v436.wrapping_add(1608463104u32);
    let mut v444: u32 = v443 ^ 1608463104u32;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 = v445 & 1876932096u32;
    let mut v447: u32 = v444.wrapping_add(938466193u32);
    let mut v448: u32 = v447.wrapping_sub(v446);
    let mut v449: u32 = v442 ^ 1752681970u32;
    let mut v450: u32 = v448 ^ 938466193u32;
    let mut v451: u32 = v450 | v449;
    let mut v452: u32 = v451 << 1 as u64;
    let mut v453: u32 = v452 & 160270538u32;
    let mut v454: u32 = v451.wrapping_add(80135269u32);
    let mut v455: u32 = v454.wrapping_sub(v453);
    let mut v456: u32 = v455 ^ 80135269u32;
    let mut v457: u32 = v420 ^ 1221442974u32;
    let mut v458: u32 = v456 | v457;
    let mut v459: u32 = v458 << 1 as u64;
    let mut v460: u32 = v459 & 2437430u32;
    let mut v461: u32 = v458.wrapping_sub(v460);
    let mut v462: u32 = v461 << 8 as u64;
    let mut v463: u32 = v462.wrapping_add(2459474688u32);
    let mut v464: u32 = v463 ^ 2459474688u32;
    let mut v465: u32 = v464 << 1 as u64;
    let mut v466: u32 = v465 & 2721786368u32;
    let mut v467: u32 = v464.wrapping_add(1360893428u32);
    let mut v468: u32 = v467.wrapping_sub(v466);
    let mut v469: u32 = v468 ^ 1360893428u32;
    let mut v470: u32 = v349 ^ 14771470u32;
    let mut v471: u32 = v469 | v470;
    let mut v472: u64 = v471 as u64;
    let mut v473: u64 = v261
        .wrapping_add(5682 as u64);
    let mut v474: u64 = prefix_read_sized::<1>(ctx, v473);
    let mut v475: u32 = v474 as u32;
    let mut v476: u32 = v475 & 255u32;
    let mut v477: u32 = v476 ^ 50u32;
    let mut v478: u32 = v477 << 1 as u64;
    let mut v479: u32 = v478 & 414u32;
    let mut v480: u32 = v477.wrapping_sub(v479);
    let mut v481: u32 = v480 << 16 as u64;
    let mut v482: u64 = v3
        .wrapping_add(18446744073709551536 as u64);
    let mut v483: u64 = prefix_read_sized::<8>(ctx, v482);
    let mut v484: u64 = v483
        .wrapping_add(5538 as u64);
    let mut v485: u64 = prefix_read_sized::<1>(ctx, v484);
    let mut v486: u32 = v485 as u32;
    let mut v487: u32 = v486 & 255u32;
    let mut v488: u32 = v487 ^ 50u32;
    let mut v489: u32 = v488 << 1 as u64;
    let mut v490: u32 = v489 & 344u32;
    let mut v491: u32 = v488.wrapping_sub(v490);
    let mut v492: u32 = v491 << 8 as u64;
    let mut v493: u32 = v481.wrapping_add(282001408u32);
    let mut v494: u32 = v493 ^ 282001408u32;
    let mut v495: u32 = v494 << 1 as u64;
    let mut v496: u32 = v495 & 2053636096u32;
    let mut v497: u32 = v494.wrapping_add(2100592744u32);
    let mut v498: u32 = v497.wrapping_sub(v496);
    let mut v499: u32 = v492.wrapping_add(2577902592u32);
    let mut v500: u32 = v499 ^ 2577902592u32;
    let mut v501: u32 = v499 & 16384u32;
    let mut v502: u32 = v500 & 1828640512u32;
    let mut v503: u32 = v502 ^ v501;
    let mut v504: u32 = v471 << 1 as u64;
    let mut v505: u64 = v504 as u64;
    prefix_write_sized::<4>(ctx, v147, v505);
    let mut v507: u32 = v503.wrapping_mul(4294967294u32);
    let mut v508: u64 = v507 as u64;
    let mut v509: u32 = v500.wrapping_add(754882352u32);
    let mut v510: u32 = v509.wrapping_add(v507);
    let mut v511: u64 = v261
        .wrapping_add(2807 as u64);
    let mut v512: u64 = prefix_read_sized::<1>(ctx, v511);
    let mut v513: u32 = v512 as u32;
    let mut v514: u32 = v513 & 255u32;
    let mut v515: u32 = v498 ^ 2100592744u32;
    let mut v516: u32 = v510 ^ 754882352u32;
    let mut v517: u32 = v516 | v515;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 1438565830u32;
    let mut v520: u32 = v517.wrapping_add(719282915u32);
    let mut v521: u32 = v520.wrapping_sub(v519);
    let mut v522: u32 = v514 ^ 50u32;
    let mut v523: u32 = v514 << 1 as u64;
    let mut v524: u32 = v523 & 24u32;
    let mut v525: u32 = v522.wrapping_add(595758604u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u64 = v261
        .wrapping_add(4165 as u64);
    let mut v528: u64 = prefix_read_sized::<1>(ctx, v527);
    let mut v529: u32 = v528 as u32;
    let mut v530: u32 = v529 & 255u32;
    let mut v531: u32 = v521 ^ 719282915u32;
    let mut v532: u32 = v526 ^ 595758604u32;
    let mut v533: u32 = v531 | v532;
    let mut v534: u32 = v533 << 1 as u64;
    let mut v535: u32 = v534 & 8586954u32;
    let mut v536: u32 = v533.wrapping_sub(v535);
    let mut v537: u32 = v536 << 8 as u64;
    let mut v538: u32 = v537.wrapping_add(3246613760u32);
    let mut v539: u32 = v538 ^ 3246613760u32;
    let mut v540: u32 = v539 << 1 as u64;
    let mut v541: u32 = v540 & 958716416u32;
    let mut v542: u32 = v539.wrapping_add(479358460u32);
    let mut v543: u32 = v542.wrapping_sub(v541);
    let mut v544: u32 = v530 ^ 50u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 210u32;
    let mut v547: u32 = 0u32.wrapping_sub(v546);
    let mut v548: u64 = v547 as u64;
    let mut v549: u32 = v544.wrapping_add(1399855721u32);
    let mut v550: u32 = v549.wrapping_sub(v546);
    let mut v551: u32 = v543 ^ 479358460u32;
    let mut v552: u32 = v550 ^ 1399855721u32;
    let mut v553: u32 = v551 | v552;
    let mut v554: u64 = v553 as u64;
    let mut v555: u32 = v553 << 1 as u64;
    let mut v556: u64 = v555 as u64;
    let mut v557: u64 = v1 << 32 as u64;
    let mut v558: u64 = (v557 as i64 >> 30 as u64)
        as u64;
    let mut v559: u64 = v7.wrapping_add(v558);
    let mut v560: u64 = prefix_read_sized::<4>(ctx, v559);
    let mut v561: u64 = v560 << 32 as u64;
    let mut v562: u64 = (v561 as i64 >> 32 as u64)
        as u64;
    let mut v563: u64 = p1
        .wrapping_add(3025028 as u64);
    let mut v564: u64 = v562.wrapping_add(v563);
    let mut v565: u8 = ((v564 < v563) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v566: u64 = (18446744073706526587 as u64)
        .wrapping_sub(p1);
    let mut v567: u64 = v566 ^ v562;
    let mut v568: u64 = v564 ^ v563;
    let mut v569: u64 = v568 & v567;
    let mut v570: u8 = ((v564 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v571: u8 = v564 as u8;
    let mut v572: u8 = (v571 as u64 >> 4 as u64)
        as u8;
    let mut v573: u8 = v572 ^ v571;
    let mut v574: u8 = (v573 as u64 >> 2 as u64)
        as u8;
    let mut v575: u8 = v574 ^ v573;
    let mut v576: u8 = (v575 as u64 >> 1 as u64)
        as u8;
    let mut v577: u8 = v576 ^ v575;
    let mut v578: u64 = p1
        .wrapping_add(3026896 as u64);
    *p0 = 509554130 as u64;
    *v124 = v365;
    *v123 = v564;
    *v122 = v548;
    *v0 = v1;
    *v121 = v508;
    *v2 = v3;
    *v4 = v5;
    *v120 = v111;
    *v119 = v578;
    *v118 = v402;
    *v6 = v7;
    *v117 = v322;
    *v116 = v472;
    *v115 = v556;
    *v114 = v554;
    let mut v595: u8 = v577 << 2 as u64;
    let mut v596: u8 = v595 & 4u8;
    let mut v597: u8 = v565;
    let mut v598: u8 = v596 | v597;
    let mut v599: u8 = v598 ^ 4u8;
    let mut v600: u64 = v599 as u64;
    let mut v601: u64 = (if v570 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v602: u64 = v564 >> 56 as u64;
    let mut v603: u64 = v602 & (128 as u64);
    let mut v604: u64 = v569 >> 52 as u64;
    let mut v605: u64 = v604 & (2048 as u64);
    let mut v606: u64 = v603 | v601;
    let mut v607: u64 = v606 | v605;
    let mut v608: u64 = v607 | v600;
    *v113 = v608;
    *v112 = 2245 as u64;
    let mut v611: u64 = v564.wrapping_sub(p1);
    return v611;
}
pub(crate) unsafe fn temari_spc_key_setup_2e2fd0(ctx: *mut super::prefix_context, 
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
    let mut v23: u32 = v22.wrapping_add(1973335080u32);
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
    let mut v37: u32 = v22.wrapping_add(1971691816u32);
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
    let mut v49: u8 = ((v48 == (509554385 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u64 = v0.wrapping_add(1 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u32 = v6 as u32;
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
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v61: u32 = v49 as u32;
    let mut v62: u64 = (if v49 as i32 != 0 {
        4294967289 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v6);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u32 = v52.wrapping_add(v61);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v65 as i32 as u64;
    let mut v68: u64 = v67 << 2 as u64;
    let mut v69: u64 = v68.wrapping_add(v12);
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
    *p0 = v51;
    *v59 = v32;
    *v58 = v73;
    *v57 = v66;
    *v56 = v60;
    *v55 = v36;
    *v1 = v2;
    *v3 = v4;
    *v5 = v64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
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
    *v54 = v116;
    *v53 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2e3058(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709546440 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32
        .wrapping_add(580052850 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v34);
    let mut v36: u64 = v22
        .wrapping_add(808959648 as u64);
    let mut v37: u64 = v36 & (4294967295 as u64);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709541112 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v18
        .wrapping_add(814045821 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709541120 as u64);
    prefix_write_sized::<8>(ctx, v42, v41);
    let mut v44: u64 = v24
        .wrapping_add(489202128 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709541376 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v28
        .wrapping_add(186664105 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v10
        .wrapping_add(18446744073709541360 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v53 & (1160105700 as u64);
    prefix_write_sized::<4>(ctx, v52, v54);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709551256 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 & (1617919296 as u64);
    prefix_write_sized::<4>(ctx, v56, v58);
    let mut v60: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v61 & (1628091642 as u64);
    prefix_write_sized::<4>(ctx, v60, v62);
    let mut v64: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v65 & (978404256 as u64);
    prefix_write_sized::<4>(ctx, v64, v66);
    let mut v68: u64 = v26 & (373328210 as u64);
    let mut v69: u64 = v14 << 32 as u64;
    let mut v70: u64 = v14.wrapping_add(4 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    let mut v72: u64 = (v69 as i64 >> 30 as u64)
        as u64;
    let mut v73: u64 = v20.wrapping_add(v72);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = (v75 as i64 >> 32 as u64)
        as u64;
    let mut v77: u64 = p1
        .wrapping_add(3027032 as u64);
    let mut v78: u64 = v76.wrapping_add(v77);
    let mut v79: u8 = ((v78 < v77) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v80: u64 = (18446744073706524583 as u64)
        .wrapping_sub(p1);
    let mut v81: u64 = v80 ^ v76;
    let mut v82: u64 = v78 ^ v77;
    let mut v83: u64 = v82 & v81;
    let mut v84: u8 = ((v78 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u8 = v78 as u8;
    let mut v86: u8 = (v85 as u64 >> 4 as u64) as u8;
    let mut v87: u8 = v86 ^ v85;
    let mut v88: u8 = (v87 as u64 >> 2 as u64) as u8;
    let mut v89: u8 = v88 ^ v87;
    let mut v90: u8 = (v89 as u64 >> 1 as u64) as u8;
    let mut v91: u8 = v90 ^ v89;
    let mut v92: u64 = p1
        .wrapping_add(3027200 as u64);
    let mut v93: u64 = v78.wrapping_sub(p1);
    *p0 = v76;
    *v0 = v1;
    *v2 = v78;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v71;
    *v15 = v16;
    *v17 = 1883178792 as u64;
    *v19 = v20;
    *v21 = 2859588109 as u64;
    *v23 = v45;
    *v25 = v68;
    *v27 = v92;
    let mut v110: u8 = v91 << 2 as u64;
    let mut v111: u8 = v110 & 4u8;
    let mut v112: u8 = v79;
    let mut v113: u8 = v111 | v112;
    let mut v114: u8 = v113 ^ 4u8;
    let mut v115: u64 = v114 as u64;
    let mut v116: u64 = (if v84 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v117: u64 = v78 >> 56 as u64;
    let mut v118: u64 = v117 & (128 as u64);
    let mut v119: u64 = v83 >> 52 as u64;
    let mut v120: u64 = v119 & (2048 as u64);
    let mut v121: u64 = v118 | v116;
    let mut v122: u64 = v121 | v120;
    let mut v123: u64 = v122 | v115;
    *v29 = v123;
    *v30 = 2245 as u64;
    return v93;
}
pub(crate) unsafe fn temari_spc_key_setup_2e3100(ctx: *mut super::prefix_context, 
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
        .offset((80 as u64 as isize * 1 as isize) as isize)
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
    let mut v12: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v13: u64 = *v12;
    let mut v14: u32 = v7 as u32;
    let mut v15: u32 = v14.wrapping_mul(5621u32);
    let mut v16: u32 = v15.wrapping_add(1772588668u32);
    let mut v17: u64 = v16 as u64;
    let mut v18: u64 = v9.wrapping_mul(v17);
    let mut v19: u64 = v18 >> 44 as u64;
    let mut v20: u32 = v19 as u32;
    let mut v21: u32 = v20.wrapping_mul(4294961144u32);
    let mut v22: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u32 = v21.wrapping_add(v16);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v23.wrapping_add(v25);
    let mut v27: u64 = prefix_read_sized::<1>(ctx, v26);
    let mut v28: u32 = v27 as u32;
    let mut v29: u32 = v28 & 255u32;
    let mut v30: u32 = v29 ^ 4286576619u32;
    let mut v31: u32 = v28 << 1 as u64;
    let mut v32: u32 = v31 & 434u32;
    let mut v33: u32 = v32 ^ 32u32;
    let mut v34: u32 = v33.wrapping_add(v30);
    let mut v35: u32 = v34.wrapping_mul(6419u32);
    let mut v36: u32 = v35.wrapping_add(2364728066u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u32 = v41.wrapping_add(v36);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v45 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v43);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u32 = v48 as u32;
    let mut v50: u32 = v49 & 255u32;
    let mut v51: u32 = v49 << 1 as u64;
    let mut v52: u32 = (v49 as u64 >> 8 as u64)
        as u32;
    let mut v53: u32 = v52 & 255u32;
    let mut v54: u32 = v50 ^ 194u32;
    let mut v55: u32 = v51 & 74u32;
    let mut v56: u32 = v54.wrapping_sub(v55);
    let mut v57: u32 = v56.wrapping_add(3271313445u32);
    let mut v58: u32 = v57 ^ 1178419555u32;
    let mut v59: u32 = v58 << 1 as u64;
    let mut v60: u32 = v59 & 134353182u32;
    let mut v61: u32 = v58.wrapping_add(3459365007u32);
    let mut v62: u32 = v61.wrapping_sub(v60);
    let mut v63: u32 = v62 ^ 1257287999u32;
    let mut v64: u32 = v63.wrapping_mul(5621u32);
    let mut v65: u32 = (v49 as u64 >> 16 as u64)
        as u32;
    let mut v66: u32 = v65 & 255u32;
    let mut v67: u32 = v66 ^ 158u32;
    let mut v68: u32 = v63.wrapping_mul(11242u32);
    let mut v69: u32 = v67 << 1 as u64;
    let mut v70: u32 = v69 & 72u32;
    let mut v71: u32 = v64 ^ 703290878u32;
    let mut v72: u32 = v67.wrapping_add(838197284u32);
    let mut v73: u32 = v72.wrapping_sub(v70);
    let mut v74: u32 = v73 ^ 300327236u32;
    let mut v75: u32 = v74 << 1 as u64;
    let mut v76: u32 = v68 & 1406581756u32;
    let mut v77: u32 = v75 & 2386206u32;
    let mut v78: u32 = v74.wrapping_add(89306255u32);
    let mut v79: u32 = v78.wrapping_sub(v77);
    let mut v80: u32 = v76.wrapping_add(3623704876u32);
    let mut v81: u32 = v80.wrapping_add(v71);
    let mut v82: u32 = v79 ^ 625079710u32;
    let mut v83: u32 = v82.wrapping_mul(5621u32);
    let mut v84: u32 = v82.wrapping_mul(11242u32);
    let mut v85: u64 = v81 as u64;
    let mut v86: u64 = v9.wrapping_mul(v85);
    let mut v87: u32 = v53 ^ 90u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 100u32;
    let mut v90: u32 = v83 ^ 4276084463u32;
    let mut v91: u32 = v87.wrapping_add(1107872050u32);
    let mut v92: u32 = v91.wrapping_sub(v89);
    let mut v93: u32 = v92 ^ 43632950u32;
    let mut v94: u32 = v84 & 4257201630u32;
    let mut v95: u32 = v93 << 1 as u64;
    let mut v96: u32 = v95 & 134102u32;
    let mut v97: u64 = v86 >> 44 as u64;
    let mut v98: u32 = v93.wrapping_add(675894763u32);
    let mut v99: u32 = v98.wrapping_sub(v96);
    let mut v100: u32 = v90.wrapping_add(50911291u32);
    let mut v101: u32 = v100.wrapping_add(v94);
    let mut v102: u32 = v99 ^ 1759008106u32;
    let mut v103: u64 = v101 as u64;
    let mut v104: u64 = v9.wrapping_mul(v103);
    let mut v105: u32 = (v49 as u64 >> 24 as u64)
        as u32;
    let mut v106: u32 = v105 ^ 77u32;
    let mut v107: u32 = v106.wrapping_mul(5621u32);
    let mut v108: u32 = v107 ^ 4290723817u32;
    let mut v109: u64 = v104 >> 44 as u64;
    let mut v110: u32 = v106.wrapping_mul(11242u32);
    let mut v111: u32 = v110 & 4095954u32;
    let mut v112: u32 = v111.wrapping_add(36271937u32);
    let mut v113: u32 = v112.wrapping_add(v108);
    let mut v114: u32 = v109 as u32;
    let mut v115: u32 = v114.wrapping_mul(4294961144u32);
    let mut v116: u64 = v113 as u64;
    let mut v117: u64 = v9.wrapping_mul(v116);
    let mut v118: u64 = v117 >> 44 as u64;
    let mut v119: u32 = v118 as u32;
    let mut v120: u32 = v119.wrapping_mul(4294961144u32);
    let mut v121: u32 = v97 as u32;
    let mut v122: u32 = v121.wrapping_mul(4294961144u32);
    let mut v123: u32 = v120.wrapping_add(v113);
    let mut v124: u64 = v123 as u64;
    let mut v125: u32 = v102.wrapping_mul(5621u32);
    let mut v126: u32 = v125 ^ 1608113967u32;
    let mut v127: u32 = v115.wrapping_add(v101);
    let mut v128: u64 = v127 as u64;
    let mut v129: u32 = v102.wrapping_mul(11242u32);
    let mut v130: u32 = v129 & 1068744286u32;
    let mut v131: u32 = v126.wrapping_add(2718881787u32);
    let mut v132: u32 = v131.wrapping_add(v130);
    let mut v133: u32 = v122.wrapping_add(v81);
    let mut v134: u64 = v133 as u64;
    let mut v135: u64 = v132 as u64;
    let mut v136: u64 = v9.wrapping_mul(v135);
    let mut v137: u64 = v136 >> 44 as u64;
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138.wrapping_mul(4294961144u32);
    let mut v140: u64 = v23.wrapping_add(v128);
    let mut v141: u64 = prefix_read_sized::<1>(ctx, v140);
    let mut v142: u64 = v23.wrapping_add(v124);
    let mut v143: u64 = prefix_read_sized::<1>(ctx, v142);
    let mut v144: u32 = v139.wrapping_add(v132);
    let mut v145: u64 = v144 as u64;
    let mut v146: u64 = v23.wrapping_add(v145);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u64 = v23.wrapping_add(v134);
    let mut v149: u64 = prefix_read_sized::<1>(ctx, v148);
    let mut v150: u32 = v149 as u32;
    let mut v151: u32 = v150 & 255u32;
    let mut v152: u32 = v151 ^ 50u32;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 328u32;
    let mut v155: u32 = 0u32.wrapping_sub(v154);
    let mut v156: u32 = v152.wrapping_add(1052884900u32);
    let mut v157: u32 = v156.wrapping_sub(v154);
    let mut v158: u32 = v157 ^ 1052884900u32;
    let mut v159: u32 = v147 as u32;
    let mut v160: u32 = v159 & 255u32;
    let mut v161: u32 = v160 ^ 50u32;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v162 & 232u32;
    let mut v164: u32 = v161.wrapping_add(237656948u32);
    let mut v165: u32 = v164.wrapping_sub(v163);
    let mut v166: u32 = v165 ^ 237656948u32;
    let mut v167: u32 = v141 as u32;
    let mut v168: u32 = v167 & 255u32;
    let mut v169: u32 = v168 ^ 50u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 232u32;
    let mut v172: u32 = v169.wrapping_sub(v171);
    let mut v173: u32 = v172 << 8 as u64;
    let mut v174: u32 = v173.wrapping_add(1348432896u32);
    let mut v175: u32 = v174 ^ 1348432896u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 1444162048u32;
    let mut v178: u32 = v175.wrapping_add(722081128u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v179 ^ 722081128u32;
    let mut v181: u32 = v143 as u32;
    let mut v182: u32 = v181 & 255u32;
    let mut v183: u32 = v182 ^ 50u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 222u32;
    let mut v186: u32 = v183.wrapping_sub(v185);
    let mut v187: u32 = v186 << 16 as u64;
    let mut v188: u32 = v187.wrapping_add(2976841728u32);
    let mut v189: u32 = v188 ^ 2976841728u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 1503002624u32;
    let mut v192: u32 = v189.wrapping_add(1825248607u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v193 ^ 1825248607u32;
    let mut v195: u32 = v194 | v180;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 369273660u32;
    let mut v198: u32 = v195.wrapping_add(184636830u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v199 ^ 184636830u32;
    let mut v201: u32 = v200 | v166;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 13215820u32;
    let mut v204: u32 = v201.wrapping_sub(v203);
    let mut v205: u32 = v204 << 8 as u64;
    let mut v206: u32 = v205.wrapping_add(1691624960u32);
    let mut v207: u32 = v206 ^ 1691624960u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 329808896u32;
    let mut v210: u32 = v207.wrapping_add(164904467u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u32 = v211 ^ 164904467u32;
    let mut v213: u32 = v212 | v158;
    let mut v214: u32 = v213.wrapping_add(1307565876u32);
    let mut v215: u32 = v213 << 1 as u64;
    let mut v216: u32 = v215 & 2615131752u32;
    let mut v217: u32 = v214.wrapping_sub(v216);
    let mut v218: u64 = v217 as u64;
    let mut v219: u64 = v7 & (4294967295 as u64);
    let mut v220: u8 = ((v219 == (1883179047 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v221: u64 = v7.wrapping_add(1 as u64);
    let mut v222: u32 = v14.wrapping_mul(6419u32);
    let mut v223: u32 = v222.wrapping_add(2244488390u32);
    let mut v224: u64 = v223 as u64;
    let mut v225: u64 = v224
        .wrapping_mul(125400505 as u64);
    let mut v226: u64 = v225 >> 40 as u64;
    let mut v227: u32 = v226 as u32;
    let mut v228: u32 = v227.wrapping_mul(4294958528u32);
    let mut v229: u32 = v228.wrapping_add(v223);
    let mut v230: u64 = v229 as u64;
    let mut v231: u64 = v155 as u64;
    let mut v232: u64 = v221 & (4294967295 as u64);
    let mut v233: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v234: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v235: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v236: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v237: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v238: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v239: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v240: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v241: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v242: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v243: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v244: u32 = (if v220 as i32 != 0 {
        3 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v245: u64 = v244 as u64;
    let mut v246: u32 = v220 as u32;
    let mut v247: u32 = v5 as u32;
    let mut v248: u32 = v246.wrapping_add(v247);
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = v230 << 2 as u64;
    let mut v251: u64 = v250.wrapping_add(v43);
    prefix_write_sized::<4>(ctx, v251, v218);
    let mut v253: u64 = v248 as i32 as u64;
    let mut v254: u64 = v253 << 2 as u64;
    let mut v255: u64 = v254.wrapping_add(v233);
    let mut v256: u64 = prefix_read_sized::<4>(ctx, v255);
    let mut v257: u64 = v256 << 32 as u64;
    let mut v258: u64 = (v257 as i64 >> 32 as u64)
        as u64;
    let mut v259: u64 = v258.wrapping_add(v13);
    let mut v260: u32 = v247.wrapping_sub(v244);
    let mut v261: u8 = ((v244 > v247) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v262: u32 = v260 ^ 4294967295u32;
    let mut v263: u32 = v262 & v247;
    let mut v264: u8 = ((v244 == v247) as i32 as u8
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
    *v243 = v231;
    *v242 = v218;
    *v241 = v245;
    *v240 = v249;
    *v239 = v226;
    *v0 = v1;
    *v2 = v3;
    *v4 = v272;
    *v238 = v134;
    *v6 = v232;
    *v237 = v233;
    *v8 = v9;
    *v236 = v43;
    *v10 = v11;
    *v12 = v13;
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
    *v235 = v304;
    *v234 = 2245 as u64;
    let mut v307: u64 = v259.wrapping_sub(p1);
    return v307;
}
pub(crate) unsafe fn temari_spc_key_setup_2e3453(ctx: *mut super::prefix_context, 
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v7
        .wrapping_add(18446744073709546440 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v11.wrapping_add(1 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v7
        .wrapping_add(18446744073709541112 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v7
        .wrapping_add(18446744073709541120 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v7
        .wrapping_add(18446744073709541376 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v7
        .wrapping_add(18446744073709541360 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56.wrapping_sub(v21);
    let mut v58: u64 = v57 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v58);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(3869 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64 & 255u32;
    let mut v66: u64 = v61
        .wrapping_add(4165 as u64);
    let mut v67: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68 & 255u32;
    let mut v70: u32 = v69 ^ 50u32;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 296u32;
    let mut v73: u32 = v70.wrapping_sub(v72);
    let mut v74: u32 = v73 << 16 as u64;
    let mut v75: u32 = v65 ^ 50u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 368u32;
    let mut v78: u32 = v75.wrapping_sub(v77);
    let mut v79: u32 = v78.wrapping_add(1416204216u32);
    let mut v80: u32 = v74.wrapping_add(2694053888u32);
    let mut v81: u32 = v80 ^ 2694053888u32;
    let mut v82: u32 = v80 << 1 as u64;
    let mut v83: u32 = v82 & 2417098752u32;
    let mut v84: u32 = v79 << 8 as u64;
    let mut v85: u32 = v84 ^ 1771026432u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 19040768u32;
    let mut v88: u32 = v85.wrapping_add(9520623u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u64 = v61
        .wrapping_add(5993 as u64);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v90);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 & 255u32;
    let mut v94: u32 = v81.wrapping_add(1208587313u32);
    let mut v95: u32 = v94.wrapping_sub(v83);
    let mut v96: u32 = v95 ^ 1208587313u32;
    let mut v97: u32 = v89 ^ 9520623u32;
    let mut v98: u32 = v97 | v96;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 1410792472u32;
    let mut v101: u32 = v98.wrapping_add(705396236u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u32 = v102 ^ 705396236u32;
    let mut v104: u32 = v79 ^ 1416204216u32;
    let mut v105: u32 = v103 | v104;
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v106 & 14590248u32;
    let mut v108: u32 = v105.wrapping_sub(v107);
    let mut v109: u32 = v108 << 8 as u64;
    let mut v110: u32 = v109.wrapping_add(1867551744u32);
    let mut v111: u32 = v110 ^ 1867551744u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 3648948224u32;
    let mut v114: u32 = v111.wrapping_add(1824474123u32);
    let mut v115: u32 = v114.wrapping_sub(v113);
    let mut v116: u32 = v93 ^ 50u32;
    let mut v117: u32 = v116 << 1 as u64;
    let mut v118: u32 = v117 & 338u32;
    let mut v119: u32 = v116.wrapping_add(1495789993u32);
    let mut v120: u32 = v119.wrapping_sub(v118);
    let mut v121: u32 = v115 ^ 1824474123u32;
    let mut v122: u32 = v120 ^ 1495789993u32;
    let mut v123: u32 = v121 | v122;
    let mut v124: u64 = v123 as u64;
    let mut v125: u32 = v123 << 1 as u64;
    let mut v126: u64 = v125 as u64;
    let mut v127: u64 = v11 << 32 as u64;
    let mut v128: u64 = (v127 as i64 >> 30 as u64)
        as u64;
    let mut v129: u64 = v128.wrapping_add(v15);
    let mut v130: u64 = prefix_read_sized::<4>(ctx, v129);
    let mut v131: u64 = v130 << 32 as u64;
    let mut v132: u64 = (v131 as i64 >> 32 as u64)
        as u64;
    let mut v133: u64 = p1
        .wrapping_add(3028051 as u64);
    let mut v134: u64 = v132.wrapping_add(v133);
    let mut v135: u8 = ((v134 < v133) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v136: u64 = (18446744073706523564 as u64)
        .wrapping_sub(p1);
    let mut v137: u64 = v136 ^ v132;
    let mut v138: u64 = v134 ^ v133;
    let mut v139: u64 = v138 & v137;
    let mut v140: u8 = ((v134 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v141: u8 = v134 as u8;
    let mut v142: u8 = (v141 as u64 >> 4 as u64)
        as u8;
    let mut v143: u8 = v142 ^ v141;
    let mut v144: u8 = (v143 as u64 >> 2 as u64)
        as u8;
    let mut v145: u8 = v144 ^ v143;
    let mut v146: u8 = (v145 as u64 >> 1 as u64)
        as u8;
    let mut v147: u8 = v146 ^ v145;
    let mut v148: u64 = p1
        .wrapping_add(3028448 as u64);
    let mut v149: u64 = v134.wrapping_sub(p1);
    *p0 = v132;
    *v0 = v1;
    *v2 = 1580713580 as u64;
    *v3 = v148;
    *v4 = v134;
    *v5 = v61;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v126;
    *v13 = v124;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v33;
    let mut v166: u8 = v147 << 2 as u64;
    let mut v167: u8 = v166 & 4u8;
    let mut v168: u8 = v135;
    let mut v169: u8 = v167 | v168;
    let mut v170: u8 = v169 ^ 4u8;
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 = (if v140 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v173: u64 = v134 >> 56 as u64;
    let mut v174: u64 = v173 & (128 as u64);
    let mut v175: u64 = v139 >> 52 as u64;
    let mut v176: u64 = v175 & (2048 as u64);
    let mut v177: u64 = v174 | v172;
    let mut v178: u64 = v177 | v176;
    let mut v179: u64 = v178 | v171;
    *v23 = v179;
    *v24 = 2245 as u64;
    return v149;
}
pub(crate) unsafe fn temari_spc_key_setup_2e35e0(ctx: *mut super::prefix_context, 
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
    let mut v24: u32 = v1 as u32;
    let mut v25: u32 = v24.wrapping_mul(6419u32);
    let mut v26: u32 = v25.wrapping_add(2451714841u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(125400505 as u64);
    let mut v29: u64 = v28 >> 40 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294958528u32);
    let mut v32: u32 = v26.wrapping_add(v31);
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = v25.wrapping_add(2443466426u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u32 = v34.wrapping_add(v39);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v5
        .wrapping_add(18446744073709551096 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v41 << 2 as u64;
    let mut v45: u64 = v43.wrapping_add(v44);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v33 << 2 as u64;
    let mut v49: u64 = v43.wrapping_add(v48);
    prefix_write_sized::<4>(ctx, v49, v47);
    let mut v51: u64 = v1 & (4294967295 as u64);
    let mut v52: u8 = ((v51 == (1580713835 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u64 = v1.wrapping_add(1 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u32 = v23 as u32;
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
    let mut v61: u32 = v52 as u32;
    let mut v62: u64 = (if v52 as i32 != 0 {
        14 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v23.wrapping_add(v62);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u32 = v55.wrapping_add(v61);
    let mut v66: u64 = v65 as u64;
    let mut v67: u64 = v65 as i32 as u64;
    let mut v68: u64 = v67 << 2 as u64;
    let mut v69: u64 = v68.wrapping_add(v15);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v3);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v3 ^ v72;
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
    *v60 = v43;
    *v0 = v54;
    *v2 = v3;
    *v59 = v66;
    *v58 = v33;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v64;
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
pub(crate) unsafe fn temari_spc_key_setup_2e3668(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v18
        .wrapping_add(1010999720 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709541264 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v16 & (2021999440 as u64);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<4>(ctx, v35, v34);
    let mut v37: u64 = v27 << 32 as u64;
    let mut v38: u64 = v27
        .wrapping_add(4294967293 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = (v37 as i64 >> 30 as u64)
        as u64;
    let mut v41: u64 = v40.wrapping_add(v20);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 32 as u64)
        as u64;
    let mut v45: u64 = p1
        .wrapping_add(3028584 as u64);
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u8 = ((v46 < v45) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = (18446744073706523031 as u64)
        .wrapping_sub(p1);
    let mut v49: u64 = v48 ^ v44;
    let mut v50: u64 = v46 ^ v45;
    let mut v51: u64 = v50 & v49;
    let mut v52: u8 = ((v46 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u8 = v46 as u8;
    let mut v54: u8 = (v53 as u64 >> 4 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (v55 as u64 >> 2 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    let mut v58: u8 = (v57 as u64 >> 1 as u64) as u8;
    let mut v59: u8 = v58 ^ v57;
    let mut v60: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v46.wrapping_sub(p1);
    *p0 = v44;
    *v0 = v1;
    *v2 = v46;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v34;
    *v17 = v31;
    *v19 = 1024354301 as u64;
    *v21 = v22;
    *v23 = v61;
    *v24 = v25;
    *v26 = v39;
    let mut v79: u8 = v59 << 2 as u64;
    let mut v80: u8 = v79 & 4u8;
    let mut v81: u8 = v47;
    let mut v82: u8 = v80 | v81;
    let mut v83: u8 = v82 ^ 4u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v46 >> 56 as u64;
    let mut v87: u64 = v86 & (128 as u64);
    let mut v88: u64 = v51 >> 52 as u64;
    let mut v89: u64 = v88 & (2048 as u64);
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v28 = v92;
    *v29 = 2245 as u64;
    return v62;
}
pub(crate) unsafe fn temari_spc_key_setup_2e36b0(ctx: *mut super::prefix_context, 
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
    let mut v13: u64 = *v12;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v22, v19);
    let mut v24: u32 = v13 as u32;
    let mut v25: u32 = v24.wrapping_mul(5621u32);
    let mut v26: u32 = v25.wrapping_add(1681811875u32);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v27
        .wrapping_mul(2859588109 as u64);
    let mut v29: u64 = v28 >> 44 as u64;
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30.wrapping_mul(4294961144u32);
    let mut v32: u32 = v31.wrapping_add(v26);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v6
        .wrapping_add(18446744073709551304 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35.wrapping_add(v33);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38 & 255u32;
    let mut v40: u32 = v39 ^ 4283431141u32;
    let mut v41: u32 = v38 << 1 as u64;
    let mut v42: u32 = v41 & 430u32;
    let mut v43: u32 = v42 ^ 36u32;
    let mut v44: u32 = v43.wrapping_add(v40);
    let mut v45: u32 = v44.wrapping_mul(6419u32);
    let mut v46: u32 = v45.wrapping_add(1052670257u32);
    let mut v47: u64 = v46 as u64;
    let mut v48: u64 = v47
        .wrapping_mul(125400505 as u64);
    let mut v49: u64 = v48 >> 40 as u64;
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = v50.wrapping_mul(4294958528u32);
    let mut v52: u32 = v51.wrapping_add(v46);
    let mut v53: u64 = v52 as u64;
    let mut v54: u64 = v6
        .wrapping_add(18446744073709551096 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v6
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v53 << 2 as u64;
    let mut v59: u64 = v58.wrapping_add(v55);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(3998 as u64);
    let mut v64: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v65: u64 = v64 & (255 as u64);
    let mut v66: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v66, v65);
    let mut v68: u64 = v6
        .wrapping_add(18446744073709551552 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(3558 as u64);
    let mut v71: u64 = prefix_read_sized::<1>(ctx, v70);
    let mut v72: u64 = v71 & (255 as u64);
    let mut v73: u64 = v6
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v73, v72);
    let mut v75: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v76
        .wrapping_add(3338 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u64 = v78 & (255 as u64);
    let mut v80: u64 = v6
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v80, v79);
    let mut v82: u32 = v60 as u32;
    let mut v83: u32 = v82 & 255u32;
    let mut v84: u32 = (v82 as u64 >> 8 as u64)
        as u32;
    let mut v85: u32 = v84 & 255u32;
    let mut v86: u32 = v83 ^ 237u32;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 106u32;
    let mut v89: u32 = v86.wrapping_add(1434502965u32);
    let mut v90: u32 = v89.wrapping_sub(v88);
    let mut v91: u32 = v90 ^ 479645045u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 268497486u32;
    let mut v94: u32 = v91.wrapping_add(248019239u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u32 = v85 ^ 227u32;
    let mut v97: u32 = v96 << 1 as u64;
    let mut v98: u32 = v97 & 172u32;
    let mut v99: u32 = v95 ^ 1205760958u32;
    let mut v100: u32 = v96.wrapping_add(579087958u32);
    let mut v101: u32 = v100.wrapping_sub(v98);
    let mut v102: u32 = v101 ^ 50739046u32;
    let mut v103: u32 = v99.wrapping_mul(5621u32);
    let mut v104: u32 = v102 << 1 as u64;
    let mut v105: u32 = v104 & 1090528096u32;
    let mut v106: u32 = v99.wrapping_mul(11242u32);
    let mut v107: u32 = v102.wrapping_add(950867376u32);
    let mut v108: u32 = v107.wrapping_sub(v105);
    let mut v109: u32 = v108 ^ 422513852u32;
    let mut v110: u32 = (v82 as u64 >> 16 as u64)
        as u32;
    let mut v111: u32 = v110 & 255u32;
    let mut v112: u32 = v103 ^ 2948587002u32;
    let mut v113: u32 = v111 ^ 123u32;
    let mut v114: u32 = v113 << 1 as u64;
    let mut v115: u32 = v114 & 388u32;
    let mut v116: u32 = v106 & 1602206708u32;
    let mut v117: u32 = v113.wrapping_add(1166226370u32);
    let mut v118: u32 = v117.wrapping_sub(v115);
    let mut v119: u32 = v109.wrapping_mul(5621u32);
    let mut v120: u32 = v119 ^ 1811890174u32;
    let mut v121: u32 = v109.wrapping_mul(11242u32);
    let mut v122: u32 = v121 & 1476296700u32;
    let mut v123: u32 = v118 ^ 14897490u32;
    let mut v124: u32 = v112.wrapping_add(1378408752u32);
    let mut v125: u32 = v124.wrapping_add(v116);
    let mut v126: u32 = v123 << 1 as u64;
    let mut v127: u32 = v126 & 176195908u32;
    let mut v128: u32 = v122.wrapping_add(2515105580u32);
    let mut v129: u32 = v128.wrapping_add(v120);
    let mut v130: u32 = v123.wrapping_add(390481058u32);
    let mut v131: u32 = v130.wrapping_sub(v127);
    let mut v132: u32 = v131 ^ 1378231974u32;
    let mut v133: u32 = v132.wrapping_mul(5621u32);
    let mut v134: u64 = v129 as u64;
    let mut v135: u64 = v134
        .wrapping_mul(2859588109 as u64);
    let mut v136: u32 = v133 ^ 3657096671u32;
    let mut v137: u32 = v132.wrapping_mul(11242u32);
    let mut v138: u32 = v137 & 871742398u32;
    let mut v139: u32 = v136.wrapping_add(669899083u32);
    let mut v140: u32 = v139.wrapping_add(v138);
    let mut v141: u64 = v140 as u64;
    let mut v142: u64 = v141
        .wrapping_mul(2859588109 as u64);
    let mut v143: u64 = v142 >> 44 as u64;
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = v144.wrapping_mul(4294961144u32);
    let mut v146: u32 = v145.wrapping_add(v140);
    let mut v147: u64 = v146 as u64;
    let mut v148: u32 = (v82 as u64 >> 24 as u64)
        as u32;
    let mut v149: u32 = v148 ^ 77u32;
    let mut v150: u32 = v149.wrapping_mul(5621u32);
    let mut v151: u32 = v150 ^ 393717631u32;
    let mut v152: u64 = v135 >> 44 as u64;
    let mut v153: u32 = v149.wrapping_mul(11242u32);
    let mut v154: u32 = v153 & 3100414u32;
    let mut v155: u32 = v151.wrapping_add(3933278123u32);
    let mut v156: u32 = v155.wrapping_add(v154);
    let mut v157: u32 = v152 as u32;
    let mut v158: u32 = v157.wrapping_mul(4294961144u32);
    let mut v159: u64 = v156 as u64;
    let mut v160: u64 = v159
        .wrapping_mul(2859588109 as u64);
    let mut v161: u64 = v160 >> 44 as u64;
    let mut v162: u32 = v161 as u32;
    let mut v163: u32 = v162.wrapping_mul(4294961144u32);
    let mut v164: u64 = v35.wrapping_add(v147);
    let mut v165: u64 = prefix_read_sized::<1>(ctx, v164);
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 & 255u32;
    let mut v168: u32 = v163.wrapping_add(v156);
    let mut v169: u64 = v168 as u64;
    let mut v170: u64 = v35.wrapping_add(v169);
    let mut v171: u64 = prefix_read_sized::<1>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u32 = v172 & 255u32;
    let mut v174: u32 = v173 ^ 50u32;
    let mut v175: u32 = v158.wrapping_add(v129);
    let mut v176: u64 = v175 as u64;
    let mut v177: u32 = v174 << 1 as u64;
    let mut v178: u32 = v177 & 388u32;
    let mut v179: u32 = v174.wrapping_sub(v178);
    let mut v180: u32 = v179 << 16 as u64;
    let mut v181: u32 = v167 ^ 50u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 294u32;
    let mut v184: u64 = v35.wrapping_add(v176);
    let mut v185: u64 = prefix_read_sized::<1>(ctx, v184);
    let mut v186: u32 = v185 as u32;
    let mut v187: u32 = v186 & 255u32;
    let mut v188: u32 = v181.wrapping_sub(v183);
    let mut v189: u32 = v188 << 8 as u64;
    let mut v190: u32 = v180.wrapping_add(1170341888u32);
    let mut v191: u32 = v190 ^ 1170341888u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 9175040u32;
    let mut v194: u32 = v191.wrapping_add(4616208u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u32 = v189.wrapping_add(2734920448u32);
    let mut v197: u32 = v196 ^ 2734920448u32;
    let mut v198: u32 = v197 << 1 as u64;
    let mut v199: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    let mut v200: u64 = prefix_read_sized::<8>(ctx, v199);
    let mut v201: u64 = v200
        .wrapping_add(2132 as u64);
    let mut v202: u64 = prefix_read_sized::<1>(ctx, v201);
    let mut v203: u64 = v202 & (255 as u64);
    let mut v204: u32 = v198 & 460043776u32;
    let mut v205: u32 = v197.wrapping_add(230022096u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u32 = v187 ^ 50u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 72u32;
    let mut v210: u32 = v207.wrapping_add(1798471716u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u64 = v16
        .wrapping_add(4529 as u64);
    let mut v213: u64 = prefix_read_sized::<1>(ctx, v212);
    let mut v214: u64 = v213 & (255 as u64);
    let mut v215: u64 = v6
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v215, v214);
    let mut v217: u32 = v195 ^ 4616208u32;
    let mut v218: u32 = v206 ^ 230022096u32;
    let mut v219: u32 = v217 | v218;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 3463920984u32;
    let mut v222: u32 = v219.wrapping_add(1731960492u32);
    let mut v223: u32 = v222.wrapping_sub(v221);
    let mut v224: u64 = v125 as u64;
    let mut v225: u64 = v224
        .wrapping_mul(2859588109 as u64);
    let mut v226: u64 = v225 >> 44 as u64;
    let mut v227: u32 = v226 as u32;
    let mut v228: u32 = v227.wrapping_mul(4294961144u32);
    let mut v229: u32 = v228.wrapping_add(v125);
    let mut v230: u64 = v229 as u64;
    let mut v231: u32 = v223 ^ 1731960492u32;
    let mut v232: u32 = v211 ^ 1798471716u32;
    let mut v233: u32 = v231 | v232;
    let mut v234: u64 = v35.wrapping_add(v230);
    let mut v235: u64 = prefix_read_sized::<1>(ctx, v234);
    let mut v236: u32 = v235 as u32;
    let mut v237: u32 = v236 & 255u32;
    let mut v238: u32 = v233 << 1 as u64;
    let mut v239: u32 = v238 & 298544u32;
    let mut v240: u32 = v233.wrapping_sub(v239);
    let mut v241: u32 = v24.wrapping_mul(6419u32);
    let mut v242: u32 = v240 << 8 as u64;
    let mut v243: u32 = v242.wrapping_add(38213632u32);
    let mut v244: u32 = v243 ^ 38213632u32;
    let mut v245: u32 = v244 << 1 as u64;
    let mut v246: u32 = v245 & 2720102912u32;
    let mut v247: u32 = v241.wrapping_add(300888055u32);
    let mut v248: u64 = v247 as u64;
    let mut v249: u64 = v248
        .wrapping_mul(125400505 as u64);
    let mut v250: u64 = v249 >> 40 as u64;
    let mut v251: u32 = v250 as u32;
    let mut v252: u32 = v251.wrapping_mul(4294958528u32);
    let mut v253: u32 = v252.wrapping_add(v247);
    let mut v254: u64 = v253 as u64;
    let mut v255: u32 = v244.wrapping_add(1360051654u32);
    let mut v256: u32 = v255.wrapping_sub(v246);
    let mut v257: u32 = v237 ^ 50u32;
    let mut v258: u32 = v257 << 1 as u64;
    let mut v259: u32 = v258 & 64u32;
    let mut v260: u64 = v76
        .wrapping_add(3983 as u64);
    let mut v261: u64 = prefix_read_sized::<1>(ctx, v260);
    let mut v262: u64 = v261 & (255 as u64);
    let mut v263: u32 = v257.wrapping_add(1832215072u32);
    let mut v264: u32 = v263.wrapping_sub(v259);
    let mut v265: u64 = v6
        .wrapping_add(18446744073709551360 as u64);
    let mut v266: u64 = prefix_read_sized::<8>(ctx, v265);
    let mut v267: u64 = v266
        .wrapping_add(5409 as u64);
    let mut v268: u64 = prefix_read_sized::<1>(ctx, v267);
    let mut v269: u64 = v268 & (255 as u64);
    let mut v270: u32 = v256 ^ 1360051654u32;
    let mut v271: u32 = v264 ^ 1832215072u32;
    let mut v272: u32 = v270 | v271;
    let mut v273: u32 = v272 << 1 as u64;
    let mut v274: u32 = v273 & 2615131752u32;
    let mut v275: u32 = v272.wrapping_add(1307565876u32);
    let mut v276: u32 = v275.wrapping_sub(v274);
    let mut v277: u64 = v276 as u64;
    let mut v278: u64 = v6
        .wrapping_add(18446744073709551392 as u64);
    let mut v279: u64 = prefix_read_sized::<8>(ctx, v278);
    let mut v280: u64 = v279
        .wrapping_add(3050 as u64);
    let mut v281: u64 = prefix_read_sized::<1>(ctx, v280);
    let mut v282: u64 = v281 & (255 as u64);
    let mut v283: u64 = v69
        .wrapping_add(4218 as u64);
    let mut v284: u64 = prefix_read_sized::<1>(ctx, v283);
    let mut v285: u64 = v284 & (255 as u64);
    let mut v286: u64 = v6
        .wrapping_add(18446744073709550944 as u64);
    prefix_write_sized::<8>(ctx, v286, v285);
    let mut v288: u64 = v6
        .wrapping_add(18446744073709551368 as u64);
    let mut v289: u64 = prefix_read_sized::<8>(ctx, v288);
    let mut v290: u64 = v289
        .wrapping_add(3429 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u64 = v291 & (255 as u64);
    let mut v293: u64 = v6
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v293, v292);
    let mut v295: u64 = v6
        .wrapping_add(18446744073709551464 as u64);
    let mut v296: u64 = prefix_read_sized::<8>(ctx, v295);
    let mut v297: u64 = v296
        .wrapping_add(3209 as u64);
    let mut v298: u64 = prefix_read_sized::<1>(ctx, v297);
    let mut v299: u64 = v298 & (255 as u64);
    let mut v300: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    let mut v301: u64 = prefix_read_sized::<8>(ctx, v300);
    let mut v302: u64 = v301
        .wrapping_add(5758 as u64);
    let mut v303: u64 = prefix_read_sized::<1>(ctx, v302);
    let mut v304: u64 = v303 & (255 as u64);
    let mut v305: u64 = v6
        .wrapping_add(18446744073709550920 as u64);
    prefix_write_sized::<8>(ctx, v305, v304);
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v308: u64 = v307
        .wrapping_add(5189 as u64);
    let mut v309: u64 = prefix_read_sized::<1>(ctx, v308);
    let mut v310: u64 = v309 & (255 as u64);
    let mut v311: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v311, v310);
    let mut v313: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v314: u64 = prefix_read_sized::<8>(ctx, v313);
    let mut v315: u64 = v314
        .wrapping_add(3634 as u64);
    let mut v316: u64 = prefix_read_sized::<1>(ctx, v315);
    let mut v317: u64 = v316 & (255 as u64);
    let mut v318: u64 = v6
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v318, v317);
    let mut v320: u64 = v69
        .wrapping_add(4696 as u64);
    let mut v321: u64 = prefix_read_sized::<1>(ctx, v320);
    let mut v322: u64 = v321 & (255 as u64);
    let mut v323: u64 = v6
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v323, v322);
    let mut v325: u64 = v16
        .wrapping_add(2898 as u64);
    let mut v326: u64 = prefix_read_sized::<1>(ctx, v325);
    let mut v327: u64 = v326 & (255 as u64);
    let mut v328: u64 = v6
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v328, v327);
    let mut v330: u64 = v296
        .wrapping_add(4658 as u64);
    let mut v331: u64 = prefix_read_sized::<1>(ctx, v330);
    let mut v332: u64 = v331 & (255 as u64);
    let mut v333: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v333, v332);
    let mut v335: u64 = v6
        .wrapping_add(18446744073709551264 as u64);
    let mut v336: u64 = prefix_read_sized::<8>(ctx, v335);
    let mut v337: u64 = v336
        .wrapping_add(3361 as u64);
    let mut v338: u64 = prefix_read_sized::<1>(ctx, v337);
    let mut v339: u64 = v338 & (255 as u64);
    let mut v340: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v340, v339);
    let mut v342: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    let mut v343: u64 = prefix_read_sized::<8>(ctx, v342);
    let mut v344: u64 = v343
        .wrapping_add(994 as u64);
    let mut v345: u64 = prefix_read_sized::<1>(ctx, v344);
    let mut v346: u64 = v345 & (255 as u64);
    let mut v347: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v347, v346);
    let mut v349: u64 = v314
        .wrapping_add(4423 as u64);
    let mut v350: u64 = prefix_read_sized::<1>(ctx, v349);
    let mut v351: u64 = v350 & (255 as u64);
    let mut v352: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v352, v351);
    let mut v354: u64 = v76
        .wrapping_add(4203 as u64);
    let mut v355: u64 = prefix_read_sized::<1>(ctx, v354);
    let mut v356: u64 = v355 & (255 as u64);
    let mut v357: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v358: u64 = v254 << 2 as u64;
    let mut v359: u64 = v357.wrapping_add(v358);
    prefix_write_sized::<4>(ctx, v359, v277);
    let mut v361: u32 = v24.wrapping_add(3270612996u32);
    let mut v362: u32 = v361 ^ 4259313663u32;
    let mut v363: u32 = v361 & 4259313663u32;
    let mut v364: u64 = v363 as u64;
    let mut v365: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v366: u32 = v24.wrapping_add(3270612740u32);
    let mut v367: u8 = ((v366 < 4294967040 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v368: u64 = (if v367 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v369: u64 = v365.wrapping_add(v368);
    let mut v370: u64 = v369 & (4294967295 as u64);
    let mut v371: u8 = ((v361 < 256 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v372: u32 = v365 as u32;
    let mut v373: u32 = v371 as u32;
    let mut v374: u32 = v372.wrapping_add(v373);
    let mut v375: u64 = v374 as u64;
    let mut v376: u32 = v363 << 1 as u64;
    let mut v377: u32 = v362.wrapping_add(1060007934u32);
    let mut v378: u32 = v377.wrapping_add(v376);
    let mut v379: u64 = v378 as u64;
    let mut v380: u64 = v374 as i32 as u64;
    let mut v381: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v382: u64 = v380 << 2 as u64;
    let mut v383: u64 = v381.wrapping_add(v382);
    let mut v384: u64 = prefix_read_sized::<4>(ctx, v383);
    let mut v385: u64 = v384 << 32 as u64;
    let mut v386: u64 = (v385 as i64 >> 32 as u64)
        as u64;
    let mut v387: u64 = p1
        .wrapping_add(3028656 as u64);
    let mut v388: u64 = v386.wrapping_add(v387);
    let mut v389: u8 = ((v388 < v386) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v390: u64 = (18446744073706522959 as u64)
        .wrapping_sub(p1);
    let mut v391: u64 = v390 ^ v386;
    let mut v392: u64 = v388 ^ v386;
    let mut v393: u64 = v392 & v391;
    let mut v394: u8 = ((v388 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v395: u8 = v388 as u8;
    let mut v396: u8 = (v395 as u64 >> 4 as u64)
        as u8;
    let mut v397: u8 = v396 ^ v395;
    let mut v398: u8 = (v397 as u64 >> 2 as u64)
        as u8;
    let mut v399: u8 = v398 ^ v397;
    let mut v400: u8 = (v399 as u64 >> 1 as u64)
        as u8;
    let mut v401: u8 = v400 ^ v399;
    *p0 = v388;
    *v0 = v203;
    *v1 = v387;
    *v2 = v364;
    *v3 = v327;
    *v4 = v375;
    *v5 = v6;
    *v7 = v8;
    *v9 = v299;
    *v10 = v356;
    *v11 = v269;
    *v12 = v379;
    *v14 = v262;
    *v15 = v16;
    *v17 = v282;
    *v18 = v370;
    let mut v418: u8 = v401 << 2 as u64;
    let mut v419: u8 = v418 & 4u8;
    let mut v420: u8 = v389;
    let mut v421: u8 = v419 | v420;
    let mut v422: u8 = v421 ^ 4u8;
    let mut v423: u64 = v422 as u64;
    let mut v424: u64 = (if v394 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v425: u64 = v388 >> 56 as u64;
    let mut v426: u64 = v425 & (128 as u64);
    let mut v427: u64 = v393 >> 52 as u64;
    let mut v428: u64 = v427 & (2048 as u64);
    let mut v429: u64 = v426 | v424;
    let mut v430: u64 = v429 | v428;
    let mut v431: u64 = v430 | v423;
    *v20 = v431;
    *v21 = 2245 as u64;
    let mut v434: u64 = v388.wrapping_sub(p1);
    return v434;
}
pub(crate) unsafe fn temari_spc_key_setup_2e3b9a(ctx: *mut super::prefix_context, 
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
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v26: u64 = v7
        .wrapping_add(18446744073709541264 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709551064 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u64 = v1 ^ (50 as u64);
    let mut v34: u64 = v1 << 1 as u64;
    let mut v35: u64 = v34 & (258 as u64);
    let mut v36: u64 = v33.wrapping_sub(v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u32 = v38 as u32;
    let mut v40: u32 = v39 ^ 50u32;
    let mut v41: u32 = v40 << 1 as u64;
    let mut v42: u32 = v41 & 224u32;
    let mut v43: u32 = v40.wrapping_sub(v42);
    let mut v44: u32 = v36 as u32;
    let mut v45: u32 = v44 << 16 as u64;
    let mut v46: u32 = v45.wrapping_add(1820393472u32);
    let mut v47: u32 = v46 ^ 1820393472u32;
    let mut v48: u32 = v47 << 1 as u64;
    let mut v49: u32 = v48 & 1031798784u32;
    let mut v50: u32 = v47.wrapping_add(515964219u32);
    let mut v51: u32 = v50.wrapping_sub(v49);
    let mut v52: u32 = v43 << 8 as u64;
    let mut v53: u32 = v52.wrapping_add(4102582272u32);
    let mut v54: u32 = v53 ^ 4102582272u32;
    let mut v55: u32 = v54 << 1 as u64;
    let mut v56: u32 = v55 & 2204468224u32;
    let mut v57: u32 = v54.wrapping_add(1102234250u32);
    let mut v58: u32 = v57.wrapping_sub(v56);
    let mut v59: u32 = v51 ^ 515964219u32;
    let mut v60: u32 = v58 ^ 1102234250u32;
    let mut v61: u32 = v60 | v59;
    let mut v62: u32 = v61 << 1 as u64;
    let mut v63: u32 = v62 & 2963697024u32;
    let mut v64: u32 = v61.wrapping_add(1481848512u32);
    let mut v65: u32 = v64.wrapping_sub(v63);
    let mut v66: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u32 = v68 ^ 50u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 84u32;
    let mut v72: u32 = v69.wrapping_add(1675475754u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u32 = v65 ^ 1481848512u32;
    let mut v75: u32 = v73 ^ 1675475754u32;
    let mut v76: u32 = v74 | v75;
    let mut v77: u32 = v76 << 1 as u64;
    let mut v78: u32 = v77 & 7406964u32;
    let mut v79: u32 = v76.wrapping_sub(v78);
    let mut v80: u32 = v79 << 8 as u64;
    let mut v81: u32 = v80.wrapping_add(3095575040u32);
    let mut v82: u32 = v81 ^ 3095575040u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v83 & 229095936u32;
    let mut v85: u32 = v82.wrapping_add(114548097u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v89 ^ 50u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 4294967248u32;
    let mut v93: u32 = v90.wrapping_add(1659319784u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v86 ^ 114548097u32;
    let mut v96: u32 = v94 ^ 1659319784u32;
    let mut v97: u32 = v95 | v96;
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = v7
        .wrapping_add(18446744073709546248 as u64);
    prefix_write_sized::<8>(ctx, v99, v98);
    let mut v101: u32 = v18 as u32;
    let mut v102: u32 = v101 ^ 50u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 234u32;
    let mut v105: u32 = v102.wrapping_sub(v104);
    let mut v106: u32 = v105 << 16 as u64;
    let mut v107: u32 = v106.wrapping_add(2339700736u32);
    let mut v108: u32 = v107 ^ 2339700736u32;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 3724935168u32;
    let mut v111: u32 = v108.wrapping_add(1862525966u32);
    let mut v112: u32 = v111.wrapping_sub(v110);
    let mut v113: u32 = v15 as u32;
    let mut v114: u32 = v113 << 8 as u64;
    let mut v115: u32 = v114 ^ 4294954240u32;
    let mut v116: u32 = v115.wrapping_add(3419537408u32);
    let mut v117: u32 = v116 ^ 3419537152u32;
    let mut v118: u32 = v117 << 1 as u64;
    let mut v119: u32 = v118 & 3324563456u32;
    let mut v120: u32 = v117.wrapping_add(1662281872u32);
    let mut v121: u32 = v120.wrapping_sub(v119);
    let mut v122: u32 = v112 ^ 1862525966u32;
    let mut v123: u32 = v121 ^ 1662281872u32;
    let mut v124: u32 = v122 | v123;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 = v125 & 3487527486u32;
    let mut v127: u32 = v124.wrapping_add(1743763743u32);
    let mut v128: u32 = v127.wrapping_sub(v126);
    let mut v129: u32 = v21 as u32;
    let mut v130: u32 = v129 ^ 50u32;
    let mut v131: u32 = v130 << 1 as u64;
    let mut v132: u32 = v131 & 252u32;
    let mut v133: u32 = v130.wrapping_add(2130725758u32);
    let mut v134: u32 = v133.wrapping_sub(v132);
    let mut v135: u32 = v128 ^ 1743763743u32;
    let mut v136: u32 = v134 ^ 2130725758u32;
    let mut v137: u32 = v135 | v136;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 7918026u32;
    let mut v140: u32 = v137.wrapping_sub(v139);
    let mut v141: u32 = v140 << 8 as u64;
    let mut v142: u32 = v141.wrapping_add(3160990976u32);
    let mut v143: u32 = v142 ^ 3160990976u32;
    let mut v144: u32 = v143 << 1 as u64;
    let mut v145: u32 = v144 & 778288128u32;
    let mut v146: u32 = v143.wrapping_add(389144318u32);
    let mut v147: u32 = v146.wrapping_sub(v145);
    let mut v148: u64 = v7
        .wrapping_add(18446744073709551104 as u64);
    let mut v149: u64 = prefix_read_sized::<8>(ctx, v148);
    let mut v150: u32 = v149 as u32;
    let mut v151: u32 = v150 ^ 50u32;
    let mut v152: u32 = v150 << 1 as u64;
    let mut v153: u32 = v152 & 18u32;
    let mut v154: u32 = v151.wrapping_add(1963605769u32);
    let mut v155: u32 = v154.wrapping_sub(v153);
    let mut v156: u32 = v147 ^ 389144318u32;
    let mut v157: u32 = v155 ^ 1963605769u32;
    let mut v158: u32 = v156 | v157;
    let mut v159: u64 = v158 as u64;
    let mut v160: u64 = v7
        .wrapping_add(18446744073709546232 as u64);
    prefix_write_sized::<8>(ctx, v160, v159);
    let mut v162: u32 = v11 as u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 216u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u64 = v7
        .wrapping_add(18446744073709550920 as u64);
    let mut v168: u64 = prefix_read_sized::<8>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169 ^ 50u32;
    let mut v171: u32 = v170 << 1 as u64;
    let mut v172: u32 = v171 & 320u32;
    let mut v173: u32 = v170.wrapping_sub(v172);
    let mut v174: u32 = v166 << 16 as u64;
    let mut v175: u32 = v174.wrapping_add(560726016u32);
    let mut v176: u32 = v175 ^ 560726016u32;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 3147563008u32;
    let mut v179: u32 = v176.wrapping_add(1573802489u32);
    let mut v180: u32 = v179.wrapping_sub(v178);
    let mut v181: u32 = v173 << 8 as u64;
    let mut v182: u32 = v181.wrapping_add(3805061120u32);
    let mut v183: u32 = v182 ^ 3805061120u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 3626226688u32;
    let mut v186: u32 = v183.wrapping_add(1813113597u32);
    let mut v187: u32 = v186.wrapping_sub(v185);
    let mut v188: u32 = v180 ^ 1573802489u32;
    let mut v189: u32 = v187 ^ 1813113597u32;
    let mut v190: u32 = v189 | v188;
    let mut v191: u32 = v190 << 1 as u64;
    let mut v192: u32 = v191 & 2336139876u32;
    let mut v193: u32 = v190.wrapping_add(1168069938u32);
    let mut v194: u32 = v193.wrapping_sub(v192);
    let mut v195: u64 = v7
        .wrapping_add(18446744073709551048 as u64);
    let mut v196: u64 = prefix_read_sized::<8>(ctx, v195);
    let mut v197: u32 = v196 as u32;
    let mut v198: u32 = v197 ^ 50u32;
    let mut v199: u32 = v198 << 1 as u64;
    let mut v200: u32 = v199 & 70u32;
    let mut v201: u32 = v198.wrapping_add(1193025571u32);
    let mut v202: u32 = v201.wrapping_sub(v200);
    let mut v203: u32 = v194 ^ 1168069938u32;
    let mut v204: u32 = v202 ^ 1193025571u32;
    let mut v205: u32 = v203 | v204;
    let mut v206: u32 = v205 << 1 as u64;
    let mut v207: u32 = v206 & 6469704u32;
    let mut v208: u32 = v205.wrapping_sub(v207);
    let mut v209: u32 = v208 << 8 as u64;
    let mut v210: u32 = v209.wrapping_add(2975605760u32);
    let mut v211: u32 = v210 ^ 2975605760u32;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v212 & 3278811136u32;
    let mut v214: u32 = v211.wrapping_add(1639405754u32);
    let mut v215: u32 = v214.wrapping_sub(v213);
    let mut v216: u64 = v7
        .wrapping_add(18446744073709550944 as u64);
    let mut v217: u64 = prefix_read_sized::<8>(ctx, v216);
    let mut v218: u32 = v217 as u32;
    let mut v219: u32 = v218 ^ 50u32;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 346u32;
    let mut v222: u32 = v219.wrapping_add(1133106349u32);
    let mut v223: u32 = v222.wrapping_sub(v221);
    let mut v224: u32 = v215 ^ 1639405754u32;
    let mut v225: u32 = v223 ^ 1133106349u32;
    let mut v226: u32 = v224 | v225;
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v7
        .wrapping_add(18446744073709549552 as u64);
    prefix_write_sized::<8>(ctx, v228, v227);
    let mut v230: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u32 = v231 as u32;
    let mut v233: u32 = v232 ^ 50u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 142u32;
    let mut v236: u32 = v233.wrapping_sub(v235);
    let mut v237: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v238: u64 = prefix_read_sized::<8>(ctx, v237);
    let mut v239: u64 = v238 & (4294967295 as u64);
    let mut v240: u64 = v239 ^ (50 as u64);
    let mut v241: u64 = v240 << 1 as u64;
    let mut v242: u64 = v241 & (68 as u64);
    let mut v243: u64 = v240.wrapping_sub(v242);
    let mut v244: u32 = v243 as u32;
    let mut v245: u32 = v244.wrapping_add(6384162u32);
    let mut v246: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v247: u64 = prefix_read_sized::<8>(ctx, v246);
    let mut v248: u32 = v247 as u32;
    let mut v249: u32 = v248 ^ 50u32;
    let mut v250: u32 = v249 << 1 as u64;
    let mut v251: u32 = v250 & 222u32;
    let mut v252: u32 = v249.wrapping_sub(v251);
    let mut v253: u32 = v236 << 16 as u64;
    let mut v254: u32 = v253.wrapping_add(1816592384u32);
    let mut v255: u32 = v254 ^ 1816592384u32;
    let mut v256: u32 = v255 << 1 as u64;
    let mut v257: u32 = v256 & 514588672u32;
    let mut v258: u32 = v255.wrapping_add(257326586u32);
    let mut v259: u32 = v258.wrapping_sub(v257);
    let mut v260: u32 = v252 << 8 as u64;
    let mut v261: u32 = v260.wrapping_add(488926976u32);
    let mut v262: u32 = v261 ^ 488926976u32;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 4061688320u32;
    let mut v265: u32 = v262.wrapping_add(2030844197u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u32 = v259 ^ 257326586u32;
    let mut v268: u32 = v266 ^ 2030844197u32;
    let mut v269: u32 = v268 | v267;
    let mut v270: u32 = v269 << 1 as u64;
    let mut v271: u32 = v270 & 102283016u32;
    let mut v272: u32 = v269.wrapping_add(51141508u32);
    let mut v273: u32 = v272.wrapping_sub(v271);
    let mut v274: u32 = v273 ^ 51141508u32;
    let mut v275: u32 = v245 ^ 6384162u32;
    let mut v276: u32 = v274 | v275;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 10523082u32;
    let mut v279: u32 = v276.wrapping_sub(v278);
    let mut v280: u32 = v279 << 8 as u64;
    let mut v281: u32 = v280.wrapping_add(3494438144u32);
    let mut v282: u32 = v281 ^ 3494438144u32;
    let mut v283: u32 = v282 << 1 as u64;
    let mut v284: u32 = v283 & 1810509824u32;
    let mut v285: u32 = v282.wrapping_add(905254976u32);
    let mut v286: u32 = v285.wrapping_sub(v284);
    let mut v287: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v288: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v289: u32 = v288 as u32;
    let mut v290: u32 = v289 ^ 50u32;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 232u32;
    let mut v293: u32 = v290.wrapping_add(1938039412u32);
    let mut v294: u32 = v293.wrapping_sub(v292);
    let mut v295: u32 = v286 ^ 905254976u32;
    let mut v296: u32 = v294 ^ 1938039412u32;
    let mut v297: u32 = v295 | v296;
    let mut v298: u64 = v297 as u64;
    let mut v299: u64 = v7
        .wrapping_add(18446744073709546288 as u64);
    prefix_write_sized::<8>(ctx, v299, v298);
    let mut v301: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v302: u64 = prefix_read_sized::<8>(ctx, v301);
    let mut v303: u64 = v302 ^ (50 as u64);
    let mut v304: u64 = v302 << 1 as u64;
    let mut v305: u64 = v304 & (65408 as u64);
    let mut v306: u64 = v303.wrapping_sub(v305);
    let mut v307: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v308: u64 = prefix_read_sized::<8>(ctx, v307);
    let mut v309: u32 = v308 as u32;
    let mut v310: u32 = v309 ^ 50u32;
    let mut v311: u32 = v310 << 1 as u64;
    let mut v312: u32 = v311 & 36u32;
    let mut v313: u32 = v310.wrapping_sub(v312);
    let mut v314: u32 = v313.wrapping_add(665549586u32);
    let mut v315: u64 = v314 as u64;
    let mut v316: u64 = v7
        .wrapping_add(18446744073709534512 as u64);
    prefix_write_sized::<8>(ctx, v316, v315);
    let mut v318: u32 = v314 << 8 as u64;
    let mut v319: u32 = v318 ^ 2876969472u32;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 3384175616u32;
    let mut v322: u32 = v319.wrapping_add(1692087833u32);
    let mut v323: u32 = v322.wrapping_sub(v321);
    let mut v324: u32 = v306 as u32;
    let mut v325: u32 = v324 << 16 as u64;
    let mut v326: u32 = v325.wrapping_add(113246208u32);
    let mut v327: u32 = v326 ^ 113246208u32;
    let mut v328: u32 = v327.wrapping_add(1895828339u32);
    let mut v329: u32 = v328 ^ 1895828339u32;
    let mut v330: u32 = v323 ^ 1692087833u32;
    let mut v331: u32 = v330 | v329;
    let mut v332: u32 = v331 << 1 as u64;
    let mut v333: u32 = v332 & 1436425854u32;
    let mut v334: u32 = v331.wrapping_add(718212927u32);
    let mut v335: u32 = v334.wrapping_sub(v333);
    let mut v336: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v337: u64 = prefix_read_sized::<8>(ctx, v336);
    let mut v338: u64 = v337 & (4294967295 as u64);
    let mut v339: u64 = v338 ^ (50 as u64);
    let mut v340: u64 = v339 << 1 as u64;
    let mut v341: u64 = v340 & (4294967230 as u64);
    let mut v342: u64 = v339.wrapping_sub(v341);
    let mut v343: u32 = v342 as u32;
    let mut v344: u32 = v343.wrapping_add(2096535775u32);
    let mut v345: u32 = v335 ^ 718212927u32;
    let mut v346: u32 = v344 ^ 2096535775u32;
    let mut v347: u32 = v345 | v346;
    let mut v348: u32 = v347 << 1 as u64;
    let mut v349: u32 = v348 & 11494234u32;
    let mut v350: u32 = v347.wrapping_sub(v349);
    let mut v351: u64 = v13 & (4294967295 as u64);
    let mut v352: u64 = v351 ^ (50 as u64);
    let mut v353: u64 = v352 << 1 as u64;
    let mut v354: u64 = v353 & (366 as u64);
    let mut v355: u64 = v352.wrapping_sub(v354);
    let mut v356: u32 = v355 as u32;
    let mut v357: u32 = v356.wrapping_add(1088105655u32);
    let mut v358: u32 = v357 << 16 as u64;
    let mut v359: u32 = v358 ^ 750190592u32;
    let mut v360: u32 = v359 << 1 as u64;
    let mut v361: u32 = v360 & 2683437056u32;
    let mut v362: u32 = v359.wrapping_add(1341726284u32);
    let mut v363: u32 = v362.wrapping_sub(v361);
    let mut v364: u32 = v184 & 3605837824u32;
    let mut v365: u32 = v183.wrapping_add(1802919028u32);
    let mut v366: u32 = v365.wrapping_sub(v364);
    let mut v367: u32 = v363 ^ 1341726284u32;
    let mut v368: u32 = v366 ^ 1802919028u32;
    let mut v369: u32 = v368 | v367;
    let mut v370: u32 = v369 << 1 as u64;
    let mut v371: u32 = v370 & 524564804u32;
    let mut v372: u32 = v369.wrapping_add(262282402u32);
    let mut v373: u32 = v372.wrapping_sub(v371);
    let mut v374: u32 = v373 ^ 262282402u32;
    let mut v375: u32 = v357 ^ 1088105655u32;
    let mut v376: u32 = v374 | v375;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 15435644u32;
    let mut v379: u32 = v376.wrapping_sub(v378);
    let mut v380: u32 = v379 << 8 as u64;
    let mut v381: u32 = v380.wrapping_add(4123246080u32);
    let mut v382: u32 = v381 ^ 4123246080u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 3040267264u32;
    let mut v385: u32 = v382.wrapping_add(1520133885u32);
    let mut v386: u32 = v385.wrapping_sub(v384);
    let mut v387: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v388: u64 = prefix_read_sized::<8>(ctx, v387);
    let mut v389: u32 = v388 as u32;
    let mut v390: u32 = v389 ^ 50u32;
    let mut v391: u32 = v390 << 1 as u64;
    let mut v392: u32 = v391 & 4294967236u32;
    let mut v393: u32 = v390.wrapping_add(1564386786u32);
    let mut v394: u32 = v393.wrapping_sub(v392);
    let mut v395: u32 = v386 ^ 1520133885u32;
    let mut v396: u32 = v394 ^ 1564386786u32;
    let mut v397: u32 = v395 | v396;
    let mut v398: u64 = v397 as u64;
    let mut v399: u64 = v7
        .wrapping_add(18446744073709549544 as u64);
    prefix_write_sized::<8>(ctx, v399, v398);
    let mut v401: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    let mut v402: u64 = prefix_read_sized::<8>(ctx, v401);
    let mut v403: u64 = v402
        .wrapping_add(4954 as u64);
    let mut v404: u64 = prefix_read_sized::<1>(ctx, v403);
    let mut v405: u32 = v404 as u32;
    let mut v406: u32 = v405 & 255u32;
    let mut v407: u32 = v406 ^ 50u32;
    let mut v408: u32 = v407 << 1 as u64;
    let mut v409: u32 = v408 & 300u32;
    let mut v410: u32 = v407.wrapping_add(2071867030u32);
    let mut v411: u32 = v410.wrapping_sub(v409);
    let mut v412: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v413: u64 = prefix_read_sized::<8>(ctx, v412);
    let mut v414: u64 = v413
        .wrapping_add(2883 as u64);
    let mut v415: u64 = prefix_read_sized::<1>(ctx, v414);
    let mut v416: u32 = v415 as u32;
    let mut v417: u32 = v416 & 255u32;
    let mut v418: u32 = v417 ^ 50u32;
    let mut v419: u32 = v418 << 1 as u64;
    let mut v420: u32 = v419 & 326u32;
    let mut v421: u32 = v418.wrapping_sub(v420);
    let mut v422: u32 = v421 << 16 as u64;
    let mut v423: u64 = v7
        .wrapping_add(18446744073709551360 as u64);
    let mut v424: u64 = prefix_read_sized::<8>(ctx, v423);
    let mut v425: u64 = v424
        .wrapping_add(5409 as u64);
    let mut v426: u64 = prefix_read_sized::<1>(ctx, v425);
    let mut v427: u64 = v426 & (255 as u64);
    let mut v428: u64 = v427 ^ (50 as u64);
    let mut v429: u64 = v428 << 1 as u64;
    let mut v430: u64 = v429 & (254 as u64);
    let mut v431: u64 = v428.wrapping_sub(v430);
    let mut v432: u32 = v431 as u32;
    let mut v433: u32 = v432.wrapping_add(859487615u32);
    let mut v434: u32 = v422.wrapping_add(3852664832u32);
    let mut v435: u32 = v434 ^ 3852664832u32;
    let mut v436: u32 = v435 << 1 as u64;
    let mut v437: u32 = v436 & 98697216u32;
    let mut v438: u32 = v435.wrapping_add(1123099019u32);
    let mut v439: u32 = v438.wrapping_sub(v437);
    let mut v440: u32 = v433 << 8 as u64;
    let mut v441: u32 = v440 ^ 985497344u32;
    let mut v442: u32 = v441 << 1 as u64;
    let mut v443: u32 = v442 & 1801110528u32;
    let mut v444: u32 = v441.wrapping_add(900555362u32);
    let mut v445: u32 = v444.wrapping_sub(v443);
    let mut v446: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v447: u64 = prefix_read_sized::<8>(ctx, v446);
    let mut v448: u64 = v447
        .wrapping_add(5887 as u64);
    let mut v449: u64 = prefix_read_sized::<1>(ctx, v448);
    let mut v450: u32 = v449 as u32;
    let mut v451: u32 = v450 & 255u32;
    let mut v452: u32 = v439 ^ 1123099019u32;
    let mut v453: u32 = v445 ^ 900555362u32;
    let mut v454: u32 = v453 | v452;
    let mut v455: u32 = v454 << 1 as u64;
    let mut v456: u32 = v455 & 567310992u32;
    let mut v457: u32 = v454.wrapping_add(283655496u32);
    let mut v458: u32 = v457.wrapping_sub(v456);
    let mut v459: u32 = v458 ^ 283655496u32;
    let mut v460: u32 = v411 ^ 2071867030u32;
    let mut v461: u32 = v459 | v460;
    let mut v462: u32 = v461 << 1 as u64;
    let mut v463: u32 = v462 & 9742256u32;
    let mut v464: u32 = v461.wrapping_sub(v463);
    let mut v465: u32 = v464 << 8 as u64;
    let mut v466: u32 = v451 ^ 50u32;
    let mut v467: u32 = v466 << 1 as u64;
    let mut v468: u32 = v467 & 214u32;
    let mut v469: u32 = v466.wrapping_add(1123125355u32);
    let mut v470: u32 = v469.wrapping_sub(v468);
    let mut v471: u32 = v465.wrapping_add(3394492416u32);
    let mut v472: u32 = v471 ^ 3394492416u32;
    let mut v473: u32 = v472 << 1 as u64;
    let mut v474: u32 = v473 & 2297154560u32;
    let mut v475: u32 = v472.wrapping_add(1148577517u32);
    let mut v476: u32 = v475.wrapping_sub(v474);
    let mut v477: u32 = v476 ^ 1148577517u32;
    let mut v478: u32 = v470 ^ 1123125355u32;
    let mut v479: u32 = v477 | v478;
    let mut v480: u64 = v479 as u64;
    let mut v481: u64 = v7
        .wrapping_add(18446744073709550488 as u64);
    prefix_write_sized::<8>(ctx, v481, v480);
    let mut v483: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v484: u64 = prefix_read_sized::<8>(ctx, v483);
    let mut v485: u64 = v484
        .wrapping_add(1108 as u64);
    let mut v486: u64 = prefix_read_sized::<1>(ctx, v485);
    let mut v487: u32 = v486 as u32;
    let mut v488: u32 = v487 & 255u32;
    let mut v489: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v490: u64 = prefix_read_sized::<8>(ctx, v489);
    let mut v491: u64 = v490
        .wrapping_add(3414 as u64);
    let mut v492: u64 = prefix_read_sized::<1>(ctx, v491);
    let mut v493: u32 = v492 as u32;
    let mut v494: u32 = v493 & 255u32;
    let mut v495: u32 = v494 ^ 50u32;
    let mut v496: u32 = v495 << 1 as u64;
    let mut v497: u32 = v496 & 84u32;
    let mut v498: u32 = v495.wrapping_sub(v497);
    let mut v499: u32 = v498 << 16 as u64;
    let mut v500: u32 = v488 ^ 50u32;
    let mut v501: u32 = v500 << 1 as u64;
    let mut v502: u32 = v501 & 422u32;
    let mut v503: u32 = v500.wrapping_sub(v502);
    let mut v504: u32 = v503.wrapping_add(1468129235u32);
    let mut v505: u64 = v504 as u64;
    let mut v506: u64 = v7
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v506, v505);
    let mut v508: u32 = v499.wrapping_add(2435448832u32);
    let mut v509: u32 = v508 ^ 2435448832u32;
    let mut v510: u32 = v509 << 1 as u64;
    let mut v511: u32 = v510 & 1463287808u32;
    let mut v512: u32 = v509.wrapping_add(1805428475u32);
    let mut v513: u32 = v512.wrapping_sub(v511);
    let mut v514: u32 = v504 << 8 as u64;
    let mut v515: u32 = v514 ^ 2178929408u32;
    let mut v516: u32 = v515 << 1 as u64;
    let mut v517: u32 = v516 & 652289536u32;
    let mut v518: u32 = v515.wrapping_add(1399886727u32);
    let mut v519: u32 = v518.wrapping_sub(v517);
    let mut v520: u32 = v513 ^ 1805428475u32;
    let mut v521: u32 = v519 ^ 1399886727u32;
    let mut v522: u32 = v520 | v521;
    let mut v523: u32 = v522 << 1 as u64;
    let mut v524: u32 = v523 & 81134250u32;
    let mut v525: u32 = v522.wrapping_add(1114308949u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v528: u64 = prefix_read_sized::<8>(ctx, v527);
    let mut v529: u64 = v528
        .wrapping_add(5007 as u64);
    let mut v530: u64 = prefix_read_sized::<1>(ctx, v529);
    let mut v531: u32 = v530 as u32;
    let mut v532: u32 = v531 & 255u32;
    let mut v533: u32 = v532 ^ 50u32;
    let mut v534: u32 = v533 << 1 as u64;
    let mut v535: u32 = v534 & 306u32;
    let mut v536: u32 = v533.wrapping_add(2054441113u32);
    let mut v537: u32 = v536.wrapping_sub(v535);
    let mut v538: u32 = v526 ^ 1114308949u32;
    let mut v539: u32 = v537 ^ 2054441113u32;
    let mut v540: u32 = v538 | v539;
    let mut v541: u32 = v540 << 1 as u64;
    let mut v542: u32 = v541 & 10851290u32;
    let mut v543: u32 = v540.wrapping_sub(v542);
    let mut v544: u32 = v543 << 8 as u64;
    let mut v545: u32 = v544.wrapping_add(3536448768u32);
    let mut v546: u32 = v545 ^ 3536448768u32;
    let mut v547: u32 = v546 << 1 as u64;
    let mut v548: u32 = v547 & 211139072u32;
    let mut v549: u32 = v546.wrapping_add(105569752u32);
    let mut v550: u32 = v549.wrapping_sub(v548);
    let mut v551: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v552: u64 = prefix_read_sized::<8>(ctx, v551);
    let mut v553: u64 = v552
        .wrapping_add(6084 as u64);
    let mut v554: u64 = prefix_read_sized::<1>(ctx, v553);
    let mut v555: u32 = v554 as u32;
    let mut v556: u32 = v555 & 255u32;
    let mut v557: u32 = v556 ^ 50u32;
    let mut v558: u32 = v557 << 1 as u64;
    let mut v559: u32 = v558 & 208u32;
    let mut v560: u32 = v557.wrapping_add(1130358888u32);
    let mut v561: u32 = v560.wrapping_sub(v559);
    let mut v562: u32 = v550 ^ 105569752u32;
    let mut v563: u32 = v561 ^ 1130358888u32;
    let mut v564: u32 = v562 | v563;
    let mut v565: u64 = v564 as u64;
    let mut v566: u64 = v7
        .wrapping_add(18446744073709549496 as u64);
    prefix_write_sized::<8>(ctx, v566, v565);
    let mut v568: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v569: u64 = prefix_read_sized::<8>(ctx, v568);
    let mut v570: u64 = v569
        .wrapping_add(3945 as u64);
    let mut v571: u64 = prefix_read_sized::<1>(ctx, v570);
    let mut v572: u32 = v571 as u32;
    let mut v573: u32 = v572 & 255u32;
    let mut v574: u32 = v573 ^ 50u32;
    let mut v575: u32 = v574 << 1 as u64;
    let mut v576: u32 = v575 & 158u32;
    let mut v577: u32 = v574.wrapping_sub(v576);
    let mut v578: u64 = v552
        .wrapping_add(4931 as u64);
    let mut v579: u64 = prefix_read_sized::<1>(ctx, v578);
    let mut v580: u32 = v579 as u32;
    let mut v581: u32 = v580 & 255u32;
    let mut v582: u32 = v581 ^ 50u32;
    let mut v583: u32 = v582 << 1 as u64;
    let mut v584: u32 = v583 & 132u32;
    let mut v585: u32 = v582.wrapping_sub(v584);
    let mut v586: u32 = v577 << 16 as u64;
    let mut v587: u32 = v586.wrapping_add(793706496u32);
    let mut v588: u32 = v587 ^ 793706496u32;
    let mut v589: u32 = v588 << 1 as u64;
    let mut v590: u32 = v589 & 1277427712u32;
    let mut v591: u32 = v588.wrapping_add(638714939u32);
    let mut v592: u32 = v591.wrapping_sub(v590);
    let mut v593: u32 = v585 << 8 as u64;
    let mut v594: u32 = v593.wrapping_add(3575857664u32);
    let mut v595: u32 = v594 ^ 3575857664u32;
    let mut v596: u32 = v595 << 1 as u64;
    let mut v597: u32 = v596 & 1581471232u32;
    let mut v598: u32 = v595.wrapping_add(790735763u32);
    let mut v599: u32 = v598.wrapping_sub(v597);
    let mut v600: u32 = v592 ^ 638714939u32;
    let mut v601: u32 = v599 ^ 790735763u32;
    let mut v602: u32 = v601 | v600;
    let mut v603: u32 = v602 << 1 as u64;
    let mut v604: u32 = v603 & 1610036918u32;
    let mut v605: u32 = v602.wrapping_add(805018459u32);
    let mut v606: u32 = v605.wrapping_sub(v604);
    let mut v607: u64 = v552
        .wrapping_add(4878 as u64);
    let mut v608: u64 = prefix_read_sized::<1>(ctx, v607);
    let mut v609: u32 = v608 as u32;
    let mut v610: u32 = v609 & 255u32;
    let mut v611: u32 = v610 ^ 50u32;
    let mut v612: u32 = v611 << 1 as u64;
    let mut v613: u32 = v612 & 82u32;
    let mut v614: u32 = v611.wrapping_add(1257429289u32);
    let mut v615: u32 = v614.wrapping_sub(v613);
    let mut v616: u32 = v606 ^ 805018459u32;
    let mut v617: u32 = v615 ^ 1257429289u32;
    let mut v618: u32 = v616 | v617;
    let mut v619: u32 = v618 << 1 as u64;
    let mut v620: u32 = v619 & 14260482u32;
    let mut v621: u32 = v618.wrapping_sub(v620);
    let mut v622: u32 = v621 << 8 as u64;
    let mut v623: u32 = v622.wrapping_add(1825341696u32);
    let mut v624: u32 = v623 ^ 1825341696u32;
    let mut v625: u32 = v624 << 1 as u64;
    let mut v626: u32 = v625 & 2679267328u32;
    let mut v627: u32 = v624.wrapping_add(1339633768u32);
    let mut v628: u32 = v627.wrapping_sub(v626);
    let mut v629: u64 = v628 as u64;
    let mut v630: u64 = v7
        .wrapping_add(18446744073709550368 as u64);
    prefix_write_sized::<8>(ctx, v630, v629);
    let mut v632: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v633: u64 = prefix_read_sized::<8>(ctx, v632);
    let mut v634: u64 = v633
        .wrapping_add(2170 as u64);
    let mut v635: u64 = prefix_read_sized::<1>(ctx, v634);
    let mut v636: u32 = v635 as u32;
    let mut v637: u32 = v636 & 255u32;
    let mut v638: u32 = v637 ^ 50u32;
    let mut v639: u32 = v638 << 1 as u64;
    let mut v640: u32 = v639 & 38u32;
    let mut v641: u32 = v638.wrapping_add(1666847251u32);
    let mut v642: u32 = v641.wrapping_sub(v640);
    let mut v643: u64 = v642 as u64;
    let mut v644: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<4>(ctx, v644, v643);
    let mut v646: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v647: u64 = prefix_read_sized::<8>(ctx, v646);
    let mut v648: u64 = v647
        .wrapping_add(3141 as u64);
    let mut v649: u64 = prefix_read_sized::<1>(ctx, v648);
    let mut v650: u32 = v649 as u32;
    let mut v651: u32 = v650 & 255u32;
    let mut v652: u32 = v651 ^ 50u32;
    let mut v653: u32 = v651 << 1 as u64;
    let mut v654: u32 = v653 & 16u32;
    let mut v655: u32 = v652.wrapping_sub(v654);
    let mut v656: u64 = v7
        .wrapping_add(18446744073709551032 as u64);
    let mut v657: u64 = prefix_read_sized::<8>(ctx, v656);
    let mut v658: u64 = v657
        .wrapping_add(3285 as u64);
    let mut v659: u64 = prefix_read_sized::<1>(ctx, v658);
    let mut v660: u32 = v659 as u32;
    let mut v661: u32 = v660 & 255u32;
    let mut v662: u32 = v661 ^ 50u32;
    let mut v663: u32 = v662 << 1 as u64;
    let mut v664: u32 = v663 & 228u32;
    let mut v665: u32 = v662.wrapping_sub(v664);
    let mut v666: u32 = v655 << 16 as u64;
    let mut v667: u32 = v666.wrapping_add(3104309248u32);
    let mut v668: u32 = v667 ^ 3104309248u32;
    let mut v669: u32 = v668 << 1 as u64;
    let mut v670: u32 = v669 & 758513664u32;
    let mut v671: u32 = v668.wrapping_add(379275148u32);
    let mut v672: u32 = v671.wrapping_sub(v670);
    let mut v673: u32 = v665 << 8 as u64;
    let mut v674: u32 = v673.wrapping_add(3030610432u32);
    let mut v675: u32 = v674 ^ 3030610432u32;
    let mut v676: u32 = v675 << 1 as u64;
    let mut v677: u32 = v676 & 989173760u32;
    let mut v678: u32 = v675.wrapping_add(494586943u32);
    let mut v679: u32 = v678.wrapping_sub(v677);
    let mut v680: u32 = v672 ^ 379275148u32;
    let mut v681: u32 = v679 ^ 494586943u32;
    let mut v682: u32 = v681 | v680;
    let mut v683: u32 = v682 << 1 as u64;
    let mut v684: u32 = v683 & 1248088426u32;
    let mut v685: u32 = v682.wrapping_add(1697786037u32);
    let mut v686: u32 = v685.wrapping_sub(v684);
    let mut v687: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v688: u64 = prefix_read_sized::<8>(ctx, v687);
    let mut v689: u64 = v688
        .wrapping_add(1146 as u64);
    let mut v690: u64 = prefix_read_sized::<1>(ctx, v689);
    let mut v691: u32 = v690 as u32;
    let mut v692: u32 = v691 & 255u32;
    let mut v693: u32 = v692 ^ 50u32;
    let mut v694: u32 = v693 << 1 as u64;
    let mut v695: u32 = v694 & 334u32;
    let mut v696: u32 = v693.wrapping_add(2045304487u32);
    let mut v697: u32 = v696.wrapping_sub(v695);
    let mut v698: u32 = v686 ^ 1697786037u32;
    let mut v699: u32 = v697 ^ 2045304487u32;
    let mut v700: u32 = v698 | v699;
    let mut v701: u32 = v700 << 1 as u64;
    let mut v702: u32 = v701 & 8961376u32;
    let mut v703: u32 = v700.wrapping_sub(v702);
    let mut v704: u32 = v703 << 8 as u64;
    let mut v705: u32 = v704.wrapping_add(1147056128u32);
    let mut v706: u32 = v705 ^ 1147056128u32;
    let mut v707: u32 = v706 << 1 as u64;
    let mut v708: u32 = v707 & 628773376u32;
    let mut v709: u32 = v706.wrapping_add(314386943u32);
    let mut v710: u32 = v709.wrapping_sub(v708);
    let mut v711: u32 = v710 ^ 314386943u32;
    let mut v712: u32 = v433 ^ 859487615u32;
    let mut v713: u32 = v711 | v712;
    let mut v714: u64 = v713 as u64;
    let mut v715: u64 = v7
        .wrapping_add(18446744073709549304 as u64);
    prefix_write_sized::<8>(ctx, v715, v714);
    let mut v717: u64 = v528
        .wrapping_add(1988 as u64);
    let mut v718: u64 = prefix_read_sized::<1>(ctx, v717);
    let mut v719: u64 = v718 & (255 as u64);
    let mut v720: u64 = v719 ^ (50 as u64);
    let mut v721: u64 = v720 << 1 as u64;
    let mut v722: u64 = v721 & (14 as u64);
    let mut v723: u64 = v720.wrapping_sub(v722);
    let mut v724: u32 = v723 as u32;
    let mut v725: u32 = v724.wrapping_add(751443975u32);
    let mut v726: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v727: u64 = prefix_read_sized::<8>(ctx, v726);
    let mut v728: u64 = v727
        .wrapping_add(1639 as u64);
    let mut v729: u64 = prefix_read_sized::<1>(ctx, v728);
    let mut v730: u32 = v729 as u32;
    let mut v731: u32 = v730 & 255u32;
    let mut v732: u32 = v731 ^ 50u32;
    let mut v733: u32 = v732 << 1 as u64;
    let mut v734: u32 = v733 & 300u32;
    let mut v735: u32 = v732.wrapping_sub(v734);
    let mut v736: u64 = v402
        .wrapping_add(2041 as u64);
    let mut v737: u64 = prefix_read_sized::<1>(ctx, v736);
    let mut v738: u32 = v737 as u32;
    let mut v739: u32 = v738 & 255u32;
    let mut v740: u32 = v739 ^ 50u32;
    let mut v741: u32 = v740 << 1 as u64;
    let mut v742: u32 = v741 & 212u32;
    let mut v743: u32 = v740.wrapping_sub(v742);
    let mut v744: u32 = v743.wrapping_add(517727850u32);
    let mut v745: u32 = v735 << 16 as u64;
    let mut v746: u32 = v745.wrapping_add(3180724224u32);
    let mut v747: u32 = v746 ^ 3180724224u32;
    let mut v748: u32 = v747 << 1 as u64;
    let mut v749: u32 = v748 & 1275723776u32;
    let mut v750: u32 = v747.wrapping_add(637886072u32);
    let mut v751: u32 = v750.wrapping_sub(v749);
    let mut v752: u32 = v744 << 8 as u64;
    let mut v753: u32 = v752 ^ 3689310720u32;
    let mut v754: u32 = v753 << 1 as u64;
    let mut v755: u32 = v754 & 750193152u32;
    let mut v756: u32 = v753.wrapping_add(375096664u32);
    let mut v757: u32 = v756.wrapping_sub(v755);
    let mut v758: u32 = v751 ^ 637886072u32;
    let mut v759: u32 = v757 ^ 375096664u32;
    let mut v760: u32 = v759 | v758;
    let mut v761: u32 = v760 << 1 as u64;
    let mut v762: u32 = v761 & 618524134u32;
    let mut v763: u32 = v760.wrapping_add(309262067u32);
    let mut v764: u32 = v763.wrapping_sub(v762);
    let mut v765: u32 = v764 ^ 309262067u32;
    let mut v766: u32 = v744 ^ 517727850u32;
    let mut v767: u32 = v765 | v766;
    let mut v768: u32 = v767 << 1 as u64;
    let mut v769: u32 = v768 & 5700482u32;
    let mut v770: u32 = v767.wrapping_sub(v769);
    let mut v771: u32 = v770 << 8 as u64;
    let mut v772: u32 = v771.wrapping_add(729661696u32);
    let mut v773: u32 = v772 ^ 729661696u32;
    let mut v774: u32 = v773 << 1 as u64;
    let mut v775: u32 = v774 & 183423488u32;
    let mut v776: u32 = v773.wrapping_add(91711869u32);
    let mut v777: u32 = v776.wrapping_sub(v775);
    let mut v778: u32 = v777 ^ 91711869u32;
    let mut v779: u32 = v725 ^ 751443975u32;
    let mut v780: u32 = v778 | v779;
    let mut v781: u64 = v780 as u64;
    let mut v782: u64 = v7
        .wrapping_add(18446744073709549296 as u64);
    prefix_write_sized::<8>(ctx, v782, v781);
    let mut v784: u64 = v528
        .wrapping_add(2481 as u64);
    let mut v785: u64 = prefix_read_sized::<1>(ctx, v784);
    let mut v786: u32 = v785 as u32;
    let mut v787: u32 = v786 & 255u32;
    let mut v788: u32 = v787 ^ 50u32;
    let mut v789: u32 = v788 << 1 as u64;
    let mut v790: u32 = v789 & 176u32;
    let mut v791: u32 = v788.wrapping_sub(v790);
    let mut v792: u64 = v633
        .wrapping_add(5993 as u64);
    let mut v793: u64 = prefix_read_sized::<1>(ctx, v792);
    let mut v794: u32 = v793 as u32;
    let mut v795: u32 = v794 & 255u32;
    let mut v796: u32 = v795 ^ 50u32;
    let mut v797: u32 = v796 << 1 as u64;
    let mut v798: u32 = v797 & 214u32;
    let mut v799: u32 = v796.wrapping_sub(v798);
    let mut v800: u32 = v791 << 16 as u64;
    let mut v801: u32 = v800.wrapping_add(3931635712u32);
    let mut v802: u32 = v801 ^ 3931635712u32;
    let mut v803: u32 = v802 << 1 as u64;
    let mut v804: u32 = v803 & 112590848u32;
    let mut v805: u32 = v802.wrapping_add(1130038970u32);
    let mut v806: u32 = v805.wrapping_sub(v804);
    let mut v807: u32 = v799 << 8 as u64;
    let mut v808: u32 = v807.wrapping_add(423717632u32);
    let mut v809: u32 = v808 ^ 423717632u32;
    let mut v810: u32 = v809 << 1 as u64;
    let mut v811: u32 = v810 & 2055046656u32;
    let mut v812: u32 = v809.wrapping_add(1027523417u32);
    let mut v813: u32 = v812.wrapping_sub(v811);
    let mut v814: u32 = v806 ^ 1130038970u32;
    let mut v815: u32 = v813 ^ 1027523417u32;
    let mut v816: u32 = v815 | v814;
    let mut v817: u32 = v816 << 1 as u64;
    let mut v818: u32 = v817 & 3499949370u32;
    let mut v819: u32 = v816.wrapping_add(1749974685u32);
    let mut v820: u32 = v819.wrapping_sub(v818);
    let mut v821: u64 = prefix_read_sized::<8>(ctx, v483);
    let mut v822: u64 = v821
        .wrapping_add(4620 as u64);
    let mut v823: u64 = prefix_read_sized::<1>(ctx, v822);
    let mut v824: u32 = v823 as u32;
    let mut v825: u32 = v824 & 255u32;
    let mut v826: u32 = v825 ^ 50u32;
    let mut v827: u32 = v826 << 1 as u64;
    let mut v828: u32 = v827 & 230u32;
    let mut v829: u32 = v826.wrapping_add(189359475u32);
    let mut v830: u32 = v829.wrapping_sub(v828);
    let mut v831: u32 = v820 ^ 1749974685u32;
    let mut v832: u32 = v830 ^ 189359475u32;
    let mut v833: u32 = v831 | v832;
    let mut v834: u32 = v833 << 1 as u64;
    let mut v835: u32 = v834 & 4701834u32;
    let mut v836: u32 = v833.wrapping_sub(v835);
    let mut v837: u32 = v836 << 8 as u64;
    let mut v838: u32 = v837.wrapping_add(2749318400u32);
    let mut v839: u32 = v838 ^ 2749318400u32;
    let mut v840: u32 = v839 << 1 as u64;
    let mut v841: u32 = v840 & 500242432u32;
    let mut v842: u32 = v839.wrapping_add(250121277u32);
    let mut v843: u32 = v842.wrapping_sub(v841);
    let mut v844: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v845: u64 = prefix_read_sized::<8>(ctx, v844);
    let mut v846: u64 = v845
        .wrapping_add(5538 as u64);
    let mut v847: u64 = prefix_read_sized::<1>(ctx, v846);
    let mut v848: u64 = v847 & (255 as u64);
    let mut v849: u64 = v848 ^ (50 as u64);
    let mut v850: u64 = v849 << 1 as u64;
    let mut v851: u64 = v850 & (380 as u64);
    let mut v852: u32 = v843 ^ 250121277u32;
    let mut v853: u64 = v849.wrapping_sub(v851);
    let mut v854: u32 = v853 as u32;
    let mut v855: u32 = v854.wrapping_add(1332085438u32);
    let mut v856: u32 = v855 ^ 1332085438u32;
    let mut v857: u32 = v852 | v856;
    let mut v858: u64 = v857 as u64;
    let mut v859: u64 = v7
        .wrapping_add(18446744073709549632 as u64);
    prefix_write_sized::<8>(ctx, v859, v858);
    let mut v861: u64 = v647
        .wrapping_add(1510 as u64);
    let mut v862: u64 = prefix_read_sized::<1>(ctx, v861);
    let mut v863: u32 = v862 as u32;
    let mut v864: u32 = v863 & 255u32;
    let mut v865: u32 = v864 ^ 50u32;
    let mut v866: u32 = v865 << 1 as u64;
    let mut v867: u32 = v866 & 150u32;
    let mut v868: u32 = v865.wrapping_sub(v867);
    let mut v869: u64 = v552
        .wrapping_add(5811 as u64);
    let mut v870: u64 = prefix_read_sized::<1>(ctx, v869);
    let mut v871: u32 = v870 as u32;
    let mut v872: u32 = v871 & 255u32;
    let mut v873: u32 = v872 ^ 50u32;
    let mut v874: u32 = v873 << 1 as u64;
    let mut v875: u32 = v874 & 220u32;
    let mut v876: u32 = v873.wrapping_sub(v875);
    let mut v877: u32 = v868 << 16 as u64;
    let mut v878: u32 = v877.wrapping_add(1481310208u32);
    let mut v879: u32 = v878 ^ 1481310208u32;
    let mut v880: u32 = v879 << 1 as u64;
    let mut v881: u32 = v880 & 1163657216u32;
    let mut v882: u32 = v879.wrapping_add(581838220u32);
    let mut v883: u32 = v882.wrapping_sub(v881);
    let mut v884: u32 = v876 << 8 as u64;
    let mut v885: u32 = v884.wrapping_add(2670226944u32);
    let mut v886: u32 = v885 ^ 2670226944u32;
    let mut v887: u32 = v886 << 1 as u64;
    let mut v888: u32 = v887 & 201751552u32;
    let mut v889: u32 = v886.wrapping_add(1174617758u32);
    let mut v890: u32 = v889.wrapping_sub(v888);
    let mut v891: u32 = v883 ^ 581838220u32;
    let mut v892: u32 = v890 ^ 1174617758u32;
    let mut v893: u32 = v892 | v891;
    let mut v894: u32 = v893 << 1 as u64;
    let mut v895: u32 = v894 & 531449002u32;
    let mut v896: u32 = v893.wrapping_add(1339466325u32);
    let mut v897: u32 = v896.wrapping_sub(v895);
    let mut v898: u64 = v688
        .wrapping_add(4271 as u64);
    let mut v899: u64 = prefix_read_sized::<1>(ctx, v898);
    let mut v900: u32 = v899 as u32;
    let mut v901: u32 = v900 & 255u32;
    let mut v902: u32 = v901 ^ 50u32;
    let mut v903: u32 = v902 << 1 as u64;
    let mut v904: u32 = v903 & 496u32;
    let mut v905: u32 = v902.wrapping_add(1399513592u32);
    let mut v906: u32 = v905.wrapping_sub(v904);
    let mut v907: u32 = v897 ^ 1339466325u32;
    let mut v908: u32 = v906 ^ 1399513592u32;
    let mut v909: u32 = v907 | v908;
    let mut v910: u32 = v909 << 1 as u64;
    let mut v911: u32 = v910 & 3214638u32;
    let mut v912: u32 = v909.wrapping_sub(v911);
    let mut v913: u32 = v912 << 8 as u64;
    let mut v914: u32 = v913.wrapping_add(2558957312u32);
    let mut v915: u32 = v914 ^ 2558957312u32;
    let mut v916: u32 = v915 << 1 as u64;
    let mut v917: u32 = v916 & 2721888768u32;
    let mut v918: u32 = v915.wrapping_add(1360944484u32);
    let mut v919: u32 = v918.wrapping_sub(v917);
    let mut v920: u64 = prefix_read_sized::<8>(ctx, v412);
    let mut v921: u64 = v920
        .wrapping_add(4916 as u64);
    let mut v922: u64 = prefix_read_sized::<1>(ctx, v921);
    let mut v923: u64 = v922 & (255 as u64);
    let mut v924: u64 = v923 ^ (50 as u64);
    let mut v925: u64 = v923 << 1 as u64;
    let mut v926: u64 = v925 & (18 as u64);
    let mut v927: u64 = v924.wrapping_sub(v926);
    let mut v928: u32 = v927 as u32;
    let mut v929: u32 = v928.wrapping_add(1195215369u32);
    let mut v930: u32 = v919 ^ 1360944484u32;
    let mut v931: u32 = v929 ^ 1195215369u32;
    let mut v932: u32 = v930 | v931;
    let mut v933: u64 = v932 as u64;
    let mut v934: u64 = v7
        .wrapping_add(18446744073709549672 as u64);
    prefix_write_sized::<8>(ctx, v934, v933);
    let mut v936: u64 = prefix_read_sized::<8>(ctx, v568);
    let mut v937: u64 = v936
        .wrapping_add(5265 as u64);
    let mut v938: u64 = prefix_read_sized::<1>(ctx, v937);
    let mut v939: u32 = v938 as u32;
    let mut v940: u32 = v939 & 255u32;
    let mut v941: u32 = v940 ^ 50u32;
    let mut v942: u32 = v941 << 1 as u64;
    let mut v943: u32 = v942 & 182u32;
    let mut v944: u32 = v941.wrapping_sub(v943);
    let mut v945: u32 = v944 << 8 as u64;
    let mut v946: u32 = v945.wrapping_add(2808830720u32);
    let mut v947: u32 = v946 ^ 2808830720u32;
    let mut v948: u32 = v947 << 1 as u64;
    let mut v949: u32 = v948 & 1922971136u32;
    let mut v950: u32 = v947.wrapping_add(2035227516u32);
    let mut v951: u32 = v950.wrapping_sub(v949);
    let mut v952: u64 = prefix_read_sized::<8>(ctx, v489);
    let mut v953: u64 = v952
        .wrapping_add(8 as u64);
    let mut v954: u64 = prefix_read_sized::<1>(ctx, v953);
    let mut v955: u32 = v954 as u32;
    let mut v956: u32 = v955 & 255u32;
    let mut v957: u32 = v956 ^ 50u32;
    let mut v958: u32 = v957 << 1 as u64;
    let mut v959: u32 = v958 & 116u32;
    let mut v960: u32 = v957.wrapping_sub(v959);
    let mut v961: u64 = v727
        .wrapping_add(1085 as u64);
    let mut v962: u64 = prefix_read_sized::<1>(ctx, v961);
    let mut v963: u32 = v962 as u32;
    let mut v964: u32 = v963 & 255u32;
    let mut v965: u32 = v964 ^ 50u32;
    let mut v966: u32 = v965 << 1 as u64;
    let mut v967: u32 = v966 & 234u32;
    let mut v968: u32 = v965.wrapping_add(589942389u32);
    let mut v969: u32 = v968.wrapping_sub(v967);
    let mut v970: u32 = v951 ^ 2035227516u32;
    let mut v971: u32 = v969 ^ 589942389u32;
    let mut v972: u32 = v970 | v971;
    let mut v973: u32 = v972 << 1 as u64;
    let mut v974: u32 = v973 & 5242u32;
    let mut v975: u32 = v972.wrapping_sub(v974);
    let mut v976: u32 = v975 << 16 as u64;
    let mut v977: u32 = v976.wrapping_add(171769856u32);
    let mut v978: u32 = v977 ^ 171769856u32;
    let mut v979: u32 = v978 << 1 as u64;
    let mut v980: u32 = v979 & 2492203008u32;
    let mut v981: u32 = v978.wrapping_add(1246149580u32);
    let mut v982: u32 = v981.wrapping_sub(v980);
    let mut v983: u32 = v960 << 8 as u64;
    let mut v984: u32 = v983.wrapping_add(349911552u32);
    let mut v985: u32 = v984 ^ 349911552u32;
    let mut v986: u32 = v985 << 1 as u64;
    let mut v987: u32 = v986 & 1382596608u32;
    let mut v988: u32 = v985.wrapping_add(691298378u32);
    let mut v989: u32 = v988.wrapping_sub(v987);
    let mut v990: u32 = v982 ^ 1246149580u32;
    let mut v991: u32 = v989 ^ 691298378u32;
    let mut v992: u32 = v990 | v991;
    let mut v993: u32 = v992 << 1 as u64;
    let mut v994: u32 = v993 & 3340664484u32;
    let mut v995: u32 = v992.wrapping_add(1670332242u32);
    let mut v996: u32 = v995.wrapping_sub(v994);
    let mut v997: u64 = v845
        .wrapping_add(3740 as u64);
    let mut v998: u64 = prefix_read_sized::<1>(ctx, v997);
    let mut v999: u64 = v998 & (255 as u64);
    let mut v1000: u64 = v999 ^ (50 as u64);
    let mut v1001: u64 = v1000 << 1 as u64;
    let mut v1002: u64 = v1001 & (490 as u64);
    let mut v1003: u64 = v1000.wrapping_sub(v1002);
    let mut v1004: u32 = v1003 as u32;
    let mut v1005: u32 = v1004.wrapping_add(988134133u32);
    let mut v1006: u32 = v996 ^ 1670332242u32;
    let mut v1007: u32 = v1005 ^ 988134133u32;
    let mut v1008: u32 = v1006 | v1007;
    let mut v1009: u64 = v1008 as u64;
    let mut v1010: u64 = v7
        .wrapping_add(18446744073709549616 as u64);
    prefix_write_sized::<8>(ctx, v1010, v1009);
    let mut v1012: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v1013: u64 = prefix_read_sized::<8>(ctx, v1012);
    let mut v1014: u64 = v1013
        .wrapping_add(4734 as u64);
    let mut v1015: u64 = prefix_read_sized::<1>(ctx, v1014);
    let mut v1016: u32 = v1015 as u32;
    let mut v1017: u32 = v1016 & 255u32;
    let mut v1018: u32 = v1017 ^ 50u32;
    let mut v1019: u32 = v1018 << 1 as u64;
    let mut v1020: u32 = v1019 & 320u32;
    let mut v1021: u32 = v1018.wrapping_sub(v1020);
    let mut v1022: u64 = v7
        .wrapping_add(18446744073709551216 as u64);
    let mut v1023: u64 = prefix_read_sized::<8>(ctx, v1022);
    let mut v1024: u64 = v1023
        .wrapping_add(410 as u64);
    let mut v1025: u64 = prefix_read_sized::<1>(ctx, v1024);
    let mut v1026: u32 = v1025 as u32;
    let mut v1027: u32 = v1026 & 255u32;
    let mut v1028: u32 = v1027 ^ 50u32;
    let mut v1029: u32 = v1028 << 1 as u64;
    let mut v1030: u32 = v1029 & 234u32;
    let mut v1031: u32 = v1028.wrapping_sub(v1030);
    let mut v1032: u32 = v1021 << 16 as u64;
    let mut v1033: u32 = v1032.wrapping_add(4288675840u32);
    let mut v1034: u32 = v1033 ^ 4288675840u32;
    let mut v1035: u32 = v1034 << 1 as u64;
    let mut v1036: u32 = v1035 & 1098383360u32;
    let mut v1037: u32 = v1034.wrapping_add(549219395u32);
    let mut v1038: u32 = v1037.wrapping_sub(v1036);
    let mut v1039: u32 = v1031 << 8 as u64;
    let mut v1040: u32 = v1039.wrapping_add(2269803776u32);
    let mut v1041: u32 = v1040 ^ 2269803776u32;
    let mut v1042: u32 = v1041 << 1 as u64;
    let mut v1043: u32 = v1042 & 654714368u32;
    let mut v1044: u32 = v1041.wrapping_add(327357256u32);
    let mut v1045: u32 = v1044.wrapping_sub(v1043);
    let mut v1046: u32 = v1038 ^ 549219395u32;
    let mut v1047: u32 = v1045 ^ 327357256u32;
    let mut v1048: u32 = v1047 | v1046;
    let mut v1049: u32 = v1048 << 1 as u64;
    let mut v1050: u32 = v1049 & 4102823842u32;
    let mut v1051: u32 = v1048.wrapping_add(2051411921u32);
    let mut v1052: u32 = v1051.wrapping_sub(v1050);
    let mut v1053: u64 = v936
        .wrapping_add(5242 as u64);
    let mut v1054: u64 = prefix_read_sized::<1>(ctx, v1053);
    let mut v1055: u32 = v1054 as u32;
    let mut v1056: u32 = v1055 & 255u32;
    let mut v1057: u32 = v1056 ^ 50u32;
    let mut v1058: u32 = v1057 << 1 as u64;
    let mut v1059: u32 = v1058 & 362u32;
    let mut v1060: u32 = v1057.wrapping_add(1062479797u32);
    let mut v1061: u32 = v1060.wrapping_sub(v1059);
    let mut v1062: u32 = v1052 ^ 2051411921u32;
    let mut v1063: u32 = v1061 ^ 1062479797u32;
    let mut v1064: u32 = v1062 | v1063;
    let mut v1065: u32 = v1064 << 1 as u64;
    let mut v1066: u32 = v1065 & 13155278u32;
    let mut v1067: u32 = v1064.wrapping_sub(v1066);
    let mut v1068: u32 = v1067 << 8 as u64;
    let mut v1069: u32 = v1068.wrapping_add(3831359232u32);
    let mut v1070: u32 = v1069 ^ 3831359232u32;
    let mut v1071: u32 = v1070 << 1 as u64;
    let mut v1072: u32 = v1071 & 53025792u32;
    let mut v1073: u32 = v1070.wrapping_add(26513098u32);
    let mut v1074: u32 = v1073.wrapping_sub(v1072);
    let mut v1075: u64 = v952
        .wrapping_add(812 as u64);
    let mut v1076: u64 = prefix_read_sized::<1>(ctx, v1075);
    let mut v1077: u32 = v1076 as u32;
    let mut v1078: u32 = v1077 & 255u32;
    let mut v1079: u32 = v1078 ^ 50u32;
    let mut v1080: u32 = v1079 << 1 as u64;
    let mut v1081: u32 = v1080 & 246u32;
    let mut v1082: u32 = v1079.wrapping_add(1465250939u32);
    let mut v1083: u32 = v1082.wrapping_sub(v1081);
    let mut v1084: u32 = v1074 ^ 26513098u32;
    let mut v1085: u32 = v1083 ^ 1465250939u32;
    let mut v1086: u32 = v1084 | v1085;
    let mut v1087: u64 = v1086 as u64;
    let mut v1088: u64 = v7
        .wrapping_add(18446744073709550592 as u64);
    prefix_write_sized::<8>(ctx, v1088, v1087);
    let mut v1090: u64 = v821
        .wrapping_add(2132 as u64);
    let mut v1091: u64 = prefix_read_sized::<1>(ctx, v1090);
    let mut v1092: u32 = v1091 as u32;
    let mut v1093: u32 = v1092 & 255u32;
    let mut v1094: u32 = v1093 ^ 50u32;
    let mut v1095: u32 = v1094 << 1 as u64;
    let mut v1096: u32 = v1095 & 398u32;
    let mut v1097: u32 = v1094.wrapping_add(1764004807u32);
    let mut v1098: u32 = v1097.wrapping_sub(v1096);
    let mut v1099: u32 = v1098 ^ 1764004807u32;
    let mut v1100: u32 = v1099 | v970;
    let mut v1101: u32 = v1100 << 1 as u64;
    let mut v1102: u32 = v1101 & 54504u32;
    let mut v1103: u32 = v1100.wrapping_sub(v1102);
    let mut v1104: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v1105: u64 = prefix_read_sized::<8>(ctx, v1104);
    prefix_write_sized::<8>(ctx, v167, v1105);
    let mut v1107: u64 = v1105
        .wrapping_add(1950 as u64);
    let mut v1108: u64 = prefix_read_sized::<1>(ctx, v1107);
    let mut v1109: u8 = v1108 as u8;
    let mut v1110: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v1109 as u64
    } else {
        (v1109 as u64)
            << (2 as u64 & 7 as u64)
            | v1109 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v1111: u8 = v1110 ^ 200u8;
    let mut v1112: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v1111 as u64
    } else {
        (v1111 as u64)
            << (6 as u64 & 7 as u64)
            | v1111 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v1113: u32 = v1112 as u32;
    let mut v1114: u32 = v1113 << 1 as u64;
    let mut v1115: u32 = v1114 & 250u32;
    let mut v1116: u32 = v1113.wrapping_sub(v1115);
    let mut v1117: u32 = v1103 << 16 as u64;
    let mut v1118: u32 = v1117.wrapping_add(1785987072u32);
    let mut v1119: u32 = v1118 ^ 1785987072u32;
    let mut v1120: u32 = v1119 << 1 as u64;
    let mut v1121: u32 = v1120 & 1544028160u32;
    let mut v1122: u32 = v1119.wrapping_add(772035757u32);
    let mut v1123: u32 = v1122.wrapping_sub(v1121);
    let mut v1124: u32 = v1116 << 8 as u64;
    let mut v1125: u32 = v1124.wrapping_add(733904128u32);
    let mut v1126: u32 = v1125 ^ 733904128u32;
    let mut v1127: u32 = v1126 << 1 as u64;
    let mut v1128: u32 = v1127 & 1459542528u32;
    let mut v1129: u32 = v1126.wrapping_add(1803513160u32);
    let mut v1130: u32 = v1129.wrapping_sub(v1128);
    let mut v1131: u32 = v1123 ^ 772035757u32;
    let mut v1132: u32 = v1130 ^ 1803513160u32;
    let mut v1133: u32 = v1132 | v1131;
    let mut v1134: u32 = v1133 << 1 as u64;
    let mut v1135: u32 = v1134 & 2302961488u32;
    let mut v1136: u32 = v1133.wrapping_add(1151480744u32);
    let mut v1137: u32 = v1136.wrapping_sub(v1135);
    let mut v1138: u64 = prefix_read_sized::<8>(ctx, v646);
    let mut v1139: u64 = v1138
        .wrapping_add(1821 as u64);
    let mut v1140: u64 = prefix_read_sized::<1>(ctx, v1139);
    let mut v1141: u32 = v1140 as u32;
    let mut v1142: u32 = v1141 & 255u32;
    let mut v1143: u32 = v1142 ^ 50u32;
    let mut v1144: u32 = v1143 << 1 as u64;
    let mut v1145: u32 = v1144 & 176u32;
    let mut v1146: u32 = v1143.wrapping_add(1788293464u32);
    let mut v1147: u32 = v1146.wrapping_sub(v1145);
    let mut v1148: u32 = v1137 ^ 1151480744u32;
    let mut v1149: u32 = v1147 ^ 1788293464u32;
    let mut v1150: u32 = v1148 | v1149;
    let mut v1151: u64 = v1150 as u64;
    let mut v1152: u64 = v7
        .wrapping_add(18446744073709549472 as u64);
    prefix_write_sized::<8>(ctx, v1152, v1151);
    let mut v1154: u64 = v920
        .wrapping_add(5174 as u64);
    let mut v1155: u64 = prefix_read_sized::<1>(ctx, v1154);
    let mut v1156: u32 = v1155 as u32;
    let mut v1157: u32 = v1156 & 255u32;
    let mut v1158: u32 = v1157 ^ 50u32;
    let mut v1159: u32 = v1158 << 1 as u64;
    let mut v1160: u32 = v1159 & 98u32;
    let mut v1161: u32 = v1158.wrapping_sub(v1160);
    let mut v1162: u64 = prefix_read_sized::<8>(ctx, v506);
    let mut v1163: u32 = v1162 as u32;
    let mut v1164: u32 = v1163 << 16 as u64;
    let mut v1165: u32 = v1164 ^ 3755147264u32;
    let mut v1166: u32 = v1165 << 1 as u64;
    let mut v1167: u32 = v1166 & 1401552896u32;
    let mut v1168: u32 = v1165.wrapping_add(700804256u32);
    let mut v1169: u32 = v1168.wrapping_sub(v1167);
    let mut v1170: u32 = v1161 << 8 as u64;
    let mut v1171: u32 = v1170.wrapping_add(2225680640u32);
    let mut v1172: u32 = v1171 ^ 2225680640u32;
    let mut v1173: u32 = v1172 << 1 as u64;
    let mut v1174: u32 = v1173 & 1267703808u32;
    let mut v1175: u32 = v1172.wrapping_add(1707593922u32);
    let mut v1176: u32 = v1175.wrapping_sub(v1174);
    let mut v1177: u32 = v1169 ^ 700804256u32;
    let mut v1178: u32 = v1176 ^ 1707593922u32;
    let mut v1179: u32 = v1178 | v1177;
    let mut v1180: u32 = v1179 << 1 as u64;
    let mut v1181: u32 = v1180 & 3251030056u32;
    let mut v1182: u32 = v1179.wrapping_add(1625515028u32);
    let mut v1183: u32 = v1182.wrapping_sub(v1181);
    let mut v1184: u64 = v7
        .wrapping_add(18446744073709551512 as u64);
    let mut v1185: u64 = prefix_read_sized::<8>(ctx, v1184);
    let mut v1186: u64 = v1185
        .wrapping_add(3338 as u64);
    let mut v1187: u64 = prefix_read_sized::<1>(ctx, v1186);
    let mut v1188: u32 = v1187 as u32;
    let mut v1189: u32 = v1188 & 255u32;
    let mut v1190: u32 = v1189 ^ 50u32;
    let mut v1191: u32 = v1190 << 1 as u64;
    let mut v1192: u32 = v1191 & 300u32;
    let mut v1193: u32 = v1190.wrapping_add(99741334u32);
    let mut v1194: u32 = v1193.wrapping_sub(v1192);
    let mut v1195: u32 = v1183 ^ 1625515028u32;
    let mut v1196: u32 = v1194 ^ 99741334u32;
    let mut v1197: u32 = v1195 | v1196;
    let mut v1198: u32 = v1197 << 1 as u64;
    let mut v1199: u32 = v1198 & 216630u32;
    let mut v1200: u32 = v1197.wrapping_sub(v1199);
    let mut v1201: u32 = v1200 << 8 as u64;
    let mut v1202: u32 = v1201.wrapping_add(2175212288u32);
    let mut v1203: u32 = v1202 ^ 2175212288u32;
    let mut v1204: u32 = v1203 << 1 as u64;
    let mut v1205: u32 = v1204 & 3345531392u32;
    let mut v1206: u32 = v1203.wrapping_add(1672765811u32);
    let mut v1207: u32 = v1206.wrapping_sub(v1205);
    let mut v1208: u64 = v727
        .wrapping_add(3209 as u64);
    let mut v1209: u64 = prefix_read_sized::<1>(ctx, v1208);
    let mut v1210: u32 = v1209 as u32;
    let mut v1211: u32 = v1210 & 255u32;
    let mut v1212: u32 = v1211 ^ 50u32;
    let mut v1213: u32 = v1212 << 1 as u64;
    let mut v1214: u32 = v1213 & 444u32;
    let mut v1215: u32 = v1212.wrapping_add(1454539486u32);
    let mut v1216: u32 = v1215.wrapping_sub(v1214);
    let mut v1217: u32 = v1207 ^ 1672765811u32;
    let mut v1218: u32 = v1216 ^ 1454539486u32;
    let mut v1219: u32 = v1217 | v1218;
    let mut v1220: u64 = v1219 as u64;
    let mut v1221: u64 = v7
        .wrapping_add(18446744073709549336 as u64);
    prefix_write_sized::<8>(ctx, v1221, v1220);
    let mut v1223: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v1224: u64 = prefix_read_sized::<8>(ctx, v1223);
    let mut v1225: u64 = v1224
        .wrapping_add(888 as u64);
    let mut v1226: u64 = prefix_read_sized::<1>(ctx, v1225);
    let mut v1227: u32 = v1226 as u32;
    let mut v1228: u32 = v1227 & 255u32;
    let mut v1229: u32 = v1228 ^ 50u32;
    let mut v1230: u32 = v1229 << 1 as u64;
    let mut v1231: u32 = v1230 & 250u32;
    let mut v1232: u32 = v1229.wrapping_sub(v1231);
    let mut v1233: u64 = v952
        .wrapping_add(4696 as u64);
    let mut v1234: u64 = prefix_read_sized::<1>(ctx, v1233);
    let mut v1235: u32 = v1234 as u32;
    let mut v1236: u32 = v1235 & 255u32;
    let mut v1237: u32 = v1236 ^ 50u32;
    let mut v1238: u32 = v1237 << 1 as u64;
    let mut v1239: u32 = v1238 & 436u32;
    let mut v1240: u32 = v1237.wrapping_sub(v1239);
    let mut v1241: u32 = v1232 << 16 as u64;
    let mut v1242: u32 = v1241.wrapping_add(3715956736u32);
    let mut v1243: u32 = v1242 ^ 3715956736u32;
    let mut v1244: u32 = v1243 << 1 as u64;
    let mut v1245: u32 = v1244 & 2111045632u32;
    let mut v1246: u32 = v1243.wrapping_add(1055571363u32);
    let mut v1247: u32 = v1246.wrapping_sub(v1245);
    let mut v1248: u32 = v1240 << 8 as u64;
    let mut v1249: u32 = v1248.wrapping_add(2771114496u32);
    let mut v1250: u32 = v1249 ^ 2771114496u32;
    let mut v1251: u32 = v1250 << 1 as u64;
    let mut v1252: u32 = v1251 & 340039168u32;
    let mut v1253: u32 = v1250.wrapping_add(170019711u32);
    let mut v1254: u32 = v1253.wrapping_sub(v1252);
    let mut v1255: u32 = v1247 ^ 1055571363u32;
    let mut v1256: u32 = v1254 ^ 170019711u32;
    let mut v1257: u32 = v1256 | v1255;
    let mut v1258: u32 = v1257 << 1 as u64;
    let mut v1259: u32 = v1258 & 3896363352u32;
    let mut v1260: u32 = v1257.wrapping_add(1948181676u32);
    let mut v1261: u32 = v1260.wrapping_sub(v1259);
    let mut v1262: u64 = prefix_read_sized::<8>(ctx, v632);
    let mut v1263: u64 = v1262
        .wrapping_add(1343 as u64);
    let mut v1264: u64 = prefix_read_sized::<1>(ctx, v1263);
    let mut v1265: u32 = v1264 as u32;
    let mut v1266: u32 = v1265 & 255u32;
    let mut v1267: u32 = v1266 ^ 50u32;
    let mut v1268: u32 = v1267 << 1 as u64;
    let mut v1269: u32 = v1268 & 140u32;
    let mut v1270: u32 = v1267.wrapping_add(1394585414u32);
    let mut v1271: u32 = v1270.wrapping_sub(v1269);
    let mut v1272: u32 = v1261 ^ 1948181676u32;
    let mut v1273: u32 = v1271 ^ 1394585414u32;
    let mut v1274: u32 = v1272 | v1273;
    let mut v1275: u32 = v1274 << 1 as u64;
    let mut v1276: u32 = v1275 & 7909910u32;
    let mut v1277: u32 = v1274.wrapping_sub(v1276);
    let mut v1278: u32 = v1277 << 8 as u64;
    let mut v1279: u32 = v1278.wrapping_add(1012468480u32);
    let mut v1280: u32 = v1279 ^ 1012468480u32;
    let mut v1281: u32 = v1280 << 1 as u64;
    let mut v1282: u32 = v1281 & 241025536u32;
    let mut v1283: u32 = v1280.wrapping_add(120512999u32);
    let mut v1284: u32 = v1283.wrapping_sub(v1282);
    let mut v1285: u64 = prefix_read_sized::<8>(ctx, v446);
    let mut v1286: u64 = v1285
        .wrapping_add(1381 as u64);
    let mut v1287: u64 = prefix_read_sized::<1>(ctx, v1286);
    let mut v1288: u32 = v1287 as u32;
    let mut v1289: u32 = v1288 & 255u32;
    let mut v1290: u32 = v1289 ^ 50u32;
    let mut v1291: u32 = v1290 << 1 as u64;
    let mut v1292: u32 = v1291 & 218u32;
    let mut v1293: u32 = v1284 ^ 120512999u32;
    let mut v1294: u32 = v1290.wrapping_add(656130157u32);
    let mut v1295: u32 = v1294.wrapping_sub(v1292);
    let mut v1296: u32 = v1295 ^ 656130157u32;
    let mut v1297: u32 = v1293 | v1296;
    let mut v1298: u64 = v1297 as u64;
    let mut v1299: u64 = v952
        .wrapping_add(1859 as u64);
    let mut v1300: u64 = prefix_read_sized::<1>(ctx, v1299);
    let mut v1301: u32 = v1300 as u32;
    let mut v1302: u32 = v1301 & 255u32;
    let mut v1303: u32 = v1302 ^ 50u32;
    let mut v1304: u32 = v1303 << 1 as u64;
    let mut v1305: u32 = v1304 & 50u32;
    let mut v1306: u32 = v1303.wrapping_sub(v1305);
    let mut v1307: u64 = v1185
        .wrapping_add(5667 as u64);
    let mut v1308: u64 = prefix_read_sized::<1>(ctx, v1307);
    let mut v1309: u32 = v1308 as u32;
    let mut v1310: u32 = v1309 & 255u32;
    let mut v1311: u32 = v1310 ^ 50u32;
    let mut v1312: u32 = v1311 << 1 as u64;
    let mut v1313: u32 = v1312 & 214u32;
    let mut v1314: u32 = v1311.wrapping_sub(v1313);
    let mut v1315: u32 = v1306 << 16 as u64;
    let mut v1316: u32 = v1315.wrapping_add(1729691648u32);
    let mut v1317: u32 = v1316 ^ 1729691648u32;
    let mut v1318: u32 = v1317 << 1 as u64;
    let mut v1319: u32 = v1318 & 155582464u32;
    let mut v1320: u32 = v1317.wrapping_add(77848899u32);
    let mut v1321: u32 = v1320.wrapping_sub(v1319);
    let mut v1322: u32 = v1314 << 8 as u64;
    let mut v1323: u32 = v1322.wrapping_add(3229379328u32);
    let mut v1324: u32 = v1323 ^ 3229379328u32;
    let mut v1325: u32 = v1324 << 1 as u64;
    let mut v1326: u32 = v1325 & 2088036864u32;
    let mut v1327: u32 = v1324.wrapping_add(1044018466u32);
    let mut v1328: u32 = v1327.wrapping_sub(v1326);
    let mut v1329: u32 = v1321 ^ 77848899u32;
    let mut v1330: u32 = v1328 ^ 1044018466u32;
    let mut v1331: u32 = v1330 | v1329;
    let mut v1332: u32 = v1331 << 1 as u64;
    let mut v1333: u32 = v1332 & 1259316256u32;
    let mut v1334: u32 = v1331.wrapping_add(629658128u32);
    let mut v1335: u32 = v1334.wrapping_sub(v1333);
    let mut v1336: u64 = prefix_read_sized::<8>(ctx, v630);
    let mut v1337: u32 = v1336 as u32;
    let mut v1338: u32 = v1337 ^ 1339633768u32;
    let mut v1339: u64 = prefix_read_sized::<4>(ctx, v644);
    let mut v1340: u32 = v1339 as u32;
    let mut v1341: u32 = v1340 ^ 1666847251u32;
    let mut v1342: u32 = v1341 | v1338;
    let mut v1343: u64 = v1342 as u64;
    prefix_write_sized::<8>(ctx, v630, v1343);
    let mut v1345: u32 = v1335 ^ 629658128u32;
    let mut v1346: u32 = v1345 | v1341;
    let mut v1347: u32 = v1346 << 1 as u64;
    let mut v1348: u32 = v1347 & 1062304u32;
    let mut v1349: u32 = v1346.wrapping_sub(v1348);
    let mut v1350: u32 = v1349 << 8 as u64;
    let mut v1351: u32 = v1350.wrapping_add(135974912u32);
    let mut v1352: u32 = v1351 ^ 135974912u32;
    let mut v1353: u32 = v1352 << 1 as u64;
    let mut v1354: u32 = v1353 & 1070924800u32;
    let mut v1355: u32 = v1352.wrapping_add(535462458u32);
    let mut v1356: u32 = v1355.wrapping_sub(v1354);
    let mut v1357: u64 = v920
        .wrapping_add(4309 as u64);
    let mut v1358: u64 = prefix_read_sized::<1>(ctx, v1357);
    let mut v1359: u64 = v1358 & (255 as u64);
    let mut v1360: u64 = v1359 ^ (50 as u64);
    let mut v1361: u64 = v1358 << 1 as u64;
    let mut v1362: u64 = v1361 & (128 as u64);
    let mut v1363: u64 = v1360.wrapping_sub(v1362);
    let mut v1364: u32 = v1363 as u32;
    let mut v1365: u32 = v1364.wrapping_add(856773440u32);
    let mut v1366: u32 = v1356 ^ 535462458u32;
    let mut v1367: u32 = v1365 ^ 856773440u32;
    let mut v1368: u32 = v1366 | v1367;
    let mut v1369: u64 = v1368 as u64;
    let mut v1370: u64 = v1224
        .wrapping_add(3854 as u64);
    let mut v1371: u64 = prefix_read_sized::<1>(ctx, v1370);
    let mut v1372: u32 = v1371 as u32;
    let mut v1373: u32 = v1372 & 255u32;
    let mut v1374: u32 = v1373 ^ 50u32;
    let mut v1375: u32 = v1374 << 1 as u64;
    let mut v1376: u32 = v1375 & 298u32;
    let mut v1377: u32 = v1374.wrapping_sub(v1376);
    let mut v1378: u64 = v727
        .wrapping_add(2519 as u64);
    let mut v1379: u64 = prefix_read_sized::<1>(ctx, v1378);
    let mut v1380: u32 = v1379 as u32;
    let mut v1381: u32 = v1380 & 255u32;
    let mut v1382: u32 = v1381 ^ 50u32;
    let mut v1383: u32 = v1382 << 1 as u64;
    let mut v1384: u32 = v1383 & 348u32;
    let mut v1385: u32 = v1382.wrapping_sub(v1384);
    let mut v1386: u32 = v1377 << 16 as u64;
    let mut v1387: u32 = v1386.wrapping_add(1318387712u32);
    let mut v1388: u32 = v1387 ^ 1318387712u32;
    let mut v1389: u32 = v1388 & 1198194688u32;
    let mut v1390: u32 = v1387 & 21626880u32;
    let mut v1391: u32 = v1389 ^ v1390;
    let mut v1392: u32 = v1388.wrapping_add(1176588593u32);
    let mut v1393: u32 = v1391 << 1 as u64;
    let mut v1394: u32 = v1392.wrapping_sub(v1393);
    let mut v1395: u32 = v1385 << 8 as u64;
    let mut v1396: u32 = v1395.wrapping_add(4062096896u32);
    let mut v1397: u32 = v1396 ^ 4062096896u32;
    let mut v1398: u32 = v1397 << 1 as u64;
    let mut v1399: u32 = v1398 & 1714709504u32;
    let mut v1400: u32 = v1397.wrapping_add(857354893u32);
    let mut v1401: u32 = v1400.wrapping_sub(v1399);
    let mut v1402: u32 = v1394 ^ 1176588593u32;
    let mut v1403: u32 = v1401 ^ 857354893u32;
    let mut v1404: u32 = v1403 | v1402;
    let mut v1405: u32 = v1404 << 1 as u64;
    let mut v1406: u32 = v1405 & 1180086966u32;
    let mut v1407: u32 = v1404.wrapping_add(590043483u32);
    let mut v1408: u32 = v1407.wrapping_sub(v1406);
    let mut v1409: u64 = v1262
        .wrapping_add(3892 as u64);
    let mut v1410: u64 = prefix_read_sized::<1>(ctx, v1409);
    let mut v1411: u32 = v1410 as u32;
    let mut v1412: u32 = v1411 & 255u32;
    let mut v1413: u32 = v1412 ^ 50u32;
    let mut v1414: u32 = v1413 << 1 as u64;
    let mut v1415: u32 = v1414 & 314u32;
    let mut v1416: u32 = v1413.wrapping_sub(v1415);
    let mut v1417: u32 = v1416.wrapping_add(1493555101u32);
    let mut v1418: u32 = v1417 & 128u32;
    let mut v1419: u32 = v1418.wrapping_mul(3u32);
    let mut v1420: u32 = v1419 ^ 17334424u32;
    let mut v1421: u32 = v1420.wrapping_add(10017650u32);
    let mut v1422: u32 = v1408 ^ 590043483u32;
    let mut v1423: u32 = v1421 ^ 27352202u32;
    let mut v1424: u32 = v1422 | v1423;
    let mut v1425: u32 = v1424 << 1 as u64;
    let mut v1426: u32 = v1425 & 38183012u32;
    let mut v1427: u32 = v1424.wrapping_add(19091506u32);
    let mut v1428: u32 = v1427.wrapping_sub(v1426);
    let mut v1429: u32 = v1417 & 127u32;
    let mut v1430: u32 = v1429 ^ 19u32;
    let mut v1431: u32 = v1430 << 1 as u64;
    let mut v1432: u32 = v1431 & 60u32;
    let mut v1433: u32 = v1430.wrapping_add(187808542u32);
    let mut v1434: u32 = v1433.wrapping_sub(v1432);
    let mut v1435: u32 = v1434 ^ 53852950u32;
    let mut v1436: u32 = v1435 << 1 as u64;
    let mut v1437: u32 = v1436 & 268960062u32;
    let mut v1438: u32 = v1435.wrapping_add(1750384287u32);
    let mut v1439: u32 = v1438.wrapping_sub(v1437);
    let mut v1440: u32 = v1439 ^ 1615904409u32;
    let mut v1441: u32 = v1428 ^ 19091506u32;
    let mut v1442: u32 = v1441 | v1440;
    let mut v1443: u32 = v1442 << 1 as u64;
    let mut v1444: u32 = v1443 & 5726720u32;
    let mut v1445: u32 = v1442.wrapping_sub(v1444);
    let mut v1446: u64 = v23 << 32 as u64;
    let mut v1447: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1448: u64 = (v1446 as i64 >> 30 as u64)
        as u64;
    let mut v1449: u64 = v1448.wrapping_add(v1447);
    let mut v1450: u64 = prefix_read_sized::<4>(ctx, v1449);
    let mut v1451: u64 = v1450 << 32 as u64;
    let mut v1452: u64 = (v1451 as i64 >> 32 as u64)
        as u64;
    let mut v1453: u64 = p1
        .wrapping_add(3029914 as u64);
    let mut v1454: u64 = v1453.wrapping_add(v1452);
    let mut v1455: u64 = v23
        .wrapping_add(4294967292 as u64);
    let mut v1456: u64 = v1455 & (4294967295 as u64);
    let mut v1457: u32 = v350 << 8 as u64;
    let mut v1458: u32 = v1457.wrapping_add(3618745600u32);
    let mut v1459: u32 = v1458 ^ 3618745600u32;
    let mut v1460: u64 = v1459 as u64;
    let mut v1461: u32 = v1445 << 8 as u64;
    let mut v1462: u32 = v1461.wrapping_add(733020160u32);
    let mut v1463: u32 = v1462 ^ 733020160u32;
    let mut v1464: u64 = v1463 as u64;
    let mut v1465: u64 = prefix_read_sized::<8>(ctx, v551);
    let mut v1466: u64 = v1465
        .wrapping_add(706 as u64);
    let mut v1467: u64 = prefix_read_sized::<1>(ctx, v1466);
    let mut v1468: u64 = v1467 & (255 as u64);
    let mut v1469: u64 = v1468 ^ (50 as u64);
    let mut v1470: u64 = v7
        .wrapping_add(18446744073709542976 as u64);
    prefix_write_sized::<8>(ctx, v1470, v1469);
    let mut v1472: u64 = v1469 << 1 as u64;
    let mut v1473: u64 = v1472 & (124 as u64);
    let mut v1474: u64 = prefix_read_sized::<8>(ctx, v99);
    let mut v1475: u32 = v1474 as u32;
    let mut v1476: u32 = v1475 << 1 as u64;
    let mut v1477: u32 = v1476 ^ v1475;
    let mut v1478: u8 = ((v1476 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1479: u8 = v1476 as u8;
    let mut v1480: u8 = (v1479 as u64 >> 4 as u64)
        as u8;
    let mut v1481: u8 = v1480 ^ v1479;
    let mut v1482: u8 = (v1481 as u64 >> 2 as u64)
        as u8;
    let mut v1483: u8 = v1482 ^ v1481;
    let mut v1484: u8 = (v1483 as u64 >> 1 as u64)
        as u8;
    let mut v1485: u8 = v1484 ^ v1483;
    let mut v1486: u64 = v1476 as u64;
    let mut v1487: u64 = v7
        .wrapping_add(18446744073709551080 as u64);
    prefix_write_sized::<4>(ctx, v1487, v1486);
    let mut v1489: u64 = prefix_read_sized::<8>(ctx, v160);
    let mut v1490: u64 = v1489 << 1 as u64;
    let mut v1491: u64 = v1490 & (4294967294 as u64);
    let mut v1492: u64 = v7
        .wrapping_add(18446744073709551016 as u64);
    prefix_write_sized::<4>(ctx, v1492, v1491);
    let mut v1494: u64 = prefix_read_sized::<8>(ctx, v228);
    let mut v1495: u64 = v1494 << 1 as u64;
    let mut v1496: u64 = v1495 & (4294967294 as u64);
    let mut v1497: u64 = v7
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<4>(ctx, v1497, v1496);
    let mut v1499: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v1500: u64 = v1499 << 1 as u64;
    let mut v1501: u64 = v1500 & (4294967294 as u64);
    let mut v1502: u64 = v7
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<4>(ctx, v1502, v1501);
    let mut v1504: u64 = v7
        .wrapping_add(18446744073709547120 as u64);
    prefix_write_sized::<8>(ctx, v1504, v1460);
    let mut v1506: u32 = v1459 << 1 as u64;
    let mut v1507: u64 = v1506 as u64;
    let mut v1508: u64 = v7
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<4>(ctx, v1508, v1507);
    let mut v1510: u64 = prefix_read_sized::<8>(ctx, v399);
    let mut v1511: u64 = v1510 << 1 as u64;
    let mut v1512: u64 = v1511 & (4294967294 as u64);
    let mut v1513: u64 = v7
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<4>(ctx, v1513, v1512);
    let mut v1515: u64 = prefix_read_sized::<8>(ctx, v481);
    let mut v1516: u64 = v1515 << 1 as u64;
    let mut v1517: u64 = v1516 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v28, v1517);
    let mut v1519: u64 = prefix_read_sized::<8>(ctx, v566);
    let mut v1520: u64 = v1519 << 1 as u64;
    let mut v1521: u64 = v1520 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v148, v1521);
    let mut v1523: u64 = prefix_read_sized::<8>(ctx, v630);
    let mut v1524: u64 = v1523 << 1 as u64;
    let mut v1525: u64 = v1524 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v195, v1525);
    let mut v1527: u64 = prefix_read_sized::<8>(ctx, v715);
    let mut v1528: u64 = v1527 << 1 as u64;
    let mut v1529: u64 = v1528 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v216, v1529);
    let mut v1531: u64 = prefix_read_sized::<8>(ctx, v782);
    let mut v1532: u64 = v1531 << 1 as u64;
    let mut v1533: u64 = v1532 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v37, v1533);
    let mut v1535: u64 = prefix_read_sized::<8>(ctx, v859);
    let mut v1536: u64 = v1535 << 1 as u64;
    let mut v1537: u64 = v1536 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v237, v1537);
    let mut v1539: u64 = prefix_read_sized::<8>(ctx, v934);
    let mut v1540: u64 = v1539 << 1 as u64;
    let mut v1541: u64 = v1540 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v66, v1541);
    let mut v1543: u64 = prefix_read_sized::<8>(ctx, v1010);
    let mut v1544: u64 = v1543 << 1 as u64;
    let mut v1545: u64 = v1544 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v230, v1545);
    let mut v1547: u64 = prefix_read_sized::<8>(ctx, v1088);
    let mut v1548: u64 = v1547 << 1 as u64;
    let mut v1549: u64 = v1548 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v246, v1549);
    let mut v1551: u64 = prefix_read_sized::<8>(ctx, v1152);
    let mut v1552: u64 = v1551 << 1 as u64;
    let mut v1553: u64 = v1552 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v87, v1553);
    let mut v1555: u64 = prefix_read_sized::<8>(ctx, v1221);
    let mut v1556: u64 = v1555 << 1 as u64;
    let mut v1557: u64 = v1556 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v287, v1557);
    let mut v1559: u64 = v7
        .wrapping_add(18446744073709546320 as u64);
    prefix_write_sized::<8>(ctx, v1559, v1298);
    let mut v1561: u32 = v1297 << 1 as u64;
    let mut v1562: u64 = v1561 as u64;
    prefix_write_sized::<4>(ctx, v307, v1562);
    let mut v1564: u64 = v7
        .wrapping_add(18446744073709546296 as u64);
    prefix_write_sized::<8>(ctx, v1564, v1369);
    let mut v1566: u32 = v1368 << 1 as u64;
    let mut v1567: u64 = v1566 as u64;
    prefix_write_sized::<4>(ctx, v301, v1567);
    let mut v1569: u32 = v1463 << 1 as u64;
    let mut v1570: u64 = v1569 as u64;
    let mut v1571: u64 = p1
        .wrapping_add(3035616 as u64);
    let mut v1572: u64 = v1454.wrapping_sub(p1);
    *p0 = v1456;
    *v0 = v1454;
    *v2 = v1567;
    *v3 = v1464;
    *v4 = 1618839851 as u64;
    *v5 = v1571;
    *v6 = v7;
    *v8 = v9;
    *v10 = v1473;
    *v12 = v1570;
    *v14 = v1447;
    *v16 = v1499;
    *v17 = v1515;
    *v19 = v1489;
    *v20 = v1474;
    *v22 = v1464;
    let mut v1589: u64 = v1474 >> 31 as u64;
    let mut v1590: u64 = v1589 & (1 as u64);
    let mut v1591: u8 = v1485 << 2 as u64;
    let mut v1592: u8 = v1591 & 4u8;
    let mut v1593: u8 = v1592 ^ 4u8;
    let mut v1594: u64 = v1593 as u64;
    let mut v1595: u64 = (if v1478 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1596: u32 = (v1476 as u64 >> 24 as u64)
        as u32;
    let mut v1597: u32 = v1596 & 128u32;
    let mut v1598: u64 = v1597 as u64;
    let mut v1599: u32 = (v1477 as u64 >> 20 as u64)
        as u32;
    let mut v1600: u32 = v1599 & 2048u32;
    let mut v1601: u64 = v1600 as u64;
    let mut v1602: u64 = v1595 | v1590;
    let mut v1603: u64 = v1602 | v1598;
    let mut v1604: u64 = v1603 | v1601;
    let mut v1605: u64 = v1604 | v1594;
    *v24 = v1605;
    *v25 = 2245 as u64;
    return v1572;
}
pub(crate) unsafe fn temari_spc_key_setup_2e51e0(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v2 as u32;
    let mut v26: u32 = v25.wrapping_mul(6419u32);
    let mut v27: u32 = v26.wrapping_add(2504298229u32);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v28
        .wrapping_mul(125400505 as u64);
    let mut v30: u64 = v29 >> 40 as u64;
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(4294958528u32);
    let mut v33: u32 = v27.wrapping_add(v32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u32 = v26.wrapping_add(2524068749u32);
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
    let mut v52: u64 = v2 & (4294967295 as u64);
    let mut v53: u8 = ((v52 == (1618840106 as u64))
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
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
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
    let mut v69: u64 = v14.wrapping_add(v68);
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
    *v59 = v73;
    *v58 = v61;
    *v1 = v55;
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
