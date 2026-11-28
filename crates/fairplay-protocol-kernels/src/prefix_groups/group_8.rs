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
use super::super::memory::{memset};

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
pub(crate) unsafe fn temari_spc_prefix_material_2bace0(ctx: *mut super::prefix_context, 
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
    let mut v21: u64 = v2
        .wrapping_add(18446744073709547912 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v22.wrapping_add(v0);
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24.wrapping_mul(2776553895u32);
    let mut v26: u32 = v25.wrapping_add(220469373u32);
    let mut v27: u32 = (v26 as u64 >> 16 as u64)
        as u32;
    let mut v28: u32 = v27 ^ v26;
    let mut v29: u32 = v28.wrapping_mul(2776553895u32);
    let mut v30: u32 = (v29 as u64 >> 24 as u64)
        as u32;
    let mut v31: u64 = v30 as u64;
    let mut v32: u64 = v8.wrapping_add(v31);
    let mut v33: u64 = prefix_read_sized::<1>(ctx, v32);
    let mut v34: u64 = v23
        .wrapping_add(18446744073117661499 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v10.wrapping_add(v31);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v20.wrapping_add(6 as u64);
    let mut v39: u64 = v38.wrapping_add(v31);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u8 = ((v0 == (591890132 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v42: u64 = v0.wrapping_add(1 as u64);
    let mut v43: u32 = v0 as u32;
    let mut v44: u32 = v43.wrapping_mul(7u32);
    let mut v45: u32 = v30.wrapping_mul(3u32);
    let mut v46: u64 = v35 ^ v33;
    let mut v47: u64 = v46 ^ v37;
    let mut v48: u64 = v47 ^ v40;
    let mut v49: u32 = v48 as u32;
    let mut v50: u32 = v45 ^ v49;
    let mut v51: u32 = v50 ^ v29;
    let mut v52: u32 = v51 ^ 3214904830u32;
    let mut v53: u32 = v52.wrapping_add(v44);
    let mut v54: u32 = v51 << 1 as u64;
    let mut v55: u32 = v54 & 508u32;
    let mut v56: u32 = v53.wrapping_add(v55);
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v56 << 2 as u64;
    let mut v59: u32 = v58.wrapping_add(188u32);
    let mut v60: u32 = v59 & 232u32;
    let mut v61: u32 = v57.wrapping_add(83u32);
    let mut v62: u32 = v61.wrapping_sub(v60);
    let mut v63: u32 = v62 & 240u32;
    let mut v64: u32 = v63 ^ 49215u32;
    let mut v65: u32 = v64 << 1 as u64;
    let mut v66: u32 = v65 & 98526u32;
    let mut v67: u32 = v64.wrapping_sub(v66);
    let mut v68: u32 = v67.wrapping_add(284950383u32);
    let mut v69: u32 = v68 ^ 284901160u32;
    let mut v70: u32 = v69 & 96222u32;
    let mut v71: u32 = v68 & 80u32;
    let mut v72: u32 = v70 ^ v71;
    let mut v73: u32 = v72.wrapping_mul(4294967294u32);
    let mut v74: u32 = v69.wrapping_add(325678990u32);
    let mut v75: u32 = v74.wrapping_add(v73);
    let mut v76: u32 = v75 ^ 325678990u32;
    let mut v77: u32 = v53 << 1 as u64;
    let mut v78: u32 = 4u32.wrapping_sub(v77);
    let mut v79: u32 = v78 & 6u32;
    let mut v80: u32 = 3558003743u32.wrapping_sub(v79);
    let mut v81: u32 = v80 ^ 1582756925u32;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 524364u32;
    let mut v84: u32 = 0u32.wrapping_sub(v83);
    let mut v85: u32 = v81.wrapping_add(2242714743u32);
    let mut v86: u32 = v85.wrapping_sub(v83);
    let mut v87: u32 = v86 ^ 266943575u32;
    let mut v88: u32 = v76 | v87;
    let mut v89: u32 = v88 << 1 as u64;
    let mut v90: u32 = v89 & 134u32;
    let mut v91: u32 = v88.wrapping_sub(v90);
    let mut v92: u32 = v91 & 4294967040u32;
    let mut v93: u32 = v91.wrapping_add(195u32);
    let mut v94: u32 = v93 & 255u32;
    let mut v95: u32 = v94 | v92;
    let mut v96: u32 = v95 ^ 247u32;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = v0.wrapping_mul(11 as u64);
    let mut v99: u64 = v98.wrapping_add(38 as u64);
    let mut v100: u64 = v99 & (127 as u64);
    let mut v101: u64 = v73 as u64;
    let mut v102: u64 = v84 as u64;
    let mut v103: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v104: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v105: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v106: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v107: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v108: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v109: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v110: u64 = v41 as u64;
    let mut v111: u64 = v12.wrapping_add(v110);
    let mut v112: u64 = v111 << 32 as u64;
    let mut v113: u64 = v112
        .wrapping_add(45926085296128 as u64);
    let mut v114: u64 = (v113 as i64 >> 30 as u64)
        as u64;
    let mut v115: u64 = v114.wrapping_add(v14);
    let mut v116: u64 = prefix_read_sized::<4>(ctx, v115);
    let mut v117: u64 = v116 << 32 as u64;
    let mut v118: u64 = (v117 as i64 >> 32 as u64)
        as u64;
    let mut v119: u64 = v118.wrapping_add(v6);
    let mut v120: u8 = ((v119 < v118) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v121: u64 = v6 ^ v118;
    let mut v122: u64 = v121
        ^ (18446744073709551615 as u64);
    let mut v123: u64 = v119 ^ v118;
    let mut v124: u64 = v123 & v122;
    let mut v125: u8 = ((v119 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v126: u8 = v119 as u8;
    let mut v127: u8 = (v126 as u64 >> 4 as u64)
        as u8;
    let mut v128: u8 = v127 ^ v126;
    let mut v129: u8 = (v128 as u64 >> 2 as u64)
        as u8;
    let mut v130: u8 = v129 ^ v128;
    let mut v131: u8 = (v130 as u64 >> 1 as u64)
        as u8;
    let mut v132: u8 = v131 ^ v130;
    let mut v133: u64 = v18.wrapping_add(v100);
    let mut v134: u32 = v94 ^ 247u32;
    let mut v135: u64 = v134 as u64;
    prefix_write_sized::<1>(ctx, v133, v135);
    *p0 = v42;
    *v109 = v101;
    *v108 = v97;
    *v107 = v100;
    *v106 = v119;
    *v105 = v102;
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
    let mut v153: u8 = v132 << 2 as u64;
    let mut v154: u8 = v153 & 4u8;
    let mut v155: u8 = v120;
    let mut v156: u8 = v154 | v155;
    let mut v157: u8 = v156 ^ 4u8;
    let mut v158: u64 = v157 as u64;
    let mut v159: u64 = (if v125 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v160: u64 = v119 >> 56 as u64;
    let mut v161: u64 = v160 & (128 as u64);
    let mut v162: u64 = v124 >> 52 as u64;
    let mut v163: u64 = v162 & (2048 as u64);
    let mut v164: u64 = v161 | v159;
    let mut v165: u64 = v164 | v163;
    let mut v166: u64 = v165 | v158;
    *v104 = v166;
    *v103 = 2245 as u64;
    let mut v169: u64 = v119.wrapping_sub(p1);
    return v169;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bae24(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<8>(ctx, v30, v23);
    let mut v32: u64 = v19 << 32 as u64;
    let mut v33: u64 = v32
        .wrapping_add(45934675230720 as u64);
    let mut v34: u64 = (v33 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v21);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(2862628 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073706688987 as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v39;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u64 = p1
        .wrapping_add(2862688 as u64);
    let mut v55: u64 = v40.wrapping_sub(p1);
    *p0 = 973335684 as u64;
    *v0 = v1;
    *v2 = v40;
    *v3 = v54;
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
    let mut v72: u8 = v53 << 2 as u64;
    let mut v73: u8 = v72 & 4u8;
    let mut v74: u8 = v41;
    let mut v75: u8 = v73 | v74;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v40 >> 56 as u64;
    let mut v80: u64 = v79 & (128 as u64);
    let mut v81: u64 = v45 >> 52 as u64;
    let mut v82: u64 = v81 & (2048 as u64);
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v28 = v85;
    *v29 = 2245 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bae60(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = v4
        .wrapping_add(18446744073709547912 as u64);
    let mut v24: u64 = prefix_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v24.wrapping_add(v0);
    let mut v26: u32 = v25 as u32;
    let mut v27: u32 = v26.wrapping_mul(2776553895u32);
    let mut v28: u32 = v27.wrapping_add(2934598740u32);
    let mut v29: u32 = (v28 as u64 >> 16 as u64)
        as u32;
    let mut v30: u32 = v29 ^ v28;
    let mut v31: u32 = v30.wrapping_mul(2776553895u32);
    let mut v32: u32 = (v31 as u64 >> 24 as u64)
        as u32;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v10.wrapping_add(v33);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v25
        .wrapping_add(18446744072736215948 as u64);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v37 ^ v35;
    let mut v39: u64 = v12.wrapping_add(v33);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u64 = v38 ^ v40;
    let mut v42: u64 = v22.wrapping_add(6 as u64);
    let mut v43: u64 = v42.wrapping_add(v33);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v41 ^ v44;
    let mut v46: u32 = v32.wrapping_mul(3u32);
    let mut v47: u32 = v0 as u32;
    let mut v48: u32 = v47.wrapping_mul(9u32);
    let mut v49: u32 = v45 as u32;
    let mut v50: u32 = v46 ^ v49;
    let mut v51: u32 = v50 ^ v31;
    let mut v52: u32 = v51 ^ 2128870653u32;
    let mut v53: u32 = v52.wrapping_add(v48);
    let mut v54: u32 = v51 << 1 as u64;
    let mut v55: u32 = v54 & 506u32;
    let mut v56: u32 = v53.wrapping_add(v55);
    let mut v57: u32 = v56 << 2 as u64;
    let mut v58: u32 = v57.wrapping_add(60u32);
    let mut v59: u32 = v56.wrapping_mul(6u32);
    let mut v60: u32 = v56 << 1 as u64;
    let mut v61: u32 = v58 & 48u32;
    let mut v62: u32 = v60.wrapping_add(215u32);
    let mut v63: u32 = v62.wrapping_sub(v61);
    let mut v64: u32 = v63 & 240u32;
    let mut v65: u32 = v64 ^ 192u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v66 & 448u32;
    let mut v68: u32 = v65.wrapping_add(3102475496u32);
    let mut v69: u32 = v68.wrapping_sub(v67);
    let mut v70: u32 = v59 & 6u32;
    let mut v71: u32 = v70 << 1 as u64;
    let mut v72: u32 = v71 & 4u32;
    let mut v73: u32 = v70.wrapping_add(1064909635u32);
    let mut v74: u32 = v73.wrapping_sub(v72);
    let mut v75: u32 = v69 ^ 986318777u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 526976u32;
    let mut v78: u32 = v74 ^ 2536611398u32;
    let mut v79: u32 = v75.wrapping_sub(v77);
    let mut v80: u32 = v78 << 1 as u64;
    let mut v81: u32 = v80 & 1082133194u32;
    let mut v82: u32 = v79.wrapping_add(3508299080u32);
    let mut v83: u32 = v82 ^ 1396336193u32;
    let mut v84: u32 = v78.wrapping_add(812846437u32);
    let mut v85: u32 = v84.wrapping_sub(v81);
    let mut v86: u32 = v83 << 1 as u64;
    let mut v87: u32 = v86 & 570315978u32;
    let mut v88: u32 = v87 ^ 4294967279u32;
    let mut v89: u32 = v83.wrapping_add(285157998u32);
    let mut v90: u32 = v89.wrapping_add(v88);
    let mut v91: u32 = v85 ^ 2554046566u32;
    let mut v92: u32 = v90 ^ 285157997u32;
    let mut v93: u32 = v92 | v91;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 194u32;
    let mut v96: u64 = v0.wrapping_mul(11 as u64);
    let mut v97: u64 = v96.wrapping_add(33 as u64);
    let mut v98: u64 = v97 & (127 as u64);
    let mut v99: u64 = v20.wrapping_add(v98);
    let mut v100: u32 = v93.wrapping_add(225u32);
    let mut v101: u32 = v100.wrapping_sub(v95);
    let mut v102: u32 = v101 & 255u32;
    let mut v103: u32 = v102 ^ 213u32;
    let mut v104: u64 = v103 as u64;
    prefix_write_sized::<1>(ctx, v99, v104);
    let mut v106: u8 = ((v0 == (973335687 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v107: u64 = v0.wrapping_add(1 as u64);
    let mut v108: u64 = v88 as u64;
    let mut v109: u64 = v45 & (255 as u64);
    let mut v110: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v111: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v112: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v113: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v114: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v115: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v116: u64 = v106 as u64;
    let mut v117: u64 = v14.wrapping_add(v116);
    let mut v118: u64 = v117 << 32 as u64;
    let mut v119: u64 = v118
        .wrapping_add(45943265165312 as u64);
    let mut v120: u64 = (v119 as i64 >> 30 as u64)
        as u64;
    let mut v121: u64 = v120.wrapping_add(v16);
    let mut v122: u64 = prefix_read_sized::<4>(ctx, v121);
    let mut v123: u64 = v122 << 32 as u64;
    let mut v124: u64 = (v123 as i64 >> 32 as u64)
        as u64;
    let mut v125: u64 = v124.wrapping_add(v2);
    let mut v126: u8 = ((v125 < v124) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v127: u64 = v2 ^ v124;
    let mut v128: u64 = v127
        ^ (18446744073709551615 as u64);
    let mut v129: u64 = v125 ^ v124;
    let mut v130: u64 = v129 & v128;
    let mut v131: u8 = ((v125 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v132: u8 = v125 as u8;
    let mut v133: u8 = (v132 as u64 >> 4 as u64)
        as u8;
    let mut v134: u8 = v133 ^ v132;
    let mut v135: u8 = (v134 as u64 >> 2 as u64)
        as u8;
    let mut v136: u8 = v135 ^ v134;
    let mut v137: u8 = (v136 as u64 >> 1 as u64)
        as u8;
    let mut v138: u8 = v137 ^ v136;
    *p0 = v107;
    *v115 = v109;
    *v114 = v125;
    *v1 = v2;
    *v113 = v98;
    *v112 = v108;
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
    let mut v155: u8 = v138 << 2 as u64;
    let mut v156: u8 = v155 & 4u8;
    let mut v157: u8 = v126;
    let mut v158: u8 = v156 | v157;
    let mut v159: u8 = v158 ^ 4u8;
    let mut v160: u64 = v159 as u64;
    let mut v161: u64 = (if v131 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v162: u64 = v125 >> 56 as u64;
    let mut v163: u64 = v162 & (128 as u64);
    let mut v164: u64 = v130 >> 52 as u64;
    let mut v165: u64 = v164 & (2048 as u64);
    let mut v166: u64 = v163 | v161;
    let mut v167: u64 = v166 | v165;
    let mut v168: u64 = v167 | v160;
    *v111 = v168;
    *v110 = 2245 as u64;
    let mut v171: u64 = v125.wrapping_sub(p1);
    return v171;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bafaf(ctx: *mut super::prefix_context, 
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
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v15 << 32 as u64;
    let mut v25: u64 = v24
        .wrapping_add(45999099740160 as u64);
    let mut v26: u64 = (v25 as i64 >> 30 as u64)
        as u64;
    let mut v27: u64 = v26.wrapping_add(v17);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v28 << 32 as u64;
    let mut v30: u64 = (v29 as i64 >> 32 as u64)
        as u64;
    let mut v31: u64 = p1
        .wrapping_add(2863023 as u64);
    let mut v32: u64 = v30.wrapping_add(v31);
    let mut v33: u8 = ((v32 < v31) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v34: u64 = (18446744073706688592 as u64)
        .wrapping_sub(p1);
    let mut v35: u64 = v34 ^ v30;
    let mut v36: u64 = v32 ^ v31;
    let mut v37: u64 = v36 & v35;
    let mut v38: u8 = ((v32 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = v32 as u8;
    let mut v40: u8 = (v39 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v40 ^ v39;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v24
        .wrapping_add(455266533376 as u64);
    let mut v47: u64 = p1
        .wrapping_add(6880032 as u64);
    let mut v48: u64 = (v46 as i64 >> 29 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v47);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50
        .wrapping_add(18446744073217803969 as u64);
    let mut v52: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v24
        .wrapping_add(906238099456 as u64);
    let mut v55: u64 = (v54 as i64 >> 29 as u64)
        as u64;
    let mut v56: u64 = v55.wrapping_add(v47);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(18446744071679263002 as u64);
    let mut v59: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v24
        .wrapping_add(2413771620352 as u64);
    let mut v62: u64 = (v61 as i64 >> 29 as u64)
        as u64;
    let mut v63: u64 = v62.wrapping_add(v47);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(18446744072119597817 as u64);
    let mut v66: u64 = v8
        .wrapping_add(18446744073709551552 as u64);
    prefix_write_sized::<8>(ctx, v66, v65);
    let mut v68: u64 = p1
        .wrapping_add(2863168 as u64);
    let mut v69: u64 = v8
        .wrapping_add(18446744073709551344 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v8
        .wrapping_add(18446744073709551320 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v32.wrapping_sub(p1);
    *p0 = 106591277 as u64;
    *v0 = v1;
    *v2 = v32;
    *v3 = v65;
    *v4 = v47;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v50;
    *v12 = v70;
    *v13 = v68;
    *v14 = v15;
    *v16 = v64;
    *v18 = v72;
    *v19 = v20;
    *v21 = v57;
    let mut v90: u8 = v45 << 2 as u64;
    let mut v91: u8 = v90 & 4u8;
    let mut v92: u8 = v33;
    let mut v93: u8 = v91 | v92;
    let mut v94: u8 = v93 ^ 4u8;
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = (if v38 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v97: u64 = v32 >> 56 as u64;
    let mut v98: u64 = v97 & (128 as u64);
    let mut v99: u64 = v37 >> 52 as u64;
    let mut v100: u64 = v99 & (2048 as u64);
    let mut v101: u64 = v98 | v96;
    let mut v102: u64 = v101 | v100;
    let mut v103: u64 = v102 | v95;
    *v22 = v103;
    *v23 = 2245 as u64;
    return v73;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb040(ctx: *mut super::prefix_context, 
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
    let mut v21: u64 = v2
        .wrapping_add(18446744073709548712 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v22.wrapping_add(v0);
    let mut v24: u64 = prefix_read_sized::<4>(ctx, v16);
    let mut v25: u64 = v24 << 32 as u64;
    let mut v26: u64 = (v25 as i64 >> 32 as u64)
        as u64;
    let mut v27: u64 = v23
        .wrapping_add(2040892371 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v8);
    let mut v29: u64 = v26
        & (18446744072172073052 as u64);
    let mut v30: u64 = v29.wrapping_add(v28);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 ^ v27;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33 & 2147483647u32;
    let mut v35: u32 = v34.wrapping_mul(2776553895u32);
    let mut v36: u32 = (v35 as u64 >> 16 as u64)
        as u32;
    let mut v37: u32 = v36 ^ v35;
    let mut v38: u32 = v37.wrapping_mul(2776553895u32);
    let mut v39: u32 = (v38 as u64 >> 24 as u64)
        as u32;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v6
        .wrapping_add(18446744073217803969 as u64);
    let mut v42: u64 = v41.wrapping_add(v40);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v23
        .wrapping_add(10967788065343860525 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u64 = v45 ^ v43;
    let mut v47: u64 = v20
        .wrapping_add(18446744071679263002 as u64);
    let mut v48: u64 = v47.wrapping_add(v40);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v46 ^ v49;
    let mut v51: u64 = v40
        .wrapping_mul(175 as u64);
    let mut v52: u64 = v14
        .wrapping_add(18446744072119597817 as u64);
    let mut v53: u64 = v52.wrapping_add(v40);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u64 = v50 ^ v54;
    let mut v56: u64 = v38 as u64;
    let mut v57: u64 = v55 ^ v56;
    let mut v58: u64 = v57 ^ v51;
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v0 as u32;
    let mut v61: u32 = v60.wrapping_mul(11u32);
    let mut v62: u32 = v59 ^ 3749685983u32;
    let mut v63: u32 = v59 << 1 as u64;
    let mut v64: u32 = v63 & 446u32;
    let mut v65: u32 = v61.wrapping_add(2364222483u32);
    let mut v66: u32 = v65.wrapping_add(v62);
    let mut v67: u32 = v66.wrapping_add(v64);
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v67 << 2 as u64;
    let mut v70: u32 = v67.wrapping_mul(6u32);
    let mut v71: u32 = v70.wrapping_add(5u32);
    let mut v72: u32 = v71 & 6u32;
    let mut v73: u32 = v72 ^ 2u32;
    let mut v74: u32 = 1840838983u32.wrapping_sub(v73);
    let mut v75: u32 = v69.wrapping_add(44u32);
    let mut v76: u32 = v75 & 80u32;
    let mut v77: u32 = v68.wrapping_sub(v76);
    let mut v78: u32 = v77.wrapping_add(62u32);
    let mut v79: u32 = v78 & 240u32;
    let mut v80: u32 = v79 ^ 160u32;
    let mut v81: u32 = v77 << 1 as u64;
    let mut v82: u32 = v81.wrapping_add(60u32);
    let mut v83: u32 = v82 & 32u32;
    let mut v84: u32 = v74 ^ 2935814727u32;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 2189427212u32;
    let mut v87: u32 = v80.wrapping_sub(v83);
    let mut v88: u32 = v87.wrapping_add(412063771u32);
    let mut v89: u32 = v88 ^ 1638041631u32;
    let mut v90: u32 = v89.wrapping_add(1959203714u32);
    let mut v91: u32 = v84.wrapping_add(4259496270u32);
    let mut v92: u32 = v91.wrapping_sub(v86);
    let mut v93: u32 = v90 ^ 233440014u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 2807301728u32;
    let mut v96: u32 = v93.wrapping_add(1403650864u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = v92 ^ 1051116110u32;
    let mut v99: u32 = v97 ^ 1403650864u32;
    let mut v100: u32 = v99 | v98;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 142u32;
    let mut v103: u32 = v100.wrapping_sub(v102);
    let mut v104: u32 = v103.wrapping_add(199u32);
    let mut v105: u32 = v104 & 255u32;
    let mut v106: u32 = v61.wrapping_add(10u32);
    let mut v107: u32 = v106 & 127u32;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = v18.wrapping_add(v108);
    let mut v110: u32 = v105 ^ 243u32;
    let mut v111: u64 = v110 as u64;
    prefix_write_sized::<1>(ctx, v109, v111);
    let mut v113: u8 = ((v0 == (106591288 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v114: u64 = v0.wrapping_add(1 as u64);
    let mut v115: u32 = v103 & 4294967040u32;
    let mut v116: u32 = v105 | v115;
    let mut v117: u32 = v116 ^ 243u32;
    let mut v118: u64 = v117 as u64;
    let mut v119: u64 = v93 as u64;
    let mut v120: u32 = v73.wrapping_mul(4294967294u32);
    let mut v121: u64 = v120 as u64;
    let mut v122: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v123: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v124: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v125: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v126: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v127: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v128: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v129: u64 = (if v113 as i32 != 0 {
        10708 as u64
    } else {
        10707 as u64
    }) as u64;
    let mut v130: u64 = v129.wrapping_add(v12);
    let mut v131: u64 = v130 << 32 as u64;
    let mut v132: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v133: u64 = (v131 as i64 >> 30 as u64)
        as u64;
    let mut v134: u64 = v133.wrapping_add(v132);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v135 << 32 as u64;
    let mut v137: u64 = (v136 as i64 >> 32 as u64)
        as u64;
    let mut v138: u64 = v137.wrapping_add(v10);
    let mut v139: u8 = ((v138 < v137) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v140: u64 = v10 ^ v137;
    let mut v141: u64 = v140
        ^ (18446744073709551615 as u64);
    let mut v142: u64 = v138 ^ v137;
    let mut v143: u64 = v142 & v141;
    let mut v144: u8 = ((v138 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v145: u8 = v138 as u8;
    let mut v146: u8 = (v145 as u64 >> 4 as u64)
        as u8;
    let mut v147: u8 = v146 ^ v145;
    let mut v148: u8 = (v147 as u64 >> 2 as u64)
        as u8;
    let mut v149: u8 = v148 ^ v147;
    let mut v150: u8 = (v149 as u64 >> 1 as u64)
        as u8;
    let mut v151: u8 = v150 ^ v149;
    *p0 = v114;
    *v128 = v121;
    *v127 = v138;
    *v126 = v132;
    *v125 = v118;
    *v124 = v119;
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
    let mut v168: u8 = v151 << 2 as u64;
    let mut v169: u8 = v168 & 4u8;
    let mut v170: u8 = v139;
    let mut v171: u8 = v169 | v170;
    let mut v172: u8 = v171 ^ 4u8;
    let mut v173: u64 = v172 as u64;
    let mut v174: u64 = (if v144 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v175: u64 = v138 >> 56 as u64;
    let mut v176: u64 = v175 & (128 as u64);
    let mut v177: u64 = v143 >> 52 as u64;
    let mut v178: u64 = v177 & (2048 as u64);
    let mut v179: u64 = v176 | v174;
    let mut v180: u64 = v179 | v178;
    let mut v181: u64 = v180 | v173;
    *v123 = v181;
    *v122 = 2245 as u64;
    let mut v184: u64 = v138.wrapping_sub(p1);
    return v184;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb1b1(ctx: *mut super::prefix_context, 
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
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v18 << 32 as u64;
    let mut v28: u64 = v27
        .wrapping_add(45994804772864 as u64);
    let mut v29: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v30: u64 = (v28 as i64 >> 30 as u64)
        as u64;
    let mut v31: u64 = v30.wrapping_add(v29);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = (v33 as i64 >> 32 as u64)
        as u64;
    let mut v35: u64 = p1
        .wrapping_add(2863537 as u64);
    let mut v36: u64 = v34.wrapping_add(v35);
    let mut v37: u8 = ((v36 < v35) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v38: u64 = (18446744073706688078 as u64)
        .wrapping_sub(p1);
    let mut v39: u64 = v38 ^ v34;
    let mut v40: u64 = v36 ^ v35;
    let mut v41: u64 = v40 & v39;
    let mut v42: u8 = ((v36 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v43: u8 = v36 as u8;
    let mut v44: u8 = (v43 as u64 >> 4 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u8 = (v45 as u64 >> 2 as u64) as u8;
    let mut v47: u8 = v46 ^ v45;
    let mut v48: u8 = (v47 as u64 >> 1 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v36.wrapping_sub(p1);
    *p0 = 1833504376 as u64;
    *v0 = v1;
    *v2 = v36;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v53;
    *v14 = v51;
    *v16 = v55;
    *v17 = v18;
    *v19 = v29;
    *v20 = v21;
    *v22 = v23;
    *v24 = v15;
    let mut v73: u8 = v49 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v37;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v42 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v36 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v41 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v25 = v86;
    *v26 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb1f0(ctx: *mut super::prefix_context, 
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
    let mut v21: u64 = v2
        .wrapping_add(18446744073709548712 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v22.wrapping_add(v0);
    let mut v24: u64 = prefix_read_sized::<4>(ctx, v16);
    let mut v25: u64 = v24 << 32 as u64;
    let mut v26: u64 = (v25 as i64 >> 32 as u64)
        as u64;
    let mut v27: u64 = v23
        .wrapping_add(313979284 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v20);
    let mut v29: u64 = v26
        & (18446744072172073052 as u64);
    let mut v30: u64 = v29.wrapping_add(v28);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 ^ v27;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33 & 2147483647u32;
    let mut v35: u32 = v34.wrapping_mul(2776553895u32);
    let mut v36: u32 = (v35 as u64 >> 16 as u64)
        as u32;
    let mut v37: u32 = v36 ^ v35;
    let mut v38: u32 = v37.wrapping_mul(2776553895u32);
    let mut v39: u32 = (v38 as u64 >> 24 as u64)
        as u32;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v6.wrapping_add(v40);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v23
        .wrapping_add(10967788063616947438 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v44 ^ v42;
    let mut v46: u64 = v8.wrapping_add(v40);
    let mut v47: u64 = prefix_read_sized::<1>(ctx, v46);
    let mut v48: u64 = v45 ^ v47;
    let mut v49: u64 = v40
        .wrapping_mul(175 as u64);
    let mut v50: u64 = v10.wrapping_add(v40);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v48 ^ v51;
    let mut v53: u64 = v38 as u64;
    let mut v54: u64 = v49 ^ v53;
    let mut v55: u64 = v54 ^ v52;
    let mut v56: u32 = v55 as u32;
    let mut v57: u32 = v0 as u32;
    let mut v58: u32 = v57.wrapping_mul(13u32);
    let mut v59: u32 = v56 ^ 4286558967u32;
    let mut v60: u32 = v59.wrapping_add(v58);
    let mut v61: u32 = v56 << 1 as u64;
    let mut v62: u32 = v61 & 494u32;
    let mut v63: u32 = v60.wrapping_add(v62);
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v63 << 2 as u64;
    let mut v66: u32 = v63.wrapping_mul(6u32);
    let mut v67: u32 = v65.wrapping_add(4u32);
    let mut v68: u32 = v67 & 76u32;
    let mut v69: u32 = v66 & 6u32;
    let mut v70: u32 = v69 ^ 4u32;
    let mut v71: u32 = v60 << 2 as u64;
    let mut v72: u32 = v71 & 4u32;
    let mut v73: u32 = v64.wrapping_add(168u32);
    let mut v74: u32 = v73.wrapping_sub(v68);
    let mut v75: u32 = v74 & 240u32;
    let mut v76: u32 = v75 ^ 4294967199u32;
    let mut v77: u32 = v76.wrapping_add(227182847u32);
    let mut v78: u32 = v77 ^ 80463998u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v70.wrapping_sub(v72);
    let mut v81: u32 = v80.wrapping_add(736098347u32);
    let mut v82: u32 = v79 & 131296u32;
    let mut v83: u32 = v78.wrapping_add(1149708408u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u32 = v81 ^ 166689065u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 67109392u32;
    let mut v88: u32 = v85.wrapping_add(1582175177u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v84 & 3221225463u32;
    let mut v91: u32 = v90 ^ 231106616u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 838102442u32;
    let mut v94: u32 = v91.wrapping_add(1492793045u32);
    let mut v95: u32 = v94.wrapping_sub(v93);
    let mut v96: u32 = v89 ^ 2088669901u32;
    let mut v97: u32 = v95 ^ 1492793045u32;
    let mut v98: u32 = v97 | v96;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 178u32;
    let mut v101: u32 = v98.wrapping_sub(v100);
    let mut v102: u64 = v0.wrapping_mul(11 as u64);
    let mut v103: u64 = v102
        .wrapping_add(85 as u64);
    let mut v104: u32 = v101.wrapping_add(89u32);
    let mut v105: u32 = v104 & 255u32;
    let mut v106: u64 = v103 & (127 as u64);
    let mut v107: u64 = v18.wrapping_add(v106);
    let mut v108: u32 = v105 ^ 109u32;
    let mut v109: u64 = v108 as u64;
    prefix_write_sized::<1>(ctx, v107, v109);
    let mut v111: u8 = ((v0 == (1833504391 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v112: u64 = v0.wrapping_add(1 as u64);
    let mut v113: u32 = v101 & 4294967040u32;
    let mut v114: u32 = v105 | v113;
    let mut v115: u32 = v114 ^ 109u32;
    let mut v116: u64 = v115 as u64;
    let mut v117: u64 = v68 as u64;
    let mut v118: u64 = v52 & (255 as u64);
    let mut v119: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v120: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v121: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v122: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v123: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v124: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v125: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v126: u64 = v111 as u64;
    let mut v127: u64 = (if v111 as i32 != 0 {
        10706 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v128: u64 = v12.wrapping_add(v127);
    let mut v129: u64 = v128 & (4294967295 as u64);
    let mut v130: u64 = v12.wrapping_add(v126);
    let mut v131: u64 = v130 << 32 as u64;
    let mut v132: u64 = v131
        .wrapping_add(45964740001792 as u64);
    let mut v133: u64 = (v132 as i64 >> 30 as u64)
        as u64;
    let mut v134: u64 = v133.wrapping_add(v14);
    let mut v135: u64 = prefix_read_sized::<4>(ctx, v134);
    let mut v136: u64 = v135 << 32 as u64;
    let mut v137: u64 = (v136 as i64 >> 32 as u64)
        as u64;
    let mut v138: u64 = p1
        .wrapping_add(2863600 as u64);
    let mut v139: u64 = v137.wrapping_add(v138);
    let mut v140: u8 = ((v139 < v137) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v141: u64 = (18446744073706688015 as u64)
        .wrapping_sub(p1);
    let mut v142: u64 = v141 ^ v137;
    let mut v143: u64 = v139 ^ v137;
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
    *p0 = v112;
    *v125 = v118;
    *v124 = v139;
    *v123 = v138;
    *v122 = v116;
    *v121 = v117;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v129;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    let mut v169: u8 = v152 << 2 as u64;
    let mut v170: u8 = v169 & 4u8;
    let mut v171: u8 = v140;
    let mut v172: u8 = v170 | v171;
    let mut v173: u8 = v172 ^ 4u8;
    let mut v174: u64 = v173 as u64;
    let mut v175: u64 = (if v145 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v176: u64 = v139 >> 56 as u64;
    let mut v177: u64 = v176 & (128 as u64);
    let mut v178: u64 = v144 >> 52 as u64;
    let mut v179: u64 = v178 & (2048 as u64);
    let mut v180: u64 = v177 | v175;
    let mut v181: u64 = v180 | v179;
    let mut v182: u64 = v181 | v174;
    *v120 = v182;
    *v119 = 2245 as u64;
    let mut v185: u64 = v139.wrapping_sub(p1);
    return v185;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb36c(ctx: *mut super::prefix_context, 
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
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = v10
        .wrapping_add(18446744073709543872 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v20 << 32 as u64;
    let mut v33: u64 = v20
        .wrapping_add(4294967294 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v35.wrapping_add(v22);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(2863980 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073706687635 as u64)
        .wrapping_sub(p1);
    let mut v44: u64 = v43 ^ v39;
    let mut v45: u64 = v41 ^ v40;
    let mut v46: u64 = v45 & v44;
    let mut v47: u8 = ((v41 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = v41 as u8;
    let mut v49: u8 = (v48 as u64 >> 4 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 2 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 1 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u64 = v41.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = 948036811 as u64;
    *v4 = v41;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v34;
    *v21 = v22;
    *v23 = v24;
    *v25 = v31;
    *v26 = v27;
    let mut v72: u8 = v54 << 2 as u64;
    let mut v73: u8 = v72 & 4u8;
    let mut v74: u8 = v42;
    let mut v75: u8 = v73 | v74;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v47 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v41 >> 56 as u64;
    let mut v80: u64 = v79 & (128 as u64);
    let mut v81: u64 = v46 >> 52 as u64;
    let mut v82: u64 = v81 & (2048 as u64);
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v28 = v85;
    *v29 = 2245 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb3a0(ctx: *mut super::prefix_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = *v20;
    let mut v22: u64 = v3
        .wrapping_add(18446744073709548712 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v23.wrapping_add(v1);
    let mut v25: u64 = prefix_read_sized::<4>(ctx, v17);
    let mut v26: u64 = v25 << 32 as u64;
    let mut v27: u64 = (v26 as i64 >> 32 as u64)
        as u64;
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v29: u64 = v24
        .wrapping_add(1199446865 as u64);
    let mut v30: u64 = v27
        & (18446744072172073052 as u64);
    let mut v31: u64 = v30.wrapping_add(v28);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32 ^ v29;
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = v34 & 2147483647u32;
    let mut v36: u32 = v35.wrapping_mul(2776553895u32);
    let mut v37: u32 = (v36 as u64 >> 16 as u64)
        as u32;
    let mut v38: u32 = v37 ^ v36;
    let mut v39: u32 = v38.wrapping_mul(2776553895u32);
    let mut v40: u32 = (v39 as u64 >> 24 as u64)
        as u32;
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v7.wrapping_add(v41);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v24
        .wrapping_add(10967788064502415019 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u64 = v45 ^ v43;
    let mut v47: u64 = v9.wrapping_add(v41);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v46 ^ v48;
    let mut v50: u64 = v11.wrapping_add(v41);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v49 ^ v51;
    let mut v53: u64 = v41
        .wrapping_mul(175 as u64);
    let mut v54: u64 = v39 as u64;
    let mut v55: u32 = v1 as u32;
    let mut v56: u32 = v55.wrapping_mul(15u32);
    let mut v57: u64 = v52 ^ v54;
    let mut v58: u64 = v57 ^ v53;
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v59 ^ 2030042543u32;
    let mut v61: u32 = v60.wrapping_add(v56);
    let mut v62: u32 = v59 << 1 as u64;
    let mut v63: u32 = v62 & 350u32;
    let mut v64: u32 = v61.wrapping_add(v63);
    let mut v65: u32 = v64 << 2 as u64;
    let mut v66: u32 = v65.wrapping_add(48u32);
    let mut v67: u32 = v64 << 1 as u64;
    let mut v68: u32 = v67.wrapping_add(5u32);
    let mut v69: u32 = v66 & 120u32;
    let mut v70: u32 = v67.wrapping_add(84u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v71 & 240u32;
    let mut v73: u32 = v72 ^ 48u32;
    let mut v74: u32 = v68 & 6u32;
    let mut v75: u32 = v73 << 1 as u64;
    let mut v76: u32 = v75 & 160u32;
    let mut v77: u32 = v73.wrapping_add(1640939355u32);
    let mut v78: u32 = v77.wrapping_sub(v76);
    let mut v79: u32 = v74 ^ 4u32;
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v80 & 8u32;
    let mut v82: u32 = v79.wrapping_add(242267972u32);
    let mut v83: u32 = v82.wrapping_sub(v81);
    let mut v84: u32 = v78 ^ 562993499u32;
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85 & 8397600u32;
    let mut v87: u32 = v83 ^ 49721156u32;
    let mut v88: u32 = v84.wrapping_add(610865558u32);
    let mut v89: u32 = v88.wrapping_sub(v86);
    let mut v90: u32 = v87 << 1 as u64;
    let mut v91: u32 = v90 & 17571944u32;
    let mut v92: u32 = v89 & 4294967287u32;
    let mut v93: u32 = v92 ^ 1680422814u32;
    let mut v94: u32 = v87.wrapping_add(596087093u32);
    let mut v95: u32 = v94.wrapping_sub(v91);
    let mut v96: u32 = v93 << 1 as u64;
    let mut v97: u32 = v96 & 885878602u32;
    let mut v98: u32 = 0u32.wrapping_sub(v97);
    let mut v99: u32 = v93.wrapping_add(442939301u32);
    let mut v100: u32 = v99.wrapping_sub(v97);
    let mut v101: u32 = v95 ^ 788629813u32;
    let mut v102: u32 = v100 ^ 442939301u32;
    let mut v103: u32 = v102 | v101;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104 & 106u32;
    let mut v106: u64 = v1.wrapping_mul(11 as u64);
    let mut v107: u64 = v106
        .wrapping_add(116 as u64);
    let mut v108: u64 = v107 & (127 as u64);
    let mut v109: u64 = v19.wrapping_add(v108);
    let mut v110: u32 = v103.wrapping_add(53u32);
    let mut v111: u32 = v110.wrapping_sub(v105);
    let mut v112: u32 = v111 & 255u32;
    let mut v113: u32 = v112 ^ 1u32;
    let mut v114: u64 = v113 as u64;
    prefix_write_sized::<1>(ctx, v109, v114);
    let mut v116: u8 = ((v1 == (948036826 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v117: u64 = v1.wrapping_add(1 as u64);
    let mut v118: u64 = v98 as u64;
    let mut v119: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v120: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v121: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v122: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v123: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v124: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v125: u64 = (if v116 as i32 != 0 {
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v126: u64 = v13.wrapping_add(v125);
    let mut v127: u64 = v126 & (4294967295 as u64);
    let mut v128: u64 = v116 as u64;
    let mut v129: u64 = v13.wrapping_add(v128);
    let mut v130: u64 = v129 << 32 as u64;
    let mut v131: u64 = (v130 as i64 >> 30 as u64)
        as u64;
    let mut v132: u64 = v131.wrapping_add(v15);
    let mut v133: u64 = prefix_read_sized::<4>(ctx, v132);
    let mut v134: u64 = v133 << 32 as u64;
    let mut v135: u64 = (v134 as i64 >> 32 as u64)
        as u64;
    let mut v136: u64 = p1
        .wrapping_add(2864032 as u64);
    let mut v137: u64 = v135.wrapping_add(v136);
    let mut v138: u8 = ((v137 < v135) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v139: u64 = (18446744073706687583 as u64)
        .wrapping_sub(p1);
    let mut v140: u64 = v139 ^ v135;
    let mut v141: u64 = v137 ^ v135;
    let mut v142: u64 = v141 & v140;
    let mut v143: u8 = ((v137 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v144: u8 = v137 as u8;
    let mut v145: u8 = (v144 as u64 >> 4 as u64)
        as u8;
    let mut v146: u8 = v145 ^ v144;
    let mut v147: u8 = (v146 as u64 >> 2 as u64)
        as u8;
    let mut v148: u8 = v147 ^ v146;
    let mut v149: u8 = (v148 as u64 >> 1 as u64)
        as u8;
    let mut v150: u8 = v149 ^ v148;
    *p0 = v137;
    *v124 = v41;
    *v0 = v117;
    *v123 = v136;
    *v122 = v108;
    *v121 = v118;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v127;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    let mut v167: u8 = v150 << 2 as u64;
    let mut v168: u8 = v167 & 4u8;
    let mut v169: u8 = v138;
    let mut v170: u8 = v168 | v169;
    let mut v171: u8 = v170 ^ 4u8;
    let mut v172: u64 = v171 as u64;
    let mut v173: u64 = (if v143 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v174: u64 = v137 >> 56 as u64;
    let mut v175: u64 = v174 & (128 as u64);
    let mut v176: u64 = v142 >> 52 as u64;
    let mut v177: u64 = v176 & (2048 as u64);
    let mut v178: u64 = v175 | v173;
    let mut v179: u64 = v178 | v177;
    let mut v180: u64 = v179 | v172;
    *v120 = v180;
    *v119 = 2245 as u64;
    let mut v183: u64 = v137.wrapping_sub(p1);
    return v183;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb500(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709547616 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v8
        .wrapping_add(18446744073709543872 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v15 << 32 as u64;
    let mut v30: u64 = v15.wrapping_add(3 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = (v29 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v32.wrapping_add(v17);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(2864384 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073706687231 as u64)
        .wrapping_sub(p1);
    let mut v41: u64 = v40 ^ v36;
    let mut v42: u64 = v38 ^ v37;
    let mut v43: u64 = v42 & v41;
    let mut v44: u8 = ((v38 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = v38 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = v46 ^ v45;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u64 = p1
        .wrapping_add(2864464 as u64);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709540464 as u64);
    let mut v54: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v55: u64 = v8
        .wrapping_add(18446744073709540512 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709540520 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v38.wrapping_sub(p1);
    *p0 = v26;
    *v0 = v1;
    *v2 = 1103572645 as u64;
    *v3 = v17;
    *v4 = v38;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v52;
    *v12 = v58;
    *v13 = v54;
    *v14 = v31;
    *v16 = v28;
    *v18 = v19;
    *v20 = v56;
    *v21 = v22;
    let mut v76: u8 = v51 << 2 as u64;
    let mut v77: u8 = v76 & 4u8;
    let mut v78: u8 = v39;
    let mut v79: u8 = v77 | v78;
    let mut v80: u8 = v79 ^ 4u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v38 >> 56 as u64;
    let mut v84: u64 = v83 & (128 as u64);
    let mut v85: u64 = v43 >> 52 as u64;
    let mut v86: u64 = v85 & (2048 as u64);
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v23 = v89;
    *v24 = 2245 as u64;
    return v59;
}
pub(crate) unsafe fn temari_spc_prefix_material_2bb550(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = prefix_read_sized::<4>(ctx, v18);
    let mut v24: u64 = v23 << 32 as u64;
    let mut v25: u64 = (v24 as i64 >> 32 as u64)
        as u64;
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v27: u64 = v2.wrapping_add(v0);
    let mut v28: u64 = v25
        & (18446744072878375108 as u64);
    let mut v29: u64 = v27
        .wrapping_add(1043911003 as u64);
    let mut v30: u64 = v28.wrapping_add(v26);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u64 = v31 ^ v29;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33 & 2147483647u32;
    let mut v35: u32 = v34.wrapping_mul(2776553895u32);
    let mut v36: u32 = (v35 as u64 >> 16 as u64)
        as u32;
    let mut v37: u32 = v36 ^ v35;
    let mut v38: u32 = v37.wrapping_mul(2776553895u32);
    let mut v39: u32 = (v38 as u64 >> 24 as u64)
        as u32;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v10.wrapping_add(v40);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v27
        .wrapping_add(18446744072605978971 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v44 ^ v42;
    let mut v46: u64 = v12.wrapping_add(1 as u64);
    let mut v47: u64 = v46.wrapping_add(v40);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v45 ^ v48;
    let mut v50: u64 = v40.wrapping_mul(13 as u64);
    let mut v51: u64 = v20.wrapping_add(2 as u64);
    let mut v52: u64 = v51.wrapping_add(v40);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u64 = v49 ^ v53;
    let mut v55: u64 = v38 as u64;
    let mut v56: u32 = v2 as u32;
    let mut v57: u64 = v50 ^ v55;
    let mut v58: u64 = v57 ^ v54;
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v56.wrapping_mul(17u32);
    let mut v61: u32 = v59 ^ 1474297790u32;
    let mut v62: u32 = v61.wrapping_add(v60);
    let mut v63: u32 = v59 << 1 as u64;
    let mut v64: u32 = v63 & 380u32;
    let mut v65: u32 = v62.wrapping_add(v64);
    let mut v66: u32 = v62 << 1 as u64;
    let mut v67: u32 = v66.wrapping_add(3u32);
    let mut v68: u32 = v65 << 2 as u64;
    let mut v69: u32 = v68.wrapping_add(52u32);
    let mut v70: u32 = v65 << 1 as u64;
    let mut v71: u32 = v69 & 40u32;
    let mut v72: u32 = v70.wrapping_add(14u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u32 = v73 & 240u32;
    let mut v75: u32 = v74 ^ 112u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 192u32;
    let mut v78: u32 = v67 & 6u32;
    let mut v79: u32 = v75.wrapping_add(1825918564u32);
    let mut v80: u32 = v79.wrapping_sub(v77);
    let mut v81: u32 = 87u32.wrapping_sub(v78);
    let mut v82: u32 = v80 ^ 1021249668u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v83 & 538183136u32;
    let mut v85: u32 = v82.wrapping_add(431952628u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v86 & 4294967287u32;
    let mut v88: u32 = v87 ^ 1236620540u32;
    let mut v89: u32 = v88 << 1 as u64;
    let mut v90: u32 = v89 & 1444159942u32;
    let mut v91: u32 = v90 ^ 4294967279u32;
    let mut v92: u32 = v88.wrapping_add(1795821804u32);
    let mut v93: u32 = v92.wrapping_add(v91);
    let mut v94: u32 = v81 ^ 87u32;
    let mut v95: u32 = v93 ^ 1795821803u32;
    let mut v96: u32 = v95 | v94;
    let mut v97: u32 = v95 << 1 as u64;
    let mut v98: u32 = v97 & 178u32;
    let mut v99: u64 = v2.wrapping_mul(11 as u64);
    let mut v100: u64 = v99
        .wrapping_add(70 as u64);
    let mut v101: u64 = v100 & (127 as u64);
    let mut v102: u64 = v16.wrapping_add(v101);
    let mut v103: u32 = v96.wrapping_add(217u32);
    let mut v104: u32 = v103.wrapping_sub(v98);
    let mut v105: u32 = v104 & 255u32;
    let mut v106: u32 = v105 ^ 237u32;
    let mut v107: u64 = v106 as u64;
    prefix_write_sized::<1>(ctx, v102, v107);
    let mut v109: u8 = ((v2 == (1103572660 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v110: u64 = v2.wrapping_add(1 as u64);
    let mut v111: u32 = v14 as u32;
    let mut v112: u64 = v91 as u64;
    let mut v113: u64 = v54 & (255 as u64);
    let mut v114: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v115: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v116: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v117: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v118: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v119: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v120: u32 = v109 as u32;
    let mut v121: u32 = v111.wrapping_sub(v120);
    let mut v122: u64 = v121 as u64;
    let mut v123: u32 = v111.wrapping_add(v120);
    let mut v124: u64 = v123 as i32 as u64;
    let mut v125: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v126: u64 = v124 << 2 as u64;
    let mut v127: u64 = v126.wrapping_add(v125);
    let mut v128: u64 = prefix_read_sized::<4>(ctx, v127);
    let mut v129: u64 = v128 << 32 as u64;
    let mut v130: u64 = (v129 as i64 >> 32 as u64)
        as u64;
    let mut v131: u64 = v130.wrapping_add(v8);
    let mut v132: u8 = ((v131 < v130) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v133: u64 = v8 ^ v130;
    let mut v134: u64 = v133
        ^ (18446744073709551615 as u64);
    let mut v135: u64 = v131 ^ v130;
    let mut v136: u64 = v135 & v134;
    let mut v137: u8 = ((v131 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v138: u8 = v131 as u8;
    let mut v139: u8 = (v138 as u64 >> 4 as u64)
        as u8;
    let mut v140: u8 = v139 ^ v138;
    let mut v141: u8 = (v140 as u64 >> 2 as u64)
        as u8;
    let mut v142: u8 = v141 ^ v140;
    let mut v143: u8 = (v142 as u64 >> 1 as u64)
        as u8;
    let mut v144: u8 = v143 ^ v142;
    *p0 = v0;
    *v119 = v113;
    *v1 = v110;
    *v118 = v131;
    *v117 = v125;
    *v116 = v112;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v122;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    let mut v161: u8 = v144 << 2 as u64;
    let mut v162: u8 = v161 & 4u8;
    let mut v163: u8 = v132;
    let mut v164: u8 = v162 | v163;
    let mut v165: u8 = v164 ^ 4u8;
    let mut v166: u64 = v165 as u64;
    let mut v167: u64 = (if v137 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v168: u64 = v131 >> 56 as u64;
    let mut v169: u64 = v168 & (128 as u64);
    let mut v170: u64 = v136 >> 52 as u64;
    let mut v171: u64 = v170 & (2048 as u64);
    let mut v172: u64 = v169 | v167;
    let mut v173: u64 = v172 | v171;
    let mut v174: u64 = v173 | v166;
    *v115 = v174;
    *v114 = 2245 as u64;
    let mut v177: u64 = v131.wrapping_sub(p1);
    return v177;
}
pub(crate) unsafe fn temari_spc_prefix_material_4876be(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v24 << 32 as u64;
    let mut v30: u64 = v24.wrapping_add(7 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = (v29 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v32.wrapping_add(v18);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(4748990 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073704802625 as u64)
        .wrapping_sub(p1);
    let mut v41: u64 = v40 ^ v36;
    let mut v42: u64 = v38 ^ v37;
    let mut v43: u64 = v42 & v41;
    let mut v44: u8 = ((v38 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = v38 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = v46 ^ v45;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = v48 ^ v47;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u64 = p1
        .wrapping_add(2857568 as u64);
    let mut v53: u64 = v8
        .wrapping_add(18446744073709540024 as u64);
    let mut v54: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = p1
        .wrapping_add(4923159 as u64);
    let mut v57: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = p1
        .wrapping_add(14080 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = p1
        .wrapping_add(14088 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((192 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u64 = p1
        .wrapping_add(7904 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = p1
        .wrapping_add(7912 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: *mut u64 = (p0 as *mut u8)
        .offset((176 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v69: u64 = v38.wrapping_sub(p1);
    *p0 = v56;
    *v0 = v52;
    *v1 = v2;
    *v3 = v38;
    *v4 = 11305145203952872488 as u64;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v31;
    *v25 = v26;
    let mut v86: *mut u64 = (p0 as *mut u8)
        .offset((208 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *v86 = v60;
    let mut v88: *mut u64 = (p0 as *mut u8)
        .offset((216 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *v88 = v62;
    let mut v90: *mut u64 = (p0 as *mut u8)
        .offset((144 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    memset(
        v63 as *mut ::core::ffi::c_void,
        255 as u64 as i32,
        16 as u64 as usize,
    );
    *v90 = v65;
    let mut v93: *mut u64 = (p0 as *mut u8)
        .offset((152 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *v93 = v67;
    let mut v95: u8 = v51 << 2 as u64;
    let mut v96: u8 = v95 & 4u8;
    let mut v97: u8 = v39;
    let mut v98: u8 = v96 | v97;
    let mut v99: u8 = v98 ^ 4u8;
    let mut v100: u64 = v99 as u64;
    let mut v101: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v102: u64 = v38 >> 56 as u64;
    let mut v103: u64 = v102 & (128 as u64);
    let mut v104: u64 = v43 >> 52 as u64;
    let mut v105: u64 = v104 & (2048 as u64);
    let mut v106: u64 = v103 | v101;
    let mut v107: u64 = v106 | v105;
    let mut v108: u64 = v107 | v100;
    memset(
        v68 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    *v27 = v108;
    *v28 = 2245 as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8095(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v8
        .wrapping_add(18446744073709543448 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v8
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<4>(ctx, v32, v31);
    let mut v34: u64 = v8
        .wrapping_add(18446744073709547693 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 & (255 as u64);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709531608 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709539768 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(92 as u64);
    let mut v44: u64 = v8
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v12 << 32 as u64;
    let mut v47: u64 = v12.wrapping_add(6 as u64);
    let mut v48: u64 = v47 & (4294967295 as u64);
    let mut v49: u64 = (v46 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v18.wrapping_add(v49);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = p1
        .wrapping_add(4948117 as u64);
    let mut v55: u64 = v54.wrapping_add(v53);
    let mut v56: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<8>(ctx, v56, v36);
    let mut v58: u64 = v36.wrapping_add(v24);
    let mut v59: u64 = v58 << 32 as u64;
    let mut v60: u64 = v59
        .wrapping_add(33539399614464 as u64);
    let mut v61: u64 = (v60 as i64 >> 32 as u64)
        as u64;
    let mut v62: u64 = v8
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v62, v61);
    let mut v64: u64 = v8
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v64, 2619 as u64);
    let mut v66: u64 = v55.wrapping_sub(p1);
    *p0 = v55;
    *v0 = v1;
    *v2 = v61;
    *v3 = v4;
    *v5 = v36;
    *v6 = 2619 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v48;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = 0 as u64;
    *v28 = 2245 as u64;
    return v66;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b81a0(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551552 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v15
        .wrapping_add(13810247375898823767 as u64);
    let mut v30: u64 = v29.wrapping_add(v20);
    let mut v31: u64 = v24
        .wrapping_add(13985957709875628020 as u64);
    let mut v32: u64 = v31.wrapping_add(v28);
    let mut v33: u8 = ((v30 > v32) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v34: u32 = v33 as u32;
    let mut v35: u64 = (if v33 as i32 != 0 {
        7036 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v36: u64 = (if v33 as i32 != 0 {
        0 as u64
    } else {
        4294967294 as u64
    }) as u64;
    let mut v37: u64 = (if v33 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v38: u32 = v11 as u32;
    let mut v39: u32 = v34.wrapping_add(v38);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v36.wrapping_add(v11);
    let mut v42: u64 = v41.wrapping_add(v35);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v39 as i32 as u64;
    let mut v45: u64 = v44 << 2 as u64;
    let mut v46: u64 = v45.wrapping_add(v17);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 32 as u64)
        as u64;
    let mut v50: u64 = p1
        .wrapping_add(4948384 as u64);
    let mut v51: u64 = v49.wrapping_add(v50);
    let mut v52: u8 = ((v51 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u64 = (18446744073704603231 as u64)
        .wrapping_sub(p1);
    let mut v54: u64 = v53 ^ v49;
    let mut v55: u64 = v51 ^ v49;
    let mut v56: u64 = v55 & v54;
    let mut v57: u8 = ((v51 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u8 = v51 as u8;
    let mut v59: u8 = (v58 as u64 >> 4 as u64) as u8;
    let mut v60: u8 = v59 ^ v58;
    let mut v61: u8 = (v60 as u64 >> 2 as u64) as u8;
    let mut v62: u8 = v61 ^ v60;
    let mut v63: u8 = (v62 as u64 >> 1 as u64) as u8;
    let mut v64: u8 = v63 ^ v62;
    *p0 = v51;
    *v0 = v40;
    *v1 = v50;
    *v2 = v3;
    *v4 = 13985957709875628020 as u64;
    *v5 = v37;
    *v6 = v7;
    *v8 = v9;
    *v10 = v43;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v24;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v81: u8 = v64 << 2 as u64;
    let mut v82: u8 = v81 & 4u8;
    let mut v83: u8 = v52;
    let mut v84: u8 = v82 | v83;
    let mut v85: u8 = v84 ^ 4u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = v51 >> 56 as u64;
    let mut v89: u64 = v88 & (128 as u64);
    let mut v90: u64 = v56 >> 52 as u64;
    let mut v91: u64 = v90 & (2048 as u64);
    let mut v92: u64 = v89 | v87;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 | v86;
    *v25 = v94;
    *v26 = 2245 as u64;
    let mut v97: u64 = v51.wrapping_sub(p1);
    return v97;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b81fb(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v14 ^ (95955016 as u64);
    let mut v29: u64 = v14 << 1 as u64;
    let mut v30: u64 = v29 & (3757768700 as u64);
    let mut v31: u64 = v30 ^ (3565858668 as u64);
    let mut v32: u64 = v31.wrapping_add(v28);
    let mut v33: u64 = v32
        .wrapping_add(1514305082 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v32 & (4294967295 as u64);
    let mut v36: u8 = ((v35 == (4026367998 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = v31 & (3757768448 as u64);
    let mut v38: u8 = ((v36 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v37 | v39;
    let mut v41: u64 = v36 as u64;
    let mut v42: u64 = v12.wrapping_add(v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v45: u64 = (v43 as i64 >> 30 as u64)
        as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v47 << 32 as u64;
    let mut v49: u64 = (v48 as i64 >> 32 as u64)
        as u64;
    let mut v50: u64 = p1
        .wrapping_add(4948475 as u64);
    let mut v51: u64 = v49.wrapping_add(v50);
    let mut v52: u8 = ((v51 < v49) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u64 = (18446744073704603140 as u64)
        .wrapping_sub(p1);
    let mut v54: u64 = v53 ^ v49;
    let mut v55: u64 = v51 ^ v49;
    let mut v56: u64 = v55 & v54;
    let mut v57: u8 = ((v51 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u8 = v51 as u8;
    let mut v59: u8 = (v58 as u64 >> 4 as u64) as u8;
    let mut v60: u8 = v59 ^ v58;
    let mut v61: u8 = (v60 as u64 >> 2 as u64) as u8;
    let mut v62: u8 = v61 ^ v60;
    let mut v63: u8 = (v62 as u64 >> 1 as u64) as u8;
    let mut v64: u8 = v63 ^ v62;
    *p0 = v50;
    *v0 = v51;
    *v1 = v41;
    *v2 = v3;
    *v4 = v5;
    *v6 = 0 as u64;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v40;
    *v15 = v16;
    *v17 = v34;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v81: u8 = v64 << 2 as u64;
    let mut v82: u8 = v81 & 4u8;
    let mut v83: u8 = v52;
    let mut v84: u8 = v82 | v83;
    let mut v85: u8 = v84 ^ 4u8;
    let mut v86: u64 = v85 as u64;
    let mut v87: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v88: u64 = v51 >> 56 as u64;
    let mut v89: u64 = v88 & (128 as u64);
    let mut v90: u64 = v56 >> 52 as u64;
    let mut v91: u64 = v90 & (2048 as u64);
    let mut v92: u64 = v89 | v87;
    let mut v93: u64 = v92 | v91;
    let mut v94: u64 = v93 | v86;
    *v26 = v94;
    *v27 = 2245 as u64;
    let mut v97: u64 = v51.wrapping_sub(p1);
    return v97;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8250(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v8 & (536870656 as u64);
    let mut v30: u64 = v16 & (255 as u64);
    let mut v31: u64 = v30 | v29;
    let mut v32: u64 = v2
        .wrapping_mul(4294959463 as u64);
    let mut v33: u64 = v31 << 3 as u64;
    let mut v34: u64 = v33.wrapping_add(v32);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = v14 as u32;
    let mut v37: u32 = v35.wrapping_add(v36);
    let mut v38: u64 = v18
        .wrapping_add(7228851179933384127 as u64);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(7404561513910188380 as u64);
    let mut v42: u64 = v37 as i32 as u64;
    let mut v43: u32 = v37.wrapping_add(4294967290u32);
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v46: u64 = v42 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(4948560 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073704603055 as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v50;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = v60 ^ v59;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = v62 ^ v61;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = v64 ^ v63;
    let mut v66: u64 = p1
        .wrapping_add(4948672 as u64);
    let mut v67: u64 = v52.wrapping_sub(p1);
    *p0 = v51;
    *v0 = 340199413 as u64;
    *v1 = v52;
    *v3 = v4;
    *v5 = v6;
    *v7 = v44;
    *v9 = v10;
    *v11 = v12;
    *v13 = v66;
    *v15 = 4294967296 as u64;
    *v17 = v38;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v41;
    *v26 = 6581396195625240227 as u64;
    let mut v84: u8 = v65 << 2 as u64;
    let mut v85: u8 = v84 & 4u8;
    let mut v86: u8 = v53;
    let mut v87: u8 = v85 | v86;
    let mut v88: u8 = v87 ^ 4u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v91: u64 = v52 >> 56 as u64;
    let mut v92: u64 = v91 & (128 as u64);
    let mut v93: u64 = v57 >> 52 as u64;
    let mut v94: u64 = v93 & (2048 as u64);
    let mut v95: u64 = v92 | v90;
    let mut v96: u64 = v95 | v94;
    let mut v97: u64 = v96 | v89;
    *v27 = v97;
    *v28 = 2245 as u64;
    return v67;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b82c0(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v18 as u32;
    let mut v30: u8 = ((v29 < 1245705784 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u32 = v1 as u32;
    let mut v32: u8 = ((v31 < 340199413 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v1 & (4294967295 as u64);
    let mut v34: u64 = if v32 as i32 != 0 {
        v14
    } else {
        0 as u64
    };
    let mut v35: u64 = v34.wrapping_add(v33);
    let mut v36: u64 = v35.wrapping_add(v26);
    let mut v37: u64 = v22.wrapping_add(v16);
    let mut v38: u64 = v37.wrapping_add(v36);
    let mut v39: u64 = prefix_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v24.wrapping_add(v20);
    let mut v41: u64 = v40.wrapping_add(v36);
    let mut v42: u64 = v39 & (255 as u64);
    prefix_write_sized::<1>(ctx, v41, v42);
    let mut v44: u64 = v1.wrapping_add(1 as u64);
    let mut v45: u64 = v44 & (4294967295 as u64);
    let mut v46: u32 = v6 as u32;
    let mut v47: u32 = v31.wrapping_add(905506372u32);
    let mut v48: u8 = ((v47 > 1245705783 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = ((v48 ^ v30)
        as u64 & 1 as u64) as u8;
    let mut v50: u8 = ((v47 < v29) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u8 = ((if v49 as i32 != 0 {
        v50 as i32
    } else {
        v30 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v52: u32 = v51 as u32;
    let mut v53: u64 = (if v51 as i32 != 0 {
        0 as u64
    } else {
        4294959461 as u64
    }) as u64;
    let mut v54: u64 = v53.wrapping_add(v6);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u32 = v52.wrapping_add(v46);
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v56 as i32 as u64;
    let mut v59: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v60: u64 = v58 << 2 as u64;
    let mut v61: u64 = v60.wrapping_add(v59);
    let mut v62: u64 = prefix_read_sized::<4>(ctx, v61);
    let mut v63: u64 = v62 << 32 as u64;
    let mut v64: u64 = (v63 as i64 >> 32 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v12);
    let mut v66: u8 = ((v65 < v64) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v67: u64 = v12 ^ v64;
    let mut v68: u64 = v67
        ^ (18446744073709551615 as u64);
    let mut v69: u64 = v65 ^ v64;
    let mut v70: u64 = v69 & v68;
    let mut v71: u8 = ((v65 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v72: u8 = v65 as u8;
    let mut v73: u8 = (v72 as u64 >> 4 as u64) as u8;
    let mut v74: u8 = v73 ^ v72;
    let mut v75: u8 = (v74 as u64 >> 2 as u64) as u8;
    let mut v76: u8 = v75 ^ v74;
    let mut v77: u8 = (v76 as u64 >> 1 as u64) as u8;
    let mut v78: u8 = v77 ^ v76;
    *p0 = v65;
    *v0 = v45;
    *v2 = v45;
    *v3 = v59;
    *v4 = v57;
    *v5 = v55;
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
    let mut v95: u8 = v78 << 2 as u64;
    let mut v96: u8 = v95 & 4u8;
    let mut v97: u8 = v66;
    let mut v98: u8 = v96 | v97;
    let mut v99: u8 = v98 ^ 4u8;
    let mut v100: u64 = v99 as u64;
    let mut v101: u64 = (if v71 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v102: u64 = v65 >> 56 as u64;
    let mut v103: u64 = v102 & (128 as u64);
    let mut v104: u64 = v70 >> 52 as u64;
    let mut v105: u64 = v104 & (2048 as u64);
    let mut v106: u64 = v103 | v101;
    let mut v107: u64 = v106 | v105;
    let mut v108: u64 = v107 | v100;
    *v27 = v108;
    *v28 = 2245 as u64;
    let mut v111: u64 = v65.wrapping_sub(p1);
    return v111;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8341(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v8 as u32;
    let mut v32: u32 = v31.wrapping_add(7837u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v32 as i32 as u64;
    let mut v35: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v36: u64 = v34 << 2 as u64;
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = p1
        .wrapping_add(4948801 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073704602814 as u64)
        .wrapping_sub(p1);
    let mut v45: u64 = v44 ^ v40;
    let mut v46: u64 = v42 ^ v40;
    let mut v47: u64 = v46 & v45;
    let mut v48: u8 = ((v42 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v49: u8 = v42 as u8;
    let mut v50: u8 = (v49 as u64 >> 4 as u64) as u8;
    let mut v51: u8 = v50 ^ v49;
    let mut v52: u8 = (v51 as u64 >> 2 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 1 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u64 = v42.wrapping_sub(p1);
    *p0 = v42;
    *v0 = v1;
    *v2 = v41;
    *v3 = v4;
    *v5 = v6;
    *v7 = v33;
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
    let mut v73: u8 = v55 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v43;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v42 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v47 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v29 = v86;
    *v30 = 2245 as u64;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b85a0(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: u64 = v9
        .wrapping_add(18446744073709551432 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709548192 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35.wrapping_sub(p1);
    *p0 = v32;
    *v0 = v1;
    *v2 = v32;
    *v3 = v4;
    *v5 = v31;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v32;
    *v13 = v14;
    *v15 = v16;
    *v17 = v33;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v53: u64 = v27 & (2245 as u64);
    let mut v54: u64 = v29 & (2245 as u64);
    *v26 = v53;
    *v28 = v54;
    return v36;
}
pub(crate) unsafe fn temari_spc_prefix_material_4b8c09(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: u64 = v7 & (4294967295 as u64);
    let mut v32: u64 = v11
        .wrapping_add(18446744073709550608 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v11
        .wrapping_add(18446744073709542592 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35.wrapping_sub(p1);
    *p0 = 1253706211 as u64;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v31;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v33;
    *v22 = v23;
    *v24 = v25;
    *v26 = v7;
    let mut v53: u64 = v28 & (2245 as u64);
    let mut v54: u64 = v30 & (2245 as u64);
    *v27 = v53;
    *v29 = v54;
    return v36;
}
